#!/usr/bin/env python3
"""Verify a published stable GitHub Release and mirror it atomically to Cloudflare R2."""

from __future__ import annotations

import argparse
import hashlib
import json
import os
from pathlib import Path
import re
import subprocess
import sys
import urllib.parse

SEMVER_STABLE_RE = re.compile(r"^v?(\d+)\.(\d+)\.(\d+)$")
EXCLUDED_RELEASE_ASSETS = frozenset({"latest.json", "SHA256SUMS.txt"})
IMMUTABLE_CACHE_CONTROL = "public, max-age=31536000, immutable"
LATEST_JSON_CACHE_CONTROL = "public, max-age=300"


def parse_stable_semver(raw: str) -> tuple[int, int, int]:
  match = SEMVER_STABLE_RE.match(raw.strip())
  if not match:
    raise ValueError(f"Expected stable semantic version (e.g. 1.4.1 or v1.4.1), got: {raw}")
  return int(match.group(1)), int(match.group(2)), int(match.group(3))


def normalize_mirror_origin(raw: str) -> str:
  cleaned = raw.strip().rstrip("/")
  parsed = urllib.parse.urlsplit(cleaned)
  if parsed.scheme != "https" or not parsed.netloc or parsed.path or parsed.query or parsed.fragment:
    raise ValueError(f"Mirror origin must be a bare https://<host> origin: {raw}")
  if any(ch.isspace() for ch in cleaned):
    raise ValueError(f"Mirror origin must not contain whitespace: {raw}")
  return cleaned


def sha256_file(path: Path) -> str:
  digest = hashlib.sha256()
  with path.open("rb") as handle:
    while True:
      chunk = handle.read(65536)
      if not chunk:
        break
      digest.update(chunk)
  return digest.hexdigest()


def verify_and_format_sha256sums(
  assets_dir: Path,
  expected_digests: dict[str, str],
  expected_names: set[str] | None = None,
) -> str:
  files = sorted(
    (p for p in assets_dir.iterdir() if p.is_file() and p.name not in EXCLUDED_RELEASE_ASSETS),
    key=lambda p: p.name,
  )
  if not files:
    raise ValueError(f"No release assets found in {assets_dir}")

  present_names = {p.name for p in files}
  if expected_names is not None:
    required = {name for name in expected_names if name not in EXCLUDED_RELEASE_ASSETS}
    missing = sorted(required - present_names)
    if missing:
      raise ValueError(f"Missing expected release assets: {', '.join(missing)}")

  missing_digest_files = sorted(
    name for name in expected_digests if name not in EXCLUDED_RELEASE_ASSETS and name not in present_names
  )
  if missing_digest_files:
    raise ValueError(f"Missing expected digest assets: {', '.join(missing_digest_files)}")

  lines: list[str] = []
  for file_path in files:
    actual = sha256_file(file_path)
    expected_raw = expected_digests.get(file_path.name)
    if expected_raw is not None:
      expected = expected_raw.strip()
      if expected.startswith("sha256:"):
        expected = expected[len("sha256:") :]
      expected = expected.lower()
      if actual != expected:
        raise ValueError(
          f"SHA-256 mismatch for {file_path.name}: expected {expected}, got {actual}"
        )
    lines.append(f"{actual}  {file_path.name}")

  return "\n".join(lines) + "\n"


def should_update_root_latest(tag: str, latest_tag: str | None) -> bool:
  return latest_tag is not None and tag == latest_tag


def validate_mirror_manifest(
  manifest: dict[str, object],
  *,
  expected_version: str,
  expected_base_url: str,
  uploaded_files: set[str],
) -> None:
  if manifest.get("version") != expected_version:
    raise ValueError(
      f"Manifest version mismatch: expected {expected_version}, got {manifest.get('version')!r}"
    )
  platforms = manifest.get("platforms")
  if not isinstance(platforms, dict) or not platforms:
    raise ValueError("Manifest must contain a non-empty platforms map")

  prefix = expected_base_url.rstrip("/") + "/"
  for target, raw_entry in platforms.items():
    if not isinstance(raw_entry, dict):
      raise ValueError(f"Manifest platform {target!r} must be an object")
    url = raw_entry.get("url")
    sig = raw_entry.get("signature")
    if not isinstance(sig, str) or not sig.strip():
      raise ValueError(f"Manifest platform {target!r} missing signature")
    if not isinstance(url, str) or not url.startswith(prefix):
      raise ValueError(f"Manifest platform {target!r} URL {url!r} does not start with {prefix!r}")
    encoded_name = url[len(prefix) :]
    if "/" in encoded_name or not encoded_name:
      raise ValueError(f"Manifest platform {target!r} has nested or empty asset path: {url!r}")
    filename = urllib.parse.unquote(encoded_name)
    if filename not in uploaded_files:
      raise ValueError(
        f"Manifest platform {target!r} references {filename!r} which is not in uploaded assets"
      )


def select_prefixes_to_prune(
  existing_tags: list[str],
  *,
  keep: int,
  protected_tags: set[str],
) -> list[str]:
  if keep < 1:
    raise ValueError(f"keep must be >= 1, got {keep}")

  valid: list[tuple[tuple[int, int, int], str]] = []
  seen: set[str] = set()
  for raw in existing_tags:
    tag = raw.strip().strip("/")
    if not tag.startswith("v") or tag in seen:
      continue
    try:
      ver = parse_stable_semver(tag)
    except ValueError:
      continue
    seen.add(tag)
    valid.append((ver, tag))

  valid.sort(key=lambda item: item[0], reverse=True)
  kept = {tag for _, tag in valid[:keep]} | set(protected_tags)
  to_delete = [(ver, tag) for ver, tag in valid if tag not in kept]
  to_delete.sort(key=lambda item: item[0])
  return [tag for _, tag in to_delete]


def content_type_for_asset(filename: str) -> str:
  if filename.endswith((".txt", ".sig")):
    return "text/plain; charset=utf-8"
  if filename.endswith(".json"):
    return "application/json; charset=utf-8"
  if filename.endswith(".tar.gz"):
    return "application/gzip"
  return "application/octet-stream"


def run_checked(cmd: list[str], *, env: dict[str, str] | None = None) -> str:
  result = subprocess.run(cmd, env=env, text=True, capture_output=True)
  if result.returncode != 0:
    stderr = result.stderr.strip() or result.stdout.strip()
    raise RuntimeError(f"Command failed ({result.returncode}): {' '.join(cmd)}\n{stderr}")
  return result.stdout


def cmd_prepare(args: argparse.Namespace) -> int:
  major, minor, patch = parse_stable_semver(args.version)
  version = f"{major}.{minor}.{patch}"
  tag = f"v{version}"
  mirror_origin = normalize_mirror_origin(args.mirror_origin)
  mirror_base_url = f"{mirror_origin}/releases/{tag}"

  release_json = run_checked(
    [
      "gh",
      "release",
      "view",
      tag,
      "--repo",
      args.repo,
      "--json",
      "isDraft,isPrerelease,publishedAt,body,assets",
    ]
  )
  release = json.loads(release_json)
  if release.get("isDraft") or release.get("isPrerelease"):
    raise ValueError(f"{tag} is a draft or prerelease; mirror only syncs published stable releases")

  latest_tag: str | None = None
  latest_probe = subprocess.run(
    ["gh", "release", "view", "--repo", args.repo, "--json", "tagName", "-q", ".tagName"],
    text=True,
    capture_output=True,
  )
  if latest_probe.returncode == 0 and latest_probe.stdout.strip():
    latest_tag = latest_probe.stdout.strip()

  assets_meta = release.get("assets") or []
  expected_names: set[str] = set()
  expected_digests: dict[str, str] = {}
  for item in assets_meta:
    name = item.get("name")
    if not isinstance(name, str) or name in EXCLUDED_RELEASE_ASSETS:
      continue
    expected_names.add(name)
    digest = item.get("digest")
    if isinstance(digest, str) and digest.strip():
      expected_digests[name] = digest.strip()

  work_dir: Path = args.work_dir
  assets_dir = work_dir / "assets"
  assets_dir.mkdir(parents=True, exist_ok=True)

  run_checked(
    [
      "gh",
      "release",
      "download",
      tag,
      "--repo",
      args.repo,
      "--dir",
      str(assets_dir),
      "--clobber",
    ]
  )

  # 复用 GitHub Release 原有 latest.json 的 pub_date，保持双源清单字段完全一致
  pub_date = release.get("publishedAt") or ""
  gh_latest_path = assets_dir / "latest.json"
  if gh_latest_path.is_file():
    try:
      gh_latest = json.loads(gh_latest_path.read_text(encoding="utf-8"))
      if isinstance(gh_latest.get("pub_date"), str) and gh_latest["pub_date"].strip():
        pub_date = gh_latest["pub_date"].strip()
    except Exception:
      pass
    gh_latest_path.unlink()

  old_sums = assets_dir / "SHA256SUMS.txt"
  if old_sums.is_file():
    old_sums.unlink()

  sums_text = verify_and_format_sha256sums(
    assets_dir,
    expected_digests,
    expected_names=expected_names,
  )
  (assets_dir / "SHA256SUMS.txt").write_text(sums_text, encoding="utf-8")

  notes_path = work_dir / "notes.md"
  notes_path.write_text((release.get("body") or "").strip() + "\n", encoding="utf-8")

  latest_out = work_dir / "latest.json"
  builder = Path(__file__).resolve().parent / "build-latest-json.py"
  build_cmd = [
    sys.executable,
    str(builder),
    "--tag",
    tag,
    "--base-url",
    mirror_base_url,
    "--packages-dir",
    str(assets_dir),
    "--notes-file",
    str(notes_path),
    "--output",
    str(latest_out),
  ]
  if pub_date:
    build_cmd.extend(["--pub-date", pub_date])
  run_checked(build_cmd)

  uploaded_files = sorted(p.name for p in assets_dir.iterdir() if p.is_file())
  manifest = json.loads(latest_out.read_text(encoding="utf-8"))
  validate_mirror_manifest(
    manifest,
    expected_version=version,
    expected_base_url=mirror_base_url,
    uploaded_files=set(uploaded_files),
  )

  update_root_latest = should_update_root_latest(tag, latest_tag)
  plan = {
    "tag": tag,
    "version": version,
    "latest_tag": latest_tag,
    "update_root_latest": update_root_latest,
    "mirror_base_url": mirror_base_url,
    "files": uploaded_files,
  }
  (work_dir / "plan.json").write_text(
    json.dumps(plan, ensure_ascii=False, indent=2) + "\n", encoding="utf-8"
  )
  print(
    f"Prepared mirror payload for {tag}: {len(uploaded_files)} files "
    f"(update_root_latest={update_root_latest}, latest_tag={latest_tag})"
  )
  return 0


def r2_aws_env() -> tuple[dict[str, str], str, str]:
  missing = [
    key
    for key in ("R2_ACCOUNT_ID", "R2_ACCESS_KEY_ID", "R2_SECRET_ACCESS_KEY", "R2_BUCKET")
    if not os.environ.get(key, "").strip()
  ]
  if missing:
    raise ValueError(f"Missing required R2 environment variables: {', '.join(missing)}")

  account_id = os.environ["R2_ACCOUNT_ID"].strip()
  bucket = os.environ["R2_BUCKET"].strip()
  endpoint = f"https://{account_id}.r2.cloudflarestorage.com"

  env = os.environ.copy()
  env.update(
    {
      "AWS_ACCESS_KEY_ID": os.environ["R2_ACCESS_KEY_ID"].strip(),
      "AWS_SECRET_ACCESS_KEY": os.environ["R2_SECRET_ACCESS_KEY"].strip(),
      "AWS_DEFAULT_REGION": "auto",
      "AWS_EC2_METADATA_DISABLED": "true",
      # AWS CLI v2.23+ 默认附加的 CRC32 请求校验和头与 Cloudflare R2 不兼容
      "AWS_REQUEST_CHECKSUM_CALCULATION": "when_required",
      "AWS_RESPONSE_CHECKSUM_VALIDATION": "when_required",
    }
  )
  return env, bucket, endpoint


def cmd_upload(args: argparse.Namespace) -> int:
  work_dir: Path = args.work_dir
  assets_dir = work_dir / "assets"
  plan = json.loads((work_dir / "plan.json").read_text(encoding="utf-8"))
  tag: str = plan["tag"]
  version: str = plan["version"]
  latest_tag: str | None = plan.get("latest_tag")
  mirror_base_url: str = plan["mirror_base_url"]
  files: list[str] = plan["files"]

  manifest = json.loads((work_dir / "latest.json").read_text(encoding="utf-8"))
  validate_mirror_manifest(
    manifest,
    expected_version=version,
    expected_base_url=mirror_base_url,
    uploaded_files=set(files),
  )

  env, bucket, endpoint = r2_aws_env()

  # 1. 先传不可变的版本化文件与 SHA256SUMS.txt，确保客户端永远不会读到指向 404 的 latest.json
  for filename in files:
    src = assets_dir / filename
    dst = f"s3://{bucket}/releases/{tag}/{filename}"
    run_checked(
      [
        "aws",
        "s3",
        "cp",
        str(src),
        dst,
        "--endpoint-url",
        endpoint,
        "--cache-control",
        IMMUTABLE_CACHE_CONTROL,
        "--content-type",
        content_type_for_asset(filename),
      ],
      env=env,
    )
    print(f"Uploaded {dst}")

  # 2. 仅当同步目标正是 GitHub 最新正式版时，最后原子刷新根路径 latest.json（短缓存）
  if plan.get("update_root_latest"):
    latest_dst = f"s3://{bucket}/latest.json"
    run_checked(
      [
        "aws",
        "s3",
        "cp",
        str(work_dir / "latest.json"),
        latest_dst,
        "--endpoint-url",
        endpoint,
        "--cache-control",
        LATEST_JSON_CACHE_CONTROL,
        "--content-type",
        "application/json; charset=utf-8",
      ],
      env=env,
    )
    print(f"Updated root manifest {latest_dst}")
  else:
    print(f"Skipped root latest.json update ({tag} != latest {latest_tag})")

  # 3. 保留最近 N 个正式版本（按语义版本排序），防止 R2 桶长期膨胀超出 10 GB 免费额
  listed_raw = run_checked(
    [
      "aws",
      "s3api",
      "list-objects-v2",
      "--bucket",
      bucket,
      "--prefix",
      "releases/",
      "--delimiter",
      "/",
      "--endpoint-url",
      endpoint,
      "--output",
      "json",
    ],
    env=env,
  )
  listed = json.loads(listed_raw)
  existing_tags: list[str] = []
  for entry in listed.get("CommonPrefixes") or []:
    prefix = entry.get("Prefix", "")
    if prefix.startswith("releases/"):
      existing_tags.append(prefix[len("releases/") :].strip("/"))

  protected = {tag}
  if isinstance(latest_tag, str) and latest_tag:
    protected.add(latest_tag)

  stale_tags = select_prefixes_to_prune(
    existing_tags,
    keep=args.keep_releases,
    protected_tags=protected,
  )
  for stale_tag in stale_tags:
    stale_uri = f"s3://{bucket}/releases/{stale_tag}/"
    run_checked(["aws", "s3", "rm", stale_uri, "--recursive", "--endpoint-url", endpoint], env=env)
    print(f"Pruned old release prefix {stale_uri}")

  return 0


def parse_args(argv: list[str]) -> argparse.Namespace:
  parser = argparse.ArgumentParser(description=__doc__)
  sub = parser.add_subparsers(dest="command", required=True)

  prep = sub.add_parser("prepare", help="Download, verify digests, and build mirror latest.json")
  prep.add_argument("--version", required=True, help="Published stable version or tag (e.g. 1.4.1)")
  prep.add_argument("--repo", required=True, help="GitHub owner/repo (e.g. dataomni-rs/DataOmni)")
  prep.add_argument(
    "--mirror-origin",
    default="https://dl.dataomni.dev",
    help="Public HTTPS origin of the R2 mirror",
  )
  prep.add_argument("--work-dir", required=True, type=Path, help="Working directory for staging")

  up = sub.add_parser("upload", help="Upload staged payload to Cloudflare R2 and prune old versions")
  up.add_argument("--work-dir", required=True, type=Path, help="Staged working directory")
  up.add_argument(
    "--keep-releases",
    type=int,
    default=5,
    help="Number of newest stable releases to keep in R2 (default: 5)",
  )
  return parser.parse_args(argv)


def main(argv: list[str]) -> int:
  args = parse_args(argv)
  try:
    if args.command == "prepare":
      return cmd_prepare(args)
    if args.command == "upload":
      return cmd_upload(args)
    raise ValueError(f"Unknown command: {args.command}")
  except (ValueError, RuntimeError) as exc:
    print(f"sync-r2-release error: {exc}", file=sys.stderr)
    return 1


if __name__ == "__main__":
  raise SystemExit(main(sys.argv[1:]))
