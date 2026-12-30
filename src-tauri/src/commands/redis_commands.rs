//! Redis 连接上的命令。连接由 `test_connection` 登记，这里按不带口令的连接串取。
//!
//! 键以 base64 过来（`RedisBytes::raw`）：键是字节串，界面上那份文字可能是转义过的。

use crate::commands::database_commands::TIMEOUT_OUT_OF_RANGE;
use crate::commands::{authorize_nosql_command, emit_nosql_audit};
use crate::services::redis::{
  self, ElementChange, KeyChange, KeyspaceEntry, NewKey, RedisAnalysisState, RedisKeyspaceAnalysis,
  RedisKeyspaceAnalysisRequest, RedisPool, RedisReply, RedisValue, ScanPage, ScanRequest,
  ValueRequest, DEFAULT_REDIS_ANALYSIS_SAMPLE, MAX_REDIS_ANALYSIS_SAMPLE, REDIS_NOT_CONNECTED,
};
use crate::services::EngineRegistries;
use std::sync::Arc;
use std::time::Duration;
use tauri::State;

/// 一页最多多少个键或元素。与网格的 `MAX_UNVIRTUALIZED_ROWS` 同值，理由相同
const MAX_PAGE_SIZE: u64 = 200;

fn pool(engines: &EngineRegistries, connection_string: &str) -> Result<Arc<RedisPool>, String> {
  engines.redis.get(connection_string).ok_or_else(|| REDIS_NOT_CONNECTED.to_string())
}

/// 与执行查询同一个范围（`execute_query`）
fn timeout(timeout_ms: u64) -> Result<Duration, String> {
  if !(100..=3_600_000).contains(&timeout_ms) {
    return Err(TIMEOUT_OUT_OF_RANGE.to_string());
  }
  Ok(Duration::from_millis(timeout_ms))
}

/// 保守白名单：严格只读且无管理副作用的 Redis 单词命令；其余命令一律按写操作送策略门禁。
fn is_strict_redis_read_command(verb: &str) -> bool {
  matches!(
    verb.to_ascii_uppercase().as_str(),
    "GET"
      | "MGET"
      | "HGET"
      | "HMGET"
      | "HGETALL"
      | "HKEYS"
      | "HVALS"
      | "HLEN"
      | "HEXISTS"
      | "LRANGE"
      | "LLEN"
      | "LINDEX"
      | "SMEMBERS"
      | "SCARD"
      | "SISMEMBER"
      | "ZRANGE"
      | "ZREVRANGE"
      | "ZCARD"
      | "ZSCORE"
      | "ZRANK"
      | "ZCOUNT"
      | "TTL"
      | "PTTL"
      | "TYPE"
      | "EXISTS"
      | "DBSIZE"
      | "INFO"
      | "PING"
      | "ECHO"
      | "TIME"
      | "STRLEN"
      | "GETRANGE"
      | "SCAN"
      | "HSCAN"
      | "SSCAN"
      | "ZSCAN"
      | "XLEN"
      | "XRANGE"
      | "XREVRANGE"
  )
}

#[tauri::command]
pub async fn redis_list_keyspaces(
  connection_string: String,
  registry: State<'_, EngineRegistries>,
) -> Result<Vec<KeyspaceEntry>, String> {
  let (decision, meta, started) = authorize_nosql_command(
    &registry,
    &connection_string,
    "redis_list_keyspaces",
    "",
    false,
    "INFO keyspace",
  )?;
  let pool = pool(&registry, &connection_string)?;
  let result = redis::list_keyspaces(&pool).await;
  emit_nosql_audit(
    "redis_list_keyspaces",
    meta,
    "INFO keyspace",
    &decision,
    started,
    &result,
    None,
  );
  result
}

#[tauri::command]
#[allow(clippy::too_many_arguments)]
pub async fn redis_scan(
  connection_string: String,
  database: i64,
  pattern: String,
  cursor: String,
  kind: Option<String>,
  page: u64,
  timeout_ms: u64,
  registry: State<'_, EngineRegistries>,
) -> Result<ScanPage, String> {
  let db_target = format!("db{database}");
  let (decision, meta, started) = authorize_nosql_command(
    &registry,
    &connection_string,
    "redis_scan",
    &db_target,
    false,
    &pattern,
  )?;
  let clamped_page = decision.clamp_row_limit(page.clamp(1, MAX_PAGE_SIZE) as usize);
  let request = ScanRequest {
    database,
    // 空的模式就是全部；`SCAN MATCH ""` 什么也匹配不到
    pattern: if pattern.is_empty() { "*".to_string() } else { pattern.clone() },
    cursor,
    kind: kind.filter(|kind| !kind.is_empty()),
    page: clamped_page,
    timeout: timeout(decision.clamp_timeout_ms(timeout_ms))?,
  };
  let pool = pool(&registry, &connection_string)?;
  let result = redis::scan(&pool, request).await;
  let rows = result.as_ref().ok().map(|p| p.keys.len() as u64);
  emit_nosql_audit("redis_scan", meta, &pattern, &decision, started, &result, rows);
  result
}

/// 非阻塞抽样体检（AN3）：返回受时间与样本数双重保护的 Key 列表（类型、TTL、内存与元素长度）
#[tauri::command]
#[allow(clippy::too_many_arguments)]
pub async fn redis_analyze_keyspace(
  connection_string: String,
  database: i64,
  pattern: Option<String>,
  sample_limit: Option<usize>,
  timeout_ms: Option<u64>,
  request_id: Option<String>,
  registry: State<'_, EngineRegistries>,
  analysis_state: State<'_, RedisAnalysisState>,
) -> Result<RedisKeyspaceAnalysis, String> {
  let db_target = format!("db{database}");
  let pat = pattern.clone().unwrap_or_else(|| "*".to_string());
  let (decision, meta, started) = authorize_nosql_command(
    &registry,
    &connection_string,
    "redis_analyze_keyspace",
    &db_target,
    false,
    &pat,
  )?;
  let pool = pool(&registry, &connection_string)?;
  let timeout_dur = timeout(decision.clamp_timeout_ms(timeout_ms.unwrap_or(15_000)))?;
  let limit =
    sample_limit.unwrap_or(DEFAULT_REDIS_ANALYSIS_SAMPLE).clamp(1, MAX_REDIS_ANALYSIS_SAMPLE);
  let req_id = request_id.unwrap_or_default();
  let cancel = if req_id.is_empty() {
    Arc::new(std::sync::atomic::AtomicBool::new(false))
  } else {
    analysis_state.register(&req_id)
  };
  let result = redis::analyze_keyspace(
    &pool,
    RedisKeyspaceAnalysisRequest {
      database,
      pattern: pat.clone(),
      sample_limit: limit,
      timeout: timeout_dur,
    },
    cancel,
  )
  .await;
  if !req_id.is_empty() {
    analysis_state.finish(&req_id);
  }
  emit_nosql_audit("redis_analyze_keyspace", meta, &pat, &decision, started, &result, None);
  result
}

/// 协作取消正在进行的 Redis 空间抽样体检
#[tauri::command]
pub fn redis_cancel_analysis(
  request_id: String,
  analysis_state: State<'_, RedisAnalysisState>,
) -> bool {
  analysis_state.cancel(&request_id)
}

#[tauri::command]
#[allow(clippy::too_many_arguments)]
pub async fn redis_read_value(
  connection_string: String,
  database: i64,
  key: String,
  position: Option<String>,
  page: u64,
  timeout_ms: u64,
  registry: State<'_, EngineRegistries>,
) -> Result<RedisValue, String> {
  let db_target = format!("db{database}");
  let (decision, meta, started) = authorize_nosql_command(
    &registry,
    &connection_string,
    "redis_read_value",
    &db_target,
    false,
    "GET",
  )?;
  let request = ValueRequest {
    database,
    key: redis::decode_key(&key)?,
    position,
    page: (decision.clamp_row_limit(page.clamp(1, MAX_PAGE_SIZE) as usize)) as u64,
    timeout: timeout(decision.clamp_timeout_ms(timeout_ms))?,
  };
  let pool = pool(&registry, &connection_string)?;
  let result = redis::read_value(&pool, request).await;
  emit_nosql_audit("redis_read_value", meta, "GET", &decision, started, &result, None);
  result
}

/// 命令行：参数是前端拆好的字节串（base64），见 `redis::execute`
#[tauri::command]
pub async fn redis_execute(
  connection_string: String,
  database: i64,
  arguments: Vec<String>,
  timeout_ms: u64,
  registry: State<'_, EngineRegistries>,
) -> Result<RedisReply, String> {
  let arguments =
    arguments.iter().map(|argument| redis::decode_key(argument)).collect::<Result<Vec<_>, _>>()?;
  let verb = arguments
    .first()
    .map(|bytes| String::from_utf8_lossy(bytes).trim().to_string())
    .unwrap_or_default();
  let is_write = !is_strict_redis_read_command(&verb);
  let db_target = format!("db{database}");
  let (decision, meta, started) = authorize_nosql_command(
    &registry,
    &connection_string,
    "redis_execute",
    &db_target,
    is_write,
    &verb,
  )?;
  let timeout = timeout(decision.clamp_timeout_ms(timeout_ms))?;
  let pool = pool(&registry, &connection_string)?;
  let result = redis::execute(&pool, database, arguments, timeout).await;
  emit_nosql_audit("redis_execute", meta, &verb, &decision, started, &result, None);
  result
}

/// 界面上对一个键做的事，字节串都是 base64
#[derive(serde::Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum KeyChangeRequest {
  Delete,
  Rename {
    to: String,
  },
  #[serde(rename_all = "camelCase")]
  Expire {
    ttl_ms: Option<u64>,
  },
  SetString {
    expected: String,
    value: String,
  },
}

#[tauri::command]
pub async fn redis_change_key(
  connection_string: String,
  database: i64,
  key: String,
  change: KeyChangeRequest,
  timeout_ms: u64,
  registry: State<'_, EngineRegistries>,
) -> Result<(), String> {
  let db_target = format!("db{database}");
  let (decision, meta, started) = authorize_nosql_command(
    &registry,
    &connection_string,
    "redis_change_key",
    &db_target,
    true,
    "CHANGE_KEY",
  )?;
  let change = match change {
    KeyChangeRequest::Delete => KeyChange::Delete,
    KeyChangeRequest::Rename { to } => KeyChange::Rename { to: redis::decode_key(&to)? },
    KeyChangeRequest::Expire { ttl_ms } => KeyChange::Expire { ttl_ms },
    KeyChangeRequest::SetString { expected, value } => KeyChange::SetString {
      expected: redis::decode_key(&expected)?,
      value: redis::decode_key(&value)?,
    },
  };
  let key = redis::decode_key(&key)?;
  let timeout = timeout(decision.clamp_timeout_ms(timeout_ms))?;
  let pool = pool(&registry, &connection_string)?;
  let result = redis::change_key(&pool, database, key, change, timeout).await;
  emit_nosql_audit("redis_change_key", meta, "CHANGE_KEY", &decision, started, &result, Some(1));
  result
}

/// 改一个值里的元素，字节串都是 base64
#[derive(serde::Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum ElementChangeRequest {
  HashSet { field: String, expected: Option<String>, value: String },
  HashDelete { field: String },
  ListSet { index: i64, expected: String, value: String },
  ListDelete { index: i64, expected: String },
  ListPush { value: String, head: bool },
  SetAdd { member: String },
  SetDelete { member: String },
  ZsetSet { member: String, expected: Option<String>, score: String },
  ZsetDelete { member: String },
  StreamAdd { fields: Vec<(String, String)> },
  StreamDelete { id: String },
}

impl ElementChangeRequest {
  fn decode(self) -> Result<ElementChange, String> {
    use redis::decode_key as bytes;
    Ok(match self {
      Self::HashSet { field, expected, value } => ElementChange::HashSet {
        field: bytes(&field)?,
        expected: expected.map(|expected| bytes(&expected)).transpose()?,
        value: bytes(&value)?,
      },
      Self::HashDelete { field } => ElementChange::HashDelete { field: bytes(&field)? },
      Self::ListSet { index, expected, value } => {
        ElementChange::ListSet { index, expected: bytes(&expected)?, value: bytes(&value)? }
      }
      Self::ListDelete { index, expected } => {
        ElementChange::ListDelete { index, expected: bytes(&expected)? }
      }
      Self::ListPush { value, head } => ElementChange::ListPush { value: bytes(&value)?, head },
      Self::SetAdd { member } => ElementChange::SetAdd { member: bytes(&member)? },
      Self::SetDelete { member } => ElementChange::SetDelete { member: bytes(&member)? },
      Self::ZsetSet { member, expected, score } => {
        ElementChange::ZsetSet { member: bytes(&member)?, expected, score }
      }
      Self::ZsetDelete { member } => ElementChange::ZsetDelete { member: bytes(&member)? },
      Self::StreamAdd { fields } => ElementChange::StreamAdd {
        fields: fields
          .into_iter()
          .map(|(field, value)| Ok((bytes(&field)?, bytes(&value)?)))
          .collect::<Result<_, String>>()?,
      },
      Self::StreamDelete { id } => ElementChange::StreamDelete { id },
    })
  }
}

#[tauri::command]
pub async fn redis_change_element(
  connection_string: String,
  database: i64,
  key: String,
  change: ElementChangeRequest,
  timeout_ms: u64,
  registry: State<'_, EngineRegistries>,
) -> Result<(), String> {
  let db_target = format!("db{database}");
  let (decision, meta, started) = authorize_nosql_command(
    &registry,
    &connection_string,
    "redis_change_element",
    &db_target,
    true,
    "CHANGE_ELEMENT",
  )?;
  let change = change.decode()?;
  let key = redis::decode_key(&key)?;
  let timeout = timeout(decision.clamp_timeout_ms(timeout_ms))?;
  let pool = pool(&registry, &connection_string)?;
  let result = redis::change_element(&pool, database, key, change, timeout).await;
  emit_nosql_audit(
    "redis_change_element",
    meta,
    "CHANGE_ELEMENT",
    &decision,
    started,
    &result,
    Some(1),
  );
  result
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NewKeyRequest {
  key: String,
  kind: String,
  first: String,
  second: String,
  ttl_ms: Option<u64>,
}

#[tauri::command]
pub async fn redis_create_key(
  connection_string: String,
  database: i64,
  request: NewKeyRequest,
  timeout_ms: u64,
  registry: State<'_, EngineRegistries>,
) -> Result<(), String> {
  let db_target = format!("db{database}");
  let (decision, meta, started) = authorize_nosql_command(
    &registry,
    &connection_string,
    "redis_create_key",
    &db_target,
    true,
    &request.kind,
  )?;
  let new_key = NewKey {
    kind: request.kind.clone(),
    first: redis::decode_key(&request.first)?,
    second: redis::decode_key(&request.second)?,
    ttl_ms: request.ttl_ms,
  };
  let key = redis::decode_key(&request.key)?;
  let timeout = timeout(decision.clamp_timeout_ms(timeout_ms))?;
  let pool = pool(&registry, &connection_string)?;
  let result = redis::create_key(&pool, database, key, new_key, timeout).await;
  emit_nosql_audit("redis_create_key", meta, &request.kind, &decision, started, &result, Some(1));
  result
}

/// 断开时去掉登记。最后一个引用没了，各库号上的连接随之关闭
#[tauri::command]
pub fn close_redis(connection_string: String, engines: State<'_, EngineRegistries>) -> bool {
  engines.remove_connection_meta(&connection_string);
  engines.redis.remove(&connection_string)
}

#[cfg(test)]
mod tests {
  use super::*;

  /// 前端 `RedisValueTable` 发的就是这个形状：字段与值成对、都是 base64
  #[test]
  fn stream_changes_decode_from_the_frontend_shape() {
    let request: ElementChangeRequest = serde_json::from_value(serde_json::json!({
      "kind": "streamAdd",
      "fields": [["dXNlcg==", "YW5u"], ["cmF3", "/wA="]]
    }))
    .expect("streamAdd");
    let Ok(ElementChange::StreamAdd { fields }) = request.decode() else {
      panic!("not a stream add");
    };
    assert_eq!(fields, [(b"user".to_vec(), b"ann".to_vec()), (b"raw".to_vec(), vec![0xff, 0x00])]);

    let request: ElementChangeRequest =
      serde_json::from_value(serde_json::json!({ "kind": "streamDelete", "id": "1-1" }))
        .expect("streamDelete");
    assert!(matches!(request.decode(), Ok(ElementChange::StreamDelete { id }) if id == "1-1"));
  }
}
