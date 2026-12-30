//! 进程级独立集成测试（`ENT-17`）：在隔离进程中验证 `register_policy_gate` 与
//! `register_audit_sink` 单次初始化、生产只读拦截、审批令牌放行、行数/超时硬上限收紧、
//! 敏感列流式脱敏（含真实 SQLite CSV 导出）以及全链路审计事件上报。

use dataomni_lib::models::{ConnectionEnvironment, ConnectionProfile, DatabaseType};
use dataomni_lib::services::audit_sink::{
  audit_sink, emit_audit_if_registered, register_audit_sink, statement_digest, AuditEvent,
  AuditEventInput, AuditOutcome, AuditSink,
};
use dataomni_lib::services::export_writer::{
  export_query_with_masker, ExportFormat, ExportOptions,
};
use dataomni_lib::services::policy_gate::{
  authorize_if_registered, mask_batch, policy_gate, register_policy_gate, ExecutionSurface,
  PolicyAction, PolicyConnection, PolicyDecision, PolicyDenial, PolicyGate, PolicyRequest,
  RowMasker,
};
use dataomni_lib::services::{
  read_only_gate, DbPool, EngineRegistries, QueryResultBatch, QueryRow,
};
use serde_json::{json, Value as JsonValue};
use std::sync::{Arc, Mutex};

struct PhoneAndIdMasker;

impl RowMasker for PhoneAndIdMasker {
  fn mask_cell(&self, column: &str, value: &mut JsonValue) {
    let lower = column.to_ascii_lowercase();
    if lower.contains("phone") {
      if let Some(raw) = value.as_str() {
        if raw.len() == 11 {
          *value = JsonValue::String(format!("{}****{}", &raw[..3], &raw[7..]));
        } else {
          *value = JsonValue::String("***".to_string());
        }
      }
    } else if lower.contains("id_card") {
      *value = JsonValue::String("[REDACTED_ID]".to_string());
    }
  }
}

struct MockEnterpriseGate {
  expected_token: String,
}

impl PolicyGate for MockEnterpriseGate {
  fn authorize(&self, request: &PolicyRequest) -> Result<PolicyDecision, PolicyDenial> {
    let is_prod = request
      .connection
      .as_ref()
      .is_some_and(|c| c.environment == ConnectionEnvironment::Production);

    match &request.action {
      PolicyAction::SqlQuery { sql, approval_token, .. } => {
        if is_prod && read_only_gate::check(sql).is_err() {
          if approval_token.as_deref() == Some(self.expected_token.as_str()) {
            return Ok(PolicyDecision {
              max_rows: Some(100),
              max_timeout_ms: Some(10_000),
              row_masker: Some(Arc::new(PhoneAndIdMasker)),
              approval_id: Some("APR-2026-0001".to_string()),
              policy_version: Some("pol-v1".to_string()),
            });
          }
          return Err(
            PolicyDenial::new("POLICY_APPROVAL_REQUIRED", "production write requires DBA approval")
              .with_policy_version("pol-v1"),
          );
        }
        Ok(PolicyDecision {
          max_rows: Some(50),
          max_timeout_ms: Some(5_000),
          row_masker: Some(Arc::new(PhoneAndIdMasker)),
          approval_id: None,
          policy_version: Some("pol-v1".to_string()),
        })
      }
      PolicyAction::CatalogSelect { sql } => {
        if is_prod && read_only_gate::check(sql).is_err() {
          return Err(
            PolicyDenial::new("POLICY_READ_ONLY", "catalog select cannot execute writes")
              .with_policy_version("pol-v1"),
          );
        }
        Ok(PolicyDecision {
          row_masker: Some(Arc::new(PhoneAndIdMasker)),
          policy_version: Some("pol-v1".to_string()),
          ..PolicyDecision::default()
        })
      }
      PolicyAction::DataExport { .. } => {
        if is_prod {
          return Err(
            PolicyDenial::new("POLICY_EXPORT_DENIED", "production export is disabled")
              .with_policy_version("pol-v1"),
          );
        }
        Ok(PolicyDecision {
          row_masker: Some(Arc::new(PhoneAndIdMasker)),
          policy_version: Some("pol-v1".to_string()),
          ..PolicyDecision::default()
        })
      }
      PolicyAction::AiRequest { base_url, .. } => {
        if !base_url.starts_with("https://llm.corp.internal") {
          return Err(
            PolicyDenial::new("POLICY_AI_ENDPOINT_DENIED", "public AI endpoints are forbidden")
              .with_policy_version("pol-v1"),
          );
        }
        Ok(PolicyDecision {
          policy_version: Some("pol-v1".to_string()),
          ..PolicyDecision::default()
        })
      }
      _ => Ok(PolicyDecision {
        policy_version: Some("pol-v1".to_string()),
        ..PolicyDecision::default()
      }),
    }
  }
}

struct DummyGate;
impl PolicyGate for DummyGate {
  fn authorize(&self, _request: &PolicyRequest) -> Result<PolicyDecision, PolicyDenial> {
    Ok(PolicyDecision::default())
  }
}

#[derive(Default)]
struct RecordingAuditSink {
  events: Mutex<Vec<AuditEvent>>,
}

impl AuditSink for RecordingAuditSink {
  fn record(&self, event: AuditEvent) {
    if let Ok(mut guard) = self.events.lock() {
      guard.push(event);
    }
  }
}

struct DummySink;
impl AuditSink for DummySink {
  fn record(&self, _event: AuditEvent) {}
}

fn prod_connection() -> PolicyConnection {
  PolicyConnection::from_profile(&ConnectionProfile {
    id: "prod-1".to_string(),
    name: "prod-core".to_string(),
    db_type: DatabaseType::PostgreSQL,
    host: "pg-prod.internal".to_string(),
    port: 5432,
    database: Some("core".to_string()),
    username: "dev_ro".to_string(),
    password: "must-never-leak".to_string(),
    environment: ConnectionEnvironment::Production,
    tags: vec!["pci".to_string()],
    ..ConnectionProfile::default()
  })
}

fn staging_connection() -> PolicyConnection {
  PolicyConnection::from_profile(&ConnectionProfile {
    id: "stg-1".to_string(),
    name: "staging-core".to_string(),
    db_type: DatabaseType::SQLite,
    host: "localhost".to_string(),
    port: 0,
    database: Some("staging.db".to_string()),
    username: String::new(),
    password: String::new(),
    environment: ConnectionEnvironment::Staging,
    tags: Vec::new(),
    ..ConnectionProfile::default()
  })
}

#[tokio::test]
async fn process_wide_governance_seams_enforce_policy_masking_and_audit() {
  assert!(policy_gate().is_none());
  assert!(audit_sink().is_none());

  let gate = Arc::new(MockEnterpriseGate { expected_token: "valid-dba-token-1".to_string() });
  let sink = Arc::new(RecordingAuditSink::default());

  assert!(register_policy_gate(gate).is_ok());
  assert!(register_policy_gate(Arc::new(DummyGate)).is_err(), "duplicate gate must be rejected");
  assert!(register_audit_sink(Arc::clone(&sink) as Arc<dyn AuditSink>).is_ok());
  assert!(register_audit_sink(Arc::new(DummySink)).is_err(), "duplicate sink must be rejected");

  let prod = prod_connection();
  let staging = staging_connection();

  // 1) EngineRegistries 连接元数据登记与清理
  let engines = EngineRegistries::default();
  engines
    .register_connection_meta("postgres://dev_ro@pg-prod.internal:5432/core".into(), prod.clone());
  assert_eq!(
    engines.connection_meta("postgres://dev_ro@pg-prod.internal:5432/core").as_ref(),
    Some(&prod)
  );
  engines.remove_connection_meta("postgres://dev_ro@pg-prod.internal:5432/core");
  assert!(engines.connection_meta("postgres://dev_ro@pg-prod.internal:5432/core").is_none());

  // 2) 生产写 SQL 无审批令牌被拒，目录查询旁路写同样被拒
  let denied = authorize_if_registered(|| PolicyRequest {
    surface: ExecutionSurface::Gui,
    connection: Some(prod.clone()),
    action: PolicyAction::SqlQuery {
      sql: "DELETE FROM orders WHERE id = 1".to_string(),
      autocommit: true,
      requested_row_limit: Some(1000),
      requested_timeout_ms: Some(30_000),
      approval_token: None,
    },
  })
  .expect_err("unapproved prod write must fail");
  assert_eq!(denied.code, "POLICY_APPROVAL_REQUIRED");

  let bypass_denied = authorize_if_registered(|| PolicyRequest {
    surface: ExecutionSurface::Gui,
    connection: Some(prod.clone()),
    action: PolicyAction::CatalogSelect { sql: "DROP TABLE orders".to_string() },
  })
  .expect_err("catalog select write bypass must fail");
  assert_eq!(bypass_denied.code, "POLICY_READ_ONLY");

  // 3) 携带合法审批令牌的生产写放行并回传审批单号
  let approved = authorize_if_registered(|| PolicyRequest {
    surface: ExecutionSurface::Gui,
    connection: Some(prod.clone()),
    action: PolicyAction::SqlQuery {
      sql: "UPDATE orders SET status = 'closed' WHERE id = 1".to_string(),
      autocommit: true,
      requested_row_limit: Some(1000),
      requested_timeout_ms: Some(30_000),
      approval_token: Some("valid-dba-token-1".to_string()),
    },
  })
  .expect("approved prod write must pass");
  assert_eq!(approved.approval_id.as_deref(), Some("APR-2026-0001"));
  assert_eq!(approved.clamp_row_limit(1000), 100);
  assert_eq!(approved.clamp_timeout_ms(30_000), 10_000);

  // 4) 生产读放行但收紧行数/超时并强制脱敏
  let read_decision = authorize_if_registered(|| PolicyRequest {
    surface: ExecutionSurface::Mcp,
    connection: Some(prod.clone()),
    action: PolicyAction::SqlQuery {
      sql: "SELECT id, phone, id_card FROM customers".to_string(),
      autocommit: true,
      requested_row_limit: Some(500),
      requested_timeout_ms: Some(60_000),
      approval_token: None,
    },
  })
  .expect("prod read allowed");
  assert_eq!(read_decision.clamp_row_limit(500), 50);
  assert_eq!(read_decision.clamp_timeout_ms(60_000), 5_000);
  let masker = read_decision.row_masker.as_deref().expect("masker present");
  let mut row = QueryRow::new();
  row.insert("id".to_string(), json!(42));
  row.insert("phone".to_string(), json!("13812345678"));
  row.insert("id_card".to_string(), json!("110101199001011234"));
  let mut batch = QueryResultBatch { index: 0, offset: 0, rows: vec![row] };
  mask_batch(masker, &mut batch);
  assert_eq!(batch.rows[0]["phone"], json!("138****5678"));
  assert_eq!(batch.rows[0]["id_card"], json!("[REDACTED_ID]"));

  // 5) 生产导出被拒；预发导出放行但真实落盘文件必须全部脱敏
  assert_eq!(
    authorize_if_registered(|| PolicyRequest {
      surface: ExecutionSurface::Gui,
      connection: Some(prod.clone()),
      action: PolicyAction::DataExport {
        query: "SELECT phone FROM customers".to_string(),
        format: "csv".to_string(),
      },
    })
    .expect_err("prod export must be denied")
    .code,
    "POLICY_EXPORT_DENIED"
  );

  let export_decision = authorize_if_registered(|| PolicyRequest {
    surface: ExecutionSurface::Gui,
    connection: Some(staging.clone()),
    action: PolicyAction::DataExport {
      query: "SELECT id, phone, id_card FROM customers".to_string(),
      format: "csv".to_string(),
    },
  })
  .expect("staging export allowed with masker");

  let tmp_dir = std::env::temp_dir().join(format!("dataomni-gov-seam-{}", uuid::Uuid::new_v4()));
  std::fs::create_dir_all(&tmp_dir).expect("create temp dir");
  let db_file = tmp_dir.join("customers.db");
  let pool = sqlx::sqlite::SqlitePoolOptions::new()
    .connect_with(
      sqlx::sqlite::SqliteConnectOptions::new().filename(&db_file).create_if_missing(true),
    )
    .await
    .expect("open sqlite");
  sqlx::query("CREATE TABLE customers (id INT, phone TEXT, id_card TEXT)")
    .execute(&pool)
    .await
    .expect("create table");
  sqlx::query("INSERT INTO customers VALUES (1, '13987654321', '110101199912319999')")
    .execute(&pool)
    .await
    .expect("seed row");

  let csv_path = tmp_dir.join("out.csv");
  export_query_with_masker(
    &DbPool::Sqlite(pool),
    "SELECT id, phone, id_card FROM customers",
    &csv_path,
    ExportOptions {
      format: ExportFormat::Csv,
      delimiter: ",".to_string(),
      include_header: true,
      null_text: String::new(),
      byte_order_mark: false,
      sql_table: String::new(),
      sql_dialect: None,
      sql_computed_columns: Vec::new(),
      sql_identity_columns: Vec::new(),
      sql_sequence_columns: Vec::new(),
    },
    export_decision.row_masker.clone(),
    &mut |_| {},
    &mut || false,
  )
  .await
  .expect("masked export succeeds");

  let csv_content = std::fs::read_to_string(&csv_path).expect("read csv");
  assert!(csv_content.contains("139****4321"), "phone must be masked:\n{csv_content}");
  assert!(csv_content.contains("[REDACTED_ID]"), "id_card must be masked:\n{csv_content}");
  assert!(!csv_content.contains("13987654321"), "raw phone leaked:\n{csv_content}");
  assert!(!csv_content.contains("110101199912319999"), "raw id_card leaked:\n{csv_content}");
  let _ = std::fs::remove_dir_all(&tmp_dir);

  // 6) AI 外发端点管控
  assert_eq!(
    authorize_if_registered(|| PolicyRequest {
      surface: ExecutionSurface::Gui,
      connection: None,
      action: PolicyAction::AiRequest {
        base_url: "https://api.openai.com/v1".to_string(),
        model: "gpt-4o".to_string(),
      },
    })
    .expect_err("public AI endpoint must be denied")
    .code,
    "POLICY_AI_ENDPOINT_DENIED"
  );
  assert!(authorize_if_registered(|| PolicyRequest {
    surface: ExecutionSurface::Gui,
    connection: None,
    action: PolicyAction::AiRequest {
      base_url: "https://llm.corp.internal/v1".to_string(),
      model: "qwen-72b".to_string(),
    },
  })
  .is_ok());

  // 7) 审计事件上报与哈希一致性
  let sql = "UPDATE orders SET status = 'closed' WHERE id = 1";
  let (_, _, expected_sha) = statement_digest(sql);
  emit_audit_if_registered(|| {
    AuditEvent::build(AuditEventInput {
      surface: ExecutionSurface::Gui,
      action: "sql_query",
      connection: Some(prod.clone()),
      subject: sql,
      statement_count: 1,
      outcome: AuditOutcome::Ok,
      error_code: None,
      error_message: None,
      row_count: Some(1),
      byte_count: None,
      elapsed_ms: 17,
      approval_id: approved.approval_id.clone(),
      policy_version: approved.policy_version.clone(),
      masked: true,
    })
  });

  let recorded = sink.events.lock().expect("lock sink");
  assert_eq!(recorded.len(), 1);
  assert_eq!(recorded[0].statement_keyword, "UPDATE");
  assert_eq!(recorded[0].statement_sha256, expected_sha);
  assert_eq!(recorded[0].approval_id.as_deref(), Some("APR-2026-0001"));
  assert_eq!(recorded[0].policy_version.as_deref(), Some("pol-v1"));
  assert!(recorded[0].masked);
}
