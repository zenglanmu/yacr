// Versioned local storage for the concept profile's toolbar chrome state.
//
// The built-in toolbar display preferences and the custom toolbar definitions
// are local to this browser profile / machine: they never enter the document
// or any host call. This module owns the shared storage surface and the
// versioned JSON envelope so both stores validate and persist the same way.
// Storage is treated as hostile: the property itself may throw in private
// modes, `setItem` may refuse a quota, and a stored value may be anything. No
// function here throws; a blocked store simply means the session keeps the
// in-memory state.

/** The storage surface these stores need (a real `Storage` fits). */
export interface ConceptToolbarStorage {
  getItem(key: string): string | null;
  setItem(key: string, value: string): void;
}

/** Local entry for the built-in toolbar visibility and display options. */
export const CONCEPT_TOOLBAR_PREFS_STORAGE_KEY = 'yacr.concept.toolbars';

/** Local entry for the custom toolbar definitions and their visibility. */
export const CONCEPT_TOOLBAR_CUSTOM_STORAGE_KEY = 'yacr.concept.custom-toolbars';

/** Envelope version; a different version is ignored and the store starts at defaults. */
export const CONCEPT_TOOLBAR_STORAGE_VERSION = 1;

/** Largest stored JSON accepted; larger values are treated as corrupt. */
export const CONCEPT_TOOLBAR_STORAGE_MAX_CHARS = 256 * 1024;

/** The page's `localStorage`, or `null` when it is absent or blocked. */
export function defaultConceptToolbarStorage(): ConceptToolbarStorage | null {
  try {
    const storage = (globalThis as { readonly localStorage?: ConceptToolbarStorage }).localStorage;
    return storage ?? null;
  } catch {
    return null;
  }
}

/** Unwrap `{version, data}` from a raw stored string; `null` when unusable. */
export function parseConceptToolbarEnvelope(raw: unknown): unknown {
  if (typeof raw !== 'string' || raw.length === 0 || raw.length > CONCEPT_TOOLBAR_STORAGE_MAX_CHARS) {
    return null;
  }
  try {
    const parsed: unknown = JSON.parse(raw);
    if (typeof parsed !== 'object' || parsed === null || Array.isArray(parsed)) return null;
    const record = parsed as Record<string, unknown>;
    if (record.version !== CONCEPT_TOOLBAR_STORAGE_VERSION) return null;
    if (!Object.prototype.hasOwnProperty.call(record, 'data')) return null;
    return record.data;
  } catch {
    return null;
  }
}

/** Wrap data in the versioned envelope. The caller keeps the payload finite. */
export function serializeConceptToolbarEnvelope(data: unknown): string {
  return JSON.stringify({ version: CONCEPT_TOOLBAR_STORAGE_VERSION, data });
}

/** Read one entry and unwrap it; `null` when absent, corrupt, old or refused. */
export function readConceptToolbarEnvelope(
  storage: ConceptToolbarStorage | null,
  key: string,
): unknown {
  if (storage === null) return null;
  try {
    return parseConceptToolbarEnvelope(storage.getItem(key));
  } catch {
    return null;
  }
}

/** Write one versioned entry. `false` when storage is absent or refused the write. */
export function writeConceptToolbarEnvelope(
  storage: ConceptToolbarStorage | null,
  key: string,
  data: unknown,
): boolean {
  if (storage === null) return false;
  try {
    const raw = serializeConceptToolbarEnvelope(data);
    if (raw.length > CONCEPT_TOOLBAR_STORAGE_MAX_CHARS) return false;
    storage.setItem(key, raw);
    return true;
  } catch {
    return false;
  }
}
