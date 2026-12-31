# DataOmni — 原生轻量数据库客户端，AI 无头只读查库底座

[English](README.en.md) | **中文** | [官网](https://dataomni.dev/zh/) | [AI 无头查库](https://dataomni.dev/zh/ai-workflow/) | [使用文档](https://dataomni.dev/zh/docs/quickstart/) | [SKILL.md](https://dataomni.dev/SKILL.md)

<div align="center">

![DataOmni Logo](https://img.shields.io/badge/DataOmni-原生数据库客户端-blue?style=for-the-badge&logo=database)
![Platform](https://img.shields.io/badge/已验证平台-macOS%20%7C%20Windows%20%7C%20Linux-green?style=for-the-badge)
![License](https://img.shields.io/badge/许可证-MIT-yellow?style=for-the-badge)

**Tauri 2 + Rust 原生覆盖 19 种 SQL 与 NoSQL 引擎、零明文密码。**
**GUI 里配好测试库与 SSH 后即可关闭窗口，把无头 `dataomni` CLI + `SKILL.md` 或只读 MCP 交给 AI 自动查库——生产库（PROD）物理隐身。**

[![Tauri](https://img.shields.io/badge/基于-Tauri%202-FFC131?style=flat-square&logo=tauri)](https://tauri.app/)
[![React](https://img.shields.io/badge/前端-React%2018-61DAFB?style=flat-square&logo=react)](https://reactjs.org/)
[![TypeScript](https://img.shields.io/badge/语言-TypeScript-3178C6?style=flat-square&logo=typescript)](https://www.typescriptlang.org/)
[![Rust](https://img.shields.io/badge/后端-Rust-DE4D37?style=flat-square&logo=rust)](https://www.rust-lang.org/)
[![DataOmni MCP server on Glama](https://glama.ai/mcp/servers/dataomni-rs/DataOmni/badges/score.svg)](https://glama.ai/mcp/servers/dataomni-rs/DataOmni)

</div>

## 📱 界面预览

<div align="center">

![DataOmni](images/zh/overview.png)

*DataOmni 主工作台：对象树、SQL 编辑器、多列排序、矩形拖拽框选与精确聚合状态栏*

</div>

## 🤖 AI 无头只读查库闭环（CLI + SKILL.md + stdio MCP）

告别把数据库密码明文贴进 `.env` 或第三方 MCP 配置，也不用一边写代码一边挂着数据库客户端。DataOmni 把**可视化连接保险库**与**无头只读引擎**做进同一个已签名二进制里（详见官网专题页：[AI 无头查库工作流](https://dataomni.dev/zh/ai-workflow/)）：

1. **GUI 里一次配好**：在界面配好 `DEV` / `TEST` / `STAGING` 连接与 SSH 跳板机，密码存系统钥匙串，手动开启「命令行与 Agent 访问 → 只读」（用钥匙串口令签发 HMAC-SHA256 凭证，手工改 `connections.json` 无法越权）。
2. **直接关掉桌面窗口**：零常驻 GUI 内存，不依赖后台守护进程，口令绝不交给调用方。
3. **交给 AI 安全查库**：把无头 `dataomni` CLI + `SKILL.md` 或标准 stdio MCP 交给 Claude Code、Codex、Cursor、Windsurf、Gemini CLI 或 Claude Desktop——**标为 `PROD` 的生产库物理隐身**，每条语句必过「方言只读词法闸门 + 数据库 `READ ONLY` 事务 `ROLLBACK`」双保险，写语句与 DDL 直接拒绝（`exit code 3`）。

```bash
# 路径 A：为终端 AI Agent 导出同版本 SKILL.md（也可直接 curl https://dataomni.dev/SKILL.md）
mkdir -p ~/.claude/skills/dataomni
dataomni guide > ~/.claude/skills/dataomni/SKILL.md

# 路径 B：一键注册常驻 stdio MCP（13 个 readOnlyHint 工具，整次会话复用持久化 SSH 隧道）
claude mcp add dataomni -- /Applications/DataOmni.app/Contents/MacOS/dataomni mcp
# Codex CLI：codex mcp add dataomni -- /Applications/DataOmni.app/Contents/MacOS/dataomni mcp
# Gemini CLI：gemini mcp add dataomni /Applications/DataOmni.app/Contents/MacOS/dataomni mcp
# Linux 路径为 /usr/bin/dataomni；Windows NSIS 默认路径为 %LOCALAPPDATA%\DataOmni\dataomni.exe
```

- **全引擎只读能力**：关系库（PostgreSQL 系、MySQL 系、SQLite、DuckDB、ClickHouse、Oracle、可选达梦 DM8）支持 `connections`、`dictionary`（自动附入本地语义备注 `semantics/<id>.md`）、`schema`、`ddl`、`query`（支持 `--param` / `--param-null` / `--params-json` 绑定 `:name` 参数）、`explain`（不含 `ANALYZE`）、`profile`（内置 DuckDB 列画像，CLI 另支持 `--file` 离线画像本地文件）、`diff`（跨连接只读结构比对）、`export`（CSV / JSON / Parquet）、`backup`、`test`；MongoDB、Redis（仅放行服务端标为 `readonly` 的命令）、Neo4j（只读事务）与 Elasticsearch（方法 + 路径白名单）各有只读子命令（兼容旧前缀 `dataomni cli <command>`）。
- **面向 Agent 的输出与审计**：管道调用自动输出紧凑单行纯 JSON（`schema: 1`，无 ANSI 转义码），交互终端自动缩进并语法高亮（支持 `--pretty`、`--compact` / `-c`、`--color`、`--no-color` 与 `NO_COLOR`）；退出码 `0–4` 明确区分「数据库报错 / 未授权或参数错 / 只读拦截 / 网络或钥匙串待放行」。每次调用留痕到 `dataomni-cli.log`（仅记首关键字、长度与 SHA-256，不记 SQL 原文与参数值），设置页「命令行与 Agent」内置各工具接入指引、`SKILL.md` 导出与只读审计日志查看器。
- **MCP 文件隔离与安全边界**：`dataomni mcp` 刻意不包含 `export`、`backup`、`csv-preview` 与 `profile --file`，避免无 Shell 权限的客户端借道读写宿主机文件；SQL Server 因缺乏会话级只读事务兜底暂不开放。真正的纵深边界仍是给 Agent 配置最小权限的只读数据库账号（应用闸门挡得住写，挡不住 `pg_terminate_backend` 这类管理函数）。

### Glama MCP 目录与在线体验

[![DataOmni MCP server – quality and maintenance score on Glama](https://glama.ai/mcp/servers/dataomni-rs/DataOmni/badges/card.svg)](https://glama.ai/mcp/servers/dataomni-rs/DataOmni)

DataOmni 已收录于 [Glama MCP 服务器目录](https://glama.ai/mcp/servers/dataomni-rs/DataOmni)（维护者认领、13 个只读工具全部通过自动化检测）。在本地安装之前，你可以直接：

- 浏览 13 个只读 MCP 工具的完整 Schema 与质量/维护评分
- 使用 [MCP Inspector](https://glama.ai/mcp/inspector) 在线测试服务能力

## 🌟 特性

### 🔗 数据库支持

- **可连接并执行查询**: MySQL, PostgreSQL, SQLite, SQL Server, Oracle, DuckDB（见兼容性矩阵）
- **可连接并执行查询，表格一次改一行**: ClickHouse（HTTP 接口；没有通用事务，改之前与之后各核对一次）
- **可连接、浏览与改文档**: MongoDB（库、集合、文档；条件、排序与编辑都用 mongosh 写法；`db.runCommand` 命令台）
- **可连接、浏览键值与跑命令**: Redis（逻辑库、按模式翻键、六种类型的值、redis-cli 写法的命令行）
- **可连接并执行 Cypher**: Neo4j（库、标签与关系类型；结果里的节点、关系、路径按 Cypher 字面量显示）
- **可连接并发请求**: Elasticsearch（索引、别名、数据流；Kibana Dev Tools 写法的控制台）

连接表单里列出的每一种类型现在都能连。后端 `test_connection` 仍然留着「没有驱动就拒绝」
那道门，给以后新增、还没接上的类型用。

#### 兼容性矩阵

下表每一格都来自真实服务端实例上跑完的自动化冒烟用例（`src-tauri/tests/*_smoke.rs`，
其中 `database_smoke.rs` 覆盖 MySQL 一组 42 条、PostgreSQL 一组 39 条，其余引擎各有独立冒烟套件），
不是按协议兼容推断的。用例里有几条按服务端版本或可选环境变量跳过，
跳过的也计入通过。「中止的语句在服务端也停下」「事务中途被服务端断开后恢复」这两条，几个库并发跑时偶尔超时，
单独跑都过。
连接表单里 MariaDB、TiDB、CockroachDB、KingbaseES、Apache Doris 与 StarRocks 各有快捷入口，填好各自的默认端口；存下来
的就是 MySQL / PostgreSQL 连接。

| 服务端 | 版本 | 连接类型 | 结论 | 用例（通过 / 跳过 / 失败） |
| --- | --- | --- | --- | --- |
| MySQL | 8.4 | MySQL | ✅ 支持 | 42 / 0 / 0（5.7 专用 3 条另计） |
| MySQL | 5.7.44 | MySQL | ⚠️ 可用，有缺口 | 27 / 0 / 15（挂的 15 条主要是建表夹具用了 8.0 才有的语法，缺口见下）＋ 5.7 专用 3 / 0 / 0 |
| PostgreSQL | 16 | PostgreSQL | ✅ 支持 | 39 / 0 / 0（事务池 2 条、openGauss 1 条另计） |
| SQLite | 随应用内置 | SQLite | ✅ 支持 | 18 / 0 / 0 |
| MariaDB | 11.4 | MySQL | ✅ 支持 | 42 / 0 / 0 ＋ MariaDB 专用 1 / 0 / 0 |
| TiDB | 8.5 | MySQL | ✅ 支持 | 42 / 0 / 0（按能力探测跳过 TiDB 不支持的 `HANDLER` 夹具） |
| OceanBase | 4.4.2（CE，MySQL 模式） | MySQL | ⚠️ 可用，有缺口 | 42 / 0 / 0（按能力探测适配 `HANDLER` 与 `wait_timeout` 服务端固有差异） |
| Apache Doris | 2.x / 3.x | MySQL（快捷预设，端口 9030） | ⚠️ 分析型协议兼容 | 复用 MySQL 线协议直连查询、目录浏览与导出；禁用 `mysqldump` 备份 |
| StarRocks | 3.x | MySQL（快捷预设，端口 9030） | ⚠️ 分析型协议兼容 | 复用 MySQL 线协议直连查询、目录浏览与导出；禁用 `mysqldump` 备份 |
| CockroachDB | 25.2 | PostgreSQL | ⚠️ 可用，有缺口 | 39 / 0 / 0（缺口由用例钉住） |
| openGauss | 5.0.3（lite，PG 兼容库） | PostgreSQL | ⚠️ 可用，有缺口 | 39 / 0 / 0 ＋ sha256 / SM3 专用 2 / 0 / 0（缺口由用例钉住） |
| KingbaseES | V9（V009R001C，PG 模式） | PostgreSQL | ✅ 支持 | 42 / 0 / 0（UTF-8 库全量通过，含目录过滤、执行计划、改结构、导入导出与 `pg_dump` 备份） |
| SQL Server | 2022 | SQL Server | ✅ 支持 | 33 / 0 / 0（独立用例，`sql_server_smoke.rs`，含改结构语料与绑定参数；几条共用测试表，要 `--test-threads=1`） |
| Oracle | 23ai Free（23.26） | Oracle（ODPI-C + 随包的 Instant Client） | ✅ 支持 | 31 / 1 / 0（独立用例，`oracle_smoke.rs`，含改结构语料、绑定参数与约束索引区分；1 条 ignored 只计时、不做断言） |
| Dameng DM8 | V8（`0x7000c`） | Dameng DM8（可选 `--features odbc` + 本机官方 `libdodbc`/`dodbc` 驱动） | ⚠️ 可选 feature，BYO 官方驱动（支持可视化建表与改结构、`EXPLAIN FOR` 执行计划） | 真库实测通过（`dameng_smoke.rs` + 12 条目录/元数据/ER/补全/会话查询、60K off-row CLOB、含 LOB 参数化查询与多表 `EXPLAIN FOR` 计划树全通；Linux x64 / Windows x64 支持，macOS ARM64 暂缺官方 ODBC 驱动） |
| DuckDB | 2.0.0（编进应用） | DuckDB（libduckdb） | ✅ 支持 | 19 / 0 / 0（独立用例，`duckdb_smoke.rs`，每次都跑，含改结构语料） |
| ClickHouse | 25.8 | ClickHouse（HTTP 接口，reqwest） | ⚠️ 表格一次改一行、支持显式非事务分批 CSV 追加，无通用事务 | 16 / 0 / 0 ＋ 1 / 0 / 0（独立用例，`clickhouse_smoke.rs` 与最重的一条 `clickhouse_mutation_smoke.rs`；经 SSH 隧道那一条未设隧道变量时记为跳过） |
| MongoDB | 8.0 | MongoDB（官方 Rust 驱动） | ⚠️ 文档级，有缺口（支持 `--jsonArray` 流式导入导出、聚合导出与 `collMod` 改索引；无 JS 脚本引擎） | 34 / 0 / 0（独立用例，`mongodb_smoke.rs`；未设 SRV / 客户端证书变量时对应 7 条记为跳过） |
| Redis | 7.4 | Redis（redis-rs） | ✅ 单机、Sentinel、集群（支持 TLS + 客户端证书 mTLS） | 14 / 0 / 0（独立用例，`redis_smoke.rs`；未设只读 / TLS / Sentinel / 集群变量时对应 4 条记为跳过） |
| Neo4j | 5.26 LTS、2026.09 | Neo4j（`neo4j` crate，Bolt 5） | ⚠️ 单实例；集群路由（`neo4j://`）只在单实例上跑过，成员之间的分派没测过 | 10 / 0 / 0（独立用例，`neo4j_smoke.rs`，直连与路由各跑一遍） |
| Elasticsearch | 8.19、9.5 | HTTP（reqwest） | ✅ 支持多 seed 节点故障转移 | 7 / 0 / 0（独立用例，`elasticsearch_smoke.rs`，两个版本各跑一遍） |
| OpenSearch | 3.8 | Elasticsearch（同一个连接类型） | ⚠️ 支持多 seed 故障转移与只读对象树自动降级（`_cat` / `_alias`）；无 API Key | 6 / 1 / 0（同一份用例，按服务端分支跳过 ES 专用 1 条） |

- **MySQL 5.7**：TLS 要选「禁用」。5.7 只提供不带 ECDHE 的旧套件，应用用的 rustls 跟它没有共同套件，
  「要求」「优先」都会握手失败，连接时会这样提示。服务器字符集要是 utf8mb4（官方镜像默认 latin1，存不了中文）。
  5.7 没有 `RENAME COLUMN`：结构编辑里只改列名时用 `CHANGE COLUMN` 重述整段定义（MariaDB 10.5 之前同样），
  计算列、表达式默认值与空间列重述不了，改名会被点名拒绝。服务端本身没有的：
  检查约束目录（结构页那一段说明 5.7 不执行 CHECK）、函数索引、表达式默认值、空间列的 `SRID`。
  类型照 5.7 自己报的显示成 `int(11)`。
- **MariaDB**：JSON 列是 LONGTEXT 的别名，按文本显示与编辑，没有 JSON 专用
  编辑器；没有函数索引。
- **TiDB**：执行计划发的是它自己的 `EXPLAIN FORMAT='tidb_json'`（不认
  `FORMAT=JSON`），没有「真的执行一遍」；改结构时同时改列和改表名会拆成两条
  语句（它不收一条 ALTER 里两件事都做，8200），不再是一个整体，预览里写明。
  服务端本身没有的：结构页不显示检查约束（默认不启用，启用后目录里也接不上）、
  没有触发器与存储过程。按连上之后 `VERSION()` 分辨，从 MySQL 入口连的也一样。
- **OceanBase**（MySQL 模式）：从 MySQL 入口连，端口 2881，用户名写 `用户@租户`（如 `root@test`）。
  执行计划解析的是它自己的 `FORMAT=JSON`（算子挂在 `CHILD_n` 下），没有「真的执行一遍」；改结构时
  同时改列和改表名同样拆成两条（要重写表的改列与改表名同句它报 1235）。表达式默认值
  （`DEFAULT (UUID())`）在结构编辑与跨库结构比对时自动经 `SHOW CREATE TABLE` 词法扫描消歧并补标
  `DEFAULT_GENERATED`，避免被误重述为字符串字面量。备份用 `mysqldump` 或 `mariadb-dump` 都行；恢复要用 MariaDB 的
  `mariadb` 客户端——mysql 命令行客户端（Homebrew 的 26.7）对它的每一条非查询语句都报 `Malformed packet`。
- **openGauss**（GaussDB 同源）：建库时要 `DBCOMPATIBILITY 'PG'`（默认的 `'A'` 是 Oracle 语义，没测过）。
  只存 sha256（`password_encryption_type = 2`，openGauss 默认）或国密 SM3（`password_encryption_type = 3`）口令的用户都连得上：标准 PostgreSQL 驱动不认这两类认证，应用在本机开一个只给这条连接用的转发口代为登录，TLS 照连接里的设置。序列的属性页查序列关系本身（它没有 `pg_sequences`，也就没有数据类型那一项）。
  缺口：违反约束时不给约束名与表名（服务端不填那两个字段）。
- **KingbaseES**（人大金仓 V9）：初始化时选 PostgreSQL 兼容模式（`DB_MODE=pg`，建库建议使用 UTF-8 编码，默认端口 54321，连接表单提供 KingbaseES 快捷入口）。内置的 `sys_catalog`、`sysmac`、`sysaudit`、`sys_hm`、`anon`、`src_restrict`、`perf`、`xlog_record_read` 与 `pg_bitmapindex` 系统 schema 会自动从对象树、补全目录、ER 图与结构比对中过滤。
- **Dameng DM8**（达梦 V8）：通过可选 Cargo feature `odbc`（默认关闭，不引入系统 `unixODBC` 强制链接、不随包分发闭源动态库）对接用户本机安装的达梦官方 ODBC 驱动（Linux `/opt/dmdbms/bin/libdodbc.so` 或 Windows `DM8 ODBC DRIVER`；可在连接表单填写驱动路径/名称或设置 `DATAOMNI_DM8_ODBC_DRIVER`）。开启 `--features odbc` 构建后前端自动展示达梦入口；支持可视化建表与改结构（每条 DDL 独立成句并提示隐式提交）、`EXPLAIN FOR` 结构化执行计划树（含索引/过滤/连接条件与优化建议，支持 GUI 与只读 CLI/MCP）、自动用户配置目录 `dm_svc.conf`（`CHAR_CODE=(PG_UTF8)`）防中文乱码、宽字符读取超长 CLOB 与系统模式过滤。缺口：macOS ARM64 暂缺达梦官方原生 ODBC 驱动。
- **CockroachDB 的缺口**：错误里没有出错位置和表名。结构页的触发器它的目录表里查不到，
  改用 `SHOW TRIGGERS` / `SHOW CREATE TRIGGER` 读（24.3 之前的版本没有触发器，那一段说「列不出」）。执行计划
  解析的是它的 `EXPLAIN (VERBOSE)` 文本树，「真的执行一遍」走 `EXPLAIN ANALYZE`。
  改结构的几条语句逐条执行、各自提交，不是一个事务（它在事务里改不了要重写数据的列类型），
  预览里会说明；改类型各自单独一条。
- **SQL Server**：四个阶段都已接上（连接、执行、对象与结构浏览、表格编辑、事务、
  执行计划、改结构与建表、CSV 导入、整表导出）。与另外几家不同、值得知道的几处：
  - 一条语句返回几个结果集（`sp_help`、`EXEC` 过程）时逐个显示，每个标「结果集 n / N」；后面的结果集
    只读，最多 20 个，行数上限与第一个相同。MySQL 的 `CALL` 一样，但没有行的结果集 sqlx 给不出列，只报个数。
  - 脚本里单独一行的 `GO` 按 SSMS 的约定分批；有 `GO` 时只按它切，一批原样发出去
    （过程体里的分号不切）。`GO 5` 这种带次数的不认，留给服务端报错。
  - 执行计划：估算的走 `SHOWPLAN_XML`（只编译不执行）；「真的执行一遍」走 `SET STATISTICS XML`，
    语句照常执行（写语句真的写），每一步带实际行数（按每次执行折算，与估算可比）与耗时。
  - SQL Server 的读是加锁读：编辑器里开着一个改过某些行的事务时，表格里提交对这些
    行的改动、结构页读未提交的改表，会在等锁 5 秒后报 1222，提交或回滚那个事务即可。
  - 编辑器里查 CLR 类型（geography、hierarchyid）的列，显示的是它的二进制形态（与 SSMS 相同），
    要看文本就 `CAST(… AS nvarchar(max))`；表数据页自己转成文本。`money` 经驱动解成浮点，
    超过约 9×10¹¹ 的值末位可能不准（表数据页与整表导出不受影响）。
  - CSV 导入时，转不成目标类型的值在插入之前就查出来记成坏行：SQL Server 的类型
    转换错误会把整个事务回滚，不能像别家那样退回保存点。
- **Oracle**：三个阶段都已接上（连接、执行、对象与结构浏览、表格编辑、事务、执行计划、
  改结构与建表、CSV 导入、整表导出）。Instant Client（Basic Light，许可允许随应用分发，
  许可原文随包附上）装在应用里，用户不用自己装；Linux 上要系统的 `libaio`，deb 包声明了
  依赖。与另外几家不同、值得知道的几处：
  - 按服务名（Easy Connect）或 SID 连接（表单「连接方式」）；支持单连接 TCPS TLS 与内联 Oracle Wallet 目录（`MY_WALLET_DIRECTORY`，绝不污染全局 `TNS_ADMIN`）以及 SSH 隧道。
  - 超时与取消会让服务端那条语句真的停下；错误带 ORA 码与出错位置。
  - 没有 BEGIN：「开始事务」发的是 `SET TRANSACTION`；DDL 会隐式提交，状态栏跟着
    服务端走。
  - 执行计划是 `EXPLAIN PLAN` 的估算（「文本」页是 `DBMS_XPLAN` 的原文），没有「真的
    执行一遍」。
  - **改结构不是一个事务**：Oracle 的每条 DDL 自己提交。能合进一条的合进一条，
    其余（改列名、删列、改表名）各自一条，预览里会说明；中途有一条失败时前面的已经
    生效。
  - Oracle 把空字符串存成 NULL，在表格里填一个空值得到的是 NULL。
  - 原生 JSON（21c 起）与 VECTOR（23ai）驱动读不了：表数据页让服务端写成文本，SQL 标签里
    要自己写 `JSON_SERIALIZE(列)` / `VECTOR_SERIALIZE(列)`（报错里会提示）。
- **DuckDB**：三个阶段都已接上（打开文件或 `:memory:`、执行、对象与结构浏览、补全、ER 图、
  表格编辑、事务、执行计划、改结构与建表、CSV 导入、整表导出）。与另外几家不同、值得知道的
  几处：
  - 库就是一个文件，连着的时候应用占着它：DuckDB 同一时间只让一个进程打开一个文件
    （只读也不行），在命令行或 Python 里用同一个文件之前先断开这条连接。
  - 结果边读边取，到了行数上限就停，`SELECT * FROM 'big.parquet'` 不会把整个文件读进内存；
    parquet 与 json 扩展编在应用里，其余扩展（httpfs、excel、spatial……）照 DuckDB 自己的
    规矩在第一次用到时从 extensions.duckdb.org 下载。
  - 没编时区扩展（ICU）：`TIMESTAMPTZ` 按 UTC 显示（带 `+00`），`AT TIME ZONE` 不可用。
  - 超时与取消会让那条语句真的停下，会话还是那条连接（事务、`SET` 都还在）；错误带类别
    （Catalog Error、Binder Error……）与出错位置。
  - 约束名是 DuckDB 自己起的，建表时写的 `CONSTRAINT x` 不保留；外键不能跨 schema。
  - 名字带不带引号都不分大小写：编辑器里写 `FROM Orders` 查的就是 `orders`，结果照样能改。
  - MAP 列按 DuckDB 自己的写法显示（`{k=1}`），列表与结构体显示成 JSON；两种都能原样改回去。
  - 事务和 PostgreSQL 一样：一条出错，整个事务只能回滚。
  - 执行计划是 `EXPLAIN (FORMAT JSON)` 的估算，没有「真的执行一遍」。
  - 改结构每个动作一条语句（DuckDB 一条 ALTER 只做一件事），整批在一个事务里。表上有
    `CREATE INDEX` 建的索引、或被别的表的外键引用时，DuckDB 拒绝改列、改名与删列（加列与
    改默认值可以），要先删索引或外键。没有自增列：要自增
    先建序列，主键的默认值写 `nextval('序列名')`。
  - 没有保存点：CSV 导入时「跳过坏行」只能每批一个事务（坏的那一批整批撤掉、逐行重写）。
- **ClickHouse**：走 HTTP 接口（8123，加密 8443；不用 9000 的原生协议）。连接（用户名口令，
  空着是 `default` 用户；库空着是这个用户的默认库；TLS 与 CA；SSH 隧道）、编辑器（结果上限、超时、
  取消、错误码与出错位置；`SET` 与临时表留在这个标签的会话里）、对象树按库列出表、视图、物化视图
  与字典、结构页（列、主键与跳数索引、建表原文）、表数据（分页、排序、筛选）、补全、ER 图、
  执行计划、导出。与别家不同的几点：
  - **表格一次改一行，没有事务**：ClickHouse 没有通用事务，`UPDATE` / `DELETE` 是 mutation、
    报不出影响行数，主键也不唯一。所以表数据页一次只提交一项：按整行（比得准的列）先数一遍，
    恰好一行才执行；改和删等服务端做完（`mutations_sync = 2`）再核对一次；对不上时分清
    「没有执行」和「已经执行、撤不回来」。改和删会重写这一行所在的整块数据（2000 万行的表上
    实测改一行 4 秒多）。主键列不能改；查询结果里不能直接改，到表数据页改；没有事务与 CSV 导入。
    MergeTree 一族的表再按行的物理位置（part 与 part 内偏移）定位：两行一模一样也能只改其中一行，
    数完到执行之间别处写进来一模一样的一行不会被一起改，中间合并过就报「没有执行」、重读即可。
    别的引擎（Memory、Log……）没有位置，照旧只按整行。
  - 取消、超时、到了行数上限，都会在服务端停下那条查询（`KILL QUERY`），不只是这边不读了。
  - 不改任何服务端设置，`readonly = 1` 的只读账号照样能用。
  - 值按 ClickHouse 自己的写法显示：数组 `[1,2]`、Map `{'k':1}`、元组 `(1,'a')`，粘回 SQL 就能用；
    `UInt64` / `Int128` 与 `Decimal` 精确到每一位，`Decimal(10, 2)` 的 10.5 显示成 `10.50`；
    `nan`、`inf` 原样；不是 UTF-8 的字符串按二进制显示。
  - 主键不唯一（它是稀疏索引的排序键），所以表数据按主键列加其余列翻页；MATERIALIZED 与
    ALIAS 列照样显示（`SELECT *` 不带它们，这里把列名写出来）。
  - 执行计划是 `EXPLAIN indexes = 1`：读表那一步写出主键、分区、跳数索引各把 granule 筛到了多少；
    没有「真的执行一遍」。ER 图只有表和列：ClickHouse 没有外键。
  - 筛选里的「包含」这类走 `LIKE`，ClickHouse 没有 `ESCAPE`，这里用反斜杠转义 `%` 与 `_`。
- **MongoDB**：连接（认证库、TLS 与 CA、SSH 隧道、`mongodb+srv://` 即 Atlas、客户端证书与 X.509 登录）、对象树按库列出集合与视图（可新建集合、删除集合与视图）、集合页
  （条件、排序、分页、总数、执行计划）、按 `_id` 改、增、删单个文档、按条件批量改与删、只读的
  聚合管道、结构页（索引、校验规则、视图定义；可建与删索引）、按条件导出与导入
  （mongoexport 格式，可选保留全部类型；导入可按 `_id` 覆盖）。值的写法用 mongosh 的，
  显示出来的原样粘回条件框就能用，改一个字段不会换掉别的字段的类型；改文档时别处
  改过它就不覆盖。命令台标签跑一条 `db.runCommand({...})`（`distinct`、`serverStatus`、用户管理……），
  写法同筛选框；删除类与无条件的批量写按「危险语句确认」先问，认不出的命令按写算，改连接登录
  状态的（`logout` 等）拒跑，`find` 只回第一批。还没有的：`db.coll.find()` 这种 JS 写法（要 JS 引擎）。
  详见 [用户手册](docs/user-manual.md#mongodb)。
- **Redis**：连接（口令与 ACL 用户、库号、TLS 与 CA、SSH 隧道；经多哨兵节点列表连主节点，单哨兵不可达自动顺序降级，主从切换遇 `READONLY` 自动重新发现新主并单次重试；集群，键浏览逐个主节点扫，只有 0 号库，Sentinel 与集群不能走隧道）、对象树列出有键的逻辑库、
  键浏览页（按模式与类型用 `SCAN` 逐页翻，每个键带类型与剩余时间；string、hash、list、set、
  zset、stream 各一种表，大的值分页读，字符串只带前 512 KiB；不是 UTF-8 的键和值按 redis-cli
  的写法转义并标出）、命令行（写法与回答都同 redis-cli；会阻塞或改连接状态的命令拒跑，
  清库、`KEYS`、改服务端的先确认）；界面上删键、改名（不覆盖已有的）、设或去过期、改字符串
  （别处改过就不覆盖，剩余时间不变）、改 hash / list / set / zset 的元素（同样先比对再写）、
  新建键、stream 加条目与按 ID 删条目。
  详见 [用户手册](docs/user-manual.md#redis)。
- **Neo4j**：连接（用户名口令或不认证；库空着就是用户的主库；TLS 与 CA；SSH 隧道；可按集群路由连（`neo4j://`），结果下方写出跑在哪个成员上，不能走隧道）、对象树按库
  列出标签与关系类型（点开是一条 `MATCH` 查询，开出来就跑）、Cypher 查询标签（多条按分号依次
  跑，一条失败就停；结果上限与超时，超时由服务端按事务超时停下；写入计数与服务端的提示；
  会写的先问服务端是读是写，按「危险语句确认」的门槛决定要不要先确认）。值按 Cypher 字面量
  显示（`(:Person {name: 'a'})`、`date('2024-01-02')`），点一格看全文与 `elementId`。
  结果里有节点、关系或路径时默认画成图（与表格一键切换）：按标签着色、拖动平移与挪节点、
  点中看属性，最多画 300 个节点。点中的节点或关系可以在界面上改：属性（值按 Cypher 写，
  输入框里放的就是当前值的字面量）、加摘标签、删（节点还连着关系时说清连着几条、一起删），
  工具栏上「新建节点」，节点上「从这个节点建关系」（再在结果里点终点，填类型与属性，可换方向）。按 `elementId` 定位，一次只动一个，要跑的语句一直摆在下面。
  以 `EXPLAIN` / `PROFILE` 开头的，结果里多一个「计划」：与 SQL 同一棵树，每一步带估算行数，
  `PROFILE` 还带实际行数与 DbHits，估错最多的那一步会被指出来；「计划原文」是服务端自己的那张表。
  `EXPLAIN` 什么也不执行，不走确认。
  详见 [用户手册](docs/user-manual.md#neo4j)。
- **Elasticsearch**：连接（用户名口令、API Key 或不认证；TLS 与 CA；SSH 隧道，经隧道仍按原主机名校验证书）、
  对象树列出索引、别名、数据流（点开是一条 `GET 名字/_search`，开出来就发）、控制台标签（写法同
  Kibana Dev Tools：一行方法与路径，下面跟 JSON 请求体；`_bulk` 这类多份 JSON 按 NDJSON 发；依次发，
  出错或 4xx / 5xx 就停）。回答是状态码加排好版的 JSON，搜索命中、ES|QL / SQL 的列与值、
  `_cat?format=json` 另有表格；超过 2^53 的整数原样显示。会写的按方法与路径分级，过「危险语句确认」。
  索引有结构页：Mapping 按路径摊平（对象、nested、多字段、运行时字段），参数原样列出，外加分片、副本与别名。
  搜索结果里点 `_id` 改或删这一份文档，带着读到的版本（`if_seq_no`），别处改过就不覆盖。
  对象树上右键删索引、删数据流（确认框写明现在有几份文档）。建索引、改别名在控制台里写。
  聚合（`terms`、`date_histogram`……）另有表格：嵌套的桶展开成行，指标并成一张。OpenSearch 用同一个连接类型。
  详见 [用户手册](docs/user-manual.md#elasticsearch)。
- 在编辑器里用 `USE` 切库在 MySQL 类服务端上一律拒绝：它会让侧边栏的对象树
  悄悄换成另一个库。MySQL 本来就拒，MariaDB 与 TiDB 不拒，所以由应用来挡。

![MongoDB 工作区](images/zh/mongodb.png)

![Redis 工作区](images/zh/redis.png)

![Neo4j Cypher 交互图画布](images/zh/neo4j.png)

### ⚡ 查询执行

- SQL 编辑器，支持语法高亮
- 方言感知的语句拆分，正确处理字符串、注释、Dollar-quoted 字符串中的分号
- 查询超时与取消，区分「取消请求中」和「已取消」
- 结果按行数上限截断并流式分批回传，超出内存预算时明确报错
- 补全按当前连接的真实结构给：表、视图与它们的列（列带完整类型），
  `FROM orders o` 之后 `o.` 补出 orders 的列，`FROM orders` 后直接输入也可补全无表别名裸列（多表 `JOIN` 自动消歧并回显来源表名）；关键字按方言过滤
  （`AUTO_INCREMENT` 只在 MySQL 出现，`RETURNING` 只在 PostgreSQL 出现）
- 关系库活跃会话与锁诊断面板（MySQL / PostgreSQL / openGauss / KingbaseES / SQL Server / Oracle / ClickHouse / Dameng DM8）：按需手动刷新（零后台轮询），支持按条件筛选与查看锁等待关系，终止会话强制经二次确认（`PROD` 红色警示）
- 格式化 SQL（⌘⇧F）：有选区只排选区；解析不了时只报错、正文不动
- 编辑器快捷键：查找 ⌘F、下一个 ⌘G、上一个 ⇧⌘G、跳转到行 ⌘⌥G、
  注释 ⌘/、块注释 ⇧⌥A；查找与跳转面板跟随界面语言
- 查询失败时显示数据库原话：SQLSTATE、出错行列（PostgreSQL 可一键跳过去）、
  DETAIL、HINT、约束与表名，可一键复制完整详情
- 危险语句执行前确认，门槛按环境可配（设置 → 危险语句确认）；确认不代替数据库权限
- 把当前标签存成 `.sql` 文件（⌘S），或打开一个 `.sql` 到新标签（标签栏 📂）；从文件打开或存过的
  标签 ⌘S 写回原文件（文件在别处被改过或删了先问），⇧⌘S 另存为
- SQL 草稿随工作区恢复；执行历史是独立的一份，记录时间、连接、数据库、语句、
  耗时、状态与影响行数（失败 / 取消 / 超时一样记），可按文本、连接、日期与状态
  搜索，可收藏、命名和打标签，保留周期与条数上限可配（设置 → 查询历史保留）
- 历史里**不存任何结果行**；语句里的口令在写入前就被替换成 `'***'`，
  `IDENTIFIED BY`、`PASSWORD =`、敏感列名赋值与 `INSERT` 的对应列都覆盖到
- Cypher、Elasticsearch 的请求、Redis 与 MongoDB 的命令同样进历史（带语言标记、按各自的写法脱敏），
  从历史里打开只给同一种语言的连接
- 多条语句的结果可以逐条或全部收起，收起后标题上留一句摘要（行数、影响行数或错误原文）

![SQL 编辑器、查询结果与图表](images/zh/query.png)

### 📊 数据浏览与编辑

- 表格视图浏览表数据，服务端 LIMIT / OFFSET 分页并采用稳定排序
- 排序与筛选都在数据库里执行，作用于整张表而不只是当前页；行数统计走同一个条件
- 类 Excel 网格交互（表数据视图与 SQL 查询结果共用）：
  - **矩形拖拽框选与实时精确聚合栏**：左键拖拽框选连续单元格区域，底部状态栏实时计算格数、非空数、去重数及纯数值列的精确 `BigInt` 求和 / 均值 / 最小 / 最大值（点击任一指标即复制）
  - **右键快筛与网格内查找（`⌘F` / `Ctrl+F`）**：右键单元格一键「筛选 = 当前值」「排除 ≠ 当前值」「仅看 / 排除 NULL」；网格内支持高亮跳转与 SQL 结果「仅看匹配行」即时过滤
  - **宽表竖排详情 & 双行并排对比**：右键查看单行竖排详情（支持搜索与 JSON 格式化），框选相邻 2 行可并排高亮差异列
  - **多列排序、拖拽换列与列宽自由调节**：点击整段列头排序、`Shift+点击` 组合多列排序、水平拖动列头重排列顺序；高可见度列边界把手支持拖拽至 `2400px` 及双击按最长内容自适应展开
  - **批量安全填充（表数据视图）**：框选多行后 `⌘D` / `Ctrl+D` 向下填充或批量置 `NULL`（自动跳过键列、生成列与非空列），全部变更进入待提交队列
- 列可隐藏、冻结左侧若干列，行高三档
- 工具栏一键复制分割按钮与整列快捷操作：SQL 查询结果与表数据工具栏「导出」左侧提供「复制」分割按钮（主点击一键复制全部已查出结果或当前页，下拉支持 `TSV` / `CSV` / `JSON` / `Markdown 表格` / 单表 `INSERT SQL`）；导出弹窗同步支持「复制到剪贴板」（内置 `10,000` 行与 `5 MiB` 体积护栏）；列头与单元格右键支持复制整列为按方言转义的 SQL `IN (…)` 列表及选列 / `DISTINCT` 导出，亦支持 `⌘C` / `⇧⌘C` / `⇧Space` / `⌥Space` 复制选区、整行与整列
- NULL、空字符串、纯空白和二进制在网格里互相区分得开——这四种在朴素表格里
  都是一块空白，而它们在 WHERE 条件里行为完全不同
- BigInt、Decimal 保持精度，时间类型保留时区语义
- 刷新保住筛选、排序、页码、滚动位置与选区
- 行标识来自真实约束元数据：主键，或一个非空、完整、无谓词且已验证的唯一索引；
  复合键的全部列都进 WHERE。无法唯一定位记录时只读，并说明是哪一种原因
- 查询结果只在能**证明**它映射到单表唯一记录时才可改（单表 SELECT、投影全是
  裸列名、键列在投影里），否则只读并说明原因
- 编辑、新增、删除都先进入待提交队列：可以逐条预览「哪一行、哪一列、
  从什么改成什么」和真正会发出去的语句，逐项撤销或全部撤销，最后一次提交
- 整批在一个事务里执行，并在事务内核对每条语句影响的行数。失败时数据库里
  什么都不会变，待提交的变更原样留着，出错的那一条连同数据库给的
  detail / hint / constraint / SQLSTATE 一起标出来
- 原值一并进 WHERE 以检测并发修改：别人在你之后改了同一个值，这次保存会失败
  而不是无声地盖掉
- 每个单元格分得清 NULL、空字符串、默认值、表达式和未填写；JSON、二进制、
  布尔和日期各有专用编辑器
- 结果导出为 CSV / JSON / `INSERT` 语句，可选分隔符、表头、NULL 写法与 UTF-8 BOM，
  对话框带真实输出预览；`INSERT` 的字面量与标识符按当前连接的数据库写，七种关系库都实际灌回去验过。
  表数据导出的 `INSERT` 不写计算列；自增列照原值写，SQL Server 前后加 `SET IDENTITY_INSERT`，
  PostgreSQL 的 `GENERATED ALWAYS` 写 `OVERRIDING SYSTEM VALUE`，末尾照 pg_dump 用 `setval` 把序列推过插入的最大值
  （Oracle 的 `ALWAYS` 自增列没有覆盖写法，执行时报 ORA-32795）
- 备份：SQLite 用 `VACUUM INTO` 写一份一致的库文件，DuckDB 用 `EXPORT DATABASE` 导成 Parquet 目录，
  PostgreSQL 用本机的 `pg_dump`（custom 格式），MySQL / MariaDB 用本机的 `mysqldump`（一致性快照的 SQL 文本）；
  MongoDB 按库用本机的 `mongodump`（gzip 归档，对象树上右键）；密码不进命令行，经 SSH 隧道也行；走后台任务
- 整表流式导出：行从数据库直接落盘，不受行数上限截断，带进度、可取消、失败可
  重试；中途停下不会留下一份看上去完整的文件

- 生成代码：ER 图导出菜单的「生成代码…」，按图上看得到的表生成 Prisma schema、TypeORM / MikroORM 实体（NestJS）、
  SeaORM 实体或 sqlx 的 `FromRow` 结构体，不用 AI；映射不了的类型、生成不了的表在开头列出来，见 `rfcs/codegen.md`
- 结构比对：ER 图工具栏的「比对结构…」，和另一个连接（或同一个库里的另一个 schema）比表、列、主键、索引、外键，
  逐项勾选后生成同步脚本；脚本放进编辑器由你执行，照常按连接环境确认。同种数据库之间才出脚本，见 `rfcs/schema-diff.md`
- 绑定参数：编辑器里写 `:name`，运行前弹框填值，由驱动绑定、不拼进 SQL；值按标签记住，关掉应用就没了。
  ClickHouse 与执行计划暂不支持，见 `rfcs/bind-parameters.md`
- 查询模板：编辑器工具栏或命令面板（⌘K）里保存常用 SQL 片段，直接复用 `:name` 绑定参数，可选限定方言；
  支持插入当前光标（保留撤销栈）或一键「插入并执行」，见 `rfcs/query-templates.md`
- ER 关系图：整库的表都画出来（含没有外键的），每张列出全部字段与类型，
  有外键的表之间按具体字段连线；可搜索表名与列名、缩放平移、自由拖动卡片、
  导出为 SVG / PNG / PDF，或导出成数据字典（Markdown）与 Agent Skill（`SKILL.md`）；执行 DDL 后自动刷新

- AI 辅助（可选，默认关；零数据行外发，发包原文全程可展开查看，绝不自动执行 SQL）：
  - **AI 设计新表**：一句话需求 → 模型给出多表设计 → 校验结果、ER 图、每条外键「删除被引用的行时」怎么办（级联删除标红，一格可改）→ 预览建表语句 → 执行
  - **SQL 编辑器三把「手术刀」**：自然语言生成 / 选中 SQL 改写（自动融合连接级业务语义备注）、报错面板一键诊断修复、EXPLAIN 执行计划瓶颈与候选索引解读
  - **数据字典语义草拟**：在 ER 图按批草拟表/字段业务说明，人工审阅后写入本地 `semantics/<id>.md`，反哺数据字典、编辑器 AI 与 CLI / MCP
  - 接口只有两种：Anthropic 与 OpenAI 兼容（DeepSeek、通义千问、智谱、Kimi、本地 Ollama 等）；支持多预设、连接测试、中途取消、本地无 Key 端点直连及「`STAGING`/`PROD` 仅允许本地模型」路由守卫；API Key 存系统钥匙串
  - 不要 AI 的构建用 `--no-default-features`，那样二进制里没有发往模型服务的代码

- 表结构编辑：结构页上直接改列名、类型、可空、默认值，加列删列改表名；
  对象树里新建表（填列与主键）。**一律先出预览 SQL 再执行**——预览里分开列出
  会丢什么、会跑什么、哪几项这个方言做不到（带理由）。删列走二次确认，
  并逐条点名受影响的列
- 对象管理：右键删除表 / 视图 / 物化视图、清空表（总会先确认，写明语句与会丢什么）；
  PostgreSQL / CockroachDB / SQL Server 上新建 schema；结构页上新建（按次序选列、
  可选唯一）与删除索引。每条语句都由一份共用语料钉住，在八种服务端
  （含 MariaDB / TiDB / CockroachDB）的真库上跑过
- 主键与约束的增删改还要去 SQL 编辑器；SQLite 改列类型、MySQL 改带
  表达式默认值的列与空间列（读不到 SRID，重述会把它删掉）的类型都明确不做，界面上写明原因。
  MySQL 重述列定义时带上 INVISIBLE；SQL Server 改类型时保留 SPARSE，动态数据掩码另起一句加回去；
  PostgreSQL / CockroachDB 改字符列的类型时带上原来显式写的排序规则

- 事务控制：自动提交开关、开始 / 提交 / 回滚，工作台头部常驻事务状态与计时。
  状态由执行语句的那条连接给出，所以你自己在编辑器里写的 `BEGIN` 一样算数。
  切换连接、断开或退出前若事务还开着，先问一句提交还是回滚，而不是让数据库
  默默回滚掉

- 执行计划：PostgreSQL / MySQL / SQLite 各自的 EXPLAIN，解析成同一棵可展开的树，
  也能看数据库返回的原文。PostgreSQL 与 SQL Server 还能「真的执行一遍」拿到每一步的实际行数
  与耗时——树上会直接点名估算差了一个数量级以上的那个节点，那通常就是慢的原因
- 慢查询不被时间淘汰，可在历史里单独筛出来；历史从不保存查询结果行

- CSV 导入：三步向导（选文件与读法 → 字段映射 → 策略与执行）。分隔符自动嗅探；
  文件不是 UTF-8 时按 GB18030 读（中文 Windows 上 Excel 另存的 CSV 是 GBK）。
  二进制列里的 `0x…`（导出就是这么写的）按它拼出的字节存，所以导出的文件能原样导回去。
  字段按列名配对、配不上就留空而不按位置猜。导入前分两档提示——会失败的拦住，
  可能不对的只提醒。批量大小、事务策略（整份一个事务 / 每批一个事务）与错误行
  处理（停下 / 跳过）可选；失败的行按**文件里的行号**列出来，连同原始字段值
- 导出：整表、查询结果、或者网格里选中的那一块矩形
- 后台任务：导入与导出都在后台跑，右下角的面板里看进度、暂停（导入）、取消、
  重试与日志。已经写进数据的任务不给「重试」——那只会重复写入

- ER 关系图可按 Schema、以某张表为中心（走 N 跳关系）、只看有关联的表来过滤。
  过滤与搜索是两件事：搜索压暗保住图的形状，过滤直接把表拿掉并重排——
  两百张表的库里，把不相干的压暗仍然什么都看不清

- 内置 DuckDB 本地分析与多引擎深度体检：把任意查询结果、表浏览页（支持「当前页」与继承筛选的 1,000 / 5,000 / 20,000 行有界表抽样）、MongoDB 集合或 Elasticsearch 命中结果装入受控内存 DuckDB 沙盒（`enable_external_access = false` + `lock_configuration = true`，上限 10 万行 / 512 MB），一键查看列级分布画像（类型、空值/空串/首尾空白、基数、分位数、直方图、时间趋势、Top 5、体检摘要条、Pearson 相关性双极热力图、一键 Markdown 体检报告与仅发脱敏统计摘要的 AI 体检解读），并直接执行多表附加对账（`JOIN`/`EXCEPT`）、二次 SQL / `PIVOT` 透视与 Apache Parquet 导出；另内置 Redis 键空间内存/TTL/BigKey 抽样体检、MongoDB 嵌套 Schema 漂移与僵尸索引诊断、Elasticsearch 服务端原生聚合（`size: 0`）与 Mapping/分片诊断、Neo4j `O(1)` 图概览与有界超级节点拓扑体检，以及侧边栏免连接打开本地 `.parquet` / `.csv` / `.tsv` / `.json` / `.ndjson` 文件即席探索（见 `rfcs/duckdb-analytics.md` 与 `rfcs/multi-engine-analytics.md`）
- 原生 SVG 图表：把当前结果画成柱状图、堆叠柱状图、折线图、面积图、散点图或 24×24 交叉热力图，支持导出带主题底色的 SVG 与 2× PNG。默认只画第一列数值，绝不开第二根纵轴；超过 200 行时不悄悄采样，可在弹窗内显式切入内存 DuckDB 聚合（`SUM`/`AVG`/`COUNT`/`MAX`/`MIN` + Top N）后再绘制

> 尚未实现：筛选的 OR / IN。

![表数据编辑与双行对比](images/zh/table-edit.png)

![内置 DuckDB 列级数据画像](images/zh/analytics.png)

![ER 关系图](images/zh/er-diagram.png)

### 🛡️ 凭据与传输安全

- 密码存入系统钥匙串（macOS Keychain / Windows Credential Manager / Linux Secret Service），
  配置文件只保存凭据引用，不落明文
- 支持「不保存密码」，每次连接时输入
- 连接可以导出成一个 JSON 文件，也可以从 DataOmni JSON、Navicat `.ncx` 或 DBeaver `data-sources.json`
  预览勾选导入（首页的「导出连接… / 导入连接…」或命令面板，见 `rfcs/external-connection-import.md`）。
  导出文件里**没有口令和 SSH 密钥**，从第三方客户端导入时也会剥离加密口令并把命令行访问重置为关；
  存过口令的连接导入后第一次连接时会问，SSH 的口令要在编辑连接里重新填。
  导入时本机已有的同一个连接（名字、类型、地址、库、用户都一样）跳过，同一个文件导两次不会多出一份
- 明确的 TLS 模式（禁用 / 优先 / 要求 / 校验证书 / 校验主机名），支持 CA 与客户端证书
- SSH 隧道：数据库只在内网监听时，填跳板机的地址与用户名，应用自己开一个
  只绑 `127.0.0.1` 的本地端口转发过去。登录用私钥或口令，**带口令的私钥也支持**——
  私钥口令与登录口令都进系统钥匙串（键 `{连接 id}#ssh`），不落盘。跳板机的主机
  密钥按 `~/.ssh/known_hosts` 校验——和命令行 `ssh` 读的是同一份，没有记录或记录
  对不上都拒绝连接，没有「跳过校验」的开关。不读 `~/.ssh/config`，不走
  ssh-agent，不做多级跳板
- 连接失败后可以查断在哪一段：主机名解析不出地址、端口没人接受连接、端口接受了
  连接又立刻断开（本机开着 TUN 模式代理时最常见）、还是端口真的通了（那就只剩
  账号、TLS 或库名）。SQLite 查的是文件——路径读不到、是个目录、空文件（那是
  新库）、还是开头不是 SQLite 文件头（多半选错了文件）
- 日志统一脱敏，不打印密码、Token 和完整连接串
- 标识符由数据库方言安全引用，保留字与特殊字符表名可安全使用

- 破坏性语句执行前二次确认：默认不带 WHERE 的 UPDATE / DELETE 与
  DROP / TRUNCATE / ALTER … DROP COLUMN 在任何环境都拦；带 WHERE 的写入只在
  生产环境拦；SELECT 与 INSERT 不拦。阈值按环境可在设置里调
- 生产 / 预发连接常驻文字标识，不只靠颜色区分

> 尚未实现：权限层面的写保护。

### 🎨 界面

- 基于 Tauri 构建，原生性能
- 应用级浅色 / 深色 / 跟随系统主题，首次渲染前落地，不闪白
- ⌘K / Ctrl+K 命令面板：模糊搜索连接与表，新建查询、打开数据库文件（SQLite / DuckDB）、切换外观
- 数据网格按内容估算列宽、可拖动调整、双击恢复；点表头三态排序；
  键盘选区与 ⌘C 复制为 TSV
- 侧边栏与编辑器高度可拖动并持久化

## 🚀 快速开始

### 构建与验证状态

Tauri 本身跨平台，但**本项目只在下表记录的环境上实际验证过**。未列为「已验证」的
平台不代表不能用，而是**我们没有验证过，不作任何保证**。

| 平台 | 产出安装包 | 状态 | 依据 |
|---|---|---|---|
| macOS (Apple Silicon / aarch64) | `DataOmni.app`、`DataOmni_<版本>_aarch64.dmg` | ✅ 已验证 | 2026-09-25 于 macOS 27.0 / arm64 执行 `bun run package`（带 Oracle Instant Client），退出码 0；装上后逐库回归，见 TODOs「发布里程碑」 |
| macOS (Intel / x86_64) | — | ⚠️ 未验证 | 无 x86_64 机器，也未做交叉编译 |
| Linux (Ubuntu 22.04 / x86_64) | `DataOmni_<版本>_amd64.deb`、`DataOmni-<版本>-1.x86_64.rpm` | ✅ 已验证（容器内） | 2026-09-25 执行 `bun tauri build --bundles deb,rpm --config src-tauri/tauri.oracle.conf.json`，退出码 0，包里的 Instant Client 与原件逐字节相同。**不发 AppImage**：打包工具会改 Instant Client 的 .so，而它的许可只许原样分发（TODOs 5.4）。以下为 2026-09-23 的验证记录：`.deb` 在干净的 Ubuntu 22.04 容器里装、升级、卸载都验过，在 Xvfb + openbox 里跑通界面、Ctrl+W 与 gnome-keyring 存取密码；AppImage 只以 `--appimage-extract-and-run` 跑过（容器里没有 FUSE）；`.rpm` 没装过。**没有在真实桌面会话（GNOME / Wayland）里验过** |
| Windows (x86_64) | `DataOmni_<版本>_x64_en-US.msi`、`DataOmni_<版本>_x64-setup.exe` | ✅ 已验证（NSIS 逐项；MSI 人工装过） | 2026-10-06 起由 GitHub Actions（`release.yml`，windows-latest）打包，带 Oracle Instant Client。2026-10 在 Windows 11（非管理员）上走了 `docs/windows-checklist.md`：NSIS 安装、升级、降级、卸载、重装，凭据管理器，中文与 UNC 路径，SSH 隧道，MySQL / PostgreSQL / DuckDB / Oracle 冒烟都过；MSI 用户人工装过。之后十种库的连真库冒烟用例也在 Windows 上全跑过。打包版界面回归（R7-windows）：PostgreSQL 走满，其余各库走方言项，都过。**没测**：SmartScreen、多屏与缩放、真键盘快捷键与输入法。超长路径（>260 字符，没开系统长路径）：SQLite 已在 rc.1 之后修好；DuckDB 已在 v1.1.0 随升级 2.0 修好，CI 的 Windows 用例每次验 |

安装包由 GitHub Actions 打（`.github/workflows/release.yml`）：推 `v*` tag 时 macOS（Apple Silicon）、Linux、Windows
各打一份，放进一个草稿 Release。macOS 安装包（`v1.2.1` 起）已由 **Apple Developer ID 签名并通过 Apple 公证（Notarized）**；
Windows 暂无代码签名证书。Linux 包要求 glibc 2.34 以上（Ubuntu 22.04、Debian 12、Fedora 35、RHEL 9 及以后）。

### 系统要求

- **操作系统**: 见上表
- **Linux 保存密码**需要一个已解锁的 Secret Service（GNOME 桌面自带 gnome-keyring）。
  没有时连接照样能建，只是勾「在系统中保存密码」会报错，改成每次连接时输入即可。
  钥匙串是应用运行中才装上的，要重启 DataOmni 才用得上
- **内存**: 最低 4GB RAM，推荐 8GB+
- **存储**: 至少 500MB 可用空间

### 安装方式

推荐前往 **[官网下载页](https://dataomni.dev/zh/#install)** 通过全球 CDN（`dl.dataomni.dev`）直连下载（含 `SHA256SUMS.txt` 校验，中国大陆网络友好），亦可从 [GitHub Releases](https://github.com/dataomni-rs/DataOmni/releases) 备用源获取。

- **macOS（Apple Silicon，macOS 12+）**：
  - Homebrew：`brew install --cask dataomni-rs/tap/dataomni`（优先经 `dl.dataomni.dev` 下载，同时把内置命令行软链到 `$(brew --prefix)/bin/dataomni`；有新版本时应用内横幅提供一键复制 `brew upgrade --cask dataomni`）
  - 手动安装：下载 `DataOmni_<版本>_aarch64.dmg` 拖入「应用程序」即可直接打开（已签名公证，无需手动清除隔离标记；`1.2.2` 起支持经 Ed25519 签名校验的应用内确认升级，`1.4.2` 起优先走 `dl.dataomni.dev` 并自动回退 GitHub Releases）。
  - 从 `1.2.0` 及更早的未签名版本首次升上来时，由于代码身份从无签名切换为固定团队签名，第一次读取旧版存过的钥匙串密码会询问一次授权（输入开机密码点「始终允许」）；此后同团队签名的后续升级不再重复询问
- **Windows**：暂无代码签名证书，SmartScreen 提示「Windows 已保护你的电脑」时点「更多信息 → 仍要运行」；已安装版本（`1.2.2` 起）支持经 Ed25519 签名校验的双源应用内确认升级
- **Linux**：`sudo apt install ./DataOmni_*.deb` 或 `sudo dnf install ./DataOmni-*.rpm`，依赖（含 Oracle 要的 libaio）自动带上，并自动安装 `/usr/bin/dataomni`

#### 从源码构建

Linux 上先装系统依赖（Ubuntu 22.04 上实际出过包的就是这一组；`xdg-utils` 只有
打 AppImage 才要，缺了会在最后一步报 `xdg-open binary not found`）：

```bash
sudo apt-get install build-essential curl wget file pkg-config libssl-dev \
  libwebkit2gtk-4.1-dev libxdo-dev libayatana-appindicator3-dev librsvg2-dev xdg-utils
```

```bash
# 克隆项目
git clone https://github.com/dataomni-rs/DataOmni.git
cd DataOmni

# 安装依赖
# npm install 
# pnpm install
bun install

# 开发模式运行
# npm tauri dev
# pnpm tauri dev
bun tauri dev

# 构建生产版本
# npm tauri build
# pnpm tauri build
bun tauri build

# 不带 AI 的构建（内网 / 信创）：发往模型服务的代码整块不编进去
bun tauri build -- --no-default-features

# macOS：构建（带 Oracle Instant Client）并装进 /Applications，装完启动
# --skip-build 只装上次的产物，--no-open 装完不启动，-y 正开着时不问直接结束它
# 顺带建 ~/.local/bin/dataomni，指向应用里的二进制（命令行 dataomni 就是它）
scripts/install-macos.sh
```

用安装包装的，命令行要自己链一下（macOS）：
`ln -s /Applications/DataOmni.app/Contents/MacOS/dataomni ~/.local/bin/dataomni`

### 示例数据

想快速看到 ER 关系图的效果，可以先导入示例 schema（建库 `dataomni_demo`，
11 张表，覆盖链式引用、分叉、自引用、复合外键和孤立表）：

```bash
# MySQL
mysql -h HOST -u USER -p < examples/sample-schema.sql

# PostgreSQL（建库要单独一步，CREATE DATABASE 不能在事务里跑）
createdb -h HOST -U USER dataomni_demo
psql -h HOST -U USER -d dataomni_demo -f examples/sample-schema.postgres.sql
```

## 📖 使用指南

- **官网中文文档（[dataomni.dev/zh/](https://dataomni.dev/zh/)）**：
  [快速上手与安全连接](https://dataomni.dev/zh/docs/quickstart/) ·
  [AI 无头查库工作流](https://dataomni.dev/zh/ai-workflow/) ·
  [网格与 DuckDB 分析](https://dataomni.dev/zh/docs/workbench/) ·
  [只读 MCP 服务](https://dataomni.dev/zh/docs/mcp/) ·
  [命令行 CLI 参考](https://dataomni.dev/zh/docs/cli/) ·
  [数据库方言指南](https://dataomni.dev/zh/docs/databases/) ·
  [版本更新记录](https://dataomni.dev/zh/changelog/) ·
  [隐私与数据安全](https://dataomni.dev/zh/privacy/) ·
  [托管版 SKILL.md](https://dataomni.dev/SKILL.md)
- **仓库完整手册**：**[用户手册](docs/user-manual.md)**（连接、TLS、SSH 隧道、SQL 与事务、执行计划、表格编辑、改表结构、导入导出、ER 图、查询历史、设置与常见问题）。

## 🛠️ 技术栈

### 前端

- **框架**: React 18 + TypeScript
- **构建工具**: Vite
- **UI组件**: Tailwind CSS + Lucide Icons
- **状态管理**: Zustand
- **代码编辑器**: CodeMirror

### 后端

- **框架**: Tauri 2 (Rust)
- **数据库驱动**: SQLx（MySQL、PostgreSQL、SQLite）、tiberius（SQL Server）、oracle / ODPI-C（Oracle）、
  duckdb、mongodb、redis、neo4j（Bolt）；Elasticsearch 与 ClickHouse 走 HTTP（reqwest）
- **SSH 隧道**: russh；**凭据**: keyring（系统钥匙串）
- **序列化**: Serde（连接配置存成 JSON）

### 开发工具

- **IDE**: VS Code + Tauri插件
- **包管理**: Bun
- **版本控制**: Git

## 🏗️ 项目结构

```bash
DataOmni/
├── src/                   # 前端源码
│   ├── components/        # React 组件
│   ├── stores/            # Zustand 状态
│   ├── utils/             # 纯函数（大部分决策逻辑，旁边是同名测试）
│   ├── contracts/         # 跨层的类型与状态机不变量
│   └── i18n/              # 中英文文案
├── src-tauri/             # 后端源码
│   ├── src/
│   │   ├── commands/      # Tauri命令
│   │   ├── services/      # 业务服务
│   │   └── models/        # 数据模型
│   └── Cargo.toml         # Rust依赖
├── docs/                  # 用户手册
├── rfcs/                  # 设计说明与评估
├── site/                  # 官网 dataomni.dev 静态站点生成器（纯 Rust）
├── scripts/               # 打包、镜像同步与安装脚本
├── TODOs.md               # 进度、取舍与验证记录
└── README.md              # 项目说明
```

## 🤝 贡献指南

我们欢迎所有形式的贡献！

### 如何贡献

1. Fork 本项目
2. 创建特性分支 (`git checkout -b feature/AmazingFeature`)
3. 提交更改 (`git commit -m 'Add some AmazingFeature'`)
4. 推送到分支 (`git push origin feature/AmazingFeature`)
5. 开启 Pull Request

### 开发环境设置

```bash
# 安装Rust
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# 安装Node.js和Bun
curl -fsSL https://bun.sh/install | bash

# 安装Tauri CLI
cargo install tauri-cli

# 克隆项目并安装依赖
git clone https://github.com/dataomni-rs/DataOmni.git
cd DataOmni
bun install
```

## 📝 更新日志

### 未发布

（暂无）

### v1.4.3（2026-12-31）

- **Windows 独立安装包零 `MSVCP140.dll` 启动依赖与 PE 导入表门禁**：
  - 在 `.cargo/config.toml` 中为 `x86_64-pc-windows-msvc` 启用 `-C target-feature=+crt-static`，主程序 `dataomni.exe` 不再动态依赖外部 `MSVCP140.dll` / `VCRUNTIME140.dll`，在未预装 VC++ 运行库的干净 Windows 10/11 与 WinGet 沙盒中开箱启动；
  - 新增零依赖 PE32/PE32+ 导入表审计脚本 `scripts/check-windows-pe-imports.ps1` 并接入 CI 与发版安装包冒烟门禁；在 Oracle Instant Client 加载失败报错中补齐 Windows 安装 `Microsoft Visual C++ 2015–2022 Redistributable (x64)` 引导提示；
  - 将 `src-tauri/tauri.conf.json` 的 `bundle.publisher` 对齐为 `DataOmni`（与 Windows「应用」列表、macOS「关于」面板及 WinGet 清单一致，保持 MSI `UpgradeCode` 不变），并同步更新 WinGet 清单生成脚本（Schema `1.28.0`、`PrivacyUrl` 与 `Microsoft.VCRedist.2015+.x64` 依赖）。
- **内置一键示例 SQLite 数据库**：
  - 欢迎页新增「打开示例数据库」入口，幂等生成含 4 张关联表（`customers` / `products` / `orders` / `order_items`）、外键、索引与视图的本地示例 SQLite 库，无需搭建外部数据库即可直接体验表浏览、行编辑、SQL 补全、ER 图与内置 DuckDB 数据画像。
- **达梦 DM8 ODBC 执行计划（`EXPLAIN FOR`）与兼容库冒烟稳态**：
  - 可选 `--features odbc` 的达梦 DM8 新增 `EXPLAIN FOR <sql>` 19 列结构化执行计划解析与计划树展示，同步开放只读 CLI / MCP `explain` 支持；
  - 修复 openGauss 64 位会话线程 PID 在活跃会话面板终止失败的问题，并按服务端真实能力收口 PostgreSQL / openGauss / CockroachDB 兼容库冒烟夹具。
- **Mac App Store 沙盒变体支持（`mas` feature）、构建脚本修复与扩展接缝**：
  - 新增可选 `mas` 构建特性，落地双层 Security-Scoped Bookmarks、容器化 SSH `known_hosts`（指纹核验与导入）、沙盒安全写盘与备份兼容，并将 `tauri-plugin-updater` 拆为默认开启的可选 `updater` 特性；
  - 修复 `src-tauri/build.rs` 错误检查 `CARGO_PRIMARY_PACKAGE` 导致跨平台跳过 `tauri_build` 的回归，改用显式 `library-only` 特性并补齐 `main.rs` 编译门禁与 ACL 清单生成单测；落地进程级最小扩展接缝（`AppIdentity`、`CredentialProvider`、`PolicyGate`、`AuditSink` 与编译期零开销 UI 扩展槽）及 `src-tauri/deny.toml` 依赖许可证白名单；
  - 升级前端与 Rust 锁文件安全补丁（`js-yaml`、`ws` 等），全量依赖审计零告警。

### v1.4.2（2026-12-28）

- **Cloudflare R2 全球镜像与双源应用内更新（`dl.dataomni.dev` 优先）**：
  - 应用内签名更新器与最新版本检测优先访问 `https://dl.dataomni.dev/latest.json` 与镜像安装包，异常或不可达时自动回退至 GitHub Releases，显著改善中国大陆等网络环境下的下载与升级稳定性；
  - 新增正式版发布镜像自动同步流水线（逐文件复核 GitHub 服务端 SHA-256、生成 `SHA256SUMS.txt` 与镜像 `latest.json`、保留最近 5 个版本），Homebrew Cask 同步默认指向 `dl.dataomni.dev` 并在镜像未就绪时自动回退 GitHub。
- **SQL Server 会话锁超时隔离修复**：
  - 恢复 `SqlServerPool::acquire_for_session` 为编辑器查询会话独立建连，避免复用带 `SET LOCK_TIMEOUT 5000` 的目录查询空闲连接导致用户会话误继承 5 秒锁超时，补齐 `@@LOCK_TIMEOUT` 回归冒烟断言（同步修复 Oracle 冒烟清理连接隔离）。
- **依赖安全更新与审计收口**：
  - 升级 `src-tauri/Cargo.lock` 中 `tauri`（`2.11.6 → 2.12.5`）、`tauri-runtime-wry`（`2.11.4 → 2.12.3`）、`tao`（`0.35.3 → 0.37.2`，修复 `RUSTSEC-2026-0717`）与 `field-offset`（`0.3.6 → 0.3.8`，移除 yanked 版本）；
  - 升级 `bun.lock` 中 `vite`（`6.4.5 → 6.4.6`，修复 `GHSA-p4f5-76q4-ffq7`）与 `semver`（`6.3.1 → 6.3.2`、`7.8.5 → 7.8.6`，修复 `GHSA-rfgr-cjwv-66j6`），同步维护 Linux `zbus 5.19.0`（`RUSTSEC-2026-0724`）审计说明。

### v1.4.1（2026-12-15）

- **查询结果一键复制与导出弹窗剪贴板闭环（`CP0–CP4`）**：
  - **工具栏一键复制分割按钮**：SQL 查询结果工具栏「导出」左侧新增「复制」分割按钮，主点击跨分页一键复制全部已查出结果（尊重客户端筛选、排序与自定义列序，含列名 TSV），下拉菜单支持 `TSV`、`CSV`、`JSON`、`Markdown 表格` 及单表 `INSERT SQL`；表数据视图同位置同步提供当前页可见列的一键复制并显式标明「当前页 N 行」；
  - **导出弹窗「复制到剪贴板」与体量护栏**：「导出结果」弹窗保留 3 行轻量预览，底部新增「复制到剪贴板」按钮（复用选列、`DISTINCT`、格式、分隔符、NULL 写法与表头开关，自动覆盖查询结果、表数据与本地分析三处入口，切至流式范围时自动禁用并提示）；内置 `10,000` 行与 `5 MiB` UTF-8 体积护栏且强制关闭剪贴板 BOM；
  - **窄屏与浮层交互修复**：`760px` 半屏宽下工具栏改为整块折行不压字，复制菜单采用 Portal 防 `overflow-clip` 裁切、贴底自动向上翻转并随外部焦点切换自动收起。
- **查询结果与表数据列宽自由拖动与双击展开修复（`CP5`）**：
  - **高可见度把手与冻结列修复**：列边界把手扩大至 `12px` 命中区并常驻表头细竖线提示（悬停/拖动加粗高亮强调色），阻止 `mousedown` 冒泡避免误触列头重排，只读尾列把手贴内侧防越界；修复表数据冻结列相邻层叠上下文在 macOS WKWebView 下遮挡前序把手右半边命中区的问题；
  - **拖拽手感与双击全内容自适应**：补齐左键校验、指针捕获、拖拽期全局 `col-resize` 光标锁、`Esc` 撤销恢复原宽、释放后吞合成 `click` 防误排，拖拽上限提升至 `2400px` 且独立隔离同名列；双击被截断的长列可按实际最长内容展开、再次双击恢复默认估算宽。
- **依赖安全更新**：升级 `bun.lock`（`cross-spawn`、`minimatch`、`ws`）与 `src-tauri/Cargo.lock`（`curve25519-dalek`、`ecdsa`、`p521`、`serde_json`、`serde`、`pin-project-lite`），清零全部前端与 Rust 依赖安全告警。

### v1.4.0（2026-11-28）

- **已集成数据库能力缺口集中收口（`EG1–EG8`）**：
  - **达梦 DM8 可视化建表与改结构**：新增达梦专用建表与单句独立 `ALTER TABLE`（`RENAME COLUMN` / `DROP COLUMN` / `MODIFY` / `ADD COLUMN` / `RENAME TO`、`DEFAULT` 先于 `NOT NULL`、`BIGINT IDENTITY(1,1)` 默认主键、128 字节标识符上限与逐条隐式提交提示），开放结构编辑与可视化建表；
  - **Redis mTLS 客户端证书与全拓扑 TLS**：单机、多哨兵（Sentinel 寻主与主节点）与 Cluster 模式统一支持客户端证书 + 私钥双向认证（mTLS），缺件或不可读明确报错；
  - **Elasticsearch / OpenSearch 高可用与只读兼容**：新增 `seedNodes` 多节点故障转移（探活与 `GET`/`HEAD` 自动切换，写请求发出后绝不重复提交，SSH 隧道锁定主节点）；OpenSearch 只读账号遇 `/_resolve/index/*` 返回 `403` 时自动降级至 `_cat/indices` + `_cat/aliases` / `_alias` 展示对象树；
  - **MongoDB 流式 `--jsonArray`、聚合导出与 `collMod` 改索引**：支持无界文件流式自动识别 NDJSON 与 `--jsonArray` 导入/导出（单文档 20 MiB 防护与 1-based 行号定位）、聚合管道结果导出（递归拦截 `$out`/`$merge`/`$where`/`$function`/`$accumulator`）及索引隐藏 / TTL `expireAfterSeconds` 在线修改（带 `db.runCommand({ collMod })` 预览确认）；
  - **ClickHouse 显式非事务分批 CSV 追加导入**：通过 HTTP `INSERT INTO ... FORMAT CSV` + `format_csv_null_representation=\N` 支持分批追加与 `Abort`/`Skip` 逐行错误隔离，前端锁定分批模式并显式提示无事务不可回滚；
  - **Oracle 单连接 TCPS TLS 与 Wallet 目录**：通过单连接 TNS 描述符内联 `PROTOCOL=TCPS` 与 `MY_WALLET_DIRECTORY` 支持双向/单向 TLS 钱包，零全局 `TNS_ADMIN` 污染且拦截 TNS 元字符注入；
  - **分析型兼容库预设与真库冒烟稳态**：新增 Apache Doris 与 StarRocks（端口 `9030`、首选 TLS、禁用 `mysqldump`、DBeaver 导入映射）快捷预设；`database_smoke` 按能力探测适配 TiDB 与 OceanBase 固有行为差异。

### v1.3.4（2026-11-28）

- **全仓安全信任边界与纵深防线加固**：
  - **IPC 路径守卫与连接凭据隔离**：建立统一 `path_guard` 覆盖所有文件读写、日志、导入导出与备份命令；Agent 授权升级为 HMAC v2（覆盖 SSH 隧道目标、连接选项、TLS 与无口令连接）；剥离 MySQL / PostgreSQL 连接池键中的密码并移除裸连接串命令 `open_database_pool`；
  - **全引擎只读门禁与注入封堵**：收紧 Elasticsearch CLI 路径门禁（阻断双编码、反斜杠与路径穿越）；CSV 建表列类型升级为严格 SQL 类型语法解析器；补齐 SQL（PG `U&"..."`、高危函数族与 Oracle 包调用）、ClickHouse（fail-closed `readonly=1`）、Redis（显式高危命令黑名单）、MongoDB（递归 BSON 拦截 `$where`/`$function`/`$accumulator`/`$out`/`$merge`）与 DuckDB 备份回放沙盒防线；
  - **AI / Pickle / 导出与导入安全加固**：AI 端点强制非回环 HTTPS、禁重定向、禁 URL 凭据并按 Origin 绑定 Key（无损兼容旧 Key），SQL / 报错 / EXPLAIN 提示词外发前统一脱敏；Redis Pickle 解析器增加操作码步数、节点数、字符数、深度上限与防自引用循环保护；补齐 SVG 背景属性转义、`.ncx` XML 数值实体码点上限及 PostgreSQL / ClickHouse 列类型声明防注入校验；
  - **国产库与本地中继安全收口**：openGauss 本地转发中继新增 1 MB 帧上限、随机会话口令鉴权并与连接池生命周期绑定；达梦 `DM_SVC_PATH` 迁至单线程启动期 0700 私有目录。
- **并发稳定性、前端竞态修复与架构减债**：
  - **前端竞态与状态正确性**：修复 `QueryResultScrollTable` 改写重跑语句未清空 6 项编辑暂存态的跨表误提交风险；`SessionManager` 引入单调递增 `switchEpoch` 与过期孤儿连接清理，`queryStore` / `TableDataViewer` / `DatabaseExplorer` / `RedisKeyBrowser` 全面补齐请求序号守卫；引入编译期穷尽的 `SQL_DIALECT_TRAITS` 一次收口达梦 5 处方言漏网；消除 `queryStore`↔`connectionStore` 循环依赖，新增 64 MB 跨标签结果集 LRU 淘汰与连接级 `serverVersion` 缓存；
  - **后端零阻塞与结构整洁**：Oracle / 达梦阻塞 `Drop` 与 `BreakOnDrop` 迁至后台线程，达梦查询改为有界 `mpsc` 真流式并支持互斥保护 `SQLCancel`，三引擎优先复用新鲜 `idle` 连接；`QuerySessionState` 无锁事务镜像消除跨标签队头阻塞，草稿 `test_connection` 改用瞬态隧道/池零泄漏；Keychain / `ConnectionService` / `file_commands` 阻塞 I/O 全量移入 `spawn_blocking`；10 类引擎注册表收拢为 `EngineRegistries`，顺带补齐达梦 `EXPLAIN` 执行计划解析，并按真实变化边界拆分 `sqlx_decode`、`local_analytics/*` 与 `cli/*`。

### v1.3.3（2026-11-27）

- **类 Excel 网格交互增强（表数据视图与 SQL 查询结果共用）**：
  - **矩形鼠标拖拽框选与实时聚合状态栏**：支持按住左键拖拽框选任意连续矩形单元格区域（不误卷入非目标列），右键选区保留整块选区并支持整块 TSV 复制；底部状态栏实时计算已选格数、非空数、去重数及纯数值列的精确 `BigInt` 定点求和 / 均值 / 最小 / 最大值（点击任一指标即可复制），SQL 查询结果网格新增粘性表头与吸底状态栏 / 分页条；
  - **右键按当前单元格值快速筛选**：右键任意单元格支持一键「筛选 = 当前值」「排除 ≠ 当前值」「仅看 NULL / 排除 NULL」——表数据视图下发服务端 `WHERE`，SQL 查询结果在客户端即时筛选并显示可逐个移除的筛选标签，筛选与分页、排序、图表及导出同步；
  - **网格内即时查找与过滤（`⌘F` / `Ctrl+F`）**：表数据支持当前页高亮定位与上下跳转，SQL 查询结果支持跨全部已加载行高亮及「仅看匹配行」即时过滤；
  - **宽表单行竖排详情 & 双行并排对比抽屉**：右键「查看行详情（竖排）」支持字段搜索、JSON 自动格式化与上一行/下一行切换；框选相邻 2 行后右键「对比选中的 2 行」可并排高亮差异列并提供「仅看差异列」开关；
  - **整段列头点击 & `Shift+点击` 多列组合排序**：点击列名整段区域即可排序，按住 `Shift` 点击多列追加次级排序并展示数字优先级徽标，拦截 `Shift` 下的原生文本涂蓝；表数据服务端拼装多列 `ORDER BY`（导出查询同步），SQL 查询结果客户端按多列组合排序；
  - **表头拖动交换 / 重排列顺序**：按住列头水平拖动即可直接交换相邻列或跨列重排（超过 `6px` 才进入拖列态，不干扰点击排序与列宽拖拽），同步作用于数据格、冻结列偏移、选区复制、实时聚合、导出 / 图表 / 画像及行详情对比抽屉，并可在列菜单或列头右键一键「重置列顺序」；
  - **批量安全填充（表数据视图）**：框选多行后支持 `⌘D` / `Ctrl+D`（或右键）「向下填充（首格值）」及「选区设为 NULL」，自动跳过键列、生成列与非空列，所有变更进入暂存队列，提交前通过 SQL 预览统一单事务提交。

### v1.3.2（2026-11-27）

- **单列复制与单列 / 选列导出增强**：
  - 表数据视图与 SQL 查询结果的列头 `<th>` 及单元格右键菜单新增整列快捷操作：选中整列、复制整列（仅值，不含表头）、复制整列（含列名）、复制整列为 SQL `IN (…)` 列表（按当前数据库方言转义字面量、跳过 `NULL` 并保序去重），以及「导出列 `{column}`…」直达单列导出；
  - 导出对话框新增折叠式「导出列」选择器（支持任意勾选、一键「仅此列」与「全选」，按列下标投影兼容重名列）与 `DISTINCT` 去重开关；仅导出单列时默认文件名与后台任务名自动附带列名；
  - 表数据「整张表」流式导出按所选列与 `DISTINCT` 动态生成 SQL，开启去重时 `ORDER BY` 自动收敛至已投影列以兼容 PostgreSQL、MySQL `ONLY_FULL_GROUP_BY`、Oracle、SQL Server 等全部关系库方言。
- **依赖安全与工程修复**：
  - 升级 Rust 依赖 `url` 至 `2.5.9`（修复 `RUSTSEC-2026-0592`）与 `cookie` 至 `0.18.3`（修复 `RUSTSEC-2026-0594`）；
  - 加固 CI `clippy -D warnings` 与 `odbc` feature 门禁检查，并同步用户手册与安装检查清单。

### v1.3.1（2026-11-22）

- 国产数据库适配与方言缺口收口（`rfcs/driver-and-gap-closure.md`，`DC0–DC7`）：
  - **openGauss SM3 认证**：本地转发口新增国密 SM3（`AUTH_REQ_SM3 = 13`，GB/T 32905-2016）挑战应答支持，同时兼容 `password_encryption_type = 2`（SHA256）与 `3`（SM3），并将转发监听迁移至独立常驻 Tokio 运行时，修复多连接与短命运行时切换导致的监听失活；
  - **KingbaseES（人大金仓 V9，PG 模式）**：通过 UTF-8 真库 42/42 全量冒烟验收（目录、执行计划、改结构、绑定参数、导入导出与 `pg_dump` 备份），自动过滤 `sys_catalog`、`sysmac`、`sysaudit` 等 9 个内置系统 schema，新增连接表单快捷预设与 DBeaver 导入映射；
  - **Dameng DM8（达梦 V8）**：新增默认关闭的可选 `odbc` Cargo feature（`odbc-api` + 用户本机官方 `libdodbc`/`dodbc` 驱动，纳入 `M1` 动态驱动收窄、零闭源动态库随包分发），覆盖对象目录、元数据、补全、ER 图、流式参数化查询、事务批量写入、流式导出、活跃会话与只读 CLI / MCP，内置自动临时 `dm_svc.conf`（`PG_UTF8`）与超长 CLOB 宽字符防截断/防 panic 处理；
  - **关系库活跃会话与锁诊断面板**：覆盖 MySQL、PostgreSQL、openGauss、KingbaseES、SQL Server、Oracle、ClickHouse 与 Dameng DM8，工具栏与命令面板按需手动刷新（零后台轮询），终止会话强制二次确认并遵循 `PROD` 红色警示；
  - **SQL 编辑器无表别名裸列补全**：`FROM` / `JOIN` 引用表后无需前缀即可直接补全对应列名，多表同名列自动标注来源表并兼容引号标识符、子查询与语句边界；
  - **Redis Sentinel 故障转移增强**：支持填写多哨兵节点列表自动顺序降级探主，写操作或普通命令遇切主 `READONLY` 时自动重新发现新主并执行单次重试（含防死循环保护）；
  - **OceanBase 表达式默认值消歧**：MySQL 模式下改结构与跨库结构比对自动扫描 `SHOW CREATE TABLE` 补标 `DEFAULT_GENERATED`，避免 `DEFAULT (UUID())` 等表达式默认值被误重述为字符串字面量。
- 前端构建依赖安全加固：`typescript-eslint` 升级至 `^8.73.0`（连带 `minimatch ^11.0.1`），摘除 `audit:frontend` 全部临时 `--ignore`，342 个前端包零已知漏洞。

### v1.3.0（2026-11-21）

- 内置 DuckDB 统一结果集分析与可视化（`rfcs/duckdb-analytics.md`）：新增受控内存 DuckDB 分析沙盒（10 万行 / 512 MB 上限、加载后立即锁死 `enable_external_access = false` 与 `lock_configuration = true`、支持取消与 LRU 淘汰），覆盖 SQL 查询结果、表浏览、MongoDB 集合与 Elasticsearch 命中结果的列级数据画像（Data Profiling）、二次 SQL / `PIVOT` 透视、Apache Parquet 导出及本地数据文件（`.parquet` / `.csv` / `.tsv` / `.json` / `.ndjson`）免连接即席探索；原生 SVG 图表扩展堆叠柱状图、面积图、散点图与 24×24 热力图，超 200 行提供显式内存 DuckDB 聚合，并支持导出带主题底色的 SVG 与 2× PNG。
- 多数据模型深度分析与体检增强（`rfcs/multi-engine-analytics.md`）：
  - 关系库数据画像支持「当前页」与继承当前筛选/排序的 1,000 / 5,000 / 20,000 行有界表抽样，按列语义展示时间趋势折线、空字符串与首尾空白计数、高基数折叠、顶部体检摘要条与 `<` / `>` / `IS NULL` 一键回表筛选；
  - DuckDB 工作台支持附加最多 4 张本地 CSV/Parquet/JSON 参考表（`ref_1..ref_4`）并附带 `LEFT JOIN` / `EXCEPT` / 金额核对快捷对账模板；
  - 画像页新增一键复制脱敏 Markdown 体检报告、单遍 DuckDB Pearson 相关性矩阵（双极蓝红热力图与二维 Markdown 复制）以及受 `ai` feature 门控的脱敏统计摘要 AI 体检解读（零原始行外发，可展开核对完整提示词）；
  - 非关系库新增原生只读诊断：Redis `SCAN` 渐进式前缀内存/TTL/BigKey 体检、MongoDB `$sample` 嵌套 Schema 漂移/数组长度分布与 `$indexStats` 僵尸索引识别、Elasticsearch `size: 0` 原生聚合模板与 Mapping/分片/热索引体检、Neo4j `O(1)` 标签关系概览与有界超级节点拓扑分析。
- 顶层无头 CLI、TTY 格式化高亮与 MCP 可用性增强（`rfcs/cli-mcp-usability.md`）：CLI 升级为顶层直调 `dataomni <command>`（保留 `dataomni cli <command>` 兼容别名），交互终端自动漂亮缩进与 ANSI 语法高亮 JSON / Markdown，管道重定向自动输出紧凑纯 JSON，新增 `--pretty` / `--compact` / `--color` / `--no-color` 与子命令 `--help`；新增 `profile`（CLI 支持 `--file`、MCP 物理隔离本地文件）、`export --format parquet`、`query --param` / `--param-null` / `--params-json`、`diff` 只读结构比对（MySQL / PostgreSQL 3 次批量元数据查询优化）及连接级本地业务语义备注（`semantics/<id>.md`）；MCP 常驻会话内自动复用 SSH 隧道；设置页新增「命令行与 Agent」一键接入引导与只读审计日志查看器；内置 `dataomni guide` 与官网托管的 `https://dataomni.dev/SKILL.md` 同源同步。
- 克制型应用内 AI 增强（`rfcs/ai-sql-assist.md`，继续位于 `ai` Cargo feature 后，零数据行外发）：修补 AI 密钥缺失检测，新增请求取消、连接测试、多预设配置、本地 Ollama 无 Key 直连（自动绕过系统代理）与「`STAGING`/`PROD` 仅允许本地模型」路由守卫；SQL 编辑器新增自然语言生成 / 改写、报错诊断修复与 EXPLAIN 瓶颈解读三处克制接入（可展开查看发包原文、绝不自动执行 SQL）；ER 图新增按批草拟业务语义注释并写入 `semantics/<id>.md` 与 CLI / MCP 形成闭环。
- 连接体验与钥匙串修复：编辑已保存连接时直观标识已保存密码状态（支持保留原密码不重输或显式清除），并修复 macOS Keychain 覆盖旧条目时的 `-25244` 错误。

### v1.2.2（2026-11-19）

- 应用内签名平滑更新与安装渠道防冲突：独立安装包（macOS `.dmg`、Windows `.msi` / `-setup.exe`）接入 `tauri-plugin-updater` 与 Minisign Ed25519 签名校验（`latest.json`），采用「横幅点升级 → 弹窗查看说明并下载验签 → 人工确认立即重启安装」三步显式交互，绝不后台静默下载或强制重启，重启前自动串联未提交事务确认、活跃导入导出提醒与草稿落盘；自动识别 Homebrew Cask 安装副本并提供一键复制 `brew upgrade --cask dataomni`，拦截包管理器副本（Homebrew / `.deb` / `.rpm`）自覆盖，见 `rfcs/auto-update.md`。
- 可选驱动编译期解耦：将 Oracle（ODPI-C 动态库驱动）拆分为默认开启的 `oracle` Cargo feature（`default = ["ai", "oracle"]`），支持 `--no-default-features` 构建不依赖外部动态库的精简二进制，并在新建连接表单按编译期实际编入的驱动动态展示。
- 发布流水线与隐私合规：GitHub Actions 全量升级至原生 Node 24 主版本（清零弃用告警），新增正式版公开后自动复核公证票据与 `brew style` 并同步 `dataomni-rs/homebrew-tap` 的工作流；官网上线中英双语隐私与数据安全声明页（`/privacy/`、`/zh/privacy/`）。

### v1.2.1（2026-11-18）

- macOS 签名公证与 Homebrew Cask：macOS 安装包（`.app` 与外层 `.dmg`）正式接入 Apple Developer ID 签名、Apple `notarytool` 公证与 `stapler` 离线票据钉合，下载拖入「应用程序」即可直接打开，无需手动清除隔离标记；支持通过官方 Tap 安装（`brew install --cask dataomni-rs/tap/dataomni`）并自动把 `dataomni` 命令行软链至 `$(brew --prefix)/bin/dataomni`。同团队证书后续升级不再触发系统钥匙串重复授权。
- macOS 打包元数据：`Info.plist` 的 `LSMinimumSystemVersion` 从默认的 `10.13` 修正为 `12.0`（Monterey），与 Apple Silicon 支持基线及 Homebrew 审计规则对齐；发布流水线新增包内 Oracle Instant Client 逐字节 SHA-256 校验门。

### v1.2.0（2026-11-18）

- 外部连接导入：首页「导入连接…」与命令面板新增对 Navicat `.ncx`（含 `InitialDatabase`、Oracle 服务名 / SID、MariaDB 预设、TLS CA、SSH 隧道）与 DBeaver `data-sources.json`（含 JDBC URL 解析、SSH 通道、`prod` 环境映射）的离线预览导入；前后端双重剥离加密口令与私钥密码，并将命令行与 Agent 访问重置为关闭，见 `rfcs/external-connection-import.md`。
- 本地参数化查询模板：编辑器工具栏与命令面板（⌘K）新增查询模板管理，直接复用 `:name` 绑定参数词法（不引入模板宏语法），支持按方言筛选、保留撤销栈插入以及「插入并执行」直接弹出参数框，见 `rfcs/query-templates.md`。
- 关于与帮助入口：设置「关于与诊断」与 macOS `Help` 菜单新增直达官网文档（按当前界面语言打开 `/` 或 `/zh/`）与问题反馈入口。
- 稳态与连接池加固：后端彻底移除残留的 `tauri-plugin-sql` 依赖，目录连接池统一收归同步 `SqlxRegistry`；补齐窗口隐藏与退出时的查询草稿立即落盘钩子；表数据浏览、就地提交与后台导入导出遇到连接断开或 SSH 隧道中断时统一激活顶部断线重连引导。
- 真库回归补齐：DuckDB 接入 `scripts/schema-diff-verify.sh` 结构比对往返脚本验收；Oracle 23ai Free 补齐 `:name` 绑定参数与约束索引区分真库冒烟用例，云端七套真库定时回归全绿。

### v1.1.0（2026-11-16）

- 生成代码：ER 图（与 AI 设计页）的导出菜单里多了「生成代码…」。按图上看得到的表，生成以下几种：
  - Prisma schema；
  - TypeORM 与 MikroORM 实体（NestJS 用）；
  - SeaORM 实体；
  - sqlx 的 `FromRow` 结构体。

  对话框里能预览、复制，也能保存；多文件的保存进一个目录，只写新文件、不覆盖。
  映射不了的类型、生成不了的表（例如没有主键）都在开头列出来。生成出来的代码对着各家自己的工具检查过，
  见 `scripts/codegen-verify.sh`。
- 结构比对与同步脚本：ER 图工具栏的「比对结构…」。选另一个连接，比表、列（类型、可空、默认值）、主键、
  索引与外键，差异按表列出、逐项勾选，生成让目标与源一致的脚本：
  - 删表默认不勾，删列、删表在预览里列为「会连数据一起删掉」；主键不同只报告；
  - 做不到的逐项写明理由（例如 SQLite 不能事后加外键），不拼进脚本；
  - 不直接执行：目标是当前连接时放进编辑器，执行时照常按连接环境确认；
  - 两边是不同种类的数据库时只出差异报告。

  在 SQLite、PostgreSQL、MySQL、SQL Server 的真库上做过往返验收：执行脚本后再比一次为空，见 `scripts/schema-diff-verify.sh`。
- 绑定参数：编辑器里的语句可以写 `:name`，运行前弹框填值，值由驱动绑定，不拼进 SQL，文本不用加引号：
  - 每个参数可选「文本」或「数字」，也可以勾 NULL。SQL Server 的 `TOP (@P1)` 只收数字；PostgreSQL 不用选，按语句里的类型转换；
  - 值按标签记住，下次运行时预填，不写进工作区快照；
  - 引号、注释里的不算，`::type`、`:=`、Oracle 触发器里的 `:new.col` 也不算；
  - ClickHouse 与执行计划暂不支持，会直接说明。

  在 PostgreSQL、MySQL、SQL Server、SQLite、DuckDB 上验过（见各家的真库用例）。
- MCP 服务：`dataomni mcp` 把命令行的只读命令包成 stdio 上的 MCP 服务，给 Claude Desktop 这类不能跑 shell 的
  Agent 用。工具与命令一一对应（`connections`、`query`、`explain`、`schema`、`ddl`、`dictionary`、`test`，
  以及 `mongo`、`redis`、`neo4j`、`es`），权限门是命令行那一份：只看得到开放为只读的非生产连接，只放行读。
  会读写本机文件的 `export`、`backup`、`csv-preview` 不给。接法见用户手册「命令行与 Agent」。
- 修正：MySQL 结构编辑把默认值改成 `CURRENT_TIMESTAMP` 时报语法错误（1064）。
- 修正：另开一个 SQLite 连接再关掉时，当前的 SQLite 连接会跟着断开；同时去掉前端直连 SQLite 插件权限，统一走后端连接池，缺失的库文件不再被悄悄新建。
- 修正：对象树选表后自动预览查询的 100 ms 定时竞态。
- 内带的 DuckDB 从 1.5.5 升到 2.0.0。随之修好：Windows 上 DuckDB 库文件放在超过 260 字符的路径下打不开
  （没开系统长路径时）。注意：已有的库文件打开、写入后**仍是原来的格式**，1.x 的工具照样能读；
  **在 DataOmni 里新建的库是 2.0 格式**，1.x 的 DuckDB（如 `pip install duckdb==1.*`）打不开。
- 安全加固：启用 WebView CSP；文件读写命令拒绝访问应用配置目录（含 `..` 与符号链接解析）；命令行与 MCP 的只读门补拦 `dblink_*`、`pg_sleep`、`SLEEP`、`BENCHMARK`；连接表单在「优先 / 要求 TLS」两档明确提示不校验证书；修复 CI 发布构建未保留 macOS Hardened Runtime 与 Instant Client 授权的问题；升级 `rustls`、`russh`、`quinn-proto`、`vite` 等前后端依赖消除已知漏洞。
- 性能：编辑器打字不再触发整棵界面树重渲染，工作区快照改为防抖写入（关窗口前补写）；二进制列十六进制编码改为单次分配查表并省掉行大小统计的重复序列化。

### v1.0.0（2026-11-05）

第一个正式版（`rfcs/roadmap-1.0.md`）：三个平台的安装、升级、卸载与完整回归都走过了。
从 0.6.x 升上来的，rc.1 与 rc.2 的改动也都在这一版里，见下面 v1.0.0-rc.2 一节。比 rc.2 多了：

- 开发、测试环境的连接也挂环境标识（灰色「开发」、蓝色「测试」），四种环境都有，按危险程度从灰到红
- Redis 字符串值与 hash、list、set、zset、stream 的元素是 Python pickle（protocol 2–5，如 taskiq 的结果）时按 Python 写法解码、按类型上色显示；是 JSON（以 { 或 [ 开头）时排版上色，大整数照原文不丢精度；都可切回原样；只读数据，不导入、不执行其中引用的类或函数
- 上色补齐：Redis 控制台的回答、Mongo 控制台的回答、表格改动提交前的 SQL 预览、导出对话框的 SQL / JSON 预览
- 修复：侧边栏连接下拉框里，带环境标识和「已连接」的那一行连接名被挤得只剩一个字（编辑、删除按钮不显示时仍占着宽度）

### v1.0.0-rc.2（2026-10-29）

1.0 的候选版（`rfcs/roadmap-1.0.md` 的 rc：三平台验收）。在三个平台的包上走完回归、修完发现的问题后打 `v1.0.0`。
rc.1 只出过草稿、没有发布，它的改动都在这一版里。

- 修复：批量导出表结构时，默认文件名直接用库名——SQLite / DuckDB 的库名是完整路径、内存库是 `:memory:`，
  在 Windows 上带出 `\`、`:` 这类不许出现在文件名里的字符。现在只取路径最后一段、去掉扩展名并替换非法字符
- 修复：连接改名后，已开着的「查询 · 旧名」标签还叫旧名；现在当场换成新名（含最近关闭的标签）
- 修复：后台任务（导入、导出、备份）的标题按起任务时的语言定下，切换语言后任务中心与关窗确认里还是原来的语言
- 修复：Windows 上 SQLite 库文件放在超过 260 字符的路径下打不开、也备份不进去（没开系统长路径时）；
  任何平台上路径里带 `%`（如文件夹 `a%20b`）时被当成转义解码、打开的是另一个文件。DuckDB 的超长路径仍不支持
- 修复：连 Oracle 失败后，家目录里会多出一个 `oradiag_<用户名>` 目录（Instant Client 的诊断日志）。现在写进系统临时目录
- 命令行 `dataomni cli`：给终端与 AI Agent 只读地用应用里配好的连接，见上文「命令行与 Agent」与用户手册
- 修复：导出 JSON 时 MySQL 的整数（含 `INT`）与 SQLite 的 `INTEGER` 写成了字符串（`"1"`）。现在各库一致：
  不超过 ±(2^53−1) 的整数写成数字，超出的（如 `BIGINT UNSIGNED` 的最大值）和 `DECIMAL` 仍写成字符串，不丢精度
- 修复：MySQL / PostgreSQL 的端口直接拒绝连接（库没起来）时，连接要等满 30 秒、报成「主机没回应」；
  现在 macOS / Linux 约 1 秒、Windows 约 2–3 秒（系统收到拒绝后还会重试几次）就报「Connection refused」。
  命令行原先等满 10 秒，同样变快
- 修复（Windows）：SSH 私钥路径手打 `~\.ssh\id_ed25519`（反斜杠）认不出；把文件拖进窗口时 WebView 会接管拖入
- 修复：两条连接配置连的是同一台、同一个库、同一个用户（如 SQL Server 上一条主连接、一条只看某库的副本）时，
  从一条切到另一条后显示「已连接」，对象树却报未连接、重试也没用；断线后重连同一条也可能这样。
  影响 SQL Server、Oracle、DuckDB、ClickHouse、MongoDB、Redis、Neo4j、Elasticsearch
- 修复（Windows）：在终端里直接敲 `dataomni cli …` 什么也不印（发布版是窗口程序）；现在借用终端的控制台输出。
  经管道调用（Agent）本来就正常
- 修复（macOS）：升级之后删除以前版本存过密码的连接会报「没能从系统钥匙串删掉这条密码」，连接删不掉
- 修复：MySQL 5.7 上 TLS 选「要求」「优先」时只报 `HandshakeFailure`；现在说明要改成「禁用」（或升级到 8.0）。
  结构页的「检查约束」一段不再印红字 `Unknown table 'CHECK_CONSTRAINTS'`，改为说明 5.7 没有这个目录
- 修复：MySQL 5.7（与 MariaDB 10.5 之前）上结构编辑只改列名时报语法错；现在用 `CHANGE COLUMN` 改名
- 修复：MySQL 系的查询结果里，`_bin` 排序规则的文本列（MariaDB 的 JSON 列、大小写敏感的 varchar）表头标成 `LONGBLOB` /
  `VARBINARY`；认得出来源表的查询（单表、裸列名）现在照目录显示声明类型，与表数据页一致
- 修复：PostgreSQL / MySQL 连接的 TLS 选「校验 CA」时一连接就出错（后端 panic，rustls 挑不出默认的加密实现）
- openGauss / GaussDB 只存 sha256 口令的用户（openGauss 的默认）现在连得上，不用再请管理员改口令的存法
- Elasticsearch 可以用 API Key 登录（连接表单「认证方式」选 API Key；Kibana 给的 encoded 与 `id:api_key` 两种写法都收）
- Oracle 可以按 SID 连接（连接表单「连接方式」选 SID），11g 及更早的库与只在监听里登记了 SID 的库也连得上
- CockroachDB 的结构页列得出触发器了（此前那一段只显示「列不出」）
- openGauss 的序列属性页读得出了（此前报 `pg_sequences` 不存在）
- Redis 可以经 Sentinel 连接（连接表单「部署方式」选 Sentinel，填主节点名），也可以连集群（选「集群」，填任意一个节点）
- Neo4j 可以按集群路由连接（连接表单勾「按集群路由连接」，即 `neo4j://`）
- SQL Server 的执行计划可以「真的执行一遍」（`SET STATISTICS XML`），每一步带实际行数与耗时
- Neo4j 可以在界面上建关系（节点编辑框里「从这个节点建关系」，再点终点）
- ClickHouse 的 MergeTree 表在表格里改一行时按物理位置定位：一模一样的两行能分开改，数完到执行之间别处写进来的一模一样的行不会被一起改
- SQL Server 的 `sp_help`、`EXEC` 过程与 MySQL 的 `CALL` 返回几个结果集时逐个显示（此前只显示第一个，`sp_help` 的列在第二个里）
- 表数据页的右键菜单里可以「编辑这一行」（操作列在最右边，列多时要横向滚过去才看得到）
- 修复（macOS）：新版 macOS 在 Dock 与访达里给应用图标套了一层灰色底板
- 可以勾一批表，一次导出它们的建表语句（`.sql`）或数据字典（Markdown）：对象树上「表」那一组右键「导出表结构…」。建表语句用数据库自己给的原文；PostgreSQL、openGauss 与 SQL Server 库里没有表的原文，按目录重建（列、默认值、主键、检查约束、索引、外键），建不出来的部分在文件里注明。被引用的表排在前面，文件能从头执行

### v0.6.1（2026-10-07）

Linux 打包版完整回归（`rfcs/roadmap-1.0.md` 的 R7-linux）修的几处：

- 📦 deb / rpm 声明依赖 `ca-certificates`：最小安装的 Ubuntu 22.04 上原先检查更新失败，连 HTTPS 的 Elasticsearch、ClickHouse 与 AI 请求同样会失败；
  检查更新与 AI 请求失败时报错写出底层原因，不再只有一句 `builder error`
- 📦 软件包说明列出现在支持的库
- 🐛 Oracle：用 SYSTEM 这类 Oracle 自带的账号登录时，对象树列出当前登录的 schema
- 🐛 停掉一条长查询后改写语句，新语句的卡片不再写「已停止 / 重新执行」
- 🐛 表数据页「紧凑」行高生效（操作列原先把每行撑在原来的高度）

### v0.6.0（2026-10-07）

不加功能，为 1.0 打底（`rfcs/roadmap-1.0.md` 的 R0–R7-mac）：

- 🐛 退回旧版不再连累数据：`connections.json` 里有一条旧版读不懂的连接（比如以后新加的数据库类型）时，其余连接照常显示，
  那一条和新版加的字段在保存时原样写回；查询历史与标签快照遇到更新的格式时只读不覆盖。0.5 写下的文件存成固定样本，每次构建都验
- ✨ 日志文件（满 2 MB 换一份，不记口令；有一道门扫描日志调用点）；「设置 → 关于与诊断」可以复制诊断信息、在文件夹中显示日志
- ✨ 启动时检查新版本：每天最多一次，只问 GitHub 最新的版本号，有新版本时在标签栏下面提示，不自动下载；设置里可关
- 📝 GitHub issue 模板：缺陷（附诊断信息）、想连的库或部署形态
- 📦 Windows 安装包每次发版先在 CI 里静默安装、启动、升级、卸载一遍，过了才建 Release；SmartScreen 与界面仍没在真机上走过
- 🐛 macOS 打包版逐库回归修的几处会改坏数据的：JSON 格里敲的直引号被系统换成弯引号；SQLite 没声明类型的列里改一个数存成了文本
- 🐛 连接与断线：SSH 隧道断了按断线报并给出重连；重新连接后留在原来的标签上；钥匙串里没有口令时直接打开编辑表单；
  主机不回应时说清是连不上，不印驱动原话；敲完立刻执行时，失败的红字不再被半秒后的解析抹掉
- 🐛 界面：列表上右键不再弹出系统的「查询 / 翻译」菜单；后台任务按钮不再盖住翻页栏；建表、删表这类结果不再印复制提示与图表、导出按钮；
  openGauss 的系统 schema 不进对象树
- 📝 手册写明 macOS 每次升级后，每条保存的口令都会被问一次能否读钥匙串

### v0.5.1（2026-10-06）

安装包第一次由 GitHub Actions 打：macOS（Apple Silicon）、Linux（x86_64）、Windows（x86_64，还没在 Windows 上装过），均未签名，
首次打开怎么放行见上文「安装方式」。

- 🐛 七十多处缺陷修正，记录见 TODOs「P0-P3 无阻塞级缺陷」，其中会悄悄出错的几处：SQL Server 结果里同名的列互相覆盖；
  风险判定把整张换掉表、清空一列当成非破坏性；块注释、`#` 与反斜杠没按方言读；CSV 导入往自增 / serial 列写 id 不提醒序列不跟着走；
  SQLite 的 rowid 别名写了 NOT NULL 就被当成必填
- 🔁 连接导出 / 导入（首页），文件里不含口令与 SSH 密钥
- 🔤 设置 → 外观：界面字体、代码编辑器字体与字号、界面缩放
- 📦 GitHub Actions 打三个平台的安装包（macOS Apple Silicon、Linux x86_64、Windows x86_64），推 tag 时放进草稿 Release；
  第一次有 Windows 安装包（还没在 Windows 上装过）

### v0.5.0（2026-10-04）

安装包与 v0.4.0 相同：macOS（Apple Silicon）与 Linux（x86_64），均未签名；仍不提供 Windows 安装包。

- 🐛 约 200 处缺陷修正：macOS 与 Linux（GNOME Wayland）打包版逐库回归，类型边界值、导出往返、
  事务与表格写入、各工作区的写法与 mongosh / redis-cli / Kibana / Cypher 对齐，记录见 TODOs「P0-P3 无阻塞级缺陷」
- 🦆 DuckDB：打开文件、查询、对象树与结构页、表格编辑与事务、执行计划、改结构与建表、CSV 导入、整表导出
- 📈 ClickHouse：查询、对象与结构浏览、表数据（一次改一行，前后各核对一次）、执行计划、导出；取消即在服务端停下
- 🔎 Elasticsearch：连接、对象树（索引、别名、数据流）、Dev Tools 写法的控制台（JSON 与表格两种看法，
  大整数不失真，会写的先按门槛确认）；Mapping 结构页、从搜索结果里改删文档、删索引与数据流、
  聚合结果的表格；OpenSearch 验过
- 🍃 MongoDB 命令台（`db.runCommand`）；🔑 Redis stream 条目的添加与删除
- 📝 `.sql` 标签就地保存（⌘S 写回原文件，⇧⌘S 另存为）；Cypher、Elasticsearch、Redis 的执行也进查询历史
- 🎨 只读的代码也上色：执行前确认里的语句、DDL、结果里的 JSON、MongoDB 的文档、语句列表与查询历史，
  颜色和编辑器一致
- 📂 编辑器里多条语句的结果可以逐条或全部收起，收起后标题上留一句摘要
- 🏠 首页连接多时只让连接列表滚动，「新建连接」与「打开数据库文件」留在原地
- 🛠️ `scripts/install-macos.sh`：构建并装进 `/Applications`
- 📤 导出为 `INSERT` 语句（表数据与查询结果，含整表流式导出）
- ✨ AI 设计新表（Anthropic / OpenAI 兼容，默认关，Cargo feature `ai`）；MongoDB 上设计集合与 `$jsonSchema` 校验规则；
  Neo4j 上把图模型画出来并建唯一约束与索引
- 📚 ER 图导出数据字典（Markdown）与 Agent Skill（`SKILL.md`）
- 💾 SQLite / DuckDB / PostgreSQL / MySQL 备份（连接信息与命令面板），MongoDB 按库备份（对象树右键）

### v0.4.0（首个发布版）

版本号对应 [TODOs.md](TODOs.md)「发布里程碑」：v0.2、v0.4 的条件已满足；
v0.3 只差 Windows 安装验证，所以这一版**不提供 Windows 安装包**。

- 🔗 MySQL、PostgreSQL、SQLite、SQL Server、Oracle；MariaDB、TiDB、CockroachDB
  走对应的连接类型，每一格都有真库用例（见兼容性矩阵）
- 🍃 MongoDB：库与集合、文档的条件 / 排序 / 分页、增删改、集合的建与删、执行计划；
  认证库、TLS、客户端证书与 X.509 登录、`mongodb+srv://`、SSH 隧道
- 🔑 Redis：逻辑库、按模式翻键、六种类型的值、redis-cli 写法的命令行，
  键与元素的增删改；口令 / ACL 用户、TLS、SSH 隧道。不含集群与 Sentinel
- 🕸️ Neo4j：连接、按库列出标签与关系类型、Cypher 查询标签（结果按 Cypher 字面量显示，
  写入计数，会写的先按门槛确认）；结果里有节点与关系时画成图；在界面上改属性与标签、删节点
  与关系、建节点；`EXPLAIN` / `PROFILE` 的计划树
- 🛡️ 凭据存入系统钥匙串，TLS 模式可配置，SSH 隧道，日志脱敏
- ⚡ 查询超时、取消、结果截断与流式回传；多标签、脚本、历史
- 📊 表数据浏览与编辑、事务、结构变更、执行计划、导入导出、ER 图
- 📦 macOS（Apple Silicon）与 Linux（x86_64）安装包，均未签名

当前开发进度与阶段划分见 [TODOs.md](TODOs.md)。

## 📄 许可证

本项目采用 [MIT 许可证](LICENSE) - 查看 [LICENSE](LICENSE) 文件了解详情。

## 🙏 致谢

- [Tauri](https://tauri.app/) - 跨平台桌面应用框架
- [React](https://reactjs.org/) - 用户界面库
- [Tailwind CSS](https://tailwindcss.com/) - CSS框架
- [Lucide Icons](https://lucide.dev/) - 图标库

## 📞 联系我们

- **官方网站**: [dataomni.dev/zh/](https://dataomni.dev/zh/)（[English](https://dataomni.dev)）
- **支持邮箱**: [support@dataomni.dev](mailto:support@dataomni.dev)
- **项目主页**: [GitHub](https://github.com/dataomni-rs/DataOmni)
- **问题反馈**: [Issues](https://github.com/dataomni-rs/DataOmni/issues)
- **功能建议**: [Discussions](https://github.com/dataomni-rs/DataOmni/discussions)

---

<div align="center">

**DataOmni** — 原生轻量数据库客户端，AI 无头只读查库底座

⭐ 如果这个项目对您有帮助，请给我们一个星标！

</div>
