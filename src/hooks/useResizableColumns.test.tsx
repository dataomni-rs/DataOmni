/**
 * @vitest-environment happy-dom
 */
import { act } from 'react';
import { createRoot, type Root } from 'react-dom/client';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import type { SerializedResultValue } from '../contracts/resultSet';
import { ColumnResizeHandle } from '../components/ColumnResizeHandle';
import { DRAG_MAX_WIDTH, DRAG_MIN_WIDTH, useResizableColumns } from './useResizableColumns';

(globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true;

function Harness({
  columns,
  rows,
  onHeaderClick
}: {
  columns: readonly string[];
  rows: readonly (readonly SerializedResultValue[])[];
  onHeaderClick?: () => void;
}) {
  const { widths, totalWidth, startResize, autoFitColumn, resizingIndex } = useResizableColumns(
    columns,
    rows
  );
  return (
    <div data-testid="total-width" data-total={totalWidth}>
      {columns.map((column, index) => (
        <div
          key={`${column}-${index}`}
          data-testid={`col-${index}`}
          data-width={widths[index]}
          data-resizing={resizingIndex === index ? 'true' : 'false'}
          onClick={onHeaderClick}
        >
          <span>{column}</span>
          <ColumnResizeHandle
            active={resizingIndex === index}
            edge={index === columns.length - 1 ? 'inside' : 'center'}
            onPointerDown={(event) => startResize(index, event)}
            onDoubleClick={() => autoFitColumn(index)}
          />
        </div>
      ))}
    </div>
  );
}

describe('useResizableColumns & ColumnResizeHandle', () => {
  let container: HTMLDivElement;
  let root: Root;

  beforeEach(() => {
    container = document.createElement('div');
    document.body.appendChild(container);
    root = createRoot(container);
  });

  afterEach(() => {
    act(() => {
      root.unmount();
    });
    container.remove();
    document.body.style.cursor = '';
    document.body.style.userSelect = '';
    vi.useRealTimers();
  });

  const dispatchPointer = (
    target: EventTarget,
    type: string,
    init: { button?: number; clientX?: number; pointerId?: number } = {}
  ) => {
    const EventCtor = typeof PointerEvent === 'function' ? PointerEvent : MouseEvent;
    target.dispatchEvent(
      new EventCtor(type, {
        bubbles: true,
        cancelable: true,
        button: init.button ?? 0,
        clientX: init.clientX ?? 0,
        ...(typeof PointerEvent === 'function' ? { pointerId: init.pointerId ?? 1 } : {})
      })
    );
  };

  it('supports dragging wider up to DRAG_MAX_WIDTH and narrowing down to DRAG_MIN_WIDTH', () => {
    act(() => {
      root.render(
        <Harness
          columns={['user_id', 'file_url']}
          rows={[['u1', 'https://example.com/path']]}
        />
      );
    });

    const handles = container.querySelectorAll<HTMLElement>('[role="separator"]');
    const col1 = container.querySelector<HTMLElement>('[data-testid="col-1"]')!;
    const initialWidth = Number(col1.dataset.width);

    act(() => {
      dispatchPointer(handles[1], 'pointerdown', { button: 0, clientX: 200, pointerId: 1 });
    });
    expect(col1.dataset.resizing).toBe('true');
    expect(document.body.style.cursor).toBe('col-resize');

    act(() => {
      dispatchPointer(window, 'pointermove', { clientX: 520, pointerId: 1 });
    });
    expect(Number(col1.dataset.width)).toBe(initialWidth + 320);

    act(() => {
      dispatchPointer(window, 'pointermove', { clientX: 5000, pointerId: 1 });
    });
    expect(Number(col1.dataset.width)).toBe(DRAG_MAX_WIDTH);
    expect(DRAG_MAX_WIDTH).toBeGreaterThanOrEqual(2400);

    act(() => {
      dispatchPointer(window, 'pointermove', { clientX: -1000, pointerId: 1 });
    });
    expect(Number(col1.dataset.width)).toBe(DRAG_MIN_WIDTH);

    act(() => {
      dispatchPointer(window, 'pointerup', { clientX: -1000, pointerId: 1 });
    });
    expect(col1.dataset.resizing).toBe('false');
    expect(document.body.style.cursor).toBe('');
  });

  it('ignores non-primary mouse buttons and stops mousedown propagation to header reorder', () => {
    const onMouseDown = vi.fn();
    act(() => {
      root.render(
        <div onMouseDown={onMouseDown}>
          <Harness columns={['a', 'b']} rows={[['1', '2']]} />
        </div>
      );
    });

    const handle = container.querySelector<HTMLElement>('[role="separator"]')!;
    act(() => {
      handle.dispatchEvent(new MouseEvent('mousedown', { bubbles: true, cancelable: true, button: 0 }));
    });
    expect(onMouseDown).not.toHaveBeenCalled();

    act(() => {
      dispatchPointer(handle, 'pointerdown', { button: 2, clientX: 100 });
    });
    expect(container.querySelector<HTMLElement>('[data-testid="col-0"]')!.dataset.resizing).toBe('false');
  });

  it('cancels drag on Escape and restores previous width', () => {
    act(() => {
      root.render(<Harness columns={['file_url']} rows={[['short']]} />);
    });
    const handle = container.querySelector<HTMLElement>('[role="separator"]')!;
    const col0 = container.querySelector<HTMLElement>('[data-testid="col-0"]')!;
    const initialWidth = Number(col0.dataset.width);

    act(() => {
      dispatchPointer(handle, 'pointerdown', { button: 0, clientX: 100 });
      dispatchPointer(window, 'pointermove', { clientX: 400 });
    });
    expect(Number(col0.dataset.width)).toBe(initialWidth + 300);

    act(() => {
      window.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true }));
    });
    expect(col0.dataset.resizing).toBe('false');
    expect(Number(col0.dataset.width)).toBe(initialWidth);
    expect(document.body.style.cursor).toBe('');
  });

  it('suppresses the synthetic click immediately following a real drag', () => {
    vi.useFakeTimers();
    const onHeaderClick = vi.fn();
    act(() => {
      root.render(<Harness columns={['a']} rows={[['1']]} onHeaderClick={onHeaderClick} />);
    });

    const handle = container.querySelector<HTMLElement>('[role="separator"]')!;
    const col0 = container.querySelector<HTMLElement>('[data-testid="col-0"]')!;

    act(() => {
      dispatchPointer(handle, 'pointerdown', { button: 0, clientX: 100 });
      dispatchPointer(window, 'pointermove', { clientX: 180 });
      dispatchPointer(window, 'pointerup', { clientX: 180 });
    });

    act(() => {
      col0.dispatchEvent(new MouseEvent('click', { bubbles: true, cancelable: true }));
    });
    expect(onHeaderClick).not.toHaveBeenCalled();

    act(() => {
      vi.runAllTimers();
    });
    act(() => {
      col0.dispatchEvent(new MouseEvent('click', { bubbles: true, cancelable: true }));
    });
    expect(onHeaderClick).toHaveBeenCalledTimes(1);
  });

  it('expands a truncated long column to full content on double-click and resets on second double-click', () => {
    const longUrl = 'https://t.weviva.com.cn:14021/weviva-app/profile/upload/2026/12/15/long-asset-identifier-001.png';
    act(() => {
      root.render(<Harness columns={['file_url']} rows={[[longUrl]]} />);
    });

    const handle = container.querySelector<HTMLElement>('[role="separator"]')!;
    const col0 = container.querySelector<HTMLElement>('[data-testid="col-0"]')!;
    expect(Number(col0.dataset.width)).toBe(360);

    act(() => {
      handle.dispatchEvent(new MouseEvent('dblclick', { bubbles: true, cancelable: true }));
    });
    const expanded = Number(col0.dataset.width);
    expect(expanded).toBeGreaterThan(360);

    act(() => {
      handle.dispatchEvent(new MouseEvent('dblclick', { bubbles: true, cancelable: true }));
    });
    expect(Number(col0.dataset.width)).toBe(360);
  });

  it('resizes duplicate-named columns independently', () => {
    act(() => {
      root.render(<Harness columns={['id', 'id']} rows={[['1', '2']]} />);
    });

    const handles = container.querySelectorAll<HTMLElement>('[role="separator"]');
    const col0 = container.querySelector<HTMLElement>('[data-testid="col-0"]')!;
    const col1 = container.querySelector<HTMLElement>('[data-testid="col-1"]')!;
    const initial0 = Number(col0.dataset.width);
    const initial1 = Number(col1.dataset.width);

    act(() => {
      dispatchPointer(handles[0], 'pointerdown', { button: 0, clientX: 100 });
      dispatchPointer(window, 'pointermove', { clientX: 300 });
      dispatchPointer(window, 'pointerup', { clientX: 300 });
    });

    expect(Number(col0.dataset.width)).toBe(initial0 + 200);
    expect(Number(col1.dataset.width)).toBe(initial1);
  });
});
