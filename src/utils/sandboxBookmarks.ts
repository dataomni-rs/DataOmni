import { invoke } from '@tauri-apps/api/core';
import { open } from '@tauri-apps/plugin-dialog';
import { translateNow } from '../stores/languageStore';
import { loadInstallChannel } from './updateCheck';

export type SandboxBookmarkScope = 'file' | 'directory';

export interface SandboxAccessRequest {
  scope: SandboxBookmarkScope;
  path: string;
}

const SANDBOX_ACCESS_CODE = 'DATAOMNI_SANDBOX_ACCESS_REQUIRED';

function trimTrailingSlashes(path: string): string {
  const trimmed = path.trim();
  if (trimmed === '/') {
    return '/';
  }
  return trimmed.replace(/\/+$/, '');
}

/** 取 POSIX 绝对路径的父目录；用于把文件夹授权面板预定位到目标库文件所在目录 */
export function parentDirectoryOf(filePath: string): string {
  const normalized = trimTrailingSlashes(filePath);
  const slash = normalized.lastIndexOf('/');
  if (slash <= 0) {
    return '/';
  }
  return normalized.slice(0, slash);
}

/** 判断目标路径是否严格位于 `directory` 之内（防止 `/a/dbs-other` 误匹配 `/a/dbs`） */
export function isPathCoveredByDirectory(targetPath: string, directory: string): boolean {
  const target = trimTrailingSlashes(targetPath);
  const dir = trimTrailingSlashes(directory);
  if (!target || !dir) {
    return false;
  }
  if (dir === '/') {
    return target.startsWith('/');
  }
  return target === dir || target.startsWith(`${dir}/`);
}

/** 解析后端返回的 `DATAOMNI_SANDBOX_ACCESS_REQUIRED: [directory|file] <path>` */
export function parseSandboxAccessRequired(cause: unknown): SandboxAccessRequest | null {
  const raw = (cause instanceof Error ? cause.message : String(cause)).trim();
  if (!raw.startsWith(SANDBOX_ACCESS_CODE)) {
    return null;
  }
  const rest = raw.slice(SANDBOX_ACCESS_CODE.length).replace(/^:\s*/, '').trim();
  const match = /^\[(directory|file)\]\s*([\s\S]+)$/.exec(rest);
  if (!match) {
    return rest ? { scope: 'file', path: rest } : null;
  }
  return {
    scope: match[1] as SandboxBookmarkScope,
    path: match[2].trim(),
  };
}

/** 在 Mac App Store 沙盒版下登记 Security-Scoped Bookmark；其他渠道零开销跳过 */
export async function registerSandboxBookmark(
  path: string,
  scope: SandboxBookmarkScope,
): Promise<void> {
  if (!path.trim()) {
    return;
  }
  const channel = await loadInstallChannel();
  if (channel !== 'macAppStore') {
    return;
  }
  await invoke<string>('register_sandbox_bookmark', { path, scope });
}

/**
 * Mac App Store 沙盒下确保 SQLite / DuckDB 所在父目录已获跨重启 Bookmark 授权（`rfcs/mac-app-store.md` §3.2）：
 * - 非 MAS 渠道直接返回 `true`；
 * - 文件已在容器内或已被祖先目录 Bookmark 覆盖时零弹窗返回 `true`；
 * - 否则打开预定位到父目录的原生文件夹选择面板，用户确认后持久化目录 Bookmark。
 */
export async function ensureSandboxDirectoryAccess(filePath: string): Promise<boolean> {
  if (!filePath.trim() || filePath.trim() === ':memory:') {
    return true;
  }
  const channel = await loadInstallChannel();
  if (channel !== 'macAppStore') {
    return true;
  }
  const alreadyAuthorized = await invoke<boolean>('has_sandbox_bookmark', {
    path: filePath,
    scope: 'directory',
  }).catch(() => false);
  if (alreadyAuthorized) {
    return true;
  }
  return requestSandboxDirectoryAccess(filePath);
}

async function requestSandboxDirectoryAccess(filePath: string): Promise<boolean> {
  const defaultPath = parentDirectoryOf(filePath);
  const selected = await open({
    directory: true,
    multiple: false,
    defaultPath,
    title: translateNow('sandbox.authorizeFolderTitle'),
  });
  if (typeof selected !== 'string' || !isPathCoveredByDirectory(filePath, selected)) {
    return false;
  }
  await invoke<string>('register_sandbox_bookmark', { path: selected, scope: 'directory' });
  return true;
}

/** 响应 `DATAOMNI_SANDBOX_ACCESS_REQUIRED` 的一键重授权动作 */
export async function reauthorizeSandboxAccess(request: SandboxAccessRequest): Promise<boolean> {
  if (request.scope === 'directory') {
    return requestSandboxDirectoryAccess(request.path);
  }
  const selected = await open({
    directory: false,
    multiple: false,
    defaultPath: request.path,
    title: translateNow('sandbox.authorizeFileTitle'),
  });
  if (typeof selected !== 'string') {
    return false;
  }
  await invoke<string>('register_sandbox_bookmark', { path: selected, scope: 'file' });
  return true;
}
