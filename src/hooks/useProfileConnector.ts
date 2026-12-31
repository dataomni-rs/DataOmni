import { useCallback, useEffect, useRef, useState } from 'react';
import { invoke } from '@tauri-apps/api/core';
import { open } from '@tauri-apps/plugin-dialog';
import type { ConnectionProfile } from '../contracts';
import { DatabaseType } from '../contracts';
import { createDefaultConfig, useConnectionStore } from '../stores/connectionStore';
import { useAppStore } from '../stores/appStore';
import { useSessionManager } from '../utils/stateSync';
import { recordConnectionUse } from '../utils/connectionRecency';
import { withTimeout } from '../utils/withTimeout';
import { describeError } from '../utils/describeError';
import {
  isCredentialMissing,
  isSessionPasswordRequired,
  parseSshHostKeyUnknown
} from '../utils/backendError';
import {
  ensureSandboxDirectoryAccess,
  parseSandboxAccessRequired,
  reauthorizeSandboxAccess,
  type SandboxAccessRequest
} from '../utils/sandboxBookmarks';
import {
  connectionNameFromFile,
  databaseFileExtensions,
  databaseTypeOfFile,
  type FileDatabaseType
} from '../utils/databaseFiles';
import { useLanguageStore } from '../stores/languageStore';

/**
 * 连接的等待上限。
 *
 * 这不是「多久算慢」，是「多久之后界面必须能恢复」：TCP 通但握手卡住时
 * （防火墙吞包、TLS 协商挂起、服务端不回应）底层 Promise 会一直挂着，
 * connectingProfileId 永不复位，所有连接行保持 disabled——点哪一行都没反应，
 * 也不给任何提示。
 *
 * 只套在建立会话那一步上；测试连接那一步为什么不套，见 connect 里的注释。
 */
const CONNECT_TIMEOUT_MS = 15_000;

/**
 * 「选中一个连接并真正连上去」的完整流程。
 *
 * 抽出来是因为它有了第二个调用方（欢迎页的启动面板）。这段流程里唯一不能
 * 省的是 SESSION_PASSWORD_REQUIRED——未保存密码的连接要转去打开表单让用户
 * 输入本次会话密码。在第二处重写一份必然漏掉它，那正是 OfflineTabView 当初
 * 决定不放「连接」按钮的原因。
 */
/**
 * 连接结果。调用方需要区分这三种：
 * 侧边栏的错误提示画在下拉菜单里，失败时必须把菜单留着，否则提示随菜单一起消失。
 */
export type ConnectResult = 'connected' | 'password-required' | 'failed';

export interface SshTrustRequest {
  host: string;
  port: number;
  fingerprint: string;
}

export interface ProfileConnector {
  connect: (profile: ConnectionProfile) => Promise<ConnectResult>;
  /** 选一个 SQLite 或 DuckDB 文件并直接打开；已有指向同一文件的配置时复用它 */
  openDatabaseFile: () => Promise<void>;
  /** 正在连接的配置 id，用于在列表行上显示进行中 */
  connectingProfileId: string | null;
  error: string | null;
  /** MAS 沙盒下缺少 Bookmark 权限时的待重授权请求 */
  sandboxAccessRequest: SandboxAccessRequest | null;
  /** 一键弹出系统授权面板并自动重试上一次连接 */
  reauthorizeAndReconnect: () => Promise<void>;
  /** 首次连接未知 SSH 跳板机时的受控信任请求 */
  sshTrustRequest: SshTrustRequest | null;
  /** 二次握手核验指纹一致后写入 known_hosts 并重连 */
  trustSshHostAndReconnect: () => Promise<void>;
  clearError: () => void;
}

export function useProfileConnector(): ProfileConnector {
  const t = useLanguageStore((state) => state.t);
  const sessionManager = useSessionManager();
  const openConnectionForm = useAppStore((state) => state.openConnectionForm);
  const [connectingProfileId, setConnectingProfileId] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [sandboxRetry, setSandboxRetry] = useState<{
    profile: ConnectionProfile;
    request: SandboxAccessRequest;
  } | null>(null);
  const [sshTrustRetry, setSshTrustRetry] = useState<{
    profile: ConnectionProfile;
    request: SshTrustRequest;
  } | null>(null);
  const activeAttemptRef = useRef(0);
  // 侧边栏、欢迎页、⌘K 各有一份 connector：从别处连上了，这一份上次失败的提示也就过时了
  const connectedProfileId = useAppStore((state) => (
    state.connectionReady ? state.activeConnection?.config.id ?? null : null
  ));
  useEffect(() => {
    if (connectedProfileId) {
      setError(null);
      setSandboxRetry(null);
      setSshTrustRetry(null);
    }
  }, [connectedProfileId]);

  const connect = useCallback(async (profile: ConnectionProfile): Promise<ConnectResult> => {
    const attempt = ++activeAttemptRef.current;
    setError(null);
    setSandboxRetry(null);
    setSshTrustRetry(null);
    setConnectingProfileId(profile.id);

    try {
      // test_connection 返回无口令池键（并在后端直接打开并登记连接池，H7 / S2）。
      // 这一步**不**加前端超时：它先读钥匙串，换了签名的包第一次读会弹授权框，
      // 用户输密码的时间也被算进去，15 秒一到就报「主机无响应」——主机根本还没碰。
      const connectionString = await invoke<string>('test_connection', { config: profile });
      if (attempt !== activeAttemptRef.current) {
        return 'failed';
      }
      await withTimeout(
        sessionManager.switchConnection(profile, connectionString),
        CONNECT_TIMEOUT_MS,
        t('connect.sessionTimeout', { seconds: CONNECT_TIMEOUT_MS / 1000 })
      );
      if (attempt !== activeAttemptRef.current) {
        return 'failed';
      }
      recordConnectionUse(profile.id);
      return 'connected';
    } catch (cause) {
      if (attempt !== activeAttemptRef.current) {
        return 'failed';
      }
      const message = describeError(cause);

      // 钥匙串里那一条没了也走这里：提示说「请重新输入」，就得给出输入的地方
      const credentialMissing = isCredentialMissing(cause);
      if (credentialMissing || isSessionPasswordRequired(cause)) {
        setError(credentialMissing ? message : t('connect.passwordRequired'));
        // 在表单里填好口令、点了保存，就是要连上去：接着连（提示随之清掉），不让人再点一次。
        // 连的是保存后的那份，表单里可能顺手改了主机。取消则停在这里，提示照旧成立
        openConnectionForm(profile, async () => {
          const saved = useConnectionStore.getState().connections.find((candidate) => candidate.id === profile.id);
          if (saved) {
            await connect(saved);
          }
        });
        return 'password-required';
      }

      const sandboxRequest = parseSandboxAccessRequired(cause);
      if (sandboxRequest) {
        setSandboxRetry({ profile, request: sandboxRequest });
      }
      const sshFingerprint = parseSshHostKeyUnknown(cause);
      if (sshFingerprint && profile.ssh_tunnel?.host) {
        setSshTrustRetry({
          profile,
          request: {
            host: profile.ssh_tunnel.host,
            port: profile.ssh_tunnel.port || 22,
            fingerprint: sshFingerprint,
          },
        });
      }
      setError(message || t('error.connectFailed'));
      return 'failed';
    } finally {
      if (attempt === activeAttemptRef.current) {
        setConnectingProfileId(null);
      }
    }
  }, [sessionManager, openConnectionForm, t]);

  const openDatabaseFile = useCallback(async () => {
    setError(null);

    const selected = await open({
      multiple: false,
      directory: false,
      filters: [
        {
          name: t('form.databaseFileFilter'),
          extensions: [...databaseFileExtensions(DatabaseType.SQLite), ...databaseFileExtensions(DatabaseType.DuckDB)]
        },
        { name: t('form.sqliteFilter'), extensions: [...databaseFileExtensions(DatabaseType.SQLite)] },
        { name: t('form.duckdbFilter'), extensions: [...databaseFileExtensions(DatabaseType.DuckDB)] }
      ]
    });

    if (typeof selected !== 'string') {
      return;
    }
    const authorized = await ensureSandboxDirectoryAccess(selected);
    if (!authorized) {
      setError(t('sandbox.folderAuthCancelled'));
      return;
    }
    // 文件头说了算：`.db` 两家都有人用。空文件（新库）或读不到时才按扩展名
    const sniffed = await invoke<FileDatabaseType | null>('database_file_type', { path: selected })
      .catch(() => null);
    const type = sniffed ?? databaseTypeOfFile(selected);

    try {
      const { connections, createConnection, loadConnections } = useConnectionStore.getState();

      // 同一个文件不重复建配置，否则每打开一次列表里就多一条
      const existing = connections.find(
        (profile) => profile.db_type === type && profile.database === selected
      );

      if (existing) {
        await connect(existing);
        return;
      }

      await createConnection({
        ...createDefaultConfig(type),
        name: connectionNameFromFile(selected),
        database: selected
      });

      await loadConnections();
      const created = useConnectionStore.getState().connections.find(
        (profile) => profile.db_type === type && profile.database === selected
      );

      if (!created) {
        setError(t('connect.createdButNotFound'));
        return;
      }

      await connect(created);
    } catch (cause) {
      setError(describeError(cause));
    }
  }, [connect, t]);

  const reauthorizeAndReconnect = useCallback(async () => {
    if (!sandboxRetry) {
      return;
    }
    const { profile, request } = sandboxRetry;
    try {
      const granted = await reauthorizeSandboxAccess(request);
      if (!granted) {
        return;
      }
      setSandboxRetry(null);
      await connect(profile);
    } catch (cause) {
      setError(describeError(cause));
    }
  }, [connect, sandboxRetry]);

  const trustSshHostAndReconnect = useCallback(async () => {
    if (!sshTrustRetry) {
      return;
    }
    const { profile, request } = sshTrustRetry;
    try {
      await invoke('trust_ssh_host_key', {
        host: request.host,
        port: request.port,
        expectedFingerprint: request.fingerprint,
      });
      setSshTrustRetry(null);
      await connect(profile);
    } catch (cause) {
      setError(describeError(cause));
    }
  }, [connect, sshTrustRetry]);

  return {
    connect,
    openDatabaseFile,
    connectingProfileId,
    error,
    sandboxAccessRequest: sandboxRetry?.request ?? null,
    reauthorizeAndReconnect,
    sshTrustRequest: sshTrustRetry?.request ?? null,
    trustSshHostAndReconnect,
    clearError: useCallback(() => {
      setError(null);
      setSandboxRetry(null);
      setSshTrustRetry(null);
    }, [])
  };
}
