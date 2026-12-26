// Mechanical FeatureManager tree options: one versioned localStorage entry.
//
// The design tree's options menu owns one real preference: `Scroll selected
// item into view` decides whether a selection change scrolls the effective
// selected row inside the tree list. It is presentation state only: not a
// document property, not a CAD command and never sent over IPC. It is
// remembered in one versioned `localStorage` entry
// (`yacr.mechanical.treeOptions`, JSON
// `{version:1,scrollSelectedIntoView:boolean}`) so a restart restores the
// choice, mirroring the other mechanical preferences (context toolbar, Task
// Pane pin, ...). No other key or browser storage is touched.
//
// The module hydrates that key safely at load: absent or blocked storage, bad
// JSON, another version, a non-object payload, a missing field or a
// non-boolean field all fall back to the default (`true`) without writing or
// removing storage; unknown extra fields are ignored. A real change writes the
// single versioned entry; a repeated or invalid value is a no-op that writes
// nothing. `resetTreeOptions` restores the default and removes the key even
// when the in-memory state is already at the default (a stale entry is
// cleaned), notifying subscribers only on a real change. Every storage access
// (the property read, getItem, setItem and removeItem) is wrapped, so a
// blocked or full store leaves the in-memory behaviour intact.
//
// Publication is immutable: every change publishes a new frozen snapshot, and
// the default snapshot is frozen too. No storage-DOM-IPC-command-React binding
// is referenced beyond `globalThis.localStorage`; the module owns no React
// hook and no window/document reference.

/** The single storage key owned by the tree options preferences. */
export const TREE_OPTIONS_STORAGE_KEY = 'yacr.mechanical.treeOptions';

/** Bump when the stored shape changes; other versions fall back to the defaults. */
export const TREE_OPTIONS_STORAGE_VERSION = 1;

/** Refuse absurdly large payloads instead of parsing them. */
const MAX_RAW_LENGTH = 4096;

/** A storage slice (a real `Storage` fits; tests inject fakes). */
export interface TreeOptionsStorage {
  getItem(key: string): string | null;
  setItem(key: string, value: string): void;
  removeItem(key: string): void;
}

/** `undefined` = use the host storage; `null` = disabled; object = injected. */
let storageOverride: TreeOptionsStorage | null | undefined;

/** The published tree option preferences. */
export interface TreeOptions {
  /** Whether a selection change scrolls the selected tree row into view (default true). */
  readonly scrollSelectedIntoView: boolean;
}

const DEFAULT_OPTIONS: TreeOptions = Object.freeze({
  scrollSelectedIntoView: true,
});

let snapshot: TreeOptions = DEFAULT_OPTIONS;
const LISTENERS = new Set<() => void>();

/** The page's `localStorage`, or `null` when it is absent or blocked. */
function activeStorage(): TreeOptionsStorage | null {
  if (storageOverride !== undefined) return storageOverride;
  try {
    const holder = globalThis as unknown as {
      readonly [name: string]: TreeOptionsStorage | undefined;
    };
    const storage = holder.localStorage;
    return storage ?? null;
  } catch {
    // Private modes may throw on property access: no persisted state.
    return null;
  }
}

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === 'object' && value !== null && !Array.isArray(value);
}

/**
 * Parse a raw stored payload into a real preference snapshot.
 *
 * Returns `null` when the payload is absent, unreadable, another version, not
 * an object, or the required preference is missing or not a boolean (the store
 * then keeps the default and never writes back). Unknown extra fields are
 * ignored.
 */
export function parseTreeOptionsStorage(raw: unknown): TreeOptions | null {
  if (typeof raw !== 'string' || raw.length === 0 || raw.length > MAX_RAW_LENGTH) return null;
  let parsed: unknown;
  try {
    parsed = JSON.parse(raw);
  } catch {
    return null;
  }
  if (!isRecord(parsed)) return null;
  if (parsed.version !== TREE_OPTIONS_STORAGE_VERSION) return null;
  const scrollSelectedIntoView = parsed.scrollSelectedIntoView;
  if (typeof scrollSelectedIntoView !== 'boolean') return null;
  return Object.freeze({ scrollSelectedIntoView });
}

function readStored(storage: TreeOptionsStorage | null): TreeOptions | null {
  if (storage === null) return null;
  try {
    return parseTreeOptionsStorage(storage.getItem(TREE_OPTIONS_STORAGE_KEY));
  } catch {
    return null;
  }
}

/** Serialize only the version and the real preference. */
function serialize(state: TreeOptions): string {
  return JSON.stringify({
    version: TREE_OPTIONS_STORAGE_VERSION,
    scrollSelectedIntoView: state.scrollSelectedIntoView,
  });
}

function persist(state: TreeOptions): void {
  const storage = activeStorage();
  if (storage === null) return;
  try {
    storage.setItem(TREE_OPTIONS_STORAGE_KEY, serialize(state));
  } catch {
    // Quota/private mode: keep the in-memory state, skip persistence.
  }
}

function clearPersisted(): void {
  const storage = activeStorage();
  if (storage === null) return;
  try {
    storage.removeItem(TREE_OPTIONS_STORAGE_KEY);
  } catch {
    // A refused clear leaves the entry; the session keeps its current state.
  }
}

/**
 * Load the persisted preference into the published snapshot.
 *
 * Called once at module load; exported as the test seam for simulating a
 * restart with a stored preference. An absent or invalid value falls back to
 * the default without writing or removing storage. Notification happens only
 * when the in-memory state really changes.
 */
export function hydrateTreeOptions(): void {
  const stored = readStored(activeStorage());
  const next = stored === null ? DEFAULT_OPTIONS : stored;
  if (next.scrollSelectedIntoView === snapshot.scrollSelectedIntoView) return;
  publish(next);
}

function publish(next: TreeOptions): void {
  snapshot = Object.freeze(next);
  for (const listener of [...LISTENERS]) listener();
}

/** The current preference state (referentially stable until something changes). */
export function treeOptionsSnapshot(): TreeOptions {
  return snapshot;
}

/** Subscribe to preference changes; returns the unsubscribe function. */
export function subscribeTreeOptions(listener: () => void): () => void {
  LISTENERS.add(listener);
  return () => { LISTENERS.delete(listener); };
}

/**
 * Enable or disable scrolling the selected tree row into view.
 *
 * The tree options menu's `Scroll selected item into view` item sets the state
 * from its checked value. Repeating the current state or passing a non-boolean
 * value is a no-op that publishes and writes nothing. A real change writes the
 * single versioned key. Turning the option off stops later selection changes
 * from scrolling; it does not scroll or restore the list. Turning it back on
 * with a selected row present scrolls that row once (the tree's effect depends
 * on the preference as well as the selected key). A blocked or full storage
 * keeps the in-memory change.
 */
export function setTreeScrollSelectedIntoView(scrollSelectedIntoView: boolean): void {
  if (typeof scrollSelectedIntoView !== 'boolean') return;
  if (snapshot.scrollSelectedIntoView === scrollSelectedIntoView) return;
  const next: TreeOptions = { ...snapshot, scrollSelectedIntoView };
  persist(next);
  publish(next);
}

/**
 * Restore the default (`true`) and remove the stored entry.
 *
 * Cleaning happens even when the in-memory state is already at the default
 * (stale entries are removed); listeners are notified only when the preference
 * actually changed.
 */
export function resetTreeOptions(): void {
  clearPersisted();
  if (snapshot.scrollSelectedIntoView === DEFAULT_OPTIONS.scrollSelectedIntoView) return;
  snapshot = DEFAULT_OPTIONS;
  for (const listener of [...LISTENERS]) listener();
}

/**
 * Test hook: point the store at an injected storage and forget the cached
 * snapshot. `undefined` returns to the page's own storage; `null` disables
 * persistence for the session.
 */
export function setTreeOptionsStorageForTests(
  storage: TreeOptionsStorage | null | undefined,
): void {
  storageOverride = storage;
  snapshot = DEFAULT_OPTIONS;
  hydrateTreeOptions();
}

/** Test hook: re-read the active storage as a fresh launch would. */
export function reloadTreeOptionsForTests(): void {
  snapshot = DEFAULT_OPTIONS;
  hydrateTreeOptions();
}

hydrateTreeOptions();
