# RFC：DataOmni Enterprise / Team 商业收费版架构与产品路线规划（`ENT0–ENT4`）

- **状态**：`ENT0` 前置审计与 `ENT1` 开源最小接缝均已合入 `main`（2026-12-30，PR `#110` / `#111` / `#112`），商业能力在独立私有仓库 `dataomni-enterprise` 推进，开源主仓零商业逻辑与零行为变更
- **定位**：在**完整保留 DataOmni 开源个人版（MIT、零遥测、无云账号、凭据不出本机）**的前提下，面向政企、信创与云原生研发团队构建可收费的 **DataOmni Team / Enterprise** 版本，核心聚焦三大高付费意愿场景：**国产信创数据库深度支持、云数据库企业级认证与接入、团队协同治理与安全审计**。

> **ENT0 实测记录（2026-12-29）**：
> - **依赖许可证审计**：使用 `cargo-deny 0.22.3` 对 `src-tauri/Cargo.toml` 全特性（`--all-features`，含 `ai` / `oracle` / `odbc`，解析 887 crates、活跃校验 846 crates）及前端 `node_modules`（267 包）完成全量审计，**0 个 GPL / AGPL / SSPL 依赖**；Rust 侧仅 Tauri/WebView 链路存在 5 组文件级弱传染 `MPL-2.0` crate（`cssparser`、`cssparser-macros`、`dtoa-short`、`option-ext`、`selectors`），已在 `src-tauri/deny.toml` 固化白名单（反向验证移除 `MPL-2.0` 时 `cargo deny check licenses` 以退出码 `4` 精准失败）。
> - **首批商业化锚点与双仓接缝**：确定「方案 A（同核共版本、独立发行）」与首个标杆场景「国产信创深度包」，私有仓库位于独立目录 `dataomni-enterprise`；开源主仓仅提供最小 Tauri 上下文解耦（`configure_builder` / `run_with_context`）、构建脚本 `CARGO_PRIMARY_PACKAGE` 守卫与进程级 `AppIdentity`（含公网更新检查物理开关），零商业逻辑与付费墙。已在 `dataomni-enterprise` 实测链接构建、无头离线 CLI/MCP 烟测与 `plugin:enterprise` 验签全绿，链接期 0 条 `duplicate symbol '__EMBED_INFO_PLIST'` 告警。

---

## 1. 核心架构红线（不可违背）

严格承接 [`rfcs/editions-and-branching.md`](editions-and-branching.md) §0 与 §5，并坚守 `dataomni.dev/privacy/` 的公开隐私承诺：

1. **绝不开长期代码分支（No Long-Lived Fork）**：
   - 开源个人版始终维护唯一 `main`（MIT 协议）；
   - 商业企业版作为一个**独立私有仓库（`dataomni-enterprise`）**存在，通过 Cargo path/git 私有 crate + Cargo feature（如 `enterprise`）组合编译进安装包，或以独立企业构建入口复用开源核心 crate；
   - 开源主仓**不引入**云账号登录、中心化遥测、许可证强校验或任何闭源二进制依赖，确保社区构建 `--no-default-features` 依然能自证零出网。
2. **数据面直连、控制面可私有部署**：
   - 企业客户的真实数据库数据仍走客户端直连（或企业内网堡垒机/SSH 隧道），不经过任何 DataOmni 官方云中转；
   - 团队治理控制面（`dataomni-server`）支持客户**全离线单二进制 / Docker / Kubernetes 私有化部署**，完全适配金融、政企、信创内网。
3. **统一版本号、清晰发行包命名**：
   - 开源个人版与商业版共享核心主版本号（如 `v2.0.0`），通过包名与「关于」页区分（如 `DataOmni-Enterprise_2.0.0_aarch64.dmg`、`DataOmni-Enterprise-Kylin_2.0.0_arm64.deb`）。

---

## 2. 商业化价值主张与三大能力柱

个人版已覆盖 12+ 引擎的日常查询、编辑、分析、AI 辅助与只读 MCP。企业愿意为收费版买单的不是「多一个按钮」，而是解决**三大真实企业痛点**：

### 支柱一：国产信创数据库深度包（Enterprise Domestic Pack）

政企与金融客户采购桌面端的核心刚需是**国产数据库稳定直连 + 信创操作系统原生运行 + 内网合规**：

| 方向 | 具体交付能力 | 与开源个人版的边界 |
| --- | --- | --- |
| **国产专有库深度矩阵** | 达梦 DM8 全功能增强（含企业级免手工配驱动封装 / 集群读写分离）、**OceanBase Oracle 模式**、**GBase 8s / 8a**、**神通 Oscar**、**瀚高 HighGo**、**华为云 GaussDB（分布式 / 集中式）**、**人大金仓 KingbaseES Oracle 模式** | 开源版保留 PG/MySQL 兼容模式 + BYO `odbc` 基础接入；商业版提供专有协议/Oracle 兼容模式深度适配、企业级 ODBC/C-API 封装与 SLA 保障 |
| **国密与内网安全合规** | **国密 TLS（TLCP / SM2 / SM3 / SM4）**连接支持、国密 SM4 本地配置加密、默认关闭 `ai` feature 的**离线零出网合规发行包**（附可验证构建清单 SBOM） | 开源版提供 openGauss SM3 认证与 `--no-default-features` 构建能力；商业版提供完整国密传输栈与合规证明产物 |
| **信创操作系统原生发行包** | 银河麒麟（Kylin V10）/ 统信 UOS（`linux/arm64`、`linux/x86_64`，并按实机实验评估 `LoongArch64`）的 `.deb` / `.rpm` 原生签名安装包与离线升级包 | 开源版官方 CI 覆盖 macOS ARM64、Windows x64、Ubuntu x86_64 |

### 支柱二：云数据库企业认证与托管接入包（Enterprise Cloud Pack）

中大型互联网、出海与云原生团队的核心痛点是**静态长效数据库密码被安全团队禁止**，必须走云厂商动态 IAM / 临时令牌与资产自动发现：

| 云生态 | 企业认证与托管能力 |
| --- | --- |
| **AWS** | RDS / Aurora IAM Auth Token 自动签发与静默续期（支持 SSO / AssumeRole / Profile）、AWS Secrets Manager 凭据拉取、MongoDB Atlas AWS IAM 认证、ElastiCache IAM 认证、Redshift Serverless / Data API |
| **阿里云 / 腾讯云 / 华为云** | 阿里云 PolarDB / RDS RAM 临时凭证与资产目录同步、OceanBase Cloud、腾讯云 TDSQL / CAM 认证、华为云 GaussDB IAM 接入 |
| **Azure / GCP** | Azure SQL / PostgreSQL / MySQL **Entra ID (AAD)** OAuth Token 登录、GCP Cloud SQL Auth Proxy / IAM 认证、BigQuery / Snowflake（HTTP / Arrow 协议） |
| **统一动态凭据生命周期** | 令牌过期自动刷新、零明文长期落盘、支持配合企业 Vault（HashiCorp Vault Dynamic DB Secrets）动态签发短效只读/读写账号 |

### 支柱三：企业团队协作与安全治理（Team Governance & Control Plane）

让 DBA、安全团队与研发团队能统一管理成百上千个数据库资产：

1. **轻量私有部署控制面（`dataomni-server`，Rust + PostgreSQL/SQLite）**：
   - **企业身份认证（SSO）**：OIDC、SAML 2.0、LDAP / Active Directory、企业微信 / 钉钉 / 飞书扫码登录；
   - **集中连接目录与 RBAC**：按部门/项目/环境（DEV / TEST / STAGING / PROD）下发连接清单，成员无需知道数据库真实密码（配合 Vault / 服务端短效凭证或堡垒机通道）；
   - **共享资产同步**：团队共享 SQL 查询模板库、表/列业务语义词典（`semantics/*.md`，反哺 AI 与只读 MCP Agent）、常用分析脚本。
2. **客户端强制安全策略（Policy Gate）**：
   - 管理员下发不可绕过的客户端策略：生产库强制只读、查询行数/超时硬上限、禁止导出或导出强制脱敏（手机号/身份证/银行卡/邮箱按列语义自动掩码）、禁止/管控 AI 外发端点（仅允许企业自建内网大模型）；
   - **生产库变更审批流（工单闭环）**：开发在桌面端提交 DDL/DML 变更草案 → 推送至控制面 / 企微飞书钉钉审批 → DBA 审批通过后生成一次性带哈希校验的执行令牌，客户端核验令牌后执行并回传结果。
3. **集中不可篡改审计与合规（Audit & SIEM）**：
   - 全量记录连接人、来源设备、目标实例、SQL 摘要/执行类型、影响行数、导出行数、MCP/CLI Agent 调用记录；
   - 审计日志签名防篡改，支持按 Webhook / Syslog / OpenTelemetry / JSONL 推送至企业 SIEM（Splunk / ELK / 态势感知）。

---

## 3. 技术架构：开源核心如何为商业版预留「最小接缝」

遵循「**有第二个实现再抽，不给开源核心加无消费者抽象**」的工程原则，在开源主仓中只引入极薄的、零运行期开销的扩展缝（在商业 crate 真正动工时才落代码，不提前过度设计）：

| 扩展点 | 开源默认实现（零开销） | 商业私有 Crate 实现（`--features enterprise`） |
| --- | --- | --- |
| **连接目录源** | 本地 `connections.json` + 系统钥匙串 | 本地目录 + 远端受控目录（RBAC 同步） |
| **凭据与认证提供者** | 静态口令 / 私钥（Keychain） | AWS IAM / Entra ID / 阿里云 RAM / HashiCorp Vault 动态令牌 |
| **驱动扩展注册表** | 开源内置驱动 + 可选 `oracle`/`odbc` | 国产专有驱动包（OB Oracle / GBase / 神通 / 国密 TLS）与云数仓驱动（Snowflake / BigQuery） |
| **执行前策略门禁（Policy Gate）** | 本地环境提醒（DEV/STAGING/PROD） | 服务端下发强制策略（强只读、脱敏规则、生产审批令牌核验） |
| **审计输出（Audit Sink）** | 本地 `dataomni-cli.log` | 集中签名上报至 `dataomni-server` / SIEM |
| **许可与能力报告** | 始终返回 `edition: "community"` | 离线 Ed25519 签发企业 License 文件校验 + 授权模块清单，通过现有 `compiled_drivers` / 能力接口告知前端 |

---

## 4. 商业分层与许可模式建议

| 版本 | 面向群体 | 协议与交付 | 核心卖点 |
| --- | --- | --- | --- |
| **Community（开源个人版）** | 个人开发者、开源社区 | MIT 开源，免费，零遥测无账号 | 12+ 引擎完整体验、类 Excel 网格、内置 DuckDB 分析、只读 CLI/MCP、基础国产库 |
| **Pro / Cloud（专业版）** | 个人重度用户 / 小团队 | 按席位订阅（离线激活码） | 云库动态认证（AWS IAM / Entra / 阿里云 / GCP / Vault）、高阶国产库驱动包、Git-native 加密团队工作区 |
| **Enterprise / Team（企业版）** | 中大型研发团队、金融、政企信创 | 按席位或集群年付 + 私有部署 | `dataomni-server` 私有控制面、SSO/RBAC、生产审批与动态脱敏、集中审计、国密合规与信创（麒麟/统信 arm64）签名包及企业 SLA |

---

## 5. 分阶段推进路线（`ENT0–ENT4`，位于 `v1.4.0` 缺口收口之后）

1. **`ENT0` 商业化前置调研与边界验证（先验证市场与技术假设）**：
   - 核实开源核心所有第三方 crate 的许可证合规性（`cargo-deny` 核对 MIT/Apache-2.0/BSD，确保无 GPL/AGPL 传染）；
   - 在隔离实验验证**双仓库 Cargo feature 注入模式**（开源主仓作为 workspace/git 依赖被私有 `dataomni-enterprise` 封装构建，确认单 `main` 零分叉可行）；
   - 选定首批商业化标杆场景（例如：**云库 AWS RDS IAM / 阿里云 PolarDB** 或 **信创 麒麟 arm64 + 国产库深度包**）做 MVP 验证。
2. **`ENT1` 开源核心最小扩展缝（仅在私有 crate 消费时落位）**：
   - 在不改变个人版任何行为的前提下，抽离 `CredentialProvider`、`PolicyGate`、`AuditSink` 三个窄接口（默认零成本空实现），保持开源版全部既有测试与零遥测承诺不变。
3. **`ENT2` 云数据库企业认证包 + 国产信创深度驱动包（首个可收费 Pro 产物）**：
   - 落地云 IAM 动态令牌引擎（AWS RDS IAM、Azure Entra、GCP、阿里云/腾讯云、Vault）与离线 Ed25519 License 校验；
   - 落地首批企业国产库扩展（OceanBase Oracle 模式 / GBase / 麒麟统信 arm64 原生离线签名构建）。
4. **`ENT3` 轻量私有部署团队控制面（`dataomni-server` MVP）**：
   - 单二进制 / Docker 私有部署：OIDC/企微/飞书/钉钉 SSO + 集中连接目录与 RBAC + 团队共享模板/语义词典同步 + 集中不可篡改审计日志。
5. **`ENT4` 企业级数据安全治理闭环**：
   - 生产库变更工单审批流、查询结果与导出敏感列动态脱敏、客户端 AI 端点与 MCP 权限集中策略管控、SIEM 对接。
