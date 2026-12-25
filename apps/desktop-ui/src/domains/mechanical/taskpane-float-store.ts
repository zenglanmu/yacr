// Mechanical Task Pane floating state: chrome-local session state.
//
// The official Task Pane can be detached from its docked right-hand column and
// positioned over the workspace. Whether it is floating and where it sits are
// presentation state: not a document property, not a command, never persisted
// to browser storage and never sent over IPC. This module is the one shared
// store the dock reads through `useSyncExternalStore`; closing the app or
// hiding the pane drops the state and the default dock returns.
//
// Publication is immutable: every change publishes a new frozen snapshot. A
// repeated state is a no-op that notifies nobody. No storage, DOM, IPC or React
// is referenced here.

/** The published Task Pane floating state. */
export interface TaskPaneFloatSnapshot {
  /** Whether the pane is detached from its docked column. */
  readonly floating: boolean;
  /** The floating pane's left edge in viewport CSS pixels. */
  readonly x: number;
  /** The floating pane's top edge in viewport CSS pixels. */
  readonly y: number;
}

const DEFAULT_SNAPSHOT: TaskPaneFloatSnapshot = Object.freeze({
  floating: false,
  x: 0,
  y: 0,
});

let snapshot: TaskPaneFloatSnapshot = DEFAULT_SNAPSHOT;
const LISTENERS = new Set<() => void>();

function publish(next: TaskPaneFloatSnapshot): void {
  snapshot = Object.freeze(next);
  for (const listener of [...LISTENERS]) listener();
}

/** The current Task Pane floating state (referentially stable until a change). */
export function taskPaneFloatSnapshot(): TaskPaneFloatSnapshot {
  return snapshot;
}

/** Subscribe to floating-state changes; returns the unsubscribe function. */
export function subscribeTaskPaneFloat(listener: () => void): () => void {
  LISTENERS.add(listener);
  return () => { LISTENERS.delete(listener); };
}

/**
 * Set the floating flag. Docking (false) also clears the stored position so
 * the session returns to the default docked snapshot; floating (true) keeps
 * the last position for the caller to clamp before the first render.
 */
export function setTaskPaneFloating(floating: boolean): boolean {
  if (typeof floating !== 'boolean') return false;
  if (!floating) return dockTaskPane();
  if (snapshot.floating) return false;
  publish({ floating: true, x: snapshot.x, y: snapshot.y });
  return true;
}

/** Flip the floating flag; docking clears the position. */
export function toggleTaskPaneFloating(): boolean {
  return setTaskPaneFloating(!snapshot.floating);
}

/** Dock the pane back to its default column and clear the position. */
export function dockTaskPane(): boolean {
  if (!snapshot.floating && snapshot.x === 0 && snapshot.y === 0) return false;
  publish({ floating: false, x: 0, y: 0 });
  return true;
}

/**
 * Set the floating position in viewport CSS pixels, rounded to whole pixels.
 * A non-finite coordinate is ignored so a bad pointer sample cannot move the
 * pane off-screen; the previous state is kept.
 */
export function setTaskPaneFloatPosition(x: number, y: number): boolean {
  if (typeof x !== 'number' || typeof y !== 'number' || !Number.isFinite(x) || !Number.isFinite(y)) {
    return false;
  }
  const nextX = Math.round(x);
  const nextY = Math.round(y);
  if (nextX === snapshot.x && nextY === snapshot.y) return false;
  publish({ floating: snapshot.floating, x: nextX, y: nextY });
  return true;
}

/** Restore the session default (test/reset seam; not called by the UI). */
export function resetTaskPaneFloatState(): void {
  snapshot = DEFAULT_SNAPSHOT;
  for (const listener of [...LISTENERS]) listener();
}
