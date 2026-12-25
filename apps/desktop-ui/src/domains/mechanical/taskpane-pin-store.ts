// Mechanical Task Pane pin state: one versioned localStorage preference.
//
// The official Task Pane is pinned by default: it stays open (and clicking the
// graphics area does not collapse it). Unpinning lets a click on the drawing
// background collapse the pane through the existing collapsed transition. The
// pin itself is presentation state: not a document property, not a command and
// never sent over IPC. This build persists the choice across restarts under one
// versioned key `yacr.mechanical.taskPanePinned` holding
// `{ "version": 1, "pinned": <boolean> }`, and never writes to another browser
// storage.
//
// The module hydrates that key safely at load: absent or blocked storage
// (private mode), malformed JSON, a mismatched version and a non-boolean
// `pinned` all fall back to the default pinned=true. Every storage access is
// wrapped, so a blocked or full store leaves the in-memory session behaviour
// intact and never throws.
//
// Publication is immutable: every change publishes a new frozen snapshot. A
// repeated pin state is a no-op that writes nothing. `setPinned`/`togglePinned`
// write the versioned payload only for a real change; `resetTaskPanePinState`
// removes the key and restores the default (test/reset seam, not called by the
// UI). No DOM, IPC, command or React is referenced here.

/** The single browser-storage key for the Task Pane pin preference. */
export const TASK_PANE_PIN_STORAGE_KEY = 'yacr.mechanical.taskPanePinned';

/** The persisted schema version written by this module. */
export const TASK_PANE_PIN_STORAGE_VERSION = 1;

/** The `Storage` surface this module needs. */
interface TaskPanePinStorage {
  getItem(key: string): string | null;
  setItem(key: string, value: string): void;
  removeItem(key: string): void;
}

interface PersistedTaskPanePin {
  readonly version: typeof TASK_PANE_PIN_STORAGE_VERSION;
  readonly pinned: boolean;
}

/** The published Task Pane pin state. */
export interface TaskPanePinSnapshot {
  /** Whether the Task Pane stays open regardless of clicks on the canvas. */
  readonly pinned: boolean;
}

const DEFAULT_SNAPSHOT: TaskPanePinSnapshot = Object.freeze({
  pinned: true,
});

let snapshot: TaskPanePinSnapshot = DEFAULT_SNAPSHOT;
const LISTENERS = new Set<() => void>();

function publish(next: TaskPanePinSnapshot): void {
  snapshot = Object.freeze(next);
  for (const listener of [...LISTENERS]) listener();
}

/**
 * The page's `localStorage`, or `null` when it is absent or blocked.
 *
 * Reading the property itself can throw in some privacy modes, so the read is
 * inside the `try` rather than only the method calls.
 */
function defaultStorage(): TaskPanePinStorage | null {
  try {
    const storage = (globalThis as { readonly localStorage?: TaskPanePinStorage }).localStorage;
    return storage ?? null;
  } catch {
    return null;
  }
}

function parsePersisted(raw: string | null): boolean | null {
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
    readonly pinned?: unknown;
  };
  if (record.version !== TASK_PANE_PIN_STORAGE_VERSION) return null;
  return typeof record.pinned === 'boolean' ? record.pinned : null;
}

function readPersistedPin(storage: TaskPanePinStorage | null): boolean | null {
  if (storage === null) return null;
  try {
    return parsePersisted(storage.getItem(TASK_PANE_PIN_STORAGE_KEY));
  } catch {
    return null;
  }
}

function persistPin(pinned: boolean): void {
  const storage = defaultStorage();
  if (storage === null) return;
  try {
    const payload: PersistedTaskPanePin = {
      version: TASK_PANE_PIN_STORAGE_VERSION,
      pinned,
    };
    storage.setItem(TASK_PANE_PIN_STORAGE_KEY, JSON.stringify(payload));
  } catch {
    // Blocked or full storage: the in-memory session behaviour still applies.
  }
}

function clearPersistedPin(): void {
  const storage = defaultStorage();
  if (storage === null) return;
  try {
    storage.removeItem(TASK_PANE_PIN_STORAGE_KEY);
  } catch {
    // Same as persist: a blocked store is not an error the user must see.
  }
}

/** The current Task Pane pin state (referentially stable until a change). */
export function taskPanePinSnapshot(): TaskPanePinSnapshot {
  return snapshot;
}

/** Subscribe to pin-state changes; returns the unsubscribe function. */
export function subscribeTaskPanePin(listener: () => void): () => void {
  LISTENERS.add(listener);
  return () => { LISTENERS.delete(listener); };
}

/**
 * Load the persisted pin state into the published snapshot.
 *
 * Called once at module load; exported as the test seam for simulating a
 * restart with an injected `localStorage`. Any absent, unreadable or invalid
 * value restores the default pinned=true.
 */
export function hydrateTaskPanePin(): void {
  const persisted = readPersistedPin(defaultStorage());
  const nextPinned = persisted === null ? true : persisted;
  if (nextPinned === snapshot.pinned) return;
  publish({ pinned: nextPinned });
}

/**
 * Set the pinned state.
 *
 * Returns `true` only when the state changed; a repeated value publishes
 * nothing and notifies nobody.
 */
export function setPinned(pinned: boolean): boolean {
  if (typeof pinned !== 'boolean' || snapshot.pinned === pinned) return false;
  persistPin(pinned);
  publish({ pinned });
  return true;
}

/** Flip the pinned state; returns `true` when it changed. */
export function togglePinned(): boolean {
  return setPinned(!snapshot.pinned);
}

/**
 * Restore the default pinned=true and clear the persisted preference
 * (test/reset seam; not called by the UI).
 */
export function resetTaskPanePinState(): void {
  clearPersistedPin();
  snapshot = DEFAULT_SNAPSHOT;
  for (const listener of [...LISTENERS]) listener();
}

hydrateTaskPanePin();
