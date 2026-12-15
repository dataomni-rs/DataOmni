import type { SqlDialect } from '../contracts/queryExecution';
import type { SerializedResultValue } from '../contracts/resultSet';
import {
  DEFAULT_EXPORT_OPTIONS,
  serializeExport,
  type ExportFormat,
  type ExportOptions
} from './exportResult';
import { isTaggedResultValue } from './resultValues';

/**
 * 剪贴板护栏（见 TODOs CP0 实测）：
 * - 10,000 行宽表序列化中位数 < 15ms，覆盖默认 1,000 行查询上限 10 倍，并在序列化前即拦截超大数据；
 * - 5 MiB 放行 10,000 行常规 TSV/CSV/Markdown 与窄表全格式，拦截膨胀至 6–7 MiB 的宽表 JSON/SQL 或大 BLOB。
 */
export const MAX_CLIPBOARD_ROWS = 10_000;
export const MAX_CLIPBOARD_BYTES = 5 * 1024 * 1024;

export type ClipboardExportFormat = ExportFormat | 'markdown';
export type ClipboardCopyPreset = 'tsv' | 'csv' | 'json' | 'markdown' | 'sql';

export interface ClipboardExportOptions extends Omit<ExportOptions, 'format'> {
  format: ClipboardExportFormat;
}

export interface ClipboardSqlContext {
  tableName: string;
  dialect?: SqlDialect;
  computedColumns?: readonly string[];
  identityColumns?: readonly string[];
  sequenceColumns?: readonly string[];
}

export interface ClipboardLimits {
  maxRows?: number;
  maxBytes?: number;
}

export type PreparedClipboardExport =
  | {
    ok: true;
    text: string;
    rows: number;
    bytes: number;
  }
  | {
    ok: false;
    reason: 'empty';
  }
  | {
    ok: false;
    reason: 'missing_sql_table';
  }
  | {
    ok: false;
    reason: 'too_many_rows';
    rows: number;
    maxRows: number;
  }
  | {
    ok: false;
    reason: 'too_large';
    rows: number;
    bytes: number;
    maxBytes: number;
  };

const utf8 = new TextEncoder();

export function clipboardPresetOptions(
  preset: ClipboardCopyPreset,
  sql?: ClipboardSqlContext
): ClipboardExportOptions {
  switch (preset) {
    case 'tsv':
      return {
        ...DEFAULT_EXPORT_OPTIONS,
        format: 'csv',
        delimiter: '\t',
        includeHeader: true,
        byteOrderMark: false
      };
    case 'csv':
      return {
        ...DEFAULT_EXPORT_OPTIONS,
        format: 'csv',
        delimiter: ',',
        includeHeader: true,
        byteOrderMark: false
      };
    case 'json':
      return {
        ...DEFAULT_EXPORT_OPTIONS,
        format: 'json',
        byteOrderMark: false
      };
    case 'markdown':
      return {
        ...DEFAULT_EXPORT_OPTIONS,
        format: 'markdown',
        byteOrderMark: false
      };
    case 'sql':
      return {
        ...DEFAULT_EXPORT_OPTIONS,
        format: 'sql',
        byteOrderMark: false,
        sqlTable: sql?.tableName ?? '',
        sqlDialect: sql?.dialect,
        sqlComputedColumns: sql?.computedColumns,
        sqlIdentityColumns: sql?.identityColumns,
        sqlSequenceColumns: sql?.sequenceColumns
      };
  }
}

/**
 * 格式化为 GitHub Flavored Markdown 表格（仅用于剪贴板，不纳入双端文件导出契约）：
 * 转义管道符 `|`、将单元格换行折为空格、显式写出 `NULL` 并压缩 JSON 为单行，避免粘贴进文档时表格错列。
 */
export function toMarkdownTable(
  columns: readonly string[],
  rows: ReadonlyArray<readonly SerializedResultValue[]>
): string {
  if (columns.length === 0) {
    return '';
  }

  const header = `| ${columns.map(escapeMarkdownCell).join(' | ')} |`;
  const separator = `| ${columns.map(() => '---').join(' | ')} |`;
  const body = rows.map(
    (row) => `| ${columns.map((_, index) => escapeMarkdownCell(markdownField(row[index] ?? null))).join(' | ')} |`
  );

  return [header, separator, ...body].join('\n');
}

export function prepareClipboardExport(
  columns: readonly string[],
  rows: ReadonlyArray<readonly SerializedResultValue[]>,
  options: ClipboardExportOptions,
  limits: ClipboardLimits = {}
): PreparedClipboardExport {
  if (columns.length === 0 || rows.length === 0) {
    return { ok: false, reason: 'empty' };
  }

  if (options.format === 'sql' && options.sqlTable.trim() === '') {
    return { ok: false, reason: 'missing_sql_table' };
  }

  const maxRows = limits.maxRows ?? MAX_CLIPBOARD_ROWS;
  if (rows.length > maxRows) {
    return { ok: false, reason: 'too_many_rows', rows: rows.length, maxRows };
  }

  // 剪贴板强制关闭 BOM：文件里给 Excel 识编码的 `\uFEFF` 进了剪贴板会静默污染首个字段名或 SQL 语句开头
  const text = options.format === 'markdown'
    ? toMarkdownTable(columns, rows)
    : serializeExport(columns, rows, {
      ...options,
      format: options.format,
      byteOrderMark: false
    });

  const bytes = utf8.encode(text).byteLength;
  const maxBytes = limits.maxBytes ?? MAX_CLIPBOARD_BYTES;
  if (bytes > maxBytes) {
    return { ok: false, reason: 'too_large', rows: rows.length, bytes, maxBytes };
  }

  return { ok: true, text, rows: rows.length, bytes };
}

function markdownField(value: SerializedResultValue): string {
  if (value === null) {
    return 'NULL';
  }
  if (isTaggedResultValue(value)) {
    if (value.type === 'binary') {
      return `0x${value.value}`;
    }
    if (value.type === 'json') {
      try {
        return JSON.stringify(JSON.parse(value.value));
      } catch {
        return value.value;
      }
    }
    return value.value;
  }
  if (typeof value === 'object') {
    return JSON.stringify(value);
  }
  return String(value);
}

function escapeMarkdownCell(text: string): string {
  return text
    .replace(/\r\n|\r|\n/g, ' ')
    .replace(/\|/g, '\\|');
}
