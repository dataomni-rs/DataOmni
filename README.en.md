# DataOmni — Native Rust Database Client & Headless Read-Only Engine for AI

**English** | [中文](README.md) | [Website](https://dataomni.dev) | [AI Workflow](https://dataomni.dev/ai-workflow/) | [Docs](https://dataomni.dev/docs/quickstart/) | [SKILL.md](https://dataomni.dev/SKILL.md)

A MIT-licensed native desktop database client built with Tauri 2, React and Rust across 19 SQL and
NoSQL engines (20 tested server profiles), with zero plaintext passwords and bilingual English /
Chinese UI. Configure your test databases and SSH tunnels once, close the GUI, and let Claude Code,
Codex, Cursor, Windsurf, or Gemini CLI query headlessly via `dataomni` CLI + `SKILL.md` or stdio
MCP — with `PROD` physically hidden.

![DataOmni](images/en/overview.png)

## Why DataOmni

- **One native client for 19 engines (20 real-server-tested profiles).** MySQL, PostgreSQL, SQLite,
  SQL Server, Oracle (Instant Client bundled), DuckDB, ClickHouse and opt-in Dameng DM8
  (`--features odbc` + BYO official ODBC driver), plus MariaDB, TiDB, OceanBase, CockroachDB,
  openGauss (sha256 & SM3), KingbaseES (PG mode), Apache Doris and StarRocks through the compatible
  connection types. MongoDB, Redis, Neo4j and Elasticsearch / OpenSearch each get their own workspace.
- **Headless read-only engine for AI agents.** Configure `DEV` / `TEST` / `STAGING` databases and
  SSH tunnels once in the GUI, close the window, and hand `dataomni` CLI + `SKILL.md` or standard
  stdio `dataomni mcp` to your AI coding tools. `PROD` connections are physically invisible and
  writes exit with code 3.
- **Excel-grade grid ergonomics with zero silent commits.** Rectangular drag-selection with exact
  `BigInt` stats, quick filters, 2-row side-by-side diff, `Cmd+D` fill, and one-click copy. Every
  edit queues locally, previews exact SQL, commits in one transaction, and checks affected row
  counts with original values in `WHERE`.
- **Actionable diagnostics & OS keychain security.** Errors show SQLSTATE, line/column, DETAIL,
  HINT, constraint and table names; connection diagnostics pinpoint DNS, port refusal, TLS, SSH host
  keys, or credentials. Passwords, SSH passphrases and AI API keys stay strictly in your OS keychain
  (macOS Keychain, Windows Credential Manager, Linux Secret Service).

## Headless AI Workflow (CLI + SKILL.md + stdio MCP)

Stop pasting database passwords into `.env` or third-party MCP configs, and stop keeping a desktop
database client open while coding. The same signed `dataomni` binary serves both the GUI and a
headless read-only engine (see the full [AI Headless Workflow guide](https://dataomni.dev/ai-workflow/)):

1. **Configure once in GUI**: add your `DEV` / `TEST` / `STAGING` connections and SSH tunnels, store
   secrets in your OS keychain, and explicitly toggle **Command line & agent access → Read-only**
   (signs an HMAC-SHA256 grant with your keychain secret so editing `connections.json` cannot bypass
   it).
2. **Close the desktop app**: zero idle GUI memory and no background daemon needed; passwords are
   never handed to callers.
3. **Let AI query safely**: attach `SKILL.md` + `dataomni` CLI or persistent stdio `dataomni mcp`.
   `PROD` connections are physically invisible, and every query passes both a dialect read-only
   lexer gate and a database `READ ONLY` transaction ending in `ROLLBACK` (writes fail with exit
   code 3).

```bash
# Option A: Drop-in SKILL.md for terminal agents (or curl https://dataomni.dev/SKILL.md)
mkdir -p ~/.claude/skills/dataomni
dataomni guide > ~/.claude/skills/dataomni/SKILL.md

# Option B: Standard stdio MCP (13 readOnlyHint tools, persistent SSH tunnel reuse)
claude mcp add dataomni -- /Applications/DataOmni.app/Contents/MacOS/dataomni mcp
# Codex CLI:  codex mcp add dataomni -- /Applications/DataOmni.app/Contents/MacOS/dataomni mcp
# Gemini CLI: gemini mcp add dataomni /Applications/DataOmni.app/Contents/MacOS/dataomni mcp
# Linux: /usr/bin/dataomni | Windows (NSIS): %LOCALAPPDATA%\DataOmni\dataomni.exe
```

- **Relational & NoSQL read-only commands**: `connections`, `dictionary` (enriched with local
  `semantics/<id>.md` business notes), `schema`, `ddl`, `query` (`:name` bind parameters via
  `--param` / `--param-null` / `--params-json`), `explain` (never `ANALYZE`), `profile` (built-in
  DuckDB profiling, plus `--file` on CLI), `diff` (read-only cross-connection schema diff in JSON
  or Markdown), `export` (CSV / JSON / Parquet), `backup`, `test`, plus read-only `mongo`, `redis`
  (only server-flagged `readonly` commands), `neo4j` (read transactions), and `es` (method + path
  allowlist). Compatible with legacy prefix `dataomni cli <command>`.
- **Agent-friendly output & audit trail**: piped calls emit compact single-line JSON (`schema: 1`,
  zero ANSI codes), while interactive terminals auto pretty-print with syntax color (`--pretty`,
  `--compact`/`-c`, `--color`, `--no-color`, `NO_COLOR`). Exit codes `0–4` distinguish SQL/DB
  errors, missing grant/bad args, read-only refusals, and network/keychain errors. `dataomni-cli.log`
  records leading keyword, length and SHA-256 only—never raw SQL or bind values—and Settings →
  Command line & Agent includes one-click client snippets, `SKILL.md` export, and a read-only audit
  viewer.
- **MCP filesystem isolation & honest boundary**: `dataomni mcp` intentionally excludes `export`,
  `backup`, `csv-preview` and `profile --file` so non-shell clients have zero host filesystem
  side-channels. SQL Server is excluded because TDS lacks session-level `READ ONLY` transactions.
  For defense in depth, pair DataOmni with a least-privilege read-only database user (app gates
  block writes, not administrative functions such as `pg_terminate_backend`).

### Glama MCP Server Listing

[![DataOmni MCP server – quality and maintenance score on Glama](https://glama.ai/mcp/servers/dataomni-rs/DataOmni/badges/card.svg)](https://glama.ai/mcp/servers/dataomni-rs/DataOmni)

DataOmni is listed and maintainer-verified on the [Glama MCP server directory](https://glama.ai/mcp/servers/dataomni-rs/DataOmni) (all 13 read-only tools introspected). Before installing, you can:

- browse the server's tools and check its quality score
- test the server online using [MCP Inspector](https://glama.ai/mcp/inspector)

## Compatibility

Every row below comes from automated smoke tests run against real server instances
(`src-tauri/tests/*_smoke.rs`), not from protocol compatibility on paper. The
[Chinese README](README.md#兼容性矩阵) lists the known gaps of each server in detail.

| Server | Version | Connection type | Status |
| --- | --- | --- | --- |
| MySQL | 8.4 | MySQL | ✅ Supported |
| MySQL | 5.7.44 | MySQL | ⚠️ Usable, with gaps (TLS must be disabled; no `RENAME COLUMN`, renames restate the column) |
| PostgreSQL | 16 | PostgreSQL | ✅ Supported |
| SQLite | bundled | SQLite | ✅ Supported |
| MariaDB | 11.4 | MySQL | ✅ Supported |
| TiDB | 8.5 | MySQL | ✅ Supported |
| OceanBase | 4.4.2 CE, MySQL mode | MySQL | ⚠️ Usable, with gaps |
| CockroachDB | 25.2 | PostgreSQL | ⚠️ Usable, with gaps |
| openGauss | 5.0.3 | PostgreSQL | ⚠️ Usable, with gaps (sha256 & SM3 password users supported) |
| KingbaseES | V9 (PG mode) | PostgreSQL | ✅ Supported |
| SQL Server | 2022 | SQL Server | ✅ Supported |
| Oracle | 23ai Free | Oracle (Instant Client bundled) | ✅ Supported (service name or SID; per-connection TCPS TLS & Wallet directory without mutating global `TNS_ADMIN`) |
| Dameng DM8 | V8 (`0x7000c`) | Dameng DM8 (opt-in `--features odbc` + BYO official ODBC driver) | ⚠️ Optional feature, BYO official driver (Linux/Windows x64; visual create/alter table & `EXPLAIN FOR` execution plans supported; no official macOS ARM64 driver yet) |
| DuckDB | 2.0.0, built in | DuckDB | ✅ Supported |
| ClickHouse | 25.8 | ClickHouse (HTTP) | ⚠️ Edits one row at a time, explicit non-transactional batch CSV append, no general transactions |
| MongoDB | 8.0 | MongoDB | ⚠️ Document-level (`--jsonArray` streaming import/export, aggregate export & `collMod` index editing; no `db.coll.find()` JS engine) |
| Redis | 7.4 | Redis | ✅ Standalone, Sentinel and Cluster (with TLS & client certificate mTLS) |
| Neo4j | 5.26 LTS, 2026.09 | Neo4j (Bolt) | ⚠️ Single instance; cluster routing only tested against a single instance |
| Elasticsearch | 8.19, 9.5 | HTTP | ✅ Multi-seed node failover (never duplicates writes) |
| OpenSearch | 3.8 | Elasticsearch | ⚠️ Multi-seed failover & read-only catalog fallback (`_cat` / `_alias`); no API key |
| Apache Doris / StarRocks | 2.x / 3.x | MySQL (presets, port 9030) | ⚠️ OLAP protocol compatibility (queries, catalog & export; `mysqldump` disabled) |

## Features

### Queries

- SQL editor with dialect-aware statement splitting (strings, comments and dollar-quoted bodies
  are handled), formatting, and completion from the live schema: tables, views and their columns,
  aliases (`FROM orders o` then `o.`), bare column completion directly after `FROM` / `JOIN` (with
  source-table disambiguation across multi-table joins), and keywords filtered by dialect.
- Active Sessions & Locks diagnostic panel for relational servers (MySQL, PostgreSQL, openGauss,
  KingbaseES, SQL Server, Oracle, ClickHouse and Dameng DM8): manual on-demand refresh (zero
  background polling), lock-wait visibility, and two-step confirmation with `PROD` warning before
  terminating a session.
- Timeouts and cancellation that stop the statement on the server, not just on the client.
- Results are capped by a row limit and streamed in batches. Several result sets per statement
  (`EXEC`, `CALL`) are shown one by one.
- Execution plans for each database, parsed into one expandable tree. PostgreSQL and SQL Server can
  run the statement for real and show actual rows and timings per step. The step whose estimate is
  off by an order of magnitude or more is pointed out.
- History records time, connection, statement, duration, status and affected rows, never result
  rows. Passwords in statements are replaced with `'***'` before they are written.
- Save a tab as a `.sql` file, open `.sql` files, and keep drafts across restarts.

![SQL editor with results and a chart](images/en/query.png)

### Browsing and editing data

- Server-side paging with stable ordering; sorting and filtering run in the database against the
  whole table.
- **Excel-grade grid ergonomics** (shared by Table Data & SQL Results):
  - Rectangular drag-selection with a live status bar showing exact `BigInt` sum, avg, min, max,
    non-null and distinct counts (click any metric to copy).
  - Right-click quick cell filters (`=`, `≠`, `IS NULL`, `IS NOT NULL`), in-grid `⌘F` / `Ctrl+F`
    find & match-only filtering, vertical single-row detail drawer, and side-by-side 2-row diff
    highlighting.
  - Full-header click & `Shift+click` multi-column sorting, horizontal drag-to-reorder columns,
    smooth column resizing up to `2400px` with double-click auto-fit, and `⌘D` / `Ctrl+D` safe batch
    fill / set `NULL` (queued through the pending transaction preview).
- **One-click Copy split button & column exports**: copy full loaded SQL results or current table
  page as `TSV`, `CSV`, `JSON`, `Markdown table`, or single-table `INSERT SQL` directly from the
  toolbar; copy formatted output to the clipboard from the Export modal (`10,000` rows / `5 MiB`
  guard); or right-click any column to copy dialect-escaped SQL `IN (...)` lists and run
  selected-column / `DISTINCT` exports.
- NULL, empty strings, whitespace-only values and binary values look different in the grid.
- Rows are located by a real primary key or a qualifying unique index. A query result is editable
  only when it can be proven to map to unique rows of one table; otherwise it is read-only and the
  reason is shown.
- Edits, inserts and deletes go into a pending queue. Preview the exact statements, undo items one
  by one, then commit them in one transaction. Original values are part of the `WHERE` clause, so a
  concurrent change makes the save fail instead of being silently overwritten.
- Structure editing (rename, type, nullability, default, add and drop columns, rename tables) and
  creating tables, indexes and schemas. Every change is previewed as SQL first, with what would be
  lost and which steps the dialect cannot do.
- Export results or whole tables to CSV, JSON or `INSERT` statements, streamed to disk with progress
  and cancellation. CSV import with a three-step wizard (delimiter and encoding detection, including
  GB18030), column mapping and failed rows reported by file line number.
- Backups through the native tools: `VACUUM INTO` for SQLite, `EXPORT DATABASE` for DuckDB, and the
  local `pg_dump`, `mysqldump` and `mongodump`.
- ER diagram of a whole database: search, filter by schema or by distance from a table, export to
  SVG, PNG or PDF, or to a data dictionary (Markdown) and an Agent Skill (`SKILL.md`).
- Code generation from the ER diagram (or an AI design): a Prisma schema, TypeORM or MikroORM entities
  (for NestJS), SeaORM entities, or sqlx `FromRow` structs. It is deterministic, without AI. Types it
  cannot map and tables it cannot generate are listed at the top.
- Schema compare: diff tables, columns, primary keys, indexes and foreign keys against another
  connection, tick what to sync, and get a script that makes the target match. The script opens in the
  editor and runs through the usual per-environment confirmation; across different kinds of database you
  get the report only.
- Bind parameters: write `:name` in the editor and fill in the values before the statement runs. The
  driver binds them, so nothing is pasted into the SQL and text needs no quotes. Not yet for ClickHouse
  or the execution plan.
- Query templates: save reusable SQL snippets (reusing `:name` bind parameters and an optional dialect
  filter) from the editor toolbar or command palette (`⌘K`), then insert them with Undo history preserved
  or insert and run immediately.
- Built-in sandboxed DuckDB & multi-engine analytics: profile columns (inferred type, null/empty/padded
  whitespace counts, cardinality, quantiles, histograms, time sparklines, top-5 values, health summary
  bar, Pearson correlation heatmap, one-click Markdown report, and redacted-stats-only AI profile
  insights) across SQL results, bounded table samples (1k / 5k / 20k rows), MongoDB collections and
  Elasticsearch hits; attach up to 4 local reference files for `JOIN`/`EXCEPT` reconciliation, run
  secondary SQL / `PIVOT` queries, export Apache Parquet, and explore local `.parquet` / `.csv` / `.tsv`
  / `.json` / `.ndjson` files ad-hoc without a connection (`enable_external_access = false` +
  `lock_configuration = true`, capped at 100k rows / 512 MB). Also includes native read-only diagnostics
  for Redis (prefix memory / TTL / BigKey), MongoDB (nested schema drift & unused indexes), Elasticsearch
  (`size: 0` aggregations & mapping/shard health), and Neo4j (`O(1)` counts & bounded supernode topology).
- Native SVG charts: bar, stacked-bar, line, area, scatter and 24×24 heatmap charts with SVG and 2× PNG
  export. Never adds a dual Y-axis; beyond 200 rows, offers explicit in-memory DuckDB aggregation
  (`SUM`/`AVG`/`COUNT`/`MAX`/`MIN` + Top N) instead of silent sampling.

![Queued edits & side-by-side 2-row diff](images/en/table-edit.png)

![Built-in DuckDB column profiling](images/en/analytics.png)

![ER diagram](images/en/er-diagram.png)

### MongoDB, Redis, Neo4j and Elasticsearch

- **MongoDB**: databases, collections and views; filter, sort and edit documents in mongosh syntax;
  bulk update and delete by filter; aggregation pipelines; indexes and validation rules; import and
  export in mongoexport format; a `db.runCommand` console. SRV (Atlas), TLS, client certificates and
  X.509 authentication are supported.
- **Redis**: databases with keys, `SCAN`-based key browsing by pattern and type, viewers and editors
  for string, hash, list, set, sorted set and stream values. Python pickle and JSON values are decoded
  and highlighted. A console with redis-cli syntax and output. Multi-node Sentinel failover (with
  automatic `READONLY` master rediscovery and single retry) and Cluster are supported.
- **Neo4j**: labels and relationship types, a Cypher editor, results drawn as a graph, and editing
  nodes and relationships (properties, labels, creating and deleting). `EXPLAIN` and `PROFILE` plans.
- **Elasticsearch / OpenSearch**: indices, aliases and data streams, a console in Kibana Dev Tools
  syntax, tables for hits, ES|QL / SQL results and aggregations, a mapping viewer, and editing or
  deleting single documents with optimistic concurrency.

![MongoDB workspace](images/en/mongodb.png)

![Redis workspace](images/en/redis.png)

![Neo4j interactive graph workspace](images/en/neo4j.png)

### Connections and security

- TLS modes from "disable" to "verify hostname", with CA and client certificates.
- SSH tunnels with keys (passphrase-protected keys too) or passwords. Host keys are checked against
  `~/.ssh/known_hosts`; there is no "skip verification" switch.
- Each connection is marked as development, testing, staging or production and shows a text badge
  (DEV, TEST, STAGING, PROD), not only a color.
- Export connections to a JSON file (without passwords or SSH keys), and preview-import connections
  from DataOmni JSON, Navicat `.ncx` or DBeaver `data-sources.json` (with encrypted secrets stripped
  and command-line / agent access reset to off).

### AI (optional, off by default)

- **Zero table rows ever leave the machine**, every outgoing prompt is inspectable before/during
  sending, and DataOmni never executes AI-generated SQL automatically.
- **Table design**: describe what you need in one line → validated multi-table design, ER diagram,
  editable foreign-key `ON DELETE` rules, and previewed `CREATE TABLE` SQL generated deterministically
  by DataOmni.
- **SQL editor assist**: natural-language SQL generation and selection rewrite (incorporating local
  connection business semantics), one-click error diagnosis and fix, and EXPLAIN plan bottleneck /
  candidate index interpretation.
- **ER semantics drafting**: batch-draft table and column business descriptions in the ER view, edit
  and save them into local `semantics/<id>.md` to enrich human-readable data dictionaries, editor AI,
  and external CLI / MCP agents.
- Two interface types cover most providers: Anthropic and OpenAI-compatible (DeepSeek, Qwen, Zhipu,
  Kimi, local Ollama, and others), with multiple presets, connection testing, mid-flight cancellation,
  keyless local endpoints (auto-bypassing system proxy), and a "local models only for `STAGING`/`PROD`"
  guardrail. API keys stay in the system keychain.
- Builds without AI: `bun tauri build -- --no-default-features` leaves the code that talks to model
  services out of the binary.

## Install

Download installers via our global CDN (`dl.dataomni.dev`, with `SHA256SUMS.txt` verification) on
**[dataomni.dev/#install](https://dataomni.dev/#install)**, or use the
[GitHub Releases mirror](https://github.com/dataomni-rs/DataOmni/releases):

| Platform | Package |
| --- | --- |
| macOS 12+ (Apple Silicon) | `brew install --cask dataomni-rs/tap/dataomni` or `DataOmni_<version>_aarch64.dmg` |
| Windows (x64) | `DataOmni_<version>_x64-setup.exe` or `DataOmni_<version>_x64_en-US.msi` |
| Linux (x64, glibc 2.34+) | `DataOmni_<version>_amd64.deb` or `DataOmni-<version>-1.x86_64.rpm` |

First-launch and platform notes:

- **macOS**: official releases (`v1.2.1`+) are signed with an Apple Developer ID and notarized by Apple, so
  `DataOmni.app` opens directly without Gatekeeper quarantine workarounds. Installing via Homebrew Cask
  (`brew install --cask dataomni-rs/tap/dataomni`, served from `dl.dataomni.dev` with GitHub fallback)
  also links the `dataomni` CLI into `$(brew --prefix)/bin/dataomni`.
  If upgrading once from an earlier ad-hoc signed build (`<= 1.2.0`), macOS Keychain will ask once per saved secret
  to authorize the Developer ID team; future signed updates reuse that authorization.
- **Windows**: there is no Windows code-signing certificate yet; when SmartScreen says "Windows protected your PC",
  click "More info" → "Run anyway".
- **Linux**: `sudo apt install ./DataOmni_*.deb` or `sudo dnf install ./DataOmni-*.rpm` (installs `/usr/bin/dataomni`).
  Saving passwords needs an unlocked Secret Service (gnome-keyring on GNOME).

The Oracle Instant Client (Basic Light) is bundled, so Oracle works without installing anything.
macOS on Intel is not built yet. On Windows on ARM, the x64 package runs under emulation.

The app checks for new versions at most once a day via `https://dl.dataomni.dev/latest.json` (falling
back to GitHub Releases if unreachable) and never downloads or installs updates silently:
standalone macOS (`.dmg`) and Windows (`.msi` / `-setup.exe`) installs (`v1.2.2`+) offer user-confirmed
Ed25519-signed in-app upgrades, while Homebrew Cask installs provide a one-click
`brew upgrade --cask dataomni` copy button.

## Build from source

Requirements: Rust, [Bun](https://bun.sh), and on Linux the Tauri system dependencies:

```bash
sudo apt-get install build-essential curl wget file pkg-config libssl-dev \
  libwebkit2gtk-4.1-dev libxdo-dev libayatana-appindicator3-dev librsvg2-dev xdg-utils
```

```bash
git clone https://github.com/dataomni-rs/DataOmni.git
cd DataOmni
bun install

bun tauri dev      # development
bun tauri build    # release build
bun run check      # lint, typecheck, frontend tests, cargo fmt / clippy / tests
```

## Documentation

- **English Guides ([dataomni.dev](https://dataomni.dev))**:
  [Quickstart](https://dataomni.dev/docs/quickstart/),
  [AI Headless Workflow](https://dataomni.dev/ai-workflow/),
  [Grid & DuckDB Analytics](https://dataomni.dev/docs/workbench/),
  [Read-Only MCP Server](https://dataomni.dev/docs/mcp/),
  [Agent CLI](https://dataomni.dev/docs/cli/),
  [Database Guides](https://dataomni.dev/docs/databases/),
  [Changelog](https://dataomni.dev/changelog/),
  [Privacy & Security](https://dataomni.dev/privacy/), and
  [Hosted SKILL.md](https://dataomni.dev/SKILL.md).
- **Design & Chinese Manual**: [User manual](docs/user-manual.md) and
  [CLI / MCP design RFCs](rfcs/mcp-server.md) (Chinese).

## Contributing

Issues and pull requests are welcome: [Issues](https://github.com/dataomni-rs/DataOmni/issues).
For support or general inquiries, email [support@dataomni.dev](mailto:support@dataomni.dev).
Run `bun run check` before opening a pull request.

## License

[MIT](LICENSE)
