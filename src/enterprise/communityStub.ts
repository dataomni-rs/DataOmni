import type { EditionInfo, UiExtensionSlot } from './slot';

export const COMMUNITY_EDITION: EditionInfo = {
  productName: 'DataOmni',
  offlineMode: false,
};

export const uiExtensionSlot: UiExtensionSlot = {
  enabled: false,
  loadEditionInfo: () => Promise.resolve(COMMUNITY_EDITION),
};
