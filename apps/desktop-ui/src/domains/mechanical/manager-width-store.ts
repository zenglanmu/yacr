// The mechanical left manager's width: chrome-local persisted UI state.
//
// The separator built into `DomainTray` resizes only the DOM flex column of the
// mechanical manager; the width is presentation state, never sent over IPC and
// never written to the document. It is remembered in one versioned
// `localStorage` entry (`yacr.mechanical.managerWidth`, JSON
// `{version:1,width:number}`) so a restart reopens the manager at the same
// width. `useSyncExternalStore` reads the referentially stable snapshot.
//
// Stored data is untrusted input: unreadable JSON, another version, a missing
// or non-number width, a non-finite value or an absurdly large payload all
// degrade to the default 286. A finite width outside the legal 220..520 range
// is clamped by the shared `clampTrayWidth` (the same rule the pointer and
// keyboard paths use), so even a hand-edited entry can never reach the layout
// outside the contract. Hydration never writes back. A blocked or throwing
// storage never breaks the session; the in-memory state still works and simply
// is not persisted. No DOM, IPC or React is referenced here; the only host
// surface touched is `localStorage`.
import { TRAY_WIDTH_DEFAULT, clampTrayWidth } from './tray-resize.ts';

/** The observable manager width. */
export interface ManagerWidthSnapshot {
  /** The current manager width in CSS pixels (286 by default). */
  readonly width: number;
}

/** The single storage key owned by the mechanical manager width. */
export const MANAGER_WIDTH_STORAGE_KEY = 'yacr.mechanical.managerWidth';

/** Bump when the stored shape changes incompatibly; other versions default. */
export const MANAGER_WIDTH_STORAGE_VERSION = 1;

/** Refuse absurdly large payloads instead of parsing them. */
const MAX_RAW_LENGTH = 4096;

/** A storage slice (a real `Storage` fits; tests inject fakes). */
export interface ManagerWidthStorage {
  getItem(key: string): string | null;
  setItem(key: string, value: string): void;
  removeItem(key: string): void;
}

/** `undefined` = use the host storage; `null` = disabled; object = injected. */
let storageOverride: ManagerWidthStorage | null | undefined;

const DEFAULT_SNAPSHOT: ManagerWidthSnapshot = Object.freeze({ width: TRAY_WIDTH_DEFAULT });

let snapshot: ManagerWidthSnapshot = DEFAULT_SNAPSHOT;
let loaded = false;
const LISTENERS = new Set<() => void>();

/** The page's `localStorage`, or `null` when it is absent or blocked. */
function activeStorage(): ManagerWidthStorage | null {
  if (storageOverride !== undefined) return storageOverride;
  try {
    const storage = (globalThis as { readonly localStorage?: ManagerWidthStorage }).localStorage;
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
 * Parse a raw stored payload into a legal manager width.
 *
 * Returns `null` when the payload is absent, unreadable, another version, of
 * the wrong shape or names a missing/non-number/non-finite width (the store
 * then keeps the default 286). A finite width is clamped with the shared
 * `clampTrayWidth`, so an out-of-range stored value becomes the nearest bound
 * and a fractional one is rounded to whole pixels. Hydration never writes back.
 */
export function parseManagerWidthStorage(raw: unknown): number | null {
  if (typeof raw !== 'string' || raw.length === 0 || raw.length > MAX_RAW_LENGTH) return null;
  let parsed: unknown;
  try {
    parsed = JSON.parse(raw);
  } catch {
    return null;
  }
  if (!isRecord(parsed)) return null;
  if (parsed.version !== MANAGER_WIDTH_STORAGE_VERSION) return null;
  const width = parsed.width;
  if (typeof width !== 'number' || !Number.isFinite(width)) return null;
  return clampTrayWidth(width);
}

function readStoredWidth(storage: ManagerWidthStorage | null): number | null {
  if (storage === null) return null;
  try {
    return parseManagerWidthStorage(storage.getItem(MANAGER_WIDTH_STORAGE_KEY));
  } catch {
    return null;
  }
}

/** Serialize only the version and the width. */
function serializeWidth(width: number): string {
  return JSON.stringify({ version: MANAGER_WIDTH_STORAGE_VERSION, width });
}

function persistWidth(width: number): void {
  const storage = activeStorage();
  if (storage === null) return;
  try {
    storage.setItem(MANAGER_WIDTH_STORAGE_KEY, serializeWidth(width));
  } catch {
    // Quota/private mode: keep the in-memory state, skip persistence.
  }
}

function clearPersisted(): void {
  const storage = activeStorage();
  if (storage === null) return;
  try {
    storage.removeItem(MANAGER_WIDTH_STORAGE_KEY);
  } catch {
    // A refused clear leaves the entry; the session keeps its default state.
  }
}

/** Read the stored width once per launch, before any caller observes it. */
function ensureLoaded(): void {
  if (loaded) return;
  loaded = true;
  const stored = readStoredWidth(activeStorage());
  if (stored !== null && stored !== snapshot.width) {
    snapshot = Object.freeze({ width: stored });
  }
}

/** The current manager width (stable until it changes). */
export function managerWidthSnapshot(): ManagerWidthSnapshot {
  ensureLoaded();
  return snapshot;
}

/** Subscribe to manager width changes; returns the unsubscribe function. */
export function subscribeManagerWidth(listener: () => void): () => void {
  ensureLoaded();
  LISTENERS.add(listener);
  return () => { LISTENERS.delete(listener); };
}

/**
 * Set the manager width.
 *
 * The request is clamped by the shared `clampTrayWidth` (a non-finite width
 * falls back to the default 286). Setting the already-current width is a no-op
 * so subscribers are not woken needlessly and storage is not written again. A
 * real change publishes the frozen snapshot, writes the single storage entry
 * and then notifies subscribers.
 */
export function setManagerWidth(width: number): void {
  ensureLoaded();
  const next = clampTrayWidth(width);
  if (next === snapshot.width) return;
  snapshot = Object.freeze({ width: next });
  persistWidth(next);
  for (const listener of [...LISTENERS]) listener();
}

/**
 * Restore the default 286 and remove the stored entry.
 *
 * Publishing happens only when the width actually changed; clearing the key
 * happens either way, including stale entries while already at the default.
 */
export function resetManagerWidth(): void {
  ensureLoaded();
  clearPersisted();
  if (snapshot.width === TRAY_WIDTH_DEFAULT) return;
  snapshot = DEFAULT_SNAPSHOT;
  for (const listener of [...LISTENERS]) listener();
}

/**
 * Test hook: point the store at an injected storage and forget the cached
 * snapshot. `undefined` returns to the page's own storage; `null` disables
 * persistence for the session.
 */
export function setManagerWidthStorageForTests(
  storage: ManagerWidthStorage | null | undefined,
): void {
  storageOverride = storage;
  loaded = false;
  snapshot = DEFAULT_SNAPSHOT;
}

/** Test hook: re-read the stored width as a fresh launch would (no notification). */
export function reloadManagerWidthForTests(): void {
  loaded = false;
  snapshot = DEFAULT_SNAPSHOT;
  ensureLoaded();
}
