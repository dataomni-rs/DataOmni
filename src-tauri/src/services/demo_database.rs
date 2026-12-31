//! 内置一键示例 SQLite 数据库生成器（`rfcs/mac-app-store.md` §3.6，社区版与 MAS 共享）。
//!
//! 在 `<app_config_dir>/demo/dataomni-demo.sqlite` 幂等生成一份 < 120 KB 的关系型示例库
//! （`customers`、`products`、`orders`、`order_items` 与汇总视图 `v_monthly_revenue`），
//! 位于应用自身数据目录内——Mac App Store 沙盒下零额外目录弹窗即可完整体验浏览、编辑、SQL、
//! `EXPLAIN`、ER 图外键导航、DuckDB 列画像/相关性矩阵/原生 SVG 图表与备份。

use sqlx::sqlite::{SqliteConnectOptions, SqliteJournalMode, SqlitePoolOptions};
use sqlx::{Executor, Row};
use std::path::{Path, PathBuf};

pub const DEMO_DB_FILENAME: &str = "dataomni-demo.sqlite";
pub const DEMO_CONNECTION_NAME: &str = "Demo Store (SQLite)";

const DEMO_SCHEMA_AND_SEED_SQL: &str = r#"
PRAGMA foreign_keys = ON;

CREATE TABLE customers (
  id         INTEGER PRIMARY KEY,
  name       TEXT    NOT NULL,
  email      TEXT    NOT NULL UNIQUE,
  country    TEXT    NOT NULL,
  tier       TEXT    NOT NULL CHECK (tier IN ('starter', 'pro', 'enterprise')),
  created_at TEXT    NOT NULL
);

CREATE TABLE products (
  id           INTEGER PRIMARY KEY,
  sku          TEXT    NOT NULL UNIQUE,
  name         TEXT    NOT NULL,
  category     TEXT    NOT NULL,
  price        REAL    NOT NULL CHECK (price >= 0),
  attributes   TEXT,
  discontinued INTEGER NOT NULL DEFAULT 0 CHECK (discontinued IN (0, 1))
);

CREATE TABLE orders (
  id          INTEGER PRIMARY KEY,
  customer_id INTEGER NOT NULL REFERENCES customers(id) ON DELETE RESTRICT,
  status      TEXT    NOT NULL CHECK (status IN ('pending', 'paid', 'shipped', 'cancelled')),
  ordered_at  TEXT    NOT NULL,
  shipped_at  TEXT,
  note        TEXT
);

CREATE TABLE order_items (
  order_id     INTEGER NOT NULL REFERENCES orders(id) ON DELETE CASCADE,
  product_id   INTEGER NOT NULL REFERENCES products(id) ON DELETE RESTRICT,
  quantity     INTEGER NOT NULL CHECK (quantity > 0),
  unit_price   REAL    NOT NULL CHECK (unit_price >= 0),
  discount_pct REAL    NOT NULL DEFAULT 0 CHECK (discount_pct >= 0 AND discount_pct <= 50),
  PRIMARY KEY (order_id, product_id)
);

CREATE INDEX idx_orders_customer_date ON orders(customer_id, ordered_at);
CREATE INDEX idx_orders_status_date   ON orders(status, ordered_at);
CREATE INDEX idx_products_category    ON products(category, price);

CREATE VIEW v_monthly_revenue AS
  SELECT
    substr(o.ordered_at, 1, 7) AS month,
    COUNT(DISTINCT o.id) AS order_count,
    ROUND(SUM(oi.quantity * oi.unit_price), 2) AS gross_revenue,
    ROUND(SUM(oi.quantity * oi.unit_price * (1.0 - oi.discount_pct / 100.0)), 2) AS net_revenue,
    ROUND(
      SUM(oi.quantity * oi.unit_price * (1.0 - oi.discount_pct / 100.0)) / COUNT(DISTINCT o.id),
      2
    ) AS avg_order_value
  FROM orders o
  JOIN order_items oi ON oi.order_id = o.id
  WHERE o.status <> 'cancelled'
  GROUP BY substr(o.ordered_at, 1, 7)
  ORDER BY month;

INSERT INTO customers (id, name, email, country, tier, created_at) VALUES
  (1,  'Ada Lindqvist',     'ada.lindqvist@example.com',   'Sweden',      'enterprise', '2025-01-06 09:12:00'),
  (2,  'Bruno Costa',       'bruno.costa@example.com',     'Portugal',    'pro',        '2025-01-19 14:40:00'),
  (3,  'Chen Wei',          'chen.wei@example.com',        'China',       'enterprise', '2025-02-02 08:30:00'),
  (4,  'Dalia Haddad',      'dalia.haddad@example.com',    'Jordan',      'pro',        '2025-02-15 11:05:00'),
  (5,  'Emeka Obi',         'emeka.obi@example.com',       'Nigeria',     'starter',    '2025-02-28 16:20:00'),
  (6,  'Freya Murphy',      'freya.murphy@example.com',    'Ireland',     'pro',        '2025-03-08 10:00:00'),
  (7,  'Goro Tanaka',       'goro.tanaka@example.com',     'Japan',       'enterprise', '2025-03-21 21:45:00'),
  (8,  'Hana Novak',        'hana.novak@example.com',      'Czechia',     'pro',        '2025-04-03 07:55:00'),
  (9,  'Ivan Petrov',       'ivan.petrov@example.com',     'Bulgaria',    'starter',    '2025-04-16 13:10:00'),
  (10, 'Julia Romero',      'julia.romero@example.com',    'Argentina',   'pro',        '2025-04-29 19:35:00'),
  (11, 'Kofi Mensah',       'kofi.mensah@example.com',     'Ghana',       'starter',    '2025-05-05 11:18:00'),
  (12, 'Lina Berg',         'lina.berg@example.com',       'Norway',      'enterprise', '2025-05-14 08:42:00'),
  (13, 'Mateo Silva',       'mateo.silva@example.com',     'Brazil',      'pro',        '2025-05-27 15:09:00'),
  (14, 'Nadia Karim',       'nadia.karim@example.com',     'Morocco',     'starter',    '2025-06-04 12:30:00'),
  (15, 'Oscar Alvarez',     'oscar.alvarez@example.com',   'Mexico',      'pro',        '2025-06-18 18:22:00'),
  (16, 'Priya Nair',        'priya.nair@example.com',      'India',       'enterprise', '2025-07-01 06:50:00'),
  (17, 'Quinn Walker',      'quinn.walker@example.com',    'Canada',      'pro',        '2025-07-12 14:15:00'),
  (18, 'Rosa Conti',        'rosa.conti@example.com',      'Italy',       'pro',        '2025-07-24 09:44:00'),
  (19, 'Samir Patel',       'samir.patel@example.com',     'UK',          'enterprise', '2025-08-03 16:05:00'),
  (20, 'Tessa de Vries',    'tessa.devries@example.com',   'Netherlands', 'pro',        '2025-08-19 10:28:00'),
  (21, 'Umar Farooq',       'umar.farooq@example.com',     'Pakistan',    'starter',    '2025-09-02 07:12:00'),
  (22, 'Valeria Popescu',   'valeria.popescu@example.com', 'Romania',     'pro',        '2025-09-15 13:50:00'),
  (23, 'William Cho',       'william.cho@example.com',     'South Korea', 'enterprise', '2025-09-29 20:10:00'),
  (24, 'Ximena Rojas',      'ximena.rojas@example.com',    'Chile',       'starter',    '2025-10-08 17:33:00'),
  (25, 'Yuki Sato',         'yuki.sato@example.com',       'Japan',       'pro',        '2025-10-20 09:05:00'),
  (26, 'Zara Ahmed',        'zara.ahmed@example.com',      'UAE',         'enterprise', '2025-11-04 12:40:00'),
  (27, 'Arthur Blanc',      'arthur.blanc@example.com',    'France',      'pro',        '2025-11-16 15:25:00'),
  (28, 'Beatriz Nunes',     'beatriz.nunes@example.com',   'Brazil',      'starter',    '2025-11-28 19:00:00'),
  (29, 'Clara Jensen',      'clara.jensen@example.com',    'Denmark',     'pro',        '2025-12-09 08:15:00'),
  (30, 'David Kim',         'david.kim@example.com',       'USA',         'enterprise', '2025-12-20 14:55:00');

INSERT INTO products (id, sku, name, category, price, attributes, discontinued) VALUES
  (1,  'DSK-140', 'Standing Desk 140 cm',       'Desks',       489.00, '{"width_cm":140,"motor":"dual","colors":["oak","white"]}',   0),
  (2,  'DSK-120', 'Standing Desk 120 cm',       'Desks',       429.00, '{"width_cm":120,"motor":"single","colors":["white"]}',       0),
  (3,  'DSK-160', 'Studio Desk 160 cm',         'Desks',       599.00, '{"width_cm":160,"motor":"dual","colors":["walnut"]}',        0),
  (4,  'DSK-COR', 'Corner L-Desk',              'Desks',       679.00, '{"width_cm":180,"shape":"L"}',                               0),
  (5,  'CHR-ERG', 'Ergonomic Mesh Chair',       'Chairs',      349.50, '{"lumbar":true,"armrests":"4D"}',                            0),
  (6,  'CHR-PRO', 'Executive Task Chair',       'Chairs',      529.00, '{"lumbar":true,"headrest":true}',                            0),
  (7,  'CHR-STL', 'Active Drafting Stool',      'Chairs',      119.00, NULL,                                                         1),
  (8,  'CHR-KNE', 'Balance Kneeling Chair',     'Chairs',      169.00, '{"frame":"birch"}',                                          0),
  (9,  'LMP-LED', 'LED Task Desk Lamp',         'Lighting',     64.00, '{"lumens":850,"dimmable":true}',                             0),
  (10, 'LMP-BAR', 'Monitor Light Bar',          'Lighting',     89.00, '{"cri":95,"usb_c":true}',                                    0),
  (11, 'LMP-FLR', 'Minimal Floor Lamp',         'Lighting',    145.00, '{"lumens":1400}',                                            0),
  (12, 'LMP-AMB', 'Ambient Bias Strip',         'Lighting',     32.00, NULL,                                                         0),
  (13, 'MON-ARM', 'Single Monitor Arm',         'Mounts',       79.00, '{"max_kg":9,"vesa":"75/100"}',                               0),
  (14, 'MON-DUO', 'Dual Monitor Arm',           'Mounts',      139.00, '{"max_kg":16,"gas_spring":true}',                            0),
  (15, 'MON-RIS', 'Walnut Monitor Riser',       'Mounts',       98.00, '{"material":"walnut"}',                                      0),
  (16, 'MON-LAP', 'Aluminum Laptop Stand',      'Mounts',       49.00, '{"angle_adjustable":true}',                                  0),
  (17, 'ACC-MAT', 'Wool Felt Desk Mat',         'Accessories',  29.00, '{"size":"90x40"}',                                           0),
  (18, 'ACC-CBL', 'Under-Desk Cable Tray',      'Accessories',  24.50, NULL,                                                         0),
  (19, 'ACC-HUB', 'Thunderbolt 4 Dock',         'Accessories', 249.00, '{"ports":11,"power_w":96}',                                  0),
  (20, 'ACC-KEY', 'Mechanical Keyboard 75%',    'Accessories', 159.00, '{"switches":"tactile","wireless":true}',                     0),
  (21, 'ACC-MOU', 'Vertical Ergonomic Mouse',   'Accessories',  74.00, '{"dpi":4000,"wireless":true}',                               0),
  (22, 'ACC-PAD', 'Acoustic Desk Divider',      'Accessories',  68.00, '{"width_cm":120}',                                           0),
  (23, 'STO-DRW', 'Rolling Under-Desk Pedestal','Storage',     189.00, '{"drawers":3,"lockable":true}',                              0),
  (24, 'STO-SHF', 'Modular Wall Pegboard',      'Storage',      54.00, '{"material":"steel"}',                                       1);

WITH RECURSIVE n(i) AS (
  SELECT 1
  UNION ALL
  SELECT i + 1 FROM n WHERE i < 120
)
INSERT INTO orders (id, customer_id, status, ordered_at, shipped_at, note)
SELECT
  i,
  ((i * 7) % 30) + 1,
  CASE
    WHEN i % 13 = 0 THEN 'cancelled'
    WHEN i % 7 = 0 THEN 'pending'
    WHEN i % 4 = 0 THEN 'paid'
    ELSE 'shipped'
  END,
  datetime('2025-01-05 08:00:00', '+' || (i * 3) || ' days', '+' || ((i * 53) % 720) || ' minutes'),
  CASE
    WHEN i % 13 <> 0 AND i % 7 <> 0 AND i % 4 <> 0
      THEN datetime('2025-01-05 08:00:00', '+' || (i * 3 + 2) || ' days')
    ELSE NULL
  END,
  CASE
    WHEN i % 23 = 0 THEN '  Express delivery requested  '
    WHEN i % 17 = 0 THEN 'Leave at reception desk'
    WHEN i % 29 = 0 THEN ''
    ELSE NULL
  END
FROM n;

WITH RECURSIVE n(i) AS (
  SELECT 1
  UNION ALL
  SELECT i + 1 FROM n WHERE i < 120
)
INSERT INTO order_items (order_id, product_id, quantity, unit_price, discount_pct)
SELECT
  i,
  p.id,
  CASE WHEN i % 25 = 0 AND p.id = ((i % 24) + 1) THEN 12 ELSE ((i + p.id) % 4) + 1 END,
  p.price,
  CASE
    WHEN i % 10 = 0 THEN 15.0
    WHEN i % 5 = 0 THEN 5.0
    ELSE 0.0
  END
FROM n
JOIN products p
  ON p.id IN (((i % 24) + 1), (((i * 5) % 24) + 1), (((i * 11) % 24) + 1))
GROUP BY i, p.id;
"#;

pub fn demo_database_path(config_dir: &Path) -> PathBuf {
  config_dir.join("demo").join(DEMO_DB_FILENAME)
}

async fn has_demo_schema(path: &Path) -> bool {
  let options = SqliteConnectOptions::new().filename(path).read_only(true);
  let Ok(pool) = SqlitePoolOptions::new().max_connections(1).connect_with(options).await else {
    return false;
  };
  let count: Option<i64> = sqlx::query(
    "SELECT COUNT(*) FROM sqlite_master \
     WHERE (type = 'table' AND name IN ('customers', 'products', 'orders', 'order_items')) \
        OR (type = 'view' AND name = 'v_monthly_revenue')",
  )
  .fetch_one(&pool)
  .await
  .ok()
  .and_then(|row| row.try_get(0).ok());
  pool.close().await;
  count == Some(5)
}

/// 幂等创建（或按 `reset = true` 重建）位于 `<app_config_dir>/demo/dataomni-demo.sqlite` 的示例数据库。
pub async fn ensure_demo_database_file(config_dir: &Path, reset: bool) -> Result<PathBuf, String> {
  let target = demo_database_path(config_dir);
  if !reset && target.is_file() && has_demo_schema(&target).await {
    return Ok(target);
  }

  let demo_dir =
    target.parent().ok_or_else(|| format!("Invalid demo database path: {}", target.display()))?;
  std::fs::create_dir_all(demo_dir)
    .map_err(|error| format!("Failed to create demo directory {}: {error}", demo_dir.display()))?;

  let staging = demo_dir.join(format!("{DEMO_DB_FILENAME}.init-{}", uuid::Uuid::new_v4()));
  let options = SqliteConnectOptions::new()
    .filename(&staging)
    .create_if_missing(true)
    .journal_mode(SqliteJournalMode::Delete);

  let pool = SqlitePoolOptions::new()
    .max_connections(1)
    .connect_with(options)
    .await
    .map_err(|error| format!("Failed to initialize demo SQLite database: {error}"))?;

  let seed_result = pool.execute(DEMO_SCHEMA_AND_SEED_SQL).await;
  pool.close().await;

  if let Err(error) = seed_result {
    let _ = std::fs::remove_file(&staging);
    return Err(format!("Failed to seed demo SQLite database: {error}"));
  }

  // 重置时清理可能残留的旧 WAL 伴生文件，防止旧 WAL 误重放到新库上
  for suffix in ["-wal", "-shm"] {
    let sidecar = demo_dir.join(format!("{DEMO_DB_FILENAME}{suffix}"));
    let _ = std::fs::remove_file(sidecar);
  }

  std::fs::rename(&staging, &target).map_err(|error| {
    let _ = std::fs::remove_file(&staging);
    format!("Failed to finalize demo database {}: {error}", target.display())
  })?;

  Ok(target)
}

#[cfg(test)]
mod tests {
  use super::*;
  use crate::services::backup::{backup_embedded, BackupKind};
  use crate::services::query_executor::PoolRef;
  use crate::services::sqlite_path::sqlite_connection_string;
  use crate::services::sqlx_pool;

  #[tokio::test]
  async fn seeds_valid_demo_sqlite_under_size_budget_with_fk_explain_and_vacuum_backup() {
    let dir = std::env::temp_dir().join(format!("dataomni-demo-test-{}", uuid::Uuid::new_v4()));
    let path = ensure_demo_database_file(&dir, false).await.expect("seed demo db");

    let size = std::fs::metadata(&path).expect("metadata").len();
    assert!(size > 8_192 && size < 120 * 1024, "unexpected demo db size: {size} bytes");

    let url = sqlite_connection_string(&path.to_string_lossy());
    let pool = sqlx_pool::open(&url).await.expect("open demo db");
    let crate::services::DbPool::Sqlite(ref sqlite) = pool else {
      panic!("expected sqlite pool");
    };

    // 外键完整性门禁：PRAGMA foreign_key_check 必须 0 行违规
    let fk_violations =
      sqlx::query("PRAGMA foreign_key_check").fetch_all(sqlite).await.expect("fk");
    assert!(fk_violations.is_empty(), "foreign key violations: {}", fk_violations.len());

    let customers: i64 =
      sqlx::query_scalar("SELECT COUNT(*) FROM customers").fetch_one(sqlite).await.expect("c");
    let products: i64 =
      sqlx::query_scalar("SELECT COUNT(*) FROM products").fetch_one(sqlite).await.expect("p");
    let orders: i64 =
      sqlx::query_scalar("SELECT COUNT(*) FROM orders").fetch_one(sqlite).await.expect("o");
    let items: i64 =
      sqlx::query_scalar("SELECT COUNT(*) FROM order_items").fetch_one(sqlite).await.expect("oi");
    let months: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM v_monthly_revenue")
      .fetch_one(sqlite)
      .await
      .expect("view");
    assert_eq!(customers, 30);
    assert_eq!(products, 24);
    assert_eq!(orders, 120);
    assert!(items >= 200, "expected >= 200 order items, got {items}");
    assert!(months >= 6, "expected >= 6 revenue months, got {months}");

    // EXPLAIN QUERY PLAN 可正常返回
    let plan = sqlx::query("EXPLAIN QUERY PLAN SELECT * FROM orders WHERE customer_id = 1")
      .fetch_all(sqlite)
      .await
      .expect("explain");
    assert!(!plan.is_empty());

    // 内置 VACUUM INTO 备份全通
    let backup_target = dir.join("demo-backup.sqlite");
    assert_eq!(
      backup_embedded(PoolRef::Sqlx(&pool), &backup_target).await.expect("vacuum backup"),
      BackupKind::SqliteFile
    );
    assert!(backup_target.is_file());

    pool.close().await;
    let _ = std::fs::remove_dir_all(&dir);
  }

  #[tokio::test]
  async fn ensure_demo_database_is_idempotent_and_reset_restores_clean_state() {
    let dir = std::env::temp_dir().join(format!("dataomni-demo-reset-{}", uuid::Uuid::new_v4()));
    let path = ensure_demo_database_file(&dir, false).await.expect("seed");
    let url = sqlite_connection_string(&path.to_string_lossy());

    // 模拟用户在示例库里改过数据
    let pool = sqlx_pool::open(&url).await.expect("open");
    let crate::services::DbPool::Sqlite(ref sqlite) = pool else {
      panic!("expected sqlite");
    };
    sqlx::query("UPDATE customers SET name = 'Edited User' WHERE id = 1")
      .execute(sqlite)
      .await
      .expect("update");
    pool.close().await;

    // 幂等调用（reset = false）保留用户改动
    let path_again = ensure_demo_database_file(&dir, false).await.expect("idempotent ensure");
    assert_eq!(path_again, path);
    let pool2 = sqlx_pool::open(&url).await.expect("reopen");
    let crate::services::DbPool::Sqlite(ref sqlite2) = pool2 else {
      panic!("expected sqlite");
    };
    let name: String = sqlx::query_scalar("SELECT name FROM customers WHERE id = 1")
      .fetch_one(sqlite2)
      .await
      .expect("read");
    assert_eq!(name, "Edited User");
    pool2.close().await;

    // reset = true 恢复原始数据
    ensure_demo_database_file(&dir, true).await.expect("reset");
    let pool3 = sqlx_pool::open(&url).await.expect("reopen after reset");
    let crate::services::DbPool::Sqlite(ref sqlite3) = pool3 else {
      panic!("expected sqlite");
    };
    let restored: String = sqlx::query_scalar("SELECT name FROM customers WHERE id = 1")
      .fetch_one(sqlite3)
      .await
      .expect("read");
    assert_eq!(restored, "Ada Lindqvist");
    pool3.close().await;

    let _ = std::fs::remove_dir_all(&dir);
  }
}
