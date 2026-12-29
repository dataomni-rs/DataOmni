fn main() {
  // 仅当本 crate 作为主包构建时注入开源发行版 Linux RPATH 与 Tauri 上下文资源；
  // 当外部壳工程（如 dataomni-enterprise）以 library 依赖引入 `dataomni_lib` 时跳过，
  // 避免 macOS 链接期出现 `duplicate symbol '__EMBED_INFO_PLIST'` 或双份资源嵌入。
  if std::env::var_os("CARGO_PRIMARY_PACKAGE").is_none() {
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
  tauri_build::build()
}
