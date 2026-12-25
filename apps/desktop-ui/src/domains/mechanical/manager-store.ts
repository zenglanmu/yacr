// The mechanical left manager's active tab: chrome-local persisted UI state.
//
// The FeatureManager, PropertyManager, ConfigurationManager and DisplayManager
// are one manager strip showing one body at a time. The selected
// manager is presentation state only: it is never sent over IPC and never
// written to the document. It is remembered in one versioned `localStorage`
// entry (`yacr.mechanical.managerActive`, JSON `{version:1,active:'...'}`) so
// the left strip reopens on the same manager after a restart; hidden primary
// tabs still fall back to the first visible primary in `DomainTray`. The
// design-tree feature edit needs to switch the strip to the PropertyManager
// from a tree-row double click, so the selection lives in this tiny external
// store instead of `DomainTray`'s local state. `useSyncExternalStore` reads the
// referentially stable snapshot.
//
// Stored data is untrusted input: unreadable JSON, another version, a missing
// or non-string `active` field, an empty value or an unknown manager id all
// degrade to the default `mechanical.tree` (hydration never writes back). A
// blocked or throwing storage never breaks the session; the in-memory state
// still works and simply is not persisted. No DOM, IPC or React is referenced
// here; the only host surface touched is `localStorage`.
//
// The snapshot shape and the function names are a shared contract: the
// selection breadcrumb lane reads `mechanicalManagerSnapshot` too, and the
// exported names must stay exactly as declared below.
import { MECHANICAL_MANAGER_TABS } from './manager-tabs.ts';

/** The observable manager selection. */
export interface MechanicalManagerSnapshot {
  /** The active tray panel id (`mechanical.tree` by default). */
  readonly active: string;
}

/** The single storage key owned by the active mechanical manager. */
export const MECHANICAL_MANAGER_STORAGE_KEY = 'yacr.mechanical.managerActive';

/** Bump when the stored shape changes incompatibly; other versions default. */
export const MECHANICAL_MANAGER_STORAGE_VERSION = 1;

/** Refuse absurdly large payloads instead of parsing them. */
const MAX_RAW_LENGTH = 4096;

const DEFAULT_MANAGER = 'mechanical.tree';

/** The real manager ids the strip can select (primary + secondary). */
const REAL_MANAGER_IDS: ReadonlySet<string> = new Set([
  ...MECHANICAL_MANAGER_TABS.map(tab => tab.id),
  'mechanical.mates',
  '__drawing',
]);

/** A storage slice (a real `Storage` fits; tests inject fakes). */
export interface MechanicalManagerStorage {
  getItem(key: string): string | null;
  setItem(key: string, value: string): void;
  removeItem(key: string): void;
}

/** `undefined` = use the host storage; `null` = disabled; object = injected. */
let storageOverride: MechanicalManagerStorage | null | undefined;

const DEFAULT_SNAPSHOT: MechanicalManagerSnapshot = Object.freeze({ active: DEFAULT_MANAGER });

let snapshot: MechanicalManagerSnapshot = DEFAULT_SNAPSHOT;
let loaded = false;
const LISTENERS = new Set<() => void>();

/** The page's `localStorage`, or `null` when it is absent or blocked. */
function activeStorage(): MechanicalManagerStorage | null {
  if (storageOverride !== undefined) return storageOverride;
  try {
    const storage = (globalThis as { readonly localStorage?: MechanicalManagerStorage }).localStorage;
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
 * Parse a raw stored payload into a real manager id.
 *
 * Returns `null` when the payload is absent, unreadable, another version, of
 * the wrong shape, empty or names an id no manager can select (the store then
 * keeps the default design tree). Hydration never writes back.
 */
export function parseManagerActiveStorage(raw: unknown): string | null {
  if (typeof raw !== 'string' || raw.length === 0 || raw.length > MAX_RAW_LENGTH) return null;
  let parsed: unknown;
  try {
    parsed = JSON.parse(raw);
  } catch {
    return null;
  }
  if (!isRecord(parsed)) return null;
  if (parsed.version !== MECHANICAL_MANAGER_STORAGE_VERSION) return null;
  const active = parsed.active;
  if (typeof active !== 'string' || !REAL_MANAGER_IDS.has(active)) return null;
  return active;
}

function readStoredActive(storage: MechanicalManagerStorage | null): string | null {
  if (storage === null) return null;
  try {
    return parseManagerActiveStorage(storage.getItem(MECHANICAL_MANAGER_STORAGE_KEY));
  } catch {
    return null;
  }
}

/** Serialize only the version and the active manager id. */
function serializeActive(active: string): string {
  return JSON.stringify({ version: MECHANICAL_MANAGER_STORAGE_VERSION, active });
}

function persistActive(active: string): void {
  const storage = activeStorage();
  if (storage === null) return;
  try {
    storage.setItem(MECHANICAL_MANAGER_STORAGE_KEY, serializeActive(active));
  } catch {
    // Quota/private mode: keep the in-memory state, skip persistence.
  }
}

function clearPersisted(): void {
  const storage = activeStorage();
  if (storage === null) return;
  try {
    storage.removeItem(MECHANICAL_MANAGER_STORAGE_KEY);
  } catch {
    // A refused clear leaves the entry; the session keeps its default state.
  }
}

/** Read the stored active manager once per launch, before any caller observes it. */
function ensureLoaded(): void {
  if (loaded) return;
  loaded = true;
  const stored = readStoredActive(activeStorage());
  if (stored !== null && stored !== snapshot.active) {
    snapshot = Object.freeze({ active: stored });
  }
}

/** The current manager selection (stable until it changes). */
export function mechanicalManagerSnapshot(): MechanicalManagerSnapshot {
  ensureLoaded();
  return snapshot;
}

/** Subscribe to manager selection changes; returns the unsubscribe function. */
export function subscribeMechanicalManager(listener: () => void): () => void {
  ensureLoaded();
  LISTENERS.add(listener);
  return () => { LISTENERS.delete(listener); };
}

/**
 * Select one manager panel.
 *
 * An empty id is ignored: the strip always renders one manager. Selecting the
 * already-active manager is a no-op so subscribers are not woken needlessly and
 * storage is not written again. A real change publishes the snapshot, writes
 * the single storage entry and then notifies subscribers.
 */
export function setMechanicalManager(id: string): void {
  ensureLoaded();
  const next = id.trim();
  if (next === '' || next === snapshot.active) return;
  snapshot = Object.freeze({ active: next });
  persistActive(next);
  for (const listener of [...LISTENERS]) listener();
}

/**
 * Restore the default design tree and remove the stored entry.
 *
 * Publishing happens only when the active manager actually changed; clearing
 * the key happens either way, including stale entries at the default.
 */
export function resetMechanicalManager(): void {
  ensureLoaded();
  clearPersisted();
  if (snapshot.active === DEFAULT_MANAGER) return;
  snapshot = DEFAULT_SNAPSHOT;
  for (const listener of [...LISTENERS]) listener();
}

/**
 * Test hook: point the store at an injected storage and forget the cached
 * snapshot. `undefined` returns to the page's own storage; `null` disables
 * persistence for the session.
 */
export function setMechanicalManagerStorageForTests(
  storage: MechanicalManagerStorage | null | undefined,
): void {
  storageOverride = storage;
  loaded = false;
  snapshot = DEFAULT_SNAPSHOT;
}

/** Test hook: re-read the active storage as a fresh launch would (no notification). */
export function reloadMechanicalManagerForTests(): void {
  loaded = false;
  snapshot = DEFAULT_SNAPSHOT;
  ensureLoaded();
}
