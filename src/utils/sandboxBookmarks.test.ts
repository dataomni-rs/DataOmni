import { beforeEach, describe, expect, it, vi } from 'vitest';
import { useLanguageStore } from '../stores/languageStore';

const { invokeMock, openMock } = vi.hoisted(() => ({
  invokeMock: vi.fn(),
  openMock: vi.fn(),
}));

vi.mock('@tauri-apps/api/core', () => ({
  invoke: (...args: unknown[]) => invokeMock(...args),
}));

vi.mock('@tauri-apps/plugin-dialog', () => ({
  open: (...args: unknown[]) => openMock(...args),
}));

const {
  ensureSandboxDirectoryAccess,
  isPathCoveredByDirectory,
  parentDirectoryOf,
  parseSandboxAccessRequired,
  reauthorizeSandboxAccess,
  registerSandboxBookmark,
} = await import('./sandboxBookmarks');
const { describeError } = await import('./describeError');

beforeEach(() => {
  invokeMock.mockReset();
  openMock.mockReset();
  useLanguageStore.getState().setPreference('zh');
});

describe('sandboxBookmarks', () => {
  it('computes POSIX parent directories and ancestor directory coverage safely', () => {
    expect(parentDirectoryOf('/Users/alice/dbs/app.sqlite')).toBe('/Users/alice/dbs');
    expect(parentDirectoryOf('/Users/alice/dbs/')).toBe('/Users/alice');
    expect(parentDirectoryOf('/app.sqlite')).toBe('/');

    expect(isPathCoveredByDirectory('/Users/alice/dbs/app.sqlite', '/Users/alice/dbs')).toBe(true);
    expect(isPathCoveredByDirectory('/Users/alice/dbs/sub/app.sqlite', '/Users/alice/dbs')).toBe(true);
    expect(isPathCoveredByDirectory('/Users/alice/dbs-other/app.sqlite', '/Users/alice/dbs')).toBe(false);
  });

  it('parses DATAOMNI_SANDBOX_ACCESS_REQUIRED and translates without leaking scope tags', () => {
    const dirErr = 'DATAOMNI_SANDBOX_ACCESS_REQUIRED: [directory] /Users/alice/dbs/app.sqlite';
    const fileErr = 'DATAOMNI_SANDBOX_ACCESS_REQUIRED: [file] /Users/alice/.ssh/id_ed25519';

    expect(parseSandboxAccessRequired(dirErr)).toEqual({
      scope: 'directory',
      path: '/Users/alice/dbs/app.sqlite',
    });
    expect(parseSandboxAccessRequired(new Error(fileErr))).toEqual({
      scope: 'file',
      path: '/Users/alice/.ssh/id_ed25519',
    });
    expect(parseSandboxAccessRequired('DATAOMNI_CREDENTIAL_MISSING')).toBeNull();

    const zhDir = describeError(dirErr);
    expect(zhDir).toContain('/Users/alice/dbs/app.sqlite');
    expect(zhDir).not.toContain('[directory]');

    useLanguageStore.getState().setPreference('en');
    const enFile = describeError(fileErr);
    expect(enFile).toContain('/Users/alice/.ssh/id_ed25519');
    expect(enFile).not.toContain('[file]');
  });

  it('is a zero-overhead no-op on standalone builds and registers bookmarks on Mac App Store builds', async () => {
    invokeMock.mockImplementation((command: string) => {
      if (command === 'install_channel') return Promise.resolve('standalone');
      return Promise.resolve(null);
    });

    await registerSandboxBookmark('/Users/alice/.ssh/id_ed25519', 'file');
    expect(await ensureSandboxDirectoryAccess('/Users/alice/dbs/app.sqlite')).toBe(true);
    expect(invokeMock).not.toHaveBeenCalledWith('register_sandbox_bookmark', expect.anything());
    expect(openMock).not.toHaveBeenCalled();

    invokeMock.mockReset();
    invokeMock.mockImplementation((command: string) => {
      if (command === 'install_channel') return Promise.resolve('macAppStore');
      if (command === 'has_sandbox_bookmark') return Promise.resolve(false);
      if (command === 'register_sandbox_bookmark') return Promise.resolve('/Users/alice/dbs');
      return Promise.resolve(null);
    });
    openMock.mockResolvedValueOnce('/Users/alice/dbs');

    expect(await ensureSandboxDirectoryAccess('/Users/alice/dbs/app.sqlite')).toBe(true);
    expect(openMock).toHaveBeenCalledWith(expect.objectContaining({
      directory: true,
      multiple: false,
      defaultPath: '/Users/alice/dbs',
    }));
    expect(invokeMock).toHaveBeenCalledWith('register_sandbox_bookmark', {
      path: '/Users/alice/dbs',
      scope: 'directory',
    });
  });

  it('skips folder picker when file is already covered by container or existing directory bookmark', async () => {
    invokeMock.mockImplementation((command: string) => {
      if (command === 'install_channel') return Promise.resolve('macAppStore');
      if (command === 'has_sandbox_bookmark') return Promise.resolve(true);
      return Promise.resolve(null);
    });

    expect(await ensureSandboxDirectoryAccess('/Users/alice/dbs/app.sqlite')).toBe(true);
    expect(openMock).not.toHaveBeenCalled();
  });

  it('reauthorizes both directory and single-file targets via native dialog', async () => {
    invokeMock.mockResolvedValue('/Users/alice/.ssh/id_ed25519');
    openMock.mockResolvedValueOnce('/Users/alice/.ssh/id_ed25519');

    expect(
      await reauthorizeSandboxAccess({ scope: 'file', path: '/Users/alice/.ssh/id_ed25519' }),
    ).toBe(true);
    expect(invokeMock).toHaveBeenCalledWith('register_sandbox_bookmark', {
      path: '/Users/alice/.ssh/id_ed25519',
      scope: 'file',
    });

    // 选错不覆盖目标文件的目录时返回 false，不误写错误目录 Bookmark
    openMock.mockResolvedValueOnce('/Users/alice/unrelated');
    expect(
      await reauthorizeSandboxAccess({ scope: 'directory', path: '/Users/alice/dbs/app.sqlite' }),
    ).toBe(false);
  });
});
