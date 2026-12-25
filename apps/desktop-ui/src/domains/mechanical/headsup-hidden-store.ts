// Mechanical heads-up view toolbar hidden rows: one versioned localStorage
// preference.
//
// The reference's Customize dialog lets a user hide individual heads-up buttons
// without removing the toolbar itself. This build keeps that same scope: one
// persisted choice naming real rows from `MECHANICAL_HEADSUP_ITEMS` that are
// not rendered. It is chrome-local presentation state: not a document property,
// not a CAD command and never sent over IPC. One versioned key
// `yacr.mechanical.headsupHidden` holds `{ "version": 1, "hidden": [...] }`.
//
// The initial state hides nothing (all 13 real rows are shown). At least one
// row always stays visible: hiding the last visible row is refused (`false`, no
// publish, no write) and the dialog disables that checkbox; a stored payload
// that hides every real row falls back to the all-visible default. Hiding a row
// leaves its position in the persisted order untouched, so showing it again
// restores that position. The View menu's overall toolbar switch owns a
// different key and file; this store never touches it.
//
// Stored data is untrusted input. Absent or blocked storage, malformed JSON,
// a mismatched version and a non-array `hidden` fall back to the default.
// Unknown ids, non-string entries and duplicates are dropped; the surviving ids
// are canonicalised to registered row order. Every storage access is wrapped,
// so a blocked or full store leaves the in-memory session behaviour intact and
// never throws. Only this one key is read, written or removed; no other
// browser storage or key is touched.
//
// Publication is immutable: every change publishes a new frozen snapshot. No
// DOM, IPC, command or React is referenced here.
import { MECHANICAL_HEADSUP_ITEMS } from './headsup.ts';

/** The single browser-storage key for hidden heads-up rows. */
export const HEADSUP_HIDDEN_STORAGE_KEY = 'yacr.mechanical.headsupHidden';

/** The persisted schema version written by this module. */
export const HEADSUP_HIDDEN_STORAGE_VERSION = 1;

/** Refuse absurdly large payloads instead of parsing them. */
const MAX_RAW_LENGTH = 4096;

const REAL_IDS: readonly string[] = Object.freeze(
  MECHANICAL_HEADSUP_ITEMS.map(item => item.id),
);
const REAL_ID_SET: ReadonlySet<string> = new Set(REAL_IDS);
const NO_HIDDEN: ReadonlySet<string> = new Set<string>();

/** The `Storage` surface this module needs. */
interface HeadsUpHiddenStorage {
  getItem(key: string): string | null;
  setItem(key: string, value: string): void;
  removeItem(key: string): void;
}

/** The published heads-up hidden-row state. */
export interface HeadsUpHiddenSnapshot {
  /** Real heads-up row ids hidden from the floating toolbar; empty means all shown. */
  readonly hiddenIds: ReadonlySet<string>;
}

const DEFAULT_SNAPSHOT: HeadsUpHiddenSnapshot = Object.freeze({ hiddenIds: NO_HIDDEN });

let snapshot: HeadsUpHiddenSnapshot = DEFAULT_SNAPSHOT;
const LISTENERS = new Set<() => void>();

function isRealId(value: unknown): value is string {
  return typeof value === 'string' && REAL_ID_SET.has(value);
}

/** Keep only real ids, in registered row order, with no duplicate. */
function canonicalHidden(ids: Iterable<string>): readonly string[] {
  const wanted = new Set(ids);
  return REAL_IDS.filter(id => wanted.has(id));
}

function sameHidden(left: ReadonlySet<string>, right: readonly string[]): boolean {
  if (left.size !== right.length) return false;
  for (const id of right) {
    if (!left.has(id)) return false;
  }
  return true;
}

function publish(next: HeadsUpHiddenSnapshot): void {
  snapshot = Object.freeze(next);
  for (const listener of [...LISTENERS]) listener();
}

/**
 * The page's `localStorage`, or `null` when it is absent or blocked.
 *
 * Reading the property itself can throw in some privacy modes, so the read is
 * inside the `try` rather than only the method calls.
 */
function activeStorage(): HeadsUpHiddenStorage | null {
  try {
    const storage = (globalThis as { readonly localStorage?: HeadsUpHiddenStorage }).localStorage;
    return storage ?? null;
  } catch {
    return null;
  }
}

/**
 * Parse the raw payload into the hidden real ids, or `null` when the payload
 * is absent, unreadable, another version, the wrong shape or hides every row.
 *
 * Unknown/non-string entries and duplicates are ignored; the surviving ids
 * come back in registered row order. A payload hiding all 13 rows is treated as
 * invalid so hydration falls back to the all-visible default.
 */
export function parseHeadsUpHiddenStorage(raw: string | null): readonly string[] | null {
  if (typeof raw !== 'string' || raw.length === 0 || raw.length > MAX_RAW_LENGTH) return null;
  let parsed: unknown;
  try {
    parsed = JSON.parse(raw);
  } catch {
    return null;
  }
  if (typeof parsed !== 'object' || parsed === null || Array.isArray(parsed)) return null;
  const record = parsed as { readonly version?: unknown; readonly hidden?: unknown };
  if (record.version !== HEADSUP_HIDDEN_STORAGE_VERSION) return null;
  if (!Array.isArray(record.hidden)) return null;
  const requested = new Set<string>();
  for (const entry of record.hidden) {
    if (!isRealId(entry) || requested.has(entry)) continue;
    requested.add(entry);
  }
  if (requested.size >= REAL_IDS.length) return null;
  return canonicalHidden(requested);
}

function readPersistedHidden(): readonly string[] | null {
  const storage = activeStorage();
  if (storage === null) return null;
  try {
    return parseHeadsUpHiddenStorage(storage.getItem(HEADSUP_HIDDEN_STORAGE_KEY));
  } catch {
    return null;
  }
}

function persistHidden(hidden: readonly string[]): void {
  const storage = activeStorage();
  if (storage === null) return;
  try {
    storage.setItem(
      HEADSUP_HIDDEN_STORAGE_KEY,
      JSON.stringify({ version: HEADSUP_HIDDEN_STORAGE_VERSION, hidden }),
    );
  } catch {
    // Blocked or full storage: the in-memory session behaviour still applies.
  }
}

function clearPersistedHidden(): void {
  const storage = activeStorage();
  if (storage === null) return;
  try {
    storage.removeItem(HEADSUP_HIDDEN_STORAGE_KEY);
  } catch {
    // A refused clear leaves the entry; the session keeps its default state.
  }
}

/** The current heads-up hidden-row state (stable until it changes). */
export function headsupHiddenSnapshot(): HeadsUpHiddenSnapshot {
  return snapshot;
}

/** Subscribe to heads-up hidden-row changes; returns the unsubscribe function. */
export function subscribeHeadsUpHidden(listener: () => void): () => void {
  LISTENERS.add(listener);
  return () => { LISTENERS.delete(listener); };
}

/**
 * Load the persisted hidden rows into the published snapshot.
 *
 * Called once at module load; exported as the test seam for simulating a
 * restart with a stored preference. An absent or invalid payload falls back
 * (or repairs) to the all-visible default without writing storage.
 */
export function hydrateHeadsUpHidden(): void {
  const stored = readPersistedHidden();
  const hidden = stored ?? [];
  if (sameHidden(snapshot.hiddenIds, hidden)) return;
  publish({ hiddenIds: new Set(hidden) });
}

/**
 * Show or hide one real heads-up row.
 *
 * Returns `true` only when the hidden set actually changed. An unknown id,
 * repeating the current state, and hiding the last visible row are refused
 * no-ops returning `false` without publishing, notifying listeners or writing
 * storage. A real change persists the versioned preference; a blocked or full
 * store keeps the in-memory change.
 */
export function setHeadsUpItemVisible(id: string, visible: boolean): boolean {
  if (!isRealId(id)) return false;
  const currentlyHidden = snapshot.hiddenIds.has(id);
  const wantHidden = !visible;
  if (currentlyHidden === wantHidden) return false;
  const nextHidden = wantHidden
    ? canonicalHidden([...snapshot.hiddenIds, id])
    : canonicalHidden([...snapshot.hiddenIds].filter(entry => entry !== id));
  if (nextHidden.length >= REAL_IDS.length) return false;
  persistHidden(nextHidden);
  publish({ hiddenIds: new Set(nextHidden) });
  return true;
}

/**
 * Restore the all-visible default and clear the persisted preference; test/reset
 * seam, not called by the UI.
 */
export function resetHeadsUpHidden(): void {
  clearPersistedHidden();
  if (snapshot.hiddenIds.size === 0) return;
  snapshot = DEFAULT_SNAPSHOT;
  for (const listener of [...LISTENERS]) listener();
}

hydrateHeadsUpHidden();
