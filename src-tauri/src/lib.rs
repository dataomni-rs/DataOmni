// Learn more about Tauri commands at https://tauri.app/develop/calling-rust/

// 模块导入
#[cfg(target_os = "macos")]
mod app_menu;
pub mod cli;
mod commands;
// 集成测试要按 DatabaseType 取目录查询，枚举得公开；
// 用字符串代替会丢掉穷尽匹配，新增方言时编译器不再提醒。
pub mod models;
pub mod services;

use commands::{connection_commands::ConnectionServiceState, *};

/// 装配 DataOmni 核心 Tauri Builder（插件、共享状态、启动钩子与全部核心命令）。
/// 外部壳工程可先调用本函数再通过 `.plugin(...)` 注册独立命名空间插件，随后交给 [`run_with_context`]。
pub fn configure_builder() -> tauri::Builder<tauri::Wry> {
  let builder = tauri::Builder::default();
  #[cfg(target_os = "macos")]
  let builder = builder
    .menu(app_menu::build)
    .on_menu_event(|app, event| app_menu::handle_event(app, event.id().as_ref()));
  let builder = builder
    // 第一个装：后面的插件与 setup 里打的日志才进得了文件。
    // 一个文件上限 2 MB、写满轮转、只留最近两份：日志是给报缺陷时贴的，不是审计
    .plugin(
      tauri_plugin_log::Builder::new()
        .targets([
          tauri_plugin_log::Target::new(tauri_plugin_log::TargetKind::Stdout),
          tauri_plugin_log::Target::new(tauri_plugin_log::TargetKind::LogDir {
            file_name: Some(commands::app_commands::LOG_FILE_NAME.to_string()),
          }),
        ])
        .level(log::LevelFilter::Info)
        .max_file_size(2 * 1024 * 1024)
        .rotation_strategy(tauri_plugin_log::RotationStrategy::KeepSome(2))
        .timezone_strategy(tauri_plugin_log::TimezoneStrategy::UseLocal)
        .build(),
    )
    // 记住窗口大小与位置；默认在退出时保存、启动时恢复
    .plugin(tauri_plugin_window_state::Builder::default().build())
    .plugin(tauri_plugin_dialog::init());
  // 应用内签名更新（只由后端窄命令按渠道受控调用，不在 capabilities 向前端暴露 `updater:*`；
  // Mac App Store 沙盒变体与关闭 `updater` 特性的离线/企业发行版物理不编入且不加载该插件）
  #[cfg(all(feature = "updater", not(feature = "mas")))]
  let builder = if services::app_identity::app_identity().allow_public_update_check {
    builder.plugin(tauri_plugin_updater::Builder::new().build())
  } else {
    builder
  };
  builder
    .manage(commands::app_commands::AppUpdateState::default())
    .manage(ConnectionServiceState::default())
    .manage(QueryCancellationState::default())
    .manage(ImportPauseState::default())
    .manage(services::QuerySessionState::default())
    .manage(services::TunnelRegistry::default())
    .manage(services::EngineRegistries::default())
    .manage(services::redis::RedisAnalysisState::default())
    .manage(services::local_analytics::LocalAnalyticsRegistry::default())
    .manage(commands::ai_commands::AiRequestRegistry::default())
    .setup(|app| {
      // 启动日志留着：窗口起不来时，这一行是唯一能说明进程到底跑没跑的证据
      log::info!(
        "{} {} 启动",
        services::app_identity::app_identity().product_name,
        app.package_info().version
      );
      // 安装包把 Instant Client 放在资源目录的 `instantclient` 下（见
      // `scripts/fetch-oracle-client.sh`）；只记下位置，第一次连 Oracle 时才加载
      use tauri::Manager;
      if let Ok(resources) = app.path().resource_dir() {
        services::oracle::set_client_dir(resources.join("instantclient"));
      }
      Ok(())
    })
    .invoke_handler(tauri::generate_handler![
      // 连接管理命令
      create_connection,
      update_connection,
      delete_connection,
      get_connections,
      get_connection_semantics,
      save_connection_semantics,
      diagnostics,
      agent_cli_info,
      read_agent_audit_log,
      compiled_drivers,
      install_channel,
      check_app_update,
      download_app_update,
      install_app_update,
      reveal_log_file,
      latest_release,
      open_release_page,
      open_project_link,
      export_connections,
      import_connections,
      import_connection_profiles,
      test_connection,
      sqlx_select,
      close_sqlx_pool,
      diagnose_connection,
      database_file_type,
      register_sandbox_bookmark,
      has_sandbox_bookmark,
      close_ssh_tunnel,
      trust_ssh_host_key,
      import_known_hosts,
      ensure_demo_database,
      sql_server_select,
      close_sql_server,
      oracle_select,
      close_oracle,
      dameng_select,
      close_dameng,
      duckdb_select,
      close_duckdb,
      clickhouse_select,
      close_clickhouse,
      mongodb_list_collections,
      mongodb_find,
      mongodb_count,
      mongodb_document,
      mongodb_replace_document,
      mongodb_insert_document,
      mongodb_delete_document,
      mongodb_collection_structure,
      mongodb_analyze_collection,
      mongodb_export_to_file,
      mongodb_import_file,
      mongodb_create_index,
      mongodb_drop_index,
      mongodb_modify_index,
      mongodb_update_many,
      mongodb_delete_many,
      mongodb_plan_command,
      mongodb_run_command,
      mongodb_aggregate,
      mongodb_create_collection,
      mongodb_explain,
      redis_list_keyspaces,
      redis_scan,
      redis_analyze_keyspace,
      redis_cancel_analysis,
      redis_read_value,
      redis_execute,
      redis_change_key,
      redis_change_element,
      redis_create_key,
      close_redis,
      neo4j_list_objects,
      neo4j_run,
      neo4j_query_type,
      close_neo4j,
      elasticsearch_list_objects,
      elasticsearch_run,
      close_elasticsearch,
      mongodb_drop_collection,
      close_mongodb,
      // 数据库操作命令
      execute_query,
      execute_write_batch,
      export_query_to_file,
      cancel_export,
      preview_csv_file,
      import_csv_file,
      cancel_import,
      set_import_paused,
      cancel_query,
      release_database_session,
      get_session_transaction,
      explain_query,
      get_schema_metadata_queries,
      get_object_catalog_queries,
      get_er_diagram_queries,
      get_completion_catalog_query,
      get_session_target_query,
      get_active_sessions_query,
      terminate_database_session,
      backup_database,
      // AI 设计（没编进 `ai` feature 时命令照样在，一律回答「这个构建没有 AI」）
      ai_available,
      ai_complete,
      ai_cancel,
      ai_save_key,
      ai_has_key,
      // 内置 DuckDB 统一结果集分析、列画像与本地文件探索（DA1–DA2）
      analytics_load_result,
      analytics_load_json_docs,
      analytics_open_file,
      analytics_attach_result,
      analytics_attach_file,
      analytics_profile,
      analytics_query,
      analytics_export_parquet,
      analytics_cancel,
      analytics_close,
      // 文件写入
      write_text_file,
      write_new_text_files,
      write_binary_file,
      read_text_file,
    ])
}

/// 使用调用方提供的 `tauri::Context` 运行已装配的 Builder，统一接管崩溃日志、TLS Provider 初始化与退出时 SSH 隧道清理。
pub fn run_with_context(builder: tauri::Builder<tauri::Wry>, context: tauri::Context<tauri::Wry>) {
  // 崩溃原因进日志文件。打包版没有控制台，默认的钩子印在标准错误上，谁也看不到。
  // 默认钩子照样调用：开发时终端里还是那一段
  let default_hook = std::panic::take_hook();
  std::panic::set_hook(Box::new(move |info| {
    log::error!("panic: {info}");
    default_hook(info);
  }));

  services::sqlx_pool::ensure_tls_provider();

  let app = match builder.build(context) {
    Ok(app) => app,
    Err(error) => {
      log::error!("error while building tauri application: {error}");
      std::process::exit(1);
    }
  };
  app.run(|app_handle, event| {
    if let tauri::RunEvent::Exit = event {
      use tauri::Manager;
      let tunnels = app_handle.state::<services::TunnelRegistry>();
      tauri::async_runtime::block_on(async {
        let _ = tokio::time::timeout(std::time::Duration::from_secs(3), tunnels.close_all()).await;
      });
    }
  });
}

pub fn run(context: tauri::Context<tauri::Wry>) {
  run_with_context(configure_builder(), context);
}

#[cfg(test)]
mod build_script_tests {
  #[cfg(not(feature = "library-only"))]
  #[test]
  fn tauri_build_script_ran_and_generated_acl_artifacts() {
    let target_triple = option_env!("TAURI_ENV_TARGET_TRIPLE");
    assert!(
      target_triple.is_some_and(|triple| !triple.is_empty()),
      "TAURI_ENV_TARGET_TRIPLE 未注入，说明 src-tauri/build.rs 跳过了 tauri_build"
    );

    let out_dir = std::path::Path::new(env!("OUT_DIR"));
    let acl_manifests = out_dir.join("acl-manifests.json");
    let capabilities = out_dir.join("capabilities.json");
    assert!(
      acl_manifests.is_file(),
      "缺少 {}，说明 tauri_build 未生成 ACL 清单",
      acl_manifests.display()
    );
    assert!(
      capabilities.is_file(),
      "缺少 {}，说明 tauri_build 未生成 capabilities",
      capabilities.display()
    );

    let capabilities_json: serde_json::Value = serde_json::from_str(
      &std::fs::read_to_string(&capabilities).expect("读取 capabilities.json"),
    )
    .expect("解析 capabilities.json");
    assert!(
      capabilities_json.get("default").is_some(),
      "capabilities.json 缺少 default 权限集：{capabilities_json}"
    );
  }

  #[cfg(feature = "library-only")]
  #[test]
  fn library_only_feature_skips_tauri_build_script() {
    assert!(
      option_env!("TAURI_ENV_TARGET_TRIPLE").is_none(),
      "开启 library-only 特征时 build.rs 应跳过 tauri_build"
    );
  }
}
