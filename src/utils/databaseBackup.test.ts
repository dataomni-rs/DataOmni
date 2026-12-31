import { beforeEach, describe, expect, it, vi } from 'vitest';
import { DatabaseType, type ConnectionProfile } from '../contracts';

const { invokeMock, openMock, saveMock, startTaskMock } = vi.hoisted(() => ({
  invokeMock: vi.fn(),
  openMock: vi.fn(),
  saveMock: vi.fn(),
  startTaskMock: vi.fn(),
}));

vi.mock('@tauri-apps/api/core', () => ({
  invoke: (...args: unknown[]) => invokeMock(...args),
}));

vi.mock('@tauri-apps/plugin-dialog', () => ({
  open: (...args: unknown[]) => openMock(...args),
  save: (...args: unknown[]) => saveMock(...args),
}));

vi.mock('../stores/taskStore', () => ({
  taskTitleFields: (key: string, params: Record<string, string>) => ({ titleKey: key, titleParams: params }),
  useTaskStore: { getState: () => ({ start: startTaskMock }) },
}));

const { backupName, backupSupported, backupTaskName, startDatabaseBackup } = await import('./databaseBackup');

beforeEach(() => {
  invokeMock.mockReset();
  openMock.mockReset();
  saveMock.mockReset();
  startTaskMock.mockReset();
});

const NOW = new Date(2026, 8, 28, 0, 5, 9);

describe('backupName', () => {
  it('SQLite 保留原扩展名，时间戳用本地时间', () => {
    expect(backupName('/data/shop.sqlite', DatabaseType.SQLite, NOW)).toBe('shop-backup-20260928-000509.sqlite');
    expect(backupName('C:\\data\\app.db', DatabaseType.SQLite, NOW)).toBe('app-backup-20260928-000509.db');
    expect(backupName('/data/noext', DatabaseType.SQLite, NOW)).toBe('noext-backup-20260928-000509.db');
  });

  it('网络库用库名，库名里带点也不当扩展名：PostgreSQL 是 .dump，MySQL 是 .sql', () => {
    expect(backupName('shop', DatabaseType.PostgreSQL, NOW)).toBe('shop-backup-20260928-000509.dump');
    expect(backupName('shop.v2', DatabaseType.PostgreSQL, NOW)).toBe('shop.v2-backup-20260928-000509.dump');
    expect(backupName('shop.v2', DatabaseType.MySQL, NOW)).toBe('shop.v2-backup-20260928-000509.sql');
    expect(backupName('shop', DatabaseType.MongoDB, NOW)).toBe('shop-backup-20260928-000509.archive.gz');
  });

  it('CockroachDB、TiDB 走兼容的连接类型，但不给备份入口；MySQL 没填库名也不给', () => {
    expect(backupSupported({ db_type: DatabaseType.PostgreSQL, options: {} })).toBe(true);
    expect(backupSupported({ db_type: DatabaseType.PostgreSQL, options: { server: 'cockroachdb' } })).toBe(false);
    expect(backupSupported({ db_type: DatabaseType.MySQL, options: {}, database: 'shop' })).toBe(true);
    expect(backupSupported({ db_type: DatabaseType.MySQL, options: { server: 'mariadb' }, database: 'shop' })).toBe(true);
    expect(backupSupported({ db_type: DatabaseType.MySQL, options: { server: 'tidb' }, database: 'test' })).toBe(false);
    expect(backupSupported({ db_type: DatabaseType.MySQL, options: {}, database: ' ' })).toBe(false);
    // MongoDB 按库备份，入口在对象树的库上，不走「备份这个连接」
    expect(backupSupported({ db_type: DatabaseType.MongoDB, options: {}, database: 'admin' })).toBe(false);
    expect(backupSupported({ db_type: DatabaseType.SQLite, options: {} })).toBe(true);
  });

  it('DuckDB 的备份是目录，不带扩展名', () => {
    expect(backupName('/data/warehouse.duckdb', DatabaseType.DuckDB, NOW)).toBe('warehouse-backup-20260928-000509');
  });
});

describe('backupTaskName', () => {
  it('MongoDB 按库备份，任务标题要说是哪个库；别的连接只对着一个库，连接名就够', () => {
    expect(backupTaskName({ name: 'prod', db_type: DatabaseType.MongoDB }, 'shop')).toBe('prod / shop');
    expect(backupTaskName({ name: 'prod', db_type: DatabaseType.PostgreSQL })).toBe('prod');
  });
});

describe('Mac App Store 沙盒备份兼容', () => {
  it('MAS 渠道只对嵌入式库启用备份，屏蔽依赖外部 CLI 的 PostgreSQL / MySQL', () => {
    expect(backupSupported({ db_type: DatabaseType.SQLite, options: {} }, 'macAppStore')).toBe(true);
    expect(backupSupported({ db_type: DatabaseType.DuckDB, options: {} }, 'macAppStore')).toBe(true);
    expect(backupSupported({ db_type: DatabaseType.PostgreSQL, options: {} }, 'macAppStore')).toBe(false);
    expect(backupSupported({ db_type: DatabaseType.MySQL, options: {}, database: 'shop' }, 'macAppStore')).toBe(false);
  });

  it('MAS 下 DuckDB 备份改用选择父目录并拼接备份子目录名，不走单文件 save()', async () => {
    invokeMock.mockResolvedValue('macAppStore');
    openMock.mockResolvedValue('/Users/alice/Backups');

    const duckConn = {
      id: 'duck-1',
      name: 'Analytics',
      db_type: DatabaseType.DuckDB,
      database: '/Users/alice/data/warehouse.duckdb',
      options: {},
    } as unknown as ConnectionProfile;

    await startDatabaseBackup(duckConn);

    expect(saveMock).not.toHaveBeenCalled();
    expect(openMock).toHaveBeenCalledWith(expect.objectContaining({ directory: true, multiple: false }));
    expect(startTaskMock).toHaveBeenCalledWith(
      expect.objectContaining({
        kind: 'backup',
        payload: expect.objectContaining({
          connectionId: 'duck-1',
          path: expect.stringMatching(/^\/Users\/alice\/Backups\/warehouse-backup-\d{8}-\d{6}$/),
        }),
      }),
    );
  });
});
