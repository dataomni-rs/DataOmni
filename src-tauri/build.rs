fn main() {
  // 仅当外部壳工程以 library 依赖显式开启 `library-only` 特征时跳过主包资源注入；
  // 不可使用 `CARGO_PRIMARY_PACKAGE`（Cargo 只向 rustc 注入该变量，从不向 build.rs 注入）。
  if std::env::var_os("CARGO_FEATURE_LIBRARY_ONLY").is_some() {
    return;
  }

  // Linux 上 Instant Client 的 libclntsh 按名字找它的依赖（libnnz.so 没有 SONAME，
  // 预先 dlopen 也配不上），走的是系统搜索路径。它的文件不能改（许可要求原样分发），
  // 所以在**我们的**可执行文件上写 DT_RPATH——不是 RUNPATH：RPATH 对间接加载的依赖
  // 也生效。deb 与 AppImage 都是 usr/bin 对 usr/lib/<产品名>，资源在后者下面。
  if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("linux")
    && std::env::var_os("CARGO_FEATURE_ORACLE").is_some()
  {
    println!(
      "cargo:rustc-link-arg-bins=-Wl,--disable-new-dtags,-rpath,$ORIGIN/../lib/DataOmni/instantclient"
    );
  }

  // Windows MSVC 启用纯静态 CRT（`.cargo/config.toml` 的 `+crt-static`）时，关闭
  // `tauri-build` 内置的 `static_vcruntime` 混联钩子（其会注入 `/NODEFAULTLIB:libucrt.lib
  // /DEFAULTLIB:ucrt.lib`，与纯静态 `/MT` 冲突）；未启用 `+crt-static` 时保持默认开启。
  let crt_static = std::env::var("CARGO_CFG_TARGET_FEATURE")
    .map(|features| features.split(',').any(|feature| feature == "crt-static"))
    .unwrap_or(false);
  let attributes = tauri_build::Attributes::new()
    .windows_attributes(tauri_build::WindowsAttributes::new().static_vc_runtime(!crt_static));
  if let Err(err) = tauri_build::try_build(attributes) {
    panic!("failed to run tauri-build: {err:#}");
  }
}
