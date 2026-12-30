//! MongoDB 连接上的命令。连接由 `test_connection` 登记，这里按不带口令的连接串取。
//!
//! 条件、排序、`_id` 都以 mongosh 写法的**文本**过来，在这里解析：解析器只有
//! 一份，报错的位置对着用户输入的那段文字。

use crate::commands::database_commands::{
  ImportPauseState, QueryCancellationState, TIMEOUT_OUT_OF_RANGE,
};
use crate::commands::{authorize_nosql_command, emit_nosql_audit};
use crate::services::audit_sink::{
  audit_sink, emit_audit_if_registered, AuditEvent, AuditEventInput, AuditOutcome,
};
use crate::services::csv_import::{ImportProgress, ImportSummary};
use crate::services::export_writer::{ExportProgress, ExportSummary};
use crate::services::mongo_command::{self, CommandPlan, CommandReply, CommandRisk};
use crate::services::mongo_shell;
use crate::services::mongodb::{
  self, CollectionEntry, ExtendedJson, FindRequest, ImportMode, MongoAggregatePage,
  MongoCollectionAnalysis, MongoCollectionStructure, MongoFindPage, UpdateManyResult,
  DEFAULT_MONGO_SAMPLE_SIZE, MONGO_NOT_CONNECTED,
};
use crate::services::policy_gate::{
  authorize_if_registered, policy_gate, ExecutionSurface, PolicyAction, PolicyRequest,
};
use crate::services::query_error::QueryError;
use crate::services::EngineRegistries;
use ::mongodb::Client;
use serde::Deserialize;
use std::sync::Arc;
use std::time::{Duration, Instant};
use tauri::ipc::Channel;
use tauri::State;
use tokio::sync::oneshot;

/// 一页最多多少个文档。与网格的 `MAX_UNVIRTUALIZED_ROWS` 同值，理由相同
const MAX_PAGE_SIZE: u64 = 200;

fn client(engines: &EngineRegistries, connection_string: &str) -> Result<Arc<Client>, String> {
  engines.mongo.get(connection_string).ok_or_else(|| MONGO_NOT_CONNECTED.to_string())
}

/// 与执行查询同一个范围（`execute_query`）
fn timeout(timeout_ms: u64) -> Result<Duration, String> {
  if !(100..=3_600_000).contains(&timeout_ms) {
    return Err(TIMEOUT_OUT_OF_RANGE.to_string());
  }
  Ok(Duration::from_millis(timeout_ms))
}

#[tauri::command]
pub async fn mongodb_list_collections(
  connection_string: String,
  registry: State<'_, EngineRegistries>,
) -> Result<Vec<CollectionEntry>, String> {
  let (decision, meta, started) = authorize_nosql_command(
    &registry,
    &connection_string,
    "mongodb_list_collections",
    "",
    false,
    "listCollections",
  )?;
  let client = client(&registry, &connection_string)?;
  let result = mongodb::list_collections(&client).await;
  let rows = result.as_ref().ok().map(|v| v.len() as u64);
  emit_nosql_audit(
    "mongodb_list_collections",
    meta,
    "listCollections",
    &decision,
    started,
    &result,
    rows,
  );
  result
}

#[tauri::command]
#[allow(clippy::too_many_arguments)]
pub async fn mongodb_find(
  connection_string: String,
  database: String,
  collection: String,
  filter: String,
  sort: String,
  skip: u64,
  limit: u64,
  timeout_ms: u64,
  registry: State<'_, EngineRegistries>,
) -> Result<MongoFindPage, String> {
  let ns = format!("{database}.{collection}");
  let (decision, meta, started) =
    authorize_nosql_command(&registry, &connection_string, "mongodb_find", &ns, false, &filter)?;
  let clamped_limit = (decision.clamp_row_limit(limit.clamp(1, MAX_PAGE_SIZE) as usize)) as u64;
  let clamped_timeout = decision.clamp_timeout_ms(timeout_ms);
  let request = FindRequest {
    filter: mongo_shell::parse_document(&filter).map_err(|error| error.to_string())?,
    sort: mongo_shell::parse_document(&sort).map_err(|error| error.to_string())?,
    skip,
    limit: clamped_limit,
    timeout: timeout(clamped_timeout)?,
  };
  let client = client(&registry, &connection_string)?;
  let result = mongodb::find(&client, &database, &collection, request).await;
  let rows = result.as_ref().ok().map(|page| page.documents.len() as u64);
  emit_nosql_audit("mongodb_find", meta, &filter, &decision, started, &result, rows);
  result
}

#[tauri::command]
pub async fn mongodb_count(
  connection_string: String,
  database: String,
  collection: String,
  filter: String,
  timeout_ms: u64,
  registry: State<'_, EngineRegistries>,
) -> Result<u64, String> {
  let ns = format!("{database}.{collection}");
  let (decision, meta, started) =
    authorize_nosql_command(&registry, &connection_string, "mongodb_count", &ns, false, &filter)?;
  let filter_doc = mongo_shell::parse_document(&filter).map_err(|error| error.to_string())?;
  let timeout = timeout(decision.clamp_timeout_ms(timeout_ms))?;
  let client = client(&registry, &connection_string)?;
  let result = mongodb::count(&client, &database, &collection, filter_doc, timeout).await;
  emit_nosql_audit("mongodb_count", meta, &filter, &decision, started, &result, None);
  result
}

/// 集合级 `$sample` 嵌套 Schema 漂移与存储/索引体检（AN4）
#[tauri::command]
#[allow(clippy::too_many_arguments)]
pub async fn mongodb_analyze_collection(
  connection_string: String,
  database: String,
  collection: String,
  filter: String,
  sample_size: Option<usize>,
  timeout_ms: u64,
  registry: State<'_, EngineRegistries>,
) -> Result<MongoCollectionAnalysis, String> {
  let ns = format!("{database}.{collection}");
  let (decision, meta, started) = authorize_nosql_command(
    &registry,
    &connection_string,
    "mongodb_analyze_collection",
    &ns,
    false,
    &filter,
  )?;
  let filter_doc = mongo_shell::parse_document(&filter).map_err(|error| error.to_string())?;
  let timeout = timeout(decision.clamp_timeout_ms(timeout_ms))?;
  let client = client(&registry, &connection_string)?;
  let result = mongodb::analyze_collection(
    &client,
    &database,
    &collection,
    filter_doc,
    sample_size.unwrap_or(DEFAULT_MONGO_SAMPLE_SIZE),
    timeout,
  )
  .await;
  emit_nosql_audit("mongodb_analyze_collection", meta, &filter, &decision, started, &result, None);
  result
}

/// 一个文档的完整内容，缩进写法。`id` 是网格那一行带着的 `_id` 写法
#[tauri::command]
pub async fn mongodb_document(
  connection_string: String,
  database: String,
  collection: String,
  id: String,
  timeout_ms: u64,
  registry: State<'_, EngineRegistries>,
) -> Result<Option<String>, String> {
  let ns = format!("{database}.{collection}");
  let (decision, meta, started) =
    authorize_nosql_command(&registry, &connection_string, "mongodb_document", &ns, false, &id)?;
  let id_val = mongo_shell::parse_value(&id).map_err(|error| error.to_string())?;
  let timeout = timeout(decision.clamp_timeout_ms(timeout_ms))?;
  let client = client(&registry, &connection_string)?;
  let result = mongodb::document_text(&client, &database, &collection, id_val, timeout).await;
  emit_nosql_audit("mongodb_document", meta, &id, &decision, started, &result, None);
  result
}

/// 整篇替换一个文档。`original` 是打开时拿到的那份文字（缩进写法），用来确认这期间
/// 没有别人改过它；`replacement` 是编辑框里的
#[tauri::command]
#[allow(clippy::too_many_arguments)]
pub async fn mongodb_replace_document(
  connection_string: String,
  database: String,
  collection: String,
  original: String,
  replacement: String,
  timeout_ms: u64,
  registry: State<'_, EngineRegistries>,
) -> Result<(), String> {
  let ns = format!("{database}.{collection}");
  let (decision, meta, started) = authorize_nosql_command(
    &registry,
    &connection_string,
    "mongodb_replace_document",
    &ns,
    true,
    &ns,
  )?;
  let original = mongo_shell::parse_document(&original).map_err(|error| error.to_string())?;
  let replacement = mongo_shell::parse_document(&replacement).map_err(|error| error.to_string())?;
  let timeout = timeout(decision.clamp_timeout_ms(timeout_ms))?;
  let client = client(&registry, &connection_string)?;
  let result =
    mongodb::replace_document(&client, &database, &collection, original, replacement, timeout)
      .await;
  emit_nosql_audit("mongodb_replace_document", meta, &ns, &decision, started, &result, Some(1));
  result
}

/// 插入一个文档，返回它的 `_id` 写法
#[tauri::command]
pub async fn mongodb_insert_document(
  connection_string: String,
  database: String,
  collection: String,
  document: String,
  timeout_ms: u64,
  registry: State<'_, EngineRegistries>,
) -> Result<String, String> {
  let ns = format!("{database}.{collection}");
  let (decision, meta, started) = authorize_nosql_command(
    &registry,
    &connection_string,
    "mongodb_insert_document",
    &ns,
    true,
    &ns,
  )?;
  let document = mongo_shell::parse_document(&document).map_err(|error| error.to_string())?;
  let timeout = timeout(decision.clamp_timeout_ms(timeout_ms))?;
  let client = client(&registry, &connection_string)?;
  let result = mongodb::insert_document(&client, &database, &collection, document, timeout).await;
  emit_nosql_audit("mongodb_insert_document", meta, &ns, &decision, started, &result, Some(1));
  result
}

#[tauri::command]
pub async fn mongodb_delete_document(
  connection_string: String,
  database: String,
  collection: String,
  id: String,
  timeout_ms: u64,
  registry: State<'_, EngineRegistries>,
) -> Result<(), String> {
  let ns = format!("{database}.{collection}");
  let (decision, meta, started) = authorize_nosql_command(
    &registry,
    &connection_string,
    "mongodb_delete_document",
    &ns,
    true,
    &ns,
  )?;
  let id = mongo_shell::parse_value(&id).map_err(|error| error.to_string())?;
  let timeout = timeout(decision.clamp_timeout_ms(timeout_ms))?;
  let client = client(&registry, &connection_string)?;
  let result = mongodb::delete_document(&client, &database, &collection, id, timeout).await;
  emit_nosql_audit("mongodb_delete_document", meta, &ns, &decision, started, &result, Some(1));
  result
}

/// 按条件改。`update` 是 mongosh 写法的文字：`$` 操作符的文档，或一条聚合管道
#[tauri::command]
#[allow(clippy::too_many_arguments)]
pub async fn mongodb_update_many(
  connection_string: String,
  database: String,
  collection: String,
  filter: String,
  update: String,
  timeout_ms: u64,
  registry: State<'_, EngineRegistries>,
) -> Result<UpdateManyResult, String> {
  let ns = format!("{database}.{collection}");
  let (decision, meta, started) = authorize_nosql_command(
    &registry,
    &connection_string,
    "mongodb_update_many",
    &ns,
    true,
    &filter,
  )?;
  let filter_doc = mongo_shell::parse_document(&filter).map_err(|error| error.to_string())?;
  let update = mongo_shell::parse_value(&update).map_err(|error| error.to_string())?;
  let timeout = timeout(decision.clamp_timeout_ms(timeout_ms))?;
  let client = client(&registry, &connection_string)?;
  let result =
    mongodb::update_many(&client, &database, &collection, filter_doc, update, timeout).await;
  let rows = result.as_ref().ok().map(|r| r.modified);
  emit_nosql_audit("mongodb_update_many", meta, &filter, &decision, started, &result, rows);
  result
}

#[tauri::command]
pub async fn mongodb_delete_many(
  connection_string: String,
  database: String,
  collection: String,
  filter: String,
  timeout_ms: u64,
  registry: State<'_, EngineRegistries>,
) -> Result<u64, String> {
  let ns = format!("{database}.{collection}");
  let (decision, meta, started) = authorize_nosql_command(
    &registry,
    &connection_string,
    "mongodb_delete_many",
    &ns,
    true,
    &filter,
  )?;
  let filter_doc = mongo_shell::parse_document(&filter).map_err(|error| error.to_string())?;
  let timeout = timeout(decision.clamp_timeout_ms(timeout_ms))?;
  let client = client(&registry, &connection_string)?;
  let result = mongodb::delete_many(&client, &database, &collection, filter_doc, timeout).await;
  let rows = result.as_ref().ok().copied();
  emit_nosql_audit("mongodb_delete_many", meta, &filter, &decision, started, &result, rows);
  result
}

/// 命令台：只解析与分级，不连库。前端据此按确认策略决定要不要先问
#[tauri::command]
pub fn mongodb_plan_command(command: String) -> Result<CommandPlan, String> {
  mongo_command::plan(&command).map(|(_, plan)| plan)
}

/// 命令台：跑一条命令。`command` 是 mongosh 写法的文档文字，第一个键是命令名
#[tauri::command]
pub async fn mongodb_run_command(
  connection_string: String,
  database: String,
  command: String,
  timeout_ms: u64,
  registry: State<'_, EngineRegistries>,
) -> Result<CommandReply, String> {
  let (command_doc, plan) = mongo_command::plan(&command)?;
  let is_write = plan.risk != CommandRisk::Read;
  let (decision, meta, started) = authorize_nosql_command(
    &registry,
    &connection_string,
    "mongodb_run_command",
    &database,
    is_write,
    &plan.name,
  )?;
  let timeout = timeout(decision.clamp_timeout_ms(timeout_ms))?;
  let client = client(&registry, &connection_string)?;
  let result = mongo_command::run(&client, &database, command_doc, timeout).await;
  emit_nosql_audit("mongodb_run_command", meta, &plan.name, &decision, started, &result, None);
  result
}

/// 跑一条只读的聚合管道，取一页。`pipeline` 是 mongosh 写法的数组文字
#[tauri::command]
#[allow(clippy::too_many_arguments)]
pub async fn mongodb_aggregate(
  connection_string: String,
  database: String,
  collection: String,
  pipeline: String,
  skip: u64,
  limit: u64,
  timeout_ms: u64,
  registry: State<'_, EngineRegistries>,
) -> Result<MongoAggregatePage, String> {
  let ns = format!("{database}.{collection}");
  let (decision, meta, started) = authorize_nosql_command(
    &registry,
    &connection_string,
    "mongodb_aggregate",
    &ns,
    false,
    &pipeline,
  )?;
  let parsed = mongo_shell::parse_value(&pipeline).map_err(|error| error.to_string())?;
  let stages = mongodb::parse_pipeline(parsed)?;
  let clamped_limit = (decision.clamp_row_limit(limit.min(MAX_PAGE_SIZE) as usize)) as u64;
  let timeout = timeout(decision.clamp_timeout_ms(timeout_ms))?;
  let client = client(&registry, &connection_string)?;
  let result =
    mongodb::aggregate(&client, &database, &collection, stages, skip, clamped_limit, timeout).await;
  let rows = result.as_ref().ok().map(|page| page.documents.len() as u64);
  emit_nosql_audit("mongodb_aggregate", meta, &pipeline, &decision, started, &result, rows);
  result
}

/// 集合的索引与选项（校验规则、上限、时序、视图定义）
#[tauri::command]
pub async fn mongodb_collection_structure(
  connection_string: String,
  database: String,
  collection: String,
  timeout_ms: u64,
  registry: State<'_, EngineRegistries>,
) -> Result<MongoCollectionStructure, String> {
  let ns = format!("{database}.{collection}");
  let (decision, meta, started) = authorize_nosql_command(
    &registry,
    &connection_string,
    "mongodb_collection_structure",
    &ns,
    false,
    &ns,
  )?;
  let timeout = timeout(decision.clamp_timeout_ms(timeout_ms))?;
  let client = client(&registry, &connection_string)?;
  let result = mongodb::collection_structure(&client, &database, &collection, timeout).await;
  emit_nosql_audit("mongodb_collection_structure", meta, &ns, &decision, started, &result, None);
  result
}

/// 建索引。键与选项都是 mongosh 写法的文字，即 `createIndex(keys, options)` 的两个参数
#[tauri::command]
#[allow(clippy::too_many_arguments)]
pub async fn mongodb_create_index(
  connection_string: String,
  database: String,
  collection: String,
  keys: String,
  options: String,
  timeout_ms: u64,
  registry: State<'_, EngineRegistries>,
) -> Result<String, String> {
  let ns = format!("{database}.{collection}");
  let (decision, meta, started) = authorize_nosql_command(
    &registry,
    &connection_string,
    "mongodb_create_index",
    &ns,
    true,
    &keys,
  )?;
  let keys_doc = mongo_shell::parse_document(&keys).map_err(|error| error.to_string())?;
  let options = mongo_shell::parse_document(&options).map_err(|error| error.to_string())?;
  let timeout = timeout(decision.clamp_timeout_ms(timeout_ms))?;
  let client = client(&registry, &connection_string)?;
  let result =
    mongodb::create_index(&client, &database, &collection, keys_doc, options, timeout).await;
  emit_nosql_audit("mongodb_create_index", meta, &keys, &decision, started, &result, None);
  result
}

#[tauri::command]
pub async fn mongodb_drop_index(
  connection_string: String,
  database: String,
  collection: String,
  name: String,
  timeout_ms: u64,
  registry: State<'_, EngineRegistries>,
) -> Result<(), String> {
  let ns = format!("{database}.{collection}");
  let (decision, meta, started) =
    authorize_nosql_command(&registry, &connection_string, "mongodb_drop_index", &ns, true, &name)?;
  let timeout = timeout(decision.clamp_timeout_ms(timeout_ms))?;
  let client = client(&registry, &connection_string)?;
  let result = mongodb::drop_index(&client, &database, &collection, &name, timeout).await;
  emit_nosql_audit("mongodb_drop_index", meta, &name, &decision, started, &result, None);
  result
}

/// 修改索引属性（`collMod`：隐藏/取消隐藏或调整 TTL `expireAfterSeconds`，拒绝修改 `_id_`）
#[tauri::command]
#[allow(clippy::too_many_arguments)]
pub async fn mongodb_modify_index(
  connection_string: String,
  database: String,
  collection: String,
  name: String,
  hidden: Option<bool>,
  expire_after_seconds: Option<i64>,
  timeout_ms: u64,
  registry: State<'_, EngineRegistries>,
) -> Result<(), String> {
  let ns = format!("{database}.{collection}");
  let (decision, meta, started) = authorize_nosql_command(
    &registry,
    &connection_string,
    "mongodb_modify_index",
    &ns,
    true,
    &name,
  )?;
  let timeout = timeout(decision.clamp_timeout_ms(timeout_ms))?;
  let client = client(&registry, &connection_string)?;
  let result = mongodb::modify_index(
    &client,
    &database,
    &collection,
    &name,
    hidden,
    expire_after_seconds,
    timeout,
  )
  .await;
  emit_nosql_audit("mongodb_modify_index", meta, &name, &decision, started, &result, None);
  result
}

/// 执行计划。给了 `pipeline` 就看这条管道，否则看条件与排序
#[tauri::command]
#[allow(clippy::too_many_arguments)]
pub async fn mongodb_explain(
  connection_string: String,
  database: String,
  collection: String,
  filter: String,
  sort: String,
  pipeline: Option<String>,
  timeout_ms: u64,
  registry: State<'_, EngineRegistries>,
) -> Result<mongodb::MongoExplain, String> {
  let ns = format!("{database}.{collection}");
  let detail = pipeline.as_deref().unwrap_or(&filter).to_string();
  let (decision, meta, started) =
    authorize_nosql_command(&registry, &connection_string, "mongodb_explain", &ns, false, &detail)?;
  let target = match pipeline {
    Some(pipeline) => {
      let pipeline = mongo_shell::parse_value(&pipeline).map_err(|error| error.to_string())?;
      mongodb::ExplainTarget::Aggregate { pipeline: mongodb::parse_pipeline(pipeline)? }
    }
    None => mongodb::ExplainTarget::Find {
      filter: mongo_shell::parse_document(&filter).map_err(|error| error.to_string())?,
      sort: mongo_shell::parse_document(&sort).map_err(|error| error.to_string())?,
    },
  };
  let timeout = timeout(decision.clamp_timeout_ms(timeout_ms))?;
  let client = client(&registry, &connection_string)?;
  let result = mongodb::explain(&client, &database, &collection, target, timeout).await;
  emit_nosql_audit("mongodb_explain", meta, &detail, &decision, started, &result, None);
  result
}

/// 建集合。选项是 mongosh 写法的文字，即 `createCollection(name, options)` 的第二个参数
#[tauri::command]
pub async fn mongodb_create_collection(
  connection_string: String,
  database: String,
  collection: String,
  options: String,
  timeout_ms: u64,
  registry: State<'_, EngineRegistries>,
) -> Result<(), String> {
  let ns = format!("{database}.{collection}");
  let (decision, meta, started) = authorize_nosql_command(
    &registry,
    &connection_string,
    "mongodb_create_collection",
    &ns,
    true,
    &ns,
  )?;
  let options = mongo_shell::parse_document(&options).map_err(|error| error.to_string())?;
  let timeout = timeout(decision.clamp_timeout_ms(timeout_ms))?;
  let client = client(&registry, &connection_string)?;
  let result = mongodb::create_collection(&client, &database, &collection, options, timeout).await;
  emit_nosql_audit("mongodb_create_collection", meta, &ns, &decision, started, &result, None);
  result
}

#[tauri::command]
pub async fn mongodb_drop_collection(
  connection_string: String,
  database: String,
  collection: String,
  timeout_ms: u64,
  registry: State<'_, EngineRegistries>,
) -> Result<(), String> {
  let ns = format!("{database}.{collection}");
  let (decision, meta, started) = authorize_nosql_command(
    &registry,
    &connection_string,
    "mongodb_drop_collection",
    &ns,
    true,
    &ns,
  )?;
  let timeout = timeout(decision.clamp_timeout_ms(timeout_ms))?;
  let client = client(&registry, &connection_string)?;
  let result = mongodb::drop_collection(&client, &database, &collection, timeout).await;
  emit_nosql_audit("mongodb_drop_collection", meta, &ns, &decision, started, &result, None);
  result
}

/// 断开时去掉登记。`Client` 的最后一个引用没了，池子里的连接随之关闭
#[tauri::command]
pub fn close_mongodb(connection_string: String, engines: State<'_, EngineRegistries>) -> bool {
  engines.remove_connection_meta(&connection_string);
  engines.mongo.remove(&connection_string)
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MongoExportRequest {
  connection_string: String,
  export_id: String,
  database: String,
  collection: String,
  #[serde(default)]
  filter: String,
  #[serde(default)]
  sort: String,
  #[serde(default)]
  pipeline: Option<String>,
  format: ExtendedJson,
  #[serde(default)]
  json_array: bool,
  path: String,
}

/// 按条件与排序或只读聚合管道导出全部文档（支持 NDJSON 与 `--jsonArray`）。
/// 取消与 SQL 的导出共用 `cancel_export`：同一张登记表、同一个「已取消」的码，任务面板不用分两套
#[tauri::command]
pub async fn mongodb_export_to_file(
  request: MongoExportRequest,
  on_progress: Channel<ExportProgress>,
  registry: State<'_, EngineRegistries>,
  cancellation_state: State<'_, QueryCancellationState>,
) -> Result<ExportSummary, QueryError> {
  let started = Instant::now();
  crate::services::path_guard::refuse_reserved_path(std::path::Path::new(&request.path))
    .map_err(QueryError::message)?;
  let policy_conn = if policy_gate().is_some() || audit_sink().is_some() {
    registry.connection_meta(&request.connection_string)
  } else {
    None
  };
  let subject = format!("{}.{}", request.database, request.collection);
  let decision = authorize_if_registered(|| PolicyRequest {
    surface: ExecutionSurface::Gui,
    connection: policy_conn.clone(),
    action: PolicyAction::DataExport { query: subject.clone(), format: "mongodb_json".to_string() },
  })
  .map_err(|denial| {
    let denial_code = denial.code.clone();
    let denial_message = denial.message.clone();
    let policy_version = denial.policy_version.clone();
    emit_audit_if_registered(|| {
      AuditEvent::build(AuditEventInput {
        surface: ExecutionSurface::Gui,
        action: "mongodb_export",
        connection: policy_conn.clone(),
        subject: &subject,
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
    denial.into_query_error()
  })?;
  let pipeline = match request.pipeline.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
    Some(text) => {
      let parsed =
        mongo_shell::parse_value(text).map_err(|error| QueryError::message(error.to_string()))?;
      Some(mongodb::parse_pipeline(parsed).map_err(QueryError::message)?)
    }
    None => None,
  };
  let (filter, sort) = if pipeline.is_none() {
    let filter = mongo_shell::parse_document(&request.filter)
      .map_err(|error| QueryError::message(error.to_string()))?;
    let sort = mongo_shell::parse_document(&request.sort)
      .map_err(|error| QueryError::message(error.to_string()))?;
    (filter, sort)
  } else {
    (Default::default(), Default::default())
  };
  let client = client(&registry, &request.connection_string).map_err(QueryError::message)?;

  let mut receiver =
    cancellation_state.register(&request.export_id).await.map_err(QueryError::message)?;
  let mut report = |progress| {
    on_progress.send(progress).ok();
  };
  let mut cancelled = || !matches!(receiver.try_recv(), Err(oneshot::error::TryRecvError::Empty));
  let result = match pipeline {
    Some(stages) => {
      mongodb::export_aggregate_to_file(
        &client,
        &request.database,
        &request.collection,
        stages,
        request.format,
        request.json_array,
        std::path::Path::new(&request.path),
        &mut report,
        &mut cancelled,
      )
      .await
    }
    None => {
      mongodb::export_to_file(
        &client,
        &request.database,
        &request.collection,
        filter,
        sort,
        request.format,
        request.json_array,
        std::path::Path::new(&request.path),
        &mut report,
        &mut cancelled,
      )
      .await
    }
  };
  cancellation_state.finish(&request.export_id).await;
  emit_audit_if_registered(|| {
    let (outcome, error_code, error_message, row_count, byte_count) = match &result {
      Ok(summary) => {
        (AuditOutcome::Ok, None, None, Some(summary.rows_written), Some(summary.bytes_written))
      }
      Err(error) if error.code.as_deref() == Some(crate::services::EXPORT_CANCELLED_CODE) => {
        (AuditOutcome::Cancelled, error.code.clone(), Some(error.message.clone()), None, None)
      }
      Err(error) => {
        (AuditOutcome::Error, error.code.clone(), Some(error.message.clone()), None, None)
      }
    };
    AuditEvent::build(AuditEventInput {
      surface: ExecutionSurface::Gui,
      action: "mongodb_export",
      connection: policy_conn,
      subject: &subject,
      statement_count: 1,
      outcome,
      error_code,
      error_message,
      row_count,
      byte_count,
      elapsed_ms: started.elapsed().as_millis() as u64,
      approval_id: decision.approval_id.clone(),
      policy_version: decision.policy_version.clone(),
      masked: false,
    })
  });
  result
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MongoImportRequest {
  connection_string: String,
  import_id: String,
  database: String,
  collection: String,
  mode: ImportMode,
  path: String,
  #[serde(default)]
  approval_token: Option<String>,
}

/// 把一个 mongoexport 格式的文件导入集合。取消、暂停与 CSV 导入共用
/// `cancel_import` / `set_import_paused`
#[tauri::command]
pub async fn mongodb_import_file(
  request: MongoImportRequest,
  on_progress: Channel<ImportProgress>,
  registry: State<'_, EngineRegistries>,
  cancellation_state: State<'_, QueryCancellationState>,
  pause_state: State<'_, ImportPauseState>,
) -> Result<ImportSummary, QueryError> {
  let started = Instant::now();
  crate::services::path_guard::refuse_reserved_path(std::path::Path::new(&request.path))
    .map_err(QueryError::message)?;
  let policy_conn = if policy_gate().is_some() || audit_sink().is_some() {
    registry.connection_meta(&request.connection_string)
  } else {
    None
  };
  let target = format!("{}.{}", request.database, request.collection);
  let decision = authorize_if_registered(|| PolicyRequest {
    surface: ExecutionSurface::Gui,
    connection: policy_conn.clone(),
    action: PolicyAction::DataImport {
      target: target.clone(),
      approval_token: request.approval_token.clone(),
    },
  })
  .map_err(|denial| {
    let denial_code = denial.code.clone();
    let denial_message = denial.message.clone();
    let policy_version = denial.policy_version.clone();
    emit_audit_if_registered(|| {
      AuditEvent::build(AuditEventInput {
        surface: ExecutionSurface::Gui,
        action: "mongodb_import",
        connection: policy_conn.clone(),
        subject: &target,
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
    denial.into_query_error()
  })?;
  let client = client(&registry, &request.connection_string).map_err(QueryError::message)?;
  let mut receiver =
    cancellation_state.register(&request.import_id).await.map_err(QueryError::message)?;
  let mut report = |progress| {
    on_progress.send(progress).ok();
  };
  let mut cancelled = || !matches!(receiver.try_recv(), Err(oneshot::error::TryRecvError::Empty));
  let mut paused = || pause_state.paused_now(&request.import_id);
  let result = mongodb::import_from_file(
    &client,
    &request.database,
    &request.collection,
    request.mode,
    std::path::Path::new(&request.path),
    &mut report,
    &mut cancelled,
    &mut paused,
  )
  .await;
  cancellation_state.finish(&request.import_id).await;
  pause_state.set(&request.import_id, false).await;
  emit_audit_if_registered(|| {
    let (outcome, error_code, error_message, row_count) = match &result {
      Ok(summary) if summary.cancelled => {
        (AuditOutcome::Cancelled, None, None, Some(summary.rows_inserted))
      }
      Ok(summary) => (AuditOutcome::Ok, None, None, Some(summary.rows_inserted)),
      Err(error) => (AuditOutcome::Error, error.code.clone(), Some(error.message.clone()), None),
    };
    AuditEvent::build(AuditEventInput {
      surface: ExecutionSurface::Gui,
      action: "mongodb_import",
      connection: policy_conn,
      subject: &target,
      statement_count: 1,
      outcome,
      error_code,
      error_message,
      row_count,
      byte_count: None,
      elapsed_ms: started.elapsed().as_millis() as u64,
      approval_id: decision.approval_id.clone(),
      policy_version: decision.policy_version.clone(),
      masked: false,
    })
  });
  result
}
