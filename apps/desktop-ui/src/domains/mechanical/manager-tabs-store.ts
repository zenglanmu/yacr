// Session visibility of the mechanical left Manager Pane tabs.
//
// The Customize Manager Pane Tabs dialog edits **session presentation state**:
// which of the four real primary managers the left strip shows. It is not a
// document property, not a command, never persisted to browser storage and
// never sent over IPC. The hidden set is published as an immutable snapshot so
// the tray and the dialog stay in sync through `useSyncExternalStore`.
//
// Two invariants keep the strip usable:
//
//   * at least one primary manager stays visible — hiding the last one is
//     refused (`false`, no publish), and the dialog disables that checkbox;
//   * hiding the active primary manager immediately selects the first visible
//     primary through `setMechanicalManager`, so the strip never points at a
//     tab that is gone. Secondary managers (mates/drawing) and the Instructor
//     section are not part of this set and are never touched here.
//
// No storage, DOM, IPC or React is referenced here.
import {
  MECHANICAL_MANAGER_TABS,
  isPrimaryManagerTab,
  visibleManagerTabs,
} from './manager-tabs.ts';
import {
  mechanicalManagerSnapshot,
  setMechanicalManager,
} from './manager-store.ts';

/** The published Manager Pane tab visibility. */
export interface MechanicalManagerTabsSnapshot {
  /** Primary manager ids hidden from the left strip; empty means all shown. */
  readonly hidden: ReadonlySet<string>;
}

const DEFAULT_SNAPSHOT: MechanicalManagerTabsSnapshot = Object.freeze({
  hidden: new Set<string>(),
});

let snapshot: MechanicalManagerTabsSnapshot = DEFAULT_SNAPSHOT;
const LISTENERS = new Set<() => void>();

function publish(next: MechanicalManagerTabsSnapshot): void {
  snapshot = Object.freeze(next);
  for (const listener of [...LISTENERS]) listener();
}

/** The current visibility snapshot (stable until it changes). */
export function managerTabsSnapshot(): MechanicalManagerTabsSnapshot {
  return snapshot;
}

/** Subscribe to visibility changes; returns the unsubscribe function. */
export function subscribeManagerTabs(listener: () => void): () => void {
  LISTENERS.add(listener);
  return () => { LISTENERS.delete(listener); };
}

/**
 * Whether one real primary manager tab is currently shown.
 *
 * Unknown ids (secondary managers, panel ids) are never customizable here and
 * therefore report `false`.
 */
export function managerTabVisible(id: string): boolean {
  return isPrimaryManagerTab(id) && !snapshot.hidden.has(id);
}

/**
 * Show or hide one real primary manager tab.
 *
 * Returns `true` only when the visibility changed. An unknown id, a request
 * that matches the current state and hiding the last visible tab are all
 * refused no-ops returning `false` without publishing or notifying listeners.
 *
 * Hiding the currently active primary manager switches the strip to the first
 * still-visible primary manager in registered order, so the active selection
 * never names a hidden tab.
 */
export function setManagerTabVisible(id: string, visible: boolean): boolean {
  if (!isPrimaryManagerTab(id)) return false;
  const hidden = snapshot.hidden;
  const visibleNow = !hidden.has(id);
  if (visibleNow === visible) return false;
  if (!visible && visibleManagerTabs(hidden).length <= 1) return false;
  const nextHidden = new Set(hidden);
  if (visible) nextHidden.delete(id);
  else nextHidden.add(id);
  const activeWasHidden = !visible && mechanicalManagerSnapshot().active === id;
  publish({ hidden: nextHidden });
  if (activeWasHidden) {
    const next = visibleManagerTabs(nextHidden)[0];
    if (next !== undefined) setMechanicalManager(next.id);
  }
  return true;
}

/**
 * Flip one primary manager tab's visibility.
 *
 * Delegates the last-visible guard to `setManagerTabVisible`, so toggling the
 * only visible tab returns `false` and changes nothing.
 */
export function toggleManagerTab(id: string): boolean {
  return setManagerTabVisible(id, !managerTabVisible(id));
}

/** Restore the default: every primary manager shown. Active selection stays. */
export function resetManagerTabs(): void {
  if (snapshot.hidden.size === 0) return;
  snapshot = DEFAULT_SNAPSHOT;
  for (const listener of [...LISTENERS]) listener();
}

/** The four real primary manager ids, in strip order (for callers/tests). */
export function primaryManagerTabIds(): readonly string[] {
  return MECHANICAL_MANAGER_TABS.map(tab => tab.id);
}
