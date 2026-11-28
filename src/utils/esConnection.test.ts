import { describe, expect, it } from 'vitest';
import { DatabaseType } from '../contracts/connection';
import {
  ES_API_KEY,
  ES_AUTH_OPTION,
  ES_SEED_NODES_OPTION,
  isEsApiKey,
  withEsApiKey,
  withEsSeedNodes
} from './esConnection';

describe('Elasticsearch API Key 登录', () => {
  it('只有 Elasticsearch 认这个选项', () => {
    const options = { [ES_AUTH_OPTION]: ES_API_KEY };
    expect(isEsApiKey({ db_type: DatabaseType.Elasticsearch, options })).toBe(true);
    expect(isEsApiKey({ db_type: DatabaseType.MongoDB, options })).toBe(false);
    expect(isEsApiKey({ db_type: DatabaseType.Elasticsearch, options: {} })).toBe(false);
  });

  it('换成 API Key 清掉用户名和口令，别的选项不动', () => {
    const toggled = withEsApiKey({ options: { other: 'x' }, username: 'elastic', password: 'secret' }, true);
    expect(toggled).toEqual({ options: { other: 'x', [ES_AUTH_OPTION]: ES_API_KEY }, username: '', password: '' });
  });

  it('换回口令去掉选项、清掉那一格里的 key，用户名留着', () => {
    const toggled = withEsApiKey({ options: { [ES_AUTH_OPTION]: ES_API_KEY }, username: '', password: 'a2V5' }, false);
    expect(toggled).toEqual({ options: {}, username: '', password: '' });
    expect(withEsApiKey({ options: {}, username: 'elastic', password: 'p' }, false).username).toBe('elastic');
  });

  it('备用 seed 节点为空时移除键，有值时保留其他选项', () => {
    expect(withEsSeedNodes({ [ES_AUTH_OPTION]: ES_API_KEY }, 'es2:9200, es3:9200')).toEqual({
      [ES_AUTH_OPTION]: ES_API_KEY,
      [ES_SEED_NODES_OPTION]: 'es2:9200, es3:9200'
    });
    expect(withEsSeedNodes({ [ES_SEED_NODES_OPTION]: 'es2:9200', other: '1' }, '   ')).toEqual({
      other: '1'
    });
  });
});
