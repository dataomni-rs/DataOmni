//! MongoDB：第一种非关系型库。
//!
//! 连接由后端持有，和 SQL Server / Oracle 同一个办法：`test_connection` 连上之后
//! 把 `Client` 登记在 [`MongoRegistry`] 里，键是不带口令的
//! `mongodb://user@host:port/authSource`，其余命令按同一个键取。`Client` 自己就是
//! 连接池，登记一个就够了。
//!
//! 和关系库不同、值得记住的：
//! - **总是直连（`directConnection=true`）。** 表单上只有一个主机。不直连的话，驱动
//!   会按服务端报上来的副本集成员名去连——经 SSH 隧道或 NAT 时那些名字在本机
//!   根本解析不到，表现是「服务器选择超时」，而地址明明填对了。
//! - **值的文字写法是 mongosh 的**，见 `mongo_shell`。界面上显示的、筛选框里输入的、
//!   改文档时编辑的，都是这一种，而且往返不丢类型。

use crate::models::{ConnectionProfile, TlsMode};
use crate::services::csv_import::{
  ImportProgress, ImportRowError, ImportSummary, FILE_OPEN_FAILED, FILE_READ_FAILED,
  MAX_RECORDED_ERRORS, PAUSE_POLL,
};
use crate::services::export_writer::{
  part_path_for, ExportProgress, ExportSummary, PartFile, DIRECTORY_MISSING, EXPORT_CANCELLED,
  EXPORT_CANCELLED_CODE, EXPORT_WRITE_FAILED, FILE_CREATE_FAILED, FILE_RENAME_FAILED,
  PROGRESS_INTERVAL,
};
use crate::services::mongo_shell::{self, Layout};
use crate::services::pool_registry::PoolRegistry;
use crate::services::query_error::QueryError;
use futures_util::TryStreamExt;
use indexmap::IndexMap;
use mongodb::bson::{doc, Bson, Document};
use mongodb::options::{AuthMechanism, ClientOptions, Credential, ServerAddress, Tls, TlsOptions};
use mongodb::results::CollectionType;
use mongodb::Client;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashSet};
use std::io::{BufReader, BufWriter, Write};
use std::path::Path;
use std::time::Duration;

/// 与前端 `MONGODB_SCHEME` 一致：连接串以它开头就归这里管
pub const MONGODB_SCHEME: &str = "mongodb://";
/// 按 SRV 记录连的那种，同样归这里管
pub const MONGODB_SRV_SCHEME: &str = "mongodb+srv://";

/// 登录被拒：用户名、口令或认证库不对
pub const MONGO_AUTH_FAILED: &str = "DATAOMNI_MONGO_AUTH_FAILED";
/// 用证书登录被拒：`$external` 里没有与证书主题同名的用户。和 `MONGO_AUTH_FAILED` 分开，
/// 因为那一句叫人查口令，而这里根本没有口令
pub const MONGO_X509_REJECTED: &str = "DATAOMNI_MONGO_X509_REJECTED";
/// 没填用户名，而服务端开着认证。`ping` 不要认证，不另查一次的话测试连接会报成功，
/// 展开对象树时才报「未授权」
pub const MONGO_AUTH_REQUIRED: &str = "DATAOMNI_MONGO_AUTH_REQUIRED";
/// 在时限内没找到能用的服务端：地址不通、TLS 对不上、服务没起
pub const MONGO_UNREACHABLE: &str = "DATAOMNI_MONGO_UNREACHABLE";
/// 服务端执行命令报错，冒号后面是 `codeName: message`
pub const MONGO_SERVER_ERROR: &str = "DATAOMNI_MONGO_SERVER_ERROR";
/// 超过了查询时限（服务端 `maxTimeMS` 或本机等待）
pub const MONGO_TIMEOUT: &str = "DATAOMNI_MONGO_TIMEOUT";
/// 要改、要删的那个文档已经不在了
pub const MONGO_DOCUMENT_GONE: &str = "DATAOMNI_MONGO_DOCUMENT_GONE";
/// 要改的文档在打开之后被别处改过；不覆盖别人的改动
pub const MONGO_DOCUMENT_CHANGED: &str = "DATAOMNI_MONGO_DOCUMENT_CHANGED";
/// 编辑时改了 `_id`。服务端不许改它，这里先拦下、说人话
pub const MONGO_ID_CHANGED: &str = "DATAOMNI_MONGO_ID_CHANGED";
/// 建集合时库名或集合名是空的
pub const MONGO_NAME_EMPTY: &str = "DATAOMNI_MONGO_NAME_EMPTY";
/// CA 或客户端证书文件读不了，或读出来不是要的东西。冒号后面带着文件路径
pub const MONGO_TLS_FILE_INVALID: &str = "DATAOMNI_MONGO_TLS_FILE_INVALID";
/// SRV 记录查不到或不合规矩（名字不对、记录指向别的域）。冒号后面是驱动的原话
pub const MONGO_SRV_LOOKUP_FAILED: &str = "DATAOMNI_MONGO_SRV_LOOKUP_FAILED";
/// 连接串对应的连接不在（断开之后还有请求过来）
pub const MONGO_NOT_CONNECTED: &str = "DATAOMNI_DB_SESSION_NOT_CONNECTED";

/// 连接与选服务端的等待上限。和前端建立会话的 15 秒错开，让这里先报出原因
const CONNECT_TIMEOUT: Duration = Duration::from_secs(10);

/// 一个单元格最多带多少个字符过来。整格的值要看就打开文档，网格上只是一眼
const CELL_TEXT_LIMIT: usize = 2_000;

pub type MongoRegistry = PoolRegistry<Client>;

pub struct MongoTarget {
  host: String,
  port: u16,
  /// 按 SRV 记录找服务端：`host` 是 DNS 名字，`port` 不用
  srv: bool,
  /// 拿客户端证书登录：不带用户名和口令，认证库是 `$external`
  x509: bool,
  username: String,
  password: String,
  /// 认证库，表单上「数据库」那一格。空着时直连用 `admin`，SRV 先看 TXT 记录
  /// 里的 `authSource`（Atlas 在那里写了），没有再用 `admin`
  auth_source: Option<String>,
  tls: TlsMode,
  ca_certificate_path: Option<String>,
  /// 证书与私钥合在一起的 PEM 文件，即 mongosh 的 `--tlsCertificateKeyFile`
  client_certificate_path: Option<String>,
}

impl MongoTarget {
  pub fn from_profile(profile: &ConnectionProfile) -> Self {
    Self {
      host: profile.host.clone(),
      port: profile.port,
      srv: profile.mongo_srv(),
      x509: profile.mongo_x509(),
      username: profile.mongo_username().to_string(),
      password: profile.password.clone(),
      auth_source: profile.database.clone().filter(|database| !database.is_empty()),
      tls: profile.effective_tls_mode(),
      ca_certificate_path: profile.ca_certificate_path.clone().filter(|path| !path.is_empty()),
      client_certificate_path: profile
        .client_certificate_path
        .clone()
        .filter(|path| !path.is_empty()),
    }
  }

  /// SRV 要查 DNS，所以是异步的；直连不碰网络
  async fn options(&self) -> mongodb::error::Result<ClientOptions> {
    let mut options = if self.srv {
      // 交给驱动按规范解析：查 SRV 与 TXT、校验记录与名字同域、TXT 里的
      // `replicaSet` / `authSource` / `loadBalanced` 生效。不直连——SRV 给的是
      // 一组成员，直连只许一台，驱动会拒
      let mut uri = format!("{MONGODB_SRV_SCHEME}{}/", self.host);
      if !self.username.is_empty() {
        uri = format!("{MONGODB_SRV_SCHEME}{}@{}/", urlencoding::encode(&self.username), self.host);
      }
      if let Some(auth_source) = &self.auth_source {
        uri.push_str(&format!("?authSource={}", urlencoding::encode(auth_source)));
      }
      ClientOptions::parse(uri).await?
    } else {
      let mut options = ClientOptions::default();
      options.hosts = vec![ServerAddress::Tcp { host: self.host.clone(), port: Some(self.port) }];
      options.direct_connection = Some(true);
      if !self.username.is_empty() {
        let mut credential = Credential::default();
        credential.username = Some(self.username.clone());
        credential.source = Some(self.auth_source.clone().unwrap_or_else(|| "admin".to_string()));
        options.credential = Some(credential);
      }
      options
    };
    if self.x509 {
      // 直接给整份凭据，盖掉 SRV 那条路上 TXT 可能带来的 `authSource`
      let mut credential = Credential::default();
      credential.mechanism = Some(AuthMechanism::MongoDbX509);
      credential.source = Some("$external".to_string());
      options.credential = Some(credential);
    } else if let Some(credential) = options.credential.as_mut() {
      credential.password = Some(self.password.clone());
    }
    options.app_name = Some("DataOmni".to_string());
    options.connect_timeout = Some(CONNECT_TIMEOUT);
    options.server_selection_timeout = Some(CONNECT_TIMEOUT);
    // 与另外几家池子同一个回收时限：经 VPN / NAT 空闲几分钟的连接会被悄悄丢掉
    options.max_idle_time = Some(crate::services::sqlx_pool::IDLE_TIMEOUT);
    // SRV 默认开 TLS，但表单上的档位是用户明确选的，照它来（选了「不加密」就是
    // 规范里的 `tls=false`）
    options.tls = tls_options(
      self.tls,
      self.ca_certificate_path.as_deref(),
      self.client_certificate_path.as_deref(),
    );
    Ok(options)
  }
}

/// TLS 档位 → 驱动的设置。
///
/// MongoDB 没有「能加密就加密，不行就明文」这一档，`Preferred` 只能当 `Required`：
/// 退回明文要驱动先失败一次再重连，而它不做这件事。与另外几家一致，`Required`
/// 只加密不校验，`VerifyFull` 校验证书链和主机名。
///
/// `VerifyCa`（只校验证书链、不校验主机名）也按完整校验：驱动只在 OpenSSL 那一版
/// 里能单独放过主机名，rustls 这一版没有这个开关。往严里走——证书上没写这个
/// 地址时连接失败、报的是主机名不符，而不是悄悄少校验一项
fn tls_options(
  mode: TlsMode,
  ca_certificate_path: Option<&str>,
  client_certificate_path: Option<&str>,
) -> Option<Tls> {
  let mut options = TlsOptions::default();
  options.ca_file_path = ca_certificate_path.map(std::path::PathBuf::from);
  options.cert_key_file_path = client_certificate_path.map(std::path::PathBuf::from);
  match mode {
    TlsMode::Disabled => return Some(Tls::Disabled),
    TlsMode::Preferred | TlsMode::Required => options.allow_invalid_certificates = Some(true),
    TlsMode::VerifyCa | TlsMode::VerifyFull => {}
  }
  Some(Tls::Enabled(options))
}

/// 连上并确认服务端真的可用。
///
/// `Client::with_options` 不碰网络，第一次操作才连；所以这里发一次 `ping`。
/// 带了凭据时握手就会认证，口令错在这一步报出来——不发的话要等到展开对象树
pub async fn connect(target: &MongoTarget) -> Result<Client, String> {
  // 驱动打不开文件时只报「No such file」、不说是哪一个；这里先查一遍，报出路径
  for path in [&target.ca_certificate_path, &target.client_certificate_path].into_iter().flatten() {
    if let Err(error) = std::fs::File::open(path) {
      return Err(format!("{MONGO_TLS_FILE_INVALID}: {path}: {error}"));
    }
  }
  let client = Client::with_options(target.options().await.map_err(describe_error)?)
    .map_err(describe_error)?;
  let ping = client.database("admin").run_command(doc! { "ping": 1 }).await.map_err(describe_error);
  if let Err(message) = &ping {
    if let Some(detail) = message.strip_prefix(MONGO_AUTH_FAILED).filter(|_| target.x509) {
      return Err(format!("{MONGO_X509_REJECTED}{detail}"));
    }
  }
  ping?;
  // X.509 也没有用户名，但握手时已经按证书认证过了，不是「没带凭据」
  if target.username.is_empty() && !target.x509 {
    // 13 是 Unauthorized：服务端开着认证，不带凭据什么都读不了
    if let Err(error) = client.list_database_names().authorized_databases(true).await {
      return Err(match *error.kind {
        mongodb::error::ErrorKind::Command(ref command) if command.code == 13 => {
          format!("{MONGO_AUTH_REQUIRED}: {}", command.message)
        }
        _ => describe_error(error),
      });
    }
  }
  Ok(client)
}

/// 驱动的错误 → 带码的一句话。认不出的原样给，比翻错强
pub fn describe_error(error: mongodb::error::Error) -> String {
  use mongodb::error::ErrorKind;
  match *error.kind {
    ErrorKind::Authentication { message, .. } => format!("{MONGO_AUTH_FAILED}: {message}"),
    ErrorKind::ServerSelection { message, .. } => format!("{MONGO_UNREACHABLE}: {message}"),
    ErrorKind::DnsResolve { message, .. } => format!("{MONGO_SRV_LOOKUP_FAILED}: {message}"),
    // 驱动的原话带着文件路径，如「Unable to parse PEM-encoded item from /x/ca.pem」
    ErrorKind::InvalidTlsConfig { message, .. } => format!("{MONGO_TLS_FILE_INVALID}: {message}"),
    // 50 是 MaxTimeMSExpired
    ErrorKind::Command(command) if command.code == 50 => {
      format!("{MONGO_TIMEOUT}: {}", command.message)
    }
    ErrorKind::Command(command) => {
      format!("{MONGO_SERVER_ERROR}: {}: {}", command.code_name, command.message)
    }
    other => other.to_string(),
  }
}

/// 对象树的一行，形状与关系库的对象目录一致（`object_schema` 是库名），前端
/// 那一套建树、筛选、键盘导航直接用得上
#[derive(Debug, Serialize, PartialEq)]
pub struct CollectionEntry {
  pub object_schema: String,
  pub object_name: String,
  /// `collection` 或 `view`；时序集合也是 `collection`——它能照常查
  pub object_kind: &'static str,
  pub object_id: String,
}

/// 列出能看到的库与每个库里的集合。
///
/// `authorizedDatabases`：只有某几个库权限的用户，`listDatabases` 默认会被拒，
/// 带上它服务端只列这个用户有权限的库。
pub async fn list_collections(client: &Client) -> Result<Vec<CollectionEntry>, String> {
  let names =
    client.list_database_names().authorized_databases(true).await.map_err(describe_error)?;
  let per_database = futures_util::future::try_join_all(names.into_iter().map(|name| async move {
    let specifications: Vec<_> = client
      .database(&name)
      .list_collections()
      .await
      .map_err(describe_error)?
      .try_collect()
      .await
      .map_err(describe_error)?;
    Ok::<_, String>(
      specifications
        .into_iter()
        .map(|specification| CollectionEntry {
          object_id: format!("{name}.{}", specification.name),
          object_schema: name.clone(),
          object_kind: match specification.collection_type {
            CollectionType::View => "view",
            _ => "collection",
          },
          object_name: specification.name,
        })
        .collect::<Vec<_>>(),
    )
  }))
  .await?;
  // 顺序由前端定（`trailingSchemas`：服务端自己的库排最后），这里只给个稳定的次序
  let mut entries: Vec<CollectionEntry> = per_database.into_iter().flatten().collect();
  entries.sort_by(|left, right| {
    (&left.object_schema, &left.object_name).cmp(&(&right.object_schema, &right.object_name))
  });
  Ok(entries)
}

/// 网格上的一格
#[derive(Debug, Serialize, PartialEq)]
pub struct MongoCell {
  /// 见 `mongo_shell::value_kind`
  pub kind: &'static str,
  /// 一行的 mongosh 写法
  pub text: String,
  /// 超过 [`CELL_TEXT_LIMIT`] 被截了
  pub truncated: bool,
}

#[derive(Debug, Serialize, PartialEq)]
pub struct MongoDocumentRow {
  /// `_id` 的写法，定位这一个文档用。视图的结果可以没有 `_id`
  pub id: Option<String>,
  /// 顶层字段，按文档里的顺序。发出去是一串 `[名字, 格]`：写成 JSON 对象的话，
  /// 前端 JS 对象会把 `"2024"` 这种像整数的键排到所有键前面
  #[serde(serialize_with = "as_pairs")]
  pub fields: IndexMap<String, MongoCell>,
}

fn as_pairs<S: serde::Serializer>(
  fields: &IndexMap<String, MongoCell>,
  serializer: S,
) -> Result<S::Ok, S::Error> {
  serializer.collect_seq(fields.iter())
}

#[derive(Debug, Serialize, PartialEq)]
pub struct MongoFindPage {
  pub documents: Vec<MongoDocumentRow>,
  /// 这一页之后还有没有。多取一条来判断，不为这个另数一遍
  pub has_more: bool,
}

pub struct FindRequest {
  pub filter: Document,
  pub sort: Document,
  pub skip: u64,
  pub limit: u64,
  pub timeout: Duration,
}

pub async fn find(
  client: &Client,
  database: &str,
  collection: &str,
  request: FindRequest,
) -> Result<MongoFindPage, String> {
  let (documents, has_more) = find_documents(client, database, collection, request).await?;
  Ok(MongoFindPage { documents: documents.iter().map(document_row).collect(), has_more })
}

/// `find` 的原始文档，加上这一页之后还有没有。命令行要整个文档，不要网格的格子
pub async fn find_documents(
  client: &Client,
  database: &str,
  collection: &str,
  request: FindRequest,
) -> Result<(Vec<Document>, bool), String> {
  let collection = client.database(database).collection::<Document>(collection);
  let limit = request.limit.max(1);
  let query = async {
    let mut action = collection
      .find(request.filter)
      .skip(request.skip)
      .limit(i64::try_from(limit + 1).unwrap_or(i64::MAX))
      .max_time(request.timeout);
    if !request.sort.is_empty() {
      action = action.sort(request.sort);
    }
    let documents: Vec<Document> =
      action.await.map_err(describe_error)?.try_collect().await.map_err(describe_error)?;
    Ok::<_, String>(documents)
  };
  let mut documents = with_deadline(request.timeout, query).await?;
  let has_more = documents.len() as u64 > limit;
  documents.truncate(usize::try_from(limit).unwrap_or(usize::MAX));
  Ok((documents, has_more))
}

/// 管道里有写库的阶段（`$out` / `$merge`）。聚合在这里只读：写库有按条件改、导入这些
/// 看得见后果的入口。数据是那个阶段名
pub const MONGO_PIPELINE_WRITES: &str = "DATAOMNI_MONGO_PIPELINE_WRITES";
/// 管道要是一个数组，每个元素是一个阶段 `{ $match: … }`
pub const MONGO_PIPELINE_INVALID: &str = "DATAOMNI_MONGO_PIPELINE_INVALID";

/// 聚合的一页。结果不是库里存着的文档（`$group` 的 `_id` 是分组键，可能恰好等于某个真文档
/// 的 `_id`），所以不能按 `_id` 回库里取——每个结果的全文随这一页一起带回来，面板只读地显示它
#[derive(Debug, Serialize)]
pub struct MongoAggregatePage {
  pub documents: Vec<MongoDocumentRow>,
  /// 与 `documents` 一一对应，缩进写法
  pub texts: Vec<String>,
  pub has_more: bool,
}

/// 递归扫描阶段与嵌套子管道，拦截所有写阶段（`$out`/`$merge`）与服务端 JS 执行（`$where`/`$function`/`$accumulator`）
fn find_disallowed_pipeline_operator(value: &Bson) -> Option<String> {
  match value {
    Bson::Document(doc) => {
      for (key, inner) in doc {
        if matches!(key.as_str(), "$out" | "$merge" | "$where" | "$function" | "$accumulator") {
          return Some(key.clone());
        }
        if let Some(found) = find_disallowed_pipeline_operator(inner) {
          return Some(found);
        }
      }
      None
    }
    Bson::Array(items) => items.iter().find_map(find_disallowed_pipeline_operator),
    _ => None,
  }
}

/// 管道的文字读成阶段列表。只写了一个阶段 `{ $match: … }` 也认，当作只有它的管道
pub fn parse_pipeline(value: Bson) -> Result<Vec<Document>, String> {
  let stages = match value {
    Bson::Array(stages) => stages,
    Bson::Document(stage) => vec![Bson::Document(stage)],
    other => return Err(format!("{MONGO_PIPELINE_INVALID}: {}", mongo_shell::value_kind(&other))),
  };
  let mut pipeline = Vec::with_capacity(stages.len());
  for (index, stage) in stages.into_iter().enumerate() {
    let Bson::Document(stage) = stage else {
      return Err(format!("{MONGO_PIPELINE_INVALID}: #{}", index + 1));
    };
    if let Some(writer) = find_disallowed_pipeline_operator(&Bson::Document(stage.clone())) {
      return Err(format!("{MONGO_PIPELINE_WRITES}: {writer}"));
    }
    pipeline.push(stage);
  }
  Ok(pipeline)
}

/// 跑一条聚合管道，取一页。翻页靠在管道末尾接 `$skip` 与 `$limit`（多取一条判断还有没有）：
/// 每翻一页整条管道重跑一遍，这是服务端游标不跨请求保留时唯一不占着资源的办法
pub async fn aggregate(
  client: &Client,
  database: &str,
  collection: &str,
  pipeline: Vec<Document>,
  skip: u64,
  limit: u64,
  timeout: Duration,
) -> Result<MongoAggregatePage, String> {
  let (documents, has_more) =
    aggregate_documents(client, database, collection, pipeline, skip, limit, timeout).await?;
  Ok(MongoAggregatePage {
    documents: documents.iter().map(document_row).collect(),
    texts: documents
      .iter()
      .map(|document| mongo_shell::format_document(document, Layout::Indented))
      .collect(),
    has_more,
  })
}

/// 聚合的原始结果，加上这一页之后还有没有（同 [`find_documents`]）
pub async fn aggregate_documents(
  client: &Client,
  database: &str,
  collection: &str,
  mut pipeline: Vec<Document>,
  skip: u64,
  limit: u64,
  timeout: Duration,
) -> Result<(Vec<Document>, bool), String> {
  let collection = client.database(database).collection::<Document>(collection);
  let limit = limit.max(1);
  if skip > 0 {
    pipeline.push(doc! { "$skip": i64::try_from(skip).unwrap_or(i64::MAX) });
  }
  pipeline.push(doc! { "$limit": i64::try_from(limit + 1).unwrap_or(i64::MAX) });
  let query = async {
    let documents: Vec<Document> = collection
      .aggregate(pipeline)
      .max_time(timeout)
      .await
      .map_err(describe_error)?
      .try_collect()
      .await
      .map_err(describe_error)?;
    Ok::<_, String>(documents)
  };
  let mut documents = with_deadline(timeout, query).await?;
  let has_more = documents.len() as u64 > limit;
  documents.truncate(usize::try_from(limit).unwrap_or(usize::MAX));
  Ok((documents, has_more))
}

/// 要看执行计划的是哪一种查询：网格上生效的条件与排序，或者一条聚合管道
#[derive(Clone)]
pub enum ExplainTarget {
  Find { filter: Document, sort: Document },
  Aggregate { pipeline: Vec<Document> },
}

/// 执行计划里的一步。`depth` 0 是最外层（最后产出结果的那一步），越深越靠近数据
#[derive(Debug, Serialize, PartialEq)]
pub struct PlanStage {
  pub depth: usize,
  pub stage: String,
  /// 索引扫描用的是哪个索引
  pub index: Option<String>,
}

/// 执行计划的摘要加全文。摘要回答两件事：用没用上索引（`stages` 里有没有
/// `COLLSCAN`），以及为了返回这么多个文档看了多少个（`docs_examined` / `keys_examined`）
#[derive(Debug, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct MongoExplain {
  pub stages: Vec<PlanStage>,
  pub returned: Option<i64>,
  pub docs_examined: Option<i64>,
  pub keys_examined: Option<i64>,
  pub millis: Option<i64>,
  /// 服务端回答的全文，mongosh 写法、缩进排版
  pub text: String,
}

/// 看执行计划：`explain` 带 `executionStats`，即真的跑一遍（不取回文档）。
/// 条件与排序照网格上生效的那一份，不带分页——问的是「这条查询怎么走」，
/// 与看到第几页无关。服务端照样受查询超时约束
pub async fn explain(
  client: &Client,
  database: &str,
  collection: &str,
  target: ExplainTarget,
  timeout: Duration,
) -> Result<MongoExplain, String> {
  let max_time = i64::try_from(timeout.as_millis()).unwrap_or(i64::MAX);
  let explained = match target {
    ExplainTarget::Find { filter, sort } => {
      doc! { "find": collection, "filter": filter, "sort": sort, "maxTimeMS": max_time }
    }
    ExplainTarget::Aggregate { pipeline } => doc! {
      "aggregate": collection, "pipeline": pipeline, "cursor": {}, "maxTimeMS": max_time,
    },
  };
  let command = doc! { "explain": explained, "verbosity": "executionStats" };
  let db = client.database(database);
  let work = async { db.run_command(command).await.map_err(describe_error) };
  let reply = with_deadline(timeout, work).await?;
  Ok(summarize_explain(&reply))
}

/// 从 `explain` 的回答里摘出计划链与计数。服务端的形状有三种，都认：
/// 经典引擎的 `queryPlanner.winningPlan`；8.0 起 SBE 的 `winningPlan.queryPlan`；
/// 聚合没能整条下推时的 `stages` 数组，头一个 `$cursor` 里才是查询计划
fn summarize_explain(reply: &Document) -> MongoExplain {
  let mut stages = Vec::new();
  let mut cursor = reply;
  if let Ok(pipeline) = reply.get_array("stages") {
    let mut later: Vec<&str> = Vec::new();
    for stage in pipeline.iter().filter_map(Bson::as_document) {
      match stage.get_document("$cursor") {
        Ok(inner) => cursor = inner,
        Err(_) => later.extend(stage.keys().next().map(String::as_str)),
      }
    }
    for (depth, name) in later.iter().rev().enumerate() {
      stages.push(PlanStage { depth, stage: (*name).to_string(), index: None });
    }
  }
  let base = stages.len();
  let winning =
    cursor.get_document("queryPlanner").and_then(|planner| planner.get_document("winningPlan"));
  if let Ok(winning) = winning {
    let root = winning.get_document("queryPlan").unwrap_or(winning);
    collect_plan(root, base, &mut stages);
  }
  let stats = cursor.get_document("executionStats").ok();
  let stat = |key: &str| stats.and_then(|stats| stats.get(key)).and_then(bson_integer);
  MongoExplain {
    stages,
    returned: stat("nReturned"),
    docs_examined: stat("totalDocsExamined"),
    keys_examined: stat("totalKeysExamined"),
    millis: stat("executionTimeMillis"),
    text: mongo_shell::format_document(reply, Layout::Indented),
  }
}

fn collect_plan(node: &Document, depth: usize, stages: &mut Vec<PlanStage>) {
  if let Ok(stage) = node.get_str("stage") {
    stages.push(PlanStage {
      depth,
      stage: stage.to_string(),
      index: node.get_str("indexName").ok().map(str::to_string),
    });
  }
  if let Ok(child) = node.get_document("inputStage") {
    collect_plan(child, depth + 1, stages);
  }
  if let Ok(children) = node.get_array("inputStages") {
    for child in children.iter().filter_map(Bson::as_document) {
      collect_plan(child, depth + 1, stages);
    }
  }
}

fn bson_integer(value: &Bson) -> Option<i64> {
  match value {
    Bson::Int32(number) => Some(i64::from(*number)),
    Bson::Int64(number) => Some(*number),
    // 整数值的双精度数：计数不会有小数，截断无损
    Bson::Double(number) if number.fract() == 0.0 => Some(*number as i64),
    _ => None,
  }
}

/// 符合条件的文档数。条件为空时先用元数据里的估计值——大集合上精确计数要扫全表，
/// 而空条件下两者只在异常关机后才会不一致；视图不支持估计，退回精确计数
pub async fn count(
  client: &Client,
  database: &str,
  collection: &str,
  filter: Document,
  timeout: Duration,
) -> Result<u64, String> {
  let collection = client.database(database).collection::<Document>(collection);
  let query = async {
    if filter.is_empty() {
      if let Ok(count) = collection.estimated_document_count().max_time(timeout).await {
        return Ok(count);
      }
    }
    collection.count_documents(filter).max_time(timeout).await.map_err(describe_error)
  };
  with_deadline(timeout, query).await
}

/// 按 `_id` 取一个完整的文档，缩进的写法。找不到是 `None`：别人刚删了它
pub async fn document_text(
  client: &Client,
  database: &str,
  collection: &str,
  id: Bson,
  timeout: Duration,
) -> Result<Option<String>, String> {
  let collection = client.database(database).collection::<Document>(collection);
  let query = async {
    collection.find_one(doc! { "_id": id }).max_time(timeout).await.map_err(describe_error)
  };
  let found = with_deadline(timeout, query).await?;
  Ok(found.map(|document| mongo_shell::format_document(&document, Layout::Indented)))
}

/// 集合的一个索引
#[derive(Debug, Serialize, PartialEq)]
pub struct MongoIndex {
  pub name: String,
  /// 键的写法，`{ status: 1, createdAt: -1 }`
  pub keys: String,
  /// 其余选项（`unique`、`partialFilterExpression`、`expireAfterSeconds`……），一行；没有就是空串
  pub options: String,
}

/// 集合的「结构」：索引，加上建集合时的选项（校验规则、上限、时序、视图定义）
#[derive(Debug, Serialize, PartialEq)]
pub struct MongoCollectionStructure {
  pub indexes: Vec<MongoIndex>,
  /// `listCollections` 给的 `options`，缩进写法；没有任何选项时是空串
  pub options: String,
}

/// 取索引与选项。
///
/// 直接发 `listIndexes` / `listCollections` 两条命令、按原样显示，不经驱动的类型化结构：
/// 那些结构只认它知道的字段，部分索引的条件、通配索引的投影这类新一点的选项会被丢掉，
/// 而这一页正是为了让人看到集合上到底有什么
pub async fn collection_structure(
  client: &Client,
  database: &str,
  collection: &str,
  timeout: Duration,
) -> Result<MongoCollectionStructure, String> {
  let db = client.database(database);
  let work = async {
    let listed = db
      .run_command(
        doc! { "listCollections": 1, "filter": { "name": collection }, "nameOnly": false },
      )
      .await
      .map_err(describe_error)?;
    let specification = first_batch(&listed).into_iter().next().unwrap_or_default();
    let is_view = specification.get_str("type").is_ok_and(|kind| kind == "view");
    let options = specification.get_document("options").cloned().unwrap_or_default();
    // 视图没有索引，`listIndexes` 在它上面会报错
    let indexes = if is_view {
      Vec::new()
    } else {
      let listed =
        db.run_command(doc! { "listIndexes": collection }).await.map_err(describe_error)?;
      first_batch(&listed).iter().map(index_row).collect()
    };
    Ok(MongoCollectionStructure {
      indexes,
      options: if options.is_empty() {
        String::new()
      } else {
        mongo_shell::format_document(&options, Layout::Indented)
      },
    })
  };
  with_deadline(timeout, work).await
}

pub const DEFAULT_MONGO_SAMPLE_SIZE: usize = 1_000;
pub const MAX_MONGO_SAMPLE_SIZE: usize = 10_000;
const MONGO_SCHEMA_MAX_DEPTH: usize = 8;
const MONGO_SCHEMA_MAX_PATHS: usize = 300;
const MONGO_SCHEMA_MAX_ARRAY_ELEMENTS: usize = 20;

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct MongoTypeShare {
  pub bson_type: String,
  pub count: usize,
  pub ratio: f64,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct MongoArrayLengthStats {
  pub min: usize,
  pub p50: usize,
  pub p95: usize,
  pub max: usize,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct MongoSchemaPathProfile {
  pub path: String,
  pub depth: usize,
  pub present_count: usize,
  pub present_ratio: f64,
  pub missing_count: usize,
  pub explicit_null_count: usize,
  pub has_type_drift: bool,
  pub types: Vec<MongoTypeShare>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub array_len: Option<MongoArrayLengthStats>,
  pub sample_values: Vec<String>,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct MongoStorageSummary {
  pub count: u64,
  pub avg_obj_size: u64,
  pub storage_size: u64,
  pub total_index_size: u64,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct MongoIndexUsageEntry {
  pub name: String,
  pub ops: u64,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub since: Option<String>,
  pub unused: bool,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct MongoCollectionAnalysis {
  pub sampled_docs: usize,
  pub truncated_paths_count: usize,
  pub elapsed_ms: u64,
  pub paths: Vec<MongoSchemaPathProfile>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub storage: Option<MongoStorageSummary>,
  pub index_usage: Vec<MongoIndexUsageEntry>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub stats_unavailable_reason: Option<String>,
}

#[derive(Default)]
struct MongoPathAccumulator {
  depth: usize,
  present_docs: usize,
  explicit_nulls: usize,
  types: BTreeMap<&'static str, usize>,
  array_lens: Vec<usize>,
  samples: Vec<String>,
}

fn bson_type_label(value: &Bson) -> &'static str {
  match value {
    Bson::Double(_) => "double",
    Bson::String(_) => "string",
    Bson::Array(_) => "array",
    Bson::Document(_) => "document",
    Bson::Boolean(_) => "bool",
    Bson::Null => "null",
    Bson::Int32(_) => "int32",
    Bson::Int64(_) => "int64",
    Bson::DateTime(_) => "date",
    Bson::ObjectId(_) => "objectId",
    Bson::Binary(_) => "binary",
    Bson::Decimal128(_) => "decimal128",
    _ => "other",
  }
}

fn scalar_sample_text(value: &Bson) -> Option<String> {
  let raw = match value {
    Bson::String(s) => s.clone(),
    Bson::Int32(n) => n.to_string(),
    Bson::Int64(n) => n.to_string(),
    Bson::Double(n) => n.to_string(),
    Bson::Boolean(b) => b.to_string(),
    Bson::ObjectId(oid) => oid.to_hex(),
    Bson::DateTime(dt) => dt.try_to_rfc3339_string().unwrap_or_else(|_| dt.to_string()),
    Bson::Decimal128(d) => d.to_string(),
    _ => return None,
  };
  let truncated: String = raw.chars().take(60).collect();
  Some(truncated)
}

#[allow(clippy::too_many_arguments)]
fn walk_bson_doc(
  doc: &Document,
  prefix: &str,
  depth: usize,
  seen_in_doc: &mut HashSet<String>,
  paths: &mut IndexMap<String, MongoPathAccumulator>,
  truncated_paths: &mut usize,
) {
  if depth > MONGO_SCHEMA_MAX_DEPTH {
    *truncated_paths += doc.len();
    return;
  }
  for (key, value) in doc {
    let path = if prefix.is_empty() { key.clone() } else { format!("{prefix}.{key}") };
    if !paths.contains_key(&path) && paths.len() >= MONGO_SCHEMA_MAX_PATHS {
      *truncated_paths += 1;
      continue;
    }
    let acc = paths
      .entry(path.clone())
      .or_insert_with(|| MongoPathAccumulator { depth, ..Default::default() });
    if seen_in_doc.insert(path.clone()) {
      acc.present_docs += 1;
    }
    if matches!(value, Bson::Null) {
      acc.explicit_nulls += 1;
    }
    *acc.types.entry(bson_type_label(value)).or_insert(0) += 1;
    if acc.samples.len() < 3 {
      if let Some(sample) = scalar_sample_text(value) {
        if !acc.samples.contains(&sample) {
          acc.samples.push(sample);
        }
      }
    }
    match value {
      Bson::Document(child) => {
        walk_bson_doc(child, &path, depth + 1, seen_in_doc, paths, truncated_paths);
      }
      Bson::Array(items) => {
        acc.array_lens.push(items.len());
        let item_prefix = format!("{path}[]");
        for item in items.iter().take(MONGO_SCHEMA_MAX_ARRAY_ELEMENTS) {
          if let Bson::Document(child) = item {
            walk_bson_doc(child, &item_prefix, depth + 1, seen_in_doc, paths, truncated_paths);
          }
        }
      }
      _ => {}
    }
  }
}

fn percentile_usize(sorted: &[usize], pct: f64) -> usize {
  if sorted.is_empty() {
    return 0;
  }
  let idx = ((sorted.len() - 1) as f64 * pct).round() as usize;
  sorted[idx.min(sorted.len() - 1)]
}

/// 纯内存分析一组 BSON 文档的递归嵌套路径、类型漂移与数组长度分布（AN0-E3 拍板参数）
pub fn analyze_bson_documents(docs: &[Document]) -> (Vec<MongoSchemaPathProfile>, usize) {
  let total = docs.len();
  let mut paths: IndexMap<String, MongoPathAccumulator> = IndexMap::new();
  let mut truncated_paths = 0usize;
  let mut seen = HashSet::new();

  for doc in docs {
    seen.clear();
    walk_bson_doc(doc, "", 1, &mut seen, &mut paths, &mut truncated_paths);
  }

  let profiles = paths
    .into_iter()
    .map(|(path, mut acc)| {
      let type_total: usize = acc.types.values().sum();
      let non_null_kinds = acc.types.keys().filter(|&&k| k != "null").count();
      let mut types: Vec<MongoTypeShare> = acc
        .types
        .into_iter()
        .map(|(bson_type, count)| MongoTypeShare {
          bson_type: bson_type.to_string(),
          count,
          ratio: if type_total > 0 { count as f64 / type_total as f64 } else { 0.0 },
        })
        .collect();
      types.sort_by(|a, b| b.count.cmp(&a.count).then_with(|| a.bson_type.cmp(&b.bson_type)));

      let array_len = if acc.array_lens.is_empty() {
        None
      } else {
        acc.array_lens.sort_unstable();
        Some(MongoArrayLengthStats {
          min: acc.array_lens[0],
          p50: percentile_usize(&acc.array_lens, 0.50),
          p95: percentile_usize(&acc.array_lens, 0.95),
          max: acc.array_lens[acc.array_lens.len() - 1],
        })
      };

      MongoSchemaPathProfile {
        path,
        depth: acc.depth,
        present_count: acc.present_docs,
        present_ratio: if total > 0 { acc.present_docs as f64 / total as f64 } else { 0.0 },
        missing_count: total.saturating_sub(acc.present_docs),
        explicit_null_count: acc.explicit_nulls,
        has_type_drift: non_null_kinds >= 2,
        types,
        array_len,
        sample_values: acc.samples,
      }
    })
    .collect();

  (profiles, truncated_paths)
}

fn bson_to_u64(value: Option<&Bson>) -> u64 {
  match value {
    Some(Bson::Int32(n)) if *n >= 0 => *n as u64,
    Some(Bson::Int64(n)) if *n >= 0 => *n as u64,
    Some(Bson::Double(n)) if n.is_finite() && *n >= 0.0 => *n as u64,
    _ => 0,
  }
}

/// 集合级 `$sample` 嵌套 Schema 漂移分析 + `$collStats`/`$indexStats` 存储与僵尸索引体检（AN4）
pub async fn analyze_collection(
  client: &Client,
  database: &str,
  collection: &str,
  filter: Document,
  sample_size: usize,
  timeout: Duration,
) -> Result<MongoCollectionAnalysis, String> {
  let started = std::time::Instant::now();
  let limit = sample_size.clamp(1, MAX_MONGO_SAMPLE_SIZE);
  let mut pipeline = Vec::with_capacity(2);
  if !filter.is_empty() {
    pipeline.push(doc! { "$match": filter });
  }
  pipeline.push(doc! { "$sample": { "size": limit as i64 } });

  let (sampled, _) =
    aggregate_documents(client, database, collection, pipeline, 0, limit as u64, timeout).await?;
  let sampled_docs = sampled.len();
  let (paths, truncated_paths_count) = analyze_bson_documents(&sampled);

  // 存储与索引命中统计独立执行：视图或低权限账号失败时局部降级，不影响 Schema 漂移结果
  let coll = client.database(database).collection::<Document>(collection);
  let mut stats_errors: Vec<String> = Vec::new();
  let mut storage: Option<MongoStorageSummary> = None;
  let mut index_usage: Vec<MongoIndexUsageEntry> = Vec::new();

  let stats_budget = timeout.min(Duration::from_secs(10));
  match with_deadline(stats_budget, async {
    let mut cursor = coll
      .aggregate(vec![doc! { "$collStats": { "storageStats": {} } }])
      .max_time(stats_budget)
      .await
      .map_err(describe_error)?;
    let doc_opt = cursor.try_next().await.map_err(describe_error)?;
    Ok::<Option<Document>, String>(doc_opt)
  })
  .await
  {
    Ok(Some(doc)) => {
      if let Ok(s) = doc.get_document("storageStats") {
        storage = Some(MongoStorageSummary {
          count: bson_to_u64(s.get("count")),
          avg_obj_size: bson_to_u64(s.get("avgObjSize")),
          storage_size: bson_to_u64(s.get("storageSize")),
          total_index_size: bson_to_u64(s.get("totalIndexSize")),
        });
      }
    }
    Ok(None) => {}
    Err(err) => stats_errors.push(err),
  }

  match with_deadline(stats_budget, async {
    let mut cursor = coll
      .aggregate(vec![doc! { "$indexStats": {} }])
      .max_time(stats_budget)
      .await
      .map_err(describe_error)?;
    let mut entries = Vec::new();
    while let Some(doc) = cursor.try_next().await.map_err(describe_error)? {
      let name = doc.get_str("name").unwrap_or_default().to_string();
      let accesses = doc.get_document("accesses").ok();
      let ops = accesses.map(|a| bson_to_u64(a.get("ops"))).unwrap_or(0);
      let since = accesses
        .and_then(|a| a.get_datetime("since").ok())
        .and_then(|dt| dt.try_to_rfc3339_string().ok());
      let unused = ops == 0 && name != "_id_";
      entries.push(MongoIndexUsageEntry { name, ops, since, unused });
    }
    Ok::<Vec<MongoIndexUsageEntry>, String>(entries)
  })
  .await
  {
    Ok(entries) => index_usage = entries,
    Err(err) => stats_errors.push(err),
  }

  Ok(MongoCollectionAnalysis {
    sampled_docs,
    truncated_paths_count,
    elapsed_ms: started.elapsed().as_millis() as u64,
    paths,
    storage,
    index_usage,
    stats_unavailable_reason: if stats_errors.is_empty() {
      None
    } else {
      Some(stats_errors.join(" | "))
    },
  })
}

/// 命令结果里 `cursor.firstBatch` 那一批。索引与单个集合的说明都装得进第一批
fn first_batch(reply: &Document) -> Vec<Document> {
  reply
    .get_document("cursor")
    .ok()
    .and_then(|cursor| cursor.get_array("firstBatch").ok())
    .map(|batch| batch.iter().filter_map(|item| item.as_document().cloned()).collect())
    .unwrap_or_default()
}

fn index_row(index: &Document) -> MongoIndex {
  let mut options = index.clone();
  // 版本号与命名空间对人没有信息量；名字和键单独成列
  for key in ["v", "key", "name", "ns"] {
    options.remove(key);
  }
  MongoIndex {
    name: index.get_str("name").unwrap_or_default().to_string(),
    keys: index
      .get_document("key")
      .map(|keys| mongo_shell::format_document(keys, Layout::OneLine))
      .unwrap_or_default(),
    options: if options.is_empty() {
      String::new()
    } else {
      mongo_shell::format_document(&options, Layout::OneLine)
    },
  }
}

/// 键是空文档：索引总得建在某个字段上
pub const MONGO_INDEX_KEYS_EMPTY: &str = "DATAOMNI_MONGO_INDEX_KEYS_EMPTY";
/// 一模一样的索引已经有了，服务端什么都没做。数据是索引名
pub const MONGO_INDEX_EXISTS: &str = "DATAOMNI_MONGO_INDEX_EXISTS";
/// `collMod` 改索引参数非法（如试图改 `_id_`、负数 TTL 或未提供任何修改项）
pub const MONGO_INDEX_MODIFY_INVALID: &str = "DATAOMNI_MONGO_INDEX_MODIFY_INVALID";

/// 建索引。`keys` 与 `options` 就是 mongosh 里 `createIndex(keys, options)` 的两个参数，
/// 返回索引名。
///
/// 发 `createIndexes` 命令本身，选项原样并进索引说明里——和结构页只读原样一个道理，
/// 驱动的 `IndexOptions` 只认它知道的那些。`maxTimeMS` 照查询超时给：大集合上建得太久
/// 就让服务端停下这次建索引，而不是在本机放弃等待、留服务端接着建
pub async fn create_index(
  client: &Client,
  database: &str,
  collection: &str,
  keys: Document,
  options: Document,
  timeout: Duration,
) -> Result<String, String> {
  if keys.is_empty() {
    return Err(MONGO_INDEX_KEYS_EMPTY.to_string());
  }
  let name = match options.get_str("name") {
    Ok(name) => name.to_string(),
    Err(_) => default_index_name(&keys),
  };
  let mut index = doc! { "key": keys, "name": name.as_str() };
  index.extend(options);
  let command = doc! {
    "createIndexes": collection,
    "indexes": [index],
    "maxTimeMS": i64::try_from(timeout.as_millis()).unwrap_or(i64::MAX),
  };
  let db = client.database(database);
  let work = async {
    let reply = db.run_command(command).await.map_err(describe_error)?;
    // 键和选项都相同的索引已经在了：服务端回答 ok，只多一句 note
    if reply_integer(&reply, "numIndexesBefore") == reply_integer(&reply, "numIndexesAfter") {
      return Err(format!("{MONGO_INDEX_EXISTS}: {name}"));
    }
    Ok(name.clone())
  };
  with_deadline(timeout, work).await
}

/// 按名字删索引。`_id_` 服务端自己会拒绝，界面上也不给删的按钮
pub async fn drop_index(
  client: &Client,
  database: &str,
  collection: &str,
  name: &str,
  timeout: Duration,
) -> Result<(), String> {
  let command = doc! {
    "dropIndexes": collection,
    "index": name,
    "maxTimeMS": i64::try_from(timeout.as_millis()).unwrap_or(i64::MAX),
  };
  let db = client.database(database);
  let work = async {
    db.run_command(command).await.map_err(describe_error)?;
    Ok(())
  };
  with_deadline(timeout, work).await
}

/// 组装 `collMod` 索引修改命令，拒绝 `_id_`、空改动与负 TTL 秒数（EG5）
pub fn build_modify_index_command(
  collection: &str,
  name: &str,
  hidden: Option<bool>,
  expire_after_seconds: Option<i64>,
  timeout: Duration,
) -> Result<Document, String> {
  let trimmed = name.trim();
  if trimmed.is_empty() || trimmed == "_id_" {
    return Err(format!("{MONGO_INDEX_MODIFY_INVALID}: cannot modify _id_ or empty index name"));
  }
  if hidden.is_none() && expire_after_seconds.is_none() {
    return Err(format!("{MONGO_INDEX_MODIFY_INVALID}: specify hidden or expireAfterSeconds"));
  }
  if let Some(seconds) = expire_after_seconds {
    if seconds < 0 {
      return Err(format!(
        "{MONGO_INDEX_MODIFY_INVALID}: expireAfterSeconds must be >= 0 (got {seconds})"
      ));
    }
  }
  let mut index = doc! { "name": trimmed };
  if let Some(hidden) = hidden {
    index.insert("hidden", hidden);
  }
  if let Some(seconds) = expire_after_seconds {
    index.insert("expireAfterSeconds", seconds);
  }
  Ok(doc! {
    "collMod": collection,
    "index": index,
    "maxTimeMS": i64::try_from(timeout.as_millis()).unwrap_or(i64::MAX),
  })
}

/// 通过 `collMod` 修改既有索引的 `hidden` 或 TTL `expireAfterSeconds`（拒绝修改 `_id_`）
pub async fn modify_index(
  client: &Client,
  database: &str,
  collection: &str,
  name: &str,
  hidden: Option<bool>,
  expire_after_seconds: Option<i64>,
  timeout: Duration,
) -> Result<(), String> {
  let command =
    build_modify_index_command(collection, name, hidden, expire_after_seconds, timeout)?;
  let db = client.database(database);
  let work = async {
    db.run_command(command).await.map_err(describe_error)?;
    Ok(())
  };
  with_deadline(timeout, work).await
}

/// 建集合，即 mongosh 的 `createCollection(name, options)`：发 `create` 本身，选项原样
/// 并入（校验规则、上限、时序、排序规则……），不经驱动的 `CreateCollectionOptions`——
/// 它不认识的选项会被丢掉。库不存在时服务端顺带建出来，这正是 MongoDB 建库的办法。
/// 已有同名集合时服务端报 `NamespaceExists`，原样给
pub async fn create_collection(
  client: &Client,
  database: &str,
  collection: &str,
  options: Document,
  timeout: Duration,
) -> Result<(), String> {
  if database.trim().is_empty() || collection.trim().is_empty() {
    return Err(MONGO_NAME_EMPTY.to_string());
  }
  let mut command = doc! { "create": collection };
  command.extend(options);
  command.insert("maxTimeMS", i64::try_from(timeout.as_millis()).unwrap_or(i64::MAX));
  let db = client.database(database);
  let work = async {
    db.run_command(command).await.map_err(describe_error)?;
    Ok(())
  };
  with_deadline(timeout, work).await
}

/// 删集合或视图，连同它的索引。撤不回来：界面上先确认
pub async fn drop_collection(
  client: &Client,
  database: &str,
  collection: &str,
  timeout: Duration,
) -> Result<(), String> {
  let db = client.database(database);
  let work = async {
    db.run_command(doc! { "drop": collection }).await.map_err(describe_error)?;
    Ok(())
  };
  with_deadline(timeout, work).await
}

/// 没给名字时 mongosh 起的名字：`字段_方向` 用下划线连起来（`status_1_createdAt_-1`、
/// `title_text`）。同一套命名，建出来的索引在别的工具里看着也一样
fn default_index_name(keys: &Document) -> String {
  keys
    .iter()
    .map(|(field, direction)| {
      let direction = match direction {
        Bson::Int32(value) => value.to_string(),
        Bson::Int64(value) => value.to_string(),
        Bson::Double(value) if value.fract() == 0.0 => format!("{value:.0}"),
        Bson::String(kind) => kind.clone(),
        other => mongo_shell::format_value(other, Layout::OneLine),
      };
      format!("{field}_{direction}")
    })
    .collect::<Vec<_>>()
    .join("_")
}

/// 整篇替换一个文档。
///
/// 条件除了 `_id` 还要求文档与打开时**完全一样**（`$$ROOT` 与 `original` 相等，
/// 字段顺序也算）。否则别人在这期间改过的字段会被这次的整篇替换悄悄盖掉——而编辑框
/// 里那份是打开时的样子，用户根本看不到别人改了什么。`original` 是打开时拿到的文字
/// 读回来的，写法往返无损（`mongo_shell`），所以它就是当时存着的那一份。
///
/// 没匹配上时再看一眼文档还在不在，把「被删了」和「被改了」分开说
pub async fn replace_document(
  client: &Client,
  database: &str,
  collection: &str,
  original: Document,
  replacement: Document,
  timeout: Duration,
) -> Result<(), String> {
  let id = original.get("_id").cloned().ok_or_else(|| MONGO_DOCUMENT_GONE.to_string())?;
  if replacement.get("_id").is_some_and(|replacement_id| *replacement_id != id) {
    return Err(format!("{MONGO_ID_CHANGED}: {}", mongo_shell::format_value(&id, Layout::OneLine)));
  }
  let collection = client.database(database).collection::<Document>(collection);
  let filter = doc! { "_id": id.clone(), "$expr": { "$eq": ["$$ROOT", { "$literal": original }] } };
  let write = async {
    let result = collection.replace_one(filter, replacement).await.map_err(describe_error)?;
    if result.matched_count == 1 {
      return Ok(());
    }
    let still_there =
      collection.count_documents(doc! { "_id": id.clone() }).await.map_err(describe_error)?;
    let id_text = mongo_shell::format_value(&id, Layout::OneLine);
    Err(if still_there > 0 {
      format!("{MONGO_DOCUMENT_CHANGED}: {id_text}")
    } else {
      format!("{MONGO_DOCUMENT_GONE}: {id_text}")
    })
  };
  with_deadline(timeout, write).await
}

/// 插入一个文档，返回它的 `_id` 写法（没写 `_id` 时是服务端生成的那个）
pub async fn insert_document(
  client: &Client,
  database: &str,
  collection: &str,
  document: Document,
  timeout: Duration,
) -> Result<String, String> {
  let collection = client.database(database).collection::<Document>(collection);
  let write = async {
    let result = collection.insert_one(document).await.map_err(describe_error)?;
    Ok(mongo_shell::format_value(&result.inserted_id, Layout::OneLine))
  };
  with_deadline(timeout, write).await
}

/// 按 `_id` 删一个文档。一个都没删到就说「已经不在了」，而不是报成功
pub async fn delete_document(
  client: &Client,
  database: &str,
  collection: &str,
  id: Bson,
  timeout: Duration,
) -> Result<(), String> {
  let collection = client.database(database).collection::<Document>(collection);
  let id_text = mongo_shell::format_value(&id, Layout::OneLine);
  let write = async {
    let result = collection.delete_one(doc! { "_id": id }).await.map_err(describe_error)?;
    if result.deleted_count == 1 {
      Ok(())
    } else {
      Err(format!("{MONGO_DOCUMENT_GONE}: {id_text}"))
    }
  };
  with_deadline(timeout, write).await
}

/// 按条件改 / 删被服务端中途停下了（某个文档过不了校验规则）。没有事务，而服务端这时回答
/// `n: 0, nModified: 0`——在它之前处理过的文档其实已经改掉了，个数谁也不知道（实测，8.0）。
/// 数据是服务端的原话，带上挡住的那个文档的 `_id`
pub const MONGO_BULK_STOPPED: &str = "DATAOMNI_MONGO_BULK_STOPPED";
/// 改的写法是整篇替换（顶层没有 `$` 操作符）：按条件改只能用操作符或管道
pub const MONGO_UPDATE_NOT_OPERATORS: &str = "DATAOMNI_MONGO_UPDATE_NOT_OPERATORS";

#[derive(Debug, Clone, Copy, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct UpdateManyResult {
  pub matched: u64,
  pub modified: u64,
}

/// 按条件改：`updateMany(filter, update)`。`update` 是一个 `$` 操作符的文档，或者一条
/// 聚合管道（数组）。整篇替换的写法在发出去之前就拦下：服务端也会拒，但它的拒绝和
/// 「改到一半被挡住」走的是同一种回答，分不开。
///
/// 不在事务里：中途停下（校验规则挡住某一个、超时）时前面改掉的留着
pub async fn update_many(
  client: &Client,
  database: &str,
  collection: &str,
  filter: Document,
  update: Bson,
  timeout: Duration,
) -> Result<UpdateManyResult, String> {
  if let Bson::Document(update) = &update {
    if update.is_empty() || update.keys().any(|key| !key.starts_with('$')) {
      return Err(MONGO_UPDATE_NOT_OPERATORS.to_string());
    }
  }
  let command = doc! {
    "update": collection,
    "updates": [{ "q": filter, "u": update, "multi": true }],
    "maxTimeMS": i64::try_from(timeout.as_millis()).unwrap_or(i64::MAX),
  };
  let db = client.database(database);
  let work = async {
    let reply = db.run_command(command).await.map_err(describe_error)?;
    bulk_write_error(&reply)?;
    Ok(UpdateManyResult {
      matched: u64::try_from(reply_integer(&reply, "n")).unwrap_or(0),
      modified: u64::try_from(reply_integer(&reply, "nModified")).unwrap_or(0),
    })
  };
  with_deadline(timeout, work).await
}

/// 按条件删：`deleteMany(filter)`，返回删了几个。空条件就是整个集合，拦不拦由界面问
pub async fn delete_many(
  client: &Client,
  database: &str,
  collection: &str,
  filter: Document,
  timeout: Duration,
) -> Result<u64, String> {
  let command = doc! {
    "delete": collection,
    "deletes": [{ "q": filter, "limit": 0 }],
    "maxTimeMS": i64::try_from(timeout.as_millis()).unwrap_or(i64::MAX),
  };
  let db = client.database(database);
  let work = async {
    let reply = db.run_command(command).await.map_err(describe_error)?;
    bulk_write_error(&reply)?;
    Ok(u64::try_from(reply_integer(&reply, "n")).unwrap_or(0))
  };
  with_deadline(timeout, work).await
}

/// 写命令回答 ok 也可能带着 `writeErrors`：那是被中途停下了，回答里的个数这时不作数
fn bulk_write_error(reply: &Document) -> Result<(), String> {
  let first = reply
    .get_array("writeErrors")
    .ok()
    .and_then(|errors| errors.iter().find_map(Bson::as_document));
  let Some(error) = first else {
    return Ok(());
  };
  let failing = error
    .get_document("errInfo")
    .ok()
    .and_then(|info| info.get("failingDocumentId"))
    .map(|id| format!(" · _id: {}", mongo_shell::format_value(id, Layout::OneLine)))
    .unwrap_or_default();
  Err(format!(
    "{MONGO_BULK_STOPPED}: {} (code {}){failing}",
    error.get_str("errmsg").unwrap_or_default(),
    reply_integer(error, "code")
  ))
}

/// 导出文件里每个文档的 JSON 写法，即 mongoexport 的 `--jsonFormat`
#[derive(Debug, Clone, Copy, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum ExtendedJson {
  /// mongoexport 的默认：数字、日期写成普通 JSON，好读；读回来 `Long(5)` 会变成 Int32
  Relaxed,
  /// 每个值都带类型（`{"$numberLong":"5"}`），mongoimport 读回来与原来一模一样
  Canonical,
}

/// 流式 JSON 导出写出器：支持默认 NDJSON（每行一文档）与 `--jsonArray`（标准 JSON 数组）
struct JsonStreamWriter<W: Write> {
  writer: W,
  format: ExtendedJson,
  json_array: bool,
  rows_written: u64,
  bytes_written: u64,
}

impl<W: Write> JsonStreamWriter<W> {
  fn new(writer: W, format: ExtendedJson, json_array: bool) -> Self {
    Self { writer, format, json_array, rows_written: 0, bytes_written: 0 }
  }

  fn write_document(&mut self, document: Document) -> Result<(), QueryError> {
    let write_failed =
      |error: std::io::Error| QueryError::message(format!("{EXPORT_WRITE_FAILED}: {error}"));
    let value = match self.format {
      ExtendedJson::Relaxed => Bson::Document(document).into_relaxed_extjson(),
      ExtendedJson::Canonical => Bson::Document(document).into_canonical_extjson(),
    };
    let payload = serde_json::to_vec(&value)
      .map_err(|error| QueryError::message(format!("{EXPORT_WRITE_FAILED}: {error}")))?;
    if self.json_array {
      let prefix: &[u8] = if self.rows_written == 0 { b"[\n" } else { b",\n" };
      self.writer.write_all(prefix).map_err(write_failed)?;
      self.writer.write_all(&payload).map_err(write_failed)?;
      self.bytes_written += (prefix.len() + payload.len()) as u64;
    } else {
      self.writer.write_all(&payload).map_err(write_failed)?;
      self.writer.write_all(b"\n").map_err(write_failed)?;
      self.bytes_written += (payload.len() + 1) as u64;
    }
    self.rows_written += 1;
    Ok(())
  }

  fn finish(mut self) -> Result<(u64, u64), QueryError> {
    let write_failed =
      |error: std::io::Error| QueryError::message(format!("{EXPORT_WRITE_FAILED}: {error}"));
    if self.json_array {
      let suffix: &[u8] = if self.rows_written == 0 { b"[]\n" } else { b"\n]\n" };
      self.writer.write_all(suffix).map_err(write_failed)?;
      self.bytes_written += suffix.len() as u64;
    }
    self.writer.flush().map_err(write_failed)?;
    Ok((self.rows_written, self.bytes_written))
  }
}

async fn write_cursor_to_file(
  mut cursor: mongodb::Cursor<Document>,
  format: ExtendedJson,
  json_array: bool,
  path: &Path,
  progress: &mut (dyn FnMut(ExportProgress) + Send),
  cancelled: &mut (dyn FnMut() -> bool + Send),
) -> Result<ExportSummary, QueryError> {
  let part_path = part_path_for(path);
  let mut guard = PartFile { path: part_path.clone(), armed: true };
  let file = std::fs::File::create(&part_path).map_err(|error| {
    QueryError::message(format!("{FILE_CREATE_FAILED}: {} · {error}", part_path.display()))
  })?;
  let mut stream_writer = JsonStreamWriter::new(BufWriter::new(file), format, json_array);
  let mut last_report = std::time::Instant::now();
  while let Some(document) =
    cursor.try_next().await.map_err(|error| QueryError::message(describe_error(error)))?
  {
    if cancelled() {
      return Err(QueryError::with_code(EXPORT_CANCELLED_CODE, EXPORT_CANCELLED));
    }
    stream_writer.write_document(document)?;
    if last_report.elapsed() >= PROGRESS_INTERVAL {
      last_report = std::time::Instant::now();
      progress(ExportProgress {
        rows_written: stream_writer.rows_written,
        bytes_written: stream_writer.bytes_written,
      });
    }
  }
  let (rows_written, bytes_written) = stream_writer.finish()?;
  std::fs::rename(&part_path, path).map_err(|error| {
    QueryError::message(format!("{FILE_RENAME_FAILED}: {} · {error}", path.display()))
  })?;
  guard.armed = false;

  progress(ExportProgress { rows_written, bytes_written });
  Ok(ExportSummary { rows_written, bytes_written, path: path.to_string_lossy().to_string() })
}

fn ensure_export_parent_exists(path: &Path) -> Result<(), QueryError> {
  if let Some(parent) = path.parent() {
    if !parent.as_os_str().is_empty() && !parent.exists() {
      return Err(QueryError::message(format!("{DIRECTORY_MISSING}: {}", parent.display())));
    }
  }
  Ok(())
}

/// 把符合条件的**全部**文档按排序写成文件；`json_array = false` 时每行一个文档（`mongoexport` 默认），
/// `json_array = true` 时流式写出标准 JSON 数组（`mongoexport --jsonArray`）。
///
/// 不设时限：导出一个大集合要多久是未知的，停下来靠取消。和 SQL 的导出一样先写
/// `.part` 再改名，中途失败或取消时那半份文件被删掉
#[allow(clippy::too_many_arguments)]
pub async fn export_to_file(
  client: &Client,
  database: &str,
  collection: &str,
  filter: Document,
  sort: Document,
  format: ExtendedJson,
  json_array: bool,
  path: &Path,
  progress: &mut (dyn FnMut(ExportProgress) + Send),
  cancelled: &mut (dyn FnMut() -> bool + Send),
) -> Result<ExportSummary, QueryError> {
  ensure_export_parent_exists(path)?;
  let collection = client.database(database).collection::<Document>(collection);
  let mut action = collection.find(filter);
  if !sort.is_empty() {
    action = action.sort(sort);
  }
  let cursor = action.await.map_err(|error| QueryError::message(describe_error(error)))?;
  write_cursor_to_file(cursor, format, json_array, path, progress, cancelled).await
}

/// 把只读聚合管道的**全部**结果流式写成文件（支持 NDJSON 与 `--jsonArray`）。
/// 入口二次核验管道不含写阶段或服务端 JS 操作符
#[allow(clippy::too_many_arguments)]
pub async fn export_aggregate_to_file(
  client: &Client,
  database: &str,
  collection: &str,
  pipeline: Vec<Document>,
  format: ExtendedJson,
  json_array: bool,
  path: &Path,
  progress: &mut (dyn FnMut(ExportProgress) + Send),
  cancelled: &mut (dyn FnMut() -> bool + Send),
) -> Result<ExportSummary, QueryError> {
  ensure_export_parent_exists(path)?;
  for stage in &pipeline {
    if let Some(disallowed) = find_disallowed_pipeline_operator(&Bson::Document(stage.clone())) {
      return Err(QueryError::message(format!("{MONGO_PIPELINE_WRITES}: {disallowed}")));
    }
  }
  let collection = client.database(database).collection::<Document>(collection);
  let cursor = collection
    .aggregate(pipeline)
    .await
    .map_err(|error| QueryError::message(describe_error(error)))?;
  write_cursor_to_file(cursor, format, json_array, path, progress, cancelled).await
}

/// 兼容保留码（`EG4` 起已支持流式导入 `--jsonArray` JSON 数组）
pub const MONGO_IMPORT_JSON_ARRAY: &str = "DATAOMNI_MONGO_IMPORT_JSON_ARRAY";
/// 这一行读不成一个文档。数据是解析器的原话
pub const MONGO_IMPORT_LINE_INVALID: &str = "DATAOMNI_MONGO_IMPORT_LINE_INVALID";

/// 一次写命令最多带多少个文档、多少字节的 JSON。服务端一条命令的上限是 16 MB，
/// 字节数按文件里的文字算，与 BSON 的大小差不多，留一半的余量
const IMPORT_BATCH_DOCUMENTS: usize = 1000;
const IMPORT_BATCH_BYTES: usize = 8 * 1024 * 1024;
/// 流式切分 JSON 数组时单文档文本硬上限（留足 16 MB BSON 余量并阻断畸形超大文件 OOM）
const MAX_IMPORT_DOCUMENT_BYTES: usize = 20 * 1024 * 1024;
/// 出错的行带回去多少个字符给人看。一行可以是一个 16 MB 的文档
const IMPORT_ERROR_PREVIEW_CHARS: usize = 200;

/// 流式读取导入文件：自动识别 NDJSON（每行一文档）与 `--jsonArray`（顶层 JSON 数组），
/// 逐条产出 `(1-based 起始行号, 原始 JSON 文本)`，绝不把整个文件一次性读入内存
struct ImportSource<R: std::io::BufRead> {
  reader: R,
  mode: ImportSourceMode,
  line: u64,
}

enum ImportSourceMode {
  Ndjson { line_buf: String },
  JsonArray { started: bool, done: bool },
}

impl<R: std::io::BufRead> ImportSource<R> {
  fn open(mut reader: R) -> Result<Self, QueryError> {
    // 跳过可选 UTF-8 BOM
    let buf = reader
      .fill_buf()
      .map_err(|error| QueryError::message(format!("{FILE_READ_FAILED}: {error}")))?;
    if buf.starts_with(&[0xEF, 0xBB, 0xBF]) {
      reader.consume(3);
    }
    let mut line = 1u64;
    let is_array = loop {
      let buf = reader
        .fill_buf()
        .map_err(|error| QueryError::message(format!("{FILE_READ_FAILED}: {error}")))?;
      if buf.is_empty() {
        break false;
      }
      let mut consumed = 0usize;
      let mut found = None;
      for &byte in buf {
        if byte.is_ascii_whitespace() {
          if byte == b'\n' {
            line += 1;
          }
          consumed += 1;
        } else {
          found = Some(byte);
          break;
        }
      }
      reader.consume(consumed);
      if let Some(byte) = found {
        if byte == b'[' {
          reader.consume(1);
          break true;
        }
        break false;
      }
    };

    let mode = if is_array {
      ImportSourceMode::JsonArray { started: false, done: false }
    } else {
      ImportSourceMode::Ndjson { line_buf: String::new() }
    };
    Ok(Self { reader, mode, line })
  }

  fn next_byte(&mut self) -> Result<Option<u8>, QueryError> {
    let buf = self
      .reader
      .fill_buf()
      .map_err(|error| QueryError::message(format!("{FILE_READ_FAILED}: {error}")))?;
    if buf.is_empty() {
      return Ok(None);
    }
    let byte = buf[0];
    self.reader.consume(1);
    if byte == b'\n' {
      self.line += 1;
    }
    Ok(Some(byte))
  }

  fn peek_byte(&mut self) -> Result<Option<u8>, QueryError> {
    let buf = self
      .reader
      .fill_buf()
      .map_err(|error| QueryError::message(format!("{FILE_READ_FAILED}: {error}")))?;
    Ok(buf.first().copied())
  }

  fn skip_ws(&mut self) -> Result<(), QueryError> {
    loop {
      let buf = self
        .reader
        .fill_buf()
        .map_err(|error| QueryError::message(format!("{FILE_READ_FAILED}: {error}")))?;
      if buf.is_empty() {
        return Ok(());
      }
      let mut consumed = 0usize;
      for &byte in buf {
        if byte.is_ascii_whitespace() {
          if byte == b'\n' {
            self.line += 1;
          }
          consumed += 1;
        } else {
          break;
        }
      }
      if consumed == 0 {
        return Ok(());
      }
      self.reader.consume(consumed);
    }
  }

  fn next_entry(&mut self) -> Result<Option<(u64, String)>, QueryError> {
    match &mut self.mode {
      ImportSourceMode::Ndjson { line_buf } => loop {
        line_buf.clear();
        let start_line = self.line;
        let read = self
          .reader
          .read_line(line_buf)
          .map_err(|error| QueryError::message(format!("{FILE_READ_FAILED}: {error}")))?;
        if read == 0 {
          return Ok(None);
        }
        self.line += 1;
        let trimmed = line_buf.trim();
        if trimmed.is_empty() {
          continue;
        }
        return Ok(Some((start_line, trimmed.to_string())));
      },
      ImportSourceMode::JsonArray { .. } => self.next_array_entry(),
    }
  }

  fn next_array_entry(&mut self) -> Result<Option<(u64, String)>, QueryError> {
    let (started, done) = match self.mode {
      ImportSourceMode::JsonArray { started, done } => (started, done),
      ImportSourceMode::Ndjson { .. } => return Ok(None),
    };
    if done {
      return Ok(None);
    }
    self.skip_ws()?;
    if started {
      match self.next_byte()? {
        Some(b',') => self.skip_ws()?,
        Some(b']') => {
          self.mode = ImportSourceMode::JsonArray { started: true, done: true };
          return Ok(None);
        }
        Some(other) => {
          return Err(QueryError::message(format!(
            "{MONGO_IMPORT_LINE_INVALID}: expected ',' or ']' in JSON array, found '{}'",
            other as char
          )));
        }
        None => {
          return Err(QueryError::message(format!(
            "{MONGO_IMPORT_LINE_INVALID}: unexpected EOF before closing ']'"
          )));
        }
      }
    } else if self.peek_byte()? == Some(b']') {
      let _ = self.next_byte()?;
      self.mode = ImportSourceMode::JsonArray { started: true, done: true };
      return Ok(None);
    }

    let start_line = self.line;
    let Some(first) = self.next_byte()? else {
      return Err(QueryError::message(format!(
        "{MONGO_IMPORT_LINE_INVALID}: unexpected EOF in JSON array"
      )));
    };
    let mut raw = Vec::with_capacity(256);
    raw.push(first);
    let push_byte = |raw: &mut Vec<u8>, byte: u8| -> Result<(), QueryError> {
      if raw.len() >= MAX_IMPORT_DOCUMENT_BYTES {
        return Err(QueryError::message(format!(
          "{MONGO_IMPORT_LINE_INVALID}: document exceeds {MAX_IMPORT_DOCUMENT_BYTES} byte limit"
        )));
      }
      raw.push(byte);
      Ok(())
    };

    if first == b'{' || first == b'[' {
      let mut depth = 1usize;
      let mut in_string = false;
      let mut escaped = false;
      while depth > 0 {
        let Some(byte) = self.next_byte()? else {
          return Err(QueryError::message(format!(
            "{MONGO_IMPORT_LINE_INVALID}: unexpected EOF inside JSON element"
          )));
        };
        push_byte(&mut raw, byte)?;
        if in_string {
          if escaped {
            escaped = false;
          } else if byte == b'\\' {
            escaped = true;
          } else if byte == b'"' {
            in_string = false;
          }
        } else {
          match byte {
            b'"' => in_string = true,
            b'{' | b'[' => depth += 1,
            b'}' | b']' => depth -= 1,
            _ => {}
          }
        }
      }
    } else if first == b'"' {
      let mut escaped = false;
      loop {
        let Some(byte) = self.next_byte()? else {
          return Err(QueryError::message(format!(
            "{MONGO_IMPORT_LINE_INVALID}: unexpected EOF inside JSON string"
          )));
        };
        push_byte(&mut raw, byte)?;
        if escaped {
          escaped = false;
        } else if byte == b'\\' {
          escaped = true;
        } else if byte == b'"' {
          break;
        }
      }
    } else {
      while let Some(byte) = self.peek_byte()? {
        if byte == b',' || byte == b']' || byte.is_ascii_whitespace() {
          break;
        }
        let Some(consumed) = self.next_byte()? else { break };
        push_byte(&mut raw, consumed)?;
      }
    }

    self.mode = ImportSourceMode::JsonArray { started: true, done: false };
    let text = String::from_utf8(raw)
      .map_err(|error| QueryError::message(format!("{MONGO_IMPORT_LINE_INVALID}: {error}")))?;
    Ok(Some((start_line, text)))
  }
}

/// `_id` 已经在库里的文档怎么办，即 mongoimport 的 `--mode`
#[derive(Debug, Clone, Copy, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum ImportMode {
  /// 只新增：`_id` 已存在的那一行记成失败，库里那份不动。mongoimport 的默认
  Insert,
  /// 按 `_id` 整份替换，没有的新增。没带 `_id` 的文档照常新增
  Upsert,
}

/// 读出来还没写的一行
struct PendingDocument {
  line: u64,
  document: Document,
  /// 出错时带回去的那一段原文
  preview: String,
}

#[derive(Default)]
struct ImportTally {
  rows_read: u64,
  rows_written: u64,
  rows_failed: u64,
  errors: Vec<ImportRowError>,
  errors_truncated: bool,
}

impl ImportTally {
  fn fail(&mut self, line: u64, message: String, preview: String) {
    self.rows_failed += 1;
    if self.errors.len() < MAX_RECORDED_ERRORS {
      self.errors.push(ImportRowError { line, message, values: vec![preview] });
    } else {
      self.errors_truncated = true;
    }
  }

  fn progress(&self) -> ImportProgress {
    ImportProgress {
      rows_read: self.rows_read,
      rows_inserted: self.rows_written,
      rows_failed: self.rows_failed,
    }
  }
}

/// 读一行 Extended JSON。relaxed 与 canonical 都认，和 mongoimport 一样
fn parse_import_line(text: &str) -> Result<Document, String> {
  let value: serde_json::Value =
    serde_json::from_str(text).map_err(|error| format!("{MONGO_IMPORT_LINE_INVALID}: {error}"))?;
  match Bson::try_from(value) {
    Ok(Bson::Document(document)) => Ok(document),
    Ok(other) => Err(format!("{MONGO_IMPORT_LINE_INVALID}: {}", mongo_shell::value_kind(&other))),
    Err(error) => Err(format!("{MONGO_IMPORT_LINE_INVALID}: {error}")),
  }
}

/// 把一个 mongoexport 格式的文件（每行一个文档）写进集合。
///
/// 分批发写命令，`ordered: false`：一个文档坏了（`_id` 重复、过不了校验规则）只记下
/// 它自己，同一批的其余照常写进去，与 mongoimport 的做法一样。没有事务——取消或出错时
/// 已经写进去的留在库里，`rows_inserted` 是真正写进去的数。
///
/// 发的是 `insert` / `update` 命令本身而不是驱动的 `insert_many`：两种模式的回答
/// 都带 `writeErrors[].index`，才能对回文件里的行号
#[allow(clippy::too_many_arguments)]
pub async fn import_from_file(
  client: &Client,
  database: &str,
  collection: &str,
  mode: ImportMode,
  path: &Path,
  progress: &mut (dyn FnMut(ImportProgress) + Send),
  cancelled: &mut (dyn FnMut() -> bool + Send),
  paused: &mut (dyn FnMut() -> bool + Send),
) -> Result<ImportSummary, QueryError> {
  let file = std::fs::File::open(path).map_err(|error| {
    QueryError::message(format!("{FILE_OPEN_FAILED}: {} · {error}", path.display()))
  })?;
  let mut source = ImportSource::open(BufReader::new(file))?;
  let database = client.database(database);

  let mut tally = ImportTally::default();
  let mut batch: Vec<PendingDocument> = Vec::new();
  let mut batch_bytes = 0usize;
  let mut was_cancelled = false;
  let mut last_report = std::time::Instant::now();
  while let Some((line, text)) = source.next_entry()? {
    tally.rows_read += 1;
    let preview: String = text.chars().take(IMPORT_ERROR_PREVIEW_CHARS).collect();
    match parse_import_line(&text) {
      Ok(document) => {
        batch_bytes += text.len();
        batch.push(PendingDocument { line, document, preview });
      }
      Err(message) => tally.fail(line, message, preview),
    }
    if batch.len() < IMPORT_BATCH_DOCUMENTS && batch_bytes < IMPORT_BATCH_BYTES {
      continue;
    }

    write_import_batch(&database, collection, mode, std::mem::take(&mut batch), &mut tally).await?;
    batch_bytes = 0;
    if cancelled() {
      was_cancelled = true;
      break;
    }
    while paused() {
      if cancelled() {
        was_cancelled = true;
        break;
      }
      tokio::time::sleep(PAUSE_POLL).await;
    }
    if was_cancelled {
      break;
    }
    if last_report.elapsed() >= PROGRESS_INTERVAL {
      last_report = std::time::Instant::now();
      progress(tally.progress());
    }
  }
  if !was_cancelled && !batch.is_empty() {
    write_import_batch(&database, collection, mode, batch, &mut tally).await?;
  }

  progress(tally.progress());
  Ok(ImportSummary {
    rows_read: tally.rows_read,
    rows_inserted: tally.rows_written,
    rows_failed: tally.rows_failed,
    errors: tally.errors,
    errors_truncated: tally.errors_truncated,
    rolled_back: false,
    cancelled: was_cancelled,
  })
}

/// 发一批。命令本身失败（没有权限、连接断了）就停下整个导入：下一批只会以同样的
/// 原因失败；单个文档的失败在回答的 `writeErrors` 里，按下标记到行上
async fn write_import_batch(
  database: &mongodb::Database,
  collection: &str,
  mode: ImportMode,
  batch: Vec<PendingDocument>,
  tally: &mut ImportTally,
) -> Result<(), QueryError> {
  let mut lines = Vec::with_capacity(batch.len());
  let mut documents = Vec::with_capacity(batch.len());
  for pending in batch {
    lines.push((pending.line, pending.preview));
    documents.push(pending.document);
  }
  let command = match mode {
    ImportMode::Insert => doc! { "insert": collection, "documents": documents, "ordered": false },
    ImportMode::Upsert => {
      let updates: Vec<Document> = documents
        .into_iter()
        .map(|document| {
          // 没有 `_id` 就按不出「同一个」，先给它一个，结果就是新增
          let document = if document.contains_key("_id") {
            document
          } else {
            let mut with_id = doc! { "_id": mongodb::bson::oid::ObjectId::new() };
            with_id.extend(document);
            with_id
          };
          let id = document.get("_id").cloned().unwrap_or(Bson::Null);
          doc! { "q": { "_id": id }, "u": document, "upsert": true }
        })
        .collect();
      doc! { "update": collection, "updates": updates, "ordered": false }
    }
  };
  let reply = database
    .run_command(command)
    .await
    .map_err(|error| QueryError::message(describe_error(error)))?;
  if let Ok(concern) = reply.get_document("writeConcernError") {
    return Err(QueryError::message(format!(
      "{MONGO_SERVER_ERROR}: {}",
      concern.get_str("errmsg").unwrap_or_default()
    )));
  }

  if let Ok(write_errors) = reply.get_array("writeErrors") {
    for error in write_errors.iter().filter_map(Bson::as_document) {
      let index = reply_integer(error, "index");
      let Some((line, preview)) = usize::try_from(index).ok().and_then(|index| lines.get(index))
      else {
        continue;
      };
      let message = format!(
        "{MONGO_SERVER_ERROR}: {} (code {})",
        error.get_str("errmsg").unwrap_or_default(),
        reply_integer(error, "code")
      );
      tally.fail(*line, message, preview.clone());
    }
  }
  // `n` 在 update 里是「匹配到的加新增的」，正好是写进去的文档数
  tally.rows_written += u64::try_from(reply_integer(&reply, "n")).unwrap_or(0);
  Ok(())
}

/// 服务端回答里的整数可能是 Int32 也可能是 Int64
fn reply_integer(document: &Document, key: &str) -> i64 {
  match document.get(key) {
    Some(Bson::Int32(value)) => i64::from(*value),
    Some(Bson::Int64(value)) => *value,
    Some(Bson::Double(value)) => *value as i64,
    _ => 0,
  }
}

/// 服务端的 `maxTimeMS` 管不到网络：一条被丢掉的连接上请求能一直挂着。本机再
/// 套一层，多给两秒，让服务端的超时先报出来（它的消息更具体）
pub(crate) async fn with_deadline<T>(
  timeout: Duration,
  work: impl std::future::Future<Output = Result<T, String>>,
) -> Result<T, String> {
  match tokio::time::timeout(timeout + Duration::from_secs(2), work).await {
    Ok(result) => result,
    Err(_) => Err(format!("{MONGO_TIMEOUT}: {}ms", timeout.as_millis())),
  }
}

fn document_row(document: &Document) -> MongoDocumentRow {
  MongoDocumentRow {
    id: document.get("_id").map(|id| mongo_shell::format_value(id, Layout::OneLine)),
    fields: document.iter().map(|(key, value)| (key.clone(), cell(value))).collect(),
  }
}

fn cell(value: &Bson) -> MongoCell {
  let text = mongo_shell::format_value(value, Layout::OneLine);
  let truncated = text.chars().count() > CELL_TEXT_LIMIT;
  MongoCell {
    kind: mongo_shell::value_kind(value),
    text: if truncated { text.chars().take(CELL_TEXT_LIMIT).collect() } else { text },
    truncated,
  }
}

#[cfg(test)]
mod tests {
  use super::*;
  use mongodb::bson::oid::ObjectId;

  #[test]
  fn a_row_keeps_field_order_and_an_id_that_parses_back() {
    let id = ObjectId::new();
    let row = document_row(&doc! { "_id": id, "name": "alice", "age": 41_i64 });
    assert_eq!(row.fields.keys().collect::<Vec<_>>(), ["_id", "name", "age"]);
    assert_eq!(
      row.fields["age"],
      MongoCell { kind: "long", text: "Long('41')".to_string(), truncated: false }
    );
    let id_text = row.id.unwrap_or_default();
    assert_eq!(mongo_shell::parse_value(&id_text), Ok(Bson::ObjectId(id)));
  }

  #[test]
  fn fields_go_out_as_ordered_pairs_so_numeric_names_keep_their_place() {
    let row = document_row(&doc! { "name": "a", "2024": 7_i32 });
    let wire = serde_json::to_value(&row).unwrap_or_default();
    assert_eq!(wire["fields"][0][0], "name");
    assert_eq!(wire["fields"][1][0], "2024");
    assert_eq!(wire["fields"][1][1]["text"], "7");
  }

  #[test]
  fn a_huge_cell_is_cut_and_says_so() {
    let row = document_row(&doc! { "blob": "x".repeat(CELL_TEXT_LIMIT * 2) });
    let cell = &row.fields["blob"];
    assert!(cell.truncated);
    assert_eq!(cell.text.chars().count(), CELL_TEXT_LIMIT);
  }

  #[test]
  fn an_index_row_splits_name_and_keys_from_the_rest() {
    let row = index_row(&doc! {
      "v": 2,
      "key": { "status": 1, "createdAt": -1 },
      "name": "status_1_createdAt_-1",
      "unique": true,
      "partialFilterExpression": { "status": { "$exists": true } },
    });
    assert_eq!(row.name, "status_1_createdAt_-1");
    assert_eq!(row.keys, "{ status: 1, createdAt: -1 }");
    assert_eq!(
      row.options,
      "{ unique: true, partialFilterExpression: { status: { $exists: true } } }"
    );
    // 只有名字和键的（`_id_`）：选项是空串，不是 `{}`
    assert_eq!(index_row(&doc! { "v": 2, "key": { "_id": 1 }, "name": "_id_" }).options, "");
  }

  #[test]
  fn an_import_line_reads_both_extended_json_forms_and_nothing_but_documents() {
    let canonical = parse_import_line(r#"{"n":{"$numberLong":"5"},"d":{"$numberDouble":"3.0"}}"#);
    assert_eq!(canonical, Ok(doc! { "n": 5_i64, "d": 3.0 }));
    let relaxed = parse_import_line(r#"{"n":5,"at":{"$date":"2024-01-05T12:30:45.123Z"}}"#);
    assert!(matches!(
      relaxed.as_ref().map(|document| document.get("at")),
      Ok(Some(Bson::DateTime(_)))
    ));
    for bad in ["[1, 2]", "42", "{n: 1}"] {
      let error = parse_import_line(bad).expect_err(bad);
      assert!(error.starts_with(MONGO_IMPORT_LINE_INVALID), "{bad}: {error}");
    }
  }

  #[test]
  fn an_unnamed_index_is_named_the_way_mongosh_names_it() {
    assert_eq!(default_index_name(&doc! { "status": 1, "createdAt": -1 }), "status_1_createdAt_-1");
    assert_eq!(default_index_name(&doc! { "title": "text" }), "title_text");
    assert_eq!(default_index_name(&doc! { "n": 1.0, "at": Bson::Int64(-1) }), "n_1_at_-1");
  }

  #[test]
  fn a_pipeline_is_an_array_of_stages_and_never_writes() {
    let parse = |text: &str| parse_pipeline(mongo_shell::parse_value(text).expect("value"));
    assert_eq!(parse("[{ $match: { a: 1 } }, { $count: 'n' }]").map(|stages| stages.len()), Ok(2));
    assert_eq!(parse("{ $match: { a: 1 } }").map(|stages| stages.len()), Ok(1), "one stage alone");
    assert_eq!(
      parse("[{ $match: {} }, { $out: 'copy' }]"),
      Err(format!("{MONGO_PIPELINE_WRITES}: $out"))
    );
    assert_eq!(
      parse("[{ $merge: { into: 'x' } }]"),
      Err(format!("{MONGO_PIPELINE_WRITES}: $merge"))
    );
    assert_eq!(parse("[{ $match: {} }, 3]"), Err(format!("{MONGO_PIPELINE_INVALID}: #2")));
    assert!(parse("'text'").is_err_and(|error| error.starts_with(MONGO_PIPELINE_INVALID)));
  }

  #[test]
  fn a_view_result_without_id_has_no_id() {
    assert_eq!(document_row(&doc! { "total": 3 }).id, None);
  }

  #[test]
  fn tls_modes_map_to_what_the_other_databases_mean_by_them() {
    assert!(matches!(tls_options(TlsMode::Disabled, None, None), Some(Tls::Disabled)));
    let Some(Tls::Enabled(required)) = tls_options(TlsMode::Required, None, None) else {
      panic!("要求 TLS 就该开着");
    };
    assert_eq!(required.allow_invalid_certificates, Some(true));
    let Some(Tls::Enabled(verify_ca)) = tls_options(TlsMode::VerifyCa, Some("/ca.pem"), None)
    else {
      panic!("校验 CA 就该开着");
    };
    assert_eq!(verify_ca.allow_invalid_certificates, None);
    assert_eq!(verify_ca.ca_file_path, Some(std::path::PathBuf::from("/ca.pem")));
    let Some(Tls::Enabled(full)) = tls_options(TlsMode::VerifyFull, None, None) else {
      panic!("完整校验就该开着");
    };
    assert_eq!(full.allow_invalid_certificates, None);
  }

  /// 三种形状各一份：经典引擎、SBE 的 `queryPlan`、聚合的 `stages`
  #[test]
  fn an_explain_reply_is_summarized_whatever_its_shape() {
    let classic = doc! {
      "queryPlanner": { "winningPlan": {
        "stage": "FETCH", "inputStage": { "stage": "IXSCAN", "indexName": "email_1" }
      } },
      "executionStats": { "nReturned": 1, "totalDocsExamined": 1, "totalKeysExamined": 1, "executionTimeMillis": 0 },
    };
    let summary = summarize_explain(&classic);
    assert_eq!(
      summary.stages,
      vec![
        PlanStage { depth: 0, stage: "FETCH".into(), index: None },
        PlanStage { depth: 1, stage: "IXSCAN".into(), index: Some("email_1".into()) },
      ]
    );
    assert_eq!(
      (summary.returned, summary.docs_examined, summary.keys_examined),
      (Some(1), Some(1), Some(1))
    );

    let sbe = doc! { "queryPlanner": { "winningPlan": { "queryPlan": {
      "stage": "GROUP", "inputStage": { "stage": "COLLSCAN" }
    } } } };
    let names: Vec<_> =
      summarize_explain(&sbe).stages.into_iter().map(|stage| stage.stage).collect();
    assert_eq!(names, ["GROUP", "COLLSCAN"]);

    let staged = doc! { "stages": [
      { "$cursor": {
        "queryPlanner": { "winningPlan": { "stage": "COLLSCAN" } },
        "executionStats": { "nReturned": Bson::Int64(4), "totalDocsExamined": 4.0 },
      } },
      { "$lookup": {} },
      { "$project": {} },
    ] };
    let summary = summarize_explain(&staged);
    let stages: Vec<_> =
      summary.stages.iter().map(|stage| (stage.depth, stage.stage.as_str())).collect();
    assert_eq!(stages, [(0, "$project"), (1, "$lookup"), (2, "COLLSCAN")]);
    assert_eq!((summary.returned, summary.docs_examined), (Some(4), Some(4)));
  }

  #[tokio::test]
  async fn the_auth_database_defaults_to_admin() {
    let source = |database: &str| {
      let profile = ConnectionProfile {
        username: "reader".to_string(),
        database: Some(database.to_string()),
        ..Default::default()
      };
      async move {
        let options = MongoTarget::from_profile(&profile).options().await.expect("直连不查 DNS");
        options.credential.and_then(|credential| credential.source)
      }
    };
    assert_eq!(source("").await.as_deref(), Some("admin"));
    assert_eq!(source("app").await.as_deref(), Some("app"));
  }

  #[test]
  fn analyze_bson_documents_detects_type_drift_arrays_and_caps_path_explosion() {
    let mut docs = Vec::new();
    for i in 0..400usize {
      let mut deep = doc! { "leaf": i as i32 };
      for lvl in (0..11).rev() {
        deep = doc! { format!("l{lvl}"): deep };
      }
      let mut dyn_obj = Document::new();
      dyn_obj.insert(format!("k_{i}"), i as i32);

      let mut d = doc! {
        "user": {
          "age": if i % 4 == 0 { Bson::String("25".into()) } else if i % 10 == 0 { Bson::Null } else { Bson::Int32(25) }
        },
        "items": (0..(i % 5)).map(|n| Bson::Document(doc! { "price": (n as f64) * 2.5 })).collect::<Vec<_>>(),
        "deep": deep,
        "dyn": dyn_obj,
      };
      if i % 2 == 0 {
        d.insert("optional", "yes");
      }
      docs.push(d);
    }

    let (paths, truncated) = analyze_bson_documents(&docs);
    assert_eq!(paths.len(), MONGO_SCHEMA_MAX_PATHS);
    assert!(truncated > 0);

    let age = paths.iter().find(|p| p.path == "user.age").expect("user.age");
    assert_eq!(age.present_count, 400);
    assert_eq!(age.missing_count, 0);
    assert!(age.explicit_null_count > 0);
    assert!(age.has_type_drift, "int32 + string must flag type drift");

    let opt = paths.iter().find(|p| p.path == "optional").expect("optional");
    assert_eq!(opt.present_count, 200);
    assert_eq!(opt.missing_count, 200);
    assert_eq!(opt.explicit_null_count, 0);
    assert!(!opt.has_type_drift);

    let items = paths.iter().find(|p| p.path == "items").expect("items");
    let arr = items.array_len.as_ref().expect("array_len");
    assert_eq!((arr.min, arr.max), (0, 4));
    assert!(paths.iter().any(|p| p.path == "items[].price"));
  }

  #[test]
  fn parse_pipeline_rejects_nested_writes_and_server_js() {
    let parse = |text: &str| parse_pipeline(mongo_shell::parse_value(text).expect("value"));
    assert_eq!(
      parse("[{ $lookup: { from: 'b', pipeline: [{ $out: 'x' }], as: 'joined' } }]"),
      Err(format!("{MONGO_PIPELINE_WRITES}: $out"))
    );
    assert_eq!(
      parse("[{ $match: { $where: 'this.a > 1' } }]"),
      Err(format!("{MONGO_PIPELINE_WRITES}: $where"))
    );
    assert_eq!(
      parse("[{ $addFields: { x: { $function: { body: 'function(){return 1}', args: [], lang: 'js' } } } }]"),
      Err(format!("{MONGO_PIPELINE_WRITES}: $function"))
    );
    assert_eq!(
      parse("[{ $group: { _id: null, avg: { $accumulator: { init: 'function(){}' } } } }]"),
      Err(format!("{MONGO_PIPELINE_WRITES}: $accumulator"))
    );
  }

  #[test]
  fn import_source_streams_ndjson_and_json_array_with_line_numbers_and_escapes() {
    use std::io::Cursor;

    // 1) NDJSON with blank lines & UTF-8 BOM
    let ndjson = "\u{feff}\n{\"a\": 1}\n\n{\"b\": \"hello\"}\n";
    let mut src = ImportSource::open(Cursor::new(ndjson.as_bytes())).expect("open ndjson");
    let mut entries = Vec::new();
    while let Some(item) = src.next_entry().expect("entry") {
      entries.push(item);
    }
    assert_eq!(entries, vec![(2, "{\"a\": 1}".to_string()), (4, "{\"b\": \"hello\"}".to_string())]);

    // 2) Multi-line pretty-printed --jsonArray with nested braces/brackets inside strings & escaped quotes
    let array_input = "\u{feff}[\n  {\n    \"msg\": \"a { [ ] } \\\" \\\\ b\",\n    \"arr\": [1, 2]\n  },\n  123,\n  {\"ok\": true}\n]\n";
    let mut src = ImportSource::open(Cursor::new(array_input.as_bytes())).expect("open array");
    let mut entries = Vec::new();
    while let Some(item) = src.next_entry().expect("array entry") {
      entries.push(item);
    }
    assert_eq!(entries.len(), 3);
    assert_eq!(entries[0].0, 2);
    assert_eq!(entries[1], (6, "123".to_string()));
    assert_eq!(entries[2], (7, "{\"ok\": true}".to_string()));
    let parsed0 = parse_import_line(&entries[0].1).expect("parse doc 0");
    assert_eq!(parsed0.get_str("msg").expect("msg"), "a { [ ] } \" \\ b");
    assert!(parse_import_line(&entries[1].1).is_err());

    // 3) Empty JSON array []
    let mut empty = ImportSource::open(Cursor::new(b"  [ \n ] ")).expect("empty array");
    assert_eq!(empty.next_entry().expect("none"), None);

    // 4) Unclosed array returns structured error
    let mut bad = ImportSource::open(Cursor::new(b"[{\"a\": 1}")).expect("unclosed");
    assert!(bad.next_entry().expect("first").is_some());
    let err = bad.next_entry().expect_err("must fail on EOF");
    assert!(err.message.starts_with(MONGO_IMPORT_LINE_INVALID), "{err}");
  }

  #[test]
  fn json_stream_writer_formats_ndjson_and_json_array_roundtrip() {
    use std::io::Cursor;

    let docs =
      vec![doc! { "_id": 1i64, "label": "alpha" }, doc! { "_id": 2i64, "nested": { "k": "v" } }];

    // --jsonArray canonical roundtrip back through ImportSource
    let mut out = Vec::new();
    let mut writer = JsonStreamWriter::new(&mut out, ExtendedJson::Canonical, true);
    for d in &docs {
      writer.write_document(d.clone()).expect("write");
    }
    let (rows, bytes) = writer.finish().expect("finish");
    assert_eq!(rows, 2);
    assert_eq!(bytes, out.len() as u64);
    let text = String::from_utf8(out).expect("utf8");
    assert!(text.starts_with("[\n") && text.ends_with("\n]\n"), "{text}");
    let mut reader = ImportSource::open(Cursor::new(text.as_bytes())).expect("open roundtrip");
    let mut roundtripped = Vec::new();
    while let Some((_, raw)) = reader.next_entry().expect("read") {
      roundtripped.push(parse_import_line(&raw).expect("parse"));
    }
    assert_eq!(roundtripped, docs);

    // Empty JSON array writes []\n
    let mut empty_out = Vec::new();
    let writer = JsonStreamWriter::new(&mut empty_out, ExtendedJson::Relaxed, true);
    let (rows, bytes) = writer.finish().expect("finish empty");
    assert_eq!((rows, bytes), (0, 3));
    assert_eq!(empty_out, b"[]\n");
  }

  #[test]
  fn modify_index_command_validates_id_ttl_and_hidden_options() {
    let t = Duration::from_secs(5);
    assert!(build_modify_index_command("orders", "_id_", Some(true), None, t)
      .expect_err("must reject _id_")
      .starts_with(MONGO_INDEX_MODIFY_INVALID));
    assert!(build_modify_index_command("orders", "  ", Some(true), None, t)
      .expect_err("must reject blank")
      .starts_with(MONGO_INDEX_MODIFY_INVALID));
    assert!(build_modify_index_command("orders", "createdAt_1", None, None, t)
      .expect_err("must reject empty patch")
      .starts_with(MONGO_INDEX_MODIFY_INVALID));
    assert!(build_modify_index_command("orders", "createdAt_1", None, Some(-1), t)
      .expect_err("must reject negative ttl")
      .starts_with(MONGO_INDEX_MODIFY_INVALID));

    let hide = build_modify_index_command("orders", "email_1", Some(true), None, t).expect("hide");
    assert_eq!(hide.get_str("collMod"), Ok("orders"));
    let idx = hide.get_document("index").expect("index doc");
    assert_eq!(idx.get_str("name"), Ok("email_1"));
    assert_eq!(idx.get_bool("hidden"), Ok(true));
    assert!(!idx.contains_key("expireAfterSeconds"));

    let ttl = build_modify_index_command("sessions", "exp_1", Some(false), Some(3600), t)
      .expect("ttl + unhide");
    let idx = ttl.get_document("index").expect("index doc");
    assert_eq!(idx.get_bool("hidden"), Ok(false));
    assert_eq!(idx.get_i64("expireAfterSeconds"), Ok(3600));
  }
}
