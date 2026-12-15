import { useCallback, useEffect, useId, useLayoutEffect, useRef, useState } from 'react';
import { createPortal } from 'react-dom';
import clsx from 'clsx';
import { Check, ChevronDown, Copy } from 'lucide-react';
import type { SerializedResultValue } from '../contracts/resultSet';
import { useLanguageStore } from '../stores/languageStore';
import {
  clipboardPresetOptions,
  prepareClipboardExport,
  type ClipboardCopyPreset,
  type ClipboardSqlContext
} from '../utils/clipboardExport';
import { describeError } from '../utils/describeError';
import { formatBytes } from '../utils/formatBytes';
import { MENU_VIEWPORT_MARGIN, clampMenuPosition } from '../utils/menuPosition';
import { isImeKeyEvent } from '../utils/shortcuts';

export interface ResultCopyButtonProps {
  columns: readonly string[];
  rows: ReadonlyArray<readonly SerializedResultValue[]>;
  disabled?: boolean;
  /** 主按钮的完整悬停说明 */
  primaryTitle: string;
  /** 下拉菜单顶部的范围说明（明确告知复制的是全部已加载行还是当前页） */
  scopeLabel: string;
  /** 复制成功后主按钮上短暂显示的文案，默认「已复制 N 行」 */
  formatCopiedBrief?: (rows: number) => string;
  /** 可识别目标表时传入，用于开放下拉菜单里的 INSERT SQL */
  sqlContext?: ClipboardSqlContext;
  /** 上报或清空复制错误，由外层网格错误横幅统一展示 */
  onError: (message: string | null) => void;
}

const FEEDBACK_MS = 2000;
const MENU_GAP = 4;

/**
 * 结果工具栏的「复制」分割按钮（供查询结果网格与表数据网格共用）：
 * - 主按钮一键复制 TSV（含列名），原地短暂反馈行数；
 * - 旁侧下拉以 Portal + 视口边界夹紧渲染，避免被表格卡片的 `overflow-clip` 裁切。
 */
export function ResultCopyButton({
  columns,
  rows,
  disabled = false,
  primaryTitle,
  scopeLabel,
  formatCopiedBrief,
  sqlContext,
  onError
}: ResultCopyButtonProps) {
  const t = useLanguageStore((state) => state.t);
  const triggerId = useId();
  const menuId = useId();
  const groupRef = useRef<HTMLDivElement>(null);
  const triggerRef = useRef<HTMLButtonElement>(null);
  const menuRef = useRef<HTMLDivElement>(null);
  const timerRef = useRef<number | null>(null);
  const enterOnOpenRef = useRef(false);
  const lastAnnouncementRef = useRef('');

  const [open, setOpen] = useState(false);
  const [menuPosition, setMenuPosition] = useState<{ left: number; top: number }>({ left: 0, top: 0 });
  const [copiedRows, setCopiedRows] = useState<number | null>(null);
  const [announcement, setAnnouncement] = useState('');

  const isDisabled = disabled || columns.length === 0 || rows.length === 0;
  const hasSqlTable = Boolean(sqlContext && sqlContext.tableName.trim().length > 0);

  const closeMenu = useCallback((restoreFocus = false) => {
    setOpen(false);
    if (restoreFocus) {
      triggerRef.current?.focus();
    }
  }, []);

  useEffect(() => () => {
    if (timerRef.current !== null) {
      window.clearTimeout(timerRef.current);
    }
  }, []);

  useLayoutEffect(() => {
    if (!open) {
      return;
    }
    const group = groupRef.current;
    const menu = menuRef.current;
    if (!group || !menu) {
      return;
    }

    const groupRect = group.getBoundingClientRect();
    const menuRect = menu.getBoundingClientRect();
    const viewport = { width: window.innerWidth, height: window.innerHeight };

    const preferredLeft = groupRect.right - menuRect.width;
    const belowTop = groupRect.bottom + MENU_GAP;
    const aboveTop = groupRect.top - MENU_GAP - menuRect.height;
    const shouldFlipUp =
      belowTop + menuRect.height + MENU_VIEWPORT_MARGIN > viewport.height
      && aboveTop >= MENU_VIEWPORT_MARGIN;

    setMenuPosition(
      clampMenuPosition(
        { x: preferredLeft, y: shouldFlipUp ? aboveTop : belowTop },
        { width: menuRect.width, height: menuRect.height },
        viewport
      )
    );

    if (enterOnOpenRef.current) {
      enterOnOpenRef.current = false;
      const firstItem = menu.querySelector<HTMLButtonElement>('button[role="menuitem"]:not(:disabled)');
      firstItem?.focus({ preventScroll: true });
    }
  }, [open, hasSqlTable]);

  useEffect(() => {
    if (!open) {
      return;
    }

    const onMouseDown = (event: MouseEvent) => {
      const target = event.target as Node;
      if (!groupRef.current?.contains(target) && !menuRef.current?.contains(target)) {
        closeMenu(false);
      }
    };
    const onFocusIn = (event: FocusEvent) => {
      const target = event.target as Node;
      if (!groupRef.current?.contains(target) && !menuRef.current?.contains(target)) {
        closeMenu(false);
      }
    };
    const onDismiss = () => closeMenu(false);

    document.addEventListener('mousedown', onMouseDown);
    document.addEventListener('focusin', onFocusIn);
    window.addEventListener('scroll', onDismiss, true);
    window.addEventListener('resize', onDismiss);
    return () => {
      document.removeEventListener('mousedown', onMouseDown);
      document.removeEventListener('focusin', onFocusIn);
      window.removeEventListener('scroll', onDismiss, true);
      window.removeEventListener('resize', onDismiss);
    };
  }, [open, closeMenu]);

  const runCopy = async (preset: ClipboardCopyPreset) => {
    closeMenu(false);
    if (isDisabled) {
      return;
    }

    const prepared = prepareClipboardExport(
      columns,
      rows,
      clipboardPresetOptions(preset, sqlContext)
    );

    if (!prepared.ok) {
      if (prepared.reason === 'too_many_rows') {
        onError(t('export.copyTooManyRows', { count: prepared.rows, limit: prepared.maxRows }));
      } else if (prepared.reason === 'too_large') {
        onError(
          t('export.copyTooLarge', {
            size: formatBytes(prepared.bytes),
            limit: formatBytes(prepared.maxBytes)
          })
        );
      } else if (prepared.reason === 'missing_sql_table') {
        onError(t('export.sqlTableMissing'));
      } else {
        onError(t('export.previewEmpty'));
      }
      return;
    }

    try {
      if (!navigator.clipboard?.writeText) {
        throw new Error(t('export.copyFailed'));
      }
      await navigator.clipboard.writeText(prepared.text);
      onError(null);
      setCopiedRows(prepared.rows);

      // VoiceOver 会跳过与上一次完全相同的 live region 文本，追加不换行空格确保连续复制也会播报
      let spoken = t('export.copiedRows', {
        count: prepared.rows,
        size: formatBytes(prepared.bytes)
      });
      if (spoken === lastAnnouncementRef.current) {
        spoken += '\u00A0';
      }
      lastAnnouncementRef.current = spoken;
      setAnnouncement(spoken);

      if (timerRef.current !== null) {
        window.clearTimeout(timerRef.current);
      }
      timerRef.current = window.setTimeout(() => {
        setCopiedRows(null);
        setAnnouncement('');
        timerRef.current = null;
      }, FEEDBACK_MS);
    } catch (err) {
      onError(describeError(err, t('export.copyFailed')));
    }
  };

  const handleTriggerKeyDown = (event: React.KeyboardEvent<HTMLButtonElement>) => {
    if (isImeKeyEvent(event.nativeEvent)) {
      return;
    }
    if (event.key === 'ArrowDown') {
      event.preventDefault();
      if (!open) {
        enterOnOpenRef.current = true;
        setOpen(true);
      } else {
        menuRef.current?.querySelector<HTMLButtonElement>('button[role="menuitem"]:not(:disabled)')?.focus();
      }
    } else if ((event.key === 'Enter' || event.key === ' ') && !open) {
      enterOnOpenRef.current = true;
    } else if (event.key === 'Escape' && open) {
      event.preventDefault();
      closeMenu(true);
    }
  };

  const handleMenuKeyDown = (event: React.KeyboardEvent<HTMLDivElement>) => {
    if (isImeKeyEvent(event.nativeEvent)) {
      return;
    }
    if (event.key === 'Escape') {
      event.preventDefault();
      event.stopPropagation();
      closeMenu(true);
      return;
    }
    if (event.key === 'Tab') {
      closeMenu(false);
      return;
    }
    if (!['ArrowDown', 'ArrowUp', 'Home', 'End'].includes(event.key)) {
      return;
    }
    const items = [...(menuRef.current?.querySelectorAll<HTMLButtonElement>('button[role="menuitem"]:not(:disabled)') ?? [])];
    if (items.length === 0) {
      return;
    }
    const current = items.indexOf(document.activeElement as HTMLButtonElement);
    const next = event.key === 'Home'
      ? 0
      : event.key === 'End'
        ? items.length - 1
        : current < 0
          ? 0
          : (current + (event.key === 'ArrowUp' ? -1 : 1) + items.length) % items.length;
    event.preventDefault();
    items[next]?.focus({ preventScroll: true });
  };

  const primaryLabel = copiedRows !== null
    ? (formatCopiedBrief ? formatCopiedBrief(copiedRows) : t('result.copiedBrief', { count: copiedRows }))
    : t('result.copy');

  const menuItems: Array<{ preset: ClipboardCopyPreset; label: string }> = [
    { preset: 'tsv', label: t('result.copyFormat.tsv') },
    { preset: 'csv', label: t('result.copyFormat.csv') },
    { preset: 'json', label: t('result.copyFormat.json') },
    { preset: 'markdown', label: t('result.copyFormat.markdown') },
    ...(hasSqlTable ? [{ preset: 'sql' as const, label: t('result.copyFormat.sql') }] : [])
  ];

  return (
    <div
      ref={groupRef}
      className={clsx(
        'inline-flex shrink-0 items-stretch rounded-control border border-line-strong text-sm text-fg',
        isDisabled && 'opacity-50'
      )}
    >
      <button
        type="button"
        onClick={() => void runCopy('tsv')}
        disabled={isDisabled}
        title={primaryTitle}
        className="flex items-center gap-1 rounded-l-control px-2.5 py-1.5 whitespace-nowrap hover:bg-surface-hover transition-colors disabled:hover:bg-transparent"
      >
        {copiedRows !== null ? (
          <Check size={14} aria-hidden="true" className="shrink-0 text-success" />
        ) : (
          <Copy size={14} aria-hidden="true" className="shrink-0" />
        )}
        <span>{primaryLabel}</span>
      </button>

      <button
        id={triggerId}
        ref={triggerRef}
        type="button"
        disabled={isDisabled}
        aria-label={t('result.copyMoreFormats')}
        aria-haspopup="menu"
        aria-expanded={open}
        aria-controls={open ? menuId : undefined}
        title={t('result.copyMoreFormats')}
        onClick={() => setOpen((current) => !current)}
        onKeyDown={handleTriggerKeyDown}
        className={clsx(
          'flex min-w-[24px] items-center justify-center rounded-r-control border-l border-line-strong px-1.5 py-1.5 hover:bg-surface-hover transition-colors disabled:hover:bg-transparent',
          open && 'bg-surface-hover'
        )}
      >
        <ChevronDown size={13} aria-hidden="true" />
      </button>

      <span className="sr-only" role="status" aria-live="polite">
        {announcement}
      </span>

      {open && typeof document !== 'undefined' && createPortal(
        <div
          id={menuId}
          ref={menuRef}
          role="menu"
          aria-labelledby={triggerId}
          style={{ left: `${menuPosition.left}px`, top: `${menuPosition.top}px` }}
          onKeyDown={handleMenuKeyDown}
          className="fixed z-40 min-w-44 rounded-control border border-line-strong bg-surface py-1 shadow-lg"
        >
          <div className="border-b border-line px-3 py-1 text-[11px] text-fg-subtle">
            {scopeLabel}
          </div>
          {menuItems.map((item) => (
            <button
              key={item.preset}
              type="button"
              role="menuitem"
              onClick={() => void runCopy(item.preset)}
              className="flex w-full items-center px-3 py-1.5 text-left text-xs text-fg hover:bg-surface-hover focus-visible:bg-surface-hover focus-visible:outline-2 focus-visible:-outline-offset-2 focus-visible:outline-accent"
            >
              {item.label}
            </button>
          ))}
        </div>,
        document.body
      )}
    </div>
  );
}
