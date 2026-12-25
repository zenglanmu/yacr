// Mechanical Simplified Interface: one versioned localStorage preference.
//
// The View menu's Simplified Interface row owns one chrome-local presentation
// choice: whether the mechanical shell presents the abridged interface. It is
// not a document property, not a command and never sent over IPC. One versioned
// key `yacr.mechanical.simplifiedInterface` holds
// `{ "version": 1, "simplified": boolean }`; closing and reopening the app keeps
// the mode as the user left it.
//
// The module hydrates that key safely at load: absent or blocked storage
// (private mode), malformed JSON, a mismatched version and a non-boolean
// `simplified` all fall back to the default (off). Every storage access is
// wrapped, so a blocked or full store leaves the in-memory session behaviour
// intact and never throws. Only this one key is read, written or removed; no
// other browser storage or key is touched.
//
// This is the one shared store the mechanical shell, the View menu and the
// status-bar readout read through `useSyncExternalStore`. The heads-up toolbar
// rows and the Task Pane's tab visibility, order and default preferences keep
// their own stores; this flag never rewrites those preferences and both
// surfaces only derive their rendered subset from it. The Confirmation Corner
// and the menus keep their own stores as well.
//
// Publication is immutable: every change publishes a new frozen snapshot. No
// DOM, IPC, command or React is referenced here.

/** The single browser-storage key for the Simplified Interface preference. */
export const SIMPLIFIED_INTERFACE_STORAGE_KEY = 'yacr.mechanical.simplifiedInterface';

/** The persisted schema version written by this module. */
export const SIMPLIFIED_INTERFACE_STORAGE_VERSION = 1;

/** Refuse absurdly large payloads instead of parsing them. */
const MAX_RAW_LENGTH = 1024;

/** The `Storage` surface this module needs. */
interface SimplifiedInterfaceStorage {
  getItem(key: string): string | null;
  setItem(key: string, value: string): void;
  removeItem(key: string): void;
}

/** The published Simplified Interface state. */
export interface SimplifiedInterfaceSnapshot {
  /** Whether the mechanical shell is in Simplified Interface mode (default false). */
  readonly simplified: boolean;
}

const DEFAULT_SNAPSHOT: SimplifiedInterfaceSnapshot = Object.freeze({ simplified: false });

let snapshot: SimplifiedInterfaceSnapshot = DEFAULT_SNAPSHOT;
const LISTENERS = new Set<() => void>();

function publish(next: SimplifiedInterfaceSnapshot): void {
  snapshot = Object.freeze(next);
  for (const listener of [...LISTENERS]) listener();
}

/**
 * The page's `localStorage`, or `null` when it is absent or blocked.
 *
 * Reading the property itself can throw in some privacy modes, so the read is
 * inside the `try` rather than only the method calls.
 */
function activeStorage(): SimplifiedInterfaceStorage | null {
  try {
    const storage = (globalThis as { readonly localStorage?: SimplifiedInterfaceStorage }).localStorage;
    return storage ?? null;
  } catch {
    return null;
  }
}

/**
 * Parse the raw payload into the Simplified Interface choice, or `null` when it
 * is absent, unreadable, another version or not a boolean.
 */
export function parseSimplifiedInterfaceStorage(raw: string | null): boolean | null {
  if (typeof raw !== 'string' || raw.length === 0 || raw.length > MAX_RAW_LENGTH) return null;
  let parsed: unknown;
  try {
    parsed = JSON.parse(raw);
  } catch {
    return null;
  }
  if (typeof parsed !== 'object' || parsed === null || Array.isArray(parsed)) return null;
  const record = parsed as { readonly version?: unknown; readonly simplified?: unknown };
  if (record.version !== SIMPLIFIED_INTERFACE_STORAGE_VERSION) return null;
  if (typeof record.simplified !== 'boolean') return null;
  return record.simplified;
}

function readPersistedSimplified(): boolean | null {
  const storage = activeStorage();
  if (storage === null) return null;
  try {
    return parseSimplifiedInterfaceStorage(storage.getItem(SIMPLIFIED_INTERFACE_STORAGE_KEY));
  } catch {
    return null;
  }
}

function persistSimplified(simplified: boolean): void {
  const storage = activeStorage();
  if (storage === null) return;
  try {
    storage.setItem(
      SIMPLIFIED_INTERFACE_STORAGE_KEY,
      JSON.stringify({ version: SIMPLIFIED_INTERFACE_STORAGE_VERSION, simplified }),
    );
  } catch {
    // Blocked or full storage: the in-memory session behaviour still applies.
  }
}

function clearPersistedSimplified(): void {
  const storage = activeStorage();
  if (storage === null) return;
  try {
    storage.removeItem(SIMPLIFIED_INTERFACE_STORAGE_KEY);
  } catch {
    // A refused clear leaves the entry; the session keeps its default state.
  }
}

/** The current Simplified Interface state (stable until it changes). */
export function simplifiedInterfaceSnapshot(): SimplifiedInterfaceSnapshot {
  return snapshot;
}

/**
 * The Simplified Interface flag as a bare boolean for `useSyncExternalStore`.
 *
 * The published snapshot is an object (`{ simplified }`), so passing the
 * snapshot itself into a truthiness gate stays true when `simplified` is
 * false. This selector returns the primitive instead; the heads-up toolbar and
 * status bar read the boolean, while the menu's checkmark reads
 * `simplifiedInterfaceSnapshot().simplified`.
 */
export function simplifiedInterfaceEnabled(): boolean {
  return snapshot.simplified;
}

/** Subscribe to Simplified Interface changes; returns the unsubscribe function. */
export function subscribeSimplifiedInterface(listener: () => void): () => void {
  LISTENERS.add(listener);
  return () => { LISTENERS.delete(listener); };
}

/**
 * Load the persisted choice into the published snapshot.
 *
 * Called once at module load; exported as the test seam for simulating a
 * restart with a stored preference. An absent or invalid value falls back to
 * the default (off) without writing storage.
 */
export function hydrateSimplifiedInterface(): void {
  const stored = readPersistedSimplified();
  const simplified = stored === null ? false : stored;
  if (simplified === snapshot.simplified) return;
  publish({ simplified });
}

/**
 * Turn Simplified Interface on or off explicitly.
 *
 * Repeating the current state publishes nothing and writes nothing. A real
 * change persists the versioned preference; a blocked or full store keeps the
 * in-memory change.
 */
export function setSimplifiedInterface(simplified: boolean): void {
  if (snapshot.simplified === simplified) return;
  persistSimplified(simplified);
  publish({ simplified });
}

/**
 * Flip Simplified Interface and persist the new state.
 *
 * Chrome-local like the Task Pane, CommandManager and heads-up visibility
 * toggles: no CAD command, no IPC payload and no storage key beyond the one
 * above.
 */
export function toggleSimplifiedInterface(): void {
  const simplified = !snapshot.simplified;
  persistSimplified(simplified);
  publish({ simplified });
}

/**
 * Restore the off default and clear the persisted preference; test/reset seam,
 * not called by the UI.
 */
export function resetSimplifiedInterfaceState(): void {
  clearPersistedSimplified();
  snapshot = DEFAULT_SNAPSHOT;
  for (const listener of [...LISTENERS]) listener();
}

hydrateSimplifiedInterface();
