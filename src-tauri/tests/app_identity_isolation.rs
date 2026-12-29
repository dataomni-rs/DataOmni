//! 进程级独立集成测试（ENT-03）：在隔离进程中验证 `init_app_identity` 覆写为企业身份后，
//! 配置目录、日志目录、路径守卫与公网更新检查开关全链路生效，且不污染单元测试进程。

use dataomni_lib::cli;
use dataomni_lib::services::app_identity::{
  app_identity, init_app_identity, AppIdentity, COMMUNITY_IDENTITY,
};
use dataomni_lib::services::connection_service::app_config_dir;
use dataomni_lib::services::path_guard::{refuse_reserved_path, PATH_RESERVED};

const ENTERPRISE_IDENTITY: AppIdentity = AppIdentity {
  product_name: "DataOmni Enterprise",
  identifier: "com.dataomni.enterprise",
  credential_service: "DataOmni Enterprise",
  linux_lib_dir: "DataOmni Enterprise",
  allow_public_update_check: false,
};

#[test]
fn process_wide_enterprise_identity_isolates_dirs_and_path_guard() {
  assert_eq!(*app_identity(), COMMUNITY_IDENTITY);
  init_app_identity(ENTERPRISE_IDENTITY).expect("first init_app_identity must succeed");
  // 重复初始化必须被拒且保留首次身份
  assert!(init_app_identity(COMMUNITY_IDENTITY).is_err());
  assert_eq!(*app_identity(), ENTERPRISE_IDENTITY);
  assert!(!app_identity().allow_public_update_check);

  let cfg = app_config_dir().expect("config dir");
  assert_eq!(cfg.file_name().and_then(|s| s.to_str()), Some("com.dataomni.enterprise"));

  let logs = cli::app_log_dir().expect("log dir");
  assert!(
    logs.to_string_lossy().contains("com.dataomni.enterprise"),
    "expected enterprise log dir, got {}",
    logs.display()
  );

  // 路径守卫必须自动封堵企业配置目录（含 license.lic）与企业日志目录
  let lic_err =
    refuse_reserved_path(&cfg.join("license.lic")).expect_err("must block enterprise license.lic");
  assert!(lic_err.starts_with(PATH_RESERVED), "{lic_err}");

  let log_err =
    refuse_reserved_path(&logs.join("dataomni.log")).expect_err("must block enterprise logs");
  assert!(log_err.starts_with(PATH_RESERVED), "{log_err}");
}
