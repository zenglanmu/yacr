// Mechanical heads-up view toolbar visibility: one versioned localStorage
// preference.
//
// The View menu's Show/Hide View Toolbar row — the official "View (Heads-Up)"
// overall switch — owns one presentation choice: whether the floating heads-up
// view toolbar is shown. It is not a document property, not a command and never
// sent over IPC. One versioned key `yacr.mechanical.headsupToolbar` holds
// `{ "version": 1, "visible": boolean }`; closing and reopening the app keeps
// the toolbar hidden or shown as the user left it.
//
// The module hydrates that key safely at load: absent or blocked storage
// (private mode), malformed JSON, a mismatched version and a non-boolean
// `visible` all fall back to the default (visible). Every storage access is
// wrapped, so a blocked or full store leaves the in-memory session behaviour
// intact and never throws. Only this one key is read, written or removed; no
// other browser storage or key is touched.
//
// This is the one shared store the floating toolbar and the View menu read
// through `useSyncExternalStore`; the internal rows, dropdown menus, open-menu
// suppression and the Confirmation Corner keep their own state and are
// untouched by this flag.
//
// Publication is immutable: every change publishes a new frozen snapshot. No
// DOM, IPC, command or React is referenced here.

/** The single browser-storage key for the heads-up toolbar preference. */
export const HEADSUP_VISIBLE_STORAGE_KEY = 'yacr.mechanical.headsupToolbar';

/** The persisted schema version written by this module. */
export const HEADSUP_VISIBLE_STORAGE_VERSION = 1;

/** Refuse absurdly large payloads instead of parsing them. */
const MAX_RAW_LENGTH = 1024;

/** The `Storage` surface this module needs. */
interface HeadsUpVisibleStorage {
  getItem(key: string): string | null;
  setItem(key: string, value: string): void;
  removeItem(key: string): void;
}

/** The published heads-up toolbar visibility state. */
export interface HeadsUpVisibleSnapshot {
  /** Whether the mechanical heads-up view toolbar is shown (default true). */
  readonly visible: boolean;
}

const DEFAULT_SNAPSHOT: HeadsUpVisibleSnapshot = Object.freeze({ visible: true });

let snapshot: HeadsUpVisibleSnapshot = DEFAULT_SNAPSHOT;
const LISTENERS = new Set<() => void>();

function publish(next: HeadsUpVisibleSnapshot): void {
  snapshot = Object.freeze(next);
  for (const listener of [...LISTENERS]) listener();
}

/**
 * The page's `localStorage`, or `null` when it is absent or blocked.
 *
 * Reading the property itself can throw in some privacy modes, so the read is
 * inside the `try` rather than only the method calls.
 */
function activeStorage(): HeadsUpVisibleStorage | null {
  try {
    const storage = (globalThis as { readonly localStorage?: HeadsUpVisibleStorage }).localStorage;
    return storage ?? null;
  } catch {
    return null;
  }
}

/** Parse the raw payload, or `null` when it is not a valid version 1 choice. */
function parsePersisted(raw: string | null): boolean | null {
  if (typeof raw !== 'string' || raw.length === 0 || raw.length > MAX_RAW_LENGTH) return null;
  let parsed: unknown;
  try {
    parsed = JSON.parse(raw);
  } catch {
    return null;
  }
  if (typeof parsed !== 'object' || parsed === null || Array.isArray(parsed)) return null;
  const record = parsed as { readonly version?: unknown; readonly visible?: unknown };
  if (record.version !== HEADSUP_VISIBLE_STORAGE_VERSION) return null;
  if (typeof record.visible !== 'boolean') return null;
  return record.visible;
}

function readPersistedVisible(): boolean | null {
  const storage = activeStorage();
  if (storage === null) return null;
  try {
    return parsePersisted(storage.getItem(HEADSUP_VISIBLE_STORAGE_KEY));
  } catch {
    return null;
  }
}

function persistVisible(visible: boolean): void {
  const storage = activeStorage();
  if (storage === null) return;
  try {
    storage.setItem(
      HEADSUP_VISIBLE_STORAGE_KEY,
      JSON.stringify({ version: HEADSUP_VISIBLE_STORAGE_VERSION, visible }),
    );
  } catch {
    // Blocked or full storage: the in-memory session behaviour still applies.
  }
}

function clearPersistedVisible(): void {
  const storage = activeStorage();
  if (storage === null) return;
  try {
    storage.removeItem(HEADSUP_VISIBLE_STORAGE_KEY);
  } catch {
    // A refused clear leaves the entry; the session keeps its default state.
  }
}

/** The current heads-up toolbar visibility state (stable until it changes). */
export function headsupVisibleSnapshot(): HeadsUpVisibleSnapshot {
  return snapshot;
}

/**
 * The toolbar visibility as a bare boolean for `useSyncExternalStore`.
 *
 * The published snapshot is an object (`{ visible }`), so passing the snapshot
 * itself into a truthiness gate stays true when `visible` is false. This
 * selector returns the primitive instead; the floating toolbar reads the
 * boolean, while the menu's checkmark still reads
 * `headsupVisibleSnapshot().visible`.
 */
export function headsupToolbarVisible(): boolean {
  return snapshot.visible;
}

/** Subscribe to heads-up toolbar visibility changes; returns the unsubscribe function. */
export function subscribeHeadsUpVisible(listener: () => void): () => void {
  LISTENERS.add(listener);
  return () => { LISTENERS.delete(listener); };
}

/**
 * Load the persisted visibility into the published snapshot.
 *
 * Called once at module load; exported as the test seam for simulating a
 * restart with a stored preference. An absent or invalid value falls back to
 * the default (visible) without writing storage.
 */
export function hydrateHeadsUpVisible(): void {
  const stored = readPersistedVisible();
  const visible = stored === null ? true : stored;
  if (visible === snapshot.visible) return;
  publish({ visible });
}

/**
 * Show or hide the heads-up view toolbar explicitly.
 *
 * Repeating the current state publishes nothing and writes nothing. A real
 * change persists the versioned preference; a blocked or full store keeps the
 * in-memory change. Showing the toolbar again restores the same 13 rows;
 * hiding it changes no row, menu or layout.
 */
export function setHeadsUpVisible(visible: boolean): void {
  if (snapshot.visible === visible) return;
  persistVisible(visible);
  publish({ visible });
}

/**
 * Flip the heads-up view toolbar visibility and persist the new state.
 *
 * Chrome-local like the Task Pane and CommandManager toggles: no CAD command,
 * no IPC payload and no storage key beyond the one above.
 */
export function toggleHeadsUpVisible(): void {
  const visible = !snapshot.visible;
  persistVisible(visible);
  publish({ visible });
}

/**
 * Restore the visible default and clear the persisted preference; test/reset
 * seam, not called by the UI.
 */
export function resetHeadsUpVisibleState(): void {
  clearPersistedVisible();
  snapshot = DEFAULT_SNAPSHOT;
  for (const listener of [...LISTENERS]) listener();
}

hydrateHeadsUpVisible();
