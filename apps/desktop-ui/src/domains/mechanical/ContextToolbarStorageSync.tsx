// Cross-window sync for the mechanical Context Toolbar preferences.
//
// Another same-origin window can write or clear the one versioned
// `yacr.mechanical.contextToolbar` localStorage entry. The store's existing
// hydration entry point re-reads that entry and publishes a new frozen snapshot
// only when the preference really changes; every consumer (SelectionContextToolbar,
// FeatureContextToolbar, SelectionQuickConfigurations, SelectionQuickMates and
// the Customize Toolbar dialog) is already subscribed to that store.
//
// The storage listener is mounted-only: it is registered once for the mounted
// lifetime and removed on unmount. It is never gated on a selection, the expanded
// FeatureManager, the Simplified Interface or the rendered domain, so a foreign
// write still reaches the store while the mechanical chrome is not active. A
// `null` key is a storage clear and falls back to the defaults through the same
// hydration path. Nothing is written back, no setter/reset is called, nothing
// polls and no command/IPC is sent. This component owns no storage key literal:
// it reuses the store's exported constants.
import { useEffect } from 'react';
import {
  CONTEXT_TOOLBAR_STORAGE_KEY,
  hydrateContextToolbar,
} from './context-toolbar-store.ts';

export function ContextToolbarStorageSync() {
  useEffect(() => {
    const onStorage = (event: StorageEvent) => {
      if (event.key !== CONTEXT_TOOLBAR_STORAGE_KEY && event.key !== null) return;
      hydrateContextToolbar();
    };
    window.addEventListener('storage', onStorage);
    return () => window.removeEventListener('storage', onStorage);
  }, []);
  return null;
}
