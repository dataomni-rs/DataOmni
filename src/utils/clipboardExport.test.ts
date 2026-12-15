import { describe, expect, it } from 'vitest';
import type { SerializedResultValue } from '../contracts/resultSet';
import { DEFAULT_EXPORT_OPTIONS } from './exportResult';
import {
  MAX_CLIPBOARD_BYTES,
  MAX_CLIPBOARD_ROWS,
  clipboardPresetOptions,
  prepareClipboardExport,
  toMarkdownTable
} from './clipboardExport';

describe('toMarkdownTable', () => {
  it('outputs GFM header, separator, and body rows', () => {
    expect(toMarkdownTable(['id', 'name'], [[1, 'ada'], [2, 'bob']])).toBe(
      '| id | name |\n| --- | --- |\n| 1 | ada |\n| 2 | bob |'
    );
  });

  it('returns empty string when columns are empty', () => {
    expect(toMarkdownTable([], [[1]])).toBe('');
  });

  it('escapes pipes and collapses line breaks in both headers and cells', () => {
    expect(
      toMarkdownTable(
        ['a|b', 'line1\nline2'],
        [['x|y|z', 'hello\r\nworld\rnext\nend']]
      )
    ).toBe(
      '| a\\|b | line1 line2 |\n| --- | --- |\n| x\\|y\\|z | hello world next end |'
    );
  });

  it('formats NULL explicitly, compacts JSON, and prefixes binary with 0x', () => {
    const row: SerializedResultValue[] = [
      null,
      true,
      { type: 'bigint', value: '9007199254740993' },
      { type: 'decimal', value: '12.3400' },
      { type: 'binary', value: 'deadbeef' },
      { type: 'json', value: '{\n  "k": "a|b",\n  "n": 1\n}' },
      { type: 'json', value: '{broken\njson' },
      { type: 'datetime', value: '2026-12-15 11:26:29' }
    ];

    expect(
      toMarkdownTable(
        ['nil', 'flag', 'big', 'dec', 'bin', 'js', 'bad_js', 'dt'],
        [row]
      )
    ).toBe(
      '| nil | flag | big | dec | bin | js | bad_js | dt |\n'
      + '| --- | --- | --- | --- | --- | --- | --- | --- |\n'
      + '| NULL | true | 9007199254740993 | 12.3400 | 0xdeadbeef | {"k":"a\\|b","n":1} | {broken json | 2026-12-15 11:26:29 |'
    );
  });

  it('pads shorter rows with NULL', () => {
    expect(toMarkdownTable(['a', 'b'], [[1]])).toBe(
      '| a | b |\n| --- | --- |\n| 1 | NULL |'
    );
  });
});

describe('prepareClipboardExport', () => {
  it('exposes CP0 calibrated default guardrail constants', () => {
    expect(MAX_CLIPBOARD_ROWS).toBe(10_000);
    expect(MAX_CLIPBOARD_BYTES).toBe(5 * 1024 * 1024);
  });

  it('serializes TSV, CSV, JSON, Markdown, and SQL presets', () => {
    const columns = ['id', 'name'];
    const rows: SerializedResultValue[][] = [[1, 'ada'], [2, 'bob,jr']];

    const tsv = prepareClipboardExport(columns, rows, clipboardPresetOptions('tsv'));
    expect(tsv).toEqual({
      ok: true,
      text: 'id\tname\n1\tada\n2\tbob,jr',
      rows: 2,
      bytes: 22
    });

    const csv = prepareClipboardExport(columns, rows, clipboardPresetOptions('csv'));
    expect(csv.ok && csv.text).toBe('id,name\n1,ada\n2,"bob,jr"');

    const json = prepareClipboardExport(columns, rows, clipboardPresetOptions('json'));
    expect(json.ok && JSON.parse(json.text)).toEqual([
      { id: 1, name: 'ada' },
      { id: 2, name: 'bob,jr' }
    ]);

    const md = prepareClipboardExport(columns, rows, clipboardPresetOptions('markdown'));
    expect(md.ok && md.text).toBe(
      '| id | name |\n| --- | --- |\n| 1 | ada |\n| 2 | bob,jr |'
    );

    const sql = prepareClipboardExport(
      columns,
      rows,
      clipboardPresetOptions('sql', { tableName: 'users', dialect: 'mysql' })
    );
    expect(sql.ok && sql.text).toBe(
      "INSERT INTO `users` (`id`, `name`) VALUES (1, 'ada');\n"
      + "INSERT INTO `users` (`id`, `name`) VALUES (2, 'bob,jr');"
    );
  });

  it('strips UTF-8 BOM even when caller passes byteOrderMark: true', () => {
    const columns = ['id', 'name'];
    const rows: SerializedResultValue[][] = [[1, '中文']];

    const csv = prepareClipboardExport(columns, rows, {
      ...DEFAULT_EXPORT_OPTIONS,
      format: 'csv',
      byteOrderMark: true
    });
    expect(csv.ok).toBe(true);
    if (csv.ok) {
      expect(csv.text.startsWith('\uFEFF')).toBe(false);
      expect(csv.text).toBe('id,name\n1,中文');
    }

    const json = prepareClipboardExport(columns, rows, {
      ...DEFAULT_EXPORT_OPTIONS,
      format: 'json',
      byteOrderMark: true
    });
    expect(json.ok && json.text.startsWith('\uFEFF')).toBe(false);

    const sql = prepareClipboardExport(columns, rows, {
      ...DEFAULT_EXPORT_OPTIONS,
      format: 'sql',
      sqlTable: 'users',
      sqlDialect: 'postgresql',
      byteOrderMark: true
    });
    expect(sql.ok && sql.text.startsWith('\uFEFF')).toBe(false);
  });

  it('preserves ExportOptions settings (nullText, includeHeader, duplicate JSON keys, SQL computed columns)', () => {
    const csv = prepareClipboardExport(
      ['a', 'b'],
      [[null, 'x']],
      { ...DEFAULT_EXPORT_OPTIONS, format: 'csv', delimiter: ';', includeHeader: false, nullText: '\\N' }
    );
    expect(csv.ok && csv.text).toBe('\\N;x');

    const json = prepareClipboardExport(
      ['id', 'id'],
      [[1, 2]],
      clipboardPresetOptions('json')
    );
    expect(json.ok && JSON.parse(json.text)).toEqual([{ id: 1, id_2: 2 }]);

    const sql = prepareClipboardExport(
      ['id', 'total'],
      [[1, 100]],
      clipboardPresetOptions('sql', {
        tableName: 'orders',
        dialect: 'mysql',
        computedColumns: ['total']
      })
    );
    expect(sql.ok && sql.text).toBe('INSERT INTO `orders` (`id`) VALUES (1);');
  });

  it('rejects empty rows or empty columns', () => {
    expect(prepareClipboardExport(['id'], [], clipboardPresetOptions('tsv'))).toEqual({
      ok: false,
      reason: 'empty'
    });
    expect(prepareClipboardExport([], [[1]], clipboardPresetOptions('tsv'))).toEqual({
      ok: false,
      reason: 'empty'
    });
  });

  it('rejects SQL format when target table name is missing', () => {
    expect(
      prepareClipboardExport(['id'], [[1]], clipboardPresetOptions('sql', { tableName: '   ' }))
    ).toEqual({
      ok: false,
      reason: 'missing_sql_table'
    });
  });

  it('rejects row counts above maxRows before serializing', () => {
    const rows: SerializedResultValue[][] = [[1], [2], [3]];
    const result = prepareClipboardExport(['id'], rows, clipboardPresetOptions('tsv'), {
      maxRows: 2
    });
    expect(result).toEqual({
      ok: false,
      reason: 'too_many_rows',
      rows: 3,
      maxRows: 2
    });
  });

  it('measures UTF-8 byte length accurately and rejects payloads above maxBytes', () => {
    // '中' is 3 UTF-8 bytes; 'a\n中中中中' is 1 + 1 + 12 = 14 UTF-8 bytes (only 6 UTF-16 code units)
    const result = prepareClipboardExport(['a'], [['中中中中']], clipboardPresetOptions('tsv'), {
      maxBytes: 10
    });
    expect(result).toEqual({
      ok: false,
      reason: 'too_large',
      rows: 1,
      bytes: 14,
      maxBytes: 10
    });
  });
});
