import { useCallback, useEffect, useMemo, useRef, useState } from 'react';
import type { SerializedResultValue } from '../contracts/resultSet';
import {
  clampColumnWidth,
  columnWidthKeys,
  measureAutoFitColumnWidth,
  measureColumnAlignments,
  measureColumnWidths,
  nextAutoFitWidth,
  type ColumnAlignment
} from '../utils/columnWidths';
import { isImeKeyEvent } from '../utils/shortcuts';

/** 拖动时允许比自动估算的上限更宽：长 URL、路径、JSON 等用户明确要展开看全 */
export const DRAG_MAX_WIDTH = 2400;
export const DRAG_MIN_WIDTH = 48;
const DRAG_MOVE_CLICK_SUPPRESS_PX = 2;
const NO_BADGES: readonly number[] = [];

export interface ResizableColumns {
  /** 与 columns 一一对应的像素宽度 */
  widths: number[];
  /** 与 columns 一一对应的对齐方式；数值列右对齐 */
  alignments: ColumnAlignment[];
  totalWidth: number;
  /** 按下列边界时调用，接管后续的指针移动 */
  startResize: (index: number, event: React.PointerEvent<HTMLElement>) => void;
  /** 双击列边界：被截断的长列展开到内容完整宽，再次双击或普通列恢复默认估算 */
  autoFitColumn: (index: number) => void;
  /** 正在拖动的列下标，用于高亮那根分隔线 */
  resizingIndex: number | null;
}

/**
 * 列宽：默认按内容估算，允许拖动覆盖。
 *
 * 手动宽度按去重后的列名记录而不是裸下标——同一张表翻页、重新查询后列名不变，
 * 用户调好的宽度不该被重置；同名列则按序号区分互不干扰；整组列名变了（换了一条 SQL）
 * 就说明是另一份结果，旧宽度不再适用。
 */
export function useResizableColumns(
  columns: readonly string[],
  rows: readonly (readonly SerializedResultValue[])[],
  /** 各列表头徽标的宽度，见 `headerBadgeWidth` */
  headerBadges: readonly number[] = NO_BADGES
): ResizableColumns {
  const [overrides, setOverrides] = useState<Record<string, number>>({});
  const [resizingIndex, setResizingIndex] = useState<number | null>(null);

  const columnsKey = columns.join('\u0000');
  const widthKeys = useMemo(
    () => columnWidthKeys(columns),
    // eslint-disable-next-line react-hooks/exhaustive-deps
    [columnsKey]
  );
  const alignments = useMemo(
    () => measureColumnAlignments(columns, rows),
    // eslint-disable-next-line react-hooks/exhaustive-deps
    [columnsKey, rows]
  );
  const badgesKey = headerBadges.join(',');
  const measured = useMemo(
    () => measureColumnWidths(columns, rows, { headerBadges }),
    // columnsKey 而不是 columns：数组每次渲染都是新引用，直接依赖会每帧重算
    // eslint-disable-next-line react-hooks/exhaustive-deps
    [columnsKey, badgesKey, rows]
  );

  // 换了一组列就是另一份结果，手动宽度不再适用
  useEffect(() => {
    setOverrides({});
  }, [columnsKey]);

  const widths = columns.map(
    (_column, index) => overrides[widthKeys[index] ?? ''] ?? measured[index] ?? DRAG_MIN_WIDTH
  );

  // 拖动过程中不经 React 状态，避免每次指针移动都重渲染多余监听
  const dragRef = useRef<{
    key: string;
    startX: number;
    startWidth: number;
    previousOverride: number | undefined;
    moved: boolean;
  } | null>(null);
  const detachRef = useRef<(() => void) | null>(null);

  const startResize = useCallback((index: number, event: React.PointerEvent<HTMLElement>) => {
    if (event.button !== 0) {
      return;
    }
    const key = widthKeys[index];
    if (key === undefined) {
      return;
    }

    event.preventDefault();
    event.stopPropagation();

    detachRef.current?.();

    const captureTarget = event.currentTarget;
    const pointerId = event.pointerId;
    try {
      captureTarget.setPointerCapture?.(pointerId);
    } catch {
      // 合成事件或测试环境下无活跃 pointerId 时静默回落到 window 监听
    }

    const previousCursor = document.body.style.cursor;
    const previousUserSelect = document.body.style.userSelect;
    document.body.style.cursor = 'col-resize';
    document.body.style.userSelect = 'none';

    dragRef.current = {
      key,
      startX: event.clientX,
      startWidth: widths[index],
      previousOverride: overrides[key],
      moved: false
    };

    const suppressNextClick = () => {
      const stopClick = (clickEvent: MouseEvent) => {
        clickEvent.preventDefault();
        clickEvent.stopPropagation();
        window.removeEventListener('click', stopClick, true);
        clearTimeout(timer);
      };
      window.addEventListener('click', stopClick, true);
      const timer = setTimeout(() => {
        window.removeEventListener('click', stopClick, true);
      }, 0);
    };

    const handleMove = (moveEvent: PointerEvent) => {
      const drag = dragRef.current;
      if (!drag) {
        return;
      }

      const deltaX = moveEvent.clientX - drag.startX;
      if (!drag.moved && Math.abs(deltaX) >= DRAG_MOVE_CLICK_SUPPRESS_PX) {
        drag.moved = true;
      }

      setOverrides((previous) => ({
        ...previous,
        [drag.key]: clampColumnWidth(drag.startWidth + deltaX, {
          minWidth: DRAG_MIN_WIDTH,
          maxWidth: DRAG_MAX_WIDTH
        })
      }));
    };

    const detach = () => {
      window.removeEventListener('pointermove', handleMove);
      window.removeEventListener('pointerup', handleUp);
      window.removeEventListener('pointercancel', handleUp);
      window.removeEventListener('blur', handleUp);
      window.removeEventListener('keydown', handleKeyDown);
      try {
        if (captureTarget.hasPointerCapture?.(pointerId)) {
          captureTarget.releasePointerCapture(pointerId);
        }
      } catch {
        // 节点已卸载时忽略
      }
      document.body.style.cursor = previousCursor;
      document.body.style.userSelect = previousUserSelect;
      detachRef.current = null;
      dragRef.current = null;
      setResizingIndex(null);
    };

    function handleUp() {
      const shouldSuppressClick = dragRef.current?.moved ?? false;
      detach();
      if (shouldSuppressClick) {
        suppressNextClick();
      }
    }

    function handleKeyDown(keyEvent: KeyboardEvent) {
      if (keyEvent.key !== 'Escape' || isImeKeyEvent(keyEvent)) {
        return;
      }
      const drag = dragRef.current;
      detach();
      if (!drag) {
        return;
      }
      setOverrides((previous) => {
        const next = { ...previous };
        if (drag.previousOverride === undefined) {
          delete next[drag.key];
        } else {
          next[drag.key] = drag.previousOverride;
        }
        return next;
      });
    }

    // 就地挂监听，而不是交给一个依赖 resizingIndex 的 effect：那样监听要等
    // 下一次渲染才挂上，pointerdown 之后、重渲染之前的移动会被整个丢掉。
    window.addEventListener('pointermove', handleMove);
    window.addEventListener('pointerup', handleUp);
    window.addEventListener('pointercancel', handleUp);
    window.addEventListener('blur', handleUp);
    window.addEventListener('keydown', handleKeyDown);
    detachRef.current = detach;

    setResizingIndex(index);
  }, [overrides, widthKeys, widths]);

  // 拖动中卸载（比如切走标签）时不留下悬空的窗口监听和光标锁
  useEffect(() => () => detachRef.current?.(), []);

  const autoFitColumn = useCallback((index: number) => {
    const column = columns[index];
    const key = widthKeys[index];
    if (column === undefined || key === undefined) {
      return;
    }

    const defaultWidth = measured[index] ?? DRAG_MIN_WIDTH;
    const fullFitWidth = measureAutoFitColumnWidth(column, rows, index, {
      minWidth: DRAG_MIN_WIDTH,
      maxWidth: DRAG_MAX_WIDTH,
      headerBadge: headerBadges[index] ?? 0
    });

    setOverrides((previous) => {
      const hasOverride = key in previous;
      const currentWidth = previous[key] ?? defaultWidth;
      const nextWidth = nextAutoFitWidth({
        currentWidth,
        defaultWidth,
        fullFitWidth,
        hasOverride
      });
      if (nextWidth === undefined) {
        return previous;
      }
      if (nextWidth === null) {
        if (!hasOverride) {
          return previous;
        }
        const next = { ...previous };
        delete next[key];
        return next;
      }
      return {
        ...previous,
        [key]: nextWidth
      };
    });
  }, [columns, headerBadges, measured, rows, widthKeys]);

  return {
    widths,
    alignments,
    totalWidth: widths.reduce((sum, width) => sum + width, 0),
    startResize,
    autoFitColumn,
    resizingIndex
  };
}
