// Mechanical Task Pane floating state: one versioned localStorage preference.
//
// The official Task Pane can be detached from its docked right-hand column and
// positioned over the workspace. Whether it is floating and where it sits are
// presentation state: not a document property and not a command. This build
// persists the state across restarts under one versioned key
// `yacr.mechanical.taskPaneFloat` holding
// `{ "version": 1, "floating": <boolean>, "x": <number>, "y": <number> }`,
// and never writes to another browser storage or sends anything over IPC.
//
// The module hydrates that key safely at load: absent or blocked storage
// (private mode), malformed JSON, a mismatched version, a wrong shape, a
// non-boolean flag and a non-finite coordinate all fall back to the default
// docked snapshot `{ floating: false, x: 0, y: 0 }`. Every storage access is
// wrapped, so a blocked or full store leaves the in-memory session behaviour
// intact and never throws.
//
// Publication is immutable: every change publishes a new frozen snapshot. A
// repeated state is a no-op that neither writes nor notifies anybody.
// `setTaskPaneFloating`/`toggleTaskPaneFloating`/`dockTaskPane` and
// `setTaskPaneFloatPosition` write the versioned payload only for a real
// change; `resetTaskPaneFloatState` removes the key and restores the default
// (test/reset seam, not called by the UI). No DOM, IPC, command or React is
// referenced here; the component still never touches browser storage.

/** The single browser-storage key for the Task Pane floating preference. */
export const TASK_PANE_FLOAT_STORAGE_KEY = 'yacr.mechanical.taskPaneFloat';

/** The persisted schema version written by this module. */
export const TASK_PANE_FLOAT_STORAGE_VERSION = 1;

/** The `Storage` surface this module needs. */
interface TaskPaneFloatStorage {
  getItem(key: string): string | null;
  setItem(key: string, value: string): void;
  removeItem(key: string): void;
}

interface PersistedTaskPaneFloat {
  readonly version: typeof TASK_PANE_FLOAT_STORAGE_VERSION;
  readonly floating: boolean;
  readonly x: number;
  readonly y: number;
}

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

/**
 * The page's `localStorage`, or `null` when it is absent or blocked.
 *
 * Reading the property itself can throw in some privacy modes, so the read is
 * inside the `try` rather than only the method calls.
 */
function defaultStorage(): TaskPaneFloatStorage | null {
  try {
    const storage = (globalThis as { readonly localStorage?: TaskPaneFloatStorage }).localStorage;
    return storage ?? null;
  } catch {
    return null;
  }
}

function parsePersisted(raw: string | null): TaskPaneFloatSnapshot | null {
  if (raw === null) return null;
  let parsed: unknown;
  try {
    parsed = JSON.parse(raw);
  } catch {
    return null;
  }
  if (typeof parsed !== 'object' || parsed === null || Array.isArray(parsed)) return null;
  const record = parsed as {
    readonly version?: unknown;
    readonly floating?: unknown;
    readonly x?: unknown;
    readonly y?: unknown;
  };
  if (record.version !== TASK_PANE_FLOAT_STORAGE_VERSION) return null;
  if (typeof record.floating !== 'boolean') return null;
  if (typeof record.x !== 'number' || !Number.isFinite(record.x)) return null;
  if (typeof record.y !== 'number' || !Number.isFinite(record.y)) return null;
  return {
    floating: record.floating,
    x: Math.round(record.x),
    y: Math.round(record.y),
  };
}

function readPersistedFloat(storage: TaskPaneFloatStorage | null): TaskPaneFloatSnapshot | null {
  if (storage === null) return null;
  try {
    return parsePersisted(storage.getItem(TASK_PANE_FLOAT_STORAGE_KEY));
  } catch {
    return null;
  }
}

function persistFloat(next: TaskPaneFloatSnapshot): void {
  const storage = defaultStorage();
  if (storage === null) return;
  try {
    const payload: PersistedTaskPaneFloat = {
      version: TASK_PANE_FLOAT_STORAGE_VERSION,
      floating: next.floating,
      x: next.x,
      y: next.y,
    };
    storage.setItem(TASK_PANE_FLOAT_STORAGE_KEY, JSON.stringify(payload));
  } catch {
    // Blocked or full storage: the in-memory session behaviour still applies.
  }
}

function clearPersistedFloat(): void {
  const storage = defaultStorage();
  if (storage === null) return;
  try {
    storage.removeItem(TASK_PANE_FLOAT_STORAGE_KEY);
  } catch {
    // Same as persist: a blocked store is not an error the user must see.
  }
}

function commit(next: TaskPaneFloatSnapshot): void {
  persistFloat(next);
  publish(next);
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
  commit({ floating: true, x: snapshot.x, y: snapshot.y });
  return true;
}

/** Flip the floating flag; docking clears the position. */
export function toggleTaskPaneFloating(): boolean {
  return setTaskPaneFloating(!snapshot.floating);
}

/** Dock the pane back to its default column and clear the position. */
export function dockTaskPane(): boolean {
  if (!snapshot.floating && snapshot.x === 0 && snapshot.y === 0) return false;
  commit({ floating: false, x: 0, y: 0 });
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
  commit({ floating: snapshot.floating, x: nextX, y: nextY });
  return true;
}

/**
 * Load the persisted floating state into the published snapshot.
 *
 * Called once at module load; exported as the test seam for simulating a
 * restart with an injected `localStorage`. Any absent, unreadable or invalid
 * value restores the default docked snapshot.
 */
export function hydrateTaskPaneFloat(): void {
  const persisted = readPersistedFloat(defaultStorage());
  const next = persisted ?? DEFAULT_SNAPSHOT;
  if (
    next.floating === snapshot.floating
    && next.x === snapshot.x
    && next.y === snapshot.y
  ) {
    return;
  }
  publish(next);
}

/** Restore the session default (test/reset seam; not called by the UI). */
export function resetTaskPaneFloatState(): void {
  clearPersistedFloat();
  snapshot = DEFAULT_SNAPSHOT;
  for (const listener of [...LISTENERS]) listener();
}

hydrateTaskPaneFloat();
