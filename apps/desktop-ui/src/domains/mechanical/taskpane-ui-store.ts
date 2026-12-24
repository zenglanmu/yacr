// Mechanical Task Pane presentation state: chrome-local session state.
//
// The Task Pane's icon rail can collapse and its content drawer can be open on
// one aspect (or closed). Both are presentation state: not a document property,
// not a command, never persisted to browser storage and never sent over IPC.
// The dock used to keep them in component state, so switching the application
// domain or remounting the dock reset them mid-session. This module is the one
// shared store the dock reads through `useSyncExternalStore`; closing the app
// drops the state and the defaults return.
//
// Publication is immutable: every change publishes a new frozen snapshot. No
// storage, DOM, IPC or React is referenced here.

import type { TaskPaneContentId } from './taskpane.ts';

/** The published Task Pane presentation state. */
export interface TaskPaneUiSnapshot {
  /** Whether the icon rail is collapsed to its single expand toggle. */
  readonly collapsed: boolean;
  /** The content panel open in the drawer, or null for no drawer. */
  readonly openContent: TaskPaneContentId | null;
}

const DEFAULT_SNAPSHOT: TaskPaneUiSnapshot = Object.freeze({
  collapsed: false,
  openContent: null,
});

let snapshot: TaskPaneUiSnapshot = DEFAULT_SNAPSHOT;
const LISTENERS = new Set<() => void>();

function publish(next: TaskPaneUiSnapshot): void {
  snapshot = Object.freeze(next);
  for (const listener of [...LISTENERS]) listener();
}

/** The current Task Pane state (referentially stable until something changes). */
export function taskPaneUiSnapshot(): TaskPaneUiSnapshot {
  return snapshot;
}

/** Subscribe to Task Pane state changes; returns the unsubscribe function. */
export function subscribeTaskPaneUi(listener: () => void): () => void {
  LISTENERS.add(listener);
  return () => { LISTENERS.delete(listener); };
}

/**
 * Set the collapsed state.
 *
 * Collapsing closes the open content panel, because the drawer is not visible
 * while collapsed; expanding keeps the drawer closed until an entry is clicked.
 */
export function setCollapsed(collapsed: boolean): void {
  if (collapsed) {
    if (snapshot.collapsed && snapshot.openContent === null) return;
    publish({ collapsed: true, openContent: null });
    return;
  }
  if (!snapshot.collapsed) return;
  publish({ collapsed: false, openContent: snapshot.openContent });
}

/** Flip the collapsed state; collapsing clears the open content panel. */
export function toggleCollapsed(): void {
  setCollapsed(!snapshot.collapsed);
}

/** Set the open content panel (or close it with null). */
export function setOpenContent(content: TaskPaneContentId | null): void {
  if (snapshot.openContent === content) return;
  publish({ collapsed: snapshot.collapsed, openContent: content });
}

/** Restore the session defaults (test/reset seam; not called by the UI). */
export function resetTaskPaneUiState(): void {
  snapshot = DEFAULT_SNAPSHOT;
  for (const listener of [...LISTENERS]) listener();
}
