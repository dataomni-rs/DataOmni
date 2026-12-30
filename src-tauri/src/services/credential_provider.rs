//! 进程级外部动态凭据提供方接缝（`ENT-16`）。
//!
//! 开源个人版无需调用 [`register_credential_provider`]，未注册时零额外分支与零开销；
//! 独立商业壳工程（如 `dataomni-enterprise`）可在进程启动最早期注册一次，用于对接
//! HashiCorp Vault、AWS RDS IAM、阿里云 RAM、Azure Entra ID、GCP IAM 等短效动态凭据，
//! 使动态口令与临时用户名仅驻留内存、绝不落盘或写入系统钥匙串。

use crate::models::ConnectionProfile;
use std::fmt;
use std::sync::{Arc, OnceLock};

/// 外部动态凭据提供方返回的短期凭据。
#[derive(Clone, PartialEq, Eq)]
pub struct ResolvedCredential {
  /// 动态覆写的用户名（例如 HashiCorp Vault 动态数据库角色签发的临时用户名）；
  /// `None` 表示保留 `ConnectionProfile.username`。
  pub username: Option<String>,
  /// 实际用于数据库认证的短期口令或云 IAM / OAuth 令牌（仅驻留内存）。
  pub password: String,
  /// 可选的 Unix 秒级过期时间戳，供上层缓存与静默续期判断。
  pub expires_at_unix_secs: Option<i64>,
}

impl fmt::Debug for ResolvedCredential {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    f.debug_struct("ResolvedCredential")
      .field("username", &self.username)
      .field("password", &"[REDACTED]")
      .field("expires_at_unix_secs", &self.expires_at_unix_secs)
      .finish()
  }
}

/// 进程级外部动态凭据提供方接口。
///
/// 返回语义：
/// - `Ok(None)`：该连接未启用动态凭据，继续走开源版既有钥匙串 / 会话口令流程；
/// - `Ok(Some(cred))`：直接注入本次连接的临时凭据，跳过钥匙串口令与会话口令检查；
/// - `Err(msg)`：动态签发/续期失败，立即中止并返回错误（fail-fast，绝不静默回退明文或空口令）。
pub trait CredentialProvider: Send + Sync + 'static {
  fn resolve(&self, profile: &ConnectionProfile) -> Result<Option<ResolvedCredential>, String>;

  /// 可选的稳定池键身份标签（例如 `vault:database/creds/readonly` 或 `aws-rds-iam:analyst`）。
  ///
  /// 仅当该连接由本提供方接管时返回 `Some`：
  /// 1. `resolve_connection_string` 查池键时不必触发远端续期/重签；
  /// 2. 同一主机上不同动态角色（如 `readonly` 与 `readwrite`）不会撞池；
  /// 3. 凭据续期或动态用户名轮换前后，`test_connection` 与 `database_commands` 算出的池键完全一致。
  ///
  /// 默认返回 `None`（完全沿用既有 `connection_string_via` 行为）。
  fn pool_identity(&self, _profile: &ConnectionProfile) -> Option<String> {
    None
  }
}

static CREDENTIAL_PROVIDER: OnceLock<Arc<dyn CredentialProvider>> = OnceLock::new();

/// 在进程启动最早期注册外部动态凭据提供方。仅首次调用生效，重复调用返回 `Err` 且不覆写既有提供方。
pub fn register_credential_provider(
  provider: Arc<dyn CredentialProvider>,
) -> Result<(), Arc<dyn CredentialProvider>> {
  CREDENTIAL_PROVIDER.set(provider)
}

/// 读取当前进程注册的外部动态凭据提供方；开源版未注册时返回 `None`。
pub fn credential_provider() -> Option<&'static Arc<dyn CredentialProvider>> {
  CREDENTIAL_PROVIDER.get()
}

pub(crate) fn normalize_pool_identity(identity: Option<String>) -> Option<String> {
  identity.and_then(|value| {
    let trimmed = value.trim();
    if trimmed.is_empty() {
      None
    } else {
      Some(trimmed.to_string())
    }
  })
}

/// 查询当前已注册提供方为该连接给出的规范化稳定池键身份标签。
pub fn pool_identity_for(profile: &ConnectionProfile) -> Option<String> {
  credential_provider()
    .and_then(|provider| normalize_pool_identity(provider.pool_identity(profile)))
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn defaults_to_no_provider_and_redacts_password_in_debug() {
    assert!(credential_provider().is_none());

    let cred = ResolvedCredential {
      username: Some("v-token-ro-1".to_string()),
      password: "super-secret-iam-token".to_string(),
      expires_at_unix_secs: Some(1_900_000_000),
    };
    let rendered = format!("{cred:?}");
    assert!(!rendered.contains("super-secret-iam-token"), "secret leaked in Debug: {rendered}");
    assert!(rendered.contains("[REDACTED]"));
    assert!(rendered.contains("v-token-ro-1"));
    assert!(rendered.contains("1900000000"));
  }

  #[test]
  fn normalize_pool_identity_trims_and_rejects_blank_values() {
    assert_eq!(normalize_pool_identity(None), None);
    assert_eq!(normalize_pool_identity(Some(String::new())), None);
    assert_eq!(normalize_pool_identity(Some("   \t\n ".to_string())), None);
    assert_eq!(
      normalize_pool_identity(Some("  vault:database/creds/readonly  ".to_string())),
      Some("vault:database/creds/readonly".to_string())
    );
  }
}
