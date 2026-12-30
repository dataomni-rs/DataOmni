//! Neo4j 连接上的命令。连接由 `test_connection` 登记，这里按不带口令的连接串取。

use crate::commands::database_commands::TIMEOUT_OUT_OF_RANGE;
use crate::commands::{authorize_nosql_command, emit_nosql_audit};
use crate::services::neo4j::{
  self, CypherRequest, CypherResult, Neo4jObject, Neo4jPool, NEO4J_NOT_CONNECTED,
};
use crate::services::EngineRegistries;
use std::sync::Arc;
use std::time::Duration;
use tauri::State;

/// 结果最多多少行。与执行 SQL 的结果上限同一个范围
const MAX_ROW_LIMIT: u64 = 100_000;

fn pool(engines: &EngineRegistries, connection_string: &str) -> Result<Arc<Neo4jPool>, String> {
  engines.neo4j.get(connection_string).ok_or_else(|| NEO4J_NOT_CONNECTED.to_string())
}

/// 与执行查询同一个范围（`execute_query`）
fn timeout(timeout_ms: u64) -> Result<Duration, String> {
  if !(100..=3_600_000).contains(&timeout_ms) {
    return Err(TIMEOUT_OUT_OF_RANGE.to_string());
  }
  Ok(Duration::from_millis(timeout_ms))
}

/// 空串与没传一样：用连接配置里的库
fn database(database: Option<String>) -> Option<String> {
  database.map(|name| name.trim().to_string()).filter(|name| !name.is_empty())
}

#[tauri::command]
pub async fn neo4j_list_objects(
  connection_string: String,
  timeout_ms: u64,
  registry: State<'_, EngineRegistries>,
) -> Result<Vec<Neo4jObject>, String> {
  let (decision, meta, started) = authorize_nosql_command(
    &registry,
    &connection_string,
    "neo4j_list_objects",
    "",
    false,
    "listObjects",
  )?;
  let pool = pool(&registry, &connection_string)?;
  let result = neo4j::list_objects(pool, timeout(decision.clamp_timeout_ms(timeout_ms))?).await;
  emit_nosql_audit("neo4j_list_objects", meta, "listObjects", &decision, started, &result, None);
  result
}

#[tauri::command]
#[allow(clippy::too_many_arguments)]
pub async fn neo4j_run(
  connection_string: String,
  database: Option<String>,
  query: String,
  limit: u64,
  timeout_ms: u64,
  read_all: Option<bool>,
  read_only: Option<bool>,
  registry: State<'_, EngineRegistries>,
) -> Result<CypherResult, String> {
  let target = database.as_deref().unwrap_or("");
  let is_write = !read_only.unwrap_or(false);
  let (decision, meta, started) =
    authorize_nosql_command(&registry, &connection_string, "neo4j_run", target, is_write, &query)?;
  let clamped_limit = decision.clamp_row_limit(limit.clamp(1, MAX_ROW_LIMIT) as usize);
  let request = CypherRequest {
    database: self::database(database),
    query: query.clone(),
    limit: clamped_limit,
    timeout: timeout(decision.clamp_timeout_ms(timeout_ms))?,
    read_all: read_all.unwrap_or(false),
    read_only: read_only.unwrap_or(false),
  };
  let pool = pool(&registry, &connection_string)?;
  let result = neo4j::run(pool, request).await;
  let rows = result.as_ref().ok().map(|r| r.rows.len() as u64);
  emit_nosql_audit("neo4j_run", meta, &query, &decision, started, &result, rows);
  result
}

/// `r` / `w` / `rw` / `s`，服务端说不上来时是 `null`
#[tauri::command]
pub async fn neo4j_query_type(
  connection_string: String,
  database: Option<String>,
  query: String,
  timeout_ms: u64,
  registry: State<'_, EngineRegistries>,
) -> Result<Option<&'static str>, String> {
  let target = database.as_deref().unwrap_or("");
  let (decision, meta, started) = authorize_nosql_command(
    &registry,
    &connection_string,
    "neo4j_query_type",
    target,
    false,
    &query,
  )?;
  let pool = pool(&registry, &connection_string)?;
  let result = neo4j::query_type(
    pool,
    self::database(database),
    query.clone(),
    timeout(decision.clamp_timeout_ms(timeout_ms))?,
  )
  .await;
  emit_nosql_audit("neo4j_query_type", meta, &query, &decision, started, &result, None);
  result
}

#[tauri::command]
pub fn close_neo4j(connection_string: String, engines: State<'_, EngineRegistries>) -> bool {
  engines.remove_connection_meta(&connection_string);
  engines.neo4j.remove(&connection_string)
}
