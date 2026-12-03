// The chrome's domain state: the document's domain (host-reported) plus the
// session-only pieces the chrome owns.
//
// 1. **Preview** — with no document, the switcher may show another profile. It
//    is not written anywhere, does not change the NEW default, and is ignored the
//    moment a document reports a domain (ADR-0053 D2).
// 2. **Switcher visibility** — a popover flag, so the `DOMAIN` command and the
//    dock button open the same surface.
// 3. **Tray visibility** — whether the `DomainTray` is drawn. The tray can be
//    hidden from its own header or the View surface, so this is a chrome
//    preference, not a document fact: one flag for the one tray slot,
//    session-only like a palette's geometry, restored on reload.
//
// A small external store (`subscribe` + an immutable snapshot) so the dock, the
// surface card and the command path read one source through
// `useSyncExternalStore`. Every function is a pure state transition over frozen
// values, which is what the Node contract tests exercise without a DOM.

import { DEFAULT_DOMAIN, DOMAIN_PROFILES, domainOf } from './domains.ts';
import type { DomainId } from './domains.ts';

/** The observable value. */
export interface DomainSnapshot {
  /** The profile shown while no document is open, or `null`. */
  readonly preview: DomainId | null;
  /** Whether the switcher popover is open. */
  readonly switcherOpen: boolean;
  /** Whether the domain tray is hidden. */
  readonly trayHidden: boolean;
  /**
   * A tray panel that should open and scroll into view on the next render.
   *
   * Set by a menu/ribbon action that opens a specific panel (for example
   * Tools > Other > Make 2D). The tray clears it after the panel consumes the
   * request; it is presentation state, never a document fact.
   */
  readonly focusedPanel: string | null;
  /** Bumped when a preview is explicitly chosen, so a repeated choice re-applies. */
  readonly revision: number;
}

const CLOSED: DomainSnapshot = Object.freeze({
  preview: null,
  switcherOpen: false,
  trayHidden: false,
  focusedPanel: null,
  revision: 0,
});

let snapshot: DomainSnapshot = CLOSED;
const LISTENERS = new Set<() => void>();

function publish(next: Partial<DomainSnapshot>): void {
  snapshot = Object.freeze({ ...snapshot, ...next });
  for (const listener of [...LISTENERS]) listener();
}

/** The current store value (referentially stable until something changes). */
export function domainStoreSnapshot(): DomainSnapshot {
  return snapshot;
}

/** Subscribe to store changes; returns the unsubscribe function. */
export function subscribeDomainStore(listener: () => void): () => void {
  LISTENERS.add(listener);
  return () => { LISTENERS.delete(listener); };
}

/**
 * The domain the chrome renders.
 *
 * With an open document the host's token is the only authority. Without one, the
 * session preview (when chosen) stands in for it — a UI state, never a document
 * write.
 */
export function currentDomain(
  status: { readonly applicationDomain?: unknown; readonly documentLabel?: unknown } | null | undefined,
): DomainId {
  if (status?.documentLabel) return domainOf(status);
  return snapshot.preview ?? domainOf(status);
}

/**
 * The profile the chrome actually renders.
 *
 * A profile that says `placeholder: true` (the mechanism a future token uses;
 * no shipped profile sets it today) falls back to the drafting profile — the
 * most complete interface. The document keeps its own domain/value; this is
 * presentation only, and `DomainSurface` shows a notice naming the requested
 * domain. An unknown token already normalises to drafting inside
 * [`currentDomain`].
 */
export function renderedDomain(
  status: { readonly applicationDomain?: unknown; readonly documentLabel?: unknown } | null | undefined,
): DomainId {
  const requested = currentDomain(status);
  return DOMAIN_PROFILES[requested].placeholder ? DEFAULT_DOMAIN : requested;
}

/** Choose a preview profile (no document only; the caller decides when). */
export function previewDomain(id: DomainId): void {
  publish({ preview: id, revision: snapshot.revision + 1 });
}

/** Drop the preview (a document took over, or the user returned to drafting). */
export function clearPreviewDomain(): void {
  if (snapshot.preview === null) return;
  publish({ preview: null });
}

/** Open or close the switcher popover. */
export function setSwitcherOpen(open: boolean): void {
  if (snapshot.switcherOpen === open) return;
  publish({ switcherOpen: open });
}

/** Flip the switcher popover (`DOMAIN` with no argument). */
export function toggleSwitcher(): void {
  publish({ switcherOpen: !snapshot.switcherOpen });
}

/** Whether the right-hand tray is currently hidden. */
export function trayHidden(): boolean {
  return snapshot.trayHidden;
}

/** Show or hide the domain tray. */
export function setTrayHidden(hidden: boolean): void {
  if (snapshot.trayHidden === hidden) return;
  publish({ trayHidden: hidden });
}

/** Flip the domain tray (`SHELL_ACTIONS.domainTray`). */
export function toggleTray(): void {
  publish({ trayHidden: !snapshot.trayHidden });
}

/**
 * Show the tray and ask one panel to open/scroll into view.
 *
 * This is the path behind a menu item that owns a panel (Make 2D): the click
 * must produce a visible options surface even when the tray was hidden.
 */
export function focusTrayPanel(id: string): void {
  const panel = id.trim();
  if (panel === '') return;
  publish({ trayHidden: false, focusedPanel: panel });
}

/** The panel a surface should open next, or `null`. */
export function focusedTrayPanel(): string | null {
  return snapshot.focusedPanel;
}

/** Consume one focus request after the panel opened. */
export function clearFocusedTrayPanel(): void {
  if (snapshot.focusedPanel !== null) publish({ focusedPanel: null });
}

/** Reset for tests. */
export function resetDomainStore(): void {
  snapshot = CLOSED;
  for (const listener of [...LISTENERS]) listener();
}
