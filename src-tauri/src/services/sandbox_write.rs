//! Mac App Store 沙盒单文件保存目标的安全写盘辅助（`rfcs/mac-app-store.md` §3.3，E5 实测排雷）。
//!
//! macOS App Sandbox 下经 `NSSavePanel` 仅授权目标文件本身时，在同目录创建 `<target>.part`
//! 会命中 `EPERM`（`ErrorKind::PermissionDenied`），而容器 `std::env::temp_dir()` 可写、
//! 对已授权目标文件直接写入同样可行。
//!
//! 约束：
//! - 非 MAS 构建行为 100% 不变（同目录 `.part` + `rename`）；
//! - 中小型写盘在 MAS 下先落容器临时文件再写回目标，写入前失败绝不破坏旧文件；
//! - 流式大文件导出在 MAS 下优先同目录 `.part` + `rename`，仅遇 `PermissionDenied` 时平滑回落直写目标，
//!   并在中途取消或失败时清掉新建的未完成文件。

use std::fs::File;
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};

/// 在容器临时目录下生成唯一暂存文件路径。
pub fn staged_temp_file_path(prefix: &str, ext: &str) -> PathBuf {
  std::env::temp_dir().join(format!("dataomni-{prefix}-{}.{ext}", uuid::Uuid::new_v4()))
}

/// 将容器暂存文件落到最终用户目标：优先原子 `rename`，若因跨卷或单文件沙盒权限被拒
/// （`PermissionDenied` / `CrossesDevices`），则通过已授权的目标文件句柄流式覆写并刷盘，最后删除暂存文件。
pub fn finalize_staged_file(staged: &Path, target: &Path) -> io::Result<()> {
  match std::fs::rename(staged, target) {
    Ok(()) => Ok(()),
    Err(rename_err)
      if matches!(rename_err.kind(), ErrorKind::PermissionDenied | ErrorKind::CrossesDevices)
        || rename_err.raw_os_error() == Some(18) =>
    {
      let copy_result = (|| -> io::Result<()> {
        let mut reader = File::open(staged)?;
        let mut writer = File::create(target)?;
        io::copy(&mut reader, &mut writer)?;
        writer.sync_data()?;
        Ok(())
      })();
      let _ = std::fs::remove_file(staged);
      copy_result
    }
    Err(rename_err) => {
      let _ = std::fs::remove_file(staged);
      Err(rename_err)
    }
  }
}

/// 原子写出内存字节：非 MAS 保持原样走同目录 `.part` + `rename`；MAS 下走容器临时文件暂存再覆写。
pub fn write_bytes_with_policy(
  target: &Path,
  part_path: &Path,
  bytes: &[u8],
  use_container_staging: bool,
) -> Result<(), String> {
  if use_container_staging {
    let staged = staged_temp_file_path("write", "part");
    std::fs::write(&staged, bytes).map_err(|error| format!("{}: {error}", staged.display()))?;
    finalize_staged_file(&staged, target)
      .map_err(|error| format!("{}: {error}", target.display()))?;
    return Ok(());
  }
  std::fs::write(part_path, bytes).map_err(|error| format!("{}: {error}", part_path.display()))?;
  std::fs::rename(part_path, target).map_err(|error| {
    let _ = std::fs::remove_file(part_path);
    format!("{}: {error}", target.display())
  })?;
  Ok(())
}

/// 流式大文件导出的输出目标与清理守卫（供 `export_writer.rs` 与 `mongodb.rs` 共用）。
pub struct StreamingExportTarget {
  target_path: PathBuf,
  part_path: Option<PathBuf>,
  existed_before: bool,
  armed: bool,
}

impl StreamingExportTarget {
  /// 打开流式写入目标。优先尝试创建同目录 `part_path`（确保原子改名）；
  /// 仅当 `allow_direct_fallback` 为 `true`（MAS 构建）且创建 `.part` 命中 `PermissionDenied` 时，
  /// 平滑回落为直接打开已获单文件授权的 `target_path`。
  pub fn open(
    target_path: &Path,
    part_path: PathBuf,
    allow_direct_fallback: bool,
  ) -> Result<(File, Self), (PathBuf, io::Error)> {
    match File::create(&part_path) {
      Ok(file) => Ok((
        file,
        Self {
          target_path: target_path.to_path_buf(),
          part_path: Some(part_path),
          existed_before: false,
          armed: true,
        },
      )),
      Err(err) if allow_direct_fallback && err.kind() == ErrorKind::PermissionDenied => {
        let existed_before = target_path.exists();
        match File::create(target_path) {
          Ok(file) => Ok((
            file,
            Self {
              target_path: target_path.to_path_buf(),
              part_path: None,
              existed_before,
              armed: true,
            },
          )),
          Err(direct_err) => Err((target_path.to_path_buf(), direct_err)),
        }
      }
      Err(err) => Err((part_path, err)),
    }
  }

  /// 所有数据写入并刷盘后收尾提交：若走了 `.part` 则执行原子改名，直写模式则直接解除清理守卫。
  pub fn commit(mut self) -> io::Result<()> {
    if let Some(part) = &self.part_path {
      std::fs::rename(part, &self.target_path)?;
    }
    self.armed = false;
    Ok(())
  }
}

impl Drop for StreamingExportTarget {
  fn drop(&mut self) {
    if !self.armed {
      return;
    }
    if let Some(part) = &self.part_path {
      let _ = std::fs::remove_file(part);
    } else if !self.existed_before {
      let _ = std::fs::remove_file(&self.target_path);
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;
  use std::io::Write;

  #[test]
  fn container_staging_preserves_existing_target_when_staged_source_fails() {
    let dir = std::env::temp_dir().join(format!("dataomni-sw-fail-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir_all(&dir).expect("dir");
    let target = dir.join("existing.json");
    std::fs::write(&target, b"original-data").expect("seed");

    let missing_staged = dir.join("never-created.part");
    assert!(finalize_staged_file(&missing_staged, &target).is_err());
    assert_eq!(std::fs::read(&target).expect("read"), b"original-data");

    let _ = std::fs::remove_dir_all(&dir);
  }

  #[cfg(unix)]
  #[test]
  fn streaming_and_staged_writes_fall_back_cleanly_when_parent_dir_forbids_sibling_part() {
    use std::os::unix::fs::PermissionsExt;

    let dir = std::env::temp_dir().join(format!("dataomni-sw-rodir-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir_all(&dir).expect("dir");
    let target = dir.join("out.csv");
    std::fs::write(&target, b"old").expect("seed target");

    // 模拟 macOS App Sandbox 单文件 save() 授权：目标文件可写，但父目录拒绝新建旁侧 `.part`
    std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o555)).expect("ro dir");

    // 1. 反向验证：关闭回落（非 MAS）时尝试在只读目录建 .part 必然报 PermissionDenied
    let part = dir.join("out.csv.part");
    let non_mas_err = StreamingExportTarget::open(&target, part.clone(), false)
      .err()
      .expect("without fallback, sibling .part in read-only parent must fail");
    assert_eq!(non_mas_err.1.kind(), ErrorKind::PermissionDenied);

    // 2. 开启回落（MAS）：平滑直写 target 并完整落盘
    let (mut file, guard) =
      StreamingExportTarget::open(&target, part.clone(), true).expect("MAS direct fallback");
    file.write_all(b"id,name\n1,alice\n").expect("write");
    drop(file);
    guard.commit().expect("commit");
    assert_eq!(std::fs::read_to_string(&target).expect("read"), "id,name\n1,alice\n");

    // 3. 容器暂存写盘：staging 在 temp_dir 写出，再覆写只读目录内已存在的 target
    write_bytes_with_policy(&target, &part, b"staged-ok", true).expect("container staged write");
    assert_eq!(std::fs::read_to_string(&target).expect("read"), "staged-ok");

    // 恢复权限后清理
    std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o755)).expect("rw dir");
    let _ = std::fs::remove_dir_all(&dir);
  }

  #[test]
  fn streaming_export_guard_cleans_up_part_file_on_cancel_drop() {
    let dir = std::env::temp_dir().join(format!("dataomni-sw-cancel-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir_all(&dir).expect("dir");
    let target = dir.join("report.csv");
    let part = dir.join("report.csv.part");

    {
      let (mut file, _guard) =
        StreamingExportTarget::open(&target, part.clone(), true).expect("open");
      file.write_all(b"partial").expect("write");
      // 模拟取消：不调 commit 直接 drop
    }
    assert!(!part.exists(), "cancelled export must remove .part");
    assert!(!target.exists(), "cancelled export must not create target");

    let _ = std::fs::remove_dir_all(&dir);
  }
}
