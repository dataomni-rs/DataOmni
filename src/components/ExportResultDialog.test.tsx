/**
 * @vitest-environment happy-dom
 */
import { act } from 'react';
import { createRoot, type Root } from 'react-dom/client';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { useLanguageStore } from '../stores/languageStore';
import { useTaskStore } from '../stores/taskStore';
import { MAX_CLIPBOARD_ROWS } from '../utils/clipboardExport';

const invoke = vi.fn();
vi.mock('@tauri-apps/api/core', () => ({ invoke: (...args: unknown[]) => invoke(...args) }));

const save = vi.fn();
vi.mock('@tauri-apps/plugin-dialog', () => ({ save: (...args: unknown[]) => save(...args) }));

const { ExportResultDialog } = await import('./ExportResultDialog');

let container: HTMLDivElement;
let root: Root;
const writeText = vi.fn();

beforeEach(() => {
  useLanguageStore.getState().setPreference('en');
  invoke.mockReset();
  invoke.mockResolvedValue(42);
  save.mockReset();
  save.mockResolvedValue('/tmp/out.csv');
  writeText.mockReset();
  writeText.mockResolvedValue(undefined);
  Object.defineProperty(navigator, 'clipboard', {
    configurable: true,
    value: { writeText }
  });
  (globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true;
  container = document.createElement('div');
  document.body.appendChild(container);
  root = createRoot(container);
});

afterEach(() => {
  act(() => root.unmount());
  container.remove();
});

function buttonByText(text: string): HTMLButtonElement {
  const found = [...container.querySelectorAll<HTMLButtonElement>('button')]
    .find((button) => button.textContent?.trim() === text);
  if (!found) {
    throw new Error(`找不到按钮「${text}」`);
  }
  return found;
}

describe('ExportResultDialog（单列与选列、去重）', () => {
  const columns = ['id', 'user_id', 'claw_id'];
  const rows = [
    [1, 'u1', 100],
    [2, 'u2', 200],
    [3, 'u1', 300]
  ];

  it('单列预选时预览只含该列，默认文件名带上列名，开启去重后只写出不重复行', async () => {
    await act(async () => {
      root.render(
        <ExportResultDialog
          columns={columns}
          rows={rows}
          sourceName="claw_user"
          initialColumnIndexes={[1]}
          onClose={() => {}}
        />
      );
    });

    expect(container.textContent).toContain('user_id only (1 of 3)');
    expect(container.textContent).toContain('Rows: 3 · columns: 1');
    expect(container.querySelector('pre')?.textContent).toBe('user_id\nu1\nu2\nu1');

    // 勾选去重后，预览与行列数立即更新为 2 行
    const distinctCheckbox = [...container.querySelectorAll<HTMLInputElement>('input[type="checkbox"]')]
      .find((input) => input.closest('label')?.textContent?.includes('DISTINCT'));
    if (!distinctCheckbox) throw new Error('没有去重复选框');
    await act(async () => {
      distinctCheckbox.click();
    });
    expect(container.textContent).toContain('Rows: 2 · columns: 1');
    expect(container.querySelector('pre')?.textContent).toBe('user_id\nu1\nu2');

    // 点击导出：建议文件名带列名，写盘内容为去重后的单列 CSV
    await act(async () => {
      buttonByText('Choose a location and export').click();
    });
    expect(save).toHaveBeenCalledWith(expect.objectContaining({
      defaultPath: expect.stringMatching(/^claw_user-user_id-\d{8}-\d{6}\.csv$/)
    }));
    expect(invoke).toHaveBeenCalledWith('write_text_file', {
      path: '/tmp/out.csv',
      contents: 'user_id\nu1\nu2'
    });
  });

  it('展开列选择器可一键「Only」切到单列，并联动 buildSql 发起整表流式导出', async () => {
    const startTask = vi.fn();
    const originalStart = useTaskStore.getState().start;
    useTaskStore.setState({ start: startTask });

    const buildSql = vi.fn((selected: readonly string[], opts: { distinct: boolean }) => (
      `SELECT ${opts.distinct ? 'DISTINCT ' : ''}${selected.join(', ')} FROM claw_user`
    ));

    try {
      await act(async () => {
        root.render(
          <ExportResultDialog
            columns={columns}
            rows={rows}
            sourceName="claw_user"
            connectionId="c1"
            scopes={[
              { id: 'page', label: 'Current page' },
              { id: 'table', label: 'Whole table', buildSql }
            ]}
            onClose={() => {}}
          />
        );
      });

      // 展开列选择器并点 claw_id 旁的 Only
      const toggle = container.querySelector<HTMLButtonElement>('button[aria-label="Toggle column picker"]');
      if (!toggle) throw new Error('没有列选择开关');
      await act(async () => {
        toggle.click();
      });

      const onlyButtons = [...container.querySelectorAll<HTMLButtonElement>('button')]
        .filter((button) => button.textContent?.trim() === 'Only');
      expect(onlyButtons).toHaveLength(3);
      await act(async () => {
        onlyButtons[2].click();
      });
      expect(container.textContent).toContain('claw_id only (1 of 3)');

      // 切到整张表 + 开启去重，验证动态流式 SQL 只投影 claw_id 且带 DISTINCT
      await act(async () => {
        buttonByText('Whole table').click();
      });
      const distinctCheckbox = [...container.querySelectorAll<HTMLInputElement>('input[type="checkbox"]')]
        .find((input) => input.closest('label')?.textContent?.includes('DISTINCT'));
      await act(async () => {
        distinctCheckbox?.click();
      });
      expect(container.textContent).toContain('Deduplication is on');

      await act(async () => {
        buttonByText('Choose a location and export').click();
      });
      expect(startTask).toHaveBeenCalledWith(expect.objectContaining({
        kind: 'export',
        payload: expect.objectContaining({
          connectionId: 'c1',
          sql: 'SELECT DISTINCT claw_id FROM claw_user',
          path: '/tmp/out.csv'
        })
      }));
    } finally {
      useTaskStore.setState({ start: originalStart });
    }
  });
});

describe('ExportResultDialog（复制到剪贴板）', () => {
  const columns = ['id', 'user_id', 'name'];
  const rows = [
    [1, 'u1', 'alpha'],
    [2, 'u2', 'beta'],
    [3, 'u1', 'alpha'],
    [4, 'u3', 'gamma'],
    [5, 'u4', 'delta']
  ];

  it('预览仍保持前 3 行，但点击「Copy to clipboard」复制全部过滤/去重后的行并强制去掉 BOM', async () => {
    await act(async () => {
      root.render(
        <ExportResultDialog
          columns={columns}
          rows={rows}
          sourceName="users"
          truncated
          initialColumnIndexes={[1, 2]}
          onClose={() => {}}
        />
      );
    });

    // 预览区保持前 3 行，不展开全部 5 行
    expect(container.querySelector('pre')?.textContent?.split('\n')).toHaveLength(4);

    // 开启去重与 UTF-8 BOM
    const distinctCheckbox = [...container.querySelectorAll<HTMLInputElement>('input[type="checkbox"]')]
      .find((input) => input.closest('label')?.textContent?.includes('DISTINCT'));
    const bomCheckbox = [...container.querySelectorAll<HTMLInputElement>('input[type="checkbox"]')]
      .find((input) => input.closest('label')?.textContent?.includes('BOM'));
    if (!distinctCheckbox || !bomCheckbox) throw new Error('缺少去重或 BOM 复选框');

    await act(async () => {
      distinctCheckbox.click();
      bomCheckbox.click();
    });

    await act(async () => {
      buttonByText('Copy to clipboard').click();
    });

    expect(writeText).toHaveBeenCalledTimes(1);
    const copied = writeText.mock.calls[0][0] as string;
    expect(copied.startsWith('\uFEFF')).toBe(false);
    expect(copied).toBe('user_id,name\nu1,alpha\nu2,beta\nu3,gamma\nu4,delta');
    expect(container.textContent).toContain('Copied 4 truncated rows');
  });

  it('切到流式范围时禁用「Copy to clipboard」并给出说明，切回内存范围后恢复', async () => {
    await act(async () => {
      root.render(
        <ExportResultDialog
          columns={columns}
          rows={rows}
          sourceName="users"
          connectionId="c1"
          scopes={[
            { id: 'page', label: 'Current page' },
            { id: 'table', label: 'Whole table', sql: 'SELECT * FROM users' }
          ]}
          onClose={() => {}}
        />
      );
    });

    expect(buttonByText('Copy to clipboard').disabled).toBe(false);

    await act(async () => {
      buttonByText('Whole table').click();
    });

    const copyBtn = buttonByText('Copy to clipboard');
    expect(copyBtn.disabled).toBe(true);
    expect(container.textContent).toContain('cannot be copied to the clipboard');

    await act(async () => {
      buttonByText('Current page').click();
    });
    expect(buttonByText('Copy to clipboard').disabled).toBe(false);
  });

  it('超过剪贴板行数上限或剪贴板写入失败时拦截并显示错误提示', async () => {
    const oversized = Array.from({ length: MAX_CLIPBOARD_ROWS + 1 }, (_, i) => [i, `u${i}`, 'x']);
    await act(async () => {
      root.render(
        <ExportResultDialog
          columns={columns}
          rows={oversized}
          sourceName="users"
          onClose={() => {}}
        />
      );
    });

    await act(async () => {
      buttonByText('Copy to clipboard').click();
    });
    expect(writeText).not.toHaveBeenCalled();
    expect(container.textContent).toContain('exceeds the');

    // 再测正常体量但剪贴板权限拒绝
    writeText.mockRejectedValueOnce(new Error('Clipboard denied'));
    await act(async () => {
      root.render(
        <ExportResultDialog
          columns={columns}
          rows={rows}
          sourceName="users"
          onClose={() => {}}
        />
      );
    });
    await act(async () => {
      buttonByText('Copy to clipboard').click();
    });
    expect(container.textContent).toContain('Clipboard denied');
  });
});
