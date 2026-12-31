#!/usr/bin/env bash
# 构建 DataOmni Mac App Store（MAS）沙盒变体（关闭 oracle/odbc，启用 mas feature）。
#
#   scripts/build-mas.sh                     # 本机真 app-sandbox 试跑构建（自动选 Apple Development / Developer ID 签名）
#   scripts/build-mas.sh --open              # 构建后直接用 open 启动验机（避开 shell LD_LIBRARY_PATH）
#   scripts/build-mas.sh --no-ai             # 构建不带 AI feature 的纯沙盒变体
#   scripts/build-mas.sh --pkg               # 产出可提交 App Store Connect 的签名 .pkg（需证书与描述文件环境变量）
#
# --pkg 模式所需环境变量：
#   APPLE_DISTRIBUTION_IDENTITY   # 例如 "Apple Distribution: ... (TEAMID)"
#   APPLE_INSTALLER_IDENTITY      # 例如 "3rd Party Mac Developer Installer: ... (TEAMID)"
#   MAS_PROVISIONING_PROFILE      # Mac App Store Connect 描述文件 (.provisionprofile) 路径
#   MAS_PKG_OUTPUT                # 可选，输出 .pkg 路径（默认在 target/release/bundle/macos/ 下）
set -euo pipefail

root="$(cd "$(dirname "$0")/.." && pwd)"
build_pkg=0
open_after=0
with_ai=1

for argument in "$@"; do
  case "$argument" in
    --pkg) build_pkg=1 ;;
    --open) open_after=1 ;;
    --no-ai) with_ai=0 ;;
    -h|--help) sed -n '2,14p' "$0" | sed 's/^# \{0,1\}//'; exit 0 ;;
    *) echo "不认识的参数：${argument}（--help 看用法）" >&2; exit 2 ;;
  esac
done

[ "$(uname -s)" = Darwin ] || { echo "只用于 macOS" >&2; exit 1; }
cd "$root"

features="mas"
if [ "$with_ai" = 1 ]; then
  features="ai,mas"
fi

target_dir="$(cargo metadata --manifest-path src-tauri/Cargo.toml --format-version 1 --no-deps \
  | python3 -c 'import json, sys; print(json.load(sys.stdin)["target_directory"])')"
bundle="$target_dir/release/bundle/macos/DataOmni.app"

signing_identity=""
if [ "$build_pkg" = 1 ]; then
  : "${APPLE_DISTRIBUTION_IDENTITY:?--pkg 模式必须提供 APPLE_DISTRIBUTION_IDENTITY}"
  : "${APPLE_INSTALLER_IDENTITY:?--pkg 模式必须提供 APPLE_INSTALLER_IDENTITY}"
  : "${MAS_PROVISIONING_PROFILE:?--pkg 模式必须提供 MAS_PROVISIONING_PROFILE}"
  [ -f "$MAS_PROVISIONING_PROFILE" ] || { echo "找不到描述文件：$MAS_PROVISIONING_PROFILE" >&2; exit 1; }
  signing_identity="$APPLE_DISTRIBUTION_IDENTITY"
else
  if [ -n "${APPLE_SIGNING_IDENTITY:-}" ]; then
    signing_identity="$APPLE_SIGNING_IDENTITY"
  else
    signing_identity="$(security find-identity -v -p codesigning 2>/dev/null \
      | sed -n 's/.*"\(Developer ID Application: [^"]*\)".*/\1/p; s/.*"\(Apple Development: [^"]*\)".*/\1/p' \
      | head -n 1)"
  fi
  if [ -z "$signing_identity" ]; then
    echo "未找到本机签名证书（Developer ID Application 或 Apple Development），将回退 ad-hoc（-）签名；注意 ad-hoc 无法验 App Sandbox 钥匙串稳定性" >&2
    signing_identity="-"
  fi
fi

echo "MAS 构建特性：--no-default-features --features $features"
echo "签名身份：$signing_identity"

config_override="$(SIGNING_IDENTITY="$signing_identity" PROFILE_PATH="${MAS_PROVISIONING_PROFILE:-}" BUILD_PKG="$build_pkg" python3 - <<'PY'
import json, os

mac_cfg = {"signingIdentity": os.environ["SIGNING_IDENTITY"]}
if os.environ["BUILD_PKG"] == "1":
  mac_cfg["files"] = {
    "embedded.provisionprofile": os.environ["PROFILE_PATH"],
  }
print(json.dumps({"bundle": {"macOS": mac_cfg}}))
PY
)"

# 清空公证变量避免 Tauri 尝试对 MAS 沙盒包走 Developer ID 公证
env -u APPLE_API_ISSUER -u APPLE_API_KEY -u APPLE_API_KEY_PATH \
  APPLE_SIGNING_IDENTITY="$signing_identity" \
  bun tauri build \
    --bundles app \
    --config src-tauri/tauri.mas.conf.json \
    --config "$config_override" \
    -- \
    --no-default-features \
    --features "$features"

[ -d "$bundle" ] || { echo "没找到构建产物：$bundle" >&2; exit 1; }

# 核验 1：MAS 包体绝不能携带 Oracle Instant Client 闭源库
if [ -e "$bundle/Contents/Resources/instantclient" ]; then
  echo "MAS 包体意外包含 instantclient 目录：$bundle/Contents/Resources/instantclient" >&2
  exit 1
fi

# 核验 2：Info.plist 必须含 ITSAppUsesNonExemptEncryption = false
export_compliance="$(/usr/libexec/PlistBuddy -c 'Print :ITSAppUsesNonExemptEncryption' "$bundle/Contents/Info.plist" 2>/dev/null || true)"
if [ "$export_compliance" != "false" ]; then
  echo "Info.plist 缺少 ITSAppUsesNonExemptEncryption = false（当前：${export_compliance:-缺失}）" >&2
  exit 1
fi

# 核验 3：签名权限必须开启 app-sandbox 且绝不能携带 disable-library-validation
entitlements_xml="$(codesign -d --entitlements - --xml "$bundle" 2>/dev/null || true)"
if ! printf '%s' "$entitlements_xml" | grep -q 'com.apple.security.app-sandbox'; then
  echo "签名权限缺少 com.apple.security.app-sandbox" >&2
  exit 1
fi
if printf '%s' "$entitlements_xml" | grep -q 'com.apple.security.cs.disable-library-validation'; then
  echo "MAS 包体禁止包含 com.apple.security.cs.disable-library-validation" >&2
  exit 1
fi

# 核验 4：MAS 二进制绝不能链接 OSAKit（自更新器引入的 AppleScript 框架）或非系统动态库
linked_libs="$(otool -L "$bundle/Contents/MacOS/dataomni" 2>/dev/null || true)"
if printf '%s' "$linked_libs" | grep -Eq 'OSAKit|libclntsh|libodbc|/opt/homebrew|/usr/local/lib'; then
  echo "MAS 二进制意外链接了禁止的动态库：" >&2
  printf '%s\n' "$linked_libs" >&2
  exit 1
fi

codesign --verify --deep --strict --verbose=2 "$bundle"
echo "MAS 沙盒 .app 核验通过：$bundle"

if [ "$build_pkg" = 1 ]; then
  [ -f "$bundle/Contents/embedded.provisionprofile" ] || {
    echo "缺少 Contents/embedded.provisionprofile" >&2
    exit 1
  }
  version="$(/usr/libexec/PlistBuddy -c 'Print :CFBundleShortVersionString' "$bundle/Contents/Info.plist")"
  pkg_out="${MAS_PKG_OUTPUT:-$target_dir/release/bundle/macos/DataOmni_${version}_mas.pkg}"
  rm -f "$pkg_out"
  productbuild \
    --component "$bundle" /Applications \
    --sign "$APPLE_INSTALLER_IDENTITY" \
    "$pkg_out"
  pkgutil --check-signature "$pkg_out"
  echo "MAS 提交包已生成：$pkg_out"
elif [ "$open_after" = 1 ]; then
  open "$bundle"
fi
