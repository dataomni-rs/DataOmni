/**
 * @vitest-environment happy-dom
 */
import { act } from 'react';
import { createRoot, type Root } from 'react-dom/client';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import type { QueryResult } from '../contracts/query';
import { useLanguageStore } from '../stores/languageStore';
import { useQueryStore } from '../stores/queryStore';
import { useWorkspaceStore } from '../stores/workspaceStore';
import { workspaceTabId } from '../contracts/workspace';

vi.mock('@tauri-apps/api/core', () => ({ invoke: vi.fn(), Channel: class {} }));

const { QueryResultScrollTable } = await import('./QueryResultScrollTable');

let container: HTMLDivElement;
let root: Root;

beforeEach(() => {
  useLanguageStore.getState().setPreference('en');
  (globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true;
  container = document.createElement('div');
  document.body.appendChild(container);
  root = createRoot(container);
});

afterEach(() => {
  act(() => root.unmount());
  container.remove();
});

async function render(result: QueryResult) {
  await act(async () => {
    root.render(
      <QueryResultScrollTable result={result} statementId="s1" formatExecutionTime={(ms) => `${ms}ms`} />
    );
  });
}

const buttonLabels = () => [...container.querySelectorAll('button')].map((button) => button.textContent?.trim());

describe('结果头部', () => {
  // 打包版上看到的：DROP / CREATE / INSERT 的结果上也印着「选中单元格后 ⌘C 复制」，
  // 旁边还有两个灰掉的「图表」「导出」——没有格子可选，也没有东西可画、可导
  it('不返回行的语句只说影响了几行，不出复制提示、图表与导出', async () => {
    await render({ columns: [], rows: [], affected_rows: 120, execution_time: 5 });

    expect(container.textContent).toContain('Rows affected: 120');
    expect(container.textContent).not.toContain('to copy');
    expect(buttonLabels()).not.toContain('Chart');
    expect(buttonLabels()).not.toContain('Export');
  });

  it('返回行的语句照旧', async () => {
    await render({ columns: ['n'], rows: [[1]], affected_rows: 1, execution_time: 5 });

    expect(container.textContent).toContain('to copy');
    expect(buttonLabels()).toEqual(expect.arrayContaining(['Chart', 'Export']));
  });
});

describe('一条语句的第几个结果集', () => {
  it('标签写在结果头最前面', async () => {
    await act(async () => {
      root.render(
        <QueryResultScrollTable
          result={{ columns: ['n'], rows: [[1]], affected_rows: 1, execution_time: 0 }}
          statementId="s1#2"
          label="Result set 2 / 3"
          formatExecutionTime={(ms) => `${ms}ms`}
        />
      );
    });

    expect(container.textContent?.startsWith('Result set 2 / 3')).toBe(true);
  });

  // 打包版上看到的：第二个起只读却没有锁和说明，而且印着整条语句的耗时，像是它自己花了这么久
  it('后面的结果集说明只读，不印耗时', async () => {
    await act(async () => {
      root.render(
        <QueryResultScrollTable
          result={{
            columns: ['n'],
            rows: [[1]],
            affected_rows: 1,
            execution_time: 134,
            editability: { editable: false, reason: 'later-result-set' }
          }}
          statementId="s1#2"
          label="Result set 2 / 2"
        />
      );
    });

    expect(container.textContent).toContain('Result sets after the first are read-only');
    expect(container.textContent).not.toContain('134');
  });
});

describe('表头的列类型', () => {
  // MariaDB 的 JSON 列是 LONGTEXT + utf8mb4_bin。sqlx 只凭 BINARY 标志起类型名，拿不到字符集，
  // 报成 LONGBLOB；表数据页照目录显示 longtext
  const mariadbJson: QueryResult = {
    columns: ['doc'],
    column_metadata: [{ name: 'doc', ordinal: 0, database_type: 'LONGBLOB', logical_type: 'binary', nullable: true }],
    rows: [['{"a":1}']],
    affected_rows: 1,
    execution_time: 5
  };

  it('认出了来源表时显示目录里的声明类型', async () => {
    await render({
      ...mariadbJson,
      tableColumns: [{ name: 'doc', data_type: 'longtext', is_nullable: true, is_primary_key: false }]
    });

    expect(container.textContent).toContain('longtext');
    expect(container.textContent).not.toContain('LONGBLOB');
  });

  it('认不出来源表时照驱动给的', async () => {
    await render(mariadbJson);

    expect(container.textContent).toContain('LONGBLOB');
  });
});

describe('外键与来源表点击跳转', () => {
  it('点击 JOIN 结果里的关联列跳转按钮，打开目标表并预填等值筛选', async () => {
    useQueryStore.setState({ connectionId: 'conn-1' });
    useWorkspaceStore.setState({ tabs: [], activeTabId: null, closedTabs: [], pendingTableJumps: {} });

    await act(async () => {
      root.render(
        <QueryResultScrollTable
          result={{
            columns: ['skill_id', 'global_skill_id'],
            rows: [[7, 'smart-ring-analyst']],
            affected_rows: 1,
            execution_time: 4
          }}
          statementId="s-join"
          resultSql="SELECT us.skill_id, s.global_skill_id FROM claw_user_skill us JOIN claw_skill_hub s ON s.id = us.skill_id"
          formatExecutionTime={(ms) => `${ms}ms`}
        />
      );
    });

    const jumpBtn = container.querySelector('button[aria-label="Jump to claw_skill_hub (id)"]') as HTMLButtonElement | null;
    expect(jumpBtn).not.toBeNull();

    await act(async () => {
      jumpBtn?.click();
    });

    const tabId = workspaceTabId('conn-1', 'table-data', { schema: null, table: 'claw_skill_hub' });
    expect(useWorkspaceStore.getState().activeTabId).toBe(tabId);
    expect(useWorkspaceStore.getState().pendingTableJumps[tabId]?.filters).toEqual([
      { column: 'id', value: '7' }
    ]);
  });
});

describe('单列复制与单列导出', () => {
  it('右键表头可复制整列纯值、SQL IN，单列导出默认只选该列且覆盖全部已加载行', async () => {
    const writeText = vi.fn().mockResolvedValue(undefined);
    Object.defineProperty(navigator, 'clipboard', {
      value: { writeText },
      configurable: true
    });

    // 30 行超过默认每页 25 行，验证单列导出覆盖全部 30 行而不只是当前页
    const rows = Array.from({ length: 30 }, (_, index) => [
      index + 1,
      `u_${index % 2}`
    ]);
    await render({
      columns: ['id', 'user_id'],
      rows,
      affected_rows: 30,
      execution_time: 3
    });

    const userHeader = [...container.querySelectorAll('th')].find((th) => th.textContent?.includes('user_id'));
    if (!userHeader) throw new Error('没有 user_id 列头');

    await act(async () => {
      userHeader.dispatchEvent(new MouseEvent('contextmenu', { bubbles: true, clientX: 15, clientY: 15 }));
    });
    const findMenu = (label: string) => {
      const btn = [...document.querySelectorAll<HTMLButtonElement>('div.fixed button')]
        .find((button) => button.firstElementChild?.textContent === label);
      if (!btn) throw new Error(`没有菜单项 ${label}`);
      return btn;
    };

    await act(async () => {
      findMenu('Copy column as SQL IN (…)').click();
    });
    expect(writeText).toHaveBeenLastCalledWith("('u_0', 'u_1')");

    await act(async () => {
      userHeader.dispatchEvent(new MouseEvent('contextmenu', { bubbles: true, clientX: 15, clientY: 15 }));
    });
    await act(async () => {
      findMenu('Export column user_id…').click();
    });

    const dialog = document.querySelector('[role="dialog"]');
    expect(dialog?.textContent).toContain('user_id only (1 of 2)');
    expect(dialog?.textContent).toContain('Rows: 30 · columns: 1');
  });

  it('支持查询结果右键快速筛选、即时查找过滤、选区聚合与行详情对比', async () => {
    const writeText = vi.fn().mockResolvedValue(undefined);
    Object.defineProperty(navigator, 'clipboard', {
      value: { writeText },
      configurable: true
    });

    await render({
      columns: ['id', 'status', 'amount'],
      rows: [
        [1, 'paid', 10.5],
        [2, 'failed', 20.5],
        [3, 'paid', 30]
      ],
      affected_rows: 3,
      execution_time: 2
    });

    // 1. 选区实时统计（框选 amount 列 3 行）
    const amountHeader = [...container.querySelectorAll('th')].find((th) => th.textContent?.includes('amount'));
    if (!amountHeader) throw new Error('没有 amount 列头');
    await act(async () => {
      amountHeader.dispatchEvent(new MouseEvent('contextmenu', { bubbles: true, clientX: 10, clientY: 10 }));
    });
    const findMenu = (label: string) => {
      const btn = [...document.querySelectorAll<HTMLButtonElement>('div.fixed button')]
        .find((button) => button.firstElementChild?.textContent === label);
      if (!btn) throw new Error(`没有菜单项 ${label}`);
      return btn;
    };
    await act(async () => {
      findMenu('Select column').click();
    });
    const statsBar = container.querySelector('[data-testid="grid-selection-stats"]');
    expect(statsBar?.textContent).toContain('3 cells');
    expect(statsBar?.textContent).toContain('Sum: 61');

    // 点击求和即可复制数值
    const sumBtn = [...(statsBar?.querySelectorAll('button') ?? [])]
      .find((btn) => btn.textContent?.includes('Sum: 61'));
    if (!sumBtn) throw new Error('没有求和按钮');
    await act(async () => {
      sumBtn.click();
    });
    expect(writeText).toHaveBeenLastCalledWith('61');

    // 1b. 鼠标拖拽矩形选区（status + amount 两列的前两行）并右键复制选区
    const bodyRows = [...container.querySelectorAll('tbody tr')];
    const dragStart = bodyRows[0]?.querySelectorAll('td')[1];
    const dragEnd = bodyRows[1]?.querySelectorAll('td')[2];
    if (!dragStart || !dragEnd) throw new Error('未找到拖拽单元格');
    await act(async () => {
      dragStart.dispatchEvent(new MouseEvent('mousedown', { bubbles: true, button: 0, buttons: 1 }));
    });
    await act(async () => {
      dragEnd.dispatchEvent(new MouseEvent('mouseover', { bubbles: true, buttons: 1 }));
    });
    await act(async () => {
      window.dispatchEvent(new MouseEvent('mouseup', { bubbles: true, button: 0, buttons: 0 }));
    });
    expect(container.querySelector('[data-testid="grid-selection-stats"]')?.textContent).toContain('4 cells');
    await act(async () => {
      dragEnd.dispatchEvent(new MouseEvent('contextmenu', { bubbles: true, clientX: 12, clientY: 12 }));
    });
    await act(async () => {
      findMenu('Copy selection').click();
    });
    expect(writeText).toHaveBeenLastCalledWith('paid\t10.5\nfailed\t20.5');

    // 2. 右键单元格「筛选 = paid」即时筛选加载结果并展示筛选标签
    const paidCell = container.querySelectorAll('tbody tr')[0]?.querySelectorAll('td')[1];
    if (!paidCell) throw new Error('没有 status 单元格');
    await act(async () => {
      paidCell.dispatchEvent(new MouseEvent('contextmenu', { bubbles: true, clientX: 12, clientY: 12 }));
    });
    await act(async () => {
      findMenu('Filter = paid').click();
    });
    expect(container.querySelectorAll('tbody tr')).toHaveLength(2);
    expect(container.querySelector('[data-testid="result-quick-filters"]')?.textContent).toContain('Filtered 2 / 3');

    // 3. 点「Clear filters」恢复全部 3 行，再打开 Find 栏按关键词过滤
    const clearBtn = [...container.querySelectorAll('button')].find((btn) => btn.textContent === 'Clear filters');
    if (!clearBtn) throw new Error('没有 Clear filters 按钮');
    await act(async () => {
      clearBtn.click();
    });
    expect(container.querySelectorAll('tbody tr')).toHaveLength(3);

    const findBtn = [...container.querySelectorAll('button')].find((btn) => btn.textContent === 'Find');
    if (!findBtn) throw new Error('没有 Find 按钮');
    await act(async () => {
      findBtn.click();
    });
    const findInput = container.querySelector<HTMLInputElement>('[data-testid="grid-find-bar"] input');
    if (!findInput) throw new Error('没有查找输入框');
    const setter = Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, 'value')?.set;
    await act(async () => {
      setter?.call(findInput, 'failed');
      findInput.dispatchEvent(new Event('input', { bubbles: true }));
    });
    expect(container.querySelectorAll('tbody tr')).toHaveLength(1);
    expect(container.querySelector('[data-testid="grid-find-bar"]')?.textContent).toContain('1 / 3 matched');
  });

  it('拖动列头可重排列顺序且不误触发排序，复制整行与右键重置均按新顺序生效', async () => {
    const writeText = vi.fn().mockResolvedValue(undefined);
    Object.defineProperty(navigator, 'clipboard', {
      value: { writeText },
      configurable: true
    });

    const result: QueryResult = {
      columns: ['id', 'status', 'amount'],
      rows: [
        [1, 'paid', 10],
        [2, 'failed', 20]
      ],
      affected_rows: 2,
      execution_time: 1
    };

    await act(async () => {
      root.render(<QueryResultScrollTable result={result} statementId="stmt-reorder" />);
    });

    const headers = [...container.querySelectorAll<HTMLTableCellElement>('thead th[data-col-orig-index]')];
    expect(headers).toHaveLength(3);
    headers.forEach((th, idx) => {
      vi.spyOn(th, 'getBoundingClientRect').mockReturnValue({
        left: idx * 100,
        right: (idx + 1) * 100,
        top: 0,
        bottom: 32,
        width: 100,
        height: 32,
        x: idx * 100,
        y: 0,
        toJSON: () => ({})
      });
    });

    // 把第 0 列（id）拖到第 1 列（status）右侧 -> [status, id, amount]
    await act(async () => {
      headers[0].dispatchEvent(new MouseEvent('mousedown', { bubbles: true, button: 0, clientX: 50, clientY: 16 }));
    });
    await act(async () => {
      window.dispatchEvent(new MouseEvent('mousemove', { bubbles: true, buttons: 1, clientX: 160, clientY: 16 }));
    });
    await act(async () => {
      window.dispatchEvent(new MouseEvent('mouseup', { bubbles: true, button: 0, clientX: 160, clientY: 16 }));
    });

    const reorderedCols = [...container.querySelectorAll<HTMLTableCellElement>('thead th[data-col-orig-index]')]
      .map((th) => th.dataset.colOrigIndex);
    expect(reorderedCols).toEqual(['1', '0', '2']);

    const firstRowCells = [...container.querySelectorAll('tbody tr')[0].querySelectorAll('td')]
      .map((td) => td.textContent?.trim());
    expect(firstRowCells).toEqual(['paid', '1', '10']);

    // 右键列头重置列顺序
    await act(async () => {
      container.querySelector('thead th[data-col-orig-index]')?.dispatchEvent(
        new MouseEvent('contextmenu', { bubbles: true, clientX: 12, clientY: 12 })
      );
    });
    const resetBtn = [...container.querySelectorAll<HTMLButtonElement>('div.fixed button')].find((b) => b.textContent === 'Reset order');
    if (!resetBtn) throw new Error('没有 Reset order 菜单项');
    await act(async () => {
      resetBtn.click();
    });
    const resetCols = [...container.querySelectorAll<HTMLTableCellElement>('thead th[data-col-orig-index]')]
      .map((th) => th.dataset.colOrigIndex);
    expect(resetCols).toEqual(['0', '1', '2']);
  });

  // H8 (C1)：同 statementId 改 SQL 重跑后（例如从 users 改成 orders），必须清空旧表暂存的
  // 待提交变更、编辑单元格与新增行表单，绝不能把表 A 的修改提交到表 B
  it('同 statementId 换新结果集时清空已暂存的变更与编辑表单', async () => {
    useQueryStore.setState({ connectionString: 'sqlite::memory:', connectionId: 'conn-1' });
    const usersResult: QueryResult = {
      columns: ['id', 'name'],
      rows: [[1, 'alice']],
      affected_rows: 1,
      execution_time: 2,
      tableColumns: [
        { name: 'id', data_type: 'integer', is_nullable: false, is_primary_key: true },
        { name: 'name', data_type: 'text', is_nullable: false, is_primary_key: false }
      ],
      editability: { editable: true, schema: null, table: 'users', keyColumns: ['id'] }
    };
    const ordersResult: QueryResult = {
      columns: ['id', 'total'],
      rows: [[10, 99]],
      affected_rows: 1,
      execution_time: 2,
      tableColumns: [
        { name: 'id', data_type: 'integer', is_nullable: false, is_primary_key: true },
        { name: 'total', data_type: 'integer', is_nullable: false, is_primary_key: false }
      ],
      editability: { editable: true, schema: null, table: 'orders', keyColumns: ['id'] }
    };

    await act(async () => {
      root.render(
        <QueryResultScrollTable
          result={usersResult}
          statementId="s-reused"
          resultSql="SELECT * FROM users"
        />
      );
    });

    // 暂存删除第 1 行并打开新增行表单
    const deleteBtn = container.querySelector<HTMLButtonElement>('tbody tr button.text-danger');
    if (!deleteBtn) throw new Error('没有行删除按钮');
    await act(async () => {
      deleteBtn.click();
    });
    const addRowBtn = [...container.querySelectorAll<HTMLButtonElement>('button')]
      .find((button) => button.textContent?.trim() === 'Add');
    if (!addRowBtn) throw new Error('没有 Add 按钮');
    await act(async () => {
      addRowBtn.click();
    });

    expect(container.textContent).toContain('1 pending change');

    // 同一个 statementId 换成 orders 表的新结果
    await act(async () => {
      root.render(
        <QueryResultScrollTable
          result={ordersResult}
          statementId="s-reused"
          resultSql="SELECT * FROM orders"
        />
      );
    });

    expect(container.textContent).not.toContain('pending change');
    expect(container.textContent).not.toContain('Review & commit');
    expect(container.textContent).not.toContain('Stage insert');
  });
});

describe('结果工具栏一键复制（CP3）', () => {
  const writeText = vi.fn();

  beforeEach(() => {
    writeText.mockReset();
    writeText.mockResolvedValue(undefined);
    Object.defineProperty(navigator, 'clipboard', {
      configurable: true,
      value: { writeText }
    });
  });

  const buttonByText = (text: string) => {
    const found = [...container.querySelectorAll<HTMLButtonElement>('button')]
      .find((button) => button.textContent?.trim() === text);
    if (!found) {
      throw new Error(`找不到按钮「${text}」`);
    }
    return found;
  };

  const openCopyMenu = async () => {
    const trigger = container.querySelector<HTMLButtonElement>('button[aria-label="More copy formats"]');
    if (!trigger) {
      throw new Error('找不到「More copy formats」下拉按钮');
    }
    await act(async () => {
      trigger.click();
    });
    const menu = document.querySelector<HTMLElement>('[role="menu"]');
    if (!menu) {
      throw new Error('下拉菜单未打开');
    }
    return menu;
  };

  it('跨分页一键复制全部已查出结果（30 行 > 默认每页 25 行），并尊重客户端排序', async () => {
    const rows = Array.from({ length: 30 }, (_, index) => [index + 1, `user_${index + 1}`]);
    await render({
      columns: ['id', 'name'],
      rows,
      affected_rows: 30,
      execution_time: 12
    });

    // 当前第 1 页只画 25 行
    expect(container.querySelectorAll('tbody tr')).toHaveLength(25);

    await act(async () => {
      buttonByText('Copy').click();
    });

    expect(writeText).toHaveBeenCalledTimes(1);
    const copied = writeText.mock.calls[0][0] as string;
    const lines = copied.split('\n');
    expect(lines).toHaveLength(31);
    expect(lines[0]).toBe('id\tname');
    expect(lines[1]).toBe('1\tuser_1');
    expect(lines[30]).toBe('30\tuser_30');
    expect(container.textContent).toContain('Copied 30 rows');

    // 点列头排序按钮两次（升序 -> 降序），再复制验证次序跟随排序
    const idSortBtn = container.querySelector<HTMLButtonElement>('thead th[data-col-orig-index="0"] button');
    if (!idSortBtn) throw new Error('找不到 id 列头排序按钮');
    await act(async () => {
      idSortBtn.click();
    });
    await act(async () => {
      idSortBtn.click();
    });

    await act(async () => {
      const copyBtn = [...container.querySelectorAll<HTMLButtonElement>('button')]
        .find((button) => button.textContent?.trim() === 'Copy' || button.textContent?.trim().startsWith('Copied '));
      copyBtn?.click();
    });

    const sortedLines = (writeText.mock.calls[1][0] as string).split('\n');
    expect(sortedLines[1]).toBe('30\tuser_30');
    expect(sortedLines[30]).toBe('1\tuser_1');
  });

  it('下拉菜单支持 JSON / Markdown / INSERT SQL，且无法识别来源表时隐藏 INSERT SQL', async () => {
    await render({
      columns: ['id', 'name'],
      rows: [[1, 'ada'], [2, 'bob|jr']],
      affected_rows: 2,
      execution_time: 4,
      editability: { editable: true, schema: null, table: 'users', keyColumns: ['id'] },
      tableColumns: [
        { name: 'id', data_type: 'int', is_nullable: false, is_primary_key: true },
        { name: 'name', data_type: 'varchar', is_nullable: false, is_primary_key: false }
      ]
    });

    let menu = await openCopyMenu();
    expect(menu.textContent).toContain('Copy all 2 rows');
    const items = [...menu.querySelectorAll<HTMLButtonElement>('[role="menuitem"]')]
      .map((btn) => btn.textContent?.trim());
    expect(items).toEqual(['TSV (with headers)', 'CSV (with headers)', 'JSON', 'Markdown table', 'INSERT SQL']);

    await act(async () => {
      [...menu.querySelectorAll<HTMLButtonElement>('[role="menuitem"]')]
        .find((btn) => btn.textContent?.trim() === 'JSON')?.click();
    });
    expect(JSON.parse(writeText.mock.calls[0][0] as string)).toEqual([
      { id: 1, name: 'ada' },
      { id: 2, name: 'bob|jr' }
    ]);

    menu = await openCopyMenu();
    await act(async () => {
      [...menu.querySelectorAll<HTMLButtonElement>('[role="menuitem"]')]
        .find((btn) => btn.textContent?.trim() === 'Markdown table')?.click();
    });
    expect(writeText.mock.calls[1][0]).toBe(
      '| id | name |\n| --- | --- |\n| 1 | ada |\n| 2 | bob\\|jr |'
    );

    menu = await openCopyMenu();
    await act(async () => {
      [...menu.querySelectorAll<HTMLButtonElement>('[role="menuitem"]')]
        .find((btn) => btn.textContent?.trim() === 'INSERT SQL')?.click();
    });
    expect(writeText.mock.calls[2][0] as string).toContain('INSERT INTO');
    expect(writeText.mock.calls[2][0] as string).toContain('users');

    // 复杂只读查询无法识别单表，不提供 INSERT SQL
    await render({
      columns: ['id', 'name'],
      rows: [[1, 'ada']],
      affected_rows: 1,
      execution_time: 4,
      editability: { editable: false, reason: 'complex-query' }
    });
    menu = await openCopyMenu();
    const readOnlyItems = [...menu.querySelectorAll<HTMLButtonElement>('[role="menuitem"]')]
      .map((btn) => btn.textContent?.trim());
    expect(readOnlyItems).not.toContain('INSERT SQL');

    // Esc 关闭下拉菜单并将焦点交回触发按钮
    await act(async () => {
      menu.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true }));
    });
    expect(document.querySelector('[role="menu"]')).toBeNull();
    const trigger = container.querySelector<HTMLButtonElement>('button[aria-label="More copy formats"]');
    expect(document.activeElement).toBe(trigger);
  });

  it('超过 10,000 行上限时拦截并展示错误横幅，不写入剪贴板', async () => {
    const oversized = Array.from({ length: 10_001 }, (_, i) => [i]);
    await render({
      columns: ['id'],
      rows: oversized,
      affected_rows: 10_001,
      execution_time: 20
    });

    await act(async () => {
      buttonByText('Copy').click();
    });

    expect(writeText).not.toHaveBeenCalled();
    expect(container.textContent).toContain('exceeds the');
  });

  it('列宽可自由拖动与双击展开长字段，且不触发列重排或尾列越界', async () => {
    const longUrl = 'https://t.weviva.com.cn:14021/weviva-app/profile/upload/2026/12/15/long-photo-asset.jpg';
    await render({
      columns: ['user_id', 'file_url', 'file_path'],
      rows: [['52bcfb965db69212166dae7b9919b123', longUrl, '/home/appuser/deploy/profile/upload/2026/a.jpg']],
      affected_rows: 1,
      execution_time: 8,
      editability: { editable: false, reason: 'complex-query' }
    });

    const cols = () => [...container.querySelectorAll<HTMLTableColElement>('colgroup col')];
    const handles = container.querySelectorAll<HTMLElement>('thead [role="separator"]');
    expect(handles.length).toBe(3);

    // 只读结果最后一列的把手贴内侧，避免向右探出表格右边界
    expect(handles[0].className).toContain('translate-x-1/2');
    expect(handles[2].className).not.toContain('translate-x-1/2');

    // 拖动第 2 列（file_url）变宽 240px，列顺序不被误改成重排
    const initialUrlWidth = Number.parseInt(cols()[1].style.width, 10);
    expect(initialUrlWidth).toBe(360);
    const EventCtor = typeof PointerEvent === 'function' ? PointerEvent : MouseEvent;

    await act(async () => {
      handles[1].dispatchEvent(new EventCtor('pointerdown', { bubbles: true, cancelable: true, button: 0, clientX: 400 }));
      handles[1].dispatchEvent(new MouseEvent('mousedown', { bubbles: true, cancelable: true, button: 0, clientX: 400 }));
      window.dispatchEvent(new EventCtor('pointermove', { bubbles: true, clientX: 640 }));
      window.dispatchEvent(new EventCtor('pointerup', { bubbles: true, clientX: 640 }));
    });

    expect(Number.parseInt(cols()[1].style.width, 10)).toBe(initialUrlWidth + 240);
    const colOrder = [...container.querySelectorAll<HTMLTableCellElement>('thead th[data-col-orig-index]')]
      .map((th) => th.dataset.colOrigIndex);
    expect(colOrder).toEqual(['0', '1', '2']);

    // 双击被截断的长列（file_url）展开至完整内容宽，再双击恢复 360px
    await act(async () => {
      handles[1].dispatchEvent(new MouseEvent('dblclick', { bubbles: true, cancelable: true }));
    });
    const autoExpanded = Number.parseInt(cols()[1].style.width, 10);
    expect(autoExpanded).toBeGreaterThan(360);

    await act(async () => {
      handles[1].dispatchEvent(new MouseEvent('dblclick', { bubbles: true, cancelable: true }));
    });
    expect(Number.parseInt(cols()[1].style.width, 10)).toBe(360);
  });
});
