//! 进程级结构化审计事件输出接缝（`ENT-17`）。
//!
//! 开源个人版无需调用 [`register_audit_sink`]，未注册时零额外分配与零开销；
//! 独立商业壳工程（如 `dataomni-enterprise`）可在进程启动最早期注册一次，用于接收
//! GUI、CLI 与 MCP 全链路的结构化操作事件，并在商业侧做本地防篡改哈希链缓冲与
//! SIEM / `dataomni-server` 上报。
//!
//! 安全红线：遵循 `cli/audit.rs` 原则，只记录语句首关键字、字节长度与完整 SHA-256，
//! 绝不向审计事件写入明文参数值或连接密码。

use crate::services::policy_gate::{ExecutionSurface, PolicyConnection};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::sync::{Arc, OnceLock};

/// 单次操作审计结果分类。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AuditOutcome {
  Ok,
  Denied,
  Error,
  Cancelled,
}

/// 跨 GUI / CLI / MCP 统一的结构化操作审计事件。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AuditEvent {
  /// 事件完成或被拒绝时的 RFC 3339 UTC 时间戳。
  pub timestamp_utc: String,
  /// 调用入口形态（GUI / CLI / MCP）。
  pub surface: ExecutionSurface,
  /// 操作类型标识（如 `sql_query`、`sql_write_batch`、`data_export`、`cli_query` 等）。
  pub action: String,
  /// 脱密后的目标连接元数据（本地分析或 AI 请求时为 `None`）。
  pub connection: Option<PolicyConnection>,
  /// 语句或命令的首个大写 ASCII 关键字（最多 16 字符）。
  pub statement_keyword: String,
  /// 原始语句或命令主体的字节长度（不含绑定参数值）。
  pub statement_length: usize,
  /// 原始语句或命令主体的完整 64 位十六进制 SHA-256（用于审批单哈希对账）。
  pub statement_sha256: String,
  /// 批量操作中的语句条数（单条操作为 1）。
  pub statement_count: usize,
  /// 执行结果分类。
  pub outcome: AuditOutcome,
  /// 稳定的拒绝码或错误码（如 `POLICY_READ_ONLY`、`QUERY_TIMEOUT`）。
  pub error_code: Option<String>,
  /// 截断清洗后的错误或拒绝摘要（最多 512 字符）。
  pub error_message: Option<String>,
  /// 返回行数、影响行数、导出行数或导入行数（适用时）。
  pub row_count: Option<u64>,
  /// 读取或写入字节数（适用时）。
  pub byte_count: Option<u64>,
  /// 操作端到端耗时（毫秒）。
  pub elapsed_ms: u64,
  /// 若本次执行消费了企业生产变更审批令牌，记录对应审批单号。
  pub approval_id: Option<String>,
  /// 本次裁决生效的策略版本号。
  pub policy_version: Option<String>,
  /// 结果是否应用了敏感列脱敏。
  pub masked: bool,
}

/// 限制存入审计事件的错误摘要字符数，避免把异常堆栈或整份回包灌进审计流水。
const MAX_ERROR_MESSAGE_CHARS: usize = 512;

/// 计算语句/命令主体的 `(首个大写关键字, 字节长度, 完整 64 位 hex SHA-256)`。
pub fn statement_digest(subject: &str) -> (String, usize, String) {
  let digest = Sha256::digest(subject.as_bytes());
  let mut sha256 = String::with_capacity(64);
  for byte in digest {
    use std::fmt::Write as _;
    let _ = write!(&mut sha256, "{byte:02x}");
  }
  let first = subject.split_whitespace().next().unwrap_or("").to_ascii_uppercase();
  let keyword: String = first.chars().filter(char::is_ascii_alphabetic).take(16).collect();
  (keyword, subject.len(), sha256)
}

fn sanitize_error_message(message: Option<String>) -> Option<String> {
  message.map(|text| {
    let trimmed = text.trim();
    if trimmed.chars().count() <= MAX_ERROR_MESSAGE_CHARS {
      trimmed.to_string()
    } else {
      let truncated: String = trimmed.chars().take(MAX_ERROR_MESSAGE_CHARS).collect();
      format!("{truncated}...")
    }
  })
}

/// 构造 [`AuditEvent`] 的精简参数集，避免调用点出现过多位置参数。
pub struct AuditEventInput<'a> {
  pub surface: ExecutionSurface,
  pub action: &'a str,
  pub connection: Option<PolicyConnection>,
  pub subject: &'a str,
  pub statement_count: usize,
  pub outcome: AuditOutcome,
  pub error_code: Option<String>,
  pub error_message: Option<String>,
  pub row_count: Option<u64>,
  pub byte_count: Option<u64>,
  pub elapsed_ms: u64,
  pub approval_id: Option<String>,
  pub policy_version: Option<String>,
  pub masked: bool,
}

impl AuditEvent {
  pub fn build(input: AuditEventInput<'_>) -> Self {
    let (statement_keyword, statement_length, statement_sha256) = statement_digest(input.subject);
    Self {
      timestamp_utc: chrono::Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Millis, true),
      surface: input.surface,
      action: input.action.to_string(),
      connection: input.connection,
      statement_keyword,
      statement_length,
      statement_sha256,
      statement_count: input.statement_count,
      outcome: input.outcome,
      error_code: input.error_code,
      error_message: sanitize_error_message(input.error_message),
      row_count: input.row_count,
      byte_count: input.byte_count,
      elapsed_ms: input.elapsed_ms,
      approval_id: input.approval_id,
      policy_version: input.policy_version,
      masked: input.masked,
    }
  }
}

/// 进程级审计事件接收接口。
///
/// 实现方应当保证非阻塞/尽力写入（或落盘本地缓冲），切勿因远端网络不可达而阻塞数据库主流程。
pub trait AuditSink: Send + Sync + 'static {
  fn record(&self, event: AuditEvent);
}

static AUDIT_SINK: OnceLock<Arc<dyn AuditSink>> = OnceLock::new();

/// 在进程启动最早期注册审计事件接收方。仅首次调用生效，重复调用返回 `Err` 且不覆写既有接收方。
pub fn register_audit_sink(sink: Arc<dyn AuditSink>) -> Result<(), Arc<dyn AuditSink>> {
  AUDIT_SINK.set(sink)
}

/// 读取当前进程注册的审计接收方；开源个人版未注册时返回 `None`。
pub fn audit_sink() -> Option<&'static Arc<dyn AuditSink>> {
  AUDIT_SINK.get()
}

/// 仅当进程已注册 [`AuditSink`] 时才构造并上报审计事件；未注册时零分配零开销。
pub fn emit_audit_if_registered(build_event: impl FnOnce() -> AuditEvent) {
  if let Some(sink) = audit_sink() {
    sink.record(build_event());
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn defaults_to_no_sink_and_skips_closure() {
    assert!(audit_sink().is_none());
    let called = std::cell::Cell::new(false);
    emit_audit_if_registered(|| {
      called.set(true);
      AuditEvent::build(AuditEventInput {
        surface: ExecutionSurface::Gui,
        action: "sql_query",
        connection: None,
        subject: "SELECT 1",
        statement_count: 1,
        outcome: AuditOutcome::Ok,
        error_code: None,
        error_message: None,
        row_count: Some(1),
        byte_count: None,
        elapsed_ms: 1,
        approval_id: None,
        policy_version: None,
        masked: false,
      })
    });
    assert!(!called.get(), "audit event builder must not run when unregistered");
  }

  #[test]
  fn statement_digest_computes_exact_sha256_and_keyword() {
    let (keyword, len, sha) = statement_digest("  select * from users where id = :id");
    assert_eq!(keyword, "SELECT");
    assert_eq!(len, "  select * from users where id = :id".len());
    assert_eq!(sha.len(), 64);

    let (empty_kw, empty_len, empty_sha) = statement_digest("");
    assert_eq!(empty_kw, "");
    assert_eq!(empty_len, 0);
    // SHA-256("")
    assert_eq!(empty_sha, "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855");
  }

  #[test]
  fn truncates_overly_long_error_messages() {
    let long = "x".repeat(MAX_ERROR_MESSAGE_CHARS + 50);
    let event = AuditEvent::build(AuditEventInput {
      surface: ExecutionSurface::Cli,
      action: "cli_query",
      connection: None,
      subject: "DELETE FROM t",
      statement_count: 1,
      outcome: AuditOutcome::Denied,
      error_code: Some("POLICY_READ_ONLY".to_string()),
      error_message: Some(long),
      row_count: None,
      byte_count: None,
      elapsed_ms: 2,
      approval_id: None,
      policy_version: Some("v1".to_string()),
      masked: false,
    });
    let msg = event.error_message.expect("error message");
    assert!(msg.ends_with("..."));
    assert_eq!(msg.chars().count(), MAX_ERROR_MESSAGE_CHARS + 3);
  }
}
