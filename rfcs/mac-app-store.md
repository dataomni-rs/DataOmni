# Mac App Store（MAS）沙盒构建变体设计说明

- **日期**：2026-12-30
- **状态**：已完成前置真沙盒实测（E1–E5）、`M3-1`–`M3-7` 全部落地与三特性全量门禁，并完成正式签名 `.pkg` 与 `xcrun altool --validate-app` 零错误预校验（`2027-01-01`），具备随时上传 App Store Connect 提审条件
- **关联路线**：[`rfcs/roadmap-1.3.md`](roadmap-1.3.md) `M3`、[`rfcs/auto-update.md`](auto-update.md)、[`rfcs/editions-and-branching.md`](editions-and-branching.md)

---

## 1. 背景、定位与不可逾越的红线

DataOmni 的独立分发版（官网签名公证 `.dmg` 与 `brew install --cask dataomni`）已完整覆盖专业开发者的所有场景：内置 Oracle Instant Client、直读 `~/.ssh`、调用本机 `pg_dump`/`mysqldump`/`mongodump`、提供 `dataomni cli` 与 `dataomni mcp` 无头接入，并支持 Ed25519 签名平滑更新。

Mac App Store（MAS）面向偏好通过系统商店一键安装与统一升级的 macOS 用户，是**可选增量分发渠道**。本方案严格遵守四条工程红线：

1. **绝不为 MAS 阉割独立 DMG / Homebrew 版**：所有沙盒妥协与裁剪一律收敛在独立的 Cargo feature `mas`（`--no-default-features --features ai,mas`）与独立的 `tauri.mas.conf.json` / `Entitlements.mas.plist` 后，默认构建行为 **100% 不变**。
2. **绝不突破单仓单主干**：沿用 `rfcs/editions-and-branching.md` 的一条 `main` 策略，不开长期 MAS 分支。
3. **绝不放宽既有安全防线**：`path_guard` 保留目录守卫、系统钥匙串零明文落盘、严格 CSP、生产只读护栏在 MAS 变体中全部原样生效。
4. **先实测后设计，不引入无证据抽象**：所有权限项、Bookmark 策略与写盘方案均以本机 macOS 真沙盒实测（§2）为唯一依据，且直接复用 `Cargo.lock` 既有 `objc2-foundation 0.3.2`，**零新增第三方 Rust 依赖**。

### 前置就绪项与当前外部证书状态

- **已就绪的代码前置**：
  - `M1`（`0f64974`）：`oracle` 已收进默认 Cargo feature，关闭后不编译链接 ODPI-C 且不打包闭源 Instant Client，同时不再需要 `com.apple.security.cs.disable-library-validation`；`odbc` 默认关闭；`compiled_drivers` 已支持前端自动隐藏未编入驱动。
  - `U2`（`1642fc0`）：官网双语隐私政策页 `https://dataomni.dev/privacy/` 与 `/zh/privacy/` 已上线（App Store Connect 必填）。
  - `connectionTransfer.ts`：导入/导出连接已完全走原生文件对话框，无任何扫描宿主主目录或第三方软件配置目录的行为。
- **当前本机证书与签名状态**：
  - 本机钥匙串已就绪 `Developer ID Application`、`Apple Distribution` 与 `3rd Party Mac Developer Installer`（Team `PGX36YNATP`）全部证书，并已获取匹配 `com.dataomni.app` 的 `Mac App Store Connect` 描述文件与 App Store Connect macOS 应用条目；
  - `scripts/build-mas.sh --pkg` 已自动校验描述文件（macOS 平台、非开发/Ad-Hoc、未过期、App ID 与 `tauri.conf.json` 一致）并将 `com.apple.application-identifier` 与 `com.apple.developer.team-identifier` 注入临时 entitlements 参与正式签名（非 `--pkg` 本地沙盒试跑不变），已产出 `DataOmni_1.4.3_mas.pkg`（37 MB）并通过 `codesign --verify --deep --strict`、`pkgutil --check-signature` 与 Apple `xcrun altool --validate-app`（`VERIFY SUCCEEDED with no errors`）。

---

## 2. 真机 macOS App Sandbox 前置实测（E1–E5）

在动手写任何实现代码前，于本机 **macOS 27.3（Build 26C62，arm64）** 构造最小真实 `.app` 探针（`CFBundleIdentifier = com.dataomni.sandboxprobe`，声明 `CFBundleDocumentTypes` 与 `NSIsRelatedItemType`，使用真实 `Developer ID Application` 证书 + `--options runtime` + 真实 `com.apple.security.app-sandbox` 签名并跨进程重启运行），对五项关键假设逐一做正反向实测：

| 实验 | 验证问题 | 权限配置 | 实测结果（原文摘要） | 工程拍板 |
| --- | --- | --- | --- | --- |
| **E1：容器隔离与主目录重定向** | `app-sandbox` 开启后 `HOME`、配置目录及读宿主文件是否真实受限 | 生产 MAS 5 项权限（无临时例外） | `HOME` 与 `NSHomeDirectory()` 均重定向至 `~/Library/Containers/<id>/Data`；`ApplicationSupport` 位于容器内；直接读 `/Users/hal/.ssh/known_hosts` 与容器外 `.sqlite` / 私钥全部报 **`ERR(errno=1: Operation not permitted)`** | 反向门成立：真实内核沙盒已生效；宿主 `~/.ssh/known_hosts` 不可直读，MAS 必须将 `known_hosts` 迁入容器 `<app_config_dir>` |
| **E2：本机回环 TCP `bind` 是否需要 `network.server`** | `ssh_tunnel.rs` 与 `opengauss_relay.rs` 仅绑定 `127.0.0.1:0`，只配 `network.client` 够不够？ | Pass 1：仅 `app-sandbox` + `network.client`<br>Pass 2：增加 `network.server` | Pass 1：`bind(127.0.0.1:0)` 报 **`bind_ERR(errno=1: Operation not permitted)`**<br>Pass 2：`bind` + `listen` + `connect` + 收发全通 **`OK(port=60979, recv=ping)`** | **`com.apple.security.network.server` 实证必需**；App Review 审核备注如实说明仅用于本地回环 `127.0.0.1:0` SSH 端口转发与 openGauss 认证中继，绝不监听外部网卡 |
| **E3：钥匙串原生 API 与外部子进程** | 沙盒内 `Security.framework`（`keyring` 底层）能否正常增删改查？Homebrew 外部工具能否调用？ | 生产 MAS 5 项权限 | `SecItemAdd`/`CopyMatching`/`Update`/`Delete` 返回 **`OK(add=0, read=match, update=0, delete=0)`**；调用 `/opt/homebrew/bin/pg_dump` 与 `duckdb` 均报 **`NSCocoaErrorDomain Code=4 (doesn't exist)`** | `keyring` 原生钥匙串在沙盒内开箱即用，MAS 下移除 `/usr/bin/security` 回退；外部 CLI 备份（`pg_dump`/`mysqldump`/`mongodump`）在沙盒内物理不可用，只保留内置 SQLite/DuckDB 备份并清晰提示边界 |
| **E4：单文件 vs 目录 Security-Scoped Bookmark（跨进程重启 + SQLite WAL/DELETE + DuckDB `.wal`）** | 跨重启恢复单文件 Bookmark 后，SQLite（`sqlx` 默认 `PRAGMA journal_mode=WAL`）与 DuckDB 能否读写？`NSFilePresenter` Related Items 能否替代目录授权？ | Pass 3 写入 4 份 App-Scoped Bookmark；Pass 4 摘除所有临时例外、仅保留生产 MAS 权限重启恢复 | 1. 恢复前反向门：直接访问全部报 `EPERM`；<br>2. **单文件私钥 Bookmark**：`started=true stale=false bytes=87` 全通；<br>3. **单文件 SQLite Bookmark**：`ro_select` 仅对非 WAL 库可行；**`PRAGMA journal_mode=WAL`（`sqlx` 连接默认动作）报 `(14, unable to open database file)`**；`DELETE` 模式 `INSERT` 报 `(14)`；**已有 `-wal`/`-shm` 的 `prewal.sqlite` 连 `ro_select` 都报 `(23, authorization denied)`**；同目录创建 `sample.duckdb.wal` 报 `EPERM`；<br>4. **`NSFilePresenter` + `NSFileCoordinator` 多意图协同**：仅在闭包持锁期间 `pragma_wal`/`INSERT` 临时通过，退出闭包即失效，且依赖 `Info.plist` 静态穷举扩展名（无法覆盖 `.db3`/无扩展名/DuckDB `.tmp` 目录，且长连接池长期持有协调器锁会死锁 Finder/iCloud）；<br>5. **父目录 Bookmark**：`ro_select`、`rw_select`、`PRAGMA journal_mode=WAL` + `INSERT`、`DELETE` + `INSERT`、DuckDB `.wal` 伴生文件创建 **100% 全绿** | **拍板双层 Bookmark 策略**：<br>- **SSH 私钥 / TLS 证书**：单文件 Bookmark（零额外弹窗）；<br>- **SQLite / DuckDB**：父目录 Bookmark（唯一兼容 `sqlx` 默认 WAL、已有 WAL 库、任意扩展名与 DuckDB `.wal`/`.tmp` 且不阻塞 `NSFileCoordinator` 的可靠形态） |
| **E5：单文件保存目标与同目录 `.part` 原子写盘** | 用户经 `NSSavePanel` 选定单个保存文件后，`parent.exists()` 与写旁侧 `<target>.part` + `rename` 能否工作？ | Pass 4 单文件 Bookmark 授权下实测 | `stat(parentPath)` 返回 **`OK (fmExists=true)`**；创建同目录 `<target>.part` 报 **`ERR(errno=1: Operation not permitted)`**；容器 `NSTemporaryDirectory()`（`.../Data/tmp/`）写入 **`OK`** | **高价值排雷**：`file_commands.rs` 的 `parent.exists()` 无需改动，但后端 **5 处面向用户保存目标的 `.part` 原子写盘**（`export_writer.rs`、`mongodb.rs`、`local_analytics/export.rs`、`backup.rs`、`connection_commands.rs`）在 MAS 单文件 `save()` 下必报 `EPERM`，必须做沙盒兼容写盘 |

> 清理核验：实验结束后已删除临时容器 `/Users/hal/Library/Containers/com.dataomni.sandboxprobe`，宿主环境零残留。

---

## 3. 架构设计与六项核心改造

### 3.1 构建变体、Entitlements 与更新合规（`M3-1`）

1. **Cargo feature `mas`（`src-tauri/Cargo.toml`）**：
   - 新增默认关闭的 `mas = []` 特性；MAS 发行构建命令采用 `--no-default-features --features ai,mas`（显式关闭 `oracle` 与 `odbc`，按需保留或关闭 `ai`）。
   - 在 `src-tauri/src/lib.rs` 中，当 `cfg!(feature = "mas")` 时：
     - **不注册** `tauri_plugin_updater` 插件；
     - 在 `app_commands.rs` 新增 `InstallChannel::MacAppStore`（当 `cfg!(feature = "mas")` 时无条件返回该渠道，不探测 `/opt/homebrew/Caskroom`）；
     - `latest_release`、`check_app_update`、`download_app_update`、`install_app_update` 与 `supports_in_app_update()` 在 `cfg!(feature = "mas")` 下全部短路禁用（零公网更新请求，满足 Apple Guideline 2.4.5(iv) 禁止应用内检查或提示外部更新）。
   - 前端 `UpdateNotice.tsx` 与 `AboutSection.tsx`：当 `install_channel` 返回 `macAppStore` 时，完全跳过版本检查逻辑并隐藏设置页「自动检查更新」勾选框（MAS 更新完全由系统 App Store 管理）。
2. **权限文件与 Bundle 配置**：
   - 新增 `src-tauri/Entitlements.mas.plist`（**严格 5 项权限，不含 `disable-library-validation`，亦不需要 Electron 式的 `Entitlements.mas.inherit.plist`**——经核查 DataOmni 打包产物仅有单一 Rust Mach-O 可执行文件 `Contents/MacOS/dataomni`，使用系统 `WKWebView`，无任何嵌入式 Helper `.app` 子进程）：
     - `com.apple.security.app-sandbox = true`
     - `com.apple.security.network.client = true`（直连用户指定的数据库服务器及可选 AI 接口）
     - `com.apple.security.network.server = true`（仅绑定 `127.0.0.1:0` 本机回环端口，供 SSH 隧道与 openGauss 认证中继，E2 实证必需）
     - `com.apple.security.files.user-selected.read-write = true`（读写用户经原生打开/保存面板选中的数据库、脚本、导出与密钥文件）
     - `com.apple.security.files.bookmarks.app-scope = true`（跨重启恢复已保存的本地 SQLite/DuckDB/SSH/TLS 文件访问权限）
   - 新增 `src-tauri/Info.plist`（Tauri v2 自动合并至 `Contents/Info.plist`，对非 MAS 构建同样完全合法无害）：
     - `ITSAppUsesNonExemptEncryption = false`（仅使用标准 HTTPS/TLS/SSH 协议连接用户数据库，符合 Apple 出口合规豁免，免每次提交手动填表）。
   - 新增 `src-tauri/tauri.mas.conf.json`（与 `tauri.conf.json` 叠加使用）：
     - `"plugins": { "updater": null }`（从 MAS 包体元数据中彻底移除更新端点与公钥）；
     - `"bundle": { "targets": ["app"], "macOS": { "entitlements": "Entitlements.mas.plist", "hardenedRuntime": true } }`；
     - 配套 `scripts/build-mas.sh` 支持在本地用 `Apple Development` / `Developer ID` 做真沙盒 `.app` 试跑，以及传入 `APPLE_DISTRIBUTION_IDENTITY` + `APPLE_INSTALLER_IDENTITY` + `MAS_PROVISIONING_PROFILE` 后产出已签名、可提交 App Store Connect 的 `.pkg`。

### 3.2 双层 Security-Scoped Bookmarks 持久化与目录授权（`M3-2`）

基于 `Cargo.lock` 已存在的 `objc2-foundation 0.3.2`（无需新增任何外部 crate），新增轻量模块 `src-tauri/src/services/sandbox_bookmarks.rs`（非 `all(target_os = "macos", feature = "mas")` 平台编译为空操作 stub，对非 MAS 构建零开销）：

1. **存储格式**：保存在 `<app_config_dir>/sandbox-bookmarks.json`（按规范化绝对路径索引 base64 编码的 App-Scoped Bookmark 字节与作用域类型 `file` / `directory`），原子写盘（位于容器内，`.part` + `rename` 天然可行）。
2. **两类受管资源与授权流**：
   - **单文件资源（`scope = file`）**：SSH `private_key_path`、TLS `ca_certificate_path` / `client_certificate_path` / `client_key_path`。用户在 `ConnectionForm` 通过文件选择器选定后，前端调用受控命令 `register_sandbox_bookmark(path, scope: "file")`，后端在 Powerbox 授权仍有效的当下立即生成并持久化 Bookmark。
   - **目录资源（`scope = directory`）**：SQLite 与 DuckDB 库文件。
     - 若文件位于应用容器内（如内置示例库）或其任一祖先目录已持有有效目录 Bookmark → **零二次弹窗，直接复用**；
     - 否则前端弹出清晰中文/英文说明，随后调用 `open({ directory: true, defaultPath: parentDir })` 预定位到目标文件所在文件夹，用户一次点击「授权 / 打开」后调用 `register_sandbox_bookmark(dirPath, scope: "directory")` 持久保存（该目录下后续所有 SQLite/DuckDB 库均自动覆盖，不再重复打扰）。
3. **生命周期与句柄回收**：
   - 进程内维护 `SandboxAccessGuard` 引用计数表：对某条路径或覆盖它的祖先目录首次 `startAccessingSecurityScopedResource()` 时计数 `+1`，连接关闭/池移除/临时读取结束时 Drop 计数 `-1`，归零才调用 `stopAccessingSecurityScopedResource()`，防止 macOS 单进程安全作用域槽位泄漏。
   - 若解析返回 `isStale = true` 且 `startAccessing` 成功，立即刷新写回最新 Bookmark 字节。
   - 若重启后解析失败或尚未授权（例如手动手输路径或系统重置权限），返回统一结构化错误码 `DATAOMNI_SANDBOX_ACCESS_REQUIRED`（附目标路径与建议授权粒度 `file` / `directory`），前端错误条与 `ConnectionForm` 直接渲染一键「重新授权」按钮，避免暴露晦涩的 SQLite `(14)` / `(23)` 报错。
4. **删除清理**：用户删除连接且不再有其他连接引用同一路径/目录时，清理无主 Bookmark 条目。

### 3.3 沙盒内写盘与备份兼容（`M3-3`）

针对 E5 实测暴露的 `single_grant_sibling_part: EPERM`，在 `src-tauri/src/services/` 下沉淀一个极薄内部辅助（仅当 `cfg!(feature = "mas")` 或按策略分流，非 MAS 路径 **逐字节不变**）：

1. **单次/中小型写盘（先暂存容器 `temp_dir`，完成后覆盖目标）**：
   - `commands/connection_commands.rs` `export_connections`；
   - `services/local_analytics/export.rs` `export_parquet_from_session`；
   - `services/backup.rs` `backup_embedded` 的 SQLite `VACUUM INTO`（同时自然绕开 SQLite `VACUUM INTO` 不允许目标文件已存在的问题：`NSSavePanel` 选定覆盖旧文件后，先 `VACUUM INTO` 到容器临时文件，成功后再写回目标文件，失败则旧文件毫发无损）。
2. **流式大文件导出（零磁盘翻倍）**：
   - `services/export_writer.rs` 与 `services/mongodb.rs`：先按原逻辑尝试创建 `<target>.part`（容器内或已授目录权限下照常走原子改名）；在 `cfg!(feature = "mas")` 下若 `File::create(&part_path)` 命中 `PermissionDenied`，平滑回落为直接打开 `target` 写入（Powerbox 已授权 `target` 本身），并在用户取消或写入中途失败时删除未完成文件（若写前目标原本不存在）。
3. **DuckDB `EXPORT DATABASE` 目录备份**：
   - 在 `src/utils/databaseBackup.ts` 中，当 `installChannel === 'macAppStore'` 且目标为 DuckDB 时，改用 `open({ directory: true })` 选择父目录并拼接默认备份子目录名（`<chosenDir>/<base>-backup-<stamp>`），使目录创建与 `.part` 重命名全部落在已授权父目录内，无需任何降级。
4. **外部 CLI 备份工具边界**：
   - `services/backup.rs` `backup_with_tool` 在 `cfg!(feature = "mas")` 下直接返回结构化错误码 `DATAOMNI_BACKUP_SANDBOX_UNAVAILABLE`；前端 `backupSupported` 在 MAS 模式下仅对嵌入式库（SQLite / DuckDB）启用备份入口，并在连接信息页给出清晰简短的沙盒说明（提示如需 `pg_dump` / `mysqldump` / `mongodump` 可使用官网独立版）。

### 3.4 容器化 SSH `known_hosts` 与主机指纹信任闭环（`M3-4`）

1. **路径路由（`services/ssh_tunnel.rs`）**：
   - 非 MAS 构建照旧使用 `~/.ssh/known_hosts`；
   - `cfg!(feature = "mas")` 下 `default_known_hosts()` 返回 `<app_config_dir>/known_hosts`（若文件尚未存在，视为零已知主机而非读取报错，使首次连接干净命中 `HostKeyUnknown` 并带出服务端真实 SHA-256 指纹）。
2. **受控一键信任（防 TOCTOU 与任意写入）**：
   - 新增 Tauri 命令 `trust_ssh_host_key(config, expected_fingerprint)`（仅接受已保存或当前表单 SSH 配置与前端展示给用户的 `SHA256:...` 指纹）：后端重新与目标跳板机完成仅限密钥交换的轻量握手，**校验对端公钥指纹与 `expected_fingerprint` 逐字节一致**后，以标准 OpenSSH `known_hosts` 行格式（`[host]:port keytype base64`）原子追加至容器 `known_hosts`（若同主机已有旧键且不匹配则**拒绝覆盖**，严守防中间人降级原则）。
   - 前端 `ConnectionForm` 与连接报错区在遇到 `DATAOMNI_SSH_HOST_UNKNOWN`（且处于 MAS 模式）时，展示清晰指纹并提供「核对无误，信任此主机」按钮与「导入已有 `known_hosts`」辅助入口（通过文件选择器读取后仅复制合法公钥行进容器 `known_hosts`）。

### 3.5 沙盒边界收敛与 Keychain 清洁（`M3-5`）

1. **`services/connection_service.rs`**：`cfg!(feature = "mas")` 下不触发 `/usr/bin/security` 子进程回退（E3 实证原生 Security.framework CRUD 正常，且 App Store 正式签名跨版本稳定不变，不产生 `-25244`）。
2. **`AgentCliSection.tsx` & `ConnectionForm.tsx`**：
   - 当 `installChannel === 'macAppStore'` 时，设置页「命令行与 Agent」小节不展示无法在沙盒外执行的终端路径/Claude Code 命令与「开放只读访问」开关，改为简明说明（Mac App Store 沙盒版限制外部进程与包内 CLI/MCP 互通，如需 CLI / MCP 可从官网安装独立版），同时在 `ConnectionForm` 隐藏 MAS 不可用的 Agent 访问勾选，避免让审核员或用户走入死路。
3. **`diagnostics` 命令**：新增 `install_channel` 字段（或前端复用 `install_channel`），便于报缺陷时一眼区分 MAS 沙盒版与独立版。

### 3.6 内置一键示例 SQLite 数据库（`M3-6`，同时服务开源社区与 App Review 2.1）

App Store Review Guideline 2.1 要求审核员在无需自行架设外部数据库服务器的前提下，就能完整体验应用的核心工作台能力；同时社区版新用户第一次打开 DataOmni 也常希望能先试一手。

1. **生成位置与方式**：
   - 新增后端命令 `ensure_demo_database()`（所有版本可用，不限于 MAS），在 `<app_config_dir>/demo/dataomni-demo.sqlite` 幂等创建一份预置关系示例库（位于应用数据目录内，MAS 沙盒下天然具备完整读写及 WAL 权限，**零额外目录弹窗**），同时自动创建/复用一条名为 `Demo Store (SQLite)`（中文 `示例商店（SQLite）`）的 `DEV` 环境连接配置。
   - 若用户改乱了示例库，提供幂等重置能力（重新生成全新副本）。
2. **示例数据设计（小而完整，< 120 KB）**：
   - 4 张含主外键约束与复合索引的关联表：`customers`（30 行）、`products`（24 行）、`orders`（120 行，覆盖跨月时间序列与多种状态枚举）、`order_items`（~260 行，含单价、数量、折扣数值分布与少量可控空值/异常值以展示画像检测）+ 1 个只读汇总视图 `v_monthly_revenue`；
   - 一键打开后即可无门槛体验：对象树、表浏览与行内编辑、SQL 补全与查询、`EXPLAIN QUERY PLAN`、ER 图与外键导航、DuckDB 列画像/相关性矩阵/原生 SVG 图表、CSV/JSON/Parquet 导出与 SQLite 备份。
3. **前端入口**：在 `WelcomeScreen.tsx` 底部操作区新增轻量的「打开示例数据库」按钮（不喧宾夺主，有连接/无连接均一键可用）。

---

## 4. 任务拆解与验收计划（`M3-1`–`M3-6`）

| 编号 | 任务 | 核心改动面 | 验收门禁（先红后绿） |
| --- | --- | --- | --- |
| **M3-1** | `mas` Cargo feature、`Entitlements.mas.plist`、`Info.plist`、`tauri.mas.conf.json`、`InstallChannel::MacAppStore` 与更新静音 | `Cargo.toml`、`lib.rs`、`app_commands.rs`、`UpdateNotice.tsx`、`AboutSection.tsx`、`scripts/build-mas.sh` | `cargo clippy --no-default-features --features ai,mas --all-targets -- -D warnings` 与双特性单测全绿；反向测试断言 `mas` 下 `install_channel == MacAppStore`、`latest_release` / `supports_in_app_update` 短路且不发包；`UpdateNotice`/`AboutSection` 单测验证 MAS 下隐藏更新 UI |
| **M3-2** | 双层 Security-Scoped Bookmarks（`objc2-foundation`）与目录授权闭环 | `services/sandbox_bookmarks.rs`、`connection_commands.rs`、`ConnectionForm.tsx`、`useProfileConnector.ts`、`describeError.ts`、i18n | Rust 路径匹配/祖先目录覆盖/引用计数/持久化往返单测全绿；本机真 `app-sandbox` `.app` 实测跨重启读写容器外 WAL SQLite、DuckDB 与 SSH 私钥全通，未授权路径返回 `DATAOMNI_SANDBOX_ACCESS_REQUIRED` 并可一键重授权 |
| **M3-3** | 沙盒原子写盘与备份兼容 | `services/{export_writer,mongodb,backup}.rs`、`local_analytics/export.rs`、`connection_commands.rs`、`databaseBackup.ts` | 单测覆盖容器暂存写回失败不破坏原文件、`.part` 遇 `PermissionDenied` 回落直写且取消不留残片、`mas` 下 `backup_with_tool` 返回 `DATAOMNI_BACKUP_SANDBOX_UNAVAILABLE`；真 `app-sandbox` `.app` 实测 CSV/JSON/Parquet 导出、连接导出与 SQLite/DuckDB 备份全通 |
| **M3-4** | 容器化 SSH `known_hosts` 与受控一键指纹信任 | `services/ssh_tunnel.rs`、`connection_commands.rs`、`ConnectionForm.tsx`、`useProfileConnector.ts`、i18n | 反向单测验证指纹不匹配时拒绝写入、同主机公钥变更（MITM）时拒绝覆盖；合法指纹写入后二次握手通过；支持导入已有 `known_hosts` |
| **M3-5** | 沙盒边界收敛（Keychain 去 `/usr/bin/security`、CLI/MCP 边界提示、`diagnostics`） | `services/connection_service.rs`、`AgentCliSection.tsx`、`ConnectionForm.tsx`、`app_commands.rs`、i18n | 前端单测验证 MAS 下隐藏外部 CLI/MCP 接入命令并展示清晰引导，独立版零变化；WKWebView 实机深浅色/中英双语渲染无溢出错位 |
| **M3-6** | 内置一键示例 SQLite 库（社区版 + MAS 共享） | `services/demo_database.rs`、`connection_commands.rs`、`WelcomeScreen.tsx`、i18n | Rust 单测验证幂等生成、外键完整性、可查询/可 `EXPLAIN`/可 `VACUUM INTO`；真 `app-sandbox` `.app` 首次启动点击按钮 1 秒进入示例库，走通浏览、编辑、SQL、ER 图、DuckDB 画像与 SVG 图表全链路 |

### 最终上架前人工步骤（待代码验收通过且决定提审时由开发者执行）

1. 在 Apple Developer Portal 创建/下载 `Apple Distribution` 证书、`3rd Party Mac Developer Installer` 证书与匹配 `com.dataomni.app` 的 Mac App Store Provisioning Profile；
2. 在 App Store Connect 填写隐私政策 URL（`https://dataomni.dev/privacy/`）、分类（Developer Tools）、出口合规（已声明 `ITSAppUsesNonExemptEncryption = false`）及审核备注（说明 `network.server` 仅用于本地 `127.0.0.1` SSH 隧道/认证中继，并指引点击「打开示例数据库」体验全功能）；
3. 运行 `scripts/build-mas.sh --pkg` 生成已签名 `.pkg`，通过 `xcrun altool --validate-app` / Transporter 验证并提交审核。

---

## 5. 当前不做（及可执行重估条件）

| 明确不做 | 为什么不做 | 可执行的重估条件 |
| --- | --- | --- |
| 编写 `Entitlements.mas.inherit.plist` | DataOmni 是 Tauri 单 Mach-O 产物，使用系统 `WKWebView`，无任何嵌入式子进程或 Helper `.app` | 未来在 `Contents/MacOS` 或 `Contents/Helpers` 内嵌独立子可执行文件时 |
| 用 `NSFilePresenter` Related Items 替代目录 Bookmark | E4 实测证实其仅在 `NSFileCoordinator` 持锁闭包内短暂生效，无法支撑长生命周期 SQLite/DuckDB 连接池，且无法覆盖任意扩展名与 DuckDB `.tmp` 目录 | 仅当 Apple 在新 macOS SDK 中提供不依赖持久协调锁且支持通配伴生文件的官方 API 时 |
| MAS 版内嵌外部 `pg_dump` / `mysqldump` / `mongodump` 二进制 | 会引入许可证合规风险（PostgreSQL/GPL/SSPL）、显著膨胀体积（> 100 MB）且需为每个子二进制做全套 MAS 重签名与沙盒继承验证 | 收到明确 MAS 商业诉求并完成逐个工具许可证与架构评审时 |
| iCloud Drive / CloudKit 跨设备同步连接配置 | 超出 `M3` 沙盒上架目标，且与「零云端、本地优先」安全定位相悖 | 另立独立 RFC 并确保端到端用户自持密钥加密后 |
| 为 MAS 改变官网 DMG / Homebrew 行为 | 核心红线：专业开发者的独立分发版必须 100% 保留 Oracle、直读 `~/.ssh`、CLI/MCP 与签名更新 | 不重估 |
