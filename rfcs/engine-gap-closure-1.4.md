# RFC：`v1.4.0` 集成数据库缺口收口方案（`EG0–EG8`）

- **状态**：规划定稿（2026-11-28，待用户确认后逐项 TDD 推进）
- **目标版本**：`v1.4.0`（在正式启动商业企业版 `v2.0` 扩展边界之前，将开源底座已集成数据库的「应用侧可补缺口」彻底收口）
- **定位**：只补**真实存在的应用侧功能缺口与冒烟测试夹具偏差**；对数据库引擎本身固有特性（如 ClickHouse 无通用事务、CockroachDB / openGauss 协议不返约束名）坚持诚实标注、不做脆弱伪装。

---

## 1. 架构师评估（当前版本限定）

### 1.1 逐库盘点：哪些是「真缺口（要补）」，哪些是「服务端固有特性（不硬补）」

| 引擎 | 现状标记 | 归类 | 本轮决策与最小真实缝 |
| --- | --- | --- | --- |
| **达梦 DM8** | `PENDING_FEATURES` 含 `structureEditing`、`explain` | **真缺口** | **必做**：补齐可视化改结构（`tableDdl.ts` / `TableStructureEditor`）；先做 `EG0-E1` 实测 ODBC `EXPLAIN` 游标/方案，通过则同步放开 `explain`（`explain.rs` 已具备 `PlanDialect::Dameng`） |
| **Redis** | 缺客户端证书（mTLS）；Cluster / Sentinel + TLS 未实测 | **真缺口** | **必做**：`redis.rs:303` 已使用 `redis::TlsCertificates { client_tls: None, root_cert }`，`ConnectionProfile` 已有 `client_certificate_path` / `client_key_path`，补齐 `ClientTlsConfig` 与本地 rustls mTLS mock 测试 |
| **OpenSearch** | 只读账号列不出对象树 | **真缺口** | **必做**：`elasticsearch.rs:259` `GET /_resolve/index/*` 遇 `403` 时降级 `GET /_cat/indices?format=json&h=index` + `GET /_cat/aliases?format=json&h=alias`（再退 `GET /_alias`），保持 `.` 系统索引过滤 |
| **MongoDB** | 不支持 `--jsonArray` 导入导出、聚合管道结果导出、`collMod` 改索引 | **真缺口** | **必做**：`mongodb.rs:1371/1552` 补齐流式 JSON 数组导入（逐对象解析不整文件塞内存）、`--jsonArray` 导出、聚合管道结果导出与 `collMod` 索引修改（TTL / `hidden`） |
| **Elasticsearch** | 仅支持单节点直连 | **真缺口（P1）** | **要做**：支持逗号分隔多 seed 节点配置（无损兼容 `connections.json`），探测/请求遇网络故障按序故障转移并保持 TLS 主机名校验证书 |
| **TiDB / OceanBase / CockroachDB / openGauss** | 冒烟测试 2–3 条夹具差异（`HANDLER` / `wait_timeout`） | **夹具偏差** | **必做（承接 `V2`）**：在 `database_smoke.rs` 按服务端真实能力探测裁剪不适用语句，实现兼容库冒烟「绿 = 正常，红 = 退化」 |
| **国产/分析协议兼容库（Doris / StarRocks）** | 可经 MySQL 入口直连但无快捷预设与目录/计划适配 | **低成本增量（P2）** | **要做**：新增连接表单快捷预设，复用 `sqlx-mysql`，识别 `VERSION()` 适配只读/分析库差异与冒烟基线 |
| **Oracle Wallet / TCPS TLS & 原生 JSON/VECTOR** | 需真库与 `odpi` `TNS_ADMIN` 实测 | **实验先行（P2）** | 先做 `EG0-E2` 最小实验验证 `oracle` crate 的 `TNS_ADMIN`/Wallet 路径与无全局环境变量污染方案；未验证前不盲写 |
| **ClickHouse CSV 导入** | `GAPS_BY_DESIGN`（无事务） | **当前版本仍保持边界 / 可选显式非事务追加** | 见 §1.2 重估条件：仅在明确标注「非事务分批追加、失败已写批次保留」且不破坏 `csv_import` 事务契约时引入（列为可选 `EG8`） |
| **MongoDB JS 脚本引擎 / ClickHouse 事务 / MySQL 5.7 TLS** | 服务端或架构边界 | **不做** | 属引擎固有特性或违背轻量定位，维持诚实提示 |

### 1.2 工程约束红线

1. **落盘配置前后向兼容**：所有新增连接 `options` 键（如 ES 多 seed、Redis 客户端证书展示）必须保持 `fixtures/on-disk-0.5/` 与 `fixtures/contract-conformance.json` 无损兼容，绝不破坏既有 `connections.json` 与 `<id>#agent` v2 HMAC 签名语义。
2. **文件与网络路径安全**：所有新增导入导出路径必须经过 `services/path_guard.rs`；所有新增本地 HTTP mock 单元测试中的 `reqwest::Client` 必须显式 `.no_proxy()`；所有新增非测试 Rust 代码零 `.unwrap()` / `.expect()`。
3. **不新增过度抽象**：严格在现有模块接缝内增量修改，不引入新的泛型驱动 trait。

---

## 2. 分批执行规划（`EG0–EG8`）

### Phase 0：前置小实验（`EG0`，先证伪再动手）

- **`EG0-E1` 达梦 DM8 ODBC `EXPLAIN` 可行性实验（2026-12-29 `cu` 真库实测通过）**
  - 环境：`xuxuclassmate/dameng:latest`（DM8 V8，UTF-8）+ 官方 `/opt/dmdbms/bin/libdodbc.so`（unixODBC 2.3.9，临时 `dm_svc.conf` `CHAR_CODE=(PG_UTF8)`）。
  - 实测结论：
    1. 裸 `EXPLAIN <sql>` 经官方 `libdodbc.so` 不可行：`SQLPrepare + SQLExecute` 报 `HY000 / -2002 (Try to execute unprepared SQL)`，`SQLExecDirect` 返回 `SQL_SUCCESS` 但 `SQLNumResultCols = 0` 且 `SQLMoreResults = SQL_NO_DATA`。
    2. `EXPLAIN FOR <sql>` 在 `SQLExecDirect` 与 `SQLPrepare + SQLExecute` 下均稳定返回 **19 列结构化执行计划结果集**（`PLAN_ID`、`LEVEL_ID`、`OPERATION`、`TAB_NAME`、`IDX_NAME`、`SCAN_TYPE`、`SCAN_RANGE`、`ROW_NUMS`、`BYTES`、`COST`、`CPU_COST`、`IO_COST`、`FILTER`、`JOIN_COND`、`ADVICE_INFO`、`PSTART`、`PSTOP` 等）；`SQLPrepare` 后执行前 `SQLNumResultCols` 为 `0`，执行后为 `19`。
    3. 边界与安全验证：35 步多表 `JOIN` + `UNION ALL` + 子查询 + 中文条件（`u.NAME <> '中文用户'`）按 `LEVEL_ID`（`0..16`）完整还原树结构且 UTF-8 无乱码；可空字符列由达梦返回字面量 4 字符 `"NULL"`（非 SQL NULL），解析器须滤除；`WITH` CTE、行/块注释与 `INSERT`/`UPDATE`/`DELETE` DML 均支持且 DML 零副作用；在活跃写事务中执行不隐式提交（`ROLLBACK` 正常撤销未提交写入）；最小权限只读用户（仅 `GRANT SELECT`）可直接运行。
    4. 临时表与只读事务差异：`EXPLAIN FOR` 内部写入会话级全局临时表 `##PLAN_TABLE`（`TEMPORARY=Y, DURATION=SYS$SESSION`，已由 `object_catalog` / `completion_catalog` / `er_diagram` 过滤 `##%`），在 `SET TRANSACTION READ ONLY` 下报 `-6506 (Readonly transaction)`；因此 CLI/MCP `Opened::explain` 对 `Pool::Dameng(_)` 沿用 `Pool::Oracle(_)` 策略跳过 `SET TRANSACTION READ ONLY`（用户 SQL 已先经 `read_only_gate` 校验且 `EXPLAIN FOR` 仅编译不执行）。
  - 落地：切为 `EXPLAIN FOR <sql>` + 19 列结构化解析 `parse_dameng`，摘除 `PENDING_FEATURES.Dameng` 的 `'explain'`，并补齐 `dameng_smoke.rs` 真库回归。
- **`EG0-E2` Oracle Wallet / TCPS TLS 隔离实验（可选，依赖真库）**
  - 目标：验证 `oracle` crate（ODPI-C）能否通过连接级 `Connector::config_dir(...)` 指定单连接 Wallet 目录，**绝不修改进程全局 `TNS_ADMIN` 环境变量**（避免重蹈 `H3` 多线程 UB 覆辙）。

### Phase 1：零外部依赖、高确定性缺口收口（`EG1–EG5`，P0/P1）

- **`EG1` 达梦 DM8 可视化建表与改结构（`structureEditing`）+ `EXPLAIN` 联动收口**
  - 接缝：`src/utils/tableDdl.ts`、`src/utils/tableDdl.test.ts`、`src/contracts/databaseSupport.ts`、`src-tauri/src/services/dameng.rs`、`src/components/TableStructureEditor.tsx`。
  - 实现：
    - 为 `dameng` 补齐 `CREATE TABLE`、增列 `ALTER TABLE ... ADD (...)`、改列 `MODIFY (...)`、删列 `DROP COLUMN ...`、改列名 `RENAME COLUMN ... TO ...`、改表名 `ALTER TABLE ... RENAME TO ...`、`COMMENT ON TABLE/COLUMN` 及索引/外键 DDL 生成（兼容达梦大写标识符折叠规则）；
    - 将每条独立 DDL 在预览里明确标注（同 Oracle 非单事务 DDL 诚实提示）；
    - 从 `PENDING_FEATURES[DatabaseType.Dameng]` 移除 `'structureEditing'`（并按 `EG0-E1` 实测结果决定是否一并移除 `'explain'`）。
  - 验收：`tableDdl.test.ts` 覆盖全部达梦建表/改表正反例 + `sqlDialectTraits.test.ts` + 如 `cu` DM8 在线则跑真库改表冒烟。

- **`EG2` Redis mTLS 客户端证书支持 + Cluster / Sentinel TLS 收口**
  - 接缝：`src-tauri/src/services/redis.rs`、`src-tauri/src/models/mod.rs`、`src/components/ConnectionForm.tsx`、`src/utils/redisConnection.ts`。
  - 实现：
    - `RedisTarget` 携带 `client_certificate_path` 与 `client_key_path`；`root_certificate()` 升级为 `tls_certificates()`，在提供成对证书/私钥时构造 `redis::ClientTlsConfig { client_cert, client_key }`（仅填其一时返回明确结构化报错，拒绝静默忽略）；
    - 单机、Sentinel（哨兵询问 + 主节点建连）与 Cluster 三路径统一复用同一份 `TlsCertificates`；
    - `ConnectionForm.tsx` 在 Redis 开启 TLS 时开放客户端证书与私钥路径输入（与 PostgreSQL / MySQL / MongoDB 一致）；
    - 编写本地 `tokio-rustls` mTLS 服务端单测：无客户端证书拒连、带正确客户端证书建连成功、缺私钥文件报错清晰。

- **`EG3` OpenSearch 只读账号对象树降级兼容**
  - 接缝：`src-tauri/src/services/elasticsearch.rs`、`src-tauri/tests/elasticsearch_smoke.rs`。
  - 实现：
    - `list_objects` 在 `GET /_resolve/index/*` 返回 `403` 时，不立即失败，依次尝试：
      1. `GET /_cat/indices?format=json&h=index` 与 `GET /_cat/aliases?format=json&h=alias`（单个返回 `403` 独立忽略，成功侧正常汇总）；
      2. 若两者皆 `403`，回退 `GET /_alias` 解析顶层索引名与嵌套别名名；
      3. 全部 `403` 才返回原 `ES_NO_PERMISSION`；
    - 保持 `.` 开头系统索引过滤，避免 `.opendistro_security` 等污染对象树；
    - 补齐本地 mock HTTP（`.no_proxy()`）单元测试覆盖 ES 正常路径、OpenSearch `_resolve` 403 → `_cat` 降级、`_cat` 403 → `_alias` 降级与全 403 报错四条路径。

- **`EG4` MongoDB `--jsonArray` 流式导入导出 & 聚合管道结果导出**
  - 接缝：`src-tauri/src/services/mongodb.rs`、`src-tauri/src/commands/mongodb_commands.rs`、`src/components/MongoCollectionViewer.tsx`、`src/utils/mongoExport.ts`（或纯函数扩展）。
  - 实现：
    - **流式 JSON Array 导入**：扩展 `import_from_file` 识别首非空白字节为 `[` 的 JSON 数组文件，使用受限字节缓冲的流式状态机逐个切分顶层 JSON 对象（跳过字符串内括号与转义，单文档受现有字节上限约束），复用现有批量写与行号/序号错误回传，移除 `MONGO_IMPORT_JSON_ARRAY` 拦截；
    - **`--jsonArray` 导出**：`export_to_file` 新增 `json_array: bool` 选项（默认 `false` 保持 NDJSON 向后兼容），为 `true` 时流式写出 `[\n...\n]\n`（空结果写出 `[]\n`）；
    - **聚合管道结果导出**：新增 `export_aggregate_to_file`（走只读管道安全校验，拦截 `$out`/`$merge`/`$where`/`$function`），前端聚合视图新增「导出结果」按钮，复用后台导出进度与取消框架，路径经 `path_guard` 校验。

- **`EG5` MongoDB `collMod` 索引修改（TTL / `hidden`）**
  - 接缝：`src-tauri/src/services/mongodb.rs`、`src-tauri/src/commands/mongodb_commands.rs`、`src/components/MongoCollectionViewer.tsx`。
  - 实现：
    - 后端新增 `modify_index`（发送 `collMod: collection, index: { name, expireAfterSeconds?, hidden? }`，拒绝修改 `_id_`）；
    - 前端结构页「索引」列表新增隐藏/取消隐藏与修改 TTL 秒数操作（走确认提示并遵守 `PROD` 警示，预览完整 `collMod` 命令文档）。

### Phase 2：高可用连接、兼容库预设与冒烟稳态（`EG6–EG8`，P1/P2）

- **`EG6` Elasticsearch / OpenSearch 多 seed 节点故障转移**
  - 接缝：`src-tauri/src/services/elasticsearch.rs`、`src/components/ConnectionForm.tsx`、`src-tauri/src/models/mod.rs`。
  - 实现：
    - `options.seedNodes` 支持逗号/换行分隔备用节点（无损兼容既有单节点配置，且已自动纳入 `H6` v2 Agent HMAC 签名覆盖范围）；
    - `EsPool` 维护候选节点列表，在网络超时/连接拒绝/502/503/504 时按序切换下一个健康节点（仅对幂等读或尚未发出的建连探测重试，绝不盲目重复提交写请求）；
    - 本地多端口 mock HTTP（`.no_proxy()`）验证首节点宕机自动切次节点、写请求不重复提交。

- **`EG7` 兼容库冒烟夹具收口（承接 `V2`）+ Apache Doris / StarRocks 快捷预设**
  - 接缝：`src-tauri/tests/database_smoke.rs`、`src/utils/serverPresets.ts`、`src/components/ConnectionForm.tsx`。
  - 实现：
    - 在 `database_smoke.rs` 为 `HANDLER` 与 `wait_timeout` 用例增加服务端版本/能力探测（识别 TiDB / OceanBase 时走各自语义验证或明确标记不支持，不再伪红），推进 `V2` Nightly 连续四周全绿；
    - 新增 **Apache Doris**（默认端口 `9030`，MySQL 协议）与 **StarRocks**（默认端口 `9030`，MySQL 协议）快捷预设，并核验 `VERSION()` 探测与只读分析行为。

- **`EG8`（可选，按确认结果）ClickHouse 非事务批量追加 CSV 导入 & Oracle Wallet 实验跟进**
  - ClickHouse：若决定开放，须在对话框与确认栏醒目标注「ClickHouse 无事务：分批写入失败后已提交批次不会回滚」，复用 HTTP `INSERT INTO ... FORMAT CSVWithNames` 流式分批写入，不改动关系库事务性 `csv_import` 契约；
  - Oracle Wallet：视 `EG0-E2` 实验结果决定是否落地 `TNS_ADMIN` 单连接 `config_dir` 注入与 mTLS 冒烟。

---

## 3. 验收标准

1. 每项任务严格遵循 TDD（先写失败单测/mock 集成测试 → 实现最小改动 → 全绿）+ 原子提交 + 更新 `TODOs.md`；
2. 全量闸门：`bun run lint && bun run typecheck && bun run test`、`cargo fmt --check`、`cargo test --lib` 与默认 / `--no-default-features` / `--features odbc` 三特性 `cargo clippy --all-targets -- -D warnings` 全绿；
3. 更新 `README.md` / `README.en.md` 兼容性矩阵与 `site/` 文档（遵循应用 PR 与 `site/` PR 分离原则）。
