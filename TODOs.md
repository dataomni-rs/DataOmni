# DataOmni 开发路线与完成度追踪

> **归档**：本文件只留**还没做完的**、**接下来要做的**，以及**「当前版本不做」的可执行重估条件**。做完的条目怎么做、怎么取舍、怎么反向验证，都原样留在归档里：
> - [`docs/archive/TODOs-2026-11-18.md`](docs/archive/TODOs-2026-11-18.md)：到 `v1.2.1`（Apple Developer ID 签名公证与官方 Homebrew Tap 上线）为止。代码与测试里写的「TODOs S0–S4」「TODOs V2 / V4」「TODOs W1–W4」「TODOs E1–E2」指这一份。
> - [`docs/archive/TODOs-2026-11-17.md`](docs/archive/TODOs-2026-11-17.md)：到 `v1.1.0` 与官网 `dataomni.dev` 上线为止。代码与测试里写的「TODOs R1–R7」「TODOs C1 / C2 / D2 / D3」「TODOs QS1–QS6 / QT1–QT5 / QR1–QR2」「TODOs PA1–PA8」「TODOs G1–G13」「TODOs A8a」指这一份。
> - [`docs/archive/TODOs-2026-10-06.md`](docs/archive/TODOs-2026-10-06.md)：到 `v0.5.1` 发布为止。代码与测试里写的「TODOs A6b」「TODOs B2b」「TODOs「P0-P3 无阻塞级缺陷」」指这一份。
> - [`docs/archive/TODOs-2026-09-27.md`](docs/archive/TODOs-2026-09-27.md)：更早的记录。「TODOs 4.2「ClickHouse」」这类章节号指这一份。
>
> 原则不变：动手前先评估，结论要带「当前版本」的限定；「不做」要写成可执行的重估条件；做完先提交，再回来改这里的状态；**应用/配置变更与 `site/` 官网变更严禁混在同一个 PR 中**。

## 使用规则

- `[ ]` 未开始　`[-]` 进行中　`[x]` 已完成并通过验收　`[!]` 阻塞（条目下说明原因）
- 完成时在条目末尾补上提交号和验证方式；做法、取舍和反向验证的记录写在条目下面
- 新接一种库，要补齐连接、元数据、执行、分页、导入导出和测试，达到核心验收标准后才标「已支持」
- 这份文件长到约 100 KB 时，照原样再归档一次
- **收到缺陷报告先搜归档**：回归时看到但没修的各处都写了重估条件，多半是「有人报」。有人报了，对应的条件就触发了

## 总体进度

| 阶段 | 目标 | 状态 |
|---|---|---|
| P0–P5 | 核心连接查询内核、日常工作闭环、NoSQL 工作区、统一桌面 UI 与交互 | [x] |
| P6–加固 | AI 设计与备份、只读 CLI、依赖审计、前端零 `sql:*` 权限与严格 CSP | [x] A0–A6c、A9、A8a（只读）、QS1–QS6、QT1–QT5、QR1–QR2、PA1–PA8 完成 |
| v1.0 | 稳定桌面客户端（`rfcs/roadmap-1.0.md`） | [x] `v1.0.0` 2026-11-05 正式发布 |
| v1.1 与官网 | 代码生成、结构比对、绑定参数、只读 MCP 与 `dataomni.dev` 上线 | [x] `v1.1.0` 2026-11-16 发布，官网 `https://dataomni.dev` 2026-11-17 上线 |
| v1.2 | 移除 `tauri-plugin-sql`、多页双语文档、连接迁移导入、查询模板、macOS 签名公证、Homebrew Tap、应用内签名更新、双语隐私页与驱动 feature 解耦（`rfcs/roadmap-1.2.md`、`rfcs/roadmap-1.3.md` 核心项） | [x] `v1.2.0`（2026-11-17）、`v1.2.1`（2026-11-18）与 `v1.2.2`（2026-11-19，含 `P0–P3`、`U1`、`U2`、`M1`）正式发布 |
| v1.3.0 夯实根基 | 内置 DuckDB 统一分析与可视化（DA）、CLI/MCP 可用性增强（CM）、应用内克制型 AI 增强（AI）与跨平台实机验收（`V1`） | [x] `DA0–DA3`、`CM1–CM4`、`AI0–AI2`、顶层无头 CLI 与 TTY 高亮、3 查询批量 `diff` 与 MCP SSH 复用、分析/外键跳转 UX 打磨均已随 `v1.3.0`（2026-11-21）正式发布（`V1` 跨平台实机验收继续跟踪） |
| v1.3.0 多模型分析 | 结构化表级抽样与多表对账、Redis 空间/TTL/BigKey 体检、MongoDB 嵌套 Schema 漂移与僵尸索引、ES 原生聚合/Mapping 诊断、Neo4j 拓扑体检与分析增强（[`rfcs/multi-engine-analytics.md`](rfcs/multi-engine-analytics.md)） | [x] `AN0–AN6`（PR `#64`）与 `AN7–AN10`（PR `#65`）均已并入 `v1.3.0`（2026-11-21）正式发布 |
| v1.3.1 缺口收口与国产库 | openGauss SM3、无前缀裸列补全、Redis Sentinel 多哨兵/`READONLY` 切主、OceanBase 表达式默认值、KingbaseES、活跃会话与锁等待面板、达梦 DM8（[`rfcs/driver-and-gap-closure.md`](rfcs/driver-and-gap-closure.md)） | [x] `DC0–DC7` 全部合并（`DC0–DC4` + `DC6` PR `#69`、`DC7` PR `#70`、`DC5` 达梦 DM8 `odbc` feature PR `#71`），已于 2026-11-22 正式发布 `v1.3.1`（三平台 10 项产物、`latest.json`、`dataomni-rs/homebrew-tap` 与 `dataomni.dev` 全量上线） |
| v1.3.4 架构稳固与安全加固 | 2026-11-28 全仓架构与安全深度审计收口：信任边界与注入封堵（`H1–H7`）、前端竞态/方言收口与后端并发阻塞修复（`H8–H13`）、纵深防线与按变化边界结构减债（`H14–H18`） | [x] `H1–H18` 三批全部收口，已于 2026-11-28 正式发布 `v1.3.4`（PR `#86` / `#87` / `#88` + tag `v1.3.4`） |
| v1.4.0 集成库缺口收口 | 达梦改结构与 ODBC 执行计划、Redis mTLS、OpenSearch 只读兼容、MongoDB `--jsonArray`/聚合导出/`collMod`、ES 多节点容错、兼容库冒烟稳态、Doris/StarRocks 预设、ClickHouse 非事务 CSV 追加与 Oracle TCPS/Wallet（[`rfcs/engine-gap-closure-1.4.md`](rfcs/engine-gap-closure-1.4.md)） | [x] `EG0-E1`、`EG0-E2`、`EG1–EG8` 全部收口并通过全量闸门与真库实测 |
| v1.4.x 网格交互与一键复制 | 结果工具栏跨页一键复制（TSV/CSV/JSON/Markdown/SQL）+ 导出弹窗「复制到剪贴板」+ 查询结果/表数据列宽自由拖拽与双击展开 | [x] `CP0–CP4` 与列宽拖拽修复全部落地并通过 WKWebView/Playwright 实机核验及全量前端闸门（226 文件 2,555 测试全绿） |
| v1.4.1–v1.4.3 正式发版与国内加速分发 | 网格交互/列宽修复与依赖安全升级、Cloudflare R2 国内加速镜像（`dl.dataomni.dev`）、Windows `+crt-static` 零 `MSVCP140.dll`、一键示例库、达梦 ODBC `EXPLAIN FOR`、可选 `mas` 沙盒变体与官网更新 | [x] `v1.4.1`（2026-12-26）、`v1.4.2`（2026-12-28）与 `v1.4.3`（2027-01-01）正式发布；R2 镜像、应用内更新 `latest.json`、`dataomni-rs/homebrew-tap` 自动同步、`dataomni.dev`（PR `#122`）与 Glama `0.1.1` 全量上线 |
| v2.0 商业企业版筹备 | 面向企业的收费版（国产信创深度包 + 云数据库企业认证包 + 私有部署团队治理控制面），私有 crate 隔离不破坏 MIT 开源主仓（[`rfcs/team-enterprise-edition.md`](rfcs/team-enterprise-edition.md)） | [-] `ENT0` 与 `ENT1` 开源最小接缝（`deny.toml`、`AppIdentity`、`CredentialProvider`、`PolicyGate`/`RowMasker`/`AuditSink`）已并入 `main`（PR `#110`/`#111`/`#112`）；商业能力在独立私有仓推进 |
| 持续运维与条件项 | `V1` 跨平台实机验收、`V2` Nightly 稳态、`U3` 外部渠道与目录、`M2` 国产库、`M3` MAS 沙盒变体（`rfcs/roadmap-1.3.md` 长期跟踪项） | [-] `P4` 已清零；`M2` 已并入 `DC5–DC6` 跟踪，其余按外部触发条件推进 |

---

## v1.2.2 交付闭环与持续运维 / 条件触发项（原 `rfcs/roadmap-1.3.md` 跟踪池）

原 [`rfcs/roadmap-1.3.md`](rfcs/roadmap-1.3.md) 中的全部核心代码项（`P0–P3`、`U1`、`U2`、`M1`）均已合并并随 `v1.2.2` 正式发布；以下保留该池中的实机验收门（`V1`，随 `v1.3.0` 一起验收收口）及外部/按条件触发的长期跟踪项（`P4`、`V2`、`U3`、`M2`、`M3`）。

### 第一阶段（P）：CI / 发布流水线提效与自动化收口

- [x] P0 `TODOs.md` 第四次归档与 `v1.3` 路线重排（2026-11-18）
  - 已把包含 `v1.2.0`、`v1.2.1`（`S0–S4`、`V2`、`V4`、`W1–W4`、`E1`、`E2`）验收记录的原文件逐字备份至 `docs/archive/TODOs-2026-11-18.md`，新增 [`rfcs/roadmap-1.3.md`](rfcs/roadmap-1.3.md) 并同步更新 `AGENTS.md` 权威来源表。
- [x] P1 补齐 `.github/workflows/ci.yml` 打包脚本路径过滤白名单（`31875ca`，`src/ciWorkflows.test.ts` 先红后绿）
  - 已将 `scripts/homebrew-cask.sh`、`README.en.md`、`.github/workflows/homebrew-tap.yml` 与 `.github/workflows/windows-install.yml` 纳入 `Detect changed scopes` 免编译白名单；新增 `src/ciWorkflows.test.ts` 直接提取执行 `ci.yml` 的分支规则，反向验证打包辅助路径 `app_changed=false` 而 `README.md`、`scripts/install-macos.sh`、`src-tauri/*` 仍触发 `app_changed=true`。
- [x] P2 升级 GitHub Actions 官方步骤版本，清零 Node 20 弃用告警（`01bcaf2`，PR `#50` 运行 `44334307233` 6 项任务 warning 告警数 0）
  - 已将全部工作流（`ci.yml`、`release.yml`、`site.yml`、`nightly-databases.yml`、`windows-install.yml`）中的 `actions/checkout` 升至 `@v7`、`actions/cache` 升至 `@v6`、`actions/upload-artifact` 升至 `@v7`、`actions/download-artifact` 升至 `@v8`、`actions/upload-pages-artifact` 与 `actions/deploy-pages` 升至 `@v5`（全部 `using: node24`），并核实 `ubuntu-latest` 已平滑运行在 Ubuntu 26.04.1 LTS（`release.yml` Linux 发版包继续钉死 `ubuntu-22.04` 保 glibc 兼容）；`src/ciWorkflows.test.ts` 增加最低主版本门禁。
- [x] P3 发版公开后自动同步 `dataomni-rs/homebrew-tap`（`5b701e5`，`macos-latest` 运行 `44336357193` 56 秒实测通过）
  - 已新增 `.github/workflows/homebrew-tap.yml`（监听 `release: [published]` 排除 `draft` / `prerelease`，并支持 `workflow_dispatch` 指定版本），在 `macos-latest` 上调用 `scripts/homebrew-cask.sh` 复核服务端 SHA-256、`xcrun stapler validate`、`spctl` 公证票据与 `brew style`；配置 `HOMEBREW_TAP_TOKEN` 时幂等更新 `dataomni-rs/homebrew-tap` 的 `Casks/dataomni.rb`，未配置时输出 `::notice::` 正常结束；同步更新 `packaging/homebrew/README.md`。
- [x] P4 跟进构建期 glob 依赖安全补丁（收口 `QS2 / QS3`）（`1f1273a`，`bun run audit:frontend` 342 包 0 漏洞、`eslint` + `site/assets` + `tsc` 全绿）
  - 2026-11-22 核查：`picomatch`（`GHSA-fc5q-39xc-vjpf`）已清零，`@typescript-eslint/typescript-estree@8.73.0` 已将 `minimatch` 升至 `^11.0.1`（修复 `GHSA-g3hv-75wg-m249`）。已升级 `typescript-eslint` 至 `^8.73.0` 并摘除 `package.json` `audit:frontend` 中的全部临时 `--ignore`，无忽略全绿通过。

### 第二阶段（V）：跨平台打包版实机闭环与 Nightly 真库稳态

- [ ] V1 Windows 11 与 Linux 打包版实机闭环验收（承接 `v1.2` `V1`；实机验收步骤与一键脚本见 [`docs/packaged-verification-checklist.md`](docs/packaged-verification-checklist.md)，平台专项清单见 [`docs/windows-checklist.md`](docs/windows-checklist.md) 与 [`docs/linux-checklist.md`](docs/linux-checklist.md)）
  - 在 Linux（WebKitGTK 桌面容器，`.deb` / `.rpm`）与 Windows 11（WebView2，`.msi` / `-setup.exe`）打包产物上逐项实测：
    1. SQLite 经后端 `sqlx_pool` 打开、对象树与结构页读取、编辑预览提交、多连接独立关闭、不存在路径不误建空文件；
    2. 开启严格 CSP 后，SQL 编辑器、ER 图 PNG 导出、MongoDB / Redis / Neo4j / Elasticsearch 四大工作区及更新检查正常，`dataomni.log` 零 CSP 报错；
    3. 打包二进制执行 `dataomni mcp` 经 stdio 跑通只读查询、写语句 `refused` 与 `PROD` 连接 `not_found`。
- [-] V2 持续真库回归（Nightly Smoke）四周稳态收口（承接 `v1.2` `V3` / `QT3`）
  - 跟踪 `.github/workflows/nightly-databases.yml` 连续四周定时运行记录；按服务端真实能力裁剪兼容库上的不支持类型夹具（如 CockroachDB / openGauss 的 `INT[][]`、`XML`），确保「绿 = 正常，红 = 真实退化」。
  - 定时回归跟踪（2026-12-29 审计）：MongoDB / Redis / Neo4j / Elasticsearch / ClickHouse 连续 6 周零假红；`2026-11-23`（`45165999809`）6/6 全绿后，`11-30 / 12-07 / 12-14 / 12-21` 四次定时仅 SQL Server 命中同一条真实退化（`H11/B6` `56ba814` 复用带 `LOCK_TIMEOUT 5000` 空闲连接），经 `ed5c187` 修复后 `12-22` 含 Oracle 23ai 手动全量（`51003004853`）7/7 与 `12-28` 定时（`52277473747`）6/6 全绿；待修复后再连续 3 周周一全绿（`2027-01-04`、`01-11`、`01-18`）满四周即收口 `[x]`。
  - 兼容库夹具收口（`EG7` `1081270` + `db0e26d`）：TiDB / OceanBase 已在 `EG7` 收口；`db0e26d` 放宽 `active_sessions.rs` PostgreSQL/openGauss 会话 PID 至正 `i64`（修复 openGauss 64 位线程 PID 终止失败）并按服务端真实能力裁剪 `postgres_exported_inserts_carry_every_value_back`（PG 27 列、openGauss PG/A 双模式 26 列、CockroachDB v25.2 20 列并反向钉住 `INT[][]`/`XML`）及收口 CockroachDB 临时表、`INT4` 绑定参数、`pg_stat_activity` 空桩与空闲事务超时夹具；已在 `cu` 真库复测 PostgreSQL 16.15（43/43）、openGauss-lite 5.0.3 PG 模式（43/43；A 模式定向复测全绿）与 CockroachDB v25.2.0（43/43），默认/`--no-default-features` 双特性 `clippy -D warnings` 及单测（547 / 529）全绿。

### 第三阶段（U）：应用内签名平滑更新与全渠道分发合规

- [x] U1 应用内签名校验平滑更新（承接 `v1.2` `E3` / `roadmap-1.0` `R3`，前置签名公证已解锁）（`f9678bf`、`edf7e96`）
  - [x] 设计说明与安装渠道识别引导（`f9678bf`）：已撰写 [`rfcs/auto-update.md`](rfcs/auto-update.md)，落地后端 `install_channel`（区分 `homebrew`、`systemPackage`、`standalone`，排除源码开发构建误判）与前端 `UpdateNotice` Homebrew Cask 一键复制 `brew upgrade --cask dataomni`，`UpdateNotice.test.tsx` 先红后绿。
  - [x] 独立安装包 `tauri-plugin-updater` 签名替换（`edf7e96`、`v1.2.2` 运行 `44445610282`）：已接入生产 Minisign Ed25519 公钥（`52232E86440485D4`）与 `latest.json` HTTPS 端点，落地后端受控三命令（`check_app_update` / `download_app_update` / `install_app_update`，拦截包管理器与开发构建自覆盖）、`UpdateNotice` 三步显式确认与 `App` 事务/任务/快照退出守卫，以及 `scripts/build-latest-json.py` 与 `release.yml` 公证解包门禁；`v1.2.2` 正式版全套 10 项签名产物、`latest.json` 5 个平台目标 Key ID 验签、Windows `1.2.1 → 1.2.2` 覆盖升级及 `dataomni-rs/homebrew-tap`（`a44970b`）全部验收通过。
- [x] U2 官网双语隐私与安全合规声明页（`/privacy/` 与 `/zh/privacy/`，独立官网 PR `#51` / `1642fc0` 已上线）
  - 已在 `site/` 新增中英双语隐私政策与数据安全声明页（零遥测、无云账号、凭据只进系统钥匙串、三类出网请求完整披露、只读 Agent `PROD` 物理不可见、`--no-default-features` 编译剔除），补齐页脚、侧边栏与 `sitemap.xml` 并修复窄屏 `.docs-sidebar` 横向溢出；`site:check`、桌面深浅色与真实 375px 视口（`scrollWidth=375`）及线上 `https://dataomni.dev/privacy/`、`https://dataomni.dev/zh/privacy/`（HTTP 200）全部核验通过。
- [-] U3 在途外部渠道收口、官网 SEO/GEO 与生态目录推广
  - [x] `HOMEBREW_TAP_TOKEN` 跨仓自动同步闭环：`v1.2.2`（运行 `44457288934`）因 Tap 已是最新提前退出未触达 `git push`；`v1.3.0` / `v1.3.1` 首次 `release: published` 推送因令牌权限触发 `403` 后，已更新为具备 `dataomni-rs/homebrew-tap` `Contents: Read and write` 的 Fine-grained PAT 并经 `workflow_dispatch`（运行 `45015753561`）实测真推 `v1.3.1` 成功（`dataomni-rs/homebrew-tap@d3d9e75`）；`v1.4.2`（2026-12-28）公开后由 `release: published` 自动触发 `homebrew-tap.yml`（运行 `52248372793`）实测真推 `dataomni-rs/homebrew-tap@91a5fdc` 成功，闭环验收通过。
  - [ ] WinGet（已提首单 PR：`microsoft/winget-pkgs#481999`，2026-12-31 先于 `yuxuetr/winget-pkgs@d8a1224` 响应 `@denelon` 复审升至 `1.28.0` 并补 `PrivacyUrl`，复跑通过格式/URL/策略检查但曝出干净 Win11 沙盒缺 `MSVCP140.dll` 导致 `Validation-Executable-Error` / `0xC0000135`；已于 `yuxuetr/winget-pkgs@9196d3b` 补齐 `Dependencies.PackageDependencies: Microsoft.VCRedist.2015+.x64` 并回复根因等待复检合入）：首单未合入前不重复开第二单；合入后运行已同步 `1.28.0` + `VCRedist` 的 `scripts/winget-manifest.sh` 提交最新稳定版（`1.4.3+`，`src-tauri/tauri.conf.json` 的 `bundle.publisher` 已随 `v1.4.3` 对齐为 `DataOmni`），并分别在 `README.md` / `README.en.md` 与 `site/`（独立 PR）补上 `winget install DataOmni.DataOmni`。
  - [x] Windows 独立安装包去 `MSVCP140.dll` 启动依赖与 PE 导入表门禁（`v1.4.3+`，PR `#118` / `24d394b` 与 PR `#119`）：在根目录 `.cargo/config.toml` 为 `x86_64-pc-windows-msvc` 启用 `-C target-feature=+crt-static`，新增零依赖纯 PowerShell PE32/PE32+ 导入表审计脚本 `scripts/check-windows-pe-imports.ps1`（含 `-SelfTest` 1 绿 + 3 红反向验证，覆盖标准导入表与延迟加载导入表）并接入 `ci.yml` `windows-paths` 与 `scripts/windows-install-smoke.ps1`，同时在 `error.backend.oracleClientLoadFailed` 补齐 Windows 缺少 `Microsoft Visual C++ 2015–2022 Redistributable (x64)` 引导提示；顺带经 `release.yml` 拦住并修复 `4b87cb4` 遗留的 `build.rs` `CARGO_PRIMARY_PACKAGE` 失效守卫（改以显式 `library-only` 特征 + `main.rs` 编译拦截 + ACL 生成单测）。实测验收：`ci.yml`（运行 `52960442381`、`52976215819`）与 `release.yml`（运行 `52976242444`，三端打包 + macOS 签名公证 + `windows-install` `164049144702`）全绿，正式版 `dataomni.exe` 0 条 `LNK*` 告警、仅导入 33 个 Windows 10/11 系统内置 DLL（22 个 Win32/COM/NT + 11 个系统内置 UCRT API Set，`MSVCP140*` / `VCRUNTIME140*` 均为 0），MSI（`75,468,800` B，较 `v1.4.2` +276 KB）与 NSIS（`51,867,670` B，+187 KB）均实测正常写入 `DataOmni 1.4.2 启动` 日志并干净卸载。
  - [ ] 上游 `Homebrew/homebrew-cask`：待 `dataomni.dev` 域名注册满 30 天且主仓星标达标（他人提 ≥75 / 维护者自提 ≥225）后，将 `packaging/homebrew/Casks/dataomni.rb` 原样提交至官方核心库。
  - [ ] Windows 代码签名评估：结合 Windows 用户反馈评估接入 Azure Trusted Signing 云端签名消除 SmartScreen 首次运行提示。
  - [ ] 生态目录按准入门槛分批投稿（规范与合规文案已归档 `packaging/directories/README.md`，`d907c08` 已补齐根目录 `glama.json`、CI 免编译豁免与 `v1.3.0` 13 项 MCP 工具元数据）：
    - [x] `Glama.ai`（`https://glama.ai/mcp/servers/dataomni-rs/DataOmni`）：2026-12-29 审核通过、维护者认领并发布 `0.1.0`（`debian:trixie-slim` + `DataOmni_1.4.2_amd64.deb` + `mcp-proxy -- /usr/bin/dataomni mcp`），13 项只读工具全部通过自动化检测并获评 `A` License / `A` Quality / `B` Maintenance；2027-01-01 升级发布 `0.1.1`（`DataOmni_1.4.3_amd64.deb` + SHA-256 校验）；已在 `README.md` 与 `README.en.md` 补齐 Glama 专节、官方卡片/评分徽章与 MCP Inspector 反链。
    - [-] 零星标外部目录进行中：`chrysler-stone/awesome-tauri-apps#170`（`OPEN`）、`punkpeye/awesome-mcp-servers#25418`（`OPEN`，已附 Glama 评分徽章与双语 README 反链）；官方 MCP Registry（`registry.modelcontextprotocol.io`）/ Smithery 留待后续 `.mcpb` 评估；
    - [ ] 星标门禁渠道：待主仓 `> 50 stars` 后按 `[dataomni-rs/DataOmni]` 规范提交 `rust-unofficial/awesome-rust`。

### 第四阶段（M）：可选驱动解耦、国产库扩展与商店沙盒变体（按条件触发）

- [x] M1 数据库驱动按 Cargo feature 解耦（承接 `B4`）（`0f64974`）
  - 已将 `oracle`（ODPI-C 动态库驱动）拆为默认开启的 Cargo feature（`default = ["ai", "oracle"]`），关闭时不编译链接 `oracle` crate 且不注入 Linux `instantclient` `DT_RPATH`；`DatabaseType` 枚举保持完整以无损读写跨版本 `connections.json`，未编入时以零尺寸空枚举封闭池类型并在 `resolve_for_connection` 与 CLI/MCP 返回 `DATAOMNI_UNSUPPORTED_DATABASE`；新增 `compiled_drivers` 供 `ConnectionForm` 动态隐藏未编译驱动（编辑旧配置保留只读显示），CI 新增 `--no-default-features` 单测门禁（默认 455 条、无默认特性 443 条、前端 193 文件 2331 条全绿）。
- [x] M2 国产与更多数据库按安装包接入（承接 `E4` / `B1b`）
  - [x] KingbaseES（人大金仓）：已随 `DC6`（PR `#69`）完成 V9（`V009R001C`，PG 模式）全量 42/42 真库冒烟、系统 schema 过滤、连接表单快捷入口与文档更新。
  - [x] 达梦（DM8）：已随 `DC5`（PR `#71` / `87ab19a`）经可选 `odbc` Cargo feature + BYO 官方驱动路线落地，纳入 `M1` `compiled_drivers` 动态收窄、零闭源库随包分发。
- [x] M3 Mac App Store（MAS）沙盒构建变体（可选上架渠道，前置 `U2` + `M1`，详见 [`rfcs/mac-app-store.md`](rfcs/mac-app-store.md)）
  - [x] M3-0 真机 macOS App Sandbox 前置实验（E1–E5，macOS 27.3 / Build 26C62）与 [`rfcs/mac-app-store.md`](rfcs/mac-app-store.md) 定稿（2026-12-30）：实证 `network.server` 为本机 `127.0.0.1` 转发必需（仅 `network.client` 报 `EPERM`）；原生 `Security.framework` 钥匙串 CRUD 全通、Homebrew CLI 不可见；单文件 Bookmark 在 `sqlx` 默认 `PRAGMA journal_mode=WAL` 下报 `(14)` 且预存 WAL 库连只读都报 `(23)`，拍板「私钥/证书用单文件 Bookmark、SQLite/DuckDB 用父目录 Bookmark」；并排查出单文件 `save()` 目标下 5 处同目录 `.part` 原子写盘必报 `EPERM`（`parent.exists()` 正常、容器 `tmp/` 可写）。
  - [x] M3-1 `mas` Cargo feature、`Entitlements.mas.plist`、`Info.plist`（`ITSAppUsesNonExemptEncryption = false`）、`tauri.mas.conf.json`、`InstallChannel::MacAppStore` 与更新静音 + `scripts/build-mas.sh`（`2ecb88b`，`plutil -lint`、`bash -n`、前端 19/19 + `tsc`/`eslint`、Rust 默认/`mas` `app_commands` 13/13 与 `cargo clippy --no-default-features --features ai,mas --all-targets -- -D warnings` 全绿）
  - [x] M3-2 基于既有 `objc2-foundation 0.3.2` 的双层 Security-Scoped Bookmarks 持久化与目录授权闭环（`services/sandbox_bookmarks.rs` + `DATAOMNI_SANDBOX_ACCESS_REQUIRED` 一键重授权）（`8f8a890`，`Cargo.lock` 零新增 crate，默认/`mas` 双特性单测 5/5 + `clippy -D warnings` 及前端 6 文件 40/40 + `tsc`/`eslint`/`catalog`/`dialogUsage` 全绿）
  - [x] M3-3 沙盒写盘与备份兼容（5 处用户保存目标 `.part` 沙盒适配、DuckDB 选父目录备份、MAS 屏蔽外部 CLI 备份并返回 `DATAOMNI_BACKUP_SANDBOX_UNAVAILABLE`）（`cf858c2`，默认/`mas` 双特性 `sandbox_write` 3/3 + `backup` 18/18 + `export_writer` 13/13 + Parquet 往返 + `clippy -D warnings` 及前端 31/31 + `backendError` 14/14 + `tsc`/`eslint` 全绿）
  - [x] M3-4 容器化 SSH `known_hosts`（`<app_config_dir>/known_hosts`）与受控一键指纹校验写入 + 导入已有 `known_hosts`（`512d4fe`，默认/`mas` 双特性 `ssh_tunnel` 12/12 含指纹不一致/MITM 覆盖/换行注入反向门 + `clippy -D warnings` 及前端 47/47 + `tsc`/`eslint` 全绿）
  - [x] M3-5 沙盒边界收敛（MAS 去 `/usr/bin/security` 回退、设置页与表单隐藏沙盒不可用的外部 CLI/MCP 入口并清晰说明、`diagnostics` 附渠道）（`78d849a`，`connection_service` 43/43 + 默认/`mas` `clippy -D warnings` 及前端 4 文件 35/35 + `tsc`/`eslint` 全绿）
  - [x] M3-6 内置一键示例 SQLite 数据库（社区版 + MAS 共享，满足 App Review 2.1 无外部服务器完整体验）（`23170bb`，`services/demo_database.rs` 幂等生成 4 表/外键/索引/视图 `<120 KB` 示例库，默认/`mas` 单测 2/2 + `clippy -D warnings` 及前端 `WelcomeScreen`/`backendError`/`catalog`/`dialogUsage` 39/39 + `tsc`/`eslint` 全绿）
    - 联合验收（`0b63d39`）：将 `tauri-plugin-updater` 拆为默认开启的可选 `updater` feature，彻底消除 MAS 二进制对 `OSAKit.framework` 的间接链接；全量门禁全绿（前端 `eslint`/`tsc` + 228 文件 2,573 条、Rust 默认 583 / 无默认特性 564 / MAS 573 条 + 三组合 `clippy -D warnings` + `dataomni-enterprise` `cargo check` 通过）；`scripts/build-mas.sh` 产出 112 MB 真 `app-sandbox` 签名 `DataOmni.app`（`codesign --verify --deep --strict`、5 项最小权限、无 `instantclient` / `disable-library-validation` / `OSAKit` / 非系统动态库），经 `open -n` 在 `~/Library/Containers/com.dataomni.app/Data` 实机零报错启动，并完成 MAS 中英/深浅色 UI 渲染核验。
  - [x] M3-7 外部上架证书、描述文件与正式 `.pkg` Apple ITMS 校验闭环（2027-01-01）：已在 Apple Developer（Team `PGX36YNATP`）完成 Explicit App ID `com.dataomni.app`、`Apple Distribution` 与 `3rd Party Mac Developer Installer` 证书及 `Mac App Store Connect` 描述文件配置，并在 App Store Connect 创建 `DataOmni`（`com.dataomni.app`）macOS 应用条目；补齐 `scripts/build-mas.sh --pkg` 自动校验描述文件并合并 `com.apple.application-identifier` / `com.apple.developer.team-identifier` 进临时 entitlements（含非法证书前缀反向门且保持本地非 `--pkg` 试跑不变），实测产出 `DataOmni_1.4.3_mas.pkg`（37 MB），通过 `codesign --verify --deep --strict`、`pkgutil --check-signature` 与 Apple `xcrun altool --validate-app`（`VERIFY SUCCEEDED with no errors`）；后续决定正式公开上架时于 App Store Connect 补齐商店截图/文案与地区合规（含中国大陆 AIGC/安全评估合规开关）并上传 `.pkg` 提审即可

---

## v1.3.0 夯实根基路线：数据分析与可视化、CLI/MCP 与应用内 AI 可用性增强（2026-11-20 定）

聚焦 DataOmni 单机个人版核心底座，暂不混入企业/团队功能。原交付闭环核心项已提前随 `v1.2.2` 发布，本阶段（**DA → CM → AI**）连同上方 **V1（Win11 / Linux 跨平台实机验收）** 作为正式的 **`v1.3.0`** 发版目标；三块互相复用、零重复造轮子，动手前先跑完对应 RFC 里的验证实验。

### 第一阶段（DA）：内置 DuckDB 统一结果集分析与可视化（[`rfcs/duckdb-analytics.md`](rfcs/duckdb-analytics.md)）

- [x] DA0 内存 DuckDB 装载、嵌套 JSON 投影、沙盒逃逸与取消实验（E1–E5）（`b54da35`，5 条集成实验全通含 E3 反向验证）
  - 实测结果与拍板结论已写回 [`rfcs/duckdb-analytics.md`](rfcs/duckdb-analytics.md) §3：10 万行 × 20 列 debug 构建装载 `1.5s` / 画像 `2.59s` / DuckDB 内存 `54.5 MiB`（拍板上限 `100,000` 行 + `512MB`）；5,000 条异构 JSON 纯内存扫键 + `Appender` `120ms`（快 `read_json_auto` 4 倍，零临时文件且精确区分缺键与 `null`）；本地文件模式须先物化建表再锁死 `enable_external_access = false` + `lock_configuration = true`（`VIEW` 锁后查询会被拒）；`interrupt()` `0ms` 中止 4 亿组合自连接并可立即复用连接；`BIGINT`/`HUGEINT`/`DECIMAL(38,s)`/`BLOB` 精度映射与溢出退 `VARCHAR` 验证通过。
- [x] DA1 内存 DuckDB 分析沙盒（`services/local_analytics.rs`）与列级数据画像（Data Profiling）（`1a9f2b9`，`cargo test --lib` 464 条含 6 条沙盒/精度/取消/NoSQL 漂移门、`clippy` 默认与 `--no-default-features` 零告警、前端 `eslint` + `tsc` + 195 文件 2344 条全绿）
  - 落地无 `AppHandle` 依赖的 `LocalAnalyticsRegistry`（10 万行上限、512MB 内存上限、8 会话 LRU 淘汰、装载后立即 `enable_external_access=false` + `lock_configuration=true` 反向验证、支持 `interrupt()` 取消恢复与卸载销毁）；实现 SQL 结果集与 MongoDB/ES 异构 JSON 文档（零临时文件、精确 `presentRatio`/`explicitNullCount`）统一列画像，新增 `DataProfileDialog` 并按需接入 SQL 查询结果、表浏览、MongoDB 集合页与 Elasticsearch 控制台。
- [x] DA2 结果集二次 SQL / 透视、Parquet 导出与本地文件即席探索（`69504ef`，`cargo test --lib` 466 条含二次查询/PIVOT/Parquet 往返/本地文件锁沙盒门、`clippy` 默认与 `--no-default-features` 零告警、前端 `eslint` + `tsc` + 197 文件 2349 条全绿）
  - 在 `services/local_analytics.rs` 新增 `open_local_file_session`（物化 `.parquet`/`.csv`/`.tsv`/`.json`/`.ndjson` 后立即锁死 `enable_external_access = false` + `lock_configuration = true`）、`query_session`（`read_only_gate` + 沙盒锁双层防线，复用 `duckdb::decode`）与 `export_parquet_from_session`（沙盒内跑只读 SQL 取数、独立瞬态连接原子写盘）；落地 `LocalAnalyticsDialog`（`GROUP BY` / `PIVOT` / 重复空值快捷模板、列画像点击即过滤、图表、CSV/JSON/Parquet 导出）与侧边栏「打开本地数据文件」免连接探索入口。
- [x] DA3 原生 SVG 图表扩展、DuckDB 聚合破 200 行上限与 SVG/PNG 导出（`b31e453`，`eslint` + `tsc` + 198 文件 2356 条全绿，含 `resultChart.test.ts` 33 条与 `ResultChartDialog.test.tsx`）
  - 在纯函数 `src/utils/resultChart.ts` 扩展 `stacked-bar`、`area`、`scatter`（2,000 点上限显式提示）、`heatmap`（24×24 交叉热力图）及 Markdown 摘要，坚持不做双 Y 轴、零重型图库依赖；超 200 行时在 `ResultChartDialog` 内提供显式内存 DuckDB 聚合（`SUM/AVG/COUNT/MAX/MIN` + Top 10/20/50，标题栏标明口径并在聚合完成后立即销毁临时会话）；复用 `src/utils/svgExport.ts` 导出带主题背景色的 SVG 与 2× PNG。

### 第二阶段（CM）：CLI 与 MCP 可用性增强（[`rfcs/cli-mcp-usability.md`](rfcs/cli-mcp-usability.md)）

严守既有只读、`PROD` 物理不可见与 `<id>#agent` 凭证校验红线；MCP 严禁暴露任意本机文件读写路径。

- [x] CM1 GUI 内 MCP / CLI 一键接入引导与只读审计日志查看器（`9610f20`，`cargo test --lib` 470 条含 4 条审计日志解析与 PATH 探测单测、`clippy` 默认与 `--no-default-features` 零告警、前端 `eslint` + `tsc` + 200 文件 2361 条全绿）
  - 后端新增 `agent_cli_info()`（返回真实可执行路径、PATH 可见性、已开放非生产连接数、审计日志路径与内置 `guide.md`，零口令返回）与 `read_agent_audit_log(limit?)`（只读倒序解析 `dataomni-cli.log` 及其 `.1` 轮转文件，含双引号/转义/Unicode 连接名与截断行容错）；前端落地 `agentConfigSnippets` 纯函数、`AgentCliSection` 设置小节（Claude Code 一键命令、Claude Desktop / Cursor `mcpServers` JSON、复制/导出 `SKILL.md` 及按结果与关键字筛选的不可篡改审计视图）以及连接表单「开放只读访问」下方的直达入口。
- [x] CM2 CLI / MCP 接入内置 DuckDB 能力（`export --format parquet` 与 `profile` 画像）（`10b7e39`，`cargo test --lib cli::` 57 条全通含 Parquet 导出/画像往返与 MCP `file` 参数隔离反向门、`clippy` 默认与 `--no-default-features` 零告警）
  - 直接复用 `services/local_analytics.rs`：CLI 新增 `export --format parquet`（沿用只读事务与绝不覆盖已有文件规则）及 `profile <conn> "<sql>" [--limit N]`（默认 10,000 行、最高 100,000 行，写审计日志且不记 SQL 原文）与 `profile --file <path>`（仅 CLI 可用，不碰连接）；MCP 新增只读 `profile` 工具，schema 显式关闭 `additionalProperties` 且无 `file` 参数，反向验证传 `file` 或偷渡 `--file` 均报 `usage`。
- [x] CM3 `cli query --param` 参数化查询与 `cli diff` 只读结构差异报告（`7d1e38f`，`cargo test --lib -- named_parameters cli::` 63 条全通 + 前端 `queryParameters.test.ts` 16 条含共用语料双测、`clippy` 默认与 `--no-default-features` 零告警）
  - 将 `:name` 扫描与各方言占位符改写沉淀至 `services/named_parameters.rs` 并新增共用语料 `fixtures/bind-parameters-conformance.json` 钉住前后端一致；`cli query` 新增 `--param` / `--param-null` / `--params-json`、MCP `query` 新增 `params`（单测验证参数哨兵值绝不落盘 `dataomni-cli.log`，并顺带修复 `duckdb-rs` 读取 `SQLNULL` 绑定列时的内部 panic）；新增 `cli/diff.rs`、`cli diff <src> <dst> [--format json|markdown]` 与 MCP `diff`（双边均经 Agent 权限与 `<id>#agent` 校验，任一侧为 `PROD` 或未开放统一返回相同 `not_found` 文案，只出差异报告绝不执行 DDL）。
- [x] CM4 连接级本地业务语义备注（Glossary）注入 `dictionary` / MCP（`a1d8aaa`，`cargo test --lib` 481 条全通含 `connection_semantics` 与 `dictionary` 无侵入逐字节兼容门、`clippy` 默认与 `--no-default-features` 零告警、前端 200 文件 2362 条全绿）
  - 新增 `services/connection_semantics.rs`，按连接存储独立侧文件 `semantics/<id>.md`（上限 32 KB、防路径穿越、删连接同步清理、不碰 `connections.json` 与 `<id>#agent` 指纹，超限读取按 UTF-8 字符边界显式截断）；连接表单新增 Markdown 语义备注编辑框；无备注时 `dictionary` 逐字节兼容 `fixtures/dictionary-conformance.json`，有备注时自动附入 `## Business Semantics & Notes`，单表 `cli/MCP schema` 按 `### <table>` 小节按需返回 `"semantics"` 字段。

### 第三阶段（AI）：应用内克制型 AI 可用性增强（[`rfcs/ai-sql-assist.md`](rfcs/ai-sql-assist.md)）

整块继续留在 Cargo feature `ai` 后；零数据行外发、发包原文全程可展开查看、绝不自动执行任何 SQL。

- [x] AI0 既有缺陷修补与 AI 配置底座完善（`345b75e`，Rust `ai_commands` + `services::ai` 10 条全通含 500ms 内取消门、`clippy` 默认与 `--no-default-features` 零告警、前端 `eslint` + `tsc` + `aiSettings.test.ts` 7 条全绿）
  - [x] 修补 `src/utils/aiSettings.ts` `isAiKeyMissing` 误查 `DATAOMNI_CREDENTIAL_MISSING` 缺陷，对齐后端 `DATAOMNI_AI_KEY_MISSING` 并补回归单测；
  - [x] 新增 `ai_cancel(requestId)` 中止正在进行的模型请求、设置页「测试连接」按钮、本地无 Key 端点（Ollama / `127.0.0.1` / `::1`，自动绕过系统代理）免拦截支持，以及多预设（`#ai` / `#ai:local`）与「`STAGING`/`PROD` 仅允许本地模型」环境路由守卫（无损兼容旧版 `dataomni.ai-settings`）。
- [x] AI1 SQL 编辑器三把「手术刀」（`084cd6a`，`eslint` + `tsc` + 202 文件 2372 条全绿，含 `aiSqlAssist.test.ts` 与 `AiSqlAssistDialog.test.tsx`）
  - 落地纯函数 `src/utils/aiSqlAssist.ts`（类型层拒绝任何表数据行入参；E1–E3 预算与解析门：选表上限 15 张、`PROD` 默认 0 张、报错诊断只抽涉及表列、EXPLAIN 原文截断至 16 KB，容忍裸 JSON / 代码块 / `fixedSql: null`）与 `AiSqlAssistDialog`，在 SQL 编辑器工具栏（NL→SQL / 选中改写，自动融合 `CM4` 连接级语义备注）、`QueryErrorPanel`（报错一键诊断修复）与 `QueryPlanDialog`（EXPLAIN 瓶颈与候选索引解读）三处克制接入，全程支持展开查看 `[system]/[user]` 原文、中途取消、敏感环境守卫拦截，且绝不自动执行 SQL。
- [x] AI2 数据字典 AI 业务语义注释草拟（与 `CM4` 闭环）（`ce2c08c`，`eslint` + `tsc` + 204 文件 2376 条、Rust `cargo test --lib` 485 条与 `--no-default-features` 469 条、`clippy` 双构建全绿）
  - 落地纯函数 `src/utils/aiSemanticsDraft.ts`（每批最多 20 张表、零数据行外发、固定输出 `<!-- AI-inferred: review before trusting -->` / `[AI 推测]` 与 `### <table>` 分节）与 `AiSemanticsDraftDialog`，接入 ER 图工具栏（未编入 `ai` feature 或未启用时隐藏）；用户审阅修改后写入 `CM4` 的 `semantics/<id>.md`，反哺人读数据字典、编辑器 AI 助手与 CLI / MCP 外部 Agent。

---

## v1.3.0 多数据模型深度分析与引擎原生诊断（[`rfcs/multi-engine-analytics.md`](rfcs/multi-engine-analytics.md)，2026-11-20 立项，已并入 `v1.3.0` 发版）

原则：不同数据引擎各自下推「引擎原生诊断」（受限、可取消、无权限局部降级），再与既有本地 DuckDB 沙盒及 `ResultChartDialog` 原生 SVG 复用闭环；严禁对线上库做无界全表/全键扫描，不做重型拖拽 BI 仪表盘。

### 前置实验（AN0）

- [x] AN0 多引擎分析边界与安全门实验（E1–E5，5 条集成实验全通含 E2 ACL 降级与 E5 沙盒逃逸反向门，实测数据已写回 [`rfcs/multi-engine-analytics.md`](rfcs/multi-engine-analytics.md) §3）
  - E1：200k 行 `WHERE ... LIMIT 5000`（无排序 `14.42ms`）vs `ORDER BY random()`（全扫 `Top N` `77.12ms`），拍板 7 方言无排序限流抽样；
  - E2：踩出真实陷阱——`redis-rs` pipeline 任一命令报 `NOPERM` 会丢弃整批 `TYPE`/`PTTL`，拍板首键独立探测 1 次 `MEMORY USAGE`（10k Key 允许 `225.75ms` / 禁止仅 1 次探测即降级 `153.70ms`）；
  - E3：5,000 条 12 层嵌套 + 1,200 动态键 BSON 纯内存展平 `87.46ms`，严控 `max_depth=8` / `max_paths=300`（截断 `8,656` 路径）；
  - E4：mock HTTP（`.no_proxy()`）验证 1,053 字段 Mapping 膨胀预警、`size: 0` 聚合与 `_cat/indices` `403` 独立降级；
  - E5：瞬态读连接物化 + `Appender` 向已锁沙盒附加 10k CSV（`202.26ms`）并跑 `LEFT JOIN`/`EXCEPT`（`55.88ms`），4 类逃逸全拒且反向门证实未锁连接可 `read_text`。

### 阶段 1（P0）：结构化数据深度分析升级

- [x] AN1 关系库表级抽样画像与按列语义智能视图（`local_analytics::tests` 10 条全通 + 前端 `tableSampleQuery`/`analyticsProfile`/`DataProfileDialog`/`TableDataViewer`/`catalog`/`shortcuts` 85 条全绿 + `tsc`/`eslint`/`cargo fmt` 通过）
  - 新增 `src/utils/tableSampleQuery.ts`（7 类关系方言无排序限流抽样 SQL，严禁 `ORDER BY RAND()`）与 `runCancellableSampleQuery`（接入既有 `cancel_query` 驱动级取消）；`TableDataViewer` 与 `DataProfileDialog` 支持「当前页 / 表抽样（1,000 / 5,000 / 20,000 行，继承当前过滤条件、明确标注样本口径）」切换；
  - 后端 `local_analytics.rs` 为 `DATE`/`TIMESTAMP` 列补充自适应粒度 `timeBins`（12 桶时间分布）；`DataProfileDialog` 按列语义分流：默认折叠唯一/高基数 ID 列无意义 Top-5、渲染时间列内联 SVG Sparkline、数值列提供负值/`> P95` 离群值一键下钻，支持原库方言 `WHERE` 复制与直接「回表筛选」。
- [x] AN2 DuckDB 工作台多表联动对账（结果集 × 本地文件 / 跨查询结果）（`local_analytics::tests` 11 条全通含 `attach_result_and_local_file_support_reconciliation_while_keeping_sandbox_locked` 沙盒逃逸反向门 + 前端 `analyticsQuery`/`LocalAnalyticsDialog`/`catalog` 27 条全绿 + `tsc`/`eslint`/`cargo fmt` 通过）
  - `services/local_analytics.rs`、`commands/analytics_commands.rs` 与 `lib.rs` 新增 `analytics_attach_result` / `analytics_attach_file`（本地文件经独立瞬态只读连接物化再 `Appender` 写入已锁沙盒，用户 SQL 连接全程不解锁，单会话上限 4 张表且严格校验合法表名）；
  - `LocalAnalyticsDialog` 与 `src/utils/analyticsQuery.ts` 支持附加本地 CSV/Parquet/TSV/JSON 或当前工作区另一查询结果，CodeMirror 补全自动纳入所有附加表列名，并内置同名键推断的 `LEFT JOIN 对账` 与 `EXCEPT 找差异` 快捷模板。

### 阶段 2（P1）：Redis 与 MongoDB 引擎专属分析

- [x] AN3 Redis 非阻塞 Keyspace 内存、TTL 与 BigKey 体检（Rust `services::redis::tests` 16 条全通含 mock RESP2 `MEMORY USAGE` ACL 降级与取消门 + 前端 `redisAnalytics`/`RedisKeyspaceAnalyticsDialog`/`RedisKeyBrowser`/`catalog` 32 条全绿 + `tsc`/`eslint`/`cargo fmt` 通过）
  - `services/redis.rs`、`commands/redis_commands.rs` 与 `lib.rs` 新增 `redis_analyze_keyspace` / `redis_cancel_analysis` 与 `RedisAnalysisState` 协作取消登记表（复用 `SCAN` 单机/Cluster 游标，严禁 `KEYS *`；遵循 `AN0-E2` 首键单次探测 `MEMORY USAGE`，ACL 禁用时平滑降级为元素数/长度估算，受 15s 与 20,000 键双上限保护）；
  - 落地纯函数 `src/utils/redisAnalytics.ts`、`RedisKeyspaceAnalyticsDialog` 与 `RedisKeyBrowser` 入口：可配分隔符（`:` / `/` / `.`）前缀树内存占比、TTL 5 档健康度分布与点击下钻、BigKey Top 50 点击直达 Key 详情，并为 Hash/ZSet 单键值提供一键桥接至 DuckDB 二次分析。
- [x] AN4 MongoDB `$sample` 递归嵌套 Schema 漂移与索引体检（Rust `services::mongodb::tests` 12 条全通含 12 层嵌套+动态键截断与类型漂移单测 + 前端 `mongoAnalytics`/`MongoSchemaAnalyticsDialog`/`catalog` 24 条全绿 + `tsc`/`eslint`/`cargo fmt` 通过）
  - `services/mongodb.rs`、`commands/mongodb_commands.rs` 与 `lib.rs` 新增 `mongodb_analyze_collection` 与纯内存 `analyze_bson_documents`（基于 `$sample`，支持前置当前 `filter`，默认 1,000 / 上限 10,000，硬限深度 8 / 路径 300 / 单数组抽样 20 防爆炸，精确区分缺失与显式 `null`、识别 BSON 混合类型漂移与数组长度分位数），并行拉取 `$collStats`/`$indexStats` 识别长期 0 命中候选僵尸索引并在视图或权限不足时局部降级；
  - 落地 `src/utils/mongoAnalytics.ts` 与 `MongoSchemaAnalyticsDialog`，接入 `MongoCollectionViewer`「Schema / 索引」入口（点击异常类型或缺失标签一键生成 `{ "path": { $type / $exists } }` 回填筛选），同时为集合查询与聚合管道结果接入 `ResultChartDialog` 一键出图。

### 阶段 3（P2–P3）：Elasticsearch 原生聚合分析与 Neo4j 图拓扑体检

- [x] AN5 Elasticsearch 原生 `aggs` 下推探索与 Mapping / 分片健康诊断（前端 `esAnalytics`/`EsIndexAnalyticsDialog`/`EsConsole`/`catalog` 26 条全绿含 `_cat/indices` `403` 降级与 Mapping 1,000+ 字段膨胀门 + `tsc`/`eslint` 通过）
  - 复用既有 `elasticsearch_run`（零冗余后端代理），落地纯函数 `src/utils/esAnalytics.ts` 与 `EsIndexAnalyticsDialog`，接入 `EsIndexStructureView`「原生聚合分析」入口；
  - 读权限路径自动汇总 `_mapping` 叶子字段数（≥ 800 / 1,000 膨胀预警）、`text + .keyword` 双存计数与 `date`/`keyword`/数值字段清单，下推 `size: 0` 的 `date_histogram` / `terms + missing` / `extended_stats + percentiles` 并直连 `ResultChartDialog` 原生 SVG 出图；监控权限路径独立查 `_cat/indices` 与 `_cat/shards` 检查软删除率及过大/过碎/未分配分片，遇 `403` 局部折叠不阻塞只读聚合。
- [x] AN6 Neo4j 图谱拓扑与超级节点（Supernode）体检（前端 `neo4jAnalytics`/`Neo4jTopologyAnalyticsDialog`/`CypherWorkbench`/`catalog` 31 条全绿含只读 Cypher 门禁 + `tsc`/`eslint`/`cargo fmt` 通过）
  - `commands/neo4j_commands.rs` `neo4j_run` 开放可选 `read_only` 协议级只读事务标志；落地 `src/utils/neo4jAnalytics.ts` 与 `Neo4jTopologyAnalyticsDialog`，接入 `CypherWorkbench`「图谱体检」入口；
  - 分层执行：第一层经 O(1) count store 统计各 Label 节点数与 Relationship Type 边数并直连 `ResultChartDialog` 出图；第二层按需受限采样（500 / 1,000 / 5,000 节点，兼容 Neo4j 5 `COUNT { (n)--() }` 与 Neo4j 4 `size()` 回退）统计度分位数（P50 / P95 / Max）、孤立节点占比、Top 20 超级节点与稀疏属性覆盖率，点击超级节点一键载入并执行只读邻域 Cypher 在图视图展开。

### 阶段 4：分析高价值低膨胀增强（`AN7–AN10`）

- [x] AN7 画像体检增强：顶部异常摘要条、文本空串/首尾空格检测与数值 `<` / `>` 一键回表筛选（Rust `local_analytics::tests` 13 条 + 前端 `analyticsProfile`/`DataProfileDialog`/`LocalAnalyticsDialog`/`catalog` 39 条全绿）
- [x] AN8 画像体检 Markdown 报告一键复制导出（前端 `analyticsProfile`/`DataProfileDialog`/`LocalAnalyticsDialog`/`catalog` 40 条全绿，不外泄样本值）
- [x] AN9 数值列相关性矩阵（内存 DuckDB 单次扫描 `CORR` 复用 `ResultChartDialog` 热力图，上限 12 列；`6245b83` 补齐 `preset="correlation"` 专用相关性模式、红白蓝发散色阶与二维矩阵 Markdown 导出，屏蔽无意义图型/`COUNT(*)` 控件；`analyticsQuery`/`ResultChartDialog`/`DataProfileDialog`/`LocalAnalyticsDialog`/`catalog` 全绿）
- [x] AN10 基于脱敏统计摘要的 AI 体检解读（剥离文本样本值与 `topValues`、零原始行外发，复用 `ai_available` / `completeWithAi` / 敏感环境守卫，留在 `ai` feature 后面；`aiProfileInsights`/`AiProfileInsightsPanel`/`catalog` 全绿）

---

## v1.3.1+ 个人版方言缺口收口与国产数据库适配（[`rfcs/driver-and-gap-closure.md`](rfcs/driver-and-gap-closure.md)，2026-11-22 立项）

原则：不从零重写专有二进制网络协议；先完成零外部阻塞的高频缺口收口（`DC0-E1` + `DC1–DC4`），再依托实库实验环境与 `M1` Cargo feature 隔离务实推进达梦 DM8（`DC5`）与 KingbaseES（`DC6`）。

### 前置实验（DC0）

- [x] DC0-E1 openGauss SM3（`AUTH_REQ_SM3 = 13`）协议报文、算法向量与 `sqlx-postgres` 拒连文案实测核验（`369c7ab`，实测数据已写回 [`rfcs/driver-and-gap-closure.md`](rfcs/driver-and-gap-closure.md) §2.1）
- [x] DC0-E2 达梦 DM8 接入路线实验（已于 `cu` 真库 `DM Database Server 64 V8` 实测完毕，实测结论写回 [`rfcs/driver-and-gap-closure.md`](rfcs/driver-and-gap-closure.md) §2.2：`tokio-dameng 0.1.0` 写入报 `-6506` 只读事务淘汰；`dm-pure 1.2.4` 暴露非行内 CLOB/GET_DDL 静默为空、含 LOB 参数查询丢尾列、`EXPLAIN` 超时与无 TLS 4 项硬伤；推荐以可选 `odbc` Cargo feature 走官方 `libdodbc`/`dodbc` 路线，待确认路线与 unixODBC 实测后推进 `DC5`）

### Phase 1（P0，零外部阻塞，目标 `v1.3.1`）

- [x] DC1 openGauss SM3 认证支持（`369c7ab`，`opengauss_relay::tests` 6 条全通含 GB/T 32905-2016 向量、OpenSSL 3 交叉向量与真实 `sqlx` 经转发口端到端 SM3 握手、`clippy` 默认与 `--no-default-features` 零告警；已在 `cu` 上实测 `enmotech/opengauss-lite:5.0.3` `password_encryption_type = 3` 真库冒烟，SHA256 + SM3 并行与 `--test-threads=1` 串行均 2/2 全通，并顺带修复 `opengauss_relay::local_port` 跨短命 Tokio 运行时缓存监听器失活问题）
- [x] DC2 SQL 编辑器无表别名裸列补全（`943212e`，`sqlCompletionSchema.test.ts` 37/37 含单表/多表/引号/语句隔离/`.` 与字符串注释退让及真 `EditorView` 协同补全、`eslint` + `tsc` 全绿）
- [x] DC3 Redis Sentinel 多哨兵列表故障转移与 `READONLY` 单次自动切主重连（`92f8d4e`，Rust `services::redis::tests` 20/20 含多哨兵降级、`execute`/`change_key` `READONLY` 切主重试与防死循环反向门 + 前端 4 文件 48/48、`clippy` 双构建 + `eslint` + `tsc` 全绿）
- [x] DC4 OceanBase MySQL 模式表达式默认值消歧（`bc8de01`，`tableDdl.test.ts` 53/53 含 `SHOW CREATE TABLE` 词法正反例与 `buildTableDdl` 串联门、`TableDataViewer`/`SchemaCompareDialog` 回归 + `eslint` + `tsc` 全绿）

### Phase 2（P1，依赖外部实验环境，承接 `M2` / `B1b`）

- [x] DC5 达梦 DM8 完整接入（`87ab19a`，新增默认关闭的 `odbc = ["dep:odbc-api"]` Cargo feature 与 BYO 官方驱动支持，纳入 `M1` `compiled_drivers`；落地 `services/dameng.rs` 含自动临时 `DM_SVC_PATH` `PG_UTF8`、CLOB 宽字符防截断/防 panic、二进制解码、参数化流式查询、事务批量写入、流式导出、只读 CLI/MCP 及全套对象/元数据/补全/ER/活跃会话查询与 `tests/dameng_smoke.rs`；`cu` 真 DM8 12/12 目录与会话查询 + 60K CLOB/含 LOB 参数化/GET_DDL/事务回滚实测全通；前端 218 文件 2455 条单测、Rust 三特性 `clippy`、默认 518 条与 `--no-default-features` 502 条单测全绿）
- [x] DC6 人大金仓 KingbaseES（PG 模式）完整接入（`cu` 上 `if010/kingbase:v009r001c001b0025` `DB_MODE=pg` 真库实测 DataOmni 全量 42 条 PostgreSQL 冒烟 UTF-8 库 42/42 全通含目录/执行计划/改结构/绑定参数/导入导出/`pg_dump` 备份；`object_catalog.rs` `postgres_hidden_schemas!()` 补齐 9 个 KingbaseES 内置系统 schema 过滤并由 `database_smoke.rs` 先红后绿钉住，前端新增 `KingbaseES` 快捷预设与 DBeaver 导入映射，同步更新 `README.md` / `README.en.md` 兼容性矩阵）

### Phase 3（可选单机运维补强）

- [x] DC7 关系库活跃会话与锁诊断面板（`4fd9a12`，覆盖 MySQL / PostgreSQL / SQL Server / Oracle / ClickHouse 五大服务端关系库统一 10 列投影查询与 openGauss / 旧 ClickHouse 回退查询；独立非事务白名单校验终止命令 `terminate_database_session`；前端 `ActiveSessionsDialog` 接入 `SqlWorkbench` 工具栏与命令面板，手动按需刷新且由单测门禁钉死零 `setInterval`，强制二次确认复用 `DestructiveStatementPrompt` 含 `PROD` 红色警示；前端 218 文件 2455 条单测、`clippy` 默认与 `--no-default-features`、Rust 515 条单测及 `cu` 真 KingbaseES V9 实库会话查询与终止对端连接冒烟全绿）

---

## v1.3.4 架构稳固与安全深度加固（2026-11-28 全仓审计立项）

原则：针对 `v1.3.3`（`main@966f839`）全仓架构与安全评估暴露出的历史接缝，按「**先安全止血与 UB → 再正确性与并发阻塞 → 最后纵深防线与按变化边界结构减债**」三批增量推进；每项先写失败的反向攻击或回归单测（先红后绿），严禁借加固名义引入无证据的过度抽象。

### 第一批（Batch 1 · P0 安全止血与 UB 修复，`H1–H7`）

- [x] H1（S3）修复 Elasticsearch CLI/MCP 只读门禁 `%5f` 百分号编码与 `..` 路径折叠绕过（`f9083ef`，`cli::elasticsearch::tests` 3/3 先红后绿、`cargo fmt --check` 通过）
  - 在 `cli/elasticsearch.rs` 中先按与 `services/elasticsearch.rs` 一致的 `url::Url` 解析器规范化路径并严格逐段解码百分号转义，显式拒绝 `.`/`..` 路径折叠、反斜杠、控制字符、双重编码与百分号编码的 `_` 端点段，通配符 `*` 禁止匹配 `.`/`..`/`_` 前缀段；反向单测覆盖 `POST /books/%5fdoc/_search`、`GET /%5fflush`、`POST /books/%5fdelete_by_query/_explain/..`、`POST /books/_explain/..` 等 18 条攻击向量及合法含 `%20` 文档 ID。
- [x] H2（S4）将 CSV 导入 `valid_type_name` 替换为严格 SQL 类型语法解析器，消除 PG / SQL Server SQL 注入（`f37899a`，`services::csv_import::tests` 29/29 先红后绿、`cargo fmt --check` 通过）
  - 替换 `services/csv_import.rs` 宽字符白名单为严格 SQL 类型语法解析器（可选单一 `schema.` + 合法 SQL 类型名/已知标准多词类型 + 可选单一精度修饰 `(p[,s])` + 可选 `[]`），阻断全部无单引号/无分号的括号/逗号/多词 SQL 注入载荷（18 条反向载荷与全部合法带引号/多词/数组/PostGIS 类型均通过验证）。
- [x] H3（C3）消除达梦 DM8 `ensure_dm_svc_utf8` 工作线程 `std::env::set_var` POSIX 多线程 UB 与 `/tmp` 抢占（`bb4d0e1`，`services::dameng::tests` 4/4 + `--features odbc` 编译 + `cargo fmt --check` 全绿）
  - 将 `dm_svc.conf` 迁至用户私有配置目录 `<app_config_dir>/dm8`（Unix `0o700` 权限、原子写盘、动态写入本地时区偏移）并在 `main.rs` 单线程启动阶段调用 `init_dm_svc_env()`（仍尊重外部已有 `DM_SVC_PATH`），彻底移除 `spawn_blocking` 工作线程中的 `std::env::set_var`。
- [x] H4（S5）加固 `opengauss_relay`：握手帧长上限 + 本机临时口令鉴权 + 生命周期绑定清理（`eddb085`，`services::opengauss_relay::tests` 8/8 含真 `sqlx` SM3 端到端与未鉴权入侵拒连/Drop 关停门、`cargo fmt --check` 通过）
  - 给 `read_message` 增加 64 KiB 握手帧上限阻断远端超大长度头 OOM；移除进程级永久缓存 `RELAYS`，改为每连接池独占 `RelayHandle`（256-bit 随机本机口令 + `AuthenticationCleartextPassword` 常量时间核验，未过鉴权绝不触碰上游），并经 `sqlx::PgPool::close_event` 在池关闭/释放时自动停听并释放上游口令。
- [x] H5（S6）抽象统一 `path_guard` 并接入全部 15 处文件 IPC 命令（`f582d77`，`services::path_guard::tests` + `commands::file_commands::tests` 14/14 含不存在父目录 `..`、悬空符号链接与目录逃逸反向门、`cargo fmt` 通过）
  - 新增 `services/path_guard.rs`，封禁应用配置目录与跨平台日志目录（修复 macOS `~/Library/Logs/com.dataomni.app` 漏保）；`resolve_for_comparison` 逐段规范化、展开悬空符号链接（限 16 层防环）并词法折叠未存在尾段的 `..`；`write_new_text_files` 逐目标校验包含性；全部 15 处文件/分析/导入导出/备份 IPC 命令统一经 `path_guard` 拦截。
- [x] H6（S1）升级 Agent HMAC 授权至 `dataomni-agent-read-v2` 并覆盖无口令/文件连接（`2ac1c3c`，`connection_service` + `cli::` + `mcp::` 114/114 全绿、`cargo fmt` 通过）
  - 补签 `ssh_tunnel.{host,port,username,auth,private_key_path,remote_host,remote_port}`、`ssl`/`tls_mode`/全部证书与私钥路径及按 key 排序规范化后的 `options`（阻断 `remote_host` 跳转 PROD 与 `options.odbcDriver` 动态库注入）；在系统钥匙串引入安装级 256-bit 随机 HMAC 密钥 `#agent-grant-key`，使 SQLite/DuckDB/X.509/无口令连接同样强制签发并核验 `<id>#agent`；旧版 v1 凭证拒绝执行并返回 `DATAOMNI_AGENT_GRANT_UPGRADE_REQUIRED`。
- [x] H7（S2）收口 `tauri-plugin-sql` 历史接缝：MySQL/PostgreSQL 池键去口令、下线原始 URL `open_database_pool`、脱敏锁中毒日志（`3151d26`，前端 `eslint` + `tsc` + 223 文件 2494 条单测、Rust 525 条单测与默认/`--no-default-features` 双特性 `clippy -D warnings` 全绿）
  - `models/mod.rs` 将 MySQL/PostgreSQL `to_connection_string` 统一为无口令池键（全部 12 类数据库零明文口令回传 WebView，真实含口令 URL 收敛于内部 `sqlx_connect_url_via`）；`test_connection` 直接完成 MySQL/PG/SQLite 建池登记，彻底移除 `open_database_pool` IPC 命令；`pool_registry.rs` 锁中毒日志经 `redact_connection_string` 脱敏；补齐 `DATAOMNI_AGENT_GRANT_UPGRADE_REQUIRED` 双语错误文案。

### 第二批（Batch 2 · P0/P1 正确性、前端竞态、方言收口与后端并发，`H8–H13`）

- [x] H8（C1）修复 `QueryResultScrollTable` 重跑语句不清空 `changes` 等 6 个编辑暂存态（`83c7b1d`，`QueryResultScrollTable.test.tsx` 11/11 先红后绿 + `tsc` + `eslint` 通过）
  - 在 `[statementId, result]` effect 中同步重置 `changes`、`editingCell`、`editValue`、`showAddForm`、`newRowData`、`showChanges`、`commitFailure`、`commitError`，消除同 `statementId` 改写 SQL 重跑后把旧表变更误提交到新表的跨表写入风险。
- [x] H9（C2 + F1）修复 `SessionManager` 跨连接切换竞态与前端 4 处异步陈旧响应/双查（`2d1628b`，`eslint` + `tsc` + 223 文件 2500 条单测全绿）
  - `SessionManager` 引入单调递增 `switchEpoch`，每个 `await` 后核验 epoch 并主动关闭过期孤儿句柄，阻断慢连接晚到回调劫持或清空健康连接；`useProfileConnector` 补齐 attempt 序号守卫；修复 `queryStore`（`refreshTransaction` 核对 `session.id`、`connectionLost` 核对 `connectionId`、事务内报错不重复刷新 2 次、`executeAllStatements` 锁定发起文档 ID）、`TableDataViewer`（三类加载请求序号防乱序 + 消除结构/数据子标签双查）、`DatabaseExplorer`（请求序号 + 仅 `schemaVersion` 变更强制绕过 5 分钟缓存）与 `RedisKeyBrowser`（`scan` 请求序号）。
- [x] H10（F2）定义声明式 `SQL_DIALECT_TRAITS: Record<SqlDialect, ...>` 一次收口 5 处 `dameng` 漏网（`271f520`，`eslint` + `tsc` + 224 文件 2505 条单测全绿）
  - 在 `src/contracts/sqlDialectTraits.ts` 建立编译期穷尽检查的 `SQL_DIALECT_TRAITS` 与 `sqlDialectFromDatabaseType`，集中收敛并修复 `historyRedaction.ts`（达梦 `IDENTIFIED BY` 口令脱敏）、`resultEditability.ts`（无引号表名折叠大写）、`formatSql.ts`（`DatabaseType.Dameng` 映射 `plsql`）、`sqlCompletionSchema.ts`（`PLSQL` 方言与大写用户名默认 Schema）、`rowStatements.ts`（全默认值显式 `DEFAULT` 插入）与 `sqlIdentifiers.ts`，并补齐 `sqlDialectTraits.test.ts` 回归单测。
- [x] H11（B1 + B2 + B6）修复 Oracle/达梦阻塞析构、达梦真流式与取消、CLI 双连（`56ba814`，`pool_registry` 4/4 + `--features odbc` 与 `--no-default-features` 双 `clippy -D warnings` + `cargo fmt --check` 全绿）
  - 为 `OraclePool`/`OracleConnection` 与 `DamengPool`/`DamengConnection` 补齐 `Drop` 后台线程释放，并将 Oracle `BreakOnDrop` 移出 Tokio 工作线程；`PoolRegistry::insert` 与 `IdleConnections::put` 改为锁外析构/退还多余连接并补防持锁 Drop 回归单测；重构达梦 `execute_streaming_with_params` 为有界 `mpsc::channel` 边读边发并新增互斥锁保护的 ODBC `SQLCancel` 后台取消钩子；`OraclePool`/`DamengPool`/`SqlServerPool::acquire_for_session` 优先复用新鲜 `idle` 连接消除 CLI 双连。
- [x] H12（B3 + B4）消除 `QuerySessionState` 跨标签队头阻塞 + 草稿 `test_connection` 隧道/池零泄漏与退出清理（`ef17229`，`query_session` 8/8 + 双特性 `clippy -D warnings` + `cargo fmt --check` 全绿）
  - `SessionEntry` 维护 `in_transaction: Arc<AtomicBool>` 无锁镜像，`transaction_open_on` 改用 `try_lock` + 无锁回退彻底消除慢查询队头阻塞（含超时回归门）；`test_connection` 识别未保存草稿（`id.is_empty()`），改用临时 SSH 隧道与瞬态连接池测试后立即关闭拆除；`ssh_tunnel::ensure` 并发覆盖前 `disconnect()` 旧隧道；`delete_connection` 与 `lib.rs` `RunEvent::Exit` 统一清理隧道。
- [x] H13（B5）将 Keychain / `ConnectionService` 与大文件同步 I/O 移出 Tokio Worker（`af40ead`，`commands::` 26/26 + 双特性 `clippy -D warnings` + `cargo fmt` 全绿）
  - `ConnectionServiceState` 升级为 `Arc<Mutex<Option<ConnectionService>>>`，新增 `with_service_blocking` / `with_existing_service_blocking` 将连接配置、钥匙串读写与 `backup_database`/`agent_cli_info`/`read_agent_audit_log` 全部迁入 `spawn_blocking`；`ai_save_key`/`ai_has_key` 改为 `async` 并与 `ai_complete` 钥匙串读取、`file_commands` 8 MB 读写及 base64/UTF-16 编解码一并移入阻塞池。

### 第三批（Batch 3 · P1/P2 纵深防线加固与按变化边界结构减债，`H14–H18`）

- [x] H14（S7 + S9 + S10 + S11）只读纵深防线全面补齐（SQL / ClickHouse / Redis / MongoDB / DuckDB 备份）（`df03b48`，44/44 单元测试 + 双特性 `clippy -D warnings` + `cargo fmt` 全绿）
  - `read_only_gate.rs` 拒绝 PG `U&"..."` Unicode 转义标识符、扩展高危副作用函数族（`lo_*`/`pg_ls_*`/`pg_stat_reset*`/MSSQL `OPENROWSET`/`OPENDATASOURCE`）与 Oracle 包前缀调用（`UTL_*`/`DBMS_*`/`HTTPURITYPE`/`URIFACTORY`）；`clickhouse.rs` `enforce_read_only` 改为 fail-closed（仅明确 `1`/`2` 时省略 `readonly=1`）；`cli/redis.rs` 新增显式高危黑名单拦截 `CONFIG`/`ACL`/`DEBUG`/`KEYS`/`EVAL_RO`/`EVALSHA_RO`/`FCALL_RO`/`CLIENT`；`cli/mongo.rs` 递归扫描全部 BSON 拦截 `$where`/`$function`/`$accumulator` 及嵌套 `$out`/`$merge`；`backup.rs` `replay_duckdb_schema` 强制锁死 `memory_limit=128MB`、`enable_external_access=false` 与 `lock_configuration=true`。
- [x] H15（S8 + S12）AI 端点 SSRF/明文/提示词脱敏加固 + Redis Pickle 查看器防卡死/防栈溢出（`10f7244`，Rust `ai`+`ai_commands` 11/11 + 双特性 `clippy -D warnings`、前端 `eslint` + `tsc` + 50/50 单测全绿）
  - `services/ai.rs` 与 `commands/ai_commands.rs` 强制非本机回环 AI 端点使用 `https://`、禁用 HTTP 重定向、禁止 URL 凭据，并在钥匙串中将 API Key 绑定至保存时的端点 Origin（无损兼容旧版未绑定 Key）；`historyRedaction.ts` 导出 `redactSensitiveText`，`aiSqlAssist.ts` 组装 SQL/报错/EXPLAIN 提示词前统一脱敏；`pickle.ts` 限制操作码步数与格式化节点/字符/深度硬上限、向 `temporal()` 透传 `open` 集、`pickleView` 兜底 `try/catch` 并补齐 Billion-Laughs DAG 与自引用回归测试。
- [x] H16（P2-1 + P2-3）后端 10 个 `PoolRegistry` 收拢为 `EngineRegistries` 与微并发清理（`6d40234`，96/96 单元测试 + 默认/`--no-default-features`/`--features odbc` 三特性 `clippy -D warnings` + `cargo fmt` 全绿）
  - 合并 10 类引擎注册表为单一 `EngineRegistries`，消除 `lib.rs`、`connection_commands` 与 `database_commands` 重复状态声明与 7 处 `too_many_arguments`，去除 `ResolvedPool::resolve` 多余 `async` 并抽取 `resolve_connection_string` 序言；修复 `redis.rs` 锁外建连、`opengauss_relay.rs` PBKDF2 迁入 `spawn_blocking`、`LocalAnalyticsRegistry` 锁外析构 DuckDB 会话、`cli/mod.rs` `with_keychain_deadline` 改用 `Condvar` 消除 MCP 睡线程堆积；`ALL_DATABASE_TYPES` 补全 `Dameng` 并顺带补齐 `explain.rs` 的 `PlanDialect::Dameng` 执行计划与缩进树解析。
- [x] H17（P2-2）按真实变化边界拆分 3 个多职责 Rust 文件（`5fb3244`，112/112 单元测试 + 默认/`--no-default-features`/`--features odbc` 三特性 `clippy -D warnings` + `cargo fmt` 全绿）
  - `services/query_executor.rs` 抽出 `services/sqlx_decode.rs`（793 行）隔离 SQLite/MySQL/PostgreSQL `sqlx` 解码与格式化；`services/local_analytics.rs` 拆为目录模块 `local_analytics/{mod,ingest,export,profile}.rs`；`cli/mod.rs` 拆出 `cli/{runtime,catalog,query}.rs`。
- [x] H18（P2-4 + P2-5）前端热点减负、契约护栏与 Low 级安全加固（`8cb9942`，`eslint` + `tsc` + 224 文件 2513 条单测 + Rust 契约单测 42/42 全绿）
  - 消除 `queryStore` 对 `connectionStore` 的跨 Store 循环依赖，在 `DatabaseSession` 与 `QueryExecutionSessionSnapshot` 中携带 `profileName`/`dbType` 快照；`queryStore` 合并 3 份流式 `Channel` 循环为统一 `streamExecuteQuery`、复用模块级 `TextEncoder` 并新增 64 MB 跨标签大结果集 LRU 淘汰上限；`TableDataViewer` 按连接与方言缓存 `serverVersion` 消除切表重查；扩展 `fixtures/contract-conformance.json` 双向钉住 `QueryColumnMetadata`/`DriverQueryColumn` 与 `TransactionState`/`TransactionContext` 字段集合；补齐 `svgExport` 背景属性转义、`.ncx` XML 数值实体码点上限（`<= 0x10ffff`）、`rowStatements` PostgreSQL/ClickHouse 列类型声明防注入校验（并核验 `ConnectionForm` 已对 `preferred`/`required` TLS 展示 MITM 提示），同步将 `dameng.rs` 取消报错文案收口为英文以过 `backendError.test.ts` 门禁。

---

## v1.4.0 集成数据库缺口收口（[`rfcs/engine-gap-closure-1.4.md`](rfcs/engine-gap-closure-1.4.md)，2026-11-28 立项）

原则：优先把已集成数据库中的「应用侧真实可补缺口」与冒烟夹具偏差逐项收口，为后续企业收费版打稳底座；对数据库引擎固有特性坚持诚实标注，不做脆弱伪装。

### Phase 0：前置实验（`EG0`）

- [x] EG0-E1 达梦 DM8 ODBC `EXPLAIN` 游标实测与执行计划落地（`164c6cc`，`cu` 真库 `dataomni-dm8` + 官方 `libdodbc.so` C 探针与 `odbc-api 30.1.0` 实测、前端 226 文件 2,557 测试、Rust 默认 550 / `--no-default-features` 532 单测及三特性 `clippy -D warnings` 全绿）
  - 真库实测证实：裸 `EXPLAIN <sql>` 在官方 `libdodbc.so` 下 `SQLPrepare+SQLExecute` 报 `-2002`、`SQLExecDirect` 返回 0 列；而 `EXPLAIN FOR <sql>` 稳定返回 19 列结构化计划表（`LEVEL_ID`/`OPERATION`/`TAB_NAME`/`IDX_NAME`/`SCAN_TYPE`/`SCAN_RANGE`/`ROW_NUMS`/`BYTES`/`COST`/`FILTER`/`JOIN_COND`/`ADVICE_INFO` 等），35 步多表 `JOIN`/`UNION ALL`/中文过滤、CTE、注释、DML 零副作用、活跃写事务不隐式提交及最小权限只读用户均通过；仅在 `SET TRANSACTION READ ONLY` 下因写入会话临时表 `##PLAN_TABLE` 报 `-6506`。
  - 已切换 `PlanDialect::Dameng` 为 `EXPLAIN FOR <sql>` 并按 19 列结构化结果重构 `parse_dameng`（按 `LEVEL_ID` 建树、滤除达梦字面量 `"NULL"` 哨兵、支持 tagged `bigint`）；`dameng.rs` 在 `explain_plan` 下跳过执行前零列拒绝；`cli/session.rs` 对 `Pool::Dameng` 沿用 Oracle 跳过只读事务封装；已摘除 `PENDING_FEATURES.Dameng` 并补齐 `dameng_smoke.rs` 与文档。
- [x] EG0-E2 Oracle Wallet / TCPS TLS 单连接隔离实验（核验 `oracle 0.6.3` 源码确认 `InitParams::oracle_client_config_dir` 为进程全局一次性配置且 `Connector` 无 `config_dir`；采用 Oracle 19c/23ai 原生单连接 TNS 描述符内联 `PROTOCOL=TCPS` + `SECURITY=(MY_WALLET_DIRECTORY="...")(SSL_SERVER_DN_MATCH=YES|NO)` 路线，零全局 `TNS_ADMIN` 修改、零多线程 UB，并随 `EG8` 落地）

### Phase 1：高价值、零外部阻塞缺口收口（`EG1–EG5`）

- [x] EG1 达梦 DM8 可视化建表与改结构（`structureEditing`）+ `EXPLAIN` 联动收口（`88be74a`，前端 `tableDdl`/`objectDdl`/`databaseSupport`/`catalog`/`sqlDialectTraits` 97/97 + `tsc` + `eslint` 全绿）
  - 补齐 `tableDdl.ts` 达梦 DM8 `buildDamengTableDdl`（`columnDefaultSql` 去尾空白与字面 `NULL` 归一、`DEFAULT` 在 `NOT NULL` 之前、单句独立 `RENAME COLUMN`/`DROP COLUMN`/`MODIFY`/`ADD COLUMN`/`RENAME TO` 与自增/虚拟列拦截）、`objectDdl.ts` 索引大写命名与模式限定、`schemaDraft.ts` 128 字节上限、`CreateTableDialog` 默认 `ID`/`BIGINT IDENTITY(1,1)` 及 `DdlPreviewDialog` 逐条隐式提交提示；从 `PENDING_FEATURES[Dameng]` 移除 `structureEditing`（`explain` 按诚实原则保留至 `EG0-E1` 真库实测）。
- [x] EG2 Redis mTLS 客户端证书支持 + Cluster / Sentinel TLS 收口（`a7d12cf`，Rust `services::redis::tests` 22/22 含本地 `tokio-rustls` mTLS 拒连/单机/Sentinel 端到端单测 + 前端 `ConnectionForm.test.tsx` 9/9 全绿）
  - `services/redis.rs` 将 `ConnectionProfile` 的 `client_certificate_path` / `client_key_path` 接入 `RedisTarget::tls_certificates()` 构造 `redis::TlsCertificates { client_tls, root_cert }`（单机 / Sentinel 寻主与主节点 / Cluster 统一复用，单边缺件或不可读明确报 `REDIS_TLS_FILE_INVALID`）；`ConnectionForm.tsx` 对 Redis 开启 TLS 开放客户端证书与私钥路径配置。
- [x] EG3 OpenSearch 只读账号对象树降级兼容（`0d7a86b`，Rust `services::elasticsearch::tests` 9/9 含 4 路径本地 mock HTTP `.no_proxy()` 单测全绿）
  - `services/elasticsearch.rs` `list_objects` 在 `GET /_resolve/index/*` 返回 `403` 时自动降级至 `GET /_cat/indices?format=json&h=index` + `GET /_cat/aliases?format=json&h=alias`（单侧 `403` 独立忽略），两者皆 `403` 时回退 `GET /_alias`，保持 `.` 前缀系统索引过滤与有序去重，全部 `403` 保留原 `ES_NO_PERMISSION` 报错。
- [x] EG4 MongoDB `--jsonArray` 流式导入导出与聚合管道结果导出（`8ab13ad`，Rust `services::mongodb::tests` 15/15 含 `--jsonArray` 往返与嵌套 `$out`/`$where`/`$function` 拦截单测 + 前端 `catalog`/`tsc`/`eslint` 全绿）
  - `services/mongodb.rs` 落地流式 `ImportSource` 自动识别 NDJSON 与 `--jsonArray`（支持 BOM、多行转义字符串、单文档 20 MiB 上限与行号定位），抽出 `JsonStreamWriter` 支持默认 NDJSON 与 `--jsonArray` 导出，新增 `export_aggregate_to_file` 并升级 `parse_pipeline` 递归拦截写阶段与服务端 JS 操作符；`MongoExportDialog` 增加文件结构切换与聚合范围展示，`MongoCollectionViewer` 聚合模式开放导出入口。
- [x] EG5 MongoDB `collMod` 索引修改（TTL / `hidden`）（`907b037`，Rust `services::mongodb::tests` 16/16 + 前端 `catalog`/`backendError` 34/34 + `tsc`/`eslint` 全绿）
  - 后端新增 `build_modify_index_command`、`modify_index` 与 `mongodb_modify_index` 命令（拒绝 `_id_`、空改动与负 TTL 秒数，返回 `DATAOMNI_MONGO_INDEX_MODIFY_INVALID`）；`MongoCollectionStructureView` 索引列表新增隐藏/取消隐藏与 TTL `expireAfterSeconds` 修改入口，附带完整 `db.runCommand({ collMod })` 预览与二次确认。

### Phase 2：高可用容错、兼容库预设与冒烟稳态（`EG6–EG8`）

- [x] EG6 Elasticsearch / OpenSearch 多 seed 节点故障转移（`a1d40ba`，Rust `services::elasticsearch::tests` 11/11 含多端口 mock HTTP `.no_proxy()` 故障转移与写不重复门 + 前端 `esConnection`/`ConnectionForm`/`catalog`/`backendError` 47/47 + `tsc`/`eslint` 全绿）
  - 新增 `options.seedNodes`（`parse_seed_nodes` 逗号/分号/换行解析去重，自动覆盖 `H6` v2 Agent HMAC），`EsPool` 维护候选节点列表与健康下标，`connect` 探测与 `GET`/`HEAD` 遇网络故障或 `502`/`503`/`504` 按序切换，写请求发出后绝不重复提交，SSH 隧道模式保持仅走主节点；`ConnectionForm` 补齐备用节点输入框。
- [x] EG7 兼容库冒烟夹具收口（承接 `V2`）+ Apache Doris / StarRocks 快捷预设（`1081270`，`database_smoke` 编译通过 + 前端 `serverPresets`/`databaseBackup`/`externalConnections`/`catalog` 43/43 + `tsc`/`eslint` 全绿）
  - `database_smoke.rs` 按 `mysql_flavor` 探测适配 TiDB（不实现 `HANDLER`）与 OceanBase（`HANDLER` 不返行、不按 `wait_timeout` 断活事务）的夹具差异；新增 Apache Doris / StarRocks（MySQL 协议、默认端口 `9030`、首选 TLS）快捷预设，禁用 `mysqldump` 备份、补齐 DBeaver 导入映射与 `README.md` 兼容性矩阵。
- [x] EG8 ClickHouse 显式非事务批量追加 CSV 导入 & Oracle 单连接 TCPS / Wallet 落地（`a909714`，Rust `clickhouse`/`csv_import`/`oracle` 51/51 + 前端 `csvImport`/`oracleConnection`/`databaseSupport`/`backendError`/`catalog` 71/71 + `tsc`/`eslint` 全绿）
  - ClickHouse：后端新增 `ClickHousePool::insert_csv_batch`（HTTP `INSERT INTO ... FORMAT CSV` + `format_csv_null_representation=\N`，非空值双引号包裹防止字面 `\N` 混淆），`csv_import` 拒绝 `SingleTransaction`（`DATAOMNI_CSV_CLICKHOUSE_NO_TRANSACTION`），支持 `Abort`/`Skip` 逐行隔离且恒标 `rolled_back: false`；前端从 `PENDING_FEATURES.ClickHouse` 移除 `import`，`CsvImportDialog` 锁定分批策略并展示醒目无事务不可回滚警示；
  - Oracle：基于 `EG0-E2` 结论落地 `options.walletDir` + 单连接 `PROTOCOL=TCPS` + `MY_WALLET_DIRECTORY` 描述符生成（含 TNS 元字符注入拦截与目录存在性校验，零全局 `TNS_ADMIN` 修改），`ConnectionForm` 开放 Oracle TLS 与 Wallet 目录配置。

---

## v1.4.x 体验增强：查询结果一键复制与导出弹窗剪贴板闭环（2026-12-15 立项）

定位：解决「导出预览固定 3 行、超过 3 行必须落盘才能复制」与「`⌘A`/`⌘C` 仅覆盖当前页、缺常用格式」两个高频痛点；完全复用前端内存数据（`orderedSortedRows` / `visibleRows`）与 `src/utils/exportResult.ts` 既有序列化逻辑，零后端命令、零新依赖、不破坏 `fixtures/export-conformance.json` 双端契约。

- [x] CP0 大结果集剪贴板序列化耗时与体量基准实测（前置校准，实测校准基线）
  - 实测样本：10 列真实宽字段（32 位十六进制 ID、19 位 `bigint`、长 URL/路径、中文带 `,`/`|` 文件名、多行 JSON、多行含引号备注、`NULL`、`datetime`）与 10 列窄表两套数据集；
  - 宽表耗时与体量（中位数）：`1,000` 行 `0.79–2.25ms`（`0.44–0.69 MiB`）、`5,000` 行 `3.48–7.01ms`（`2.20–3.47 MiB`）、`10,000` 行 `6.79–13.02ms`（TSV/CSV `4.41 MiB`、Markdown `4.43 MiB`、SQL INSERT `6.34 MiB`、JSON `6.95 MiB`，较 TSV 膨胀 `1.00×–1.58×`）；
  - 窄表 10,000 行膨胀倍数：TSV `0.64 MiB`、SQL INSERT `2.22 MiB`（`3.48×`）、JSON `2.40 MiB`（`3.77×`）；
  - 拍板护栏常量：`MAX_CLIPBOARD_ROWS = 10_000`（先判行数防大结果空耗 CPU，序列化耗时 `< 15ms`，覆盖默认 `1,000` 行上限 10 倍）与 `MAX_CLIPBOARD_BYTES = 5 * 1024 * 1024`（`5 MiB`，放行 1 万行常规 TSV/CSV/Markdown 及窄表全格式，同时拦截膨胀至 6–7 MiB 的宽表 JSON/SQL 与超大 BLOB，引导导出文件）。
- [x] CP1 剪贴板导出纯函数与体量护栏（`b46eeef`，`clipboardExport.test.ts` 13/13 + `exportResult.test.ts` 33/33 + `tsc`/`eslint` 全绿）
  - 复用 `serializeExport` 实现 `TSV` / `CSV` / `JSON` / `INSERT SQL` 剪贴板序列化，**强制关闭 UTF-8 BOM**（`byteOrderMark: false`），避免隐形 `\uFEFF` 污染粘贴目标；
  - 新增 `toMarkdownTable(columns, rows)`（转义 `|` 为 `\|`、归一化换行为空格、`NULL` 显式输出、JSON 压单行），不触动 `export-conformance.json`；
  - 新增 `prepareClipboardExport(...)` 统一校验空数据、缺失 SQL 目标表名、行数上限与序列化后 UTF-8 字节上限，超限时返回结构化拒因（含真实行数与字节大小）以引导导出到文件；先红后绿补齐完整单测。
- [x] CP2 「导出结果」弹窗新增「复制到剪贴板」按钮（`c117940`，`ExportResultDialog.test.tsx` 5/5 + `catalog.test.ts` 20/20 + `tsc`/`eslint` 全绿）
  - 保留 `PREVIEW_ROWS = 3`（JSON 1 行）轻量预览不退化弹窗 DOM 性能，在底部「选择位置并导出」左侧新增「复制到剪贴板」按钮；
  - 复用当前非流式范围、选列、去重（`DISTINCT`）、格式、分隔符、NULL 写法、表头开关与 SQL 目标表配置，经 `prepareClipboardExport` 写入 `navigator.clipboard.writeText`，状态区反馈「已复制 N 行（X KB）」（截断结果明确标注已截断口径）；
  - 切换至流式范围（「整张表」或截断后的「完整结果」）时禁用按钮并附说明；一次性覆盖 `QueryResultScrollTable`、`TableDataViewer` 与 `LocalAnalyticsDialog` 三处入口，补齐单测与双语 `i18n` 文案。
- [x] CP3 查询结果与表数据工具栏新增「复制」快捷分割按钮（`d3f43d3`，`QueryResultScrollTable.test.tsx` 14/14 + `TableDataViewer.test.tsx` 17/17 + `catalog.test.ts` 20/20 + `tsc`/`eslint` 全绿）
  - 在 `QueryResultScrollTable` 工具栏「导出」按钮紧左侧新增「复制」分割按钮（共享组件 `ResultCopyButton`，Portal + 视口边界夹紧防 `overflow-clip` 裁切）：主点击一键复制**全部已查出结果**（`orderedSortedRows`，含列名 TSV，跨分页且尊重客户端筛选、排序与列顺序），原地短暂显示「已复制 N 行」反馈；
  - 旁侧下拉 `▾` 一键按格式复制全部结果：`TSV（含列名）`、`CSV（含列名）`、`JSON`、`Markdown 表格`，以及可识别表名时的 `INSERT SQL`（支持方向键、`Home`/`End`、`Esc` 回焦键盘导航）；
  - 在 `TableDataViewer` 工具栏同位置同步增加「复制」分割按钮，范围严格限定为**当前页可见列**（`visibleColumnNames` / `visibleRows`）并显式注明「当前页 N 行」；补齐两组件回归单测与 `i18n/catalog.test.ts` 占位符门禁。
- [x] CP4 实机渲染核验与全量质量闸门验收（`4c1678d`，Playwright 实机渲染核验 + `bun run lint` / `bun run typecheck` / `bun run test` 225/225 文件 2,544/2,544 用例全绿）
  - 启动真实 Vite 渲染并在 Playwright Chromium 中覆盖常规宽屏（`1280×860`）与半屏窄屏（`760×860`）、浅色/深色主题、中英双语、底部贴边菜单自动向上翻转、`ExportResultDialog` 复制反馈与流式范围禁用态及 10,001 行超限横幅，确认零字面 `{count}` 占位符；
  - 实机核验直接抓出两处单测未覆盖的真实界面缺陷并立即修复并复验：（1）`760px` 半屏窄宽下 `QueryResultScrollTable` 头部耗时文字与按钮重叠，改为 `flex-wrap` + `min-w-[12rem] overflow-hidden` 后宽屏保单排、窄屏整块折行不压字；（2）非点击路径打开弹窗时复制菜单残留于弹窗之上，降为 `z-40` 并监听外部 `focusin` 自动关闭。
- [x] CP5 查询结果与表数据网格列宽自由拖动与双击展开修复（`b3cab05`，WKWebView 命中区实测 + Playwright 拖拽/双击实测 + `columnWidths.test.ts` 44/44、`useResizableColumns.test.tsx` 6/6、`QueryResultScrollTable.test.tsx` 15/15、`TableDataViewer.test.tsx` 18/18、全量前端 226 文件 2,555 测试与 `vite build` 全绿）
  - 根因核验：表头分隔把手原仅 8px 且常驻透明（在 `#f6f7f9` 表头几乎不可见），冻结列共享 `z-30` 层叠上下文在 macOS WKWebView 下使相邻冻结列直接盖住前一列把手的右半边命中区（点击边界 `dx=0` 误触发列重排），且双击长列直接返回不做展开；
  - 修复落地：`ColumnResizeHandle` 扩至 `12px` 命中区、表头常驻浅竖线、悬停/拖动加粗高亮强调色、阻止 `mousedown` 冒泡、尾列贴内侧防越界；`TableDataViewer` 冻结列按序递减 `z-index`（`38..30`）；`useResizableColumns` 补指针捕获、全局 `col-resize` 光标锁、`Esc` 撤销、释放后吞合成 `click`、拖拽上限扩至 `2400px`、同名列独立去重键，以及双击长列按完整内容展开/再次双击恢复默认。

---

## v2.0 商业企业版 / Team 收费版规划（[`rfcs/team-enterprise-edition.md`](rfcs/team-enterprise-edition.md)，位于 `v1.4.0` 之后）

定位：面向企业的收费版本（聚焦**国产信创数据库 + 云数据库企业认证 + 私有部署团队治理与审计**）；**严禁在开源 MIT 主仓开长期分支或引入云账号/遥测**，商业能力统一通过独立私有仓库/crate + Cargo feature 与独立控制面服务接入。

- [x] ENT0 商业化前置核验：开源依赖许可证 `cargo-deny` 审计、双仓库私有 crate + Cargo feature 注入原型验证、明确首批商业化标杆场景（云库 IAM 包 vs 国产信创深度包）
  - 许可证白名单（`ENT-01` / `18e0280`）：新增 `src-tauri/deny.toml` 锁定允许列表并经 `cargo deny --offline --manifest-path src-tauri/Cargo.toml check --show-stats licenses` 验证（`--all-features` 846 活跃 / 887 解析 crate + 前端 267 包，0 GPL/AGPL/SSPL，仅 5 组 `MPL-2.0`），移除 `MPL-2.0` 反向验证以退出码 `4` 拒绝；首批锚点定为「国产信创深度包」并在独立私有仓 `dataomni-enterprise` 推进。
  - 双仓构建解耦与进程级身份隔离（`ENT-02` `4b87cb4`、`ENT-03` `4d657a3`，后于 PR `#119` 将 `build.rs` 守卫改为显式 `library-only` 特征并补 `main.rs` 编译门禁与 ACL 生成单测）：`lib.rs` 拆出 `configure_builder` / `run_with_context`、`build.rs` 以 `library-only` 特征隔离外部 library 嵌入、新增 `services/app_identity.rs` 收口 5 处硬编码并在离线模式下不加载 `tauri-plugin-updater` 且零发包短路更新检查；已在独立私有仓 `dataomni-enterprise`（`feat/mvp-foundation`）实测默认与 `--features odbc` 链接编译、离线零出网静态/运行态检查全绿，链接期 0 条 `duplicate symbol '__EMBED_INFO_PLIST'` 告警，开源侧全量前端（226 文件 2,557 测试）与三特性 Rust `clippy`/`test`（默认 553 / 无默认特性 535 + 隔离进程测试）全绿。
- [x] ENT1 开源核心最小扩展缝（仅在私有 crate 消费时落位）：窄接口 `CredentialProvider`、`PolicyGate`、`AuditSink`（开源默认零开销空实现，零行为变更）（PR `#111` / `02b3be8` 与 PR `#112` / `5d180cf`）
  - 动态凭据接缝（PR `#111` / `de20a46` + `02b3be8`）：新增进程级 `services/credential_provider.rs`（`CredentialProvider` trait + `OnceLock` 全局注册表），在 `ConnectionProfile::pool_key_via` 与 `ConnectionService` 中接入 `pool_identity` 与 `resolve`；未注册时零开销直通静态口令，附 `tests/credential_provider_isolation.rs` 隔离进程测试。
  - 策略门禁与审计接缝（PR `#112` / `6a743ac` + `5d180cf`）：新增进程级 `services/policy_gate.rs`（`PolicyGate` / `RowMasker`）与 `services/audit_sink.rs`（`AuditSink`），统一覆盖 GUI 命令（SQL/批量写/EXPLAIN/导入导出/备份/会话终止/AI/MongoDB/Redis/Neo4j/Elasticsearch）与无头 CLI/MCP；未注册时零分配零行为变更，附 `tests/governance_seam_isolation.rs` 隔离进程测试与 5/5 CI 全绿。
- [ ] ENT2 云数据库企业认证包（AWS RDS IAM / Azure Entra / GCP / 阿里云 RAM / Vault）+ 国产信创深度驱动包（OceanBase Oracle 模式 / GBase / 麒麟统信 arm64 离线签名包）与离线 Ed25519 企业 License
- [ ] ENT3 轻量私有部署团队控制面（`dataomni-server`）：SSO（OIDC / SAML / LDAP / 企微钉钉飞书）、集中连接目录与 RBAC、共享模板/业务语义词典、集中不可篡改审计日志
- [ ] ENT4 企业安全治理闭环：生产库变更审批流、查询与导出敏感列动态脱敏、AI / MCP 客户端强制策略下发与 SIEM 对接

---

## 「当前版本不做」的保留项与可执行重估条件

### 架构与性能重估门

- **R1 落盘兼容补充**：给设置或 `ssh_tunnel` 新增嵌套字段时，先在 `fixtures/on-disk-0.5/` 补样本再改。
- **QR2 前端分包**：主 JS 约 2.05 MB（gzip 605 KB），本地读取当前不拆；重估条件：三平台打包版实测冷启动慢且 Performance 确认 script evaluation 占首屏一半以上时，按独立工作区做 `React.lazy`。
- **PA1 单格大 BLOB 截断**：整行受 12 MB 上限保护，单格不截断（避免破坏 WHERE 行定位）；重估条件：有人报单格大 BLOB 卡顿或内存告警时，先测 50 MB `BYTEA` 峰值 RSS 再定「截断 + 禁编辑」。
- **v0.3 Windows ARM64 原生包**：当前靠系统转译跑 x64 包（且 Oracle 无 Windows ARM64 Instant Client）；重估条件：有 ARM Windows 用户反馈转译慢或装不上。
- **Windows 安装包本地随包分发 Microsoft VC++ DLL（`msvcp140.dll` / `vcruntime140.dll`）或内嵌 `vc_redist.x64.exe` 引导安装器**（2026-12-31 审计确认当前版本不做）：主程序已走 `+crt-static`（`/MT`）消除 `MSVCP140.dll` 依赖，仅延迟加载的 Oracle Instant Client 依赖 `VCRUNTIME140.dll`（且 `error.backend.oracleClientLoadFailed` 已明示安装引导，WinGet 清单已声明 `Microsoft.VCRedist.2015+.x64`）；WiX MSI 内嵌套 `msiexec` 会触发 1618 错误且自捆绑微软 DLL 会让应用承担安全补丁责任；重估条件：（1）`windows-latest` CI/发布构建在 `+crt-static` 下暴露不可解的 `LNK2038` 或运行时崩溃；或（2）收到 `>= 1` 例独立安装包 Windows 用户反馈连接 Oracle 报 `DPI-1047` / 缺 `VCRUNTIME140.dll`（或干净 Win11 VM 验收要求零前置直连 Oracle）时，改用发布构建从 `VCToolsRedistDir` 同目录随包拷贝微软原版 DLL（方案 B）。
- **5.4 带 Oracle 的 Linux AppImage 不发**：重估条件：AppImage 打包能排除 `instantclient` 目录不改 ELF。
- **每种数据库独立能力声明表**：重估条件：出现第一个前后端能力判断不一致的缺陷，届时做共用语料（仿 `fixtures/export-conformance.json`）。
- **用 `Box<dyn DatabaseDriver>` 取代 `SessionConnection`/`PoolRef` 枚举**（v1.3.3 审计确认不做）：静态枚举带来编译器穷尽检查、零堆分配、无痛访问方言原语；重估条件：新增一种数据库引擎在 `query_executor`+`commands` 中产生重复样板且出现外部动态插件机制（第 3 类独立驱动扩展诉求）时。
- **将 117 个 Tauri 命令合并为通用 RPC 分发器**（v1.3.3 审计确认不做）：当前按域清晰分组且保持端到端静态类型；重估条件：命令总数超过 180 且参数校验/鉴权出现无法靠 `EngineRegistries` 复用的跨命令样板时。
- **按行数盲拆高内聚大文件**（`schema_metadata.rs` / `explain.rs` / 各独立引擎文件 / `ConnectionForm.tsx` 等大弹窗，v1.3.3 审计确认不做）：重估条件：某文件在连续 30 次提交中因两个互不相干的功能方向产生合并冲突 ≥ 3 次时。
- **替换 Zustand / 重写 Feature 门禁 / 改动现有 5 处 `unsafe`**（v1.3.3 审计确认不做）：311 处订阅 0 裸调用、uninhabited enum 零成本、`unsafe` 均有充分 `SAFETY` 约束；重估条件：`cargo clippy` / Miri 或新增平台目标暴露真实违例时。
- **对话框返回路径的会话级路径令牌（dialog-brokered path token）**（`H5` 完成统一 `path_guard` 后作为下一档可选加固保留）：重估条件：需要进一步把渲染层受损面收紧到「零任意路径读写」或引入用户脚本/插件能力时。
- **导出弹窗预览框展开渲染全部行**（`CP0–CP4` 确认不做）：预览区含 `<HighlightedCode>` 语法高亮，全量渲染会让 DOM 节点暴增并拖慢大结果弹窗，搬运全量数据的职责由「复制到剪贴板」承担；重估条件：改用无高亮虚拟视口且实测 1,000 行渲染耗时 `< 50ms`，同时存在明确无法靠「复制到剪贴板」满足的弹窗内逐行审阅需求时。
- **流式查库直写系统剪贴板（整张表 / 截断后的完整查询）**（`CP0–CP4` 确认不做）：整表体量无界，硬塞系统剪贴板易触发 OOM 或粘贴板卡死；重估条件：收到明确反馈需要免落盘搬运超出剪贴板护栏的数据且完成三平台剪贴板大文本极限实测时。
- **引入 Rust 原生剪贴板插件或新 IPC 命令**（`CP0–CP4` 确认不做）：全仓库 20+ 处已统一走 `navigator.clipboard.writeText` 且数据已在前端内存；重估条件：在 macOS / Windows / Linux 打包版上出现可稳定复现的 `navigator.clipboard.writeText` 权限/失焦失败案例时。

### 方言、工作区与编辑器长尾重估门（触发条件均为「收到真实用户反馈」）

- **3.1 PostgreSQL 单表原生 `SHOW CREATE TABLE`**：批量重建导出已完成（`82e3e33`）；单表查看当前版本不做（可执行门：`services::schema_metadata::tests::postgres_has_no_ddl_query`）。
- **G2 JOIN / 表达式里的 `_bin` 列类型名**：单表裸列已按目录声明类型修正，复杂查询仍显驱动类型（值显示与编辑不受影响）；有人因此误判时评估 `[patch]` `sqlx-mysql`。
- **4.3 MongoDB 扩展项**：JS 语法多命令脚本（聚合导出 / `--jsonArray` / `collMod` 已转入 `v1.4.0` `EG4–EG5`；AWS IAM / LDAP / Kerberos 认证归入企业版云认证包 `ENT2`）。
- **4.3 Redis 扩展项**：RESP3 推送与 Pub/Sub（客户端证书 mTLS 已转入 `v1.4.0` `EG2`）。
- **5.1–5.3 界面与编辑器偏好保留项**：多结果集之间拖动分隔条、间距/字号/阴影 token 扩展、编辑器 Tab 宽度/自动换行/快捷键改键、Oracle 存储过程第二个隐式结果集——有人明确提出再做。
- **A8a 第三批命令行写操作**：只读 CLI 与只读 MCP 已完成；写操作按 `rfcs/agent-cli.md` §6 等明确场景再做。
- **其余长尾方言项**：Oracle 原生 JSON / VECTOR 直接解码（现有 `JSON_SERIALIZE` 绕法）、SQL Server 超 `9×10¹¹` 的 `money` 精度、Oracle Wallet TLS（转入 `EG0-E2` 实验评估）、A2b 整库结构导出。

## 明确不做 / 暂不优先（开源个人版主仓边界）

- 通用第三方插件或脚本扩展机制（同类诉求到第三个再谈机制）
- 开源个人版主仓引入云账号体系、遥测或中心化团队同步（商业团队与云认证能力统一通过独立私有 crate / 控制面推进，见 `rfcs/team-enterprise-edition.md`）
- AI 自动执行数据库写操作
- 大型 BI 仪表盘
