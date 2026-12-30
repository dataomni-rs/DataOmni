pub mod ai_commands;
pub mod analytics_commands;
pub mod app_commands;
pub mod connection_commands;
pub mod database_commands;
pub mod elasticsearch_commands;
pub mod file_commands;
pub mod mongodb_commands;
pub mod neo4j_commands;
pub mod redis_commands;

pub use ai_commands::*;
pub use analytics_commands::*;
pub use app_commands::*;
pub use connection_commands::*;
pub use database_commands::*;
pub use elasticsearch_commands::*;
pub use file_commands::*;
pub use mongodb_commands::*;
pub use neo4j_commands::*;
pub use redis_commands::*;

use crate::services::audit_sink::{
  emit_audit_if_registered, AuditEvent, AuditEventInput, AuditOutcome,
};
use crate::services::policy_gate::{
  authorize_if_registered, ExecutionSurface, PolicyAction, PolicyConnection, PolicyDecision,
  PolicyRequest,
};
use crate::services::EngineRegistries;
use std::time::Instant;

/// 为 NoSQL 命令统一执行策略门禁；被拒绝时立即写入审计事件并返回带稳定错误码的字符串。
pub(crate) fn authorize_nosql_command(
  engines: &EngineRegistries,
  connection_string: &str,
  operation: &str,
  target: &str,
  is_write: bool,
  detail: &str,
) -> Result<(PolicyDecision, Option<PolicyConnection>, Instant), String> {
  let started = Instant::now();
  let connection = if crate::services::policy_gate::policy_gate().is_some()
    || crate::services::audit_sink::audit_sink().is_some()
  {
    engines.connection_meta(connection_string)
  } else {
    None
  };
  let decision = authorize_if_registered(|| PolicyRequest {
    surface: ExecutionSurface::Gui,
    connection: connection.clone(),
    action: PolicyAction::NoSqlOperation {
      operation: operation.to_string(),
      target: target.to_string(),
      is_write,
      detail: detail.to_string(),
      approval_token: None,
    },
  })
  .map_err(|denial| {
    let denial_code = denial.code.clone();
    let denial_message = denial.message.clone();
    let policy_version = denial.policy_version.clone();
    emit_audit_if_registered(|| {
      AuditEvent::build(AuditEventInput {
        surface: ExecutionSurface::Gui,
        action: operation,
        connection: connection.clone(),
        subject: detail,
        statement_count: 1,
        outcome: AuditOutcome::Denied,
        error_code: Some(denial_code),
        error_message: Some(denial_message),
        row_count: None,
        byte_count: None,
        elapsed_ms: started.elapsed().as_millis() as u64,
        approval_id: None,
        policy_version,
        masked: false,
      })
    });
    denial.to_string()
  })?;
  Ok((decision, connection, started))
}

/// 为 NoSQL 命令统一上报完成或失败的审计事件。
pub(crate) fn emit_nosql_audit<T>(
  operation: &str,
  connection: Option<PolicyConnection>,
  detail: &str,
  decision: &PolicyDecision,
  started: Instant,
  result: &Result<T, String>,
  row_count: Option<u64>,
) {
  emit_audit_if_registered(|| {
    let (outcome, error_message) = match result {
      Ok(_) => (AuditOutcome::Ok, None),
      Err(message) => (AuditOutcome::Error, Some(message.clone())),
    };
    AuditEvent::build(AuditEventInput {
      surface: ExecutionSurface::Gui,
      action: operation,
      connection,
      subject: detail,
      statement_count: 1,
      outcome,
      error_code: None,
      error_message,
      row_count,
      byte_count: None,
      elapsed_ms: started.elapsed().as_millis() as u64,
      approval_id: decision.approval_id.clone(),
      policy_version: decision.policy_version.clone(),
      masked: decision.row_masker.is_some(),
    })
  });
}
