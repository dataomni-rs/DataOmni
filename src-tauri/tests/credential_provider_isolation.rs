//! 进程级独立集成测试（`ENT-16`）：在隔离进程中验证 `register_credential_provider`
//! 单次初始化、动态用户名/短期令牌注入、稳定池键在轮换期间保持一致且查池键零远端签发。

use dataomni_lib::models::{ConnectionEnvironment, ConnectionProfile, DatabaseType, TlsMode};
use dataomni_lib::services::credential_provider::{
  credential_provider, pool_identity_for, register_credential_provider, CredentialProvider,
  ResolvedCredential,
};
use dataomni_lib::services::ConnectionService;
use std::collections::HashMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

struct RotatingVaultProvider {
  resolve_calls: AtomicUsize,
}

impl CredentialProvider for RotatingVaultProvider {
  fn resolve(&self, profile: &ConnectionProfile) -> Result<Option<ResolvedCredential>, String> {
    if profile.options.get("authProvider").map(String::as_str) != Some("vault") {
      return Ok(None);
    }
    let role = profile.options.get("vaultRole").map(String::as_str).unwrap_or("readonly");
    let seq = self.resolve_calls.fetch_add(1, Ordering::SeqCst) + 1;
    Ok(Some(ResolvedCredential {
      username: Some(format!("v-token-{role}-{seq}")),
      password: format!("vault-ephemeral-secret-{seq}"),
      expires_at_unix_secs: Some(1_900_000_000 + seq as i64 * 300),
    }))
  }

  fn pool_identity(&self, profile: &ConnectionProfile) -> Option<String> {
    if profile.options.get("authProvider").map(String::as_str) != Some("vault") {
      return None;
    }
    let role = profile.options.get("vaultRole").map(String::as_str).unwrap_or("readonly");
    Some(format!("vault:{role}"))
  }
}

struct DummyProvider;

impl CredentialProvider for DummyProvider {
  fn resolve(&self, _profile: &ConnectionProfile) -> Result<Option<ResolvedCredential>, String> {
    Ok(None)
  }
}

fn pg_profile(
  id: &str,
  username: &str,
  password: &str,
  options: HashMap<String, String>,
) -> ConnectionProfile {
  ConnectionProfile {
    id: id.to_string(),
    name: format!("conn-{id}"),
    db_type: DatabaseType::PostgreSQL,
    host: "db.internal".to_string(),
    port: 5432,
    database: Some("analytics".to_string()),
    username: username.to_string(),
    password: password.to_string(),
    ssl: true,
    tls_mode: Some(TlsMode::Required),
    ca_certificate_path: None,
    client_certificate_path: None,
    client_key_path: None,
    save_password: true,
    options,
    tags: Vec::new(),
    environment: ConnectionEnvironment::Staging,
    agent_access: dataomni_lib::models::AgentAccess::Off,
    credential_ref: None,
    ssh_tunnel: None,
    created_at: String::new(),
    updated_at: String::new(),
  }
}

#[test]
fn process_wide_credential_provider_injects_dynamic_creds_with_stable_pool_key() {
  assert!(credential_provider().is_none());

  let provider = Arc::new(RotatingVaultProvider { resolve_calls: AtomicUsize::new(0) });
  assert!(
    register_credential_provider(Arc::clone(&provider) as Arc<dyn CredentialProvider>).is_ok(),
    "first register_credential_provider must succeed"
  );
  // 重复注册必须被拒并保留首个提供方
  assert!(register_credential_provider(Arc::new(DummyProvider)).is_err());
  assert!(credential_provider().is_some());

  let mut vault_ro_opts = HashMap::new();
  vault_ro_opts.insert("authProvider".to_string(), "vault".to_string());
  vault_ro_opts.insert("vaultRole".to_string(), "readonly".to_string());

  let mut vault_rw_opts = HashMap::new();
  vault_rw_opts.insert("authProvider".to_string(), "vault".to_string());
  vault_rw_opts.insert("vaultRole".to_string(), "readwrite".to_string());

  let vault_ro = pg_profile("vault-ro", "", "", vault_ro_opts);
  let vault_rw = pg_profile("vault-rw", "", "", vault_rw_opts);
  let static_pg = pg_profile("static-pg", "alice", "static-pass", HashMap::new());

  let tmp_dir =
    std::env::temp_dir().join(format!("dataomni-cred-provider-isolation-{}", uuid::Uuid::new_v4()));
  std::fs::create_dir_all(&tmp_dir).expect("create temp config dir");
  let entries = serde_json::to_string_pretty(&vec![&vault_ro, &vault_rw, &static_pg])
    .expect("serialize connections");
  std::fs::write(tmp_dir.join("connections.json"), entries).expect("write connections.json");

  let service = ConnectionService::open_read_only(&tmp_dir).expect("open_read_only");

  // 1) 普通密码连接返回 Ok(None) 时完全走开源原路
  let static_resolved = service
    .resolve_for_connection(service.get_connection("static-pg").expect("static-pg"))
    .expect("resolve static");
  assert_eq!(static_resolved.username, "alice");
  assert_eq!(static_resolved.password, "static-pass");
  assert_eq!(pool_identity_for(&static_pg), None);
  assert_eq!(provider.resolve_calls.load(Ordering::SeqCst), 0);

  // 2) Vault 动态凭据：首次与续期后动态用户名变化，但池键严格一致且不含口令
  let stored_ro = service.get_connection("vault-ro").expect("vault-ro");
  let first = service.resolve_for_connection(stored_ro).expect("first vault resolve");
  assert_eq!(first.username, "v-token-readonly-1");
  assert_eq!(first.password, "vault-ephemeral-secret-1");
  let first_key = first.pool_key_via(None, pool_identity_for(stored_ro).as_deref());
  assert_eq!(first_key, "postgres://vault%3Areadonly@db.internal:5432/analytics?sslmode=require");
  assert!(!first_key.contains("vault-ephemeral-secret-1"));

  let second = service.resolve_for_connection(stored_ro).expect("second vault resolve");
  assert_eq!(second.username, "v-token-readonly-2");
  assert_eq!(second.password, "vault-ephemeral-secret-2");
  let second_key = second.pool_key_via(None, pool_identity_for(stored_ro).as_deref());
  assert_eq!(first_key, second_key);
  assert_eq!(provider.resolve_calls.load(Ordering::SeqCst), 2);

  // 3) resolve_connection_string 复用稳定池键，零额外远端签发，且与 test_connection 逐字节一致
  let lookup_key =
    service.resolve_connection_string("vault-ro", None).expect("resolve_connection_string");
  assert_eq!(lookup_key, first_key);
  assert_eq!(
    provider.resolve_calls.load(Ordering::SeqCst),
    2,
    "pool lookup must not invoke CredentialProvider::resolve"
  );

  // 4) 同主机不同 Vault 角色（readonly vs readwrite）绝不撞池
  let rw_key =
    service.resolve_connection_string("vault-rw", None).expect("resolve_connection_string rw");
  assert_ne!(lookup_key, rw_key);
  assert_eq!(rw_key, "postgres://vault%3Areadwrite@db.internal:5432/analytics?sslmode=require");

  // 5) test_connection 产出的池键与 resolve_connection_string 完全一致
  let tested_key = service.test_connection(stored_ro).expect("test_connection");
  assert_eq!(tested_key, lookup_key);
  assert_eq!(provider.resolve_calls.load(Ordering::SeqCst), 3);

  let _ = std::fs::remove_dir_all(&tmp_dir);
}
