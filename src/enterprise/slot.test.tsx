/**
 * @vitest-environment happy-dom
 */
import { act } from 'react';
import { createRoot, type Root } from 'react-dom/client';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import type { UiExtensionSlot } from './slot';

const invokeMock = vi.fn();
const getVersionMock = vi.fn();
const listenMock = vi.fn();

const mockState = vi.hoisted(() => ({
  override: null as UiExtensionSlot | null,
}));

vi.mock('@dataomni/ui-extension', async (importOriginal) => {
  const actual = await importOriginal<typeof import('./communityStub')>();
  return {
    ...actual,
    get uiExtensionSlot() {
      return mockState.override ?? actual.uiExtensionSlot;
    },
  };
});

const { COMMUNITY_EDITION, uiExtensionSlot: communityStub } = await vi.importActual<
  typeof import('./communityStub')
>('./communityStub');

vi.mock('@tauri-apps/api/core', () => ({
  invoke: (...args: unknown[]) => invokeMock(...args),
}));

vi.mock('@tauri-apps/api/app', () => ({
  getVersion: () => getVersionMock(),
}));

vi.mock('@tauri-apps/api/event', () => ({
  listen: (...args: unknown[]) => listenMock(...args),
}));

const { AboutSection } = await import('../components/AboutSection');
const { UpdateNotice } = await import('../components/UpdateNotice');
const { WelcomeScreen } = await import('../components/WelcomeScreen');
const { QueryErrorPanel } = await import('../components/QueryErrorPanel');
const { useLanguageStore } = await import('../stores/languageStore');

let container: HTMLDivElement;
let root: Root;

beforeEach(() => {
  localStorage.clear();
  invokeMock.mockReset();
  getVersionMock.mockReset();
  listenMock.mockReset();
  getVersionMock.mockResolvedValue('1.4.2');
  listenMock.mockResolvedValue(() => {});
  useLanguageStore.getState().setPreference('en');
  (globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true;
  mockState.override = null;
  container = document.createElement('div');
  document.body.appendChild(container);
  root = createRoot(container);
});

afterEach(() => {
  act(() => root.unmount());
  container.remove();
});

describe('UI extension slot seam', () => {
  it('community stub stays disabled with zero IPC calls and online defaults', async () => {
    expect(communityStub.enabled).toBe(false);
    expect(communityStub.WorkspaceBanner).toBeUndefined();
    expect(communityStub.WorkspaceDialog).toBeUndefined();
    expect(communityStub.SidebarEntry).toBeUndefined();
    expect(communityStub.SettingsSection).toBeUndefined();
    expect(communityStub.WelcomeActions).toBeUndefined();
    expect(communityStub.SharedTemplatesSection).toBeUndefined();
    expect(communityStub.QueryErrorAction).toBeUndefined();

    await expect(communityStub.loadEditionInfo()).resolves.toEqual({
      productName: 'DataOmni',
      offlineMode: false,
    });
    expect(COMMUNITY_EDITION).toEqual({
      productName: 'DataOmni',
      offlineMode: false,
    });
    expect(invokeMock).not.toHaveBeenCalled();
  });

  it('reverse gate: offline extension slot updates branding, hides public update toggle, and suppresses UpdateNotice network checks', async () => {
    mockState.override = {
      enabled: true,
      loadEditionInfo: () =>
        Promise.resolve({
          productName: 'DataOmni Enterprise',
          offlineMode: true,
          badgeLabel: 'Enterprise',
        }),
      WelcomeActions: () => <span data-testid="ext-welcome-action">SM4 Transfer</span>,
      QueryErrorAction: ({ sql }) => <button type="button">Request approval: {sql}</button>,
    };

    invokeMock.mockImplementation((command: string) => {
      if (command === 'diagnostics') {
        return Promise.resolve({
          app_version: '1.4.2',
          os: 'macos',
          arch: 'aarch64',
          webview_version: '619.1',
          ai: false,
          log_file: '/tmp/dataomni.log',
        });
      }
      if (command === 'get_connections') {
        return Promise.resolve([]);
      }
      return Promise.resolve(null);
    });

    // 1. AboutSection reflects productName and hides public update checkbox in offline mode
    await act(async () => {
      root.render(<AboutSection />);
    });
    expect(container.textContent).toContain('DataOmni Enterprise 1.4.2');
    expect(container.querySelector('input[type="checkbox"]')).toBeNull();

    // 2. UpdateNotice short-circuits before calling latest_release or check_app_update
    invokeMock.mockClear();
    await act(async () => {
      root.render(<UpdateNotice />);
    });
    expect(invokeMock).not.toHaveBeenCalledWith('latest_release');
    expect(invokeMock).not.toHaveBeenCalledWith('check_app_update');
    expect(container.textContent).toBe('');

    // 3. WelcomeScreen renders custom edition title, badge, and injected WelcomeActions
    await act(async () => {
      root.render(<WelcomeScreen onConnect={() => undefined} onEdit={() => undefined} />);
    });
    expect(container.textContent).toContain('DataOmni Enterprise');
    expect(container.textContent).toContain('Enterprise');
    expect(container.querySelector('[data-testid="ext-welcome-action"]')?.textContent).toBe('SM4 Transfer');

    // 4. QueryErrorPanel renders injected QueryErrorAction
    await act(async () => {
      root.render(<QueryErrorPanel message="DATAOMNI_POLICY_DENIED" sql="DELETE FROM t" />);
    });
    expect(container.textContent).toContain('Request approval: DELETE FROM t');
  });
});
