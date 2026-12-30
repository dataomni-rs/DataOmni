import type { ComponentType } from 'react';
import type { ConnectionProfile, DatabaseType } from '../contracts/connection';
import type { QueryTemplate } from '../utils/queryTemplates';

export type UiLanguage = 'zh' | 'en';

export interface EditionInfo {
  readonly productName: string;
  readonly offlineMode: boolean;
  readonly badgeLabel?: string;
}

export interface WorkspaceBannerProps {
  language: UiLanguage;
  activeConnection: ConnectionProfile | null;
  onReloadConnections: () => Promise<void>;
}

export interface WorkspaceDialogProps {
  language: UiLanguage;
  connections: readonly ConnectionProfile[];
  activeConnection: ConnectionProfile | null;
  onReloadConnections: () => Promise<void>;
  onOpenSqlInTab?: (sql: string, title?: string) => void;
}

export interface SidebarEntryProps {
  language: UiLanguage;
}

export interface SettingsExtensionProps {
  language: UiLanguage;
  onCloseSettings: () => void;
}

export interface WelcomeActionsProps {
  language: UiLanguage;
  hasConnections: boolean;
  onReloadConnections: () => Promise<void>;
  onStatusMessage: (status: { failed: boolean; text: string }) => void;
}

export interface SharedTemplatesSlotProps {
  language: UiLanguage;
  currentDbType?: DatabaseType;
  searchQuery: string;
  onInsert?: (template: QueryTemplate) => void;
  onInsertAndRun?: (template: QueryTemplate) => void;
  onOpenInTab?: (template: QueryTemplate) => void;
  onCloseDialog: () => void;
}

export interface QueryErrorActionProps {
  language: UiLanguage;
  message: string;
  sql: string;
}

/**
 * 极薄编译期前端扩展槽（Community Edition 默认解析到空桩 `communityStub.ts`）。
 * 开源构建保持零商业代码、零额外包体、零运行期 IPC 与零行为变化。
 */
export interface UiExtensionSlot {
  readonly enabled: boolean;
  loadEditionInfo(): Promise<EditionInfo>;
  WorkspaceBanner?: ComponentType<WorkspaceBannerProps>;
  WorkspaceDialog?: ComponentType<WorkspaceDialogProps>;
  SidebarEntry?: ComponentType<SidebarEntryProps>;
  SettingsSection?: ComponentType<SettingsExtensionProps>;
  WelcomeActions?: ComponentType<WelcomeActionsProps>;
  SharedTemplatesSection?: ComponentType<SharedTemplatesSlotProps>;
  QueryErrorAction?: ComponentType<QueryErrorActionProps>;
}
