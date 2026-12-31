/**
 * @vitest-environment happy-dom
 */
import { act } from 'react';
import { createRoot, type Root } from 'react-dom/client';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { DatabaseType, type ConnectionProfile } from '../contracts';
import { createDefaultConfig } from '../stores/connectionStore';
import { useLanguageStore } from '../stores/languageStore';

const invokeMock = vi.hoisted(() => vi.fn());
vi.mock('@tauri-apps/api/core', () => ({ invoke: invokeMock }));

const { WelcomeScreen } = await import('./WelcomeScreen');

let container: HTMLDivElement;
let root: Root;

const profile: ConnectionProfile = {
  ...createDefaultConfig(DatabaseType.PostgreSQL),
  id: 'p1',
  name: 'shop',
  created_at: '',
  updated_at: '',
};

beforeEach(() => {
  useLanguageStore.getState().setPreference('en');
  (globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true;
  invokeMock.mockReset();
  invokeMock.mockImplementation(async (command: string) => (command === 'get_connections' ? [profile] : null));
  container = document.createElement('div');
  document.body.appendChild(container);
  root = createRoot(container);
});

afterEach(() => {
  act(() => root.unmount());
  container.remove();
});

describe('WelcomeScreen', () => {
  it('每个连接都能从这里打开编辑，而且编辑不会顺带去连它', async () => {
    const onEdit = vi.fn();
    await act(async () => {
      root.render(<WelcomeScreen onConnect={() => undefined} onEdit={onEdit} />);
    });
    const edit = container.querySelector<HTMLButtonElement>('button[aria-label="Edit connection: shop"]');
    expect(edit).not.toBeNull();
    await act(async () => {
      edit?.click();
    });
    expect(onEdit).toHaveBeenCalledWith(profile);
    expect(invokeMock.mock.calls.map(([command]) => command)).toEqual(['get_connections']);
  });

  it('一键打开内置示例 SQLite 库会调用 ensure_demo_database 并立即连接', async () => {
    const demoProfile: ConnectionProfile = {
      ...createDefaultConfig(DatabaseType.SQLite),
      id: 'demo-1',
      name: 'Demo Store (SQLite)',
      database: '/tmp/demo/dataomni-demo.sqlite',
      created_at: '',
      updated_at: '',
    };
    invokeMock.mockImplementation(async (command: string) => {
      if (command === 'get_connections') return [profile];
      if (command === 'ensure_demo_database') return demoProfile;
      if (command === 'test_connection') return 'sqlite:/tmp/demo/dataomni-demo.sqlite';
      return null;
    });

    await act(async () => {
      root.render(<WelcomeScreen onConnect={() => undefined} onEdit={() => undefined} />);
    });

    const demoBtn = [...container.querySelectorAll('button')].find((button) =>
      (button.textContent ?? '').includes('Open demo database'),
    );
    expect(demoBtn).toBeDefined();

    await act(async () => {
      demoBtn?.click();
    });

    expect(invokeMock).toHaveBeenCalledWith('ensure_demo_database', { locale: 'en', reset: false });
    expect(invokeMock).toHaveBeenCalledWith('test_connection', { config: demoProfile });
  });
});
