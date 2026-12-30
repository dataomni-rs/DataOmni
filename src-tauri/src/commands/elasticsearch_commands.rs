//! Elasticsearch 连接上的命令。连接由 `test_connection` 登记，这里按不带口令的连接串取。

use crate::commands::database_commands::TIMEOUT_OUT_OF_RANGE;
use crate::commands::{authorize_nosql_command, emit_nosql_audit};
use crate::services::elasticsearch::{
  self, EsObject, EsPool, EsRequest, EsResponse, ES_NOT_CONNECTED,
};
use crate::services::EngineRegistries;
use std::sync::Arc;
use std::time::Duration;
use tauri::State;

fn pool(engines: &EngineRegistries, connection_string: &str) -> Result<Arc<EsPool>, String> {
  engines.es.get(connection_string).ok_or_else(|| ES_NOT_CONNECTED.to_string())
}

/// 与执行查询同一个范围（`execute_query`）
fn timeout(timeout_ms: u64) -> Result<Duration, String> {
  if !(100..=3_600_000).contains(&timeout_ms) {
    return Err(TIMEOUT_OUT_OF_RANGE.to_string());
  }
  Ok(Duration::from_millis(timeout_ms))
}

fn is_es_read_request(method: &str, path: &str) -> bool {
  let path_no_query = path.split('?').next().unwrap_or(path).trim_end_matches('/');
  let last_segment = path_no_query.rsplit('/').next().unwrap_or("");
  match method.to_ascii_uppercase().as_str() {
    "GET" | "HEAD" => {
      !matches!(last_segment, "_refresh" | "_flush" | "_forcemerge" | "_cache")
        && !path_no_query.contains("/_cache/clear")
    }
    "POST" => {
      matches!(last_segment, "_search" | "_count" | "_msearch" | "_mget" | "_explain" | "_analyze")
    }
    _ => false,
  }
}

#[tauri::command]
pub async fn elasticsearch_list_objects(
  connection_string: String,
  timeout_ms: u64,
  engines: State<'_, EngineRegistries>,
) -> Result<Vec<EsObject>, String> {
  let (decision, meta, started) = authorize_nosql_command(
    &engines,
    &connection_string,
    "elasticsearch_list_objects",
    "",
    false,
    "GET /_cat/indices",
  )?;
  let pool = pool(&engines, &connection_string)?;
  let result =
    elasticsearch::list_objects(pool, timeout(decision.clamp_timeout_ms(timeout_ms))?).await;
  emit_nosql_audit(
    "elasticsearch_list_objects",
    meta,
    "GET /_cat/indices",
    &decision,
    started,
    &result,
    None,
  );
  result
}

#[tauri::command]
pub async fn elasticsearch_run(
  connection_string: String,
  method: String,
  path: String,
  body: Option<String>,
  ndjson: bool,
  timeout_ms: u64,
  engines: State<'_, EngineRegistries>,
) -> Result<EsResponse, String> {
  let detail = format!("{method} {path}");
  let is_write = !is_es_read_request(&method, &path);
  let (decision, meta, started) = authorize_nosql_command(
    &engines,
    &connection_string,
    "elasticsearch_run",
    &path,
    is_write,
    &detail,
  )?;
  let request = EsRequest {
    method,
    path,
    body,
    ndjson,
    timeout: timeout(decision.clamp_timeout_ms(timeout_ms))?,
  };
  let pool = pool(&engines, &connection_string)?;
  let result = elasticsearch::run(pool, request).await;
  emit_nosql_audit("elasticsearch_run", meta, &detail, &decision, started, &result, None);
  result
}

#[tauri::command]
pub fn close_elasticsearch(
  connection_string: String,
  engines: State<'_, EngineRegistries>,
) -> bool {
  engines.remove_connection_meta(&connection_string);
  engines.es.remove(&connection_string)
}
