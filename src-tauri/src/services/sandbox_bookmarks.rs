//! macOS App Sandbox 双层 Security-Scoped Bookmarks 持久化与引用计数守卫（`rfcs/mac-app-store.md` §3.2）。
//!
//! 经 macOS 27.3 真沙盒 E4 实测拍板：
//! - **SSH 私钥 / TLS 证书**：单文件 Bookmark（`BookmarkScope::File`）；
//! - **SQLite / DuckDB 库文件**：父目录 Bookmark（`BookmarkScope::Directory`），唯一可靠兼容
//!   `sqlx` 默认 `PRAGMA journal_mode=WAL`、预存 `-wal`/`-shm` 只读打开与 DuckDB `.wal`/`.tmp` 的方案。
//!
//! 仅在 `all(target_os = "macos", feature = "mas")` 下调用 `objc2-foundation` 的 `NSURL` API；
//! 其他平台与非 MAS 构建下全部入口退化为零开销空操作，纯路径匹配与引用计数逻辑在全平台保留并接受单测。

use crate::models::{ConnectionProfile, DatabaseType, SshAuthMethod};
#[cfg(any(test, all(target_os = "macos", feature = "mas")))]
use std::collections::{BTreeMap, HashMap};
use std::path::{Component, Path, PathBuf};
#[cfg(any(test, all(target_os = "macos", feature = "mas")))]
use std::sync::{Arc, Mutex};

/// 沙盒下缺少有效 Security-Scoped Bookmark 或授权已失效。
/// 载荷格式：`[directory] <path>` 或 `[file] <path>`，供前端解析并弹出对应粒度的一键重授权。
pub const SANDBOX_ACCESS_REQUIRED: &str = "DATAOMNI_SANDBOX_ACCESS_REQUIRED";

#[cfg(any(test, all(target_os = "macos", feature = "mas")))]
const BOOKMARKS_FILE_NAME: &str = "sandbox-bookmarks.json";
#[cfg(any(test, all(target_os = "macos", feature = "mas")))]
const BOOKMARKS_SCHEMA_VERSION: u32 = 1;

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum BookmarkScope {
  File,
  Directory,
}

impl BookmarkScope {
  fn tag(self) -> &'static str {
    match self {
      Self::File => "file",
      Self::Directory => "directory",
    }
  }
}

pub fn sandbox_access_required(scope: BookmarkScope, target: &Path) -> String {
  format!("{SANDBOX_ACCESS_REQUIRED}: [{}] {}", scope.tag(), target.display())
}

#[cfg(any(test, all(target_os = "macos", feature = "mas")))]
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
struct BookmarkRecord {
  scope: BookmarkScope,
  bookmark: String,
}

#[cfg(any(test, all(target_os = "macos", feature = "mas")))]
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
struct BookmarkStore {
  version: u32,
  entries: BTreeMap<String, BookmarkRecord>,
}

/// 词法规范化路径（折叠 `.` / `..`、去掉多余末尾分隔符）。
///
/// 不在匹配前强行 `canonicalize`：在 macOS App Sandbox 中，尚未调用
/// `startAccessingSecurityScopedResource` 时 `canonicalize` 可能因 EPERM 失败。
pub fn normalize_lexical_path(path: &Path) -> PathBuf {
  let mut out = PathBuf::new();
  for component in path.components() {
    match component {
      Component::Prefix(prefix) => out.push(prefix.as_os_str()),
      Component::RootDir => out.push(component.as_os_str()),
      Component::CurDir => {}
      Component::ParentDir => {
        out.pop();
      }
      Component::Normal(part) => out.push(part),
    }
  }
  out
}

fn path_key(path: &Path) -> String {
  normalize_lexical_path(path).to_string_lossy().into_owned()
}

/// 位于应用容器内部（`app_config_dir`、容器主目录或 `temp_dir`）的路径天然可自由读写，无需 Bookmark。
pub fn is_inside_container_dirs(
  target: &Path,
  app_config_dir: &Path,
  temp_dir: &Path,
  container_home: Option<&Path>,
) -> bool {
  let normalized = normalize_lexical_path(target);
  let candidates = [
    Some(normalize_lexical_path(app_config_dir)),
    Some(normalize_lexical_path(temp_dir)),
    container_home.map(normalize_lexical_path),
  ];
  candidates.into_iter().flatten().any(|root| {
    if normalized.starts_with(&root) {
      return true;
    }
    // macOS `/var` -> `/private/var` 符号链接场景：只在可解析时比对 canonical 路径
    if let (Ok(canon_target), Ok(canon_root)) = (normalized.canonicalize(), root.canonicalize()) {
      return canon_target.starts_with(&canon_root);
    }
    false
  })
}

#[cfg(any(test, all(target_os = "macos", feature = "mas")))]
fn load_store(config_dir: &Path) -> BookmarkStore {
  let path = config_dir.join(BOOKMARKS_FILE_NAME);
  let Ok(raw) = std::fs::read_to_string(&path) else {
    return BookmarkStore { version: BOOKMARKS_SCHEMA_VERSION, entries: BTreeMap::new() };
  };
  serde_json::from_str::<BookmarkStore>(&raw)
    .unwrap_or(BookmarkStore { version: BOOKMARKS_SCHEMA_VERSION, entries: BTreeMap::new() })
}

#[cfg(any(test, all(target_os = "macos", feature = "mas")))]
fn save_store(config_dir: &Path, store: &BookmarkStore) -> Result<(), String> {
  std::fs::create_dir_all(config_dir)
    .map_err(|error| format!("Failed to create bookmark config dir: {error}"))?;
  let path = config_dir.join(BOOKMARKS_FILE_NAME);
  let part = config_dir.join(format!("{BOOKMARKS_FILE_NAME}.part"));
  let serialized = serde_json::to_string_pretty(store)
    .map_err(|error| format!("Failed to serialize sandbox bookmarks: {error}"))?;
  std::fs::write(&part, serialized)
    .map_err(|error| format!("Failed to write {}: {error}", part.display()))?;
  std::fs::rename(&part, &path)
    .map_err(|error| format!("Failed to finalize {}: {error}", path.display()))?;
  Ok(())
}

/// 在存储中为目标路径寻找满足 `required_scope` 的最匹配 Bookmark：
/// - `BookmarkScope::File`：优先精确文件 Bookmark，其次最深匹配祖先目录 Bookmark；
/// - `BookmarkScope::Directory`：仅接受覆盖目标目录（或其父目录）的最深目录 Bookmark，
///   **绝不**拿单文件 Bookmark 冒充目录授权（E4 实证单文件下 SQLite WAL 必报 14 / 23）。
#[cfg(any(test, all(target_os = "macos", feature = "mas")))]
fn find_matching_entry<'a>(
  store: &'a BookmarkStore,
  target: &Path,
  required_scope: BookmarkScope,
) -> Option<(PathBuf, &'a BookmarkRecord)> {
  let normalized = normalize_lexical_path(target);

  if required_scope == BookmarkScope::File {
    let key = path_key(&normalized);
    if let Some(record) = store.entries.get(&key) {
      if record.scope == BookmarkScope::File {
        return Some((normalized, record));
      }
    }
  }

  // 目录匹配基准：对目录授权，若传入的是文件路径且未直接作为目录登记，也检查其祖先目录
  let mut best: Option<(usize, PathBuf, &'a BookmarkRecord)> = None;
  for (entry_key, record) in &store.entries {
    if record.scope != BookmarkScope::Directory {
      continue;
    }
    let dir_path = normalize_lexical_path(Path::new(entry_key));
    let covers = normalized == dir_path || normalized.starts_with(&dir_path);
    if covers {
      let depth = dir_path.components().count();
      if best.as_ref().is_none_or(|(best_depth, _, _)| depth > *best_depth) {
        best = Some((depth, dir_path, record));
      }
    }
  }
  best.map(|(_, path, record)| (path, record))
}

/// 清理不再被任何剩余连接引用的无主 Bookmark。
#[cfg(any(test, all(target_os = "macos", feature = "mas")))]
fn prune_store(store: &mut BookmarkStore, referenced_paths: &[PathBuf]) -> bool {
  let normalized_refs: Vec<PathBuf> =
    referenced_paths.iter().map(|path| normalize_lexical_path(path)).collect();
  let before = store.entries.len();
  store.entries.retain(|entry_key, record| {
    let entry_path = normalize_lexical_path(Path::new(entry_key));
    match record.scope {
      BookmarkScope::File => normalized_refs.iter().any(|reference| reference == &entry_path),
      BookmarkScope::Directory => normalized_refs
        .iter()
        .any(|reference| reference == &entry_path || reference.starts_with(&entry_path)),
    }
  });
  store.entries.len() != before
}

/// 收集一条连接配置在沙盒下需要访问的全部本地路径及所需粒度。
pub fn profile_bookmark_requirements(profile: &ConnectionProfile) -> Vec<(PathBuf, BookmarkScope)> {
  let mut items = Vec::new();
  if matches!(profile.db_type, DatabaseType::SQLite | DatabaseType::DuckDB) {
    if let Some(database) = profile.database.as_deref() {
      let trimmed = database.trim();
      if !trimmed.is_empty() && trimmed != ":memory:" && Path::new(trimmed).is_absolute() {
        items.push((PathBuf::from(trimmed), BookmarkScope::Directory));
      }
    }
  }
  if let Some(tunnel) = profile.ssh_tunnel.as_ref() {
    if tunnel.auth == SshAuthMethod::PrivateKey {
      let trimmed = tunnel.private_key_path.trim();
      if !trimmed.is_empty() {
        items.push((PathBuf::from(trimmed), BookmarkScope::File));
      }
    }
  }
  for cert in [
    profile.ca_certificate_path.as_deref(),
    profile.client_certificate_path.as_deref(),
    profile.client_key_path.as_deref(),
  ]
  .into_iter()
  .flatten()
  {
    let trimmed = cert.trim();
    if !trimmed.is_empty() {
      items.push((PathBuf::from(trimmed), BookmarkScope::File));
    }
  }
  items
}

/// 进程内按 Bookmark 路径做引用计数的作用域表。
/// 首次进入调用 `start`，重复借用只增计数，最后一个守卫 Drop 归零时才调 `stop`，防止 macOS 作用域槽位泄漏。
#[cfg(any(test, all(target_os = "macos", feature = "mas")))]
struct ActiveScope<H> {
  handle: H,
  ref_count: usize,
}

#[cfg(any(test, all(target_os = "macos", feature = "mas")))]
struct ScopeTable<H> {
  active: Mutex<HashMap<PathBuf, ActiveScope<H>>>,
  stop_fn: fn(&H),
}

#[cfg(any(test, all(target_os = "macos", feature = "mas")))]
impl<H> ScopeTable<H> {
  fn new(stop_fn: fn(&H)) -> Self {
    Self { active: Mutex::new(HashMap::new()), stop_fn }
  }

  fn acquire<F>(self: &Arc<Self>, key: PathBuf, start_fn: F) -> Result<ScopeLease<H>, String>
  where
    F: FnOnce() -> Result<H, String>,
  {
    {
      let mut guard = self.active.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
      if let Some(existing) = guard.get_mut(&key) {
        existing.ref_count = existing.ref_count.saturating_add(1);
        return Ok(ScopeLease { table: Arc::clone(self), key });
      }
    }

    let handle = start_fn()?;
    let mut guard = self.active.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    if let Some(existing) = guard.get_mut(&key) {
      // 并发竞态下另一线程已先登记同一作用域：释放刚开启的重复句柄，复用已有条目
      (self.stop_fn)(&handle);
      existing.ref_count = existing.ref_count.saturating_add(1);
    } else {
      guard.insert(key.clone(), ActiveScope { handle, ref_count: 1 });
    }
    Ok(ScopeLease { table: Arc::clone(self), key })
  }

  fn release(&self, key: &Path) {
    let to_stop = {
      let mut guard = self.active.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
      match guard.get_mut(key) {
        Some(existing) if existing.ref_count > 1 => {
          existing.ref_count -= 1;
          None
        }
        Some(_) => guard.remove(key).map(|entry| entry.handle),
        None => None,
      }
    };
    if let Some(handle) = to_stop {
      (self.stop_fn)(&handle);
    }
  }
}

#[cfg(any(test, all(target_os = "macos", feature = "mas")))]
struct ScopeLease<H> {
  table: Arc<ScopeTable<H>>,
  key: PathBuf,
}

#[cfg(any(test, all(target_os = "macos", feature = "mas")))]
impl<H> Drop for ScopeLease<H> {
  fn drop(&mut self) {
    self.table.release(&self.key);
  }
}

#[cfg(all(target_os = "macos", feature = "mas"))]
mod macos_mas {
  use super::*;
  use base64::engine::general_purpose::STANDARD;
  use base64::Engine;
  use objc2::rc::Retained;
  use objc2::runtime::Bool;
  use objc2_foundation::{
    NSData, NSString, NSURLBookmarkCreationOptions, NSURLBookmarkResolutionOptions, NSURL,
  };
  use std::sync::OnceLock;

  /// Apple 官方文档明确 `NSURL` 实例不可变且 `startAccessingSecurityScopedResource` /
  /// `stopAccessingSecurityScopedResource` 可跨线程成对调用。
  struct SendUrl(Retained<NSURL>);
  unsafe impl Send for SendUrl {}

  static ACTIVE_SCOPES: OnceLock<Arc<ScopeTable<SendUrl>>> = OnceLock::new();
  static STORE_LOCK: OnceLock<Mutex<()>> = OnceLock::new();

  fn active_scopes() -> &'static Arc<ScopeTable<SendUrl>> {
    ACTIVE_SCOPES.get_or_init(|| {
      Arc::new(ScopeTable::new(|handle: &SendUrl| {
        // SAFETY: 该 URL 仅在 `startAccessingSecurityScopedResource` 返回 true 后存入表内，
        // 且仅在引用计数归零时调用一次成对释放。
        unsafe { handle.0.stopAccessingSecurityScopedResource() };
      }))
    })
  }

  fn store_lock() -> &'static Mutex<()> {
    STORE_LOCK.get_or_init(|| Mutex::new(()))
  }

  fn container_home_dir() -> Option<PathBuf> {
    std::env::var_os("HOME").map(PathBuf::from)
  }

  fn create_bookmark_bytes(path: &Path, scope: BookmarkScope) -> Result<Vec<u8>, String> {
    let path_str = path.to_string_lossy();
    let ns_path = NSString::from_str(&path_str);
    let url = NSURL::fileURLWithPath_isDirectory(&ns_path, scope == BookmarkScope::Directory);
    let data = url
      .bookmarkDataWithOptions_includingResourceValuesForKeys_relativeToURL_error(
        NSURLBookmarkCreationOptions::WithSecurityScope,
        None,
        None,
      )
      .map_err(|error| format!("Failed to create security-scoped bookmark: {error}"))?;
    Ok(data.to_vec())
  }

  fn resolve_and_start(bytes: &[u8]) -> Result<(SendUrl, Option<Vec<u8>>), String> {
    let data = NSData::with_bytes(bytes);
    let mut is_stale = Bool::NO;
    // SAFETY: `is_stale` 是栈上有效可变引用，`data` 为合法 NSData。
    let url = unsafe {
      NSURL::URLByResolvingBookmarkData_options_relativeToURL_bookmarkDataIsStale_error(
        &data,
        NSURLBookmarkResolutionOptions::WithSecurityScope,
        None,
        &mut is_stale,
      )
    }
    .map_err(|error| format!("Failed to resolve security-scoped bookmark: {error}"))?;

    // SAFETY: `url` 为刚刚解析出的有效安全作用域 NSURL。
    let started = unsafe { url.startAccessingSecurityScopedResource() };
    if !started {
      return Err("startAccessingSecurityScopedResource returned false".to_string());
    }

    let refreshed = if is_stale.as_bool() {
      url
        .bookmarkDataWithOptions_includingResourceValuesForKeys_relativeToURL_error(
          NSURLBookmarkCreationOptions::WithSecurityScope,
          None,
          None,
        )
        .ok()
        .map(|fresh| fresh.to_vec())
    } else {
      None
    };

    Ok((SendUrl(url), refreshed))
  }

  pub struct SandboxAccessGuard {
    _lease: Option<ScopeLease<SendUrl>>,
  }

  impl SandboxAccessGuard {
    pub fn noop() -> Self {
      Self { _lease: None }
    }
  }

  pub fn register_bookmark(
    config_dir: &Path,
    path: &Path,
    scope: BookmarkScope,
  ) -> Result<String, String> {
    let normalized = normalize_lexical_path(path);
    let key = path_key(&normalized);
    if is_inside_container_dirs(
      &normalized,
      config_dir,
      &std::env::temp_dir(),
      container_home_dir().as_deref(),
    ) {
      return Ok(key);
    }
    let bytes = create_bookmark_bytes(&normalized, scope)?;
    let encoded = STANDARD.encode(bytes);
    let _lock = store_lock().lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    let mut store = load_store(config_dir);
    store.version = BOOKMARKS_SCHEMA_VERSION;
    store.entries.insert(key.clone(), BookmarkRecord { scope, bookmark: encoded });
    save_store(config_dir, &store)?;
    Ok(key)
  }

  pub fn has_bookmark(config_dir: &Path, path: &Path, scope: BookmarkScope) -> bool {
    let normalized = normalize_lexical_path(path);
    if is_inside_container_dirs(
      &normalized,
      config_dir,
      &std::env::temp_dir(),
      container_home_dir().as_deref(),
    ) {
      return true;
    }
    let _lock = store_lock().lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    let store = load_store(config_dir);
    find_matching_entry(&store, &normalized, scope).is_some()
  }

  pub fn acquire_for_path(
    config_dir: &Path,
    target: &Path,
    scope: BookmarkScope,
  ) -> Result<SandboxAccessGuard, String> {
    let normalized = normalize_lexical_path(target);
    if is_inside_container_dirs(
      &normalized,
      config_dir,
      &std::env::temp_dir(),
      container_home_dir().as_deref(),
    ) {
      return Ok(SandboxAccessGuard::noop());
    }

    let (entry_path, record_scope, encoded) = {
      let _lock = store_lock().lock().unwrap_or_else(|poisoned| poisoned.into_inner());
      let store = load_store(config_dir);
      let Some((entry_path, record)) = find_matching_entry(&store, &normalized, scope) else {
        return Err(sandbox_access_required(scope, &normalized));
      };
      (entry_path, record.scope, record.bookmark.clone())
    };

    let bytes = STANDARD
      .decode(encoded.as_bytes())
      .map_err(|_| sandbox_access_required(scope, &normalized))?;

    let mut refreshed_bytes: Option<Vec<u8>> = None;
    let lease = active_scopes().acquire(entry_path.clone(), || {
      let (handle, fresh) =
        resolve_and_start(&bytes).map_err(|_| sandbox_access_required(scope, &normalized))?;
      refreshed_bytes = fresh;
      Ok(handle)
    })?;

    if let Some(fresh) = refreshed_bytes {
      let _lock = store_lock().lock().unwrap_or_else(|poisoned| poisoned.into_inner());
      let mut store = load_store(config_dir);
      store.version = BOOKMARKS_SCHEMA_VERSION;
      store.entries.insert(
        path_key(&entry_path),
        BookmarkRecord { scope: record_scope, bookmark: STANDARD.encode(fresh) },
      );
      if let Err(error) = save_store(config_dir, &store) {
        log::warn!("刷新过期 Security-Scoped Bookmark 写回失败: {error}");
      }
    }

    Ok(SandboxAccessGuard { _lease: Some(lease) })
  }

  pub fn prune_for_connections(config_dir: &Path, connections: &[ConnectionProfile]) {
    let referenced: Vec<PathBuf> =
      connections.iter().flat_map(profile_bookmark_requirements).map(|(path, _)| path).collect();
    let _lock = store_lock().lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    let mut store = load_store(config_dir);
    if prune_store(&mut store, &referenced) {
      if let Err(error) = save_store(config_dir, &store) {
        log::warn!("清理无主 Security-Scoped Bookmark 失败: {error}");
      }
    }
  }
}

#[cfg(not(all(target_os = "macos", feature = "mas")))]
mod noop {
  use super::*;

  pub struct SandboxAccessGuard;

  impl SandboxAccessGuard {
    pub fn noop() -> Self {
      Self
    }
  }

  pub fn register_bookmark(
    _config_dir: &Path,
    path: &Path,
    _scope: BookmarkScope,
  ) -> Result<String, String> {
    Ok(path_key(path))
  }

  pub fn has_bookmark(_config_dir: &Path, _path: &Path, _scope: BookmarkScope) -> bool {
    true
  }

  pub fn acquire_for_path(
    _config_dir: &Path,
    _target: &Path,
    _scope: BookmarkScope,
  ) -> Result<SandboxAccessGuard, String> {
    Ok(SandboxAccessGuard::noop())
  }

  pub fn prune_for_connections(_config_dir: &Path, _connections: &[ConnectionProfile]) {}
}

#[cfg(all(target_os = "macos", feature = "mas"))]
pub use macos_mas::{
  acquire_for_path, has_bookmark, prune_for_connections, register_bookmark, SandboxAccessGuard,
};

#[cfg(not(all(target_os = "macos", feature = "mas")))]
pub use noop::{
  acquire_for_path, has_bookmark, prune_for_connections, register_bookmark, SandboxAccessGuard,
};

/// 为一条连接配置所需的所有本地资源（SQLite/DuckDB 父目录、SSH 私钥、TLS 证书）获取沙盒访问守卫。
/// 任一资源未授权时立即中止并释放已获取的前序守卫，返回结构化 `DATAOMNI_SANDBOX_ACCESS_REQUIRED`。
pub fn acquire_for_profile(
  config_dir: &Path,
  profile: &ConnectionProfile,
) -> Result<Vec<SandboxAccessGuard>, String> {
  let requirements = profile_bookmark_requirements(profile);
  let mut guards = Vec::with_capacity(requirements.len());
  for (path, scope) in requirements {
    guards.push(acquire_for_path(config_dir, &path, scope)?);
  }
  Ok(guards)
}

#[cfg(test)]
mod tests {
  use super::*;
  use std::sync::atomic::{AtomicUsize, Ordering};

  fn sample_store() -> BookmarkStore {
    let mut entries = BTreeMap::new();
    entries.insert(
      "/Users/alice/dbs".to_string(),
      BookmarkRecord { scope: BookmarkScope::Directory, bookmark: "ZGlyMQ==".to_string() },
    );
    entries.insert(
      "/Users/alice/dbs/nested".to_string(),
      BookmarkRecord { scope: BookmarkScope::Directory, bookmark: "ZGlyMg==".to_string() },
    );
    entries.insert(
      "/Users/alice/.ssh/id_ed25519".to_string(),
      BookmarkRecord { scope: BookmarkScope::File, bookmark: "ZmlsZTE=".to_string() },
    );
    entries.insert(
      "/Users/alice/single/app.sqlite".to_string(),
      BookmarkRecord { scope: BookmarkScope::File, bookmark: "ZmlsZTI=".to_string() },
    );
    BookmarkStore { version: BOOKMARKS_SCHEMA_VERSION, entries }
  }

  #[test]
  fn directory_scope_requires_directory_bookmark_and_prefers_deepest_ancestor() {
    let store = sample_store();

    // 深层子目录优先匹配最深祖先目录 Bookmark
    let (matched, rec) = find_matching_entry(
      &store,
      Path::new("/Users/alice/dbs/nested/sales.sqlite"),
      BookmarkScope::Directory,
    )
    .expect("must match deepest directory bookmark");
    assert_eq!(matched, PathBuf::from("/Users/alice/dbs/nested"));
    assert_eq!(rec.bookmark, "ZGlyMg==");

    // 目录 Bookmark 也可满足该目录下单文件（如私钥/证书）的访问需求
    let (dir_for_file, _) =
      find_matching_entry(&store, Path::new("/Users/alice/dbs/ca.pem"), BookmarkScope::File)
        .expect("directory bookmark covers file inside it");
    assert_eq!(dir_for_file, PathBuf::from("/Users/alice/dbs"));

    // 精确单文件 Bookmark 满足 File 需求
    let (exact_file, _) =
      find_matching_entry(&store, Path::new("/Users/alice/.ssh/id_ed25519"), BookmarkScope::File)
        .expect("exact file bookmark matches");
    assert_eq!(exact_file, PathBuf::from("/Users/alice/.ssh/id_ed25519"));

    // 反向门禁：单文件 Bookmark 绝不能满足 Directory 需求（E4 实证单文件下 WAL 必失败）
    assert!(
      find_matching_entry(
        &store,
        Path::new("/Users/alice/single/app.sqlite"),
        BookmarkScope::Directory,
      )
      .is_none(),
      "single-file bookmark must never satisfy directory scope"
    );

    // 前缀名称相似的兄弟目录不得误匹配
    assert!(find_matching_entry(
      &store,
      Path::new("/Users/alice/dbs-backup/app.sqlite"),
      BookmarkScope::Directory,
    )
    .is_none());
  }

  #[test]
  fn container_paths_are_exempt_and_outside_paths_are_not() {
    let config_dir = Path::new("/Users/alice/Library/Containers/com.dataomni.app/Data/Library/Application Support/com.dataomni.app");
    let temp_dir = Path::new("/Users/alice/Library/Containers/com.dataomni.app/Data/tmp");
    let container_home = Path::new("/Users/alice/Library/Containers/com.dataomni.app/Data");

    assert!(is_inside_container_dirs(
      &config_dir.join("demo/dataomni-demo.sqlite"),
      config_dir,
      temp_dir,
      Some(container_home),
    ));
    assert!(is_inside_container_dirs(
      &temp_dir.join("export.part"),
      config_dir,
      temp_dir,
      Some(container_home),
    ));
    assert!(!is_inside_container_dirs(
      Path::new("/Users/alice/Documents/work.sqlite"),
      config_dir,
      temp_dir,
      Some(container_home),
    ));
  }

  #[test]
  fn ref_counted_scope_table_starts_once_and_stops_only_on_last_drop() {
    static STOPS: AtomicUsize = AtomicUsize::new(0);
    STOPS.store(0, Ordering::SeqCst);

    let table: Arc<ScopeTable<usize>> = Arc::new(ScopeTable::new(|_| {
      STOPS.fetch_add(1, Ordering::SeqCst);
    }));
    let starts = AtomicUsize::new(0);

    let key = PathBuf::from("/Users/alice/dbs");
    let lease_a = table
      .acquire(key.clone(), || {
        starts.fetch_add(1, Ordering::SeqCst);
        Ok(1)
      })
      .expect("first acquire");
    let lease_b = table
      .acquire(key.clone(), || {
        starts.fetch_add(1, Ordering::SeqCst);
        Ok(2)
      })
      .expect("second acquire reuses active scope");

    assert_eq!(starts.load(Ordering::SeqCst), 1);
    assert_eq!(STOPS.load(Ordering::SeqCst), 0);

    drop(lease_a);
    assert_eq!(STOPS.load(Ordering::SeqCst), 0, "must not stop while another lease is live");

    drop(lease_b);
    assert_eq!(STOPS.load(Ordering::SeqCst), 1, "must stop exactly once when refcount reaches 0");
  }

  #[test]
  fn store_roundtrips_and_prunes_orphaned_bookmarks_only() {
    let dir = std::env::temp_dir().join(format!("dataomni-bm-test-{}", uuid::Uuid::new_v4()));
    let mut store = sample_store();
    save_store(&dir, &store).expect("save store");

    let loaded = load_store(&dir);
    assert_eq!(loaded, store);

    // 保留 /Users/alice/dbs/nested/sales.sqlite，则两个祖先目录均应保留，无主单文件应清理
    let changed = prune_store(&mut store, &[PathBuf::from("/Users/alice/dbs/nested/sales.sqlite")]);
    assert!(changed);
    assert!(store.entries.contains_key("/Users/alice/dbs"));
    assert!(store.entries.contains_key("/Users/alice/dbs/nested"));
    assert!(!store.entries.contains_key("/Users/alice/.ssh/id_ed25519"));
    assert!(!store.entries.contains_key("/Users/alice/single/app.sqlite"));

    // 再次清理无变化返回 false
    assert!(!prune_store(&mut store, &[PathBuf::from("/Users/alice/dbs/nested/sales.sqlite")]));

    let _ = std::fs::remove_dir_all(&dir);
  }

  #[test]
  fn structured_access_error_includes_scope_and_path() {
    assert_eq!(
      sandbox_access_required(BookmarkScope::Directory, Path::new("/Users/alice/dbs/app.sqlite")),
      "DATAOMNI_SANDBOX_ACCESS_REQUIRED: [directory] /Users/alice/dbs/app.sqlite"
    );
    assert_eq!(
      sandbox_access_required(BookmarkScope::File, Path::new("/Users/alice/.ssh/id_ed25519")),
      "DATAOMNI_SANDBOX_ACCESS_REQUIRED: [file] /Users/alice/.ssh/id_ed25519"
    );
  }
}
