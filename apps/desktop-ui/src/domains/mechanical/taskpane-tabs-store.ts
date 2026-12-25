// Mechanical Task Pane tab visibility: chrome-local session state.
//
// The official Task Pane lets a right-click on a tab or its title open a
// Customize dialog that shows or hides tabs. This build keeps that choice as a
// session-only hidden set over the eight real entries in `taskpane.ts`: every
// entry starts visible, the rail renders only the visible entries, and the
// drawer closes when its own content is hidden. Not a document property, not a
// command, never persisted to browser storage and never sent over IPC. The
// store is not touched by React, the DOM or the host, so closing the app drops
// the state and the defaults return.
//
// Hidden tabs never become an empty rail: hiding the last visible entry is a
// no-op that returns `false` and publishes nothing. Publication is immutable:
// every change publishes a new frozen snapshot with a copied hidden set, so a
// previous snapshot keeps the state it published.

import { MECHANICAL_TASKPANE_ENTRIES } from './taskpane.ts';
import type { TaskPaneEntryId } from './taskpane.ts';
import { setOpenContent, taskPaneUiSnapshot } from './taskpane-ui-store.ts';

/** The published Task Pane tab visibility state. */
export interface TaskPaneTabsSnapshot {
  /** Real entry ids hidden from the rail by the session Customize dialog. */
  readonly hiddenIds: ReadonlySet<TaskPaneEntryId>;
}

const DEFAULT_SNAPSHOT: TaskPaneTabsSnapshot = Object.freeze({
  hiddenIds: new Set<TaskPaneEntryId>(),
});

let snapshot: TaskPaneTabsSnapshot = DEFAULT_SNAPSHOT;
const LISTENERS = new Set<() => void>();

function publish(next: TaskPaneTabsSnapshot): void {
  snapshot = Object.freeze(next);
  for (const listener of [...LISTENERS]) listener();
}

function isEntryId(id: string): id is TaskPaneEntryId {
  return MECHANICAL_TASKPANE_ENTRIES.some(entry => entry.id === id);
}

function visibleEntryCount(hiddenIds: ReadonlySet<TaskPaneEntryId>): number {
  return MECHANICAL_TASKPANE_ENTRIES.filter(entry => !hiddenIds.has(entry.id)).length;
}

/** The current tab visibility state (referentially stable until a change). */
export function taskPaneTabsSnapshot(): TaskPaneTabsSnapshot {
  return snapshot;
}

/** Subscribe to tab visibility changes; returns the unsubscribe function. */
export function subscribeTaskPaneTabs(listener: () => void): () => void {
  LISTENERS.add(listener);
  return () => { LISTENERS.delete(listener); };
}

/** Whether one real entry is currently visible in the rail. */
export function taskPaneTabVisible(id: TaskPaneEntryId): boolean {
  return !snapshot.hiddenIds.has(id);
}

/**
 * Show or hide one real entry.
 *
 * Returns `true` only when the state changed. An unknown id, a repeat of the
 * current visibility and hiding the last visible entry all return `false` and
 * publish nothing; the rail can never become empty. Hiding a content entry
 * that is currently open in the drawer closes the drawer through the existing
 * `setOpenContent(null)` session transition. The hidden set is copied before
 * publication, so the previous snapshot is never mutated.
 */
export function setTaskPaneTabVisible(id: TaskPaneEntryId, visible: boolean): boolean {
  if (!isEntryId(id)) return false;
  const currentlyVisible = !snapshot.hiddenIds.has(id);
  if (currentlyVisible === visible) return false;
  if (!visible && visibleEntryCount(snapshot.hiddenIds) <= 1) return false;

  const hiddenIds = new Set(snapshot.hiddenIds);
  if (visible) hiddenIds.delete(id);
  else hiddenIds.add(id);
  publish({ hiddenIds });

  if (!visible) {
    const entry = MECHANICAL_TASKPANE_ENTRIES.find(candidate => candidate.id === id);
    if (
      entry !== undefined
      && entry.kind === 'content'
      && taskPaneUiSnapshot().openContent === entry.content
    ) {
      setOpenContent(null);
    }
  }
  return true;
}

/** Flip one real entry's visibility; the last-visible guard still applies. */
export function toggleTaskPaneTabVisible(id: TaskPaneEntryId): boolean {
  return setTaskPaneTabVisible(id, !taskPaneTabVisible(id));
}

/** Restore all eight entries to visible (test/reset seam; not called by the UI). */
export function resetTaskPaneTabsState(): void {
  snapshot = DEFAULT_SNAPSHOT;
  for (const listener of [...LISTENERS]) listener();
}
