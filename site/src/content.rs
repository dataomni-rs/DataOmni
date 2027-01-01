use crate::docs::{CodeLang, CodeTab};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Locale {
  En,
  Zh,
}

impl Locale {
  pub fn html_lang(self) -> &'static str {
    match self {
      Self::En => "en",
      Self::Zh => "zh-CN",
    }
  }

  pub fn canonical_path(self) -> &'static str {
    match self {
      Self::En => "/",
      Self::Zh => "/zh/",
    }
  }

  pub fn alternate_path(self) -> &'static str {
    match self {
      Self::En => "/zh/",
      Self::Zh => "/",
    }
  }

  pub fn ai_workflow_path(self) -> &'static str {
    match self {
      Self::En => "/ai-workflow/",
      Self::Zh => "/zh/ai-workflow/",
    }
  }

  pub fn ai_workflow_nav_label(self) -> &'static str {
    match self {
      Self::En => "AI Workflow",
      Self::Zh => "AI 查库",
    }
  }

  pub fn alternate_label(self) -> &'static str {
    match self {
      Self::En => "中文",
      Self::Zh => "EN",
    }
  }

  pub fn og_locale(self) -> &'static str {
    match self {
      Self::En => "en_US",
      Self::Zh => "zh_CN",
    }
  }

  pub fn og_alternate_locale(self) -> &'static str {
    match self {
      Self::En => "zh_CN",
      Self::Zh => "en_US",
    }
  }

  pub fn og_image_path(self) -> &'static str {
    match self {
      Self::En => "/assets/og-en.png",
      Self::Zh => "/assets/og-zh.png",
    }
  }

  pub fn og_ai_image_path(self) -> &'static str {
    match self {
      Self::En => "/assets/og-ai-en.png",
      Self::Zh => "/assets/og-ai-zh.png",
    }
  }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TrustIcon {
  License,
  Offline,
  Keychain,
  Oracle,
}

pub struct TrustFact {
  pub icon: TrustIcon,
  pub label: &'static str,
  pub detail: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ServerKind {
  Relational,
  Workspace,
}

impl ServerKind {
  pub fn as_attr(self) -> &'static str {
    match self {
      Self::Relational => "relational",
      Self::Workspace => "workspace",
    }
  }
}

pub struct EngineBadge {
  pub name: &'static str,
  pub tag: &'static str,
  pub kind: ServerKind,
}

pub struct ScreenshotTab {
  pub id: &'static str,
  pub tab_label: &'static str,
  pub badge: &'static str,
  pub webp_path: &'static str,
  pub image_path: &'static str,
  pub width: u32,
  pub height: u32,
  pub alt: &'static str,
  pub caption_title: &'static str,
  pub caption_body: &'static str,
}

pub struct SpecItem {
  pub term: &'static str,
  pub tag: &'static str,
  pub detail: &'static str,
}

pub struct WorkflowStory {
  pub title: &'static str,
  pub lead: &'static str,
  pub bullets: &'static [&'static str],
}

pub struct AiLoopStep {
  pub number: &'static str,
  pub title: &'static str,
  pub detail: &'static str,
  pub badge: &'static str,
}

pub struct AiCheckpoint {
  pub title: &'static str,
  pub detail: &'static str,
}

pub struct AiCompareRow {
  pub dimension: &'static str,
  pub traditional: &'static str,
  pub dataomni: &'static str,
}

pub struct HeroFlowDemo {
  pub aria_label: &'static str,
  pub bar_title: &'static str,
  pub pause_label: &'static str,
  pub play_label: &'static str,
  pub step_setup_label: &'static str,
  pub step_closed_label: &'static str,
  pub step_query_label: &'static str,
  pub svg_aria_label: &'static str,
  pub node_gui_title: &'static str,
  pub node_gui_setup: &'static str,
  pub node_gui_closed: &'static str,
  pub node_agent_title: &'static str,
  pub node_agent_sub: &'static str,
  pub node_core_top: &'static str,
  pub node_core_sub: &'static str,
  pub node_core_bottom: &'static str,
  pub node_dev_sub: &'static str,
  pub node_prod_sub: &'static str,
  pub setup_line_comment: &'static str,
  pub setup_line_ok: &'static str,
  pub setup_line_lock: &'static str,
  pub closed_line_comment: &'static str,
  pub closed_line_cmd: &'static str,
  pub closed_line_ok: &'static str,
  pub query_line_conn_comment: &'static str,
  pub query_line_sql: &'static str,
  pub query_line_refused: &'static str,
  pub foot_skill_link: &'static str,
  pub foot_workflow_link: &'static str,
}

pub struct AiWorkflowCopy {
  pub locale: Locale,
  pub meta_title: &'static str,
  pub meta_description: &'static str,
  pub og_image_alt: &'static str,
  pub breadcrumb_home: &'static str,
  pub breadcrumb_current: &'static str,
  pub eyebrow: &'static str,
  pub hero_title: &'static str,
  pub hero_lead: &'static str,
  pub primary_cta_prefix: &'static str,
  pub skill_cta: &'static str,
  pub cli_docs_cta: &'static str,
  pub mcp_docs_cta: &'static str,
  pub loop_heading: &'static str,
  pub loop_intro: &'static str,
  pub loop_steps: &'static [AiLoopStep],
  pub walkthrough_heading: &'static str,
  pub walkthrough_intro: &'static str,
  pub walkthrough_checkpoints: &'static [AiCheckpoint],
  pub walkthrough_terminal_bar: &'static str,
  pub walkthrough_terminal_note: &'static str,
  pub setup_heading: &'static str,
  pub setup_intro: &'static str,
  pub cli_path_badge: &'static str,
  pub cli_path_title: &'static str,
  pub cli_path_summary: &'static str,
  pub cli_path_bullets: &'static [&'static str],
  pub cli_install_label: &'static str,
  pub cli_install_tabs: &'static [CodeTab],
  pub cli_path_skill_link: &'static str,
  pub cli_path_docs_link: &'static str,
  pub mcp_path_badge: &'static str,
  pub mcp_path_title: &'static str,
  pub mcp_path_summary: &'static str,
  pub mcp_path_bullets: &'static [&'static str],
  pub mcp_path_bar: &'static str,
  pub mcp_path_docs_link: &'static str,
  pub safety_heading: &'static str,
  pub safety_intro: &'static str,
  pub safety_col_dimension: &'static str,
  pub safety_col_traditional: &'static str,
  pub safety_col_dataomni: &'static str,
  pub safety_rows: &'static [AiCompareRow],
  pub safety_footnote: &'static str,
  pub cta_heading: &'static str,
  pub cta_body: &'static str,
}

pub struct McpClientPreset {
  pub id: &'static str,
  pub label: &'static str,
  pub macos_command: &'static str,
  pub windows_command: &'static str,
  pub linux_command: &'static str,
}

pub struct CompareRow {
  pub dimension: &'static str,
  pub dataomni: &'static str,
  pub jvm_clients: &'static str,
  pub commercial_native: &'static str,
}

pub struct EcosystemCard {
  pub kind: ServerKind,
  pub title: &'static str,
  pub count_badge: &'static str,
  pub summary: &'static str,
  pub engines: &'static [&'static str],
  pub capabilities: &'static [&'static str],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SupportLevel {
  Supported,
  UsableWithGaps,
}

pub struct ServerRow {
  pub server: &'static str,
  pub tested_version: &'static str,
  pub connection_type: &'static str,
  pub kind: ServerKind,
  pub level: SupportLevel,
  pub smoke_counts: &'static str,
  pub notes: &'static str,
}

pub struct FaqItem {
  pub question: &'static str,
  pub answer: &'static str,
}

pub struct PageCopy {
  pub locale: Locale,
  pub meta_title: &'static str,
  pub meta_description: &'static str,
  pub og_image_alt: &'static str,
  pub skip_to_content: &'static str,
  pub nav_workflows: &'static str,
  pub nav_compatibility: &'static str,
  pub nav_compare: &'static str,
  pub nav_faq: &'static str,
  pub nav_install: &'static str,
  pub theme_light: &'static str,
  pub theme_dark: &'static str,
  pub hero_title: &'static str,
  pub hero_lead: &'static str,
  pub hero_flow: &'static HeroFlowDemo,
  pub primary_download_default: &'static str,
  pub primary_cta_macos: &'static str,
  pub primary_cta_windows: &'static str,
  pub primary_cta_linux: &'static str,
  pub hero_ai_cta: &'static str,
  pub release_notes_cta: &'static str,
  pub all_packages_label: &'static str,
  pub trust_facts: &'static [TrustFact],
  pub workbench_aria_label: &'static str,
  pub tabs: &'static [ScreenshotTab],
  pub ecosystem_strip_label: &'static str,
  pub engine_badges: &'static [EngineBadge],
  pub workflows_heading: &'static str,
  pub workflows_intro: &'static str,
  pub wf_native: WorkflowStory,
  pub wf_native_panel_bar: &'static str,
  pub wf_native_specs: &'static [SpecItem],
  pub wf_guardrails: WorkflowStory,
  pub sql_preview_bar: &'static str,
  pub sql_preview_note: &'static str,
  pub wf_schema: WorkflowStory,
  pub schema_panel_bar: &'static str,
  pub schema_panel_note: &'static str,
  pub wf_agents: WorkflowStory,
  pub agents_loop_steps: &'static [AiLoopStep],
  pub agents_guide_cta: &'static str,
  pub agents_skill_cta: &'static str,
  pub agents_cli_docs_cta: &'static str,
  pub agents_mcp_docs_cta: &'static str,
  pub agents_terminal_bar: &'static str,
  pub agents_cli_comment: &'static str,
  pub agents_mcp_cmd_note: &'static str,
  pub agents_mcp_windows_note: &'static str,
  pub agents_mcp_aria_label: &'static str,
  pub agents_mcp_os_aria_label: &'static str,
  pub mcp_presets: &'static [McpClientPreset],
  pub copy_label: &'static str,
  pub copied_label: &'static str,
  pub compare_heading: &'static str,
  pub compare_intro: &'static str,
  pub compare_col_dimension: &'static str,
  pub compare_col_dataomni: &'static str,
  pub compare_col_jvm: &'static str,
  pub compare_col_commercial: &'static str,
  pub compare_rows: &'static [CompareRow],
  pub compare_footnote: &'static str,
  pub compatibility_heading: &'static str,
  pub compatibility_intro: &'static str,
  pub ecosystem_cards: &'static [EcosystemCard],
  pub ledger_drawer_summary: &'static str,
  pub ledger_drawer_hint: &'static str,
  pub filter_all: &'static str,
  pub filter_relational: &'static str,
  pub filter_workspaces: &'static str,
  pub col_server: &'static str,
  pub col_version: &'static str,
  pub col_driver: &'static str,
  pub col_status: &'static str,
  pub col_smoke: &'static str,
  pub col_notes: &'static str,
  pub status_supported: &'static str,
  pub status_gaps: &'static str,
  pub servers: &'static [ServerRow],
  pub faq_heading: &'static str,
  pub faq_intro: &'static str,
  pub faq_items: &'static [FaqItem],
  pub install_heading: &'static str,
  pub install_intro: &'static str,
  pub macos_title: &'static str,
  pub macos_meta: &'static str,
  pub macos_note: &'static str,
  pub windows_title: &'static str,
  pub windows_meta: &'static str,
  pub windows_note: &'static str,
  pub linux_title: &'static str,
  pub linux_meta: &'static str,
  pub linux_note: &'static str,
  pub install_cdn_prefix: &'static str,
  pub install_cdn_middle: &'static str,
  pub install_github_mirror_label: &'static str,
  pub install_cdn_suffix: &'static str,
  pub footer_summary: &'static str,
  pub footer_releases: &'static str,
  pub footer_issues: &'static str,
  pub footer_license: &'static str,
}

const EN_TRUST_FACTS: &[TrustFact] = &[
  TrustFact {
    icon: TrustIcon::License,
    label: "MIT open source",
    detail: "Free for personal & commercial teams, unlimited tabs",
  },
  TrustFact {
    icon: TrustIcon::Offline,
    label: "Zero telemetry",
    detail: "Direct local connections, no account or cloud sync",
  },
  TrustFact {
    icon: TrustIcon::Keychain,
    label: "OS keychain only",
    detail: "Zero plaintext passwords or API keys on disk",
  },
  TrustFact {
    icon: TrustIcon::Oracle,
    label: "Oracle OCI bundled",
    detail: "Connect immediately without separate driver setup",
  },
];

const ZH_TRUST_FACTS: &[TrustFact] = &[
  TrustFact {
    icon: TrustIcon::License,
    label: "MIT 开源免费",
    detail: "个人与企业商业环境零费用，不限连接与标签数",
  },
  TrustFact {
    icon: TrustIcon::Offline,
    label: "零遥测离线直连",
    detail: "不设云端账号，查询语句与表数据绝不出本机",
  },
  TrustFact {
    icon: TrustIcon::Keychain,
    label: "系统钥匙串存储",
    detail: "口令、私钥与 API Key 绝不落盘明文",
  },
  TrustFact {
    icon: TrustIcon::Oracle,
    label: "内置 Oracle 驱动",
    detail: "随包集成 Instant Client，装完直连免配环境",
  },
];

const ENGINE_BADGES: &[EngineBadge] = &[
  EngineBadge { name: "PostgreSQL", tag: "SQL", kind: ServerKind::Relational },
  EngineBadge { name: "MySQL", tag: "SQL", kind: ServerKind::Relational },
  EngineBadge { name: "Oracle", tag: "OCI", kind: ServerKind::Relational },
  EngineBadge { name: "SQL Server", tag: "TDS", kind: ServerKind::Relational },
  EngineBadge { name: "SQLite", tag: "File", kind: ServerKind::Relational },
  EngineBadge { name: "DuckDB", tag: "OLAP", kind: ServerKind::Relational },
  EngineBadge { name: "ClickHouse", tag: "HTTP", kind: ServerKind::Relational },
  EngineBadge { name: "MariaDB", tag: "SQL", kind: ServerKind::Relational },
  EngineBadge { name: "TiDB", tag: "SQL", kind: ServerKind::Relational },
  EngineBadge { name: "OceanBase", tag: "SQL", kind: ServerKind::Relational },
  EngineBadge { name: "CockroachDB", tag: "SQL", kind: ServerKind::Relational },
  EngineBadge { name: "openGauss", tag: "PG", kind: ServerKind::Relational },
  EngineBadge { name: "KingbaseES", tag: "PG", kind: ServerKind::Relational },
  EngineBadge { name: "Dameng DM8", tag: "ODBC", kind: ServerKind::Relational },
  EngineBadge { name: "MongoDB", tag: "Doc", kind: ServerKind::Workspace },
  EngineBadge { name: "Redis", tag: "KV", kind: ServerKind::Workspace },
  EngineBadge { name: "Neo4j", tag: "Graph", kind: ServerKind::Workspace },
  EngineBadge { name: "Elasticsearch", tag: "Search", kind: ServerKind::Workspace },
  EngineBadge { name: "OpenSearch", tag: "Search", kind: ServerKind::Workspace },
];

const EN_TABS: &[ScreenshotTab] = &[
  ScreenshotTab {
    id: "overview",
    tab_label: "Workbench",
    badge: "DEV",
    webp_path: "/assets/shots/en/overview.webp",
    image_path: "/images/en/overview.png",
    width: 3932,
    height: 2370,
    alt: "DataOmni SQL workbench with object explorer, multi-column sort, rectangular cell selection, and live exact aggregation bar",
    caption_title: "Excel-grade SQL workbench & live exact stats",
    caption_body: "Dialect-aware statement splitting, multi-column Shift+click sorting, rectangular drag-selection with exact BigInt sum/avg/min/max, quick cell filters, and environment badges.",
  },
  ScreenshotTab {
    id: "table-edit",
    tab_label: "Row diff",
    badge: "TX",
    webp_path: "/assets/shots/en/table-edit.webp",
    image_path: "/images/en/table-edit.png",
    width: 3932,
    height: 2372,
    alt: "Table data grid with primary-key stable paging and a side-by-side 2-row comparison drawer highlighting differing fields",
    caption_title: "Queued row edits, batch fill, and 2-row side-by-side diff",
    caption_body: "Compare any 2 rows side by side, batch-fill with Cmd+D, drag to reorder columns, and preview every edit as exact parameterized SQL with original-value WHERE checks.",
  },
  ScreenshotTab {
    id: "query",
    tab_label: "Charts",
    badge: "SQL",
    webp_path: "/assets/shots/en/query.webp",
    image_path: "/images/en/query.png",
    width: 3932,
    height: 2368,
    alt: "SQL query editor with multi-channel monthly revenue stacked bar chart and SVG/PNG export controls",
    caption_title: "Execution plans, bind parameters, and multi-series charts",
    caption_body: "Bind :name parameters natively, inspect expandable plan trees, and plot bar, stacked, area, scatter, or 24x24 heatmap charts with SVG and 2x PNG export.",
  },
  ScreenshotTab {
    id: "analytics",
    tab_label: "DuckDB",
    badge: "OLAP",
    webp_path: "/assets/shots/en/analytics.webp",
    image_path: "/images/en/analytics.png",
    width: 3932,
    height: 2380,
    alt: "Built-in DuckDB column data profile dialog showing 600-row table sampling, 6 quality alerts, numeric histogram, and Top-5 distributions",
    caption_title: "Built-in DuckDB column profiling & local file analytics",
    caption_body: "Profile query results or bounded table samples in milliseconds — spot null spikes, padded spaces, outliers, histograms, and correlations, or query local CSV/Parquet offline.",
  },
  ScreenshotTab {
    id: "er-diagram",
    tab_label: "ER & ORM",
    badge: "ER",
    webp_path: "/assets/shots/en/er-diagram.webp",
    image_path: "/images/en/er-diagram.png",
    width: 3198,
    height: 2578,
    alt: "Whole-database ER diagram with foreign-key links, table columns, and export controls",
    caption_title: "ER diagrams, schema diff, and deterministic ORM codegen",
    caption_body: "Diff two databases into a sync script, export SVG/PNG/PDF or Markdown data dictionaries, and generate Prisma, TypeORM, MikroORM, SeaORM, or sqlx models.",
  },
  ScreenshotTab {
    id: "mongodb",
    tab_label: "MongoDB",
    badge: "DOC",
    webp_path: "/assets/shots/en/mongodb.webp",
    image_path: "/images/en/mongodb.png",
    width: 3198,
    height: 2576,
    alt: "MongoDB workspace browsing documents with syntax-highlighted JSON and mongosh filter bar",
    caption_title: "MongoDB document workspace & schema drift checkup",
    caption_body: "Filter and edit documents in mongosh syntax, run aggregation pipelines, diagnose nested schema drift and zombie indexes ($indexStats), and use db.runCommand.",
  },
  ScreenshotTab {
    id: "redis",
    tab_label: "Redis",
    badge: "KV",
    webp_path: "/assets/shots/en/redis.webp",
    image_path: "/images/en/redis.png",
    width: 3928,
    height: 2370,
    alt: "Redis workspace with keyspace memory, TTL, and BigKey prefix breakdown checkup over 105 sampled keys",
    caption_title: "Redis Standalone, Sentinel, Cluster & keyspace checkup",
    caption_body: "Non-blocking SCAN browsing across shards, editors for all 6 types, automatic JSON & Python pickle decoding, plus prefix memory, TTL health, and BigKey Top 50 diagnostics.",
  },
  ScreenshotTab {
    id: "neo4j",
    tab_label: "Neo4j",
    badge: "GRAPH",
    webp_path: "/assets/shots/en/neo4j.webp",
    image_path: "/images/en/neo4j.png",
    width: 3932,
    height: 2400,
    alt: "Neo4j Bolt 5 workspace running a Cypher query with interactive multi-label node and relationship graph canvas and Graph checkup",
    caption_title: "Neo4j Cypher workbench, interactive graph & topology checkup",
    caption_body: "Run Bolt 5 Cypher queries, explore color-coded node/relationship graphs, edit properties visually, inspect PROFILE plans, and run O(1) graph & super-node checkups.",
  },
];

const ZH_TABS: &[ScreenshotTab] = &[
  ScreenshotTab {
    id: "overview",
    tab_label: "SQL 工作台",
    badge: "DEV",
    webp_path: "/assets/shots/zh/overview.webp",
    image_path: "/images/zh/overview.png",
    width: 3932,
    height: 2374,
    alt: "DataOmni 主工作台展示对象树、SQL 编辑器、多列排序、矩形拖拽框选与底部精确聚合状态栏",
    caption_title: "类 Excel SQL 工作台与实时精确统计栏",
    caption_body: "按方言切分语句、Shift+点击多列排序、矩形拖拽框选实时精确 BigInt 求和/均值/最值、右键按值快筛，每个标签醒目标注环境档位。",
  },
  ScreenshotTab {
    id: "table-edit",
    tab_label: "行对比",
    badge: "TX",
    webp_path: "/assets/shots/zh/table-edit.webp",
    image_path: "/images/zh/table-edit.png",
    width: 3936,
    height: 2378,
    alt: "表数据页按主键稳定分页，并在右侧并排对比第 1 行与第 2 行的 8 处差异字段",
    caption_title: "双行并排对比、安全批量填充与事务级改表",
    caption_body: "框选相邻两行并排高亮差异字段，支持 Cmd+D 向下填充、拖拽重排列顺序；所有增删改入队预览真实 SQL，单事务带原值 WHERE 防并发覆盖。",
  },
  ScreenshotTab {
    id: "query",
    tab_label: "图表",
    badge: "SQL",
    webp_path: "/assets/shots/zh/query.webp",
    image_path: "/images/zh/query.png",
    width: 3932,
    height: 2374,
    alt: "SQL 查询结果与多渠道月度营收堆叠柱状图可视化展示，支持导出 SVG 与 2x PNG",
    caption_title: "绑定参数、执行计划树与多系列原生图表",
    caption_body: "编辑器直接写 :name 走驱动真绑定；解析各方言执行计划并标出 10 倍偏差算子；一键绘制柱图、堆叠图、面积图、散点图与 24×24 热力图并导出 SVG/PNG。",
  },
  ScreenshotTab {
    id: "analytics",
    tab_label: "DuckDB",
    badge: "OLAP",
    webp_path: "/assets/shots/zh/analytics.webp",
    image_path: "/images/zh/analytics.png",
    width: 3936,
    height: 2372,
    alt: "内置 DuckDB 列级数据画像弹窗，展示 600 行表抽样、6 处数据质量预警、数值直方图与高频 Top-5 分布",
    caption_title: "内置 DuckDB 列级画像与免连接本地文件分析",
    caption_body: "毫秒级分析查询结果或有界表抽样，自动揪出空值暴涨、首尾空格与异常高位，给出直方图与相关性矩阵，并支持离线直查本地 CSV/Parquet 对账。",
  },
  ScreenshotTab {
    id: "er-diagram",
    tab_label: "ER 图",
    badge: "ER",
    webp_path: "/assets/shots/zh/er-diagram.webp",
    image_path: "/images/zh/er-diagram.png",
    width: 3206,
    height: 2574,
    alt: "整库 ER 关系图，展示表字段、主外键连线与筛选工具栏",
    caption_title: "整库 ER 图、结构比对与确定性 ORM 代码生成",
    caption_body: "比对两个库生成同步脚本；导出 SVG/PNG/PDF、Markdown 数据字典，或确定性生成 Prisma、TypeORM、MikroORM、SeaORM、sqlx 代码。",
  },
  ScreenshotTab {
    id: "mongodb",
    tab_label: "MongoDB",
    badge: "DOC",
    webp_path: "/assets/shots/zh/mongodb.webp",
    image_path: "/images/zh/mongodb.png",
    width: 3194,
    height: 2578,
    alt: "MongoDB 专属工作区，按 mongosh 语法筛选与高亮浏览文档",
    caption_title: "MongoDB 文档工作区与 Schema 漂移诊断",
    caption_body: "支持 mongosh 语法筛选与编辑文档、聚合管道、$sample 嵌套 Schema 漂移与 $indexStats 僵尸索引体检，内置 db.runCommand 命令台，支持 SRV 与 X.509。",
  },
  ScreenshotTab {
    id: "redis",
    tab_label: "Redis",
    badge: "KV",
    webp_path: "/assets/shots/zh/redis.webp",
    image_path: "/images/zh/redis.png",
    width: 3932,
    height: 2368,
    alt: "Redis 工作区展示空间内存、TTL 与 BigKey 前缀分布体检，同时呈现多类型键列表与 Hash 详情",
    caption_title: "Redis 单机、Sentinel、集群与空间深度体检",
    caption_body: "非阻塞 SCAN 跨分片翻键，支持 6 种类型编辑与 JSON/pickle 解码高亮，内置前缀内存占比、TTL 健康度与 BigKey Top 50 只读体检。",
  },
  ScreenshotTab {
    id: "neo4j",
    tab_label: "Neo4j",
    badge: "GRAPH",
    webp_path: "/assets/shots/zh/neo4j.webp",
    image_path: "/images/zh/neo4j.png",
    width: 3934,
    height: 2374,
    alt: "Neo4j 图数据库工作区运行 Cypher 查询并渲染多标签交互式关系网络画布与图谱体检入口",
    caption_title: "Neo4j Cypher 工作台、交互图画布与拓扑体检",
    caption_body: "Bolt 5 协议直连，支持 Cypher 编辑、按标签着色的节点关系画布、可视化改属性与建关系、PROFILE 执行计划，以及 O(1) 图概览与超级节点体检。",
  },
];

const EN_NATIVE_SPECS: &[SpecItem] = &[
  SpecItem {
    term: "Desktop shell",
    tag: "WebView",
    detail: "Tauri 2 + Rust + system WebView — no bundled JVM or Chromium bloat",
  },
  SpecItem {
    term: "Oracle & DuckDB",
    tag: "Bundled",
    detail: "Oracle Instant Client (Basic Light), DuckDB 2.0, and SQLite compiled right in",
  },
  SpecItem {
    term: "Auth & network",
    tag: "SSH · TLS",
    detail: "Built-in SSH jump-host tunnel, TLS/X.509 verification, and openGauss sha256/SM3 relay",
  },
  SpecItem {
    term: "OS Keychain",
    tag: "Keyring",
    detail: "macOS Keychain, Windows Credential Manager, and Linux Secret Service only",
  },
  SpecItem {
    term: "Actionable errors",
    tag: "Diagnostic",
    detail:
      "Separates DNS failure, port refusal, handshake drop, SSH host-key mismatch, and bad auth",
  },
];

const ZH_NATIVE_SPECS: &[SpecItem] = &[
  SpecItem {
    term: "原生桌面架构",
    tag: "WebView",
    detail: "Tauri 2 + Rust + 系统原生 WebView，告别数百 MB 的 JVM 或浏览器内核常驻开销",
  },
  SpecItem {
    term: "内置重型驱动",
    tag: "Bundled",
    detail: "安装包自带 Oracle Instant Client（Basic Light）、DuckDB 2.0 与 SQLite，免配环境变量",
  },
  SpecItem {
    term: "隧道与特殊认证",
    tag: "SSH · TLS",
    detail:
      "内置 SSH 跳板机隧道、TLS / X.509 双向校验，以及 openGauss sha256 / 国密 SM3 本地转发口",
  },
  SpecItem {
    term: "凭据零明文",
    tag: "Keyring",
    detail: "仅写入 macOS 钥匙串、Windows 凭据管理器与 Linux Secret Service，配置文件零明文",
  },
  SpecItem {
    term: "诊断说人话",
    tag: "Layer ID",
    detail: "连不上时精准区分域名不存、端口拒绝、TLS 握手中断、SSH 指纹变更或账号口令错误",
  },
];

const MCP_PRESETS: &[McpClientPreset] = &[
  McpClientPreset {
    id: "claude",
    label: "Claude Code",
    macos_command: "claude mcp add dataomni -- /Applications/DataOmni.app/Contents/MacOS/dataomni mcp",
    windows_command: "claude mcp add dataomni -- \"$env:LOCALAPPDATA\\DataOmni\\dataomni.exe\" mcp",
    linux_command: "claude mcp add dataomni -- /usr/bin/dataomni mcp",
  },
  McpClientPreset {
    id: "codex",
    label: "Codex CLI",
    macos_command: "codex mcp add dataomni -- /Applications/DataOmni.app/Contents/MacOS/dataomni mcp",
    windows_command: "codex mcp add dataomni -- \"$env:LOCALAPPDATA\\DataOmni\\dataomni.exe\" mcp",
    linux_command: "codex mcp add dataomni -- /usr/bin/dataomni mcp",
  },
  McpClientPreset {
    id: "gemini",
    label: "Gemini CLI",
    macos_command: "gemini mcp add dataomni /Applications/DataOmni.app/Contents/MacOS/dataomni mcp",
    windows_command: "gemini mcp add dataomni \"$env:LOCALAPPDATA\\DataOmni\\dataomni.exe\" mcp",
    linux_command: "gemini mcp add dataomni /usr/bin/dataomni mcp",
  },
  McpClientPreset {
    id: "json",
    label: "Cursor / Desktop (mcp.json)",
    macos_command: "{\"mcpServers\":{\"dataomni\":{\"command\":\"/Applications/DataOmni.app/Contents/MacOS/dataomni\",\"args\":[\"mcp\"]}}}",
    windows_command: "{\"mcpServers\":{\"dataomni\":{\"command\":\"C:\\\\Users\\\\<USER>\\\\AppData\\\\Local\\\\DataOmni\\\\dataomni.exe\",\"args\":[\"mcp\"]}}}",
    linux_command: "{\"mcpServers\":{\"dataomni\":{\"command\":\"/usr/bin/dataomni\",\"args\":[\"mcp\"]}}}",
  },
];

const EN_COMPARE_ROWS: &[CompareRow] = &[
  CompareRow {
    dimension: "Runtime & memory",
    dataomni: "Native Tauri 2 + Rust using OS WebView; small footprint, fast cold start",
    jvm_clients: "Java / Eclipse RCP; higher idle RAM, very broad JDBC plugin catalog",
    commercial_native: "Native binaries with fast startup",
  },
  CompareRow {
    dimension: "License & limits",
    dataomni: "MIT open source — free for commercial use, no tab or connection limits",
    jvm_clients: "Apache 2.0 CE (NoSQL & enterprise features require paid PRO edition)",
    commercial_native:
      "Paid per-seat license or subscription (free tier caps open tabs/connections)",
  },
  CompareRow {
    dimension: "SQL + NoSQL in one app",
    dataomni:
      "7 SQL drivers (+ opt-in Dameng ODBC) + 6 compatible DBs + MongoDB, Redis, Neo4j & ES",
    jvm_clients: "CE covers SQL; MongoDB, Redis & graph workspaces require PRO",
    commercial_native: "Varies by product edition or paid add-on tier",
  },
  CompareRow {
    dimension: "Oracle & openGauss setup",
    dataomni: "Oracle Instant Client bundled in installer; built-in openGauss sha256/SM3 relay",
    jvm_clients: "Downloads Maven JDBC jars on first connection",
    commercial_native: "Bundled or manual local OCI path configuration",
  },
  CompareRow {
    dimension: "Grid write safety",
    dataomni: "Queued edits, exact SQL preview, single-TX commit with original-value WHERE check",
    jvm_clients: "Manual transaction mode & script preview available",
    commercial_native: "Staged change preview; optimistic row checks vary by driver",
  },
  CompareRow {
    dimension: "Analytics & grid ergonomics",
    dataomni: "Built-in DuckDB profiling, local CSV/Parquet queries, live cell stats bar, 2-row diff & multi-engine checkups",
    jvm_clients: "Basic result charts & filters; profiling & NoSQL diagnostics require paid PRO",
    commercial_native: "Fast grid browsing; limited built-in profiling or multi-engine diagnostics",
  },
  CompareRow {
    dimension: "Credential storage",
    dataomni: "OS Keychain / Credential Manager / Secret Service only — zero disk plaintext",
    jvm_clients: "Local encrypted file by default; OS keyring via extra integration",
    commercial_native: "OS keychain or vendor-encrypted local profile",
  },
  CompareRow {
    dimension: "AI Agent CLI & MCP",
    dataomni: "Headless read-only dataomni CLI + SKILL.md & stdio MCP; dual read-only gates, PROD hidden",
    jvm_clients: "Requires external MCP server with separate DB credentials",
    commercial_native: "Requires external MCP server with separate DB credentials",
  },
];

const ZH_COMPARE_ROWS: &[CompareRow] = &[
  CompareRow {
    dimension: "运行架构与内存",
    dataomni: "Tauri 2 + Rust 原生二进制，复用系统 WebView，轻量秒开",
    jvm_clients: "Java / Eclipse RCP，常驻内存较高，但传统冷门 JDBC 插件极多",
    commercial_native: "原生编译构建，启动响应快",
  },
  CompareRow {
    dimension: "开源与商用限制",
    dataomni: "MIT 开源免费，个人与公司商业环境零费用，不限连接数与标签页",
    jvm_clients: "社区版 Apache 2.0（NoSQL 与高阶管理功能需商业版订阅）",
    commercial_native: "商业买断或按年订阅（免费试用通常限制同时打开的标签或连接数）",
  },
  CompareRow {
    dimension: "单包多模数据库",
    dataomni: "同一应用内建关系库 + MongoDB、Redis、Neo4j、Elasticsearch 专属工作区",
    jvm_clients: "社区版聚焦关系型 SQL，文档/键值/图工作区需商业版",
    commercial_native: "视具体产品线与授权档位而定",
  },
  CompareRow {
    dimension: "Oracle 与国产库免配",
    dataomni:
      "安装包内置 Oracle Instant Client；内置 openGauss sha256 / SM3 认证转发口与人大金仓预设",
    jvm_clients: "首次连接需联网从 Maven 下载对应 JDBC 驱动包",
    commercial_native: "随包内置或需手动指定本机 OCI 客户端库目录",
  },
  CompareRow {
    dimension: "改表护栏与防覆盖",
    dataomni: "变更入队预览真实 SQL，单事务执行并在 WHERE 核对原值防并发覆盖",
    jvm_clients: "支持手动事务模式与保存前预览 SQL 脚本",
    commercial_native: "支持暂存区预览（Staging），乐观并发检查因驱动而异",
  },
  CompareRow {
    dimension: "内置分析与类 Excel 网格",
    dataomni: "内置 DuckDB 画像、本地 CSV/Parquet 直查、矩形框选精确聚合、双行对比与多引擎体检",
    jvm_clients: "社区版含基础筛选与图表，深度分析与 NoSQL 诊断需付费商业版",
    commercial_native: "网格流畅，但普遍缺少内置列级画像与多引擎原生体检",
  },
  CompareRow {
    dimension: "密码存储方式",
    dataomni: "仅存系统钥匙串 / 凭据管理器 / Secret Service，磁盘零明文",
    jvm_clients: "默认存本地加密文件，接入系统钥匙串需额外插件配置",
    commercial_native: "存系统钥匙串或自有加密配置文件",
  },
  CompareRow {
    dimension: "本地 AI 工具接入",
    dataomni: "无头只读 dataomni CLI + SKILL.md 与标准 stdio MCP，关掉 GUI 照常查库，物理隐藏 PROD",
    jvm_clients: "需额外部署第三方 MCP 服务并单独填写明文数据库账密",
    commercial_native: "无内置本地 MCP，需另配外部工具与账密",
  },
];

const EN_SQL_ENGINES: &[&str] = &[
  "PostgreSQL 16",
  "MySQL 8.4 & 5.7",
  "Oracle 23ai",
  "SQL Server 2022",
  "SQLite",
  "DuckDB 2.0",
  "ClickHouse",
  "MariaDB",
  "TiDB",
  "OceanBase",
  "CockroachDB",
  "openGauss",
  "KingbaseES V9",
  "Dameng DM8 (opt-in ODBC)",
];

const EN_WORKSPACE_ENGINES: &[&str] = &[
  "MongoDB 8.0",
  "Redis 7.4 (Standalone / Sentinel / Cluster)",
  "Neo4j 5.26 / 2026",
  "Elasticsearch 8 / 9",
  "OpenSearch 3",
];

const ZH_SQL_ENGINES: &[&str] = &[
  "PostgreSQL 16",
  "MySQL 8.4 / 5.7",
  "Oracle 23ai",
  "SQL Server 2022",
  "SQLite",
  "DuckDB 2.0",
  "ClickHouse",
  "MariaDB",
  "TiDB",
  "OceanBase",
  "CockroachDB",
  "openGauss",
  "KingbaseES V9",
  "Dameng DM8（可选 ODBC）",
];

const ZH_WORKSPACE_ENGINES: &[&str] = &[
  "MongoDB 8.0",
  "Redis 7.4（单机 / Sentinel / 集群）",
  "Neo4j 5.26 / 2026",
  "Elasticsearch 8 / 9",
  "OpenSearch 3",
];

const EN_ECOSYSTEM_CARDS: &[EcosystemCard] = &[
  EcosystemCard {
    kind: ServerKind::Relational,
    title: "Relational & Analytical SQL",
    count_badge: "15 tested servers",
    summary: "One full-featured SQL workbench across OLTP databases, embedded analytics, and distributed SQL compatible servers.",
    engines: EN_SQL_ENGINES,
    capabilities: &[
      "Dialect-aware statement splitting (including SSMS GO batches) plus live catalog and bare-column completion",
      "Excel-like grid ergonomics: rectangular drag-selection with exact BigInt stats, quick cell filters, 2-row diff, Cmd+D batch fill, and single-column SQL IN (...) / DISTINCT export",
      "Built-in DuckDB column profiling, multi-table CSV/Parquet reconciliation, multi-series charts & heatmaps, plus on-demand active session & lock diagnostics",
      "Queued edits with optimistic concurrency checks, visual execution plan trees (>10x skew highlights), schema diff sync scripts, whole-DB ER diagrams, and deterministic ORM codegen",
    ],
  },
  EcosystemCard {
    kind: ServerKind::Workspace,
    title: "Document, KV, Graph & Search Workspaces",
    count_badge: "5 dedicated workspaces",
    summary: "Purpose-built native workspaces instead of forcing non-relational engines into fake SQL tables.",
    engines: EN_WORKSPACE_ENGINES,
    capabilities: &[
      "MongoDB: mongosh filter/sort/projection bar, document edits, aggregation pipelines, $sample nested schema drift & $indexStats zombie-index diagnostics, and db.runCommand console",
      "Redis: non-blocking SCAN across shards, 6 type editors, JSON & Python pickle decoding, plus prefix memory, TTL health, and BigKey Top 50 checkups",
      "Neo4j: Bolt 5 Cypher workbench, interactive node/relationship graph canvas, visual property editing, EXPLAIN/PROFILE plans, and O(1) graph & super-node checkup",
      "Elasticsearch & OpenSearch: Kibana Dev Tools console, ES|QL & size:0 native aggregation tables, mapping/shard checkup, and _seq_no optimistic-lock edits",
    ],
  },
];

const ZH_ECOSYSTEM_CARDS: &[EcosystemCard] = &[
  EcosystemCard {
    kind: ServerKind::Relational,
    title: "关系型与分析型 SQL 工作台",
    count_badge: "15 种实测服务端",
    summary: "一套完整的 SQL 工作台，覆盖主流事务库、本地嵌入式分析库，以及国内外分布式协议兼容数据库。",
    engines: ZH_SQL_ENGINES,
    capabilities: &[
      "按方言精准切分语句（含 SQL Server GO 分批），基于实时目录补全表、别名与无别名裸列",
      "类 Excel 主网格：矩形拖拽框选精确聚合、右键快筛、双行并排对比、Cmd+D 安全批量填充、单列 SQL IN (…) 提取与 DISTINCT 去重流式导出",
      "内置 DuckDB 列画像、本地 CSV/Parquet 对账探索、多系列图与 24×24 热力图，以及零后台轮询的关系库活跃会话与锁等待监控",
      "事务级改表与乐观并发校验、可视化执行计划树（标出 10 倍偏差算子）、双库结构比对、整库 ER 图与确定性 ORM 代码生成",
    ],
  },
  EcosystemCard {
    kind: ServerKind::Workspace,
    title: "文档、键值、图与搜索专属工作区",
    count_badge: "5 类原生工作区",
    summary: "不为非关系型数据库套用勉强的 SQL 外壳，而是按各自原生的查询心智打造专属工作区。",
    engines: ZH_WORKSPACE_ENGINES,
    capabilities: &[
      "MongoDB：mongosh 语法筛选与修改文档、聚合管道、$sample 嵌套 Schema 漂移与 $indexStats 僵尸索引体检，内置 db.runCommand 命令台",
      "Redis：非阻塞 SCAN 跨分片翻键、6 种类型编辑、JSON/pickle 解码高亮，内置前缀内存占比、TTL 健康度与 BigKey Top 50 体检",
      "Neo4j：Bolt 5 协议直连，Cypher 编辑器 + 交互式节点关系画布、界面改属性与建关系、PROFILE 计划及 O(1) 图谱超级节点体检",
      "Elasticsearch / OpenSearch：Kibana Dev Tools 控制台、ES|QL 与 size:0 原生聚合表格、Mapping/分片体检，单文档修改带乐观锁保护",
    ],
  },
];

const EN_SERVERS: &[ServerRow] = &[
  ServerRow {
    server: "PostgreSQL",
    tested_version: "16",
    connection_type: "PostgreSQL",
    kind: ServerKind::Relational,
    level: SupportLevel::Supported,
    smoke_counts: "39 / 0 / 0",
    notes: "Full SQL workbench, actual execution plans (EXPLAIN ANALYZE), bind parameters, schema diff, pg_dump backup.",
  },
  ServerRow {
    server: "MySQL",
    tested_version: "8.4",
    connection_type: "MySQL",
    kind: ServerKind::Relational,
    level: SupportLevel::Supported,
    smoke_counts: "42 / 0 / 0",
    notes: "Multi-result CALL support, JSON editor, TLS verification, schema diff, mysqldump backup.",
  },
  ServerRow {
    server: "MySQL 5.7",
    tested_version: "5.7.44",
    connection_type: "MySQL",
    kind: ServerKind::Relational,
    level: SupportLevel::UsableWithGaps,
    smoke_counts: "27+3 / 0 / 0*",
    notes: "TLS must be set to Disable (no ECDHE ciphers in 5.7); column renames restate definitions via CHANGE COLUMN.",
  },
  ServerRow {
    server: "SQLite",
    tested_version: "Bundled",
    connection_type: "SQLite",
    kind: ServerKind::Relational,
    level: SupportLevel::Supported,
    smoke_counts: "18 / 0 / 0",
    notes: "Built in, Windows >260-char paths supported, VACUUM INTO live backup, schema diff and ORM codegen.",
  },
  ServerRow {
    server: "MariaDB",
    tested_version: "11.4",
    connection_type: "MySQL",
    kind: ServerKind::Relational,
    level: SupportLevel::Supported,
    smoke_counts: "43 / 0 / 0",
    notes: "Dedicated preset in connection form; JSON columns are LONGTEXT aliases and edit as text.",
  },
  ServerRow {
    server: "TiDB",
    tested_version: "8.5",
    connection_type: "MySQL",
    kind: ServerKind::Relational,
    level: SupportLevel::Supported,
    smoke_counts: "40 / 0 / 2*",
    notes: "Parses EXPLAIN FORMAT='tidb_json'; warns when DROP is non-transactional; splits combined column + table renames.",
  },
  ServerRow {
    server: "SQL Server",
    tested_version: "2022",
    connection_type: "SQL Server",
    kind: ServerKind::Relational,
    level: SupportLevel::Supported,
    smoke_counts: "33 / 0 / 0",
    notes: "SSMS-compatible GO batching, multiple result sets, estimated & actual XML execution plans, schema diff & codegen.",
  },
  ServerRow {
    server: "Oracle",
    tested_version: "23ai Free (23.26)",
    connection_type: "Oracle (bundled OCI)",
    kind: ServerKind::Relational,
    level: SupportLevel::Supported,
    smoke_counts: "31 / 1 / 0",
    notes: "Instant Client bundled; connect by Service Name or SID; server-side cancel; use SSH tunnel when encryption is needed.",
  },
  ServerRow {
    server: "DuckDB",
    tested_version: "2.0.0 (built in)",
    connection_type: "DuckDB",
    kind: ServerKind::Relational,
    level: SupportLevel::Supported,
    smoke_counts: "19 / 0 / 0",
    notes: "Streams Parquet/JSON without loading whole files into RAM; Windows long paths supported; EXPORT DATABASE backup.",
  },
  ServerRow {
    server: "OceanBase",
    tested_version: "4.4.2 CE (MySQL)",
    connection_type: "MySQL",
    kind: ServerKind::Relational,
    level: SupportLevel::UsableWithGaps,
    smoke_counts: "39 / 0 / 3*",
    notes: "Parses OceanBase CHILD_n JSON plans; disambiguates expression defaults via SHOW CREATE TABLE during structure editing and diff.",
  },
  ServerRow {
    server: "CockroachDB",
    tested_version: "25.2",
    connection_type: "PostgreSQL",
    kind: ServerKind::Relational,
    level: SupportLevel::UsableWithGaps,
    smoke_counts: "39 / 0 / 0",
    notes: "Reads triggers via SHOW CREATE TRIGGER; parses EXPLAIN (VERBOSE) & EXPLAIN ANALYZE; runs schema changes per statement.",
  },
  ServerRow {
    server: "openGauss",
    tested_version: "5.0.3 (PG mode)",
    connection_type: "PostgreSQL",
    kind: ServerKind::Relational,
    level: SupportLevel::UsableWithGaps,
    smoke_counts: "41 / 0 / 0",
    notes: "Dedicated local protocol relay authenticates sha256 and SM3 (GB/T 32905-2016) users seamlessly over configured TLS.",
  },
  ServerRow {
    server: "KingbaseES",
    tested_version: "V9 (PG mode)",
    connection_type: "PostgreSQL",
    kind: ServerKind::Relational,
    level: SupportLevel::Supported,
    smoke_counts: "42 / 0 / 0",
    notes: "Dedicated PG-mode preset (port 54321); auto-filters 9 KingbaseES internal schemas across catalog, ER, completion & diff.",
  },
  ServerRow {
    server: "Dameng DM8",
    tested_version: "V8 (0x7000c)",
    connection_type: "Dameng (opt-in ODBC)",
    kind: ServerKind::Relational,
    level: SupportLevel::UsableWithGaps,
    smoke_counts: "12 / 0 / 0*",
    notes: "Opt-in --features odbc + BYO official driver (Linux/Win x64); visual create/alter table, EXPLAIN FOR plan tree, UTF-8 dm_svc.conf & wide-text CLOB.",
  },
  ServerRow {
    server: "ClickHouse",
    tested_version: "25.8",
    connection_type: "ClickHouse (HTTP)",
    kind: ServerKind::Relational,
    level: SupportLevel::UsableWithGaps,
    smoke_counts: "17 / 0 / 0",
    notes: "HTTP/HTTPS interface; single-row MergeTree edits pin _part + _part_offset and explicit non-transactional batch CSV append.",
  },
  ServerRow {
    server: "MongoDB",
    tested_version: "8.0",
    connection_type: "MongoDB",
    kind: ServerKind::Workspace,
    level: SupportLevel::UsableWithGaps,
    smoke_counts: "34 / 0 / 0",
    notes: "mongosh filter/edit syntax, streaming NDJSON/--jsonArray & aggregate export, collMod index edits, db.runCommand, SRV, TLS & X.509.",
  },
  ServerRow {
    server: "Redis",
    tested_version: "7.4",
    connection_type: "Redis",
    kind: ServerKind::Workspace,
    level: SupportLevel::Supported,
    smoke_counts: "14 / 0 / 0",
    notes: "Standalone, multi-node Sentinel failover (READONLY rediscovery) & Cluster with TLS/mTLS client certificates; SCAN, 6 type editors, CLI.",
  },
  ServerRow {
    server: "Neo4j",
    tested_version: "5.26 LTS / 2026.09",
    connection_type: "Neo4j (Bolt 5)",
    kind: ServerKind::Workspace,
    level: SupportLevel::UsableWithGaps,
    smoke_counts: "10 / 0 / 0",
    notes: "Cypher editor, interactive graph view, visual node & relationship editing, EXPLAIN and PROFILE plans.",
  },
  ServerRow {
    server: "Elasticsearch",
    tested_version: "8.19 / 9.5",
    connection_type: "HTTP / API Key",
    kind: ServerKind::Workspace,
    level: SupportLevel::UsableWithGaps,
    smoke_counts: "7 / 0 / 0",
    notes: "Multi-seed failover, Kibana Dev Tools console, hits/ES|QL/SQL/aggregation tables, mapping viewer, optimistic-concurrency document edits.",
  },
  ServerRow {
    server: "OpenSearch",
    tested_version: "3.8",
    connection_type: "Elasticsearch",
    kind: ServerKind::Workspace,
    level: SupportLevel::UsableWithGaps,
    smoke_counts: "6 / 1 / 0",
    notes: "Shares the Elasticsearch workspace with multi-seed failover, basic auth + TLS, and automatic _cat/_alias read-only catalog fallback (no API key).",
  },
];

const ZH_SERVERS: &[ServerRow] = &[
  ServerRow {
    server: "PostgreSQL",
    tested_version: "16",
    connection_type: "PostgreSQL",
    kind: ServerKind::Relational,
    level: SupportLevel::Supported,
    smoke_counts: "39 / 0 / 0",
    notes: "完整 SQL 工作台、真实执行计划（EXPLAIN ANALYZE）、绑定参数、结构比对、pg_dump 备份。",
  },
  ServerRow {
    server: "MySQL",
    tested_version: "8.4",
    connection_type: "MySQL",
    kind: ServerKind::Relational,
    level: SupportLevel::Supported,
    smoke_counts: "42 / 0 / 0",
    notes: "支持存储过程多结果集、JSON 专用编辑器、TLS 证书校验、结构比对、mysqldump 备份。",
  },
  ServerRow {
    server: "MySQL 5.7",
    tested_version: "5.7.44",
    connection_type: "MySQL",
    kind: ServerKind::Relational,
    level: SupportLevel::UsableWithGaps,
    smoke_counts: "27+3 / 0 / 0*",
    notes: "TLS 需选「禁用」（5.7 无 ECDHE 套件）；改列名自动走 CHANGE COLUMN 重述列定义。",
  },
  ServerRow {
    server: "SQLite",
    tested_version: "随应用内置",
    connection_type: "SQLite",
    kind: ServerKind::Relational,
    level: SupportLevel::Supported,
    smoke_counts: "18 / 0 / 0",
    notes: "开箱即用，支持 Windows 超 260 字符路径、VACUUM INTO 在线备份、结构比对与 ORM 代码生成。",
  },
  ServerRow {
    server: "MariaDB",
    tested_version: "11.4",
    connection_type: "MySQL",
    kind: ServerKind::Relational,
    level: SupportLevel::Supported,
    smoke_counts: "43 / 0 / 0",
    notes: "新建连接有独立入口；JSON 列本质为 LONGTEXT 别名，按文本显示与编辑。",
  },
  ServerRow {
    server: "TiDB",
    tested_version: "8.5",
    connection_type: "MySQL",
    kind: ServerKind::Relational,
    level: SupportLevel::Supported,
    smoke_counts: "40 / 0 / 2*",
    notes: "解析 EXPLAIN FORMAT='tidb_json'；DROP 单独提示不受事务保护；同改列与表名自动拆成两条语句。",
  },
  ServerRow {
    server: "SQL Server",
    tested_version: "2022",
    connection_type: "SQL Server",
    kind: ServerKind::Relational,
    level: SupportLevel::Supported,
    smoke_counts: "33 / 0 / 0",
    notes: "支持 GO 分批、多结果集逐个展示、估算与真实执行计划（STATISTICS XML）、结构比对与代码生成。",
  },
  ServerRow {
    server: "Oracle",
    tested_version: "23ai Free (23.26)",
    connection_type: "Oracle（内置 OCI）",
    kind: ServerKind::Relational,
    level: SupportLevel::Supported,
    smoke_counts: "31 / 1 / 0",
    notes: "内置 Instant Client 免安装；支持按服务名或 SID 连接、服务端取消语句；需加密时走 SSH 隧道。",
  },
  ServerRow {
    server: "DuckDB",
    tested_version: "2.0.0（内置）",
    connection_type: "DuckDB",
    kind: ServerKind::Relational,
    level: SupportLevel::Supported,
    smoke_counts: "19 / 0 / 0",
    notes: "流式直查大 Parquet / JSON 文件不撑内存；支持 Windows 超长路径与 EXPORT DATABASE 备份。",
  },
  ServerRow {
    server: "OceanBase",
    tested_version: "4.4.2 CE（MySQL）",
    connection_type: "MySQL",
    kind: ServerKind::Relational,
    level: SupportLevel::UsableWithGaps,
    smoke_counts: "39 / 0 / 3*",
    notes: "支持用户@租户连接与 CHILD_n 执行计划树；改结构与跨库比对自动扫描 SHOW CREATE TABLE 消歧表达式默认值。",
  },
  ServerRow {
    server: "CockroachDB",
    tested_version: "25.2",
    connection_type: "PostgreSQL",
    kind: ServerKind::Relational,
    level: SupportLevel::UsableWithGaps,
    smoke_counts: "39 / 0 / 0",
    notes: "触发器走 SHOW CREATE TRIGGER 读取；支持 EXPLAIN (VERBOSE) 与 ANALYZE；改结构逐条提交。",
  },
  ServerRow {
    server: "openGauss",
    tested_version: "5.0.3（PG 模式）",
    connection_type: "PostgreSQL",
    kind: ServerKind::Relational,
    level: SupportLevel::UsableWithGaps,
    smoke_counts: "41 / 0 / 0",
    notes: "内置独立运行时协议转发口，自动完成默认 sha256 与国密 SM3（GB/T 32905-2016）登录并保留原 TLS 配置。",
  },
  ServerRow {
    server: "KingbaseES",
    tested_version: "V9（PG 模式）",
    connection_type: "PostgreSQL",
    kind: ServerKind::Relational,
    level: SupportLevel::Supported,
    smoke_counts: "42 / 0 / 0",
    notes: "连接表单内置人大金仓预设（默认端口 54321），自动过滤 9 个内置系统 schema，UTF-8 真库 42 条冒烟全通。",
  },
  ServerRow {
    server: "Dameng DM8",
    tested_version: "V8（0x7000c）",
    connection_type: "Dameng（可选 ODBC）",
    kind: ServerKind::Relational,
    level: SupportLevel::UsableWithGaps,
    smoke_counts: "12 / 0 / 0*",
    notes: "可选 --features odbc 对接本机官方驱动（Linux / Win x64，零闭源随包）；支持可视化建表改结构、EXPLAIN FOR 执行计划树、自动 UTF-8 与宽字符 CLOB。",
  },
  ServerRow {
    server: "ClickHouse",
    tested_version: "25.8",
    connection_type: "ClickHouse（HTTP）",
    kind: ServerKind::Relational,
    level: SupportLevel::UsableWithGaps,
    smoke_counts: "17 / 0 / 0",
    notes: "走 HTTP/HTTPS 接口；MergeTree 单行修改锁定 _part 与 _part_offset，支持显式非事务分批 CSV 追加导入。",
  },
  ServerRow {
    server: "MongoDB",
    tested_version: "8.0",
    connection_type: "MongoDB",
    kind: ServerKind::Workspace,
    level: SupportLevel::UsableWithGaps,
    smoke_counts: "34 / 0 / 0",
    notes: "专属文档工作区：mongosh 语法筛选编辑、流式 NDJSON/--jsonArray 与聚合导出、collMod 改索引、db.runCommand、SRV、TLS 与 X.509。",
  },
  ServerRow {
    server: "Redis",
    tested_version: "7.4",
    connection_type: "Redis",
    kind: ServerKind::Workspace,
    level: SupportLevel::Supported,
    smoke_counts: "14 / 0 / 0",
    notes: "单机、多哨兵故障转移（READONLY 切主重试）与集群，全拓扑支持 TLS/mTLS 客户端证书；SCAN 翻键、六种类型编辑、JSON/pickle 解码与命令行。",
  },
  ServerRow {
    server: "Neo4j",
    tested_version: "5.26 LTS / 2026.09",
    connection_type: "Neo4j（Bolt 5）",
    kind: ServerKind::Workspace,
    level: SupportLevel::UsableWithGaps,
    smoke_counts: "10 / 0 / 0",
    notes: "Cypher 编辑器、结果图视图、界面直接编辑节点与建关系、EXPLAIN 与 PROFILE 执行计划。",
  },
  ServerRow {
    server: "Elasticsearch",
    tested_version: "8.19 / 9.5",
    connection_type: "HTTP / API Key",
    kind: ServerKind::Workspace,
    level: SupportLevel::UsableWithGaps,
    smoke_counts: "7 / 0 / 0",
    notes: "多 seed 节点故障转移、Kibana Dev Tools 控制台、hits / ES|QL / SQL / 聚合结果表格、映射查看与带乐观锁的单文档增删改。",
  },
  ServerRow {
    server: "OpenSearch",
    tested_version: "3.8",
    connection_type: "Elasticsearch",
    kind: ServerKind::Workspace,
    level: SupportLevel::UsableWithGaps,
    smoke_counts: "6 / 1 / 0",
    notes: "共用 Elasticsearch 工作区，支持多节点故障转移、账号口令与 TLS，只读账号遇 403 自动降级 _cat/_alias 列对象树（无 API Key）。",
  },
];

const EN_FAQ: &[FaqItem] = &[
  FaqItem {
    question: "Is DataOmni really free for commercial work?",
    answer: "Yes. DataOmni is released under the permissive MIT License. Individuals, startups, and enterprise teams can use it without seat fees, mandatory accounts, or artificial caps on open tabs and saved connections.",
  },
  FaqItem {
    question: "Does DataOmni collect telemetry or upload my queries, schemas, or passwords?",
    answer: "No. Connections go straight from your machine (or your configured SSH jump host) to your database. Passwords, SSH key passphrases, and AI API keys live exclusively in your OS keychain (macOS Keychain, Windows Credential Manager, or Linux Secret Service) — never in plaintext JSON. The only background network call is a once-per-day version check (via dl.dataomni.dev with GitHub Releases fallback), which you can disable in Settings → About & Diagnostics. AI features are off by default and can even be compiled out via Cargo's --no-default-features for air-gapped intranets.",
  },
  FaqItem {
    question: "Why does Oracle work out of the box without installing Instant Client manually?",
    answer: "Every official DataOmni installer bundles Oracle Instant Client (Basic Light) under Oracle's redistributable license (included in the package). On macOS and Windows you just enter your host and Service Name or SID; on Linux, .deb and .rpm packages declare the standard system libaio dependency.",
  },
  FaqItem {
    question: "Are installers signed, and why might Windows SmartScreen warn on first launch?",
    answer: "All installers are built reproducibly on GitHub Actions from public source. macOS releases (v1.2.1+) are signed with an Apple Developer ID and notarized by Apple, so both Homebrew Cask (brew install --cask dataomni-rs/tap/dataomni) and the .dmg open directly without Gatekeeper prompts. Windows builds do not yet carry a paid EV code-signing certificate — click \"More info\" → \"Run anyway\" once on first launch.",
  },
  FaqItem {
    question: "Which AI tools work with DataOmni MCP & CLI, and how is PROD protected?",
    answer: "DataOmni implements standard stdio MCP (JSON-RPC 2.0) alongside structured CLI JSON output, so it works out of the box with Claude Code, Codex, Cursor, Windsurf, GitHub Copilot, Gemini CLI, Zed, and Claude Desktop. Agent access is off by default on every connection; enabling read-only access binds an HMAC capability to your keychain secret so editing connections.json cannot bypass it. Production (PROD) connections are unconditionally hidden, and every query must pass both a dialect-specific read-only lexer gate and a database read-only transaction ending in ROLLBACK.",
  },
  FaqItem {
    question: "Will upgrading (or rolling back) wipe my saved connections, open tabs, or query history?",
    answer: "No. DataOmni enforces an automated on-disk compatibility gate (fixtures/on-disk-0.5): unknown future fields or driver types in connections.json are preserved verbatim on save, and older builds refuse to overwrite workspace or history snapshots written by a newer schema version.",
  },
];

const ZH_FAQ: &[FaqItem] = &[
  FaqItem {
    question: "DataOmni 完全免费吗？在公司商业项目里用有没有授权风险？",
    answer: "完全免费。DataOmni 采用宽松的 MIT 开源许可证发布，个人开发者与企业商业环境均可自由使用，不设账号登录，也没有「免费版最多开几个标签页或存几条连接」的人为限制。",
  },
  FaqItem {
    question: "数据库口令、查询语句或表里的数据会上传到外部服务器吗？",
    answer: "绝不会。所有连接均从你的本机（或你配置的 SSH 跳板机）直连目标数据库，没有任何遥测埋点或云同步服务。数据库口令、SSH 私钥密码与 AI API Key 只存入操作系统钥匙串（macOS 钥匙串、Windows 凭据管理器、Linux Secret Service），磁盘上的 connections.json 从不落盘明文。唯一可选的联网请求是每天最多一次检查新版本（优先访问 dl.dataomni.dev，不可达时回退 GitHub Releases），可在「设置 → 关于与诊断」中随时关闭；内网或信创环境还可通过 --no-default-features 编译完全剔除 AI 模块的构建。",
  },
  FaqItem {
    question: "为什么连 Oracle 不用像别的工具那样自己下 Instant Client 配环境变量？",
    answer: "DataOmni 在全平台安装包内直接随包集成了允许分发的 Oracle Instant Client（Basic Light，随包附带官方许可原文）。macOS 与 Windows 装完填上服务名或 SID 即可直连；Linux 下 .deb / .rpm 包已声明系统 libaio 依赖。",
  },
  FaqItem {
    question: "安装包有代码签名吗？Windows 首次弹出 SmartScreen 怎么处理？",
    answer: "全平台安装包均由 GitHub Actions 从公开源码自动构建。macOS 安装包（v1.2.1 起）已由 Apple Developer ID 签名并通过 Apple 官方公证，无论是通过 Homebrew（brew install --cask dataomni-rs/tap/dataomni）还是下载 .dmg 拖入「应用程序」均可直接打开。Windows 暂未购买代码签名证书，首次启动在弹窗点「更多信息」→「仍要运行」即可，之后打开不再提示。",
  },
  FaqItem {
    question: "除了 Claude Code，还能适配 Codex、Cursor 等其他 AI 工具吗？会不会误触生产库？",
    answer: "全部原生适配。dataomni mcp 实现标准 stdio MCP 协议，无头 dataomni CLI 配合 SKILL.md 输出标准结构化 JSON，可直接接入 Claude Code、Codex、Cursor、Windsurf、GitHub Copilot、Gemini CLI、Zed 与 Claude Desktop 等任意工具。每条连接的 Agent 访问默认关闭；开启只读时由钥匙串口令签发 HMAC 凭证，篡改本地 JSON 无法越权；生产环境（PROD）连接在架构层彻底隐身，且所有查询均经过「方言词法白名单 + 数据库只读事务 ROLLBACK」双保险。",
  },
  FaqItem {
    question: "以后升级新版本（或者临时退回旧版本）会丢连接配置、工作区标签和历史记录吗？",
    answer: "不会。仓库有专门的落盘兼容门禁（fixtures/on-disk-0.5）：遇到不认识的新增连接类型或字段会原样保留写回；若旧版本读到新版本写出的工作区快照或查询历史，会自动跳过覆盖，做到升级不丢东西、降级不毁配置。",
  },
];

const EN_AI_LOOP_STEPS: &[AiLoopStep] = &[
  AiLoopStep {
    number: "01",
    title: "Configure once in GUI",
    detail: "Add your DEV / TEST / STAGING DB & SSH tunnel, save to OS keychain, and toggle Agent Read-only.",
    badge: "Keychain + HMAC",
  },
  AiLoopStep {
    number: "02",
    title: "Close the desktop app",
    detail: "No idle window or background daemon needed — the same binary runs headlessly from your shell or AI tool.",
    badge: "Zero GUI Overhead",
  },
  AiLoopStep {
    number: "03",
    title: "Let AI query safely",
    detail: "Attach SKILL.md + dataomni CLI or stdio MCP. PROD is physically invisible and writes fail with exit code 3.",
    badge: "PROD Hidden · Exit 3",
  },
];

const ZH_AI_LOOP_STEPS: &[AiLoopStep] = &[
  AiLoopStep {
    number: "01",
    title: "GUI 里一次配好",
    detail: "配好 DEV / TEST / STAGING 连接与 SSH 隧道、密码存系统钥匙串，手动开启「只读」授权。",
    badge: "钥匙串 + HMAC",
  },
  AiLoopStep {
    number: "02",
    title: "直接关掉桌面窗口",
    detail: "无需常驻数据库客户端，也无需在 .env 或提示词里贴密码；同一个二进制可完全无头运行。",
    badge: "无头零常驻",
  },
  AiLoopStep {
    number: "03",
    title: "交给 AI 安全查库",
    detail:
      "把 SKILL.md + dataomni CLI 或 stdio MCP 交给 AI 自动查表排障；PROD 物理隐身、写语句硬拦截。",
    badge: "PROD 隐身 · Exit 3",
  },
];

const EN_HERO_FLOW: HeroFlowDemo = HeroFlowDemo {
  aria_label: "Interactive headless AI database workflow demonstration",
  bar_title: "Headless AI Flow · Live",
  pause_label: "Pause",
  play_label: "Play",
  step_setup_label: "01 Configure once",
  step_closed_label: "02 Close GUI",
  step_query_label: "03 AI queries safely",
  svg_aria_label: "Architecture flow from DataOmni GUI and OS Keychain to headless dataomni CLI, allowing DEV queries while blocking PROD",
  node_gui_title: "DataOmni GUI",
  node_gui_setup: "DEV + SSH · Keychain",
  node_gui_closed: "Closed · 0 MB GUI",
  node_agent_title: "AI Agent",
  node_agent_sub: "Claude · Codex · Cursor",
  node_core_top: "KEYCHAIN · HMAC",
  node_core_sub: "SKILL.md · MCP",
  node_core_bottom: "READ-ONLY GATE",
  node_dev_sub: "DEV · JSON ✓",
  node_prod_sub: "PROD · HIDDEN",
  setup_line_comment: "# 1. Configure DEV/TEST + SSH once in GUI, enable Read-only",
  setup_line_ok: "✓ shop_dev saved in OS Keychain · HMAC-SHA256 grant signed",
  setup_line_lock: "PROD shop_prod stays locked & invisible to all agents",
  closed_line_comment: "# 2. Quit DataOmni completely (Cmd+Q · 0 MB idle GUI)",
  closed_line_cmd: "dataomni guide > ~/.claude/skills/dataomni/SKILL.md",
  closed_line_ok: "✓ Same signed binary runs headlessly · zero .env secrets",
  query_line_conn_comment: "# → [\"shop_dev\"]  (shop_prod hidden)",
  query_line_sql: "\"SELECT status, COUNT(*) FROM orders\"",
  query_line_refused: "refused: not read-only (exit 3)",
  foot_skill_link: "SKILL.md",
  foot_workflow_link: "Full AI workflow",
};

const ZH_HERO_FLOW: HeroFlowDemo = HeroFlowDemo {
  aria_label: "交互式无头 AI 查库闭环演示",
  bar_title: "无头 AI 查库闭环 · 实景演示",
  pause_label: "暂停",
  play_label: "播放",
  step_setup_label: "01 GUI 配一次",
  step_closed_label: "02 关掉窗口",
  step_query_label: "03 AI 安全查库",
  svg_aria_label: "架构流向图：GUI 一次配置并存密进系统钥匙串，关闭窗口后 AI 经无头 dataomni 访问测试库，生产库物理隐身且写操作硬拦截",
  node_gui_title: "DataOmni GUI",
  node_gui_setup: "配测试库 + SSH 存密",
  node_gui_closed: "窗口已关闭 · 0 MB",
  node_agent_title: "AI 编程助手",
  node_agent_sub: "Claude · Codex · Cursor",
  node_core_top: "钥匙串 · HMAC",
  node_core_sub: "SKILL.md · MCP",
  node_core_bottom: "双重只读闸门",
  node_dev_sub: "测试库 · JSON ✓",
  node_prod_sub: "生产库 · 物理隐身",
  setup_line_comment: "# 1. GUI 配好测试库与 SSH，密码存钥匙串并开「只读」",
  setup_line_ok: "✓ shop_dev 已签发本机钥匙串 HMAC-SHA256 只读凭证",
  setup_line_lock: "PROD 生产库 shop_prod 默认锁定，对 AI 物理隐身",
  closed_line_comment: "# 2. 直接关掉桌面端窗口（Cmd+Q · 零常驻内存）",
  closed_line_cmd: "dataomni guide > ~/.claude/skills/dataomni/SKILL.md",
  closed_line_ok: "✓ 同一个已签名二进制无头就绪 · 磁盘零明文密码",
  query_line_conn_comment: "# → [\"shop_dev\"]（shop_prod 隐身）",
  query_line_sql: "\"SELECT status, COUNT(*) FROM orders\"",
  query_line_refused: "拦截：非只读语句 (exit 3)",
  foot_skill_link: "SKILL.md",
  foot_workflow_link: "完整无头方案",
};

pub static EN_COPY: PageCopy = PageCopy {
  locale: Locale::En,
  meta_title: "DataOmni — Native Rust GUI for SQL, MongoDB, Redis & Oracle",
  meta_description: "MIT native Rust database client for SQL, Oracle, MongoDB, Redis, Neo4j & ES. Previewed SQL edits, OS keychain, and headless read-only CLI + SKILL.md & MCP.",
  og_image_alt: "DataOmni native desktop database client for SQL, MongoDB, Redis, Neo4j, and Elasticsearch",
  skip_to_content: "Skip to main content",
  nav_workflows: "Workflows",
  nav_compatibility: "Databases",
  nav_compare: "Compare",
  nav_faq: "FAQ",
  nav_install: "Download",
  theme_light: "Light",
  theme_dark: "Dark",
  hero_title: "Native Rust database client. Headless read-only engine for AI.",
  hero_lead: "Tauri 2 + Rust across 19 SQL & NoSQL engines with zero plaintext passwords. Configure test DBs & SSH once, close the GUI, and let Claude Code, Codex, or Cursor query headlessly via dataomni CLI + SKILL.md or MCP — with PROD hidden.",
  hero_flow: &EN_HERO_FLOW,
  primary_download_default: "Download DataOmni",
  primary_cta_macos: "Download for macOS (.dmg)",
  primary_cta_windows: "Download for Windows (.exe)",
  primary_cta_linux: "Download for Linux (.deb)",
  hero_ai_cta: "AI Headless Workflow",
  release_notes_cta: "Release notes",
  all_packages_label: "All installers:",
  trust_facts: EN_TRUST_FACTS,
  workbench_aria_label: "DataOmni live workspace views",
  tabs: EN_TABS,
  ecosystem_strip_label: "19 database engines (20 tested server profiles) verified against real instances:",
  engine_badges: ENGINE_BADGES,
  workflows_heading: "Built around how engineers actually debug, edit, and ship data",
  workflows_intro: "From headless AI test-DB queries to previewed row edits and bundled enterprise drivers — every workflow solves a real day-to-day failure mode.",
  wf_native: WorkflowStory {
    title: "Native Rust speed, with Oracle and enterprise quirks solved out of the box",
    lead: "One lightweight desktop binary for PostgreSQL, Oracle, MongoDB, Redis, Neo4j, and Elasticsearch — zero JVM bloat or driver-path hunting.",
    bullets: &[
      "Single Tauri 2 + Rust binary using OS WebView, with built-in DuckDB 2.0 streaming local CSV, Parquet, and JSON offline.",
      "Bundles Oracle Instant Client (Basic Light), openGauss sha256/SM3 local relay, and KingbaseES presets right inside the installer.",
      "Pinpoints which layer failed on connect: DNS lookup, refused TCP port, TLS handshake, SSH host key, or credentials.",
    ],
  },
  wf_native_panel_bar: "Runtime & zero-ceremony stack",
  wf_native_specs: EN_NATIVE_SPECS,
  wf_guardrails: WorkflowStory {
    title: "Excel-grade grid ergonomics with zero silent blur commits",
    lead: "Filter, compare, and batch-edit wide tables at spreadsheet speed — without ever risking a silent UPDATE or overwriting another session's change.",
    bullets: &[
      "Rectangular cell selection with exact BigInt sum/avg/min/max, quick filters, Shift+click multi-sort, 2-row diff, and SQL IN (...) copy.",
      "Every edit, delete, and Cmd+D fill queues locally and previews exact parameterized SQL with original-value WHERE checks — rolling back on mismatch.",
      "Explicit DEV, TEST, STAGING, and PROD environment badges enforce stricter confirmation before DROP, TRUNCATE, or unguarded writes.",
    ],
  },
  sql_preview_bar: "Queued edit preview · 1 cell modified",
  sql_preview_note: "If another session changed price from 429 in the meantime, affected_rows is 0 and the entire batch rolls back.",
  wf_schema: WorkflowStory {
    title: "DuckDB profiling, multi-engine checkups, schema diff & deterministic codegen",
    lead: "Run column diagnostics, engine-native health checks, cross-DB schema sync, and ORM code generation completely offline.",
    bullets: &[
      "Built-in DuckDB profiles columns in milliseconds (null spikes, outliers, histograms, correlations) and reconciles local CSV/Parquet files.",
      "On-demand active sessions & lock waits for SQL, plus read-only checkups for Redis (BigKey/TTL), MongoDB (schema drift/zombie indexes), ES, and Neo4j.",
      "Diff two schemas into reviewable DDL scripts, inspect >10x skew execution plans, export ER diagrams, and generate Prisma, TypeORM, SeaORM, or sqlx models.",
    ],
  },
  schema_panel_bar: "Schema diff & deterministic Rust / TypeScript codegen",
  schema_panel_note: "Generated directly from live catalog metadata — 100% deterministic, offline, and repeatable.",
  wf_agents: WorkflowStory {
    title: "Configure test DBs once, close the GUI, and let AI query headlessly",
    lead: "Hand dataomni CLI + SKILL.md (or stdio MCP) to Claude Code, Codex, Cursor, Windsurf, or Gemini CLI. Reuse your saved SSH tunnels and OS keychain secrets without ever pasting a password — while PROD stays invisible.",
    bullets: &[
      "Opt-in per non-production connection: enabling Read-only signs an HMAC-SHA256 grant in your OS keychain so editing JSON on disk cannot unlock access.",
      "Production (PROD) connections are physically hidden from both headless dataomni CLI and dataomni mcp.",
      "Every query passes a dialect read-only lexer gate plus a database READ ONLY transaction ending in ROLLBACK (writes exit with code 3).",
    ],
  },
  agents_loop_steps: EN_AI_LOOP_STEPS,
  agents_guide_cta: "Explore AI Workflow",
  agents_skill_cta: "SKILL.md",
  agents_cli_docs_cta: "CLI Reference",
  agents_mcp_docs_cta: "MCP Guide",
  agents_terminal_bar: "Headless dataomni CLI · MCP",
  agents_cli_comment: "# Export drop-in SKILL.md for Claude Code, Codex, or Cursor",
  agents_mcp_cmd_note: "Standard stdio MCP — pick your OS and AI tool, then copy:",
  agents_mcp_windows_note: "Uses the default Windows NSIS install directory (%LOCALAPPDATA%\\DataOmni\\dataomni.exe; MSI defaults to C:\\Program Files\\DataOmni\\dataomni.exe). If you chose a custom directory during installation, point to dataomni.exe inside that folder (and replace <USER> in mcp.json).",
  agents_mcp_aria_label: "MCP client configuration presets",
  agents_mcp_os_aria_label: "Operating system for MCP command",
  mcp_presets: MCP_PRESETS,
  copy_label: "Copy",
  copied_label: "Copied",
  compare_heading: "How DataOmni compares",
  compare_intro: "An honest look at architectural trade-offs across desktop database clients.",
  compare_col_dimension: "Dimension",
  compare_col_dataomni: "DataOmni",
  compare_col_jvm: "JVM Suites (e.g. DBeaver)",
  compare_col_commercial: "Commercial Native (e.g. TablePlus / Navicat)",
  compare_rows: EN_COMPARE_ROWS,
  compare_footnote: "Where others still win: if your workflow depends on DB2, Teradata, Snowflake, or dozens of legacy JDBC drivers, DBeaver or long-standing commercial suites offer broader long-tail coverage. If your daily stack is PostgreSQL, MySQL, Oracle, SQL Server, SQLite, DuckDB, ClickHouse, and MongoDB / Redis / Neo4j / Elasticsearch — and you want native speed, explicit SQL guardrails, MIT licensing, and safe local MCP — DataOmni is purpose-built for you.",
  compatibility_heading: "19 engines across 20 real-server-tested profiles",
  compatibility_intro: "Every supported database is verified by automated smoke suites against real server instances (src-tauri/tests/*_smoke.rs), never assumed from wire-protocol similarity.",
  ecosystem_cards: EN_ECOSYSTEM_CARDS,
  ledger_drawer_summary: "Inspect full 20-server smoke-test compatibility ledger (versions, test counts & known gaps)",
  ledger_drawer_hint: "Counts show passed / skipped / fixture-unsupported",
  filter_all: "All 20 servers",
  filter_relational: "Relational & SQL (15)",
  filter_workspaces: "Document, KV, Graph & Search (5)",
  col_server: "Server",
  col_version: "Tested",
  col_driver: "Connection type",
  col_status: "Status",
  col_smoke: "Smoke (P/S/F)",
  col_notes: "Verified behavior & known gaps",
  status_supported: "Supported",
  status_gaps: "Usable, with gaps",
  servers: EN_SERVERS,
  faq_heading: "Frequently asked questions",
  faq_intro: "Straight answers on licensing, credential security, code signing, and agent safety.",
  faq_items: EN_FAQ,
  install_heading: "Download DataOmni",
  install_intro: "Oracle Instant Client (Basic Light) is bundled in every package. macOS builds are signed with an Apple Developer ID and notarized by Apple; Windows builds require a one-time SmartScreen confirmation.",
  macos_title: "macOS (Apple Silicon)",
  macos_meta: "macOS 12+ · arm64 · Signed & Notarized (.dmg / Homebrew)",
  macos_note: "Signed & notarized by Apple — drag to /Applications, or install via Homebrew (also links dataomni CLI):",
  windows_title: "Windows (x64)",
  windows_meta: "Windows 10/11 · per-user NSIS (.exe) or machine-wide MSI",
  windows_note: "On first launch, click \"More info\" → \"Run anyway\" in Windows SmartScreen. ARM64 Windows runs the x64 build under emulation.",
  linux_title: "Linux (x64)",
  linux_meta: "glibc 2.34+ (Ubuntu 22.04+, Fedora 42+) · .deb & .rpm",
  linux_note: "Saving passwords requires an unlocked Secret Service keyring (such as gnome-keyring). Install via apt or dnf:",
  install_cdn_prefix: "Direct downloads are served via our global CDN (dl.dataomni.dev). Verify integrity with ",
  install_cdn_middle: ", or use the ",
  install_github_mirror_label: "GitHub Releases mirror",
  install_cdn_suffix: ".",
  footer_summary: "DataOmni — MIT-licensed native desktop database client.",
  footer_releases: "Releases & SHA-256",
  footer_issues: "Issues",
  footer_license: "MIT License",
};

pub static ZH_COPY: PageCopy = PageCopy {
  locale: Locale::Zh,
  meta_title: "DataOmni — 原生 Rust 数据库客户端 | SQL · MongoDB · Redis",
  meta_description: "MIT 开源跨平台数据库客户端（Tauri 2 + Rust），连齐 PostgreSQL、MySQL、Oracle、ClickHouse、MongoDB、Redis、Neo4j 与 ES。改表先审 SQL、钥匙串存密、内置无头只读 CLI、SKILL.md 与 MCP。",
  og_image_alt: "DataOmni 原生跨平台桌面数据库客户端界面预览（支持关系库、MongoDB、Redis、Neo4j 与 ES）",
  skip_to_content: "跳到主要内容",
  nav_workflows: "核心体验",
  nav_compatibility: "支持引擎",
  nav_compare: "选型对比",
  nav_faq: "常见问题",
  nav_install: "下载安装",
  theme_light: "浅色",
  theme_dark: "深色",
  hero_title: "原生轻量数据库客户端，AI 无头只读查库底座。",
  hero_lead: "Tauri 2 + Rust 原生覆盖 19 种 SQL 与 NoSQL 引擎、零明文密码。GUI 里配好测试库与 SSH 后直接关掉窗口，把无头 dataomni CLI + SKILL.md 或只读 MCP 交给 AI 自动查库——生产库物理隐身。",
  hero_flow: &ZH_HERO_FLOW,
  primary_download_default: "免费下载 DataOmni",
  primary_cta_macos: "下载 macOS 版（Apple Silicon .dmg）",
  primary_cta_windows: "下载 Windows 版（x64 .exe）",
  primary_cta_linux: "下载 Linux 版（x64 .deb）",
  hero_ai_cta: "AI 无头查库工作流",
  release_notes_cta: "版本说明",
  all_packages_label: "全平台安装包：",
  trust_facts: ZH_TRUST_FACTS,
  workbench_aria_label: "DataOmni 真实工作台界面切换预览",
  tabs: ZH_TABS,
  ecosystem_strip_label: "19 种数据库引擎（20 份真库实测档案）全部经真实实例冒烟验证：",
  engine_badges: ENGINE_BADGES,
  workflows_heading: "针对数据库客户端最痛的四个瞬间重新设计",
  workflows_intro: "从无头 AI 自动化查测试库、防覆盖事务改表，到内置 Oracle 与多引擎体检——每一处都直击日常开发真实痛点。",
  wf_native: WorkflowStory {
    title: "原生 Rust 秒开，连 Oracle 与国产兼容库也免折腾",
    lead: "一个轻量原生安装包覆盖 PostgreSQL、Oracle、MongoDB、Redis、Neo4j 与 ES，告别多客户端切换与驱动折腾。",
    bullets: &[
      "Tauri 2 + Rust 复用系统 WebView，内置 DuckDB 2.0 离线流式直查本地 CSV / Parquet / JSON 文件。",
      "随包内置 Oracle Instant Client（Basic Light）、openGauss sha256/国密 SM3 本地转发口与人大金仓预设。",
      "连不上时精准定位故障层：DNS 解析、TCP 端口拒绝、TLS 握手、SSH 指纹变更或账号凭据错误。",
    ],
  },
  wf_native_panel_bar: "原生运行栈与开箱即用能力",
  wf_native_specs: ZH_NATIVE_SPECS,
  wf_guardrails: WorkflowStory {
    title: "类 Excel 网格效率，叠加绝不「失焦暗自提交」的写护栏",
    lead: "像电子表格一样排查与批量改数据，同时彻底杜绝鼠标失焦悄悄发 UPDATE 或静默覆盖他人修改。",
    bullets: &[
      "矩形拖拽框选实时精确 BigInt 求和/均值/最值、右键快筛、Shift+点击多列排序、双行对比与单列 SQL IN (…) 提取。",
      "增删改与 Cmd+D 批量填充一律入队预览真实参数化 SQL，WHERE 校验原值并核对受影响行数，不符立即整批回滚。",
      "连接自带 DEV / TEST / STAGING / PROD 颜色与文字环境档位，对 DROP、TRUNCATE 与无条件写操作分级拦截。",
    ],
  },
  sql_preview_bar: "待提交变更预览 · 已修改 1 个单元格",
  sql_preview_note: "若提交前其他会话已将 price 改离 429，受影响行数为 0，整批变更立即回滚，绝不静默覆盖。",
  wf_schema: WorkflowStory {
    title: "DuckDB 画像体检、多引擎诊断、结构比对与确定性代码生成",
    lead: "把列级数据质量体检、多引擎健康诊断、双库结构同步与模型代码生成收进离线确定性工作流。",
    bullets: &[
      "内置受控内存 DuckDB 毫秒级生成列画像（空值、异常值、直方图、相关性），并支持附加本地 CSV/Parquet 对账与出图。",
      "按需刷新关系库活跃会话与锁等待，内置 Redis（前缀内存/BigKey/TTL）、MongoDB（Schema 漂移/僵尸索引）、ES 与 Neo4j 体检。",
      "双库结构比对输出可审阅同步脚本，可视化标出 10 倍偏差执行计划算子，导出 ER 图并生成 Prisma / TypeORM / SeaORM / sqlx 模型。",
    ],
  },
  schema_panel_bar: "双库结构差异同步 & 确定性模型代码生成",
  schema_panel_note: "直接从实时表目录元数据确定性推导——完全离线、零幻觉、每次输出一致。",
  wf_agents: WorkflowStory {
    title: "配好测试库就能关掉 GUI，把只读查库安全交给 AI",
    lead: "把无头 dataomni CLI + SKILL.md（或标准 stdio MCP）交给 Claude Code、Codex、Cursor 或 Gemini CLI——直接复用已配好的 SSH 隧道与系统钥匙串自动查测试库，全程零密码粘贴，生产库物理隐身。",
    bullets: &[
      "每条非生产连接默认关闭授权；开启「只读」后用钥匙串口令签发 HMAC-SHA256 凭证，手工改 JSON 无法越权。",
      "标记为生产环境（PROD）的连接对无头 dataomni CLI 与 dataomni mcp 均物理不可见，从根源杜绝误触线上库。",
      "每条语句必过「方言只读词法闸门 + 数据库 READ ONLY 事务 ROLLBACK」双保险，写语句与 DDL 直接拒绝（exit code 3）。",
    ],
  },
  agents_loop_steps: ZH_AI_LOOP_STEPS,
  agents_guide_cta: "查看完整 AI 无头查库工作流",
  agents_skill_cta: "SKILL.md",
  agents_cli_docs_cta: "CLI 参考",
  agents_mcp_docs_cta: "MCP 配置指南",
  agents_terminal_bar: "无头 dataomni CLI · MCP",
  agents_cli_comment: "# 导出 SKILL.md，交给 Claude Code、Codex、Cursor 或任意 Agent",
  agents_mcp_cmd_note: "标准 stdio MCP 协议，选择操作系统与 AI 工具即可一键复制：",
  agents_mcp_windows_note: "默认按 Windows NSIS 安装目录生成（%LOCALAPPDATA%\\DataOmni\\dataomni.exe；MSI 默认在 C:\\Program Files\\DataOmni\\dataomni.exe）。若安装时自定义了安装目录，请改为自定义目录下的 dataomni.exe（mcp.json 中的 <USER> 请替换为本机用户名）。",
  agents_mcp_aria_label: "MCP 客户端配置预设切换",
  agents_mcp_os_aria_label: "MCP 命令操作系统切换",
  mcp_presets: MCP_PRESETS,
  copy_label: "复制",
  copied_label: "已复制",
  compare_heading: "客观选型对比",
  compare_intro: "不同技术路线各有取舍，把架构事实摊开，方便你判断 DataOmni 是否适合手头的工作流。",
  compare_col_dimension: "对比维度",
  compare_col_dataomni: "DataOmni",
  compare_col_jvm: "JVM 系综合工具（如 DBeaver）",
  compare_col_commercial: "商业原生客户端（如 TablePlus / Navicat）",
  compare_rows: ZH_COMPARE_ROWS,
  compare_footnote: "坦诚说明边界：如果你的业务重度依赖 DB2、Teradata、Snowflake 或数十种冷门遗留 JDBC 数据源，DBeaver 或老牌商业套件的插件覆盖面依然更广；如果你的主力栈是 PostgreSQL、MySQL、Oracle、SQL Server、SQLite、DuckDB、ClickHouse 以及 MongoDB / Redis / Neo4j / ES，且看重原生轻量、MIT 免费商用、改表防覆盖与安全的本地 AI MCP，DataOmni 就是专门为你打磨的。",
  compatibility_heading: "19 种引擎、20 份服务端真库实测验收",
  compatibility_intro: "不靠「协议兼容」做纸面宣传。每一种列出的服务端，都连上真实数据库跑完自动化冒烟套件（src-tauri/tests/*_smoke.rs），并如实记录已知边界。",
  ecosystem_cards: ZH_ECOSYSTEM_CARDS,
  ledger_drawer_summary: "展开全部 20 种服务端真库实测兼容明细（实测版本、冒烟用例数与已知边界）",
  ledger_drawer_hint: "计数依次为：通过 / 跳过 / 夹具不支持",
  filter_all: "全部 20 种服务端",
  filter_relational: "关系型与 SQL（15）",
  filter_workspaces: "文档 / 键值 / 图 / 搜索（5）",
  col_server: "服务端",
  col_version: "实测版本",
  col_driver: "连接类型",
  col_status: "结论",
  col_smoke: "冒烟用例（过/跳/挂）",
  col_notes: "已验证能力与已知边界",
  status_supported: "完整支持",
  status_gaps: "可用，有已知边界",
  servers: ZH_SERVERS,
  faq_heading: "常见问题",
  faq_intro: "关于开源商用授权、数据与密码隐私、首次打开系统提示以及 AI 工具安全边界的直接解答。",
  faq_items: ZH_FAQ,
  install_heading: "下载安装 DataOmni",
  install_intro: "各平台安装包均已内置 Oracle Instant Client（Basic Light）。macOS 安装包已由 Apple Developer ID 签名并通过 Apple 公证；Windows 首次启动按下方提示放行一次即可。",
  macos_title: "macOS（Apple Silicon）",
  macos_meta: "macOS 12+ · arm64 · 已签名公证（.dmg / Homebrew）",
  macos_note: "已由 Apple Developer ID 签名公证——直接拖入「应用程序」，或通过 Homebrew 安装（自动软链 CLI）：",
  windows_title: "Windows（x64）",
  windows_meta: "Windows 10/11 · 按用户安装 NSIS（.exe）或按机器安装 MSI",
  windows_note: "首次运行遇到 SmartScreen 提示时，点「更多信息」→「仍要运行」。ARM64 Windows 可经系统转译运行 x64 包。",
  linux_title: "Linux（x64）",
  linux_meta: "glibc 2.34+（Ubuntu 22.04+、Fedora 42+）· .deb 与 .rpm",
  linux_note: "保存数据库口令需要桌面会话已解锁 Secret Service（如 gnome-keyring）。安装命令：",
  install_cdn_prefix: "安装包默认通过全球 CDN（dl.dataomni.dev）直连分发。可下载 ",
  install_cdn_middle: " 校验完整性，或切换 ",
  install_github_mirror_label: "GitHub Releases 备用源",
  install_cdn_suffix: "。",
  footer_summary: "DataOmni — MIT 开源的原生桌面数据库客户端。",
  footer_releases: "版本发布与 SHA-256",
  footer_issues: "问题反馈",
  footer_license: "MIT 许可证",
};

// ============================================================================
// AI HEADLESS WORKFLOW LANDING PAGE (/ai-workflow/ & /zh/ai-workflow/)
// ============================================================================

const EN_AI_INSTALL_TABS: &[CodeTab] = &[
  CodeTab {
    id: "macos",
    os_targets: "macos",
    label: "macOS",
    lang: CodeLang::Shell,
    copy_text: Some("mkdir -p ~/.claude/skills/dataomni && dataomni guide > ~/.claude/skills/dataomni/SKILL.md"),
    raw_code: "# Export SKILL.md matching your binary\nmkdir -p ~/.claude/skills/dataomni\ndataomni guide \\\n  > ~/.claude/skills/dataomni/SKILL.md\n\n# Or pull the hosted SKILL.md directly\ncurl -fsSL https://dataomni.dev/SKILL.md \\\n  -o ~/.claude/skills/dataomni/SKILL.md",
  },
  CodeTab {
    id: "windows",
    os_targets: "windows",
    label: "Windows (PowerShell)",
    lang: CodeLang::PowerShell,
    copy_text: Some("New-Item -ItemType Directory -Force \"$HOME\\.claude\\skills\\dataomni\" | Out-Null; dataomni guide | Set-Content -Encoding utf8 \"$HOME\\.claude\\skills\\dataomni\\SKILL.md\""),
    raw_code: "# Export UTF-8 SKILL.md from dataomni.exe\n$dir = \"$HOME\\.claude\\skills\\dataomni\"\nNew-Item -ItemType Directory -Force $dir | Out-Null\ndataomni guide |\n  Set-Content -Encoding utf8 \"$dir\\SKILL.md\"\n\n# Or download the hosted SKILL.md\nInvoke-WebRequest \"https://dataomni.dev/SKILL.md\" `\n  -OutFile \"$dir\\SKILL.md\"",
  },
  CodeTab {
    id: "linux",
    os_targets: "linux",
    label: "Linux",
    lang: CodeLang::Shell,
    copy_text: Some("mkdir -p ~/.claude/skills/dataomni && dataomni guide > ~/.claude/skills/dataomni/SKILL.md"),
    raw_code: "# .deb / .rpm puts /usr/bin/dataomni on PATH\nmkdir -p ~/.claude/skills/dataomni\ndataomni guide \\\n  > ~/.claude/skills/dataomni/SKILL.md\n\n# Or pull the hosted SKILL.md directly\ncurl -fsSL https://dataomni.dev/SKILL.md \\\n  -o ~/.claude/skills/dataomni/SKILL.md",
  },
];

const ZH_AI_INSTALL_TABS: &[CodeTab] = &[
  CodeTab {
    id: "macos",
    os_targets: "macos",
    label: "macOS",
    lang: CodeLang::Shell,
    copy_text: Some("mkdir -p ~/.claude/skills/dataomni && dataomni guide > ~/.claude/skills/dataomni/SKILL.md"),
    raw_code: "# 推荐：由本机二进制导出同版本 SKILL.md\nmkdir -p ~/.claude/skills/dataomni\ndataomni guide \\\n  > ~/.claude/skills/dataomni/SKILL.md\n\n# 或直接从官网拉取托管版 SKILL.md\ncurl -fsSL https://dataomni.dev/SKILL.md \\\n  -o ~/.claude/skills/dataomni/SKILL.md",
  },
  CodeTab {
    id: "windows",
    os_targets: "windows",
    label: "Windows (PowerShell)",
    lang: CodeLang::PowerShell,
    copy_text: Some("New-Item -ItemType Directory -Force \"$HOME\\.claude\\skills\\dataomni\" | Out-Null; dataomni guide | Set-Content -Encoding utf8 \"$HOME\\.claude\\skills\\dataomni\\SKILL.md\""),
    raw_code: "# 推荐：由本机 dataomni.exe 导出 UTF-8 SKILL.md\n$dir = \"$HOME\\.claude\\skills\\dataomni\"\nNew-Item -ItemType Directory -Force $dir | Out-Null\ndataomni guide |\n  Set-Content -Encoding utf8 \"$dir\\SKILL.md\"\n\n# 或直接从官网拉取托管版 SKILL.md\nInvoke-WebRequest \"https://dataomni.dev/SKILL.md\" `\n  -OutFile \"$dir\\SKILL.md\"",
  },
  CodeTab {
    id: "linux",
    os_targets: "linux",
    label: "Linux",
    lang: CodeLang::Shell,
    copy_text: Some("mkdir -p ~/.claude/skills/dataomni && dataomni guide > ~/.claude/skills/dataomni/SKILL.md"),
    raw_code: "# .deb / .rpm 安装后已自带 /usr/bin/dataomni\nmkdir -p ~/.claude/skills/dataomni\ndataomni guide \\\n  > ~/.claude/skills/dataomni/SKILL.md\n\n# 或直接从官网拉取托管版 SKILL.md\ncurl -fsSL https://dataomni.dev/SKILL.md \\\n  -o ~/.claude/skills/dataomni/SKILL.md",
  },
];

const EN_AI_CHECKPOINTS: &[AiCheckpoint] = &[
  AiCheckpoint {
    title: "1. Discover open non-production databases",
    detail: "dataomni connections returns only DEV / TEST / STAGING profiles you explicitly unlocked. Production profiles never appear.",
  },
  AiCheckpoint {
    title: "2. Read real schema & local notes before writing SQL",
    detail: "dictionary and schema return exact columns, types, PKs, FKs, and your local semantics notes so agents stop hallucinating column names.",
  },
  AiCheckpoint {
    title: "3. Profile with DuckDB & bind parameters cleanly",
    detail: "profile summarizes distributions without dumping raw tables into LLM context; query binds :name parameters natively without logging values.",
  },
  AiCheckpoint {
    title: "4. Hard refusal on writes, DDL, or PROD targets",
    detail: "Any UPDATE, DELETE, DROP, multi-statement, or $out/$merge fails at the read-only gate with deterministic exit code 3.",
  },
];

const ZH_AI_CHECKPOINTS: &[AiCheckpoint] = &[
  AiCheckpoint {
    title: "1. 自动发现已开放的非生产测试库",
    detail: "dataomni connections 只返回你明确授权的 DEV / TEST / STAGING 连接；标为 PROD 的生产库永远不会出现在列表里。",
  },
  AiCheckpoint {
    title: "2. 先读真实表结构与本地语义备注，再写 SQL",
    detail: "dictionary 与 schema 直接给出真实字段、类型、主外键和业务语义备注，让 AI 彻底告别瞎猜字段名。",
  },
  AiCheckpoint {
    title: "3. DuckDB 画像降噪 + 命名参数安全查询",
    detail: "profile 在本地用内置 DuckDB 算出空值率与分布摘要，不把整张大表塞爆上下文；query 支持 :name 驱动真绑定且值不入日志。",
  },
  AiCheckpoint {
    title: "4. 写语句、DDL 与生产库一律硬拦截",
    detail: "任何 UPDATE、DELETE、DROP、多语句或 MongoDB $out/$merge 均在词法闸门与只读事务前直接拒绝，返回确定性退出码 3。",
  },
];

const EN_AI_COMPARE_ROWS: &[AiCompareRow] = &[
  AiCompareRow {
    dimension: "Database passwords",
    traditional: "Pasted in plaintext inside .env, mcp.json, or terminal prompts",
    dataomni: "Stored exclusively in macOS Keychain, Windows Credential Manager, or Linux Secret Service",
  },
  AiCompareRow {
    dimension: "Production (PROD) safety",
    traditional: "Relies on system-prompt reminders not to touch the wrong URL",
    dataomni: "PROD connections are physically hidden — omitted from listings and return not_found",
  },
  AiCompareRow {
    dimension: "Local JSON tampering",
    traditional: "Editing a config file silently grants full access to any host",
    dataomni: "Opt-in Read-only grant is HMAC-SHA256 signed by your OS keychain secret (<id>#agent)",
  },
  AiCompareRow {
    dimension: "Write & DDL prevention",
    traditional: "Depends on prompt discipline or remembering to create a separate DB role",
    dataomni: "Dual barrier: dialect read-only lexer gate + DB READ ONLY transaction ending in ROLLBACK (exit 3)",
  },
  AiCompareRow {
    dimension: "SSH tunnels & revocation",
    traditional: "Manual ssh -L scripts and restarting external MCP servers after changes",
    dataomni: "Reuses configured SSH tunnels (persistent in MCP); turning off access in GUI revokes on next call",
  },
];

const ZH_AI_COMPARE_ROWS: &[AiCompareRow] = &[
  AiCompareRow {
    dimension: "数据库口令存放",
    traditional: "明文粘贴在 .env、mcp.json 或聊天提示词里，易随仓库或日志泄露",
    dataomni: "仅存 macOS 钥匙串、Windows 凭据管理器或 Linux Secret Service，磁盘零明文",
  },
  AiCompareRow {
    dimension: "生产库（PROD）隔离",
    traditional: "只能靠提示词口头嘱咐 AI「不要连错库」，本质毫无硬边界",
    dataomni: "PROD 连接在架构层物理隐身——列表不返回，按名强行调用直接报 not_found",
  },
  AiCompareRow {
    dimension: "防本地配置篡改",
    traditional: "任意本地进程改一行配置文件就能把权限放开",
    dataomni: "开启只读时由钥匙串口令签发 HMAC-SHA256 凭证（<id>#agent），手工改 JSON 无法越权",
  },
  AiCompareRow {
    dimension: "写语句与 DDL 拦截",
    traditional: "依赖模型自觉或额外维护只读账号，一旦越权即刻改坏数据",
    dataomni: "方言只读词法白名单 + 数据库 READ ONLY 事务强制 ROLLBACK 双保险，拦截返回退出码 3",
  },
  AiCompareRow {
    dimension: "SSH 隧道与即时撤销",
    traditional: "手写 ssh -L 脚本保活，收回权限还得重启外部 MCP 进程",
    dataomni: "自动复用已配 SSH 隧道（MCP 单会话持久化）；GUI 关闭授权后下一次调用立即失效",
  },
];

pub static EN_AI_WORKFLOW: AiWorkflowCopy = AiWorkflowCopy {
  locale: Locale::En,
  meta_title: "AI Headless DB Workflow — DataOmni CLI, SKILL.md & MCP",
  meta_description: "Configure test DBs & SSH once in DataOmni, close the GUI, and let Claude Code, Codex, or Cursor query headlessly via CLI + SKILL.md or MCP with PROD hidden.",
  og_image_alt: "DataOmni AI Headless Workflow — configure test DBs once, close the GUI, and let AI agents query safely via CLI, SKILL.md, or MCP with PROD hidden",
  breadcrumb_home: "Home",
  breadcrumb_current: "AI Headless Workflow",
  eyebrow: "HEADLESS CLI · SKILL.md · STDIO MCP · PROD HIDDEN",
  hero_title: "Configure your test DB once. Close the GUI. Let AI query safely.",
  hero_lead: "Stop pasting database passwords into .env or third-party MCP configs, and stop keeping a heavy database client open while coding. Set up your DEV / TEST / STAGING connections and SSH tunnels once in DataOmni, close the window, and hand headless read-only access to Claude Code, Codex, Cursor, Windsurf, or Gemini CLI — with PROD physically invisible.",
  primary_cta_prefix: "Download DataOmni",
  skill_cta: "View SKILL.md",
  cli_docs_cta: "CLI Reference",
  mcp_docs_cta: "MCP Setup Guide",
  loop_heading: "The 3-step headless loop",
  loop_intro: "Use the desktop GUI once as your visual connection & keychain vault — then let your terminal agents inspect SQL and NoSQL test databases at full speed.",
  loop_steps: EN_AI_LOOP_STEPS,
  walkthrough_heading: "What an automated debugging loop actually looks like",
  walkthrough_intro: "One headless binary covers PostgreSQL, MySQL, Oracle, SQLite, DuckDB, ClickHouse, MariaDB, TiDB, OceanBase, CockroachDB, openGauss, KingbaseES, MongoDB, Redis, Neo4j, and Elasticsearch.",
  walkthrough_checkpoints: EN_AI_CHECKPOINTS,
  walkthrough_terminal_bar: "Headless agent session · GUI closed",
  walkthrough_terminal_note: "Piped / agent calls automatically emit compact single-line JSON (schema: 1) with zero ANSI codes; interactive terminals pretty-print with syntax color. Raw SQL and bind values are never written to audit logs.",
  setup_heading: "Pick your integration path: SKILL.md + CLI or stdio MCP",
  setup_intro: "Both paths run inside the exact same signed binary and enforce identical keychain grants, read-only gates, and production invisibility.",
  cli_path_badge: "BEST FOR TERMINAL AGENTS & SCRIPTS",
  cli_path_title: "SKILL.md + Headless dataomni CLI",
  cli_path_summary: "Zero background server. Drop SKILL.md into Claude Code, Codex, Antigravity, or Cursor so the agent immediately knows every command, bind flag, and exit code.",
  cli_path_bullets: &[
    "Works across SQL, MongoDB, Redis, Neo4j, Elasticsearch, schema diff, DuckDB profiling, local CSV/Parquet files, and logical backups.",
    "Export SKILL.md directly from your installed binary (dataomni guide) or curl https://dataomni.dev/SKILL.md.",
    "Deterministic exit codes 0–4 tell agents whether to fix SQL syntax (1), request opt-in (2), or halt immediately on write refusal (3).",
  ],
  cli_install_label: "Install SKILL.md for terminal agents",
  cli_install_tabs: EN_AI_INSTALL_TABS,
  cli_path_skill_link: "Open raw SKILL.md",
  cli_path_docs_link: "Read full CLI reference",
  mcp_path_badge: "BEST FOR SSH TUNNELS & IDE / DESKTOP CLIENTS",
  mcp_path_title: "Persistent stdio MCP (dataomni mcp)",
  mcp_path_summary: "Standard JSON-RPC 2.0 over stdio for Claude Code, Codex, Cursor, Windsurf, Copilot, Gemini CLI, Zed, and Claude Desktop — zero shell access required.",
  mcp_path_bullets: &[
    "Reuses a single persistent SSH tunnel across multi-step tool loops, avoiding jump-host MaxStartups / PerSourcePenalties rate limits.",
    "Exposes 13 tools marked readOnlyHint: true (connections, dictionary, schema, ddl, query, explain, profile, diff, test, mongo, redis, neo4j, es).",
    "Intentionally excludes export, backup, and csv-preview so non-shell clients have zero host filesystem side-channels.",
  ],
  mcp_path_bar: "Register dataomni mcp",
  mcp_path_docs_link: "Read full MCP setup guide",
  safety_heading: "Security by architecture, not prompt promises",
  safety_intro: "Why using DataOmni as your local credential vault beats scattering database URLs across .env files and external MCP plugins.",
  safety_col_dimension: "Security boundary",
  safety_col_traditional: "Pasted URLs in .env / 3rd-party MCP",
  safety_col_dataomni: "DataOmni Headless Vault (CLI + MCP)",
  safety_rows: EN_AI_COMPARE_ROWS,
  safety_footnote: "Honest scope note: SQL Server is intentionally excluded from Agent CLI / MCP access because TDS lacks a session-level READ ONLY transaction guarantee. For defense in depth, pair DataOmni with a least-privilege read-only database user.",
  cta_heading: "Ready to connect your AI coding assistant safely?",
  cta_body: "Install DataOmni (MIT open source, macOS notarized, Windows & Linux packages), configure your test database once, close the window, and hand over SKILL.md or stdio MCP.",
};

pub static ZH_AI_WORKFLOW: AiWorkflowCopy = AiWorkflowCopy {
  locale: Locale::Zh,
  meta_title: "AI 无头查库工作流 — DataOmni CLI、SKILL.md 与只读 MCP",
  meta_description: "在 DataOmni 配好测试库与 SSH 后即可关闭界面，将只读 dataomni CLI、SKILL.md 或 stdio MCP 交给 Claude Code、Codex 与 Cursor 自动化查库，系统钥匙串存密、生产库物理隐身。",
  og_image_alt: "DataOmni AI 无头查库工作流示意图（GUI 配好测试库即可关闭，AI 经只读 CLI / SKILL.md / MCP 查库且生产库物理隐身）",
  breadcrumb_home: "首页",
  breadcrumb_current: "AI 无头查库工作流",
  eyebrow: "无头 CLI · SKILL.md · STDIO MCP · 生产库隐身",
  hero_title: "GUI 里配好测试库就能关掉，把只读查库安全交给 AI。",
  hero_lead: "告别把数据库密码明文粘贴到 .env 或第三方 MCP 配置，也不用一边写代码一边挂着笨重的数据库客户端。在 DataOmni 里把开发/测试库与 SSH 隧道配好一次、保存口令进系统钥匙串后即可关闭窗口，把无头 dataomni CLI + SKILL.md 或标准 stdio MCP 交给 Claude Code、Codex、Cursor、Windsurf 或 Gemini CLI 自动化查库——生产库（PROD）物理隐身。",
  primary_cta_prefix: "下载 DataOmni",
  skill_cta: "查看 SKILL.md",
  cli_docs_cta: "命令行 CLI 参考",
  mcp_docs_cta: "只读 MCP 指南",
  loop_heading: "三步跑通无头 AI 查库闭环",
  loop_intro: "把桌面端当作一次性的可视化连接与钥匙串保险库；配置完毕关掉窗口，AI 工具即可全速安全访问测试库。",
  loop_steps: ZH_AI_LOOP_STEPS,
  walkthrough_heading: "真实 AI 自动化查库排障长什么样",
  walkthrough_intro: "同一套无头二进制覆盖 PostgreSQL、MySQL、Oracle、SQLite、DuckDB、ClickHouse、MariaDB、TiDB、OceanBase、CockroachDB、openGauss、KingbaseES，以及 MongoDB、Redis、Neo4j 与 Elasticsearch。",
  walkthrough_checkpoints: ZH_AI_CHECKPOINTS,
  walkthrough_terminal_bar: "无头 Agent 会话 · 桌面端已关闭",
  walkthrough_terminal_note: "管道与 Agent 子进程自动输出单行紧凑纯 JSON（schema: 1，无 ANSI 转义码）；交互终端自动缩进并语法高亮。审计日志绝不记录原始 SQL 文本与绑定参数值。",
  setup_heading: "按场景二选一：SKILL.md + CLI 或常驻 stdio MCP",
  setup_intro: "两条路径运行在同一个已签名二进制中，共享完全一致的系统钥匙串 HMAC 凭证、双重只读拦截与生产库物理隐身。",
  cli_path_badge: "适合终端型 Agent 与自动化脚本",
  cli_path_title: "SKILL.md + 无头 dataomni CLI",
  cli_path_summary: "无需常驻服务进程。把 SKILL.md 放进 Claude Code、Codex、Antigravity 或 Cursor，AI 立刻掌握全部子命令、命名参数绑定与退出码约定。",
  cli_path_bullets: &[
    "一套命令覆盖关系型 SQL、MongoDB、Redis、Neo4j、ES、跨库 Schema Diff、DuckDB 画像、离线 CSV/Parquet 与逻辑备份。",
    "推荐由本机二进制直接导出（dataomni guide）保持版本同步，也可直接从 https://dataomni.dev/SKILL.md 拉取。",
    "退出码 0–4 语义确定：语法/查库错（1）、未授权或参数错（2）、只读闸门拦截（3，AI 立即停止）、网络或钥匙串待放行（4）。",
  ],
  cli_install_label: "为终端 AI Agent 安装 SKILL.md",
  cli_install_tabs: ZH_AI_INSTALL_TABS,
  cli_path_skill_link: "查看原始 SKILL.md",
  cli_path_docs_link: "阅读完整 CLI 参考文档",
  mcp_path_badge: "适合 SSH 跳板机高频调用与无 Shell 客户端",
  mcp_path_title: "常驻 stdio MCP（dataomni mcp）",
  mcp_path_summary: "标准 JSON-RPC 2.0 stdio 服务，即插即用接入 Claude Code、Codex、Cursor、Windsurf、Copilot、Gemini CLI、Zed 与 Claude Desktop。",
  mcp_path_bullets: &[
    "整次会话复用同一条持久化 SSH 隧道，避免高频 CLI 建连触发跳板机 MaxStartups / PerSourcePenalties 限流。",
    "暴露 13 个声明 readOnlyHint: true 的只读工具（connections、dictionary、schema、ddl、query、explain、profile、diff、test、mongo、redis、neo4j、es）。",
    "刻意剔除 export、backup 与 csv-preview，杜绝无 Shell 权限的客户端借道读写宿主机本地文件。",
  ],
  mcp_path_bar: "一键注册 dataomni mcp",
  mcp_path_docs_link: "阅读完整 MCP 配置指南",
  safety_heading: "靠架构硬边界兜底，而不是靠提示词祈祷",
  safety_intro: "为什么用 DataOmni 做本机只读凭据保险库，比把数据库连接串贴进 .env 或第三方 MCP 安全得多。",
  safety_col_dimension: "安全边界",
  safety_col_traditional: "明文贴进 .env / 第三方 MCP",
  safety_col_dataomni: "DataOmni 无头安全底座（CLI + MCP）",
  safety_rows: ZH_AI_COMPARE_ROWS,
  safety_footnote: "坦诚说明边界：由于 SQL Server 缺乏会话级 READ ONLY 事务兜底，当前版本刻意不在 CLI / MCP 开放 SQL Server 连接。纵深防御建议同时在服务端使用最小权限只读数据库账号。",
  cta_heading: "三分钟让 AI 编程助手安全接入你的测试库",
  cta_body: "MIT 开源免费，macOS 已签名公证，提供 Windows 与 Linux 安装包。配好一次测试库即可关掉桌面端，把 SKILL.md 或 stdio MCP 交给你的 AI 工具。",
};

pub fn ai_workflow_copy(locale: Locale) -> &'static AiWorkflowCopy {
  match locale {
    Locale::En => &EN_AI_WORKFLOW,
    Locale::Zh => &ZH_AI_WORKFLOW,
  }
}
