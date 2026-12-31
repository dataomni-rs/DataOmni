pub mod active_sessions;
#[cfg(feature = "ai")]
pub mod ai;
pub mod app_identity;
pub mod audit_sink;
pub mod backup;
pub mod clickhouse;
pub mod completion_catalog;
pub mod connection_probe;
pub mod connection_semantics;
pub mod connection_service;
pub mod credential_provider;
pub mod csv_import;
pub mod dameng;
pub mod demo_database;
pub mod duckdb;
pub mod elasticsearch;
pub mod er_diagram;
pub mod explain;
pub mod export_writer;
pub mod http_endpoint;
pub mod local_analytics;
pub mod mongo_command;
pub mod mongo_shell;
pub mod mongodb;
pub mod named_parameters;
pub mod neo4j;
pub mod object_catalog;
pub mod opengauss_relay;
pub mod oracle;
pub mod path_guard;
pub mod plugin_decode;
pub mod policy_gate;
pub mod pool_registry;
pub mod query_error;
pub mod query_executor;
pub mod query_parameters;
pub mod query_session;
pub mod read_only_gate;
pub mod redis;
pub mod sandbox_bookmarks;
pub mod sandbox_write;
pub mod schema_metadata;
pub mod session_target;
pub mod sql_server;
pub mod sqlite_path;
pub(crate) mod sqlx_decode;
pub mod sqlx_pool;
pub mod ssh_tunnel;
pub mod transaction_state;
pub mod write_batch;

pub use active_sessions::{
  active_sessions_query, execute_session_action, ActiveSessionsQuery, SessionAction,
  TerminateSessionResult, ACTIVE_SESSIONS_UNSUPPORTED, INVALID_SESSION_ID,
  SESSION_ACTION_UNSUPPORTED,
};
pub use app_identity::{app_identity, init_app_identity, AppIdentity, COMMUNITY_IDENTITY};
pub use audit_sink::{
  audit_sink, emit_audit_if_registered, register_audit_sink, statement_digest, AuditEvent,
  AuditEventInput, AuditOutcome, AuditSink,
};
pub use completion_catalog::{completion_catalog_query, CompletionCatalogQuery};
pub use connection_probe::{diagnose, ConnectionDiagnosis, DiagnosisStep};
pub use connection_service::ConnectionService;
pub use credential_provider::{
  credential_provider, pool_identity_for, register_credential_provider, CredentialProvider,
  ResolvedCredential,
};
pub use csv_import::{
  import_csv, preview_csv, CsvOptions, CsvPreview, ErrorPolicy, ImportProgress, ImportRequest,
  ImportSummary, TransactionStrategy, PREVIEW_ROWS,
};
pub use er_diagram::{er_diagram_queries, ErDiagramQueries};
pub use explain::{
  explain_statement, parse_plan, supports_analyze, PlanDialect, PlanNode, QueryPlan,
  SERVER_VERSION_QUERY,
};
pub use export_writer::{
  export_in_with_masker, export_query, export_query_with_masker, ExportFormat, ExportOptions,
  ExportProgress, ExportSummary, ExportWriter, EXPORT_CANCELLED_CODE,
};
pub use object_catalog::{object_catalog_queries, ObjectCatalogQueries};
pub use policy_gate::{
  authorize_if_registered, policy_gate, register_policy_gate, ExecutionSurface, PolicyAction,
  PolicyConnection, PolicyDecision, PolicyDenial, PolicyGate, PolicyRequest, RowMasker,
};
pub use pool_registry::EngineRegistries;
pub use query_error::QueryError;
pub use query_executor::{
  execute_query, execute_query_with_limit, execute_query_with_limits, execute_query_with_timeout,
  ExplainPlan, ExtraResultSet, NonQueryHandling, PoolRef, QueryColumnMetadata,
  QueryExecutionResult, QueryExecutionSummary, QueryResultBatch, QueryRow, QueryTruncationReason,
  SessionConnection, StreamOptions, DEFAULT_QUERY_BATCH_SIZE, DEFAULT_QUERY_BYTE_LIMIT,
  DEFAULT_QUERY_ROW_LIMIT, NON_QUERY_MESSAGE, QUERY_TIMEOUT_CODE, USE_STATEMENT_REFUSED,
};
pub use query_session::{QuerySessionState, StreamingQueryOptions, SESSION_TRANSACTION_OPEN};
pub use schema_metadata::{schema_metadata_queries, DdlQuery, SchemaMetadataQueries};
pub use session_target::{session_target_query, SessionTargetQuery};
pub use sql_server::{SqlServerPool, SqlServerRegistry, SqlServerTarget, SQL_SERVER_SCHEME};
pub use sqlx_pool::{DbPool, SqlxRegistry};
pub use ssh_tunnel::{ActiveTunnel, TunnelError, TunnelRegistry};
pub use transaction_state::{TransactionState, TransactionStatus};
pub use write_batch::{
  execute_write_batch, WriteBatchError, WriteStatement, ROW_COUNT_MISMATCH_CODE,
};
