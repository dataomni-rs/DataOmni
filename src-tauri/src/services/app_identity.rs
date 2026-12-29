//! 进程级应用身份与离线更新策略配置（`ENT-03`）。
//!
//! 开源个人版无需调用 [`init_app_identity`]，默认使用 [`COMMUNITY_IDENTITY`]；
//! 独立商业壳工程（如 `dataomni-enterprise`）可在进程单线程启动最早期调用一次
//! [`init_app_identity`] 覆写产品名、Bundle 标识符、系统钥匙串服务名、Linux 资源目录与公网更新开关。

use std::path::PathBuf;
use std::sync::OnceLock;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AppIdentity {
  pub product_name: &'static str,
  pub identifier: &'static str,
  pub credential_service: &'static str,
  pub linux_lib_dir: &'static str,
  pub allow_public_update_check: bool,
}

pub const COMMUNITY_IDENTITY: AppIdentity = AppIdentity {
  product_name: "DataOmni",
  identifier: "com.dataomni.app",
  credential_service: "DataOmni",
  linux_lib_dir: "DataOmni",
  allow_public_update_check: true,
};

static APP_IDENTITY: OnceLock<AppIdentity> = OnceLock::new();

impl AppIdentity {
  pub fn is_community(&self) -> bool {
    self.identifier == COMMUNITY_IDENTITY.identifier
  }

  /// 和 Tauri 的 `PathResolver::app_config_dir` 保持同一路径算法。
  pub fn config_dir(&self) -> Option<PathBuf> {
    dirs::config_dir().map(|dir| dir.join(self.identifier))
  }

  /// 和 Tauri 的 `PathResolver::app_log_dir` 保持同一路径算法。
  pub fn log_dir(&self) -> Option<PathBuf> {
    #[cfg(target_os = "macos")]
    let dir = dirs::home_dir().map(|home| home.join("Library").join("Logs").join(self.identifier));
    #[cfg(not(target_os = "macos"))]
    let dir = dirs::data_local_dir().map(|dir| dir.join(self.identifier).join("logs"));
    dir
  }
}

/// 在进程单线程启动最早期初始化应用身份。仅首次调用生效，重复调用返回 `Err` 且不覆写既有值。
pub fn init_app_identity(identity: AppIdentity) -> Result<(), AppIdentity> {
  APP_IDENTITY.set(identity)
}

/// 读取当前进程生效的应用身份；未显式初始化时返回 [`COMMUNITY_IDENTITY`]。
pub fn app_identity() -> &'static AppIdentity {
  APP_IDENTITY.get().unwrap_or(&COMMUNITY_IDENTITY)
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn defaults_to_community_identity_and_computes_isolated_enterprise_dirs() {
    assert_eq!(*app_identity(), COMMUNITY_IDENTITY);
    assert!(COMMUNITY_IDENTITY.is_community());

    let enterprise = AppIdentity {
      product_name: "DataOmni Enterprise",
      identifier: "com.dataomni.enterprise",
      credential_service: "DataOmni Enterprise",
      linux_lib_dir: "DataOmni Enterprise",
      allow_public_update_check: false,
    };
    assert!(!enterprise.is_community());

    if let (Some(comm_cfg), Some(ent_cfg)) =
      (COMMUNITY_IDENTITY.config_dir(), enterprise.config_dir())
    {
      assert_ne!(comm_cfg, ent_cfg);
      assert_eq!(comm_cfg.file_name().and_then(|s| s.to_str()), Some("com.dataomni.app"));
      assert_eq!(ent_cfg.file_name().and_then(|s| s.to_str()), Some("com.dataomni.enterprise"));
    }

    if let (Some(comm_log), Some(ent_log)) = (COMMUNITY_IDENTITY.log_dir(), enterprise.log_dir()) {
      assert_ne!(comm_log, ent_log);
      assert!(ent_log.to_string_lossy().contains("com.dataomni.enterprise"));
    }
  }
}
