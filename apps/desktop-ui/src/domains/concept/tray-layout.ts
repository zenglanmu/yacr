// The concept Default Tray's panel visibility (chrome-local).
//
// SketchUp 2026 lets the user hide a panel from its header "x" or by unchecking
// it in the panel-list menu opened from a tray/panel title bar, and restore it
// from the same menu. This store is the one source for which panels are shown:
// it never touches the document, never persists, and keeps the default tray's
// panel order in `CONCEPT_TRAY` (a plugin can still add panels; an unknown id
// is tracked the same way so a later layout can render it).
//
// A small external store (`subscribe` + an immutable snapshot) so
// `ConceptTray` reads it through `useSyncExternalStore`. Every transition is a
// pure state transition over frozen values, which is what the Node contract
// tests exercise without a DOM.
import { CONCEPT_TRAY } from './tray.ts';
import type { TrayPanel } from '../ui/slots.ts';

/** The observable value: panel ids hidden from the tray, in hide order. */
export interface ConceptTrayLayoutSnapshot {
  readonly hidden: readonly string[];
}

const ALL_VISIBLE: ConceptTrayLayoutSnapshot = Object.freeze({
  hidden: Object.freeze([]) as readonly string[],
});

let snapshot: ConceptTrayLayoutSnapshot = ALL_VISIBLE;
const LISTENERS = new Set<() => void>();

function publish(hidden: readonly string[]): void {
  snapshot = Object.freeze({ hidden: Object.freeze([...hidden]) as readonly string[] });
  for (const listener of [...LISTENERS]) listener();
}

/** The current store value (referentially stable until something changes). */
export function conceptTrayLayoutSnapshot(): ConceptTrayLayoutSnapshot {
  return snapshot;
}

/** Subscribe to store changes; returns the unsubscribe function. */
export function subscribeConceptTrayLayout(listener: () => void): () => void {
  LISTENERS.add(listener);
  return () => { LISTENERS.delete(listener); };
}

/** The default tray's panel ids, in the official order. */
export function conceptTrayPanelIds(): readonly string[] {
  return Object.freeze(CONCEPT_TRAY.map(panel => panel.id));
}

/** Whether a panel is currently shown in the tray. Default: visible. */
export function isConceptTrayPanelVisible(id: string): boolean {
  if (typeof id !== 'string' || id.trim() === '') return false;
  return !snapshot.hidden.includes(id);
}

/** Show or hide one panel; a repeated write keeps the snapshot stable. */
export function setConceptTrayPanelVisible(id: string, visible: boolean): void {
  if (typeof id !== 'string' || id.trim() === '') return;
  const hidden = snapshot.hidden.includes(id);
  if (visible) {
    if (!hidden) return;
    publish(snapshot.hidden.filter(entry => entry !== id));
    return;
  }
  if (hidden) return;
  publish([...snapshot.hidden, id]);
}

/** The panel header's "x": hide the panel (restore it from the menu). */
export function hideConceptTrayPanel(id: string): void {
  setConceptTrayPanelVisible(id, false);
}

/** Flip one panel's visibility (the panel-list menu row). */
export function toggleConceptTrayPanel(id: string): void {
  setConceptTrayPanelVisible(id, !isConceptTrayPanelVisible(id));
}

/** Show every panel again (fresh tray / test reset). */
export function resetConceptTrayPanels(): void {
  if (snapshot.hidden.length === 0) return;
  snapshot = ALL_VISIBLE;
  for (const listener of [...LISTENERS]) listener();
}

/**
 * The panels a tray should render: the given list minus the hidden ids.
 * Keeps the caller's order (and identity of each panel entry).
 */
export function visibleConceptTrayPanels<T extends { readonly id: string }>(
  panels: readonly T[],
  hidden: readonly string[] = snapshot.hidden,
): T[] {
  if (hidden.length === 0) return [...panels];
  const hiddenSet = new Set(hidden);
  return panels.filter(panel => !hiddenSet.has(panel.id));
}

/** One row of the panel-visibility menu (all panels, checked when visible). */
export interface ConceptTrayMenuRow {
  readonly id: string;
  readonly titleKey: string;
  /** A plugin's literal title, when the panel carries one. */
  readonly title?: string;
  readonly visible: boolean;
}

/**
 * The panel-list menu rows for a tray's panels: every panel in the tray's own
 * order, with its current visibility. A panel is never dropped from the menu,
 * which is how a hidden panel is restored.
 */
export function conceptTrayMenuRows(
  panels: readonly Pick<TrayPanel, 'id' | 'titleKey' | 'title'>[],
  hidden: readonly string[] = snapshot.hidden,
): ConceptTrayMenuRow[] {
  const hiddenSet = new Set(hidden);
  return panels.map(panel => {
    const visible = !hiddenSet.has(panel.id);
    if (panel.title === undefined) {
      return { id: panel.id, titleKey: panel.titleKey, visible };
    }
    return { id: panel.id, titleKey: panel.titleKey, title: panel.title, visible };
  });
}
