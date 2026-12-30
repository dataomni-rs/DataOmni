//! 进程级执行策略门禁与结果脱敏接缝（`ENT-17`）。
//!
//! 开源个人版无需调用 [`register_policy_gate`]，未注册时零额外分配与零运行期开销；
//! 独立商业壳工程（如 `dataomni-enterprise`）可在进程启动最早期注册一次，用于执行
//! 服务端签发的强制策略（生产库只读与审批令牌核验、行数/超时硬上限、导出管控、
//! 敏感列动态脱敏、AI 外发端点白名单及 CLI/MCP 访问策略）。

use crate::models::{ConnectionEnvironment, ConnectionProfile, DatabaseType};
use crate::services::query_error::QueryError;
use crate::services::query_executor::{
  ExtraResultSet, QueryExecutionResult, QueryResultBatch, QueryRow,
};
use indexmap::IndexMap;
use serde::{Deserialize, Serialize};
use serde_json::Value as JsonValue;
use std::fmt;
use std::sync::{Arc, OnceLock};

/// 操作入口形态，供策略门禁与审计区分桌面界面、命令行与 MCP Agent。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ExecutionSurface {
  Gui,
  Cli,
  Mcp,
}

/// 剥离一切凭据与私钥的连接元数据快照，用于策略评估与审计留痕。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PolicyConnection {
  pub id: String,
  pub name: String,
  pub db_type: DatabaseType,
  pub host: String,
  pub port: u16,
  pub database: Option<String>,
  pub username: String,
  pub environment: ConnectionEnvironment,
  pub tags: Vec<String>,
}

impl PolicyConnection {
  pub fn from_profile(profile: &ConnectionProfile) -> Self {
    Self {
      id: profile.id.clone(),
      name: profile.name.clone(),
      db_type: profile.db_type.clone(),
      host: profile.host.clone(),
      port: profile.port,
      database: profile.database.clone(),
      username: profile.username.clone(),
      environment: profile.environment.clone(),
      tags: profile.tags.clone(),
    }
  }
}

/// 待策略门禁裁决的具体动作。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PolicyAction {
  SqlQuery {
    sql: String,
    autocommit: bool,
    requested_row_limit: Option<usize>,
    requested_timeout_ms: Option<u64>,
    approval_token: Option<String>,
  },
  SqlWriteBatch {
    statements: Vec<String>,
    approval_token: Option<String>,
  },
  SqlExplain {
    sql: String,
    analyze: bool,
    approval_token: Option<String>,
  },
  DataExport {
    query: String,
    format: String,
  },
  DataImport {
    target: String,
    approval_token: Option<String>,
  },
  DatabaseBackup {
    database: Option<String>,
  },
  TerminateSession {
    action: String,
    session_id: String,
  },
  CatalogSelect {
    sql: String,
  },
  NoSqlOperation {
    operation: String,
    target: String,
    is_write: bool,
    detail: String,
    approval_token: Option<String>,
  },
  AiRequest {
    base_url: String,
    model: String,
  },
}

/// 策略门禁请求上下文。
#[derive(Debug, Clone)]
pub struct PolicyRequest {
  pub surface: ExecutionSurface,
  pub connection: Option<PolicyConnection>,
  pub action: PolicyAction,
}

/// 对返回给界面、CLI/MCP 或导出文件的敏感单元格做就地脱敏。
pub trait RowMasker: Send + Sync {
  /// 按列名（与单元格值语义）就地改写敏感值；未命中脱敏规则时原样保留。
  fn mask_cell(&self, column: &str, value: &mut JsonValue);

  /// 对嵌套 JSON 文档（MongoDB / Elasticsearch 等）递归按字段名脱敏。
  fn mask_document(&self, value: &mut JsonValue) {
    match value {
      JsonValue::Object(map) => {
        for (key, cell) in map.iter_mut() {
          if matches!(cell, JsonValue::Object(_) | JsonValue::Array(_)) {
            self.mask_document(cell);
          } else {
            self.mask_cell(key, cell);
          }
        }
      }
      JsonValue::Array(items) => {
        for item in items.iter_mut() {
          self.mask_document(item);
        }
      }
      _ => {}
    }
  }
}

/// 策略放行时附带的可选收紧约束与脱敏器。
#[derive(Default)]
pub struct PolicyDecision {
  /// 行数硬上限；实际执行取 `min(requested, max_rows)`（只能收紧，绝不放宽）。
  pub max_rows: Option<usize>,
  /// 超时硬上限（毫秒）；实际执行取 `min(requested, max_timeout_ms)`。
  pub max_timeout_ms: Option<u64>,
  /// 结果集与导出流脱敏器；`None` 表示无需脱敏且跳过逐格遍历。
  pub row_masker: Option<Arc<dyn RowMasker>>,
  /// 若本次放行消费了生产变更审批令牌，回传审批单号供审计关联。
  pub approval_id: Option<String>,
  /// 本次裁决命中的策略版本号（可选，供审计追踪）。
  pub policy_version: Option<String>,
}

impl fmt::Debug for PolicyDecision {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    f.debug_struct("PolicyDecision")
      .field("max_rows", &self.max_rows)
      .field("max_timeout_ms", &self.max_timeout_ms)
      .field("has_row_masker", &self.row_masker.is_some())
      .field("approval_id", &self.approval_id)
      .field("policy_version", &self.policy_version)
      .finish()
  }
}

impl PolicyDecision {
  /// 将请求的行数上限收紧到策略硬上限之内（策略只能收紧，不放宽；至少保留 1 行）。
  pub fn clamp_row_limit(&self, requested: usize) -> usize {
    self.max_rows.map_or(requested, |cap| requested.min(cap.max(1)))
  }

  /// 将请求的超时毫秒数收紧到策略硬上限之内（策略只能收紧，不放宽；至少保留 100 ms）。
  pub fn clamp_timeout_ms(&self, requested: u64) -> u64 {
    self.max_timeout_ms.map_or(requested, |cap| requested.min(cap.max(100)))
  }
}

/// 策略拒绝原因。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PolicyDenial {
  /// 稳定的机器可读拒绝码（如 `POLICY_READ_ONLY`、`POLICY_APPROVAL_REQUIRED`）。
  pub code: String,
  /// 面向用户与 Agent 的明确拒绝说明。
  pub message: String,
  /// 命中的策略版本号（可选，供审计追踪）。
  pub policy_version: Option<String>,
}

impl PolicyDenial {
  pub fn new(code: impl Into<String>, message: impl Into<String>) -> Self {
    Self { code: code.into(), message: message.into(), policy_version: None }
  }

  pub fn with_policy_version(mut self, version: impl Into<String>) -> Self {
    self.policy_version = Some(version.into());
    self
  }

  pub fn into_query_error(self) -> QueryError {
    QueryError::with_code(&self.code, format!("{}: {}", self.code, self.message))
  }
}

impl fmt::Display for PolicyDenial {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    write!(f, "{}: {}", self.code, self.message)
  }
}

/// 进程级策略门禁接口。
pub trait PolicyGate: Send + Sync + 'static {
  fn authorize(&self, request: &PolicyRequest) -> Result<PolicyDecision, PolicyDenial>;
}

static POLICY_GATE: OnceLock<Arc<dyn PolicyGate>> = OnceLock::new();

/// 在进程启动最早期注册策略门禁。仅首次调用生效，重复调用返回 `Err` 且不覆写既有门禁。
pub fn register_policy_gate(gate: Arc<dyn PolicyGate>) -> Result<(), Arc<dyn PolicyGate>> {
  POLICY_GATE.set(gate)
}

/// 读取当前进程注册的策略门禁；开源个人版未注册时返回 `None`。
pub fn policy_gate() -> Option<&'static Arc<dyn PolicyGate>> {
  POLICY_GATE.get()
}

/// 仅当进程已注册 [`PolicyGate`] 时构造请求并执行裁决；未注册时零分配返回默认空决策。
pub fn authorize_if_registered(
  build_request: impl FnOnce() -> PolicyRequest,
) -> Result<PolicyDecision, PolicyDenial> {
  match policy_gate() {
    Some(gate) => gate.authorize(&build_request()),
    None => Ok(PolicyDecision::default()),
  }
}

/// 对单行 `QueryRow` 就地应用脱敏器。
pub fn mask_query_row(masker: &dyn RowMasker, row: &mut QueryRow) {
  for (column, value) in row.iter_mut() {
    masker.mask_cell(column, value);
  }
}

/// 对目录查询返回的 `IndexMap` 行就地应用脱敏器。
pub fn mask_index_row(masker: &dyn RowMasker, row: &mut IndexMap<String, JsonValue>) {
  for (column, value) in row.iter_mut() {
    masker.mask_cell(column, value);
  }
}

/// 对流式批次中的所有行就地应用脱敏器。
pub fn mask_batch(masker: &dyn RowMasker, batch: &mut QueryResultBatch) {
  for row in &mut batch.rows {
    mask_query_row(masker, row);
  }
}

/// 对后续结果集中的所有行就地应用脱敏器。
pub fn mask_extra_result_sets(masker: &dyn RowMasker, sets: &mut [ExtraResultSet]) {
  for set in sets {
    for row in &mut set.rows {
      mask_query_row(masker, row);
    }
  }
}

/// 对非流式执行结果（CLI / MCP 查询与画像）中的所有行与后续结果集就地应用脱敏器。
pub fn mask_execution_result(masker: &dyn RowMasker, result: &mut QueryExecutionResult) {
  if let QueryExecutionResult::Rows { rows, extra_result_sets, .. } = result {
    for row in rows.iter_mut() {
      mask_query_row(masker, row);
    }
    mask_extra_result_sets(masker, extra_result_sets);
  }
}

#[cfg(test)]
mod tests {
  use super::*;
  use serde_json::json;

  struct PhoneMasker;

  impl RowMasker for PhoneMasker {
    fn mask_cell(&self, column: &str, value: &mut JsonValue) {
      if column.eq_ignore_ascii_case("phone") {
        if let Some(raw) = value.as_str() {
          if raw.len() == 11 {
            *value = JsonValue::String(format!("{}****{}", &raw[..3], &raw[7..]));
          } else {
            *value = JsonValue::String("***".to_string());
          }
        }
      }
    }
  }

  #[test]
  fn defaults_to_no_policy_gate_and_zero_clamping() {
    assert!(policy_gate().is_none());
    let called = std::cell::Cell::new(false);
    let decision = authorize_if_registered(|| {
      called.set(true);
      PolicyRequest {
        surface: ExecutionSurface::Gui,
        connection: None,
        action: PolicyAction::CatalogSelect { sql: "SELECT 1".to_string() },
      }
    })
    .expect("default allow");
    assert!(!called.get(), "builder closure must not run when no gate is registered");
    assert_eq!(decision.clamp_row_limit(500), 500);
    assert_eq!(decision.clamp_timeout_ms(30_000), 30_000);
    assert!(decision.row_masker.is_none());
  }

  #[test]
  fn clamps_limits_strictly_downward_with_safe_floors() {
    let decision = PolicyDecision {
      max_rows: Some(100),
      max_timeout_ms: Some(5_000),
      ..PolicyDecision::default()
    };
    assert_eq!(decision.clamp_row_limit(500), 100);
    assert_eq!(decision.clamp_row_limit(50), 50);
    assert_eq!(decision.clamp_timeout_ms(30_000), 5_000);
    assert_eq!(decision.clamp_timeout_ms(1_000), 1_000);

    let zero_floor =
      PolicyDecision { max_rows: Some(0), max_timeout_ms: Some(10), ..PolicyDecision::default() };
    assert_eq!(zero_floor.clamp_row_limit(10), 1);
    assert_eq!(zero_floor.clamp_timeout_ms(500), 100);
  }

  #[test]
  fn masks_rows_batches_index_maps_and_nested_documents() {
    let masker = PhoneMasker;

    let mut row = QueryRow::new();
    row.insert("id".to_string(), json!(1));
    row.insert("phone".to_string(), json!("13812345678"));
    let mut batch = QueryResultBatch { index: 0, offset: 0, rows: vec![row] };
    mask_batch(&masker, &mut batch);
    assert_eq!(batch.rows[0]["phone"], json!("138****5678"));
    assert_eq!(batch.rows[0]["id"], json!(1));

    let mut index_row = IndexMap::new();
    index_row.insert("phone".to_string(), json!("13900001111"));
    index_row.insert("name".to_string(), json!("alice"));
    mask_index_row(&masker, &mut index_row);
    assert_eq!(index_row["phone"], json!("139****1111"));
    assert_eq!(index_row["name"], json!("alice"));

    let mut doc = json!({
      "user": { "name": "bob", "phone": "13799998888" },
      "contacts": [{ "phone": "12345" }]
    });
    masker.mask_document(&mut doc);
    assert_eq!(doc["user"]["phone"], json!("137****8888"));
    assert_eq!(doc["user"]["name"], json!("bob"));
    assert_eq!(doc["contacts"][0]["phone"], json!("***"));
  }

  #[test]
  fn policy_denial_converts_into_coded_query_error() {
    let denial = PolicyDenial::new("POLICY_READ_ONLY", "production connection is read-only")
      .with_policy_version("pol-v4");
    assert_eq!(denial.policy_version.as_deref(), Some("pol-v4"));
    assert_eq!(denial.to_string(), "POLICY_READ_ONLY: production connection is read-only");
    let err = denial.into_query_error();
    assert_eq!(err.code.as_deref(), Some("POLICY_READ_ONLY"));
    assert_eq!(err.message, "POLICY_READ_ONLY: production connection is read-only");
  }

  #[test]
  fn policy_connection_omits_secrets_from_profile() {
    let profile = ConnectionProfile {
      id: "conn-1".to_string(),
      name: "prod-orders".to_string(),
      db_type: DatabaseType::PostgreSQL,
      host: "pg.internal".to_string(),
      port: 5432,
      database: Some("orders".to_string()),
      username: "analyst".to_string(),
      password: "top-secret-password".to_string(),
      environment: ConnectionEnvironment::Production,
      tags: vec!["tier-1".to_string()],
      ..ConnectionProfile::default()
    };
    let snap = PolicyConnection::from_profile(&profile);
    let serialized = serde_json::to_string(&snap).expect("serialize PolicyConnection");
    assert!(!serialized.contains("top-secret-password"));
    assert_eq!(snap.id, "conn-1");
    assert_eq!(snap.environment, ConnectionEnvironment::Production);
  }
}
