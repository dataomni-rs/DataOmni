//! SSH 隧道：本地开一个端口，转发到跳板机后面的数据库。
//!
//! 这是整个连接路径上唯一一处「连接串不是纯函数的产物」。没有隧道的时候
//! `to_connection_string` 拿 profile 算出一个字符串就完了；有隧道的时候，
//! 字符串里的 `127.0.0.1:<端口>` 背后是一条活着的 SSH 会话，要有人负责
//! 建立、复用、拆除，以及在它死掉时报出来。那个人就是 [`TunnelRegistry`]。
//!
//! 设计说明与验收标准在 `rfcs/ssh-tunnel.md`。几条刻意的边界：
//!
//! - **只监听 `127.0.0.1`。** 本地那个端口上没有任何认证，绑到 `0.0.0.0`
//!   等于把跳板机后面的数据库开放给同一个网络里的所有人。
//! - **主机密钥一定校验，没有跳过的开关。** 不校验的 SSH 客户端可以被中间人
//!   劫持，而劫持成功时功能看起来是完全正常的。
//! - **不自动重连。** 会话断了就把隧道从注册表里摘掉，下一次请求重新建立；
//!   「重连期间已经发出去的查询怎么办」是连接池的问题，不在这里回答。

use crate::models::{ConnectionProfile, SshAuthMethod, SshTunnelConfig};
use russh::client::{self, Handle};
use russh::keys::known_hosts::known_host_keys_path;
use russh::keys::{
  load_secret_key, HashAlg, PrivateKeyWithHashAlg, PublicKey, PublicKeyOrCertificate,
};
use russh::ChannelStream;
use serde::Serialize;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::Mutex;

/// 建立会话的上限。比诊断那边的 5 秒宽一些：这里要走完 TCP、密钥交换、
/// 认证三段，而且用户是明确地在等一条隧道建起来。
const CONNECT_TIMEOUT: Duration = Duration::from_secs(15);

/// 失败的原因要分开报，因为用户的下一步完全不同：主机密钥变了是安全事件，
/// 没有记录是一次待确认的首连，认证失败是钥匙不对，连不上是网络。
#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum TunnelError {
  /// known_hosts 里有同算法的记录，但密钥和服务器给的不一样。
  /// 这是**可能有中间人**，不是一个可以点「继续」的提示。
  /// `recorded` 是记着的那些指纹，`fingerprint` 是服务器这次给的
  HostKeyChanged {
    recorded: Vec<String>,
    fingerprint: String,
  },
  /// known_hosts 里没有这台主机。要用户看过指纹之后显式信任
  HostKeyUnknown {
    fingerprint: String,
  },
  PrivateKey {
    message: String,
  },
  /// 私钥是加密的，而没有给口令
  PrivateKeyLocked,
  /// 给了口令，但解不开这把私钥
  PrivateKeyPassphrase,
  AuthRejected,
  Ssh {
    message: String,
  },
}

impl From<russh::Error> for TunnelError {
  fn from(error: russh::Error) -> Self {
    TunnelError::Ssh { message: error.to_string() }
  }
}

/// 送到界面上的写法是 `CODE: 数据`，和 `connection_service` 里那一套一致。
///
/// 冒号后面只放数据（指纹、操作系统给的原因），句子在前端的文案目录里——
/// 否则英文界面上会印出中文，这在 TLS 那边已经真的发生过。
pub const SSH_HOST_KEY_CHANGED: &str = "DATAOMNI_SSH_HOST_KEY_CHANGED";
pub const SSH_HOST_KEY_UNKNOWN: &str = "DATAOMNI_SSH_HOST_KEY_UNKNOWN";
/// 二次握手核验时服务端返回的公钥指纹与用户确认的不一致（防 TOCTOU 中间人）
pub const SSH_HOST_KEY_MISMATCH: &str = "DATAOMNI_SSH_HOST_KEY_MISMATCH";
pub const SSH_PRIVATE_KEY_UNREADABLE: &str = "DATAOMNI_SSH_PRIVATE_KEY_UNREADABLE";
/// 私钥有口令而这里没有口令。和「读不了」分开：用户的下一步是去填那一格，
/// 不是去查文件权限
pub const SSH_PRIVATE_KEY_LOCKED: &str = "DATAOMNI_SSH_PRIVATE_KEY_LOCKED";
/// 口令不对。和「认证被拒」分开：钥匙本身没问题，是解锁它的口令错了——
/// 报成认证失败会让人去查服务器上的 authorized_keys，而那边什么事都没有
pub const SSH_PRIVATE_KEY_PASSPHRASE: &str = "DATAOMNI_SSH_PRIVATE_KEY_PASSPHRASE";
pub const SSH_AUTH_REJECTED: &str = "DATAOMNI_SSH_AUTH_REJECTED";
pub const SSH_FAILED: &str = "DATAOMNI_SSH_FAILED";
pub const SSH_HOST_KEY_CERTIFICATE: &str = "DATAOMNI_SSH_HOST_KEY_CERTIFICATE";
pub const SSH_KNOWN_HOSTS_UNREADABLE: &str = "DATAOMNI_SSH_KNOWN_HOSTS_UNREADABLE";
pub const SSH_CONNECT_TIMEOUT: &str = "DATAOMNI_SSH_CONNECT_TIMEOUT";
pub const SSH_LOCAL_PORT_UNAVAILABLE: &str = "DATAOMNI_SSH_LOCAL_PORT_UNAVAILABLE";

impl std::fmt::Display for TunnelError {
  fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    match self {
      // 两个指纹之间用箭头分开：记录的在左，服务器这次给的在右。
      // 箭头不属于任何一种语言，所以可以留在数据里
      TunnelError::HostKeyChanged { recorded, fingerprint } => {
        write!(formatter, "{SSH_HOST_KEY_CHANGED}: {} → {fingerprint}", recorded.join(" / "))
      }
      TunnelError::HostKeyUnknown { fingerprint } => {
        write!(formatter, "{SSH_HOST_KEY_UNKNOWN}: {fingerprint}")
      }
      TunnelError::PrivateKey { message } => {
        write!(formatter, "{SSH_PRIVATE_KEY_UNREADABLE}: {message}")
      }
      TunnelError::PrivateKeyLocked => write!(formatter, "{SSH_PRIVATE_KEY_LOCKED}"),
      TunnelError::PrivateKeyPassphrase => write!(formatter, "{SSH_PRIVATE_KEY_PASSPHRASE}"),
      TunnelError::AuthRejected => write!(formatter, "{SSH_AUTH_REJECTED}"),
      // `message` 本身可能已经是一个码（超时、本地端口、known_hosts 读不了
      // 都是自己产生的），那时不要再套一层 `SSH_FAILED:`——前端只认开头那个码，
      // 套两层的结果是里面那个永远查不到
      TunnelError::Ssh { message } if message.starts_with("DATAOMNI_") => {
        write!(formatter, "{message}")
      }
      TunnelError::Ssh { message } => write!(formatter, "{SSH_FAILED}: {message}"),
    }
  }
}

/// 只做一件事：拿服务器给的主机密钥去比 known_hosts。
///
/// `known_hosts` 是注入的而不是写死 `~/.ssh/known_hosts`，因为三种处置
/// （匹配 / 变了 / 没记录）必须能用临时文件测出来。
struct HostKeyCheck {
  host: String,
  port: u16,
  known_hosts: PathBuf,
}

impl client::Handler for HostKeyCheck {
  type Error = TunnelError;

  async fn check_server_key(
    &mut self,
    server_public_key: &PublicKeyOrCertificate,
  ) -> Result<bool, Self::Error> {
    let PublicKeyOrCertificate::PublicKey { key, .. } = server_public_key else {
      // 证书型主机密钥要按 CA 校验，是另一套机制。没有实现就不要假装通过
      return Err(TunnelError::Ssh { message: SSH_HOST_KEY_CERTIFICATE.to_string() });
    };

    verify_host_key(&self.host, self.port, key, &self.known_hosts).map(|()| true)
  }
}

/// 三种处置：对得上、对不上、没见过。
///
/// 自己比而不用 `check_known_hosts_path`，是因为那个函数的错误里带的行号
/// 会算错——它在跳过 `#` 注释行时不给行号计数器加一，所以注释上面有几行，
/// 报出来的行号就少几。指着错的行让人去核对，比不给行号更糟。这里改成报
/// **记录着的指纹**：那正是用户要拿去比的东西，而且不依赖行的算法。
///
/// 抽成独立函数是为了能直接测——走 `client::Handler` 得先有一台服务器。
fn verify_host_key(
  host: &str,
  port: u16,
  key: &PublicKey,
  known_hosts: &Path,
) -> Result<(), TunnelError> {
  let fingerprint = key.fingerprint(HashAlg::Sha256).to_string();
  // OpenSSH 记录与比对都用小写的主机名（散列的记录散列的也是小写），russh 照原样比
  let host = host.to_ascii_lowercase();
  let recorded = known_host_keys_path(&host, port, known_hosts).map_err(|error| {
    TunnelError::Ssh { message: format!("{SSH_KNOWN_HOSTS_UNREADABLE}: {error}") }
  })?;

  if recorded.iter().any(|(_, candidate)| candidate == key) {
    return Ok(());
  }

  // 有同算法的记录却对不上 = 密钥变了；连同算法的记录都没有 = 没见过这台
  // 主机。两者的下一步完全不同：前者要去查为什么变了，后者只需要核一次指纹。
  // 合成一句话的后果是用户要么把首连当成攻击，要么把攻击当成首连
  let conflicting: Vec<String> = recorded
    .iter()
    .filter(|(_, candidate)| candidate.algorithm() == key.algorithm())
    .map(|(_, candidate)| candidate.fingerprint(HashAlg::Sha256).to_string())
    .collect();

  if conflicting.is_empty() {
    Err(TunnelError::HostKeyUnknown { fingerprint })
  } else {
    Err(TunnelError::HostKeyChanged { recorded: conflicting, fingerprint })
  }
}

/// 一条建好的隧道。
///
/// `local_port` 是给连接串用的；`_shutdown` 一旦被 drop，转发任务就会退出——
/// 这样「拆除隧道」就是「把这个结构丢掉」，不需要额外记着调什么。
pub struct ActiveTunnel {
  pub local_port: u16,
  fingerprint: String,
  session: Arc<Handle<HostKeyCheck>>,
  _shutdown: tokio::sync::oneshot::Sender<()>,
}

impl ActiveTunnel {
  /// SSH 会话还活着吗。死了就该重建，而不是让用户连一个已经空掉的本地端口
  pub fn is_alive(&self) -> bool {
    !self.session.is_closed()
  }

  /// 主动向跳板机发 SSH Disconnect，避免高频短连接把远端 sshd 留在半开状态
  pub async fn disconnect(&self) {
    if !self.session.is_closed() {
      let _ = tokio::time::timeout(
        Duration::from_millis(500),
        self.session.disconnect(russh::Disconnect::ByApplication, "", "en"),
      )
      .await;
    }
  }
}

/// 决定复用隧道是否仍匹配当前配置的指纹（不含任何口令/私钥内容）
fn tunnel_fingerprint(config: &ConnectionProfile, tunnel: &SshTunnelConfig) -> String {
  let (target_host, target_port) = tunnel.target(config);
  let auth = match tunnel.auth {
    SshAuthMethod::PrivateKey => "key",
    SshAuthMethod::Password => "pwd",
  };
  format!(
    "{}:{}@{}|{}|{}|{}:{}",
    tunnel.host,
    tunnel.port,
    tunnel.username,
    auth,
    tunnel.private_key_path,
    target_host,
    target_port
  )
}

/// 把开头的 `~` 换成当前用户的主目录。
///
/// 不展开的后果是一句「文件不存在」，而用户填的正是界面上占位符提示的
/// `~/.ssh/id_rsa`——命令行 `ssh` 认这个写法，没有理由这里不认。曾经的做法
/// 是在错误里写「路径不能用 ~」，那是让用户去迁就一个本该由程序做的展开。
///
/// `~other/…`（别人的主目录）**不展开**：那要查 passwd，而且几乎没人这么填。
/// 原样交给文件系统去报「不存在」，好过猜一个路径然后读到别的文件。
fn expand_home(path: &str) -> String {
  let Some(rest) = path.strip_prefix('~') else {
    return path.to_string();
  };
  // `~` 单独一个，或者 `~/…` 或 `~\…`；`~name` 的下一个字符不是分隔符，不动它
  if !rest.is_empty() && !rest.starts_with('/') && !rest.starts_with('\\') {
    return path.to_string();
  }
  let Some(home) = std::env::home_dir() else {
    return path.to_string();
  };
  format!("{}{rest}", home.display())
}

/// 按构建渠道选择 `known_hosts` 位置（`rfcs/mac-app-store.md` §3.4）：
/// - 非 MAS 构建：读用户 `~/.ssh/known_hosts`，与命令行 `ssh` 保持同一份；
/// - MAS 沙盒构建：宿主 `~/.ssh` 不可直读，迁入应用容器 `<app_config_dir>/known_hosts`。
pub fn known_hosts_path_for(is_mas_build: bool, app_config_dir: Option<&Path>) -> Option<PathBuf> {
  if is_mas_build {
    return app_config_dir.map(|dir| dir.join("known_hosts")).or_else(|| {
      crate::services::app_identity::app_identity().config_dir().map(|dir| dir.join("known_hosts"))
    });
  }
  std::env::home_dir().map(|home| home.join(".ssh").join("known_hosts"))
}

/// 用户自己的 `~/.ssh/known_hosts`（非 MAS）或应用容器内 `known_hosts`（MAS）。
pub fn default_known_hosts() -> Option<PathBuf> {
  known_hosts_path_for(cfg!(feature = "mas"), None)
}

/// 优先结合 Tauri 解析出的 `app_config_dir` 计算当前生效的 `known_hosts` 路径。
pub fn default_known_hosts_with_config_dir(app_config_dir: Option<&Path>) -> Option<PathBuf> {
  known_hosts_path_for(cfg!(feature = "mas"), app_config_dir)
}

fn format_known_hosts_entry(host: &str, port: u16, key: &PublicKey) -> Result<String, TunnelError> {
  let host_trimmed = host.trim();
  if host_trimmed.is_empty() || host_trimmed.chars().any(|ch| ch.is_whitespace() || ch.is_control())
  {
    return Err(TunnelError::Ssh {
      message: "invalid SSH host name for known_hosts entry".to_string(),
    });
  }
  let normalized_host = host_trimmed.to_ascii_lowercase();
  let host_token = if port == 22 { normalized_host } else { format!("[{normalized_host}]:{port}") };
  let openssh_key = key.to_openssh().map_err(|error| TunnelError::Ssh {
    message: format!("failed to format SSH host public key: {error}"),
  })?;
  Ok(format!("{host_token} {openssh_key}"))
}

fn write_known_hosts_atomically(dest: &Path, contents: &str) -> Result<(), String> {
  if let Some(parent) = dest.parent() {
    if !parent.as_os_str().is_empty() {
      std::fs::create_dir_all(parent)
        .map_err(|error| format!("{SSH_KNOWN_HOSTS_UNREADABLE}: {error}"))?;
    }
  }
  let part = dest.with_file_name(format!(
    "{}.part-{}",
    dest.file_name().and_then(|name| name.to_str()).unwrap_or("known_hosts"),
    uuid::Uuid::new_v4()
  ));
  std::fs::write(&part, contents)
    .map_err(|error| format!("{SSH_KNOWN_HOSTS_UNREADABLE}: {error}"))?;
  #[cfg(unix)]
  {
    use std::os::unix::fs::PermissionsExt;
    let _ = std::fs::set_permissions(&part, std::fs::Permissions::from_mode(0o600));
  }
  std::fs::rename(&part, dest).map_err(|error| {
    let _ = std::fs::remove_file(&part);
    format!("{SSH_KNOWN_HOSTS_UNREADABLE}: {error}")
  })?;
  Ok(())
}

/// 校验对端公钥指纹与用户显式确认的 `expected_fingerprint` 逐字节一致，且绝不覆盖已有冲突主机键，
/// 随后将 OpenSSH 格式公钥行原子追加写入 `known_hosts`。
pub fn append_trusted_host_key(
  host: &str,
  port: u16,
  key: &PublicKey,
  expected_fingerprint: &str,
  known_hosts: &Path,
) -> Result<(), TunnelError> {
  let actual = key.fingerprint(HashAlg::Sha256).to_string();
  if actual != expected_fingerprint.trim() {
    return Err(TunnelError::Ssh { message: format!("{SSH_HOST_KEY_MISMATCH}: {actual}") });
  }

  match verify_host_key(host, port, key, known_hosts) {
    Ok(()) => return Ok(()),
    Err(TunnelError::HostKeyChanged { recorded, fingerprint }) => {
      return Err(TunnelError::HostKeyChanged { recorded, fingerprint });
    }
    Err(TunnelError::HostKeyUnknown { .. }) => {}
    Err(other) => return Err(other),
  }

  let entry = format_known_hosts_entry(host, port, key)?;
  let mut contents = match std::fs::read_to_string(known_hosts) {
    Ok(existing) => existing,
    Err(error) if error.kind() == std::io::ErrorKind::NotFound => String::new(),
    Err(error) => {
      return Err(TunnelError::Ssh { message: format!("{SSH_KNOWN_HOSTS_UNREADABLE}: {error}") });
    }
  };
  if !contents.is_empty() && !contents.ends_with('\n') {
    contents.push('\n');
  }
  contents.push_str(&entry);
  contents.push('\n');
  write_known_hosts_atomically(known_hosts, &contents)
    .map_err(|message| TunnelError::Ssh { message })
}

struct CaptureHostKeyHandler {
  captured: Arc<std::sync::Mutex<Option<Result<PublicKey, TunnelError>>>>,
}

impl client::Handler for CaptureHostKeyHandler {
  type Error = TunnelError;

  async fn check_server_key(
    &mut self,
    server_public_key: &PublicKeyOrCertificate,
  ) -> Result<bool, Self::Error> {
    let outcome = match server_public_key {
      PublicKeyOrCertificate::PublicKey { key, .. } => Ok(key.clone()),
      _ => Err(TunnelError::Ssh { message: SSH_HOST_KEY_CERTIFICATE.to_string() }),
    };
    if let Ok(mut slot) = self.captured.lock() {
      *slot = Some(outcome);
    }
    // 捕获公钥后立即拒绝继续握手，绝不进入认证阶段
    Ok(false)
  }
}

/// 重新与目标跳板机做仅限密钥交换的轻量握手，确认公钥指纹与 `expected_fingerprint` 一致后写入 `known_hosts`。
pub async fn probe_and_trust_host_key(
  host: &str,
  port: u16,
  expected_fingerprint: &str,
  known_hosts: &Path,
) -> Result<(), TunnelError> {
  let captured: Arc<std::sync::Mutex<Option<Result<PublicKey, TunnelError>>>> =
    Arc::new(std::sync::Mutex::new(None));
  let handler = CaptureHostKeyHandler { captured: Arc::clone(&captured) };
  let ssh_config = Arc::new(client::Config::default());

  let connect_result =
    tokio::time::timeout(CONNECT_TIMEOUT, client::connect(ssh_config, (host, port), handler)).await;
  if connect_result.is_err() {
    return Err(TunnelError::Ssh {
      message: format!("{SSH_CONNECT_TIMEOUT}: {}", CONNECT_TIMEOUT.as_secs()),
    });
  }

  let captured_key = captured.lock().ok().and_then(|mut slot| slot.take());

  let key = match captured_key {
    Some(Ok(key)) => key,
    Some(Err(error)) => return Err(error),
    None => match connect_result {
      Ok(Err(error)) => return Err(error),
      _ => {
        return Err(TunnelError::Ssh {
          message: "server did not present an SSH host public key".to_string(),
        });
      }
    },
  };

  append_trusted_host_key(host, port, &key, expected_fingerprint, known_hosts)
}

const MAX_KNOWN_HOSTS_IMPORT_BYTES: u64 = 2 * 1024 * 1024;

/// 从用户选中的已有 `known_hosts` 文件中过滤出合法公钥行并去重追加到目标 `known_hosts`，返回新增条数。
pub fn import_known_hosts_file(source: &Path, dest: &Path) -> Result<usize, String> {
  let meta =
    std::fs::metadata(source).map_err(|error| format!("{SSH_KNOWN_HOSTS_UNREADABLE}: {error}"))?;
  if meta.len() > MAX_KNOWN_HOSTS_IMPORT_BYTES {
    return Err(format!("{SSH_KNOWN_HOSTS_UNREADABLE}: file exceeds 2 MB limit"));
  }
  let source_text = std::fs::read_to_string(source)
    .map_err(|error| format!("{SSH_KNOWN_HOSTS_UNREADABLE}: {error}"))?;

  let mut dest_text = match std::fs::read_to_string(dest) {
    Ok(existing) => existing,
    Err(error) if error.kind() == std::io::ErrorKind::NotFound => String::new(),
    Err(error) => return Err(format!("{SSH_KNOWN_HOSTS_UNREADABLE}: {error}")),
  };

  let mut existing_lines: std::collections::HashSet<String> =
    dest_text.lines().map(|line| line.trim().to_string()).filter(|line| !line.is_empty()).collect();

  let mut imported = 0usize;
  let mut to_append = Vec::new();
  for raw_line in source_text.lines() {
    let trimmed = raw_line.trim();
    if trimmed.is_empty() || trimmed.starts_with('#') || trimmed.starts_with('@') {
      continue;
    }
    let mut parts = trimmed.split_whitespace();
    let (Some(hosts), Some(key_type), Some(key_b64)) = (parts.next(), parts.next(), parts.next())
    else {
      continue;
    };
    let candidate_key = format!("{key_type} {key_b64}");
    if russh::keys::ssh_key::PublicKey::from_openssh(&candidate_key).is_err() {
      continue;
    }
    let normalized_line = format!("{hosts} {candidate_key}");
    if existing_lines.insert(normalized_line.clone()) {
      to_append.push(normalized_line);
      imported += 1;
    }
  }

  if imported > 0 {
    if !dest_text.is_empty() && !dest_text.ends_with('\n') {
      dest_text.push('\n');
    }
    for line in to_append {
      dest_text.push_str(&line);
      dest_text.push('\n');
    }
    write_known_hosts_atomically(dest, &dest_text)?;
  }
  Ok(imported)
}

/// 读私钥，把三种失败分开报。
///
/// 三种的下一步完全不同：**有口令而没填**要去填那一格；**口令不对**要改那一格；
/// **读不了**（不存在、没权限、格式不认）要去查文件。全报成「私钥读不了」的
/// 后果是最常见的一种——给密钥加了口令——看起来像文件坏了。
fn read_private_key(tunnel: &SshTunnelConfig) -> Result<russh::keys::PrivateKey, TunnelError> {
  let key_path = expand_home(&tunnel.private_key_path);
  // 空口令与「没有口令」要一样对待：用户把那一格留空就是没有口令。
  // 传一个空字符串进去，russh 会拿它当真口令去解密，于是一把本来没有口令的
  // 钥匙会解失败
  let passphrase = Some(tunnel.secret.as_str()).filter(|secret| !secret.is_empty());
  match load_secret_key(&key_path, passphrase) {
    Ok(key) => Ok(key),
    Err(russh::keys::Error::KeyIsEncrypted) => Err(TunnelError::PrivateKeyLocked),
    // russh 把解密失败归到 ssh-key 的 Crypto 上。这里只在**给了口令**时才
    // 当成口令错——没给口令走的是上面那一支
    Err(russh::keys::Error::SshKey(russh::keys::ssh_key::Error::Crypto))
      if passphrase.is_some() =>
    {
      Err(TunnelError::PrivateKeyPassphrase)
    }
    Err(error) => Err(TunnelError::PrivateKey { message: format!("{key_path}: {error}") }),
  }
}

/// 建一条隧道：连上跳板机、校验主机密钥、认证，然后在本地开一个端口转发。
pub async fn open(
  config: &ConnectionProfile,
  tunnel: &SshTunnelConfig,
  known_hosts: &Path,
) -> Result<ActiveTunnel, TunnelError> {
  // 私钥要在连之前读：钥匙不对就不必去打扰跳板机。口令登录没有这一步
  let key = match tunnel.auth {
    SshAuthMethod::PrivateKey => Some(read_private_key(tunnel)?),
    SshAuthMethod::Password => None,
  };

  let ssh_config = Arc::new(client::Config {
    inactivity_timeout: None,
    keepalive_interval: Some(Duration::from_secs(30)),
    ..Default::default()
  });
  let handler = HostKeyCheck {
    host: tunnel.host.clone(),
    port: tunnel.port,
    known_hosts: known_hosts.to_path_buf(),
  };

  let connecting = client::connect(ssh_config, (tunnel.host.as_str(), tunnel.port), handler);
  let mut session = match tokio::time::timeout(CONNECT_TIMEOUT, connecting).await {
    Err(_) => {
      return Err(TunnelError::Ssh {
        message: format!("{SSH_CONNECT_TIMEOUT}: {}", CONNECT_TIMEOUT.as_secs()),
      })
    }
    Ok(session) => session?,
  };

  let authenticated = match key {
    Some(key) => {
      // RSA 私钥必须协商出 SHA-2 的签名算法。给 `None` 会用 SHA-1 的 `ssh-rsa`，
      // 而 OpenSSH 8.8 起默认不再接受它——那时报出来的是一句「认证失败」，
      // 看上去像钥匙不对，实际是签名算法过时了
      let hash_alg = session.best_supported_rsa_hash().await?.flatten();
      session
        .authenticate_publickey(
          &tunnel.username,
          PrivateKeyWithHashAlg::new(Arc::new(key), hash_alg),
        )
        .await?
    }
    None => session.authenticate_password(&tunnel.username, &tunnel.secret).await?,
  };
  if !authenticated.success() {
    return Err(TunnelError::AuthRejected);
  }

  // 只绑 127.0.0.1，端口交给操作系统挑。端口范围不再是问题——
  // 见 `f6464ae`：上限是 65535，不是曾经写在四处的 32767
  let listener = TcpListener::bind(("127.0.0.1", 0)).await.map_err(|error| TunnelError::Ssh {
    message: format!("{SSH_LOCAL_PORT_UNAVAILABLE}: {error}"),
  })?;
  let local_port = listener
    .local_addr()
    .map_err(|error| TunnelError::Ssh {
      message: format!("{SSH_LOCAL_PORT_UNAVAILABLE}: {error}"),
    })?
    .port();

  let (target_host, target_port) = tunnel.target(config);
  let fingerprint = tunnel_fingerprint(config, tunnel);
  let session = Arc::new(session);
  let (shutdown, shutdown_signal) = tokio::sync::oneshot::channel();
  tokio::spawn(forward(listener, Arc::clone(&session), target_host, target_port, shutdown_signal));

  Ok(ActiveTunnel { local_port, fingerprint, session, _shutdown: shutdown })
}

/// 接一条本地连接就开一条 SSH 通道，然后双向拷贝。
///
/// `shutdown` 被 drop（即 `ActiveTunnel` 被丢掉）时这个循环退出，监听口随之
/// 关闭；本地端口从此拒连，而不是接受连接然后无声地什么也不做。
async fn forward(
  listener: TcpListener,
  session: Arc<Handle<HostKeyCheck>>,
  target_host: String,
  target_port: u16,
  mut shutdown: tokio::sync::oneshot::Receiver<()>,
) {
  loop {
    let incoming = tokio::select! {
      _ = &mut shutdown => return,
      incoming = listener.accept() => incoming,
    };

    let Ok((local, _)) = incoming else { return };
    let Ok(channel) = session
      .channel_open_direct_tcpip(target_host.clone(), target_port as u32, "127.0.0.1", 0)
      .await
    else {
      // 开不出通道通常意味着会话已经没了。让本次连接断掉，由 `is_alive`
      // 在下一次请求时决定重建——这里重试只会把同一个失败重复一遍
      continue;
    };

    tokio::spawn(pump(local, channel.into_stream()));
  }
}

async fn pump(mut local: TcpStream, mut remote: ChannelStream<client::Msg>) {
  // 任一方向结束就一起收尾。忽略错误是对的：对端正常关闭连接在这里
  // 表现为一个 io 错误，而它不是异常
  let _ = tokio::io::copy_bidirectional(&mut local, &mut remote).await;
}

/// 谁在用哪条隧道。
///
/// 按 profile id 复用：同一个连接反复测试、断开重连，不应该每次都新建一条
/// SSH 会话。放在 Tauri 的 state 里，随应用一起活。
#[derive(Default)]
pub struct TunnelRegistry {
  entries: Mutex<HashMap<String, ActiveTunnel>>,
}

impl TunnelRegistry {
  /// 保证这个 profile 有一条活着的隧道，返回本地端口。
  pub async fn ensure(
    &self,
    config: &ConnectionProfile,
    tunnel: &SshTunnelConfig,
    known_hosts: &Path,
  ) -> Result<u16, TunnelError> {
    let expected_fingerprint = tunnel_fingerprint(config, tunnel);
    let mut entries = self.entries.lock().await;

    // 草稿还没有 id（连接表单里「测试连接」是在保存之前点的），这时不能复用：
    // 所有草稿共用空字符串这一个键，第二个草稿会连上第一个草稿的跳板机，
    // 而界面上显示的是它自己填的那一台。宁可每次重建
    let stale = if config.id.is_empty() {
      entries.remove(&config.id)
    } else if let Some(existing) = entries.get(&config.id) {
      // 会话死了或配置参数变了的条目要先摘掉。留着它等于把用户接到一个已经空掉
      // 或指向旧主机的本地端口上
      if existing.is_alive() && existing.fingerprint == expected_fingerprint {
        return Ok(existing.local_port);
      }
      entries.remove(&config.id)
    } else {
      None
    };
    drop(entries);
    if let Some(old) = stale {
      old.disconnect().await;
    }

    let opened = open(config, tunnel, known_hosts).await?;
    let local_port = opened.local_port;
    let replaced = {
      let mut entries = self.entries.lock().await;
      entries.insert(config.id.clone(), opened)
    };
    if let Some(old) = replaced {
      old.disconnect().await;
    }
    Ok(local_port)
  }

  /// 这个 profile 现在用的是哪个本地端口。没有活着的隧道就是 `None`。
  ///
  /// 和 `ensure` 分开：执行查询那条路只该**查**，不该顺手建。隧道死了的话
  /// 连接池也早就死了，这时重建一条只会换来一个新端口，拼出的连接串照样
  /// 对不上池子的键——多一次握手，少一条能看懂的错误。
  pub async fn local_port(&self, profile_id: &str) -> Option<u16> {
    let entries = self.entries.lock().await;
    entries.get(profile_id).filter(|tunnel| tunnel.is_alive()).map(|tunnel| tunnel.local_port)
  }

  /// 拆掉这个 profile 的隧道。没有也算成功——断开一条不存在的连接不是错误
  pub async fn close(&self, profile_id: &str) {
    let removed = self.entries.lock().await.remove(profile_id);
    if let Some(tunnel) = removed {
      tunnel.disconnect().await;
    }
  }

  pub async fn close_all(&self) {
    let removed: Vec<ActiveTunnel> = self.entries.lock().await.drain().map(|(_, t)| t).collect();
    for tunnel in removed {
      tunnel.disconnect().await;
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;
  use russh::keys::ssh_key::PublicKey as SshPublicKey;
  use std::io::Write;

  /// 两把一次性的测试公钥，**不带注释字段**。
  ///
  /// 注释必须省掉：`PublicKey` 的相等里算上了注释，而真实的两侧都没有注释——
  /// known_hosts 那边 russh 只取 base64 部分（`parse_public_key_base64`），
  /// 服务器那边给过来的密钥本身也不带。带上注释的样本会让一把对得上的钥匙
  /// 被判成「密钥变了」。
  const KEY_A: &str =
    "ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIG7U2WGxQHvxmwP/IWqpPZnDq8zjABHZAkhbLaffslnw";
  const KEY_B: &str =
    "ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIKU4I52iBnVvN/UOo3M8Npm93+2cqzpf+UQ5ELFS8psD";

  fn public_key(openssh: &str) -> PublicKey {
    match SshPublicKey::from_openssh(openssh) {
      Ok(key) => key,
      Err(error) => panic!("测试用的公钥应当解析得出: {error}"),
    }
  }

  /// 造一把私钥写到临时文件里，返回路径。`passphrase` 为空就是不加密。
  ///
  /// 现造而不是在仓库里放一个密钥文件：那种文件会被密钥扫描器报，
  /// 而且一份固定的样本只能覆盖一种算法。
  fn private_key_file(passphrase: &str) -> PathBuf {
    use ssh_key::{getrandom::SysRng, rand_core::UnwrapErr};
    let mut rng = UnwrapErr(SysRng);
    let key = match ssh_key::PrivateKey::random(&mut rng, ssh_key::Algorithm::Ed25519) {
      Ok(key) => key,
      Err(error) => panic!("测试用的私钥应当造得出: {error}"),
    };
    let key = if passphrase.is_empty() {
      key
    } else {
      match key.encrypt(&mut rng, passphrase.as_bytes()) {
        Ok(encrypted) => encrypted,
        Err(error) => panic!("加密应当成功: {error}"),
      }
    };
    let pem = match key.to_openssh(ssh_key::LineEnding::LF) {
      Ok(pem) => pem,
      Err(error) => panic!("应当写得出 OpenSSH 格式: {error}"),
    };
    let path = std::env::temp_dir().join(format!("dataomni-key-{}", uuid::Uuid::new_v4()));
    if let Err(error) = std::fs::write(&path, pem.as_bytes()) {
      panic!("临时私钥应当写得进: {error}");
    }
    path
  }

  fn key_tunnel(path: &Path, secret: &str) -> SshTunnelConfig {
    SshTunnelConfig {
      host: "jump.example.com".to_string(),
      port: 22,
      username: "ops".to_string(),
      private_key_path: path.display().to_string(),
      auth: SshAuthMethod::PrivateKey,
      secret: secret.to_string(),
      secret_ref: None,
      remote_host: None,
      remote_port: None,
    }
  }

  /// 三种失败要分开报，因为用户的下一步完全不同。
  ///
  /// 全报成「私钥读不了」的后果是：最常见的一种——**给密钥加了口令**——
  /// 看起来像文件坏了，而用户会去查权限、换路径，唯独不会去填那一格。
  #[test]
  fn a_locked_key_a_wrong_passphrase_and_an_unreadable_file_are_three_different_things() {
    let locked = private_key_file("hunter2");

    match read_private_key(&key_tunnel(&locked, "")) {
      Err(TunnelError::PrivateKeyLocked) => {}
      other => panic!("有口令却没填，该报「要口令」: {other:?}"),
    }
    match read_private_key(&key_tunnel(&locked, "wrong")) {
      Err(TunnelError::PrivateKeyPassphrase) => {}
      other => panic!("口令不对，该单独报出来而不是说认证失败: {other:?}"),
    }
    if let Err(error) = read_private_key(&key_tunnel(&locked, "hunter2")) {
      panic!("口令对了就该读得出: {error:?}");
    }

    let missing = locked.with_extension("gone");
    match read_private_key(&key_tunnel(&missing, "")) {
      Err(TunnelError::PrivateKey { message }) => {
        assert!(message.contains(&missing.display().to_string()), "要带上路径: {message}");
      }
      other => panic!("文件不在该报读不了，并且带上路径: {other:?}"),
    }

    let _ = std::fs::remove_file(&locked);
  }

  /// 没有口令的私钥照样要能用——这是第一个增量唯一支持的情形，不能回退。
  ///
  /// 顺带钉住「那一格留空」与「那一格填了但这把钥匙没加密」都放行：
  /// 把空串当成真口令传下去，会让一把好钥匙解不开。
  #[test]
  fn a_key_without_a_passphrase_still_opens_whether_or_not_one_is_typed() {
    let plain = private_key_file("");

    if let Err(error) = read_private_key(&key_tunnel(&plain, "")) {
      panic!("无口令私钥应当读得出: {error:?}");
    }
    if let Err(error) = read_private_key(&key_tunnel(&plain, "irrelevant")) {
      panic!("多填的口令不该把一把没加密的钥匙判成坏的: {error:?}");
    }

    let _ = std::fs::remove_file(&plain);
  }

  /// 写一份临时 known_hosts。`entries` 是整行，和真文件里长得一样
  fn known_hosts_file(entries: &[&str]) -> PathBuf {
    let path = std::env::temp_dir().join(format!("dataomni-known-hosts-{}", uuid::Uuid::new_v4()));
    let mut file = match std::fs::File::create(&path) {
      Ok(file) => file,
      Err(error) => panic!("临时文件应当建得出: {error}"),
    };
    for entry in entries {
      if let Err(error) = writeln!(file, "{entry}") {
        panic!("临时文件应当写得进: {error}");
      }
    }
    path
  }

  /// `~` 要像命令行 ssh 那样展开。
  ///
  /// 这一条是被界面上的占位符逼出来的：那里写着 `~/.ssh/id_rsa`，照着填
  /// 得到的是「文件不存在」。
  #[test]
  fn a_leading_tilde_expands_to_the_home_directory() {
    let Some(home) = std::env::home_dir() else {
      // 拿不到 home 时展开无从谈起，这条用例也就没有意义
      return;
    };
    let home = home.display().to_string();

    assert_eq!(expand_home("~/.ssh/id_rsa"), format!("{home}/.ssh/id_rsa"));
    assert_eq!(expand_home("~"), home);
    // Windows 用户手打的是反斜杠（清单 5.4）
    assert_eq!(expand_home("~\\.ssh\\id_rsa"), format!("{home}\\.ssh\\id_rsa"));

    // 绝对路径与相对路径原样通过
    assert_eq!(expand_home("/Users/someone/.ssh/id_rsa"), "/Users/someone/.ssh/id_rsa");
    assert_eq!(expand_home("keys/id_rsa"), "keys/id_rsa");

    // `~other` 是别人的主目录，要查 passwd 才知道在哪。猜一个路径可能读到
    // 完全不相干的文件，不如原样交给文件系统去报「不存在」
    assert_eq!(expand_home("~deploy/.ssh/id_rsa"), "~deploy/.ssh/id_rsa");

    // `~` 不在开头就不是主目录的意思
    assert_eq!(expand_home("./~/id_rsa"), "./~/id_rsa");
  }

  /// 有记录且匹配——唯一一种可以继续的情形。
  #[test]
  fn a_recorded_and_matching_host_key_is_accepted() {
    let known_hosts = known_hosts_file(&[&format!("jump.example.com {KEY_A}")]);

    assert_eq!(verify_host_key("jump.example.com", 22, &public_key(KEY_A), &known_hosts), Ok(()));

    let _ = std::fs::remove_file(&known_hosts);
  }

  /// OpenSSH 写 known_hosts 时主机名一律转小写（`ssh-keyscan GitHub.COM` 写出 `github.com`），
  /// 比对时也先转小写。照原样比的话，主机一格填了大写字母就永远是「没见过」，
  /// 而按提示用 ssh-keyscan 补记录，补进去的还是小写——走不出去。
  #[test]
  fn host_names_match_known_hosts_case_insensitively() {
    let known_hosts = known_hosts_file(&[&format!("jump.example.com {KEY_A}")]);

    assert_eq!(verify_host_key("Jump.Example.COM", 22, &public_key(KEY_A), &known_hosts), Ok(()));

    let _ = std::fs::remove_file(&known_hosts);
  }

  /// 有同算法的记录但密钥变了——这是安全事件，必须拒绝并报出行号。
  ///
  /// 行号是为了让用户能自己去看那一行：主机重装过系统和真有中间人，
  /// 从这里是分不出来的，得由人去核。
  #[test]
  fn a_changed_host_key_is_refused_and_reports_the_recorded_fingerprint() {
    let known_hosts = known_hosts_file(&[
      "# 这是注释，不算一行记录",
      &format!("other.example.com {KEY_A}"),
      &format!("jump.example.com {KEY_A}"),
    ]);

    // 服务器给的是 B，记录的是 A
    match verify_host_key("jump.example.com", 22, &public_key(KEY_B), &known_hosts) {
      Err(TunnelError::HostKeyChanged { recorded, fingerprint }) => {
        // 报的是记着的指纹，而不是 known_hosts 的行号——russh 的行号在有
        // `#` 注释行时会少算，这份样本第一行就是注释，正好踩中
        let expected = public_key(KEY_A).fingerprint(HashAlg::Sha256).to_string();
        assert_eq!(recorded, vec![expected]);
        assert!(fingerprint.starts_with("SHA256:"), "指纹要能和 ssh 打印的对上: {fingerprint}");
      }
      other => panic!("主机密钥变了必须拒绝，而不是 {other:?}"),
    }

    let _ = std::fs::remove_file(&known_hosts);
  }

  /// 没有记录——拒绝，但报的是「待确认的首连」，不是「可能有中间人」。
  ///
  /// 这两件事必须分开：混成一句话，用户要么把首连当成攻击，要么把攻击
  /// 当成首连点掉。
  #[test]
  fn an_unknown_host_is_refused_separately_from_a_changed_one() {
    let known_hosts = known_hosts_file(&[&format!("other.example.com {KEY_A}")]);

    match verify_host_key("jump.example.com", 22, &public_key(KEY_A), &known_hosts) {
      Err(TunnelError::HostKeyUnknown { fingerprint }) => {
        assert!(fingerprint.starts_with("SHA256:"), "{fingerprint}");
      }
      other => panic!("没有记录的主机应当报 HostKeyUnknown，而不是 {other:?}"),
    }

    // known_hosts 根本不存在时也是「没有记录」，不是一个读文件的错误：
    // 全新的机器上这个文件就是不存在的
    let missing = std::env::temp_dir().join("dataomni-known-hosts-does-not-exist");
    let _ = std::fs::remove_file(&missing);
    match verify_host_key("jump.example.com", 22, &public_key(KEY_A), &missing) {
      Err(TunnelError::HostKeyUnknown { .. }) => {}
      other => panic!("known_hosts 不存在时应当报 HostKeyUnknown，而不是 {other:?}"),
    }

    let _ = std::fs::remove_file(&known_hosts);
  }

  /// 非默认端口在 known_hosts 里写成 `[host]:port`。
  ///
  /// 写错这一条的表现是：22 端口的记录会被用来给 2222 端口放行，
  /// 也就是校验在跳板机换端口之后静默失效。
  #[test]
  fn a_non_default_port_needs_its_own_bracketed_entry() {
    let known_hosts = known_hosts_file(&[&format!("[jump.example.com]:2222 {KEY_A}")]);

    assert_eq!(verify_host_key("jump.example.com", 2222, &public_key(KEY_A), &known_hosts), Ok(()));

    // 同一把钥匙、同一台主机，但端口是 22：记录对不上，必须当成没有记录
    match verify_host_key("jump.example.com", 22, &public_key(KEY_A), &known_hosts) {
      Err(TunnelError::HostKeyUnknown { .. }) => {}
      other => panic!("22 端口没有记录，不该被 2222 的记录放行: {other:?}"),
    }

    let _ = std::fs::remove_file(&known_hosts);
  }

  #[test]
  fn tunnel_fingerprint_tracks_jump_host_and_target_changes_without_secret() {
    let mut profile = serde_json::from_value::<ConnectionProfile>(serde_json::json!({
      "id": "p1",
      "name": "claw",
      "db_type": "mysql",
      "host": "127.0.0.1",
      "port": 33306,
      "database": "app",
      "username": "dev",
      "password": "",
      "ssl": false,
      "options": {},
      "tags": []
    }))
    .expect("profile");
    let mut tunnel = SshTunnelConfig {
      host: "jump-a.internal".to_string(),
      port: 22,
      username: "ops".to_string(),
      auth: SshAuthMethod::Password,
      private_key_path: String::new(),
      secret: "top-secret-password".to_string(),
      secret_ref: None,
      remote_host: None,
      remote_port: None,
    };

    let fp_a = tunnel_fingerprint(&profile, &tunnel);
    assert!(!fp_a.contains("top-secret-password"));

    tunnel.host = "jump-b.internal".to_string();
    let fp_b = tunnel_fingerprint(&profile, &tunnel);
    assert_ne!(fp_a, fp_b);

    profile.port = 33307;
    let fp_c = tunnel_fingerprint(&profile, &tunnel);
    assert_ne!(fp_b, fp_c);
  }

  #[test]
  fn mas_known_hosts_routes_to_app_config_dir_while_standalone_uses_home_ssh() {
    let config_dir = Path::new("/Users/alice/Library/Containers/com.dataomni.app/Data/config");
    assert_eq!(known_hosts_path_for(true, Some(config_dir)), Some(config_dir.join("known_hosts")));
    if let Some(home) = std::env::home_dir() {
      assert_eq!(
        known_hosts_path_for(false, Some(config_dir)),
        Some(home.join(".ssh").join("known_hosts"))
      );
    }
  }

  #[test]
  fn append_trusted_host_key_verifies_fingerprint_refuses_mitm_and_passes_subsequent_verify() {
    let dir = std::env::temp_dir().join(format!("dataomni-kh-trust-{}", uuid::Uuid::new_v4()));
    let known_hosts = dir.join("known_hosts");
    let key_a = public_key(KEY_A);
    let key_b = public_key(KEY_B);
    let fp_a = key_a.fingerprint(HashAlg::Sha256).to_string();
    let fp_b = key_b.fingerprint(HashAlg::Sha256).to_string();

    // 1. 反向门禁：指纹不匹配时拒绝写入且不建文件
    let mismatch_err =
      append_trusted_host_key("jump.example.com", 2222, &key_a, &fp_b, &known_hosts)
        .expect_err("fingerprint mismatch must be refused");
    assert!(mismatch_err.to_string().starts_with(SSH_HOST_KEY_MISMATCH), "{mismatch_err}");
    assert!(!known_hosts.exists());

    // 2. 反向门禁：主机名带换行符拒绝写入防注入
    assert!(append_trusted_host_key("jump\nevil.com", 22, &key_a, &fp_a, &known_hosts).is_err());

    // 3. 正向验证：指纹一致时写入 `[host]:2222` 且二次握手校验通过
    append_trusted_host_key("Jump.Example.COM", 2222, &key_a, &fp_a, &known_hosts)
      .expect("matching fingerprint must persist");
    assert_eq!(verify_host_key("jump.example.com", 2222, &key_a, &known_hosts), Ok(()));

    // 4. 幂等：重复信任同一主机公钥不报错也不重复写行
    append_trusted_host_key("jump.example.com", 2222, &key_a, &fp_a, &known_hosts)
      .expect("idempotent trust");
    let content_before = std::fs::read_to_string(&known_hosts).expect("read");
    assert_eq!(content_before.lines().count(), 1);

    // 5. 反向门禁（MITM）：同主机换了新公钥 KEY_B，即使传入 fp_b 也绝不覆盖已有记录
    let changed_err =
      append_trusted_host_key("jump.example.com", 2222, &key_b, &fp_b, &known_hosts)
        .expect_err("conflicting host key must never be overwritten");
    assert!(matches!(changed_err, TunnelError::HostKeyChanged { .. }), "{changed_err:?}");
    assert_eq!(std::fs::read_to_string(&known_hosts).expect("read"), content_before);

    let _ = std::fs::remove_dir_all(&dir);
  }

  #[test]
  fn import_known_hosts_copies_only_valid_key_lines_and_deduplicates() {
    let dir = std::env::temp_dir().join(format!("dataomni-kh-import-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir_all(&dir).expect("dir");
    let source = dir.join("source_known_hosts");
    let dest = dir.join("dest_known_hosts");

    std::fs::write(
      &source,
      format!(
        "# comment line\n\njump1.example.com {KEY_A} user@host\nnot-a-valid-line\n[jump2.example.com]:2222 {KEY_B}\n@cert-authority *.example.com {KEY_A}\n"
      ),
    )
    .expect("seed source");

    let count = import_known_hosts_file(&source, &dest).expect("first import");
    assert_eq!(count, 2);
    assert_eq!(verify_host_key("jump1.example.com", 22, &public_key(KEY_A), &dest), Ok(()));
    assert_eq!(verify_host_key("jump2.example.com", 2222, &public_key(KEY_B), &dest), Ok(()));

    // 二次导入完全去重
    assert_eq!(import_known_hosts_file(&source, &dest).expect("second import"), 0);

    let _ = std::fs::remove_dir_all(&dir);
  }
}
