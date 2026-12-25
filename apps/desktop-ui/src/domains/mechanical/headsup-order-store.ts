// Mechanical heads-up view toolbar order: one versioned localStorage
// preference.
//
// The official heads-up toolbar supports reordering its buttons by dragging
// them while Customize is active. This build keeps the reorder interaction
// always available on the floating toolbar; dragging a button off the toolbar
// hides it through the separate hidden-row store, and this store owns only the
// left-to-right order of the 13 real toolbar rows. It is chrome-local
// presentation state: not a document property, not a CAD command and never
// sent over IPC. One versioned key `yacr.mechanical.headsupOrder` holds
// `{ "version": 1, "order": [...] }`.
//
// Stored data is untrusted input. Absent or blocked storage, malformed JSON,
// a mismatched version and a non-array `order` fall back to the registered
// default order. Unknown ids, non-string entries and duplicates are dropped;
// any real id missing from the stored list is appended in its registered
// order, so the published order always names all 13 rows exactly once. Every
// storage access is wrapped, so a blocked or full store leaves the in-memory
// session behaviour intact and never throws. Only this one key is read,
// written or removed; no other browser storage or key is touched.
//
// Publication is immutable: every change publishes a new frozen snapshot. No
// DOM, IPC, command or React is referenced here.
import { MECHANICAL_HEADSUP_ITEMS } from './headsup.ts';

/** The single browser-storage key for the heads-up toolbar order. */
export const HEADSUP_ORDER_STORAGE_KEY = 'yacr.mechanical.headsupOrder';

/** The persisted schema version written by this module. */
export const HEADSUP_ORDER_STORAGE_VERSION = 1;

/** Refuse absurdly large payloads instead of parsing them. */
const MAX_RAW_LENGTH = 4096;

/** The registered default left-to-right order of the 13 real row ids. */
export const HEADSUP_DEFAULT_ORDER: readonly string[] = Object.freeze(
  MECHANICAL_HEADSUP_ITEMS.map(item => item.id),
);

const REAL_IDS: ReadonlySet<string> = new Set(HEADSUP_DEFAULT_ORDER);

/** The `Storage` surface this module needs. */
interface HeadsUpOrderStorage {
  getItem(key: string): string | null;
  setItem(key: string, value: string): void;
  removeItem(key: string): void;
}

/** The published heads-up toolbar order state. */
export interface HeadsUpOrderSnapshot {
  /** The left-to-right order of the 13 real heads-up row ids. */
  readonly order: readonly string[];
}

const DEFAULT_SNAPSHOT: HeadsUpOrderSnapshot = Object.freeze({
  order: HEADSUP_DEFAULT_ORDER,
});

let snapshot: HeadsUpOrderSnapshot = DEFAULT_SNAPSHOT;
const LISTENERS = new Set<() => void>();

function isRealId(value: unknown): value is string {
  return typeof value === 'string' && REAL_IDS.has(value);
}

function sameOrder(left: readonly string[], right: readonly string[]): boolean {
  if (left.length !== right.length) return false;
  for (let index = 0; index < left.length; index += 1) {
    if (left[index] !== right[index]) return false;
  }
  return true;
}

function publish(next: HeadsUpOrderSnapshot): void {
  snapshot = Object.freeze(next);
  for (const listener of [...LISTENERS]) listener();
}

/**
 * The page's `localStorage`, or `null` when it is absent or blocked.
 *
 * Reading the property itself can throw in some privacy modes, so the read is
 * inside the `try` rather than only the method calls.
 */
function activeStorage(): HeadsUpOrderStorage | null {
  try {
    const storage = (globalThis as { readonly localStorage?: HeadsUpOrderStorage }).localStorage;
    return storage ?? null;
  } catch {
    return null;
  }
}

/**
 * Parse the raw payload into a complete order of real ids, or `null` when the
 * payload is absent, unreadable, another version or the wrong shape.
 *
 * Unknown/non-string entries and duplicates are ignored and missing real ids
 * are appended in registered order.
 */
export function parseHeadsUpOrderStorage(raw: string | null): readonly string[] | null {
  if (typeof raw !== 'string' || raw.length === 0 || raw.length > MAX_RAW_LENGTH) return null;
  let parsed: unknown;
  try {
    parsed = JSON.parse(raw);
  } catch {
    return null;
  }
  if (typeof parsed !== 'object' || parsed === null || Array.isArray(parsed)) return null;
  const record = parsed as { readonly version?: unknown; readonly order?: unknown };
  if (record.version !== HEADSUP_ORDER_STORAGE_VERSION) return null;
  if (!Array.isArray(record.order)) return null;
  const seen = new Set<string>();
  const order: string[] = [];
  for (const entry of record.order) {
    if (!isRealId(entry) || seen.has(entry)) continue;
    seen.add(entry);
    order.push(entry);
  }
  for (const id of HEADSUP_DEFAULT_ORDER) {
    if (seen.has(id)) continue;
    seen.add(id);
    order.push(id);
  }
  return order;
}

function readPersistedOrder(): readonly string[] | null {
  const storage = activeStorage();
  if (storage === null) return null;
  try {
    return parseHeadsUpOrderStorage(storage.getItem(HEADSUP_ORDER_STORAGE_KEY));
  } catch {
    return null;
  }
}

function persistOrder(order: readonly string[]): void {
  const storage = activeStorage();
  if (storage === null) return;
  try {
    storage.setItem(
      HEADSUP_ORDER_STORAGE_KEY,
      JSON.stringify({ version: HEADSUP_ORDER_STORAGE_VERSION, order }),
    );
  } catch {
    // Blocked or full storage: the in-memory session behaviour still applies.
  }
}

function clearPersistedOrder(): void {
  const storage = activeStorage();
  if (storage === null) return;
  try {
    storage.removeItem(HEADSUP_ORDER_STORAGE_KEY);
  } catch {
    // A refused clear leaves the entry; the session keeps its default state.
  }
}

/** The current heads-up toolbar order state (stable until it changes). */
export function headsupOrderSnapshot(): HeadsUpOrderSnapshot {
  return snapshot;
}

/** Subscribe to heads-up toolbar order changes; returns the unsubscribe function. */
export function subscribeHeadsUpOrder(listener: () => void): () => void {
  LISTENERS.add(listener);
  return () => { LISTENERS.delete(listener); };
}

/**
 * Load the persisted order into the published snapshot.
 *
 * Called once at module load; exported as the test seam for simulating a
 * restart with a stored order. An absent or invalid payload falls back
 * (or repairs) without writing storage.
 */
export function hydrateHeadsUpOrder(): void {
  const stored = readPersistedOrder();
  const order = stored ?? HEADSUP_DEFAULT_ORDER;
  if (sameOrder(order, snapshot.order)) return;
  publish({ order });
}

/**
 * Move one real row before another real row, or to the end with `beforeId
 * null`.
 *
 * Returns `true` only when the order actually changed. An unknown source or
 * target, dropping a row on itself, and a move to the row's current place are
 * refused no-ops returning `false` without publishing, notifying listeners or
 * writing storage.
 */
export function moveHeadsUpItem(id: string, beforeId: string | null): boolean {
  if (!isRealId(id)) return false;
  if (beforeId !== null && (!isRealId(beforeId) || beforeId === id)) return false;
  const current = snapshot.order;
  const from = current.indexOf(id);
  if (from < 0) return false;
  const rest = current.filter((_, index) => index !== from);
  let insertAt: number;
  if (beforeId === null) {
    insertAt = rest.length;
  } else {
    insertAt = rest.indexOf(beforeId);
    if (insertAt < 0) return false;
  }
  const next = [...rest.slice(0, insertAt), id, ...rest.slice(insertAt)];
  if (sameOrder(next, current)) return false;
  const order = Object.freeze(next);
  persistOrder(order);
  publish({ order });
  return true;
}

/**
 * Restore the registered default order and clear the persisted preference;
 * test/reset seam, not called by the UI.
 */
export function resetHeadsUpOrder(): void {
  clearPersistedOrder();
  if (sameOrder(snapshot.order, HEADSUP_DEFAULT_ORDER)) return;
  snapshot = DEFAULT_SNAPSHOT;
  for (const listener of [...LISTENERS]) listener();
}

hydrateHeadsUpOrder();
