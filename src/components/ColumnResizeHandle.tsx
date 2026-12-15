import { clsx } from 'clsx';
import { useLanguageStore } from '../stores/languageStore';

interface ColumnResizeHandleProps {
  active: boolean;
  /** 最后一列贴内侧放，避免向右探出表格右边界造成多余横向滚动条或被滚动容器裁切 */
  edge?: 'center' | 'inside';
  onPointerDown: (event: React.PointerEvent<HTMLSpanElement>) => void;
  onDoubleClick: () => void;
}

/**
 * 列边界上的拖动把手。
 *
 * 命中区域设为 12px 且阻止 `mousedown` 冒泡到列头重排，表头内常驻一道细竖线提示边界，
 * 悬停或拖动时加粗高亮为强调色，确保在 macOS WKWebView 下清晰可见且不易误触列重排。
 */
export function ColumnResizeHandle({
  active,
  edge = 'center',
  onPointerDown,
  onDoubleClick
}: ColumnResizeHandleProps) {
  const t = useLanguageStore((state) => state.t);
  const inside = edge === 'inside';
  return (
    <span
      role="separator"
      aria-orientation="vertical"
      aria-label={t('grid.resizeColumn')}
      title={t('grid.resizeColumnTitle')}
      onPointerDown={onPointerDown}
      onMouseDown={(event) => event.stopPropagation()}
      onDoubleClick={(event) => {
        event.stopPropagation();
        onDoubleClick();
      }}
      onClick={(event) => event.stopPropagation()}
      className={clsx(
        'group/resize absolute right-0 top-0 z-20 h-full w-3 touch-none cursor-col-resize select-none',
        !inside && 'translate-x-1/2',
        'after:pointer-events-none after:absolute after:transition-colors',
        inside ? 'after:right-0.5' : 'after:left-1/2 after:-translate-x-1/2',
        active
          ? 'after:inset-y-0 after:w-0.5 after:bg-accent'
          : 'after:inset-y-1.5 after:w-px after:bg-line-strong/80 hover:after:inset-y-0 hover:after:w-0.5 hover:after:bg-accent'
      )}
    />
  );
}
