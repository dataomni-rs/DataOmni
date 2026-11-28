//! MongoDB 连接上的命令。连接由 `test_connection` 登记，这里按不带口令的连接串取。
//!
//! 条件、排序、`_id` 都以 mongosh 写法的**文本**过来，在这里解析：解析器只有
//! 一份，报错的位置对着用户输入的那段文字。

use crate::commands::database_commands::{
  ImportPauseState, QueryCancellationState, TIMEOUT_OUT_OF_RANGE,
};
use crate::services::csv_import::{ImportProgress, ImportSummary};
use crate::services::export_writer::{ExportProgress, ExportSummary};
use crate::services::mongo_command::{self, CommandPlan, CommandReply};
use crate::services::mongo_shell;
use crate::services::mongodb::{
  self, CollectionEntry, ExtendedJson, FindRequest, ImportMode, MongoAggregatePage,
  MongoCollectionAnalysis, MongoCollectionStructure, MongoFindPage, UpdateManyResult,
  DEFAULT_MONGO_SAMPLE_SIZE, MONGO_NOT_CONNECTED,
};
use crate::services::query_error::QueryError;
use crate::services::EngineRegistries;
use ::mongodb::Client;
use serde::Deserialize;
use std::sync::Arc;
use std::time::Duration;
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
  let client = client(&registry, &connection_string)?;
  mongodb::list_collections(&client).await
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
  let request = FindRequest {
    filter: mongo_shell::parse_document(&filter).map_err(|error| error.to_string())?,
    sort: mongo_shell::parse_document(&sort).map_err(|error| error.to_string())?,
    skip,
    limit: limit.clamp(1, MAX_PAGE_SIZE),
    timeout: timeout(timeout_ms)?,
  };
  let client = client(&registry, &connection_string)?;
  mongodb::find(&client, &database, &collection, request).await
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
  let filter = mongo_shell::parse_document(&filter).map_err(|error| error.to_string())?;
  let timeout = timeout(timeout_ms)?;
  let client = client(&registry, &connection_string)?;
  mongodb::count(&client, &database, &collection, filter, timeout).await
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
  let filter_doc = mongo_shell::parse_document(&filter).map_err(|error| error.to_string())?;
  let timeout = timeout(timeout_ms)?;
  let client = client(&registry, &connection_string)?;
  mongodb::analyze_collection(
    &client,
    &database,
    &collection,
    filter_doc,
    sample_size.unwrap_or(DEFAULT_MONGO_SAMPLE_SIZE),
    timeout,
  )
  .await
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
  let id = mongo_shell::parse_value(&id).map_err(|error| error.to_string())?;
  let timeout = timeout(timeout_ms)?;
  let client = client(&registry, &connection_string)?;
  mongodb::document_text(&client, &database, &collection, id, timeout).await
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
  let original = mongo_shell::parse_document(&original).map_err(|error| error.to_string())?;
  let replacement = mongo_shell::parse_document(&replacement).map_err(|error| error.to_string())?;
  let timeout = timeout(timeout_ms)?;
  let client = client(&registry, &connection_string)?;
  mongodb::replace_document(&client, &database, &collection, original, replacement, timeout).await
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
  let document = mongo_shell::parse_document(&document).map_err(|error| error.to_string())?;
  let timeout = timeout(timeout_ms)?;
  let client = client(&registry, &connection_string)?;
  mongodb::insert_document(&client, &database, &collection, document, timeout).await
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
  let id = mongo_shell::parse_value(&id).map_err(|error| error.to_string())?;
  let timeout = timeout(timeout_ms)?;
  let client = client(&registry, &connection_string)?;
  mongodb::delete_document(&client, &database, &collection, id, timeout).await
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
  let filter = mongo_shell::parse_document(&filter).map_err(|error| error.to_string())?;
  let update = mongo_shell::parse_value(&update).map_err(|error| error.to_string())?;
  let timeout = timeout(timeout_ms)?;
  let client = client(&registry, &connection_string)?;
  mongodb::update_many(&client, &database, &collection, filter, update, timeout).await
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
  let filter = mongo_shell::parse_document(&filter).map_err(|error| error.to_string())?;
  let timeout = timeout(timeout_ms)?;
  let client = client(&registry, &connection_string)?;
  mongodb::delete_many(&client, &database, &collection, filter, timeout).await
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
  let (command, _) = mongo_command::plan(&command)?;
  let timeout = timeout(timeout_ms)?;
  let client = client(&registry, &connection_string)?;
  mongo_command::run(&client, &database, command, timeout).await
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
  let pipeline = mongo_shell::parse_value(&pipeline).map_err(|error| error.to_string())?;
  let pipeline = mongodb::parse_pipeline(pipeline)?;
  let timeout = timeout(timeout_ms)?;
  let client = client(&registry, &connection_string)?;
  mongodb::aggregate(
    &client,
    &database,
    &collection,
    pipeline,
    skip,
    limit.min(MAX_PAGE_SIZE),
    timeout,
  )
  .await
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
  let timeout = timeout(timeout_ms)?;
  let client = client(&registry, &connection_string)?;
  mongodb::collection_structure(&client, &database, &collection, timeout).await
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
  let keys = mongo_shell::parse_document(&keys).map_err(|error| error.to_string())?;
  let options = mongo_shell::parse_document(&options).map_err(|error| error.to_string())?;
  let timeout = timeout(timeout_ms)?;
  let client = client(&registry, &connection_string)?;
  mongodb::create_index(&client, &database, &collection, keys, options, timeout).await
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
  let timeout = timeout(timeout_ms)?;
  let client = client(&registry, &connection_string)?;
  mongodb::drop_index(&client, &database, &collection, &name, timeout).await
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
  let timeout = timeout(timeout_ms)?;
  let client = client(&registry, &connection_string)?;
  mongodb::modify_index(
    &client,
    &database,
    &collection,
    &name,
    hidden,
    expire_after_seconds,
    timeout,
  )
  .await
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
  let timeout = timeout(timeout_ms)?;
  let client = client(&registry, &connection_string)?;
  mongodb::explain(&client, &database, &collection, target, timeout).await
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
  let options = mongo_shell::parse_document(&options).map_err(|error| error.to_string())?;
  let timeout = timeout(timeout_ms)?;
  let client = client(&registry, &connection_string)?;
  mongodb::create_collection(&client, &database, &collection, options, timeout).await
}

#[tauri::command]
pub async fn mongodb_drop_collection(
  connection_string: String,
  database: String,
  collection: String,
  timeout_ms: u64,
  registry: State<'_, EngineRegistries>,
) -> Result<(), String> {
  let timeout = timeout(timeout_ms)?;
  let client = client(&registry, &connection_string)?;
  mongodb::drop_collection(&client, &database, &collection, timeout).await
}

/// 断开时去掉登记。`Client` 的最后一个引用没了，池子里的连接随之关闭
#[tauri::command]
pub fn close_mongodb(connection_string: String, engines: State<'_, EngineRegistries>) -> bool {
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
  crate::services::path_guard::refuse_reserved_path(std::path::Path::new(&request.path))
    .map_err(QueryError::message)?;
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
  crate::services::path_guard::refuse_reserved_path(std::path::Path::new(&request.path))
    .map_err(QueryError::message)?;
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
  result
}
