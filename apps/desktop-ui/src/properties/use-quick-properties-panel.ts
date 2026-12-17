import { useSyncExternalStore } from 'react';
import {
  quickPropertiesPanelSnapshot,
  subscribeQuickPropertiesPanel,
} from './quick-properties-panel.ts';

/** Subscribe to the desktop Quick Properties palette's open flag. */
export function useQuickPropertiesOpen(): boolean {
  return useSyncExternalStore(
    subscribeQuickPropertiesPanel,
    quickPropertiesPanelSnapshot,
    quickPropertiesPanelSnapshot,
  );
}
