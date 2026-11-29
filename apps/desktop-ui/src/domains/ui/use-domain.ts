// React bindings for the domain store.
//
// `domains/store.ts` is intentionally React-free. These hooks are the one place
// a region subscribes to it, so a document-less **preview** choice re-renders
// the same chrome a document token would. Without the subscription the switcher
// and the `<html data-domain>` theme changed while the ribbon/tray kept the
// previous profile until the next host status poll — a real preview bug the
// start page shows.
import { useSyncExternalStore } from 'react';
import { currentDomain, domainStoreSnapshot, renderedDomain, subscribeDomainStore } from '../store.ts';
import type { DomainSnapshot } from '../store.ts';
import type { DomainId } from '../domains.ts';

/** The live store value (subscription only; callers usually want the helpers). */
export function useDomainSnapshot(): DomainSnapshot {
  return useSyncExternalStore(
    subscribeDomainStore,
    domainStoreSnapshot,
    domainStoreSnapshot,
  );
}

/** The requested domain (document token, or the document-less preview). */
export function useCurrentDomain(
  status: { readonly applicationDomain?: unknown; readonly documentLabel?: unknown } | null | undefined,
): DomainId {
  useDomainSnapshot();
  return currentDomain(status);
}

/** The profile the chrome actually renders (placeholder fallback applied). */
export function useRenderedDomain(
  status: { readonly applicationDomain?: unknown; readonly documentLabel?: unknown } | null | undefined,
): DomainId {
  useDomainSnapshot();
  return renderedDomain(status);
}
