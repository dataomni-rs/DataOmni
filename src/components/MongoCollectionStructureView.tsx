import { useCallback, useEffect, useRef, useState } from 'react';
import { invoke } from '@tauri-apps/api/core';
import { AlertCircle, Clock, Eye, EyeOff, Plus, RefreshCw, Trash2 } from 'lucide-react';
import { useQueryStore } from '../stores/queryStore';
import { useLanguageStore } from '../stores/languageStore';
import { describeError } from '../utils/describeError';
import { useConfirmPrompt } from './ConfirmPrompt';
import { MongoCreateIndexDialog } from './MongoCreateIndexDialog';
import { HighlightedCode } from './HighlightedCode';
import { PLAIN_TEXT_INPUT } from './FormControls';

function isIndexHidden(options: string): boolean {
  return /\bhidden\s*:\s*true\b/.test(options);
}

function parseIndexTtlSeconds(options: string): number | null {
  const match = /\bexpireAfterSeconds\s*:\s*(\d+)\b/.exec(options);
  return match ? Number(match[1]) : null;
}

function formatCollModPreview(
  collection: string,
  name: string,
  patch: { hidden?: boolean; expireAfterSeconds?: number }
): string {
  return `db.runCommand(${JSON.stringify({ collMod: collection, index: { name, ...patch } }, null, 2)})`;
}

interface MongoIndex {
  name: string;
  keys: string;
  options: string;
}

interface MongoCollectionStructure {
  indexes: MongoIndex[];
  options: string;
}

interface MongoCollectionStructureViewProps {
  database: string;
  collection: string;
  /** 视图没有索引；说明文字不一样 */
  isView: boolean;
}

/**
 * MongoDB 集合的结构页：索引与建集合时的选项（校验规则、上限、时序、视图定义）。
 *
 * 值都是后端按 mongosh 写法格式化好的原样文字，这里不做二次解释——
 * 一个新版本服务端多出来的索引选项，照样会出现在「选项」那一列里。
 * 能改的只有索引：新建与按名字删除。`_id_` 删不掉，不给按钮。
 */
export function MongoCollectionStructureView({ database, collection, isView }: MongoCollectionStructureViewProps) {
  const t = useLanguageStore((state) => state.t);
  const connectionString = useQueryStore((state) => state.connectionString);
  const timeoutMs = useQueryStore((state) => state.queryTimeoutMs);
  const [structure, setStructure] = useState<MongoCollectionStructure | null>(null);
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const request = useRef(0);
  const [creating, setCreating] = useState(false);
  const [editingTtl, setEditingTtl] = useState<{ name: string; seconds: string } | null>(null);
  const { ask, prompt: confirmPrompt } = useConfirmPrompt();

  const load = useCallback(async () => {
    if (!connectionString) {
      return;
    }
    const current = ++request.current;
    setLoading(true);
    setError(null);
    try {
      const loaded = await invoke<MongoCollectionStructure>('mongodb_collection_structure', {
        connectionString,
        database,
        collection,
        timeoutMs
      });
      if (current === request.current) {
        setStructure(loaded);
      }
    } catch (cause) {
      if (current === request.current) {
        setStructure(null);
        setError(describeError(cause));
      }
    } finally {
      if (current === request.current) {
        setLoading(false);
      }
    }
  }, [connectionString, database, collection, timeoutMs]);

  useEffect(() => {
    void load();
  }, [load]);

  const dropIndex = async (name: string) => {
    const confirmed = await ask({
      title: t('indexDrop.title'),
      message: t('mongo.index.dropConfirm', { name, collection: `${database}.${collection}` }),
      confirmLabel: t('mongo.index.drop'),
      destructive: true
    });
    if (!confirmed || !connectionString) {
      return;
    }
    try {
      await invoke('mongodb_drop_index', { connectionString, database, collection, name, timeoutMs });
      void load();
    } catch (cause) {
      setError(describeError(cause));
    }
  };

  const toggleIndexHidden = async (index: MongoIndex) => {
    const nextHidden = !isIndexHidden(index.options);
    const preview = formatCollModPreview(collection, index.name, { hidden: nextHidden });
    const confirmed = await ask({
      title: nextHidden ? t('mongo.index.hideTitle') : t('mongo.index.unhideTitle'),
      message: `${t(nextHidden ? 'mongo.index.hideConfirm' : 'mongo.index.unhideConfirm', {
        name: index.name,
        collection: `${database}.${collection}`
      })}\n\n${preview}`,
      confirmLabel: nextHidden ? t('mongo.index.hide') : t('mongo.index.unhide'),
      destructive: nextHidden
    });
    if (!confirmed || !connectionString) {
      return;
    }
    try {
      await invoke('mongodb_modify_index', {
        connectionString,
        database,
        collection,
        name: index.name,
        hidden: nextHidden,
        expireAfterSeconds: null,
        timeoutMs
      });
      void load();
    } catch (cause) {
      setError(describeError(cause));
    }
  };

  const submitTtlEdit = async () => {
    if (!editingTtl || !connectionString) {
      return;
    }
    const trimmed = editingTtl.seconds.trim();
    if (!/^\d+$/.test(trimmed)) {
      setError(t('mongo.index.ttlInvalid'));
      return;
    }
    const seconds = Number(trimmed);
    const preview = formatCollModPreview(collection, editingTtl.name, { expireAfterSeconds: seconds });
    const confirmed = await ask({
      title: t('mongo.index.ttlTitle'),
      message: `${t('mongo.index.ttlConfirm', {
        name: editingTtl.name,
        collection: `${database}.${collection}`,
        seconds
      })}\n\n${preview}`,
      confirmLabel: t('mongo.index.ttlApply'),
      destructive: true
    });
    if (!confirmed) {
      return;
    }
    try {
      await invoke('mongodb_modify_index', {
        connectionString,
        database,
        collection,
        name: editingTtl.name,
        hidden: null,
        expireAfterSeconds: seconds,
        timeoutMs
      });
      setEditingTtl(null);
      void load();
    } catch (cause) {
      setError(describeError(cause));
    }
  };

  return (
    <div className="flex h-full flex-col bg-surface">
      <div className="flex items-center justify-between border-b bg-surface-sunken p-4">
        <h2 className="truncate text-sm font-semibold text-fg" title={`${database}.${collection}`}>
          {t('tab.structureTitle', { table: `${database}.${collection}` })}
        </h2>
        <button
          onClick={() => void load()}
          disabled={loading}
          className="flex items-center gap-1 rounded-control border border-line-strong px-3 py-1.5 text-sm text-fg transition-colors hover:bg-surface-hover disabled:opacity-50"
        >
          <RefreshCw size={14} className={loading ? 'animate-spin' : ''} />
          <span>{t('explorer.refresh')}</span>
        </button>
      </div>

      {error && (
        <div className="flex items-center gap-2 border-b border-danger-line bg-danger-soft px-4 py-2">
          <AlertCircle className="shrink-0 text-danger" size={14} />
          <span className="text-sm text-danger">{error}</span>
        </div>
      )}

      <div className="min-h-0 flex-1 space-y-6 overflow-auto p-4">
        {loading && !structure && (
          <div className="flex items-center gap-2 text-sm text-fg-muted">
            <RefreshCw className="animate-spin text-fg-subtle" size={14} />
            {t('mongo.loading')}
          </div>
        )}

        {structure && (
          <>
            <section>
              <h3 className="mb-2 flex items-center text-sm font-semibold text-fg">
                {t('mongo.structure.indexes')}
                {!isView && <span className="ml-2 font-normal text-fg-muted">({structure.indexes.length})</span>}
                {!isView && (
                  <button
                    type="button"
                    onClick={() => setCreating(true)}
                    className="ml-auto flex items-center gap-1 text-xs font-normal text-fg-muted hover:text-accent"
                  >
                    <Plus size={12} />
                    {t('indexCreate.title')}
                  </button>
                )}
              </h3>
              {isView ? (
                <p className="text-sm text-fg-muted">{t('mongo.structure.viewHasNoIndexes')}</p>
              ) : (
                <table className="w-full table-auto border-collapse text-left">
                  <thead className="bg-surface-sunken">
                    <tr>
                      <th className="border-b border-line px-2 py-1 text-xs font-medium text-fg">{t('mongo.structure.name')}</th>
                      <th className="border-b border-line px-2 py-1 text-xs font-medium text-fg">{t('mongo.structure.keys')}</th>
                      <th className="border-b border-line px-2 py-1 text-xs font-medium text-fg">{t('mongo.structure.options')}</th>
                      <th className="w-24 border-b border-line" />
                    </tr>
                  </thead>
                  <tbody className="divide-y divide-line">
                    {structure.indexes.map((index) => {
                      const hidden = isIndexHidden(index.options);
                      const ttlSeconds = parseIndexTtlSeconds(index.options);
                      return (
                        <tr key={index.name} className="group">
                          <td className="whitespace-nowrap px-2 py-1 font-mono text-[13px] text-fg">{index.name}</td>
                          <td className="px-2 py-1 font-mono text-[13px] text-fg">{index.keys}</td>
                          <td className="px-2 py-1 font-mono text-[13px] text-fg-muted">{index.options}</td>
                          <td className="whitespace-nowrap px-2 py-1 text-right">
                            {index.name !== '_id_' && (
                              <span className="inline-flex items-center gap-2">
                                {ttlSeconds !== null && (
                                  <button
                                    type="button"
                                    onClick={() => setEditingTtl({ name: index.name, seconds: String(ttlSeconds) })}
                                    title={t('mongo.index.ttlTitle')}
                                    aria-label={t('mongo.index.ttlTitle')}
                                    className="text-fg-subtle opacity-0 transition-opacity hover:text-accent focus:opacity-100 group-hover:opacity-100"
                                  >
                                    <Clock size={13} />
                                  </button>
                                )}
                                <button
                                  type="button"
                                  onClick={() => void toggleIndexHidden(index)}
                                  title={hidden ? t('mongo.index.unhideTitle') : t('mongo.index.hideTitle')}
                                  aria-label={hidden ? t('mongo.index.unhideTitle') : t('mongo.index.hideTitle')}
                                  className="text-fg-subtle opacity-0 transition-opacity hover:text-accent focus:opacity-100 group-hover:opacity-100"
                                >
                                  {hidden ? <Eye size={13} /> : <EyeOff size={13} />}
                                </button>
                                <button
                                  type="button"
                                  onClick={() => void dropIndex(index.name)}
                                  title={t('indexDrop.title')}
                                  aria-label={t('indexDrop.title')}
                                  className="text-fg-subtle opacity-0 transition-opacity hover:text-danger focus:opacity-100 group-hover:opacity-100"
                                >
                                  <Trash2 size={13} />
                                </button>
                              </span>
                            )}
                          </td>
                        </tr>
                      );
                    })}
                  </tbody>
                </table>
              )}
              {editingTtl && (
                <div className="mt-3 flex flex-wrap items-center gap-2 rounded-control border border-line bg-surface-sunken px-3 py-2 text-xs">
                  <span className="font-mono font-medium text-fg">{editingTtl.name}</span>
                  <label className="flex items-center gap-1.5 text-fg-muted">
                    <span>{t('mongo.index.ttlSecondsLabel')}</span>
                    <input
                      type="text"
                      value={editingTtl.seconds}
                      onChange={(event) => setEditingTtl({ ...editingTtl, seconds: event.target.value })}
                      className="w-28 rounded-control border border-line-strong bg-surface px-2 py-1 font-mono text-xs text-fg"
                      {...PLAIN_TEXT_INPUT}
                    />
                  </label>
                  <button
                    type="button"
                    onClick={() => void submitTtlEdit()}
                    className="rounded-control bg-accent px-2.5 py-1 text-xs text-fg-on-accent hover:bg-accent-hover"
                  >
                    {t('mongo.index.ttlApply')}
                  </button>
                  <button
                    type="button"
                    onClick={() => setEditingTtl(null)}
                    className="rounded-control border border-line-strong px-2.5 py-1 text-xs text-fg hover:bg-surface-hover"
                  >
                    {t('common.cancel')}
                  </button>
                </div>
              )}
            </section>

            <section>
              <h3 className="mb-2 text-sm font-semibold text-fg">
                {isView ? t('mongo.structure.viewDefinition') : t('mongo.structure.collectionOptions')}
              </h3>
              {structure.options ? (
                <pre className="select-text overflow-auto rounded-control border border-line bg-surface-sunken p-3 font-mono text-[13px] text-fg"><HighlightedCode code={structure.options} language="javascript" /></pre>
              ) : (
                <p className="text-sm text-fg-muted">{t('mongo.structure.noOptions')}</p>
              )}
            </section>
          </>
        )}
      </div>
      {creating && connectionString && (
        <MongoCreateIndexDialog
          connectionString={connectionString}
          database={database}
          collection={collection}
          timeoutMs={timeoutMs}
          onClose={() => setCreating(false)}
          onCreated={() => {
            setCreating(false);
            void load();
          }}
        />
      )}
      {confirmPrompt}
    </div>
  );
}
