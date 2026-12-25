// Cross-window sync for the Quick Access Toolbar location preference.
//
// Another same-origin window can write or clear the one versioned localStorage
// entry owned by the store. The store's existing hydration entry point
// re-reads that entry and publishes a new frozen snapshot
// only when the placement really changes; TitleBar and DomainRibbonBand are
// already subscribed to that store, so whichever host currently owns the QAT
// (the title row or the mechanical CommandManager) re-renders from the same
// store update.
//
// The storage listener is mounted-only: it is registered once for the mounted
// lifetime and removed on unmount. It is never gated on the QAT visibility, the
// placement, the rendered domain, the viewer, the ribbon or an open document,
// so a foreign write still reaches the store while the toolbar is hidden or
// lives in either host. A `null` key is a storage clear and falls back to the
// default placement through the same hydration path. Nothing is written back,
// no setter/reset is called, nothing polls and no command/IPC is sent. This
// component owns no storage key literal: it reuses the store's exported
// constants.
import { useEffect } from 'react';
import {
  QAT_LOCATION_STORAGE_KEY,
  hydrateQatLocation,
} from './qat-location-store.ts';

export function QatLocationStorageSync() {
  useEffect(() => {
    const onStorage = (event: StorageEvent) => {
      if (event.key !== QAT_LOCATION_STORAGE_KEY && event.key !== null) return;
      hydrateQatLocation();
    };
    window.addEventListener('storage', onStorage);
    return () => window.removeEventListener('storage', onStorage);
  }, []);
  return null;
}
