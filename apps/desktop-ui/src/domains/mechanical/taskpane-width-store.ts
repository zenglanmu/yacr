// Mechanical Task Pane drawer width: one versioned localStorage preference.
//
// The official Task Pane lets the user drag its undocked edge to resize the
// content area. This build persists that width as a chrome preference under
// one versioned key `yacr.mechanical.taskPaneWidth` holding
// `{ "version": 1, "width": <number> }`. It is not a document property, not a
// command, never sent over IPC and never written to another browser storage.
//
// The module hydrates that key safely at load: absent or blocked storage
// (private mode), malformed JSON, a mismatched version and a wrong shape all
// fall back to the default 350px width. A finite number is clamped and rounded
// to the legal 240..620px range (the same arithmetic the drag uses); a
// non-finite value, a string, a boolean or any other type falls back to the
// default. Every storage access is wrapped, so a blocked or full store leaves
// the in-memory session behaviour intact and never throws.
//
// Publication is immutable: every change publishes a new frozen snapshot. A
// repeated width is a no-op that writes nothing. `setTaskPaneWidth` writes the
// versioned payload only for a real change; `resetTaskPaneWidthState` removes
// the key and restores the default (test/reset seam, not called by the UI).
// No React, DOM, IPC or command is referenced here.

import { TASK_PANE_WIDTH_DEFAULT, clampTaskPaneWidth } from './taskpane-resize.ts';

/** The single browser-storage key for the Task Pane drawer width preference. */
export const TASK_PANE_WIDTH_STORAGE_KEY = 'yacr.mechanical.taskPaneWidth';

/** The persisted schema version written by this module. */
export const TASK_PANE_WIDTH_STORAGE_VERSION = 1;

/** The `Storage` surface this module needs. */
interface TaskPaneWidthStorage {
  getItem(key: string): string | null;
  setItem(key: string, value: string): void;
  removeItem(key: string): void;
}

interface PersistedTaskPaneWidth {
  readonly version: typeof TASK_PANE_WIDTH_STORAGE_VERSION;
  readonly width: number;
}

/** The published Task Pane drawer width state. */
export interface TaskPaneWidthSnapshot {
  /** The current drawer width in CSS pixels, always within the legal range. */
  readonly width: number;
}

const DEFAULT_SNAPSHOT: TaskPaneWidthSnapshot = Object.freeze({
  width: TASK_PANE_WIDTH_DEFAULT,
});

let snapshot: TaskPaneWidthSnapshot = DEFAULT_SNAPSHOT;
const LISTENERS = new Set<() => void>();

function publish(next: TaskPaneWidthSnapshot): void {
  snapshot = Object.freeze(next);
  for (const listener of [...LISTENERS]) listener();
}

/**
 * The page's `localStorage`, or `null` when it is absent or blocked.
 *
 * Reading the property itself can throw in some privacy modes, so the read is
 * inside the `try` rather than only the method calls.
 */
function defaultStorage(): TaskPaneWidthStorage | null {
  try {
    const storage = (globalThis as { readonly localStorage?: TaskPaneWidthStorage }).localStorage;
    return storage ?? null;
  } catch {
    return null;
  }
}

function parsePersisted(raw: string | null): number | null {
  if (raw === null) return null;
  let parsed: unknown;
  try {
    parsed = JSON.parse(raw);
  } catch {
    return null;
  }
  if (typeof parsed !== 'object' || parsed === null) return null;
  const record = parsed as {
    readonly version?: unknown;
    readonly width?: unknown;
  };
  if (record.version !== TASK_PANE_WIDTH_STORAGE_VERSION) return null;
  if (typeof record.width !== 'number' || !Number.isFinite(record.width)) return null;
  return clampTaskPaneWidth(record.width);
}

function readPersistedWidth(storage: TaskPaneWidthStorage | null): number | null {
  if (storage === null) return null;
  try {
    return parsePersisted(storage.getItem(TASK_PANE_WIDTH_STORAGE_KEY));
  } catch {
    return null;
  }
}

function persistWidth(width: number): void {
  const storage = defaultStorage();
  if (storage === null) return;
  try {
    const payload: PersistedTaskPaneWidth = {
      version: TASK_PANE_WIDTH_STORAGE_VERSION,
      width,
    };
    storage.setItem(TASK_PANE_WIDTH_STORAGE_KEY, JSON.stringify(payload));
  } catch {
    // Blocked or full storage: the in-memory session behaviour still applies.
  }
}

function clearPersistedWidth(): void {
  const storage = defaultStorage();
  if (storage === null) return;
  try {
    storage.removeItem(TASK_PANE_WIDTH_STORAGE_KEY);
  } catch {
    // Same as persist: a blocked store is not an error the user must see.
  }
}

/** The current Task Pane drawer width (referentially stable until a change). */
export function taskPaneWidthSnapshot(): TaskPaneWidthSnapshot {
  return snapshot;
}

/** The current numeric drawer width in CSS pixels. */
export function taskPaneWidthValue(): number {
  return snapshot.width;
}

/** Subscribe to width changes; returns the unsubscribe function. */
export function subscribeTaskPaneWidth(listener: () => void): () => void {
  LISTENERS.add(listener);
  return () => { LISTENERS.delete(listener); };
}

/**
 * Load the persisted width into the published snapshot.
 *
 * Called once at module load; exported as the test seam for simulating a
 * restart with an injected `localStorage`. Any absent, unreadable or invalid
 * value restores the default 350px; a finite out-of-range number is clamped.
 */
export function hydrateTaskPaneWidth(): void {
  const persisted = readPersistedWidth(defaultStorage());
  const nextWidth = persisted === null ? TASK_PANE_WIDTH_DEFAULT : persisted;
  if (nextWidth === snapshot.width) return;
  publish({ width: nextWidth });
}

/**
 * Set the drawer width.
 *
 * Returns `true` only when the clamped width changed. A repeated width (and an
 * invalid value that clamps to the current width) returns `false` and writes
 * nothing. A real change writes the versioned preference; a blocked or full
 * store is silently ignored while the in-memory state still changes.
 */
export function setTaskPaneWidth(width: number): boolean {
  const nextWidth = clampTaskPaneWidth(width);
  if (nextWidth === snapshot.width) return false;
  persistWidth(nextWidth);
  publish({ width: nextWidth });
  return true;
}

/**
 * Restore the default 350px width and clear the persisted preference
 * (test/reset seam; not called by the UI).
 */
export function resetTaskPaneWidthState(): void {
  clearPersistedWidth();
  snapshot = DEFAULT_SNAPSHOT;
  for (const listener of [...LISTENERS]) listener();
}

hydrateTaskPaneWidth();
