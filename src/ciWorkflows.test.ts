import { execFileSync } from 'node:child_process';
import {
  chmodSync,
  mkdirSync,
  mkdtempSync,
  readdirSync,
  readFileSync,
  rmSync,
  symlinkSync,
  writeFileSync,
} from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { describe, expect, it } from 'vitest';

type Scopes = {
  appChanged: boolean;
  siteChanged: boolean;
};

const NODE20_DEPRECATED_ACTIONS: ReadonlyArray<readonly [string, number]> = [
  ['actions/checkout', 7],
  ['actions/cache', 6],
  ['actions/upload-artifact', 7],
  ['actions/download-artifact', 8],
  ['actions/upload-pages-artifact', 5],
  ['actions/deploy-pages', 5],
];

function findOutdatedNode20Actions(workflowName: string, yamlText: string): string[] {
  const outdated: string[] = [];
  for (const [action, minMajor] of NODE20_DEPRECATED_ACTIONS) {
    const escaped = action.replace('/', '\\/');
    const regex = new RegExp(`uses:\\s*${escaped}@v(\\d+)`, 'g');
    for (const match of yamlText.matchAll(regex)) {
      const major = Number(match[1]);
      if (major < minMajor) {
        outdated.push(`${workflowName}: ${action}@v${major} (< v${minMajor})`);
      }
    }
  }
  return outdated;
}

function extractScopeLoop(ciYaml: string): string {
  const match = ciYaml.match(
    /(app_changed=false[\s\S]*?echo "site_changed=\$\{site_changed\}" >> "\$GITHUB_OUTPUT")/,
  );
  if (!match) {
    throw new Error('Could not locate Detect changed scopes loop in .github/workflows/ci.yml');
  }
  return match[1]
    .split('\n')
    .map((line) => line.replace(/^\s{10}/, ''))
    .join('\n')
    .replace('"${files[@]}"', '"$@"')
    .replace(/ >> "\$GITHUB_OUTPUT"/g, '');
}

function evaluateCiScopes(files: string[], ciYaml = readFileSync('.github/workflows/ci.yml', 'utf8')): Scopes {
  const script = `set -eu\n${extractScopeLoop(ciYaml)}\n`;
  const stdout = execFileSync('sh', ['-c', script, 'sh', ...files], { encoding: 'utf8' });
  const entries = Object.fromEntries(
    stdout
      .trim()
      .split('\n')
      .map((line) => line.split('=')),
  );
  return {
    appChanged: entries.app_changed === 'true',
    siteChanged: entries.site_changed === 'true',
  };
}

describe.skipIf(process.platform === 'win32')('CI 变更范围过滤与工作流门禁', () => {
  it('判据能区分免编译辅助路径与应用代码路径', () => {
    expect(
      evaluateCiScopes([
        'packaging/homebrew/Casks/dataomni.rb',
        'packaging/homebrew/README.md',
        'scripts/homebrew-cask.sh',
        'scripts/winget-manifest.sh',
        'glama.json',
        '.github/workflows/homebrew-tap.yml',
        '.github/workflows/windows-install.yml',
        'README.en.md',
        'TODOs.md',
        'rfcs/roadmap-1.3.md',
      ]),
    ).toEqual({
      appChanged: false,
      siteChanged: false,
    });

    expect(evaluateCiScopes(['site/src/docs.rs'])).toEqual({
      appChanged: false,
      siteChanged: true,
    });

    expect(evaluateCiScopes(['README.md'])).toEqual({
      appChanged: true,
      siteChanged: false,
    });

    expect(evaluateCiScopes(['scripts/install-macos.sh'])).toEqual({
      appChanged: true,
      siteChanged: false,
    });

    expect(evaluateCiScopes(['scripts/schema-diff-verify.sh'])).toEqual({
      appChanged: true,
      siteChanged: false,
    });

    expect(evaluateCiScopes(['src-tauri/src/lib.rs'])).toEqual({
      appChanged: true,
      siteChanged: false,
    });

    expect(evaluateCiScopes(['.github/workflows/ci.yml'])).toEqual({
      appChanged: true,
      siteChanged: true,
    });
  });

  it('判据能识别仍停留在 Node 20 的旧版官方 Action', () => {
    const sample = [
      '- uses: actions/checkout@v4',
      '- uses: actions/cache@v4',
      '- uses: actions/upload-artifact@v4',
      '- uses: actions/download-artifact@v4',
      '- uses: actions/upload-pages-artifact@v3',
      '- uses: actions/deploy-pages@v4',
      '- uses: actions/checkout@v7',
    ].join('\n');

    expect(findOutdatedNode20Actions('sample.yml', sample)).toEqual([
      'sample.yml: actions/checkout@v4 (< v7)',
      'sample.yml: actions/cache@v4 (< v6)',
      'sample.yml: actions/upload-artifact@v4 (< v7)',
      'sample.yml: actions/download-artifact@v4 (< v8)',
      'sample.yml: actions/upload-pages-artifact@v3 (< v5)',
      'sample.yml: actions/deploy-pages@v4 (< v5)',
    ]);
  });

  it('所有 GitHub Actions 工作流均已升级至原生 Node 24 主版本', () => {
    const dir = '.github/workflows';
    const findings = readdirSync(dir)
      .filter((name) => name.endsWith('.yml'))
      .sort()
      .flatMap((name) => findOutdatedNode20Actions(name, readFileSync(join(dir, name), 'utf8')));

    expect(findings).toEqual([]);
  });

  it('Homebrew Tap 自动同步工作流具备公证校验运行环境与预发布拦截护栏', () => {
    const tapWorkflow = readFileSync('.github/workflows/homebrew-tap.yml', 'utf8');
    // 必须在 macOS Runner 执行，否则 scripts/homebrew-cask.sh 里的 stapler/spctl 公证门禁不会生效
    expect(tapWorkflow).toContain('runs-on: macos-latest');
    expect(tapWorkflow).toContain('github.event.release.draft == false');
    expect(tapWorkflow).toContain('github.event.release.prerelease == false');
    expect(tapWorkflow).toContain('scripts/homebrew-cask.sh');
    expect(tapWorkflow).toContain('brew style packaging/homebrew/Casks/dataomni.rb');
    // Release published 事件的 GITHUB_REF 是 refs/tags/v*，绑定受保护 environment 会被分支白名单拒绝（见 11cb62e）
    expect(tapWorkflow).not.toMatch(/^\s*environment:/m);
    // 推送 dl.dataomni.dev Cask 前先探测镜像就绪，超时回退 GitHub Releases 避免 404
    expect(tapWorkflow).toContain('https://dl.dataomni.dev/releases/v${version}/DataOmni_${version}_aarch64.dmg');
    expect(tapWorkflow).toContain('--url-base');

    execFileSync('/bin/bash', ['-n', 'scripts/homebrew-cask.sh'], { encoding: 'utf8' });
    const caskScript = readFileSync('scripts/homebrew-cask.sh', 'utf8');
    expect(caskScript).toContain("url_base='https://dl.dataomni.dev/releases/v#{version}'");
    expect(caskScript).toContain('strategy :github_latest');
  });

  it('R2 镜像同步工作流与脚本满足只同步正式版、防回退覆盖、防篡改与语义版本清理门禁', () => {
    const mirrorWorkflow = readFileSync('.github/workflows/release-mirror.yml', 'utf8');
    expect(mirrorWorkflow).toContain('github.event.release.draft == false');
    expect(mirrorWorkflow).toContain('github.event.release.prerelease == false');
    expect(mirrorWorkflow).toContain('scripts/sync-r2-release.py prepare');
    expect(mirrorWorkflow).toContain('scripts/sync-r2-release.py upload');
    expect(mirrorWorkflow).toContain('https://dl.dataomni.dev');
    // Release published 事件绝不能绑定受保护 environment（refs/tags/v* 会被分支白名单拒绝）
    expect(mirrorWorkflow).not.toMatch(/^\s*environment:/m);

    const scriptText = readFileSync('scripts/sync-r2-release.py', 'utf8');
    // Cloudflare R2 与 AWS CLI v2.23+ 默认 CRC32 请求校验和不兼容，必须显式设为 when_required
    expect(scriptText).toContain('"AWS_REQUEST_CHECKSUM_CALCULATION": "when_required"');
    expect(scriptText).toContain('"AWS_RESPONSE_CHECKSUM_VALIDATION": "when_required"');

    const root = mkdtempSync(join(tmpdir(), 'dataomni-r2-sync-'));
    try {
      const assetsDir = join(root, 'assets');
      mkdirSync(assetsDir, { recursive: true });
      writeFileSync(join(assetsDir, 'DataOmni_1.4.1_aarch64.dmg'), 'dmg-bytes');
      writeFileSync(join(assetsDir, 'DataOmni.app.tar.gz'), 'tar-bytes');
      writeFileSync(join(assetsDir, 'DataOmni.app.tar.gz.sig'), 'sig-bytes');
      writeFileSync(join(assetsDir, 'latest.json'), '{"ignored":true}');

      const pyCheck = `
import hashlib, importlib.util, json, pathlib, sys
spec = importlib.util.spec_from_file_location("sync_r2", "scripts/sync-r2-release.py")
mod = importlib.util.module_from_spec(spec)
spec.loader.exec_module(mod)

assert mod.parse_stable_semver("1.4.1") == (1, 4, 1)
assert mod.parse_stable_semver("v1.10.2") == (1, 10, 2)
for bad in ("v1.4.1-rc.1", "1.4", "v1.4.1/.."):
  try:
    mod.parse_stable_semver(bad)
    raise AssertionError(f"should reject {bad}")
  except ValueError:
    pass

assert mod.should_update_root_latest("v1.4.1", "v1.4.1") is True
assert mod.should_update_root_latest("v1.3.1", "v1.4.1") is False
assert mod.should_update_root_latest("v1.4.1", None) is False

# 语义版本清理：v1.10.0 必须排在 v1.9.0 之前，绝不能按字符串字典序误删
pruned = mod.select_prefixes_to_prune(
  ["v1.2.0", "v1.3.0", "v1.4.0", "v1.9.0", "v1.10.0", "v1.11.0", "v1.12.0", "misc"],
  keep=5,
  protected_tags={"v1.2.0"},
)
assert pruned == ["v1.3.0"], f"unexpected pruned: {pruned}"

assets = pathlib.Path(sys.argv[1])
digests = {
  "DataOmni_1.4.1_aarch64.dmg": "sha256:" + hashlib.sha256(b"dmg-bytes").hexdigest(),
  "DataOmni.app.tar.gz": "sha256:" + hashlib.sha256(b"tar-bytes").hexdigest(),
}
sums = mod.verify_and_format_sha256sums(
  assets,
  digests,
  expected_names={"DataOmni_1.4.1_aarch64.dmg", "DataOmni.app.tar.gz", "DataOmni.app.tar.gz.sig"},
)
assert "latest.json" not in sums
assert "DataOmni_1.4.1_aarch64.dmg" in sums

# 反向验证：1 字节摘要不匹配必须拒绝
bad_digests = dict(digests, **{"DataOmni.app.tar.gz": "sha256:" + "0" * 64})
try:
  mod.verify_and_format_sha256sums(assets, bad_digests)
  raise AssertionError("tampered digest must fail")
except ValueError:
  pass

# 反向验证：latest.json 引用了未上传文件或错误域名必须拒绝
valid_manifest = {
  "version": "1.4.1",
  "platforms": {
    "darwin-aarch64": {
      "signature": "sig",
      "url": "https://dl.dataomni.dev/releases/v1.4.1/DataOmni.app.tar.gz",
    }
  },
}
mod.validate_mirror_manifest(
  valid_manifest,
  expected_version="1.4.1",
  expected_base_url="https://dl.dataomni.dev/releases/v1.4.1",
  uploaded_files={"DataOmni.app.tar.gz", "DataOmni_1.4.1_aarch64.dmg"},
)
try:
  mod.validate_mirror_manifest(
    valid_manifest,
    expected_version="1.4.1",
    expected_base_url="https://dl.dataomni.dev/releases/v1.4.1",
    uploaded_files={"DataOmni_1.4.1_aarch64.dmg"},
  )
  raise AssertionError("missing manifest target file must fail")
except ValueError:
  pass
`;
      execFileSync('python3', ['-B', '-c', pyCheck, assetsDir], { encoding: 'utf8' });
    } finally {
      rmSync(root, { recursive: true, force: true });
    }
  });

  it('build-latest-json.py 为正式版组装 macOS/Windows 签名清单并拒绝预发布、缺签名与 Linux 包混入', () => {
    const dir = mkdtempSync(join(tmpdir(), 'dataomni-latest-json-'));
    try {
      const sampleSig = Buffer.from(
        'untrusted comment: signature from tauri secret key\nRUTestSig\ntrusted comment: timestamp:1\tfile:pkg\nGlobalSig\n',
        'utf8',
      ).toString('base64');

      mkdirSync(join(dir, 'macos'), { recursive: true });
      mkdirSync(join(dir, 'nsis'), { recursive: true });
      mkdirSync(join(dir, 'msi'), { recursive: true });
      mkdirSync(join(dir, 'deb'), { recursive: true });

      writeFileSync(join(dir, 'macos', 'DataOmni.app.tar.gz'), 'mac-tar');
      writeFileSync(join(dir, 'macos', 'DataOmni.app.tar.gz.sig'), sampleSig);
      writeFileSync(join(dir, 'nsis', 'DataOmni_1.3.0_x64-setup.exe'), 'win-nsis');
      writeFileSync(join(dir, 'nsis', 'DataOmni_1.3.0_x64-setup.exe.sig'), sampleSig);
      writeFileSync(join(dir, 'msi', 'DataOmni_1.3.0_x64_en-US.msi'), 'win-msi');
      writeFileSync(join(dir, 'msi', 'DataOmni_1.3.0_x64_en-US.msi.sig'), sampleSig);
      writeFileSync(join(dir, 'deb', 'DataOmni_1.3.0_amd64.deb'), 'linux-deb');

      const notesPath = join(dir, 'notes.md');
      writeFileSync(notesPath, 'Release 1.3.0 notes\n');
      const outPath = join(dir, 'latest.json');

      execFileSync(
        'python3',
        [
          'scripts/build-latest-json.py',
          '--tag',
          'v1.3.0',
          '--repo',
          'dataomni-rs/DataOmni',
          '--packages-dir',
          dir,
          '--notes-file',
          notesPath,
          '--pub-date',
          '2026-11-19T08:00:00Z',
          '--output',
          outPath,
        ],
        { encoding: 'utf8' },
      );

      const manifest = JSON.parse(readFileSync(outPath, 'utf8')) as {
        version: string;
        pub_date: string;
        notes: string;
        platforms: Record<string, { url: string; signature: string }>;
      };

      expect(manifest.version).toBe('1.3.0');
      expect(manifest.pub_date).toBe('2026-11-19T08:00:00Z');
      expect(manifest.notes).toBe('Release 1.3.0 notes');
      expect(Object.keys(manifest.platforms).sort()).toEqual([
        'darwin-aarch64',
        'darwin-aarch64-app',
        'windows-x86_64',
        'windows-x86_64-msi',
        'windows-x86_64-nsis',
      ]);
      expect(manifest.platforms['darwin-aarch64'].url).toBe(
        'https://github.com/dataomni-rs/DataOmni/releases/download/v1.3.0/DataOmni.app.tar.gz',
      );
      expect(manifest.platforms['windows-x86_64-msi'].url).toBe(
        'https://github.com/dataomni-rs/DataOmni/releases/download/v1.3.0/DataOmni_1.3.0_x64_en-US.msi',
      );
      expect(manifest.platforms['windows-x86_64'].url).toBe(
        'https://github.com/dataomni-rs/DataOmni/releases/download/v1.3.0/DataOmni_1.3.0_x64-setup.exe',
      );

      // 镜像 --base-url 模式：复用相同签名，将所有下载链接指向官方 R2 镜像
      const mirrorOutPath = join(dir, 'mirror-latest.json');
      execFileSync(
        'python3',
        [
          'scripts/build-latest-json.py',
          '--tag',
          'v1.3.0',
          '--base-url',
          'https://dl.dataomni.dev/releases/v1.3.0/',
          '--packages-dir',
          dir,
          '--notes-file',
          notesPath,
          '--pub-date',
          '2026-11-19T08:00:00Z',
          '--output',
          mirrorOutPath,
        ],
        { encoding: 'utf8' },
      );
      const mirrorManifest = JSON.parse(readFileSync(mirrorOutPath, 'utf8')) as {
        version: string;
        platforms: Record<string, { url: string; signature: string }>;
      };
      expect(mirrorManifest.version).toBe('1.3.0');
      expect(mirrorManifest.platforms['darwin-aarch64'].url).toBe(
        'https://dl.dataomni.dev/releases/v1.3.0/DataOmni.app.tar.gz',
      );
      expect(mirrorManifest.platforms['darwin-aarch64'].signature).toBe(
        manifest.platforms['darwin-aarch64'].signature,
      );
      expect(mirrorManifest.platforms['windows-x86_64'].url).toBe(
        'https://dl.dataomni.dev/releases/v1.3.0/DataOmni_1.3.0_x64-setup.exe',
      );

      // 反向验证：非 HTTPS 的 --base-url 必须被拒绝
      expect(() =>
        execFileSync('python3', [
          'scripts/build-latest-json.py',
          '--tag',
          'v1.3.0',
          '--base-url',
          'http://dl.dataomni.dev/releases/v1.3.0',
          '--packages-dir',
          dir,
          '--output',
          join(dir, 'http-mirror.json'),
        ]),
      ).toThrow();

      // 反向验证 1：预发布 tag 绝不能生成正式通道的 latest.json
      expect(() =>
        execFileSync('python3', [
          'scripts/build-latest-json.py',
          '--tag',
          'v1.3.0-rc.1',
          '--repo',
          'dataomni-rs/DataOmni',
          '--packages-dir',
          dir,
          '--output',
          join(dir, 'rc.json'),
        ]),
      ).toThrow();

      // 反向验证 2：损坏的 .sig 签名文件必须报错中断
      writeFileSync(join(dir, 'macos', 'DataOmni.app.tar.gz.sig'), 'not-a-valid-minisign-sig');
      expect(() =>
        execFileSync('python3', [
          'scripts/build-latest-json.py',
          '--tag',
          'v1.3.0',
          '--repo',
          'dataomni-rs/DataOmni',
          '--packages-dir',
          dir,
          '--output',
          join(dir, 'bad.json'),
        ]),
      ).toThrow();
    } finally {
      rmSync(dir, { recursive: true, force: true });
    }
  });

  it('Rust Clippy 强制 -D warnings，CI 覆盖 --features odbc 且发版包不引入 unixODBC', () => {
    const pkg = JSON.parse(readFileSync('package.json', 'utf8')) as {
      scripts: Record<string, string>;
    };
    expect(pkg.scripts['rust:clippy']).toContain('-- -D warnings');
    expect(pkg.scripts['rust:clippy:no-ai']).toContain('-- -D warnings');
    expect(pkg.scripts['rust:clippy:odbc']).toContain('--features odbc');
    expect(pkg.scripts['rust:clippy:odbc']).toContain('-- -D warnings');

    const ciYaml = readFileSync('.github/workflows/ci.yml', 'utf8');
    expect(ciYaml).toContain('unixodbc-dev');
    expect(ciYaml).toContain('bun run rust:clippy:odbc');
    expect(ciYaml).toContain('cargo test --manifest-path src-tauri/Cargo.toml --lib --features odbc');

    const releaseYaml = readFileSync('.github/workflows/release.yml', 'utf8');
    expect(releaseYaml).not.toContain('unixodbc');
  });

  it('glama.json 符合 Glama MCP 目录认领格式且不含占位符', () => {
    const parsed = JSON.parse(readFileSync('glama.json', 'utf8')) as {
      $schema?: string;
      maintainers?: unknown;
    };
    expect(parsed.$schema).toBe('https://glama.ai/mcp/schemas/server.json');
    expect(Array.isArray(parsed.maintainers)).toBe(true);
    const maintainers = parsed.maintainers as unknown[];
    expect(maintainers.length).toBeGreaterThan(0);
    for (const handle of maintainers) {
      expect(typeof handle).toBe('string');
      expect((handle as string).trim().length).toBeGreaterThan(0);
      expect(handle).not.toMatch(/[<>]/);
    }
  });

  it('fetch-oracle-client.sh 在缺少 unzip 的 Windows Runner 上能回退到 PowerShell/Python 解压', () => {
    const scriptText = readFileSync('scripts/fetch-oracle-client.sh', 'utf8');
    // macOS 默认 /bin/bash（3.2）与 Linux bash 均须通过语法校验
    execFileSync('/bin/bash', ['-n', 'scripts/fetch-oracle-client.sh'], { encoding: 'utf8' });

    const fnMatch = scriptText.match(/(extract_zip\(\) \{[\s\S]*?\n\})/);
    expect(fnMatch).not.toBeNull();
    const extractZipFn = fnMatch![1];
    expect(scriptText).toContain('extract_zip "$archive" "$work"');

    const root = mkdtempSync(join(tmpdir(), 'dataomni-oracle-unzip-'));
    try {
      const python3Bin = execFileSync('which', ['python3'], { encoding: 'utf8' }).trim();
      const zipPath = join(root, 'instantclient-basiclite-windows.x64.zip');
      execFileSync(
        python3Bin,
        [
          '-c',
          [
            'import sys, zipfile',
            'with zipfile.ZipFile(sys.argv[1], "w") as zf:',
            '  zf.writestr("instantclient_23_26/oci.dll", "fake-oci-dll")',
            '  zf.writestr("instantclient_23_26/BASIC_LITE_LICENSE", "license")',
          ].join('\n'),
          zipPath,
        ],
        { encoding: 'utf8' },
      );

      // 1. 仅存在 python3（无 unzip / pwsh / powershell.exe）时真实解压成功
      const pyBinDir = join(root, 'bin-py');
      const pyOutDir = join(root, 'out-py');
      mkdirSync(pyBinDir);
      mkdirSync(pyOutDir);
      symlinkSync(python3Bin, join(pyBinDir, 'python3'));
      execFileSync(
        '/bin/bash',
        ['--noprofile', '--norc', '-euo', 'pipefail', '-c', `${extractZipFn}\nextract_zip "$1" "$2"`, 'bash', zipPath, pyOutDir],
        { env: { PATH: pyBinDir }, encoding: 'utf8' },
      );
      expect(readFileSync(join(pyOutDir, 'instantclient_23_26', 'oci.dll'), 'utf8')).toBe('fake-oci-dll');

      // 2. Windows Git Bash 无 unzip 时经 cygpath -w 转换路径并调用 pwsh Expand-Archive
      const pwshBinDir = join(root, 'bin-pwsh');
      const pwshRecord = join(root, 'pwsh-record.txt');
      mkdirSync(pwshBinDir);
      const cygpathStub = '#!/bin/sh\nprintf \'C:\\\\win%s\\n\' "$2"\n';
      const psRecorderStub = '#!/bin/sh\nprintf \'SRC=%s\\nDST=%s\\nARGS=%s\\n\' "$DATAOMNI_ZIP_SRC" "$DATAOMNI_ZIP_DST" "$*" > "$RECORD_FILE"\n';
      writeFileSync(join(pwshBinDir, 'cygpath'), cygpathStub);
      chmodSync(join(pwshBinDir, 'cygpath'), 0o755);
      writeFileSync(join(pwshBinDir, 'pwsh'), psRecorderStub);
      chmodSync(join(pwshBinDir, 'pwsh'), 0o755);

      execFileSync(
        '/bin/bash',
        ['--noprofile', '--norc', '-euo', 'pipefail', '-c', `${extractZipFn}\nextract_zip "$1" "$2"`, 'bash', '/c/cache/ic.zip', '/tmp/ic-work'],
        { env: { PATH: pwshBinDir, RECORD_FILE: pwshRecord }, encoding: 'utf8' },
      );
      const pwshRecorded = readFileSync(pwshRecord, 'utf8');
      expect(pwshRecorded).toContain('SRC=C:\\win/c/cache/ic.zip');
      expect(pwshRecorded).toContain('DST=C:\\win/tmp/ic-work');
      expect(pwshRecorded).toContain('$ErrorActionPreference = "Stop"');
      expect(pwshRecorded).toContain(
        'Expand-Archive -LiteralPath $env:DATAOMNI_ZIP_SRC -DestinationPath $env:DATAOMNI_ZIP_DST -Force',
      );

      // 3. 无 unzip 与 pwsh 时继续回退到内置 powershell.exe
      const winPsBinDir = join(root, 'bin-winps');
      const winPsRecord = join(root, 'winps-record.txt');
      mkdirSync(winPsBinDir);
      writeFileSync(join(winPsBinDir, 'cygpath'), cygpathStub);
      chmodSync(join(winPsBinDir, 'cygpath'), 0o755);
      writeFileSync(join(winPsBinDir, 'powershell.exe'), psRecorderStub);
      chmodSync(join(winPsBinDir, 'powershell.exe'), 0o755);

      execFileSync(
        '/bin/bash',
        ['--noprofile', '--norc', '-euo', 'pipefail', '-c', `${extractZipFn}\nextract_zip "$1" "$2"`, 'bash', '/c/cache/ic.zip', '/tmp/ic-work'],
        { env: { PATH: winPsBinDir, RECORD_FILE: winPsRecord }, encoding: 'utf8' },
      );
      const winPsRecorded = readFileSync(winPsRecord, 'utf8');
      expect(winPsRecorded).toContain('SRC=C:\\win/c/cache/ic.zip');
      expect(winPsRecorded).toContain('DST=C:\\win/tmp/ic-work');

      // 4. 反向验证：所有解压工具都不存在时必须非零退出
      const emptyBinDir = join(root, 'bin-empty');
      mkdirSync(emptyBinDir);
      expect(() =>
        execFileSync(
          '/bin/bash',
          ['--noprofile', '--norc', '-euo', 'pipefail', '-c', `${extractZipFn}\nextract_zip "$1" "$2"`, 'bash', zipPath, pyOutDir],
          { env: { PATH: emptyBinDir }, encoding: 'utf8', stdio: 'pipe' },
        ),
      ).toThrow();
    } finally {
      rmSync(root, { recursive: true, force: true });
    }
  });

  it('Windows MSVC 启用静态 CRT（+crt-static）并在 CI 与安装冒烟中强制执行 PE 导入表门禁', () => {
    const cargoConfig = readFileSync('.cargo/config.toml', 'utf8');
    expect(cargoConfig).toContain('[target.x86_64-pc-windows-msvc]');
    expect(cargoConfig).toMatch(/rustflags\s*=\s*\[\s*"-C"\s*,\s*"target-feature=\+crt-static"\s*\]/);

    // 改 .cargo/config.toml、PE 门禁脚本与 Windows 安装冒烟脚本都必须触发 app_changed
    expect(evaluateCiScopes(['.cargo/config.toml'])).toEqual({
      appChanged: true,
      siteChanged: false,
    });
    expect(evaluateCiScopes(['scripts/check-windows-pe-imports.ps1'])).toEqual({
      appChanged: true,
      siteChanged: false,
    });
    expect(evaluateCiScopes(['scripts/windows-install-smoke.ps1'])).toEqual({
      appChanged: true,
      siteChanged: false,
    });

    const peAuditScript = readFileSync('scripts/check-windows-pe-imports.ps1', 'utf8');
    expect(peAuditScript).toContain('msvcp\\d+');
    expect(peAuditScript).toContain('vcruntime\\d+');
    expect(peAuditScript).toContain('concrt\\d+');
    expect(peAuditScript).toContain('ucrtbased');
    expect(peAuditScript).toContain('DataDirectory[1]');
    expect(peAuditScript).toContain('DataDirectory[13]');
    expect(peAuditScript).toContain('function Invoke-SelfTest');
    expect(peAuditScript).toContain('MSVCP140.dll');
    expect(peAuditScript).toContain('VCRUNTIME140.dll');

    const ciYaml = readFileSync('.github/workflows/ci.yml', 'utf8');
    expect(ciYaml).toContain('./scripts/check-windows-pe-imports.ps1 -SelfTest');
    expect(ciYaml).toContain('./scripts/check-windows-pe-imports.ps1 -Path $testExe');

    const smokeScript = readFileSync('scripts/windows-install-smoke.ps1', 'utf8');
    expect(smokeScript).toContain("Join-Path $PSScriptRoot 'check-windows-pe-imports.ps1'");
    expect(smokeScript).toContain('-Path $exe.FullName');
  });
});
