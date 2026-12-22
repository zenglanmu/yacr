// Versioned, chrome-local persistence for the Materials tray's thumbnail preview.
//
// The single `localStorage` entry `yacr.concept.materialsView` remembers the
// Auto/Cube/Flat preview mode picked from the Select tab's gear or right-click
// menu. It never enters the document and never crosses the host boundary: a
// reload keeps the last chosen mode in this browser profile. The stored JSON is
// untrusted input: `parseMaterialPreviewMode` accepts only the current version
// and a known mode, and falls back to the default Cube for unreadable, stale or
// unknown data. A blocked or throwing storage is a silent no-op.
//
// The mode list lives here (not in `materials-panel.ts`) so the panel can import
// this module without a cycle; `materials-panel.ts` re-exports both for callers.

/** The three preview modes offered by the right-click/gear menu. */
export type MaterialThumbnailMode = 'auto' | 'cube' | 'flat';

export const MATERIAL_THUMBNAIL_MODES: readonly MaterialThumbnailMode[] = Object.freeze([
  'auto',
  'cube',
  'flat',
]);

/** The mode used when nothing valid is stored. */
export const MATERIAL_THUMBNAIL_DEFAULT_MODE: MaterialThumbnailMode = 'cube';

/** The one storage key used by the thumbnail preview mode. */
export const MATERIAL_PREVIEW_STORAGE_KEY = 'yacr.concept.materialsView';

/** Bump when the stored shape changes incompatibly. */
export const MATERIAL_PREVIEW_STORAGE_VERSION = 1;

/** Refuse absurdly large payloads instead of parsing them. */
const MAX_RAW_LENGTH = 1024;

/** A storage slice (a real `Storage` fits; tests inject fakes). */
export interface MaterialPreviewStorage {
  getItem(key: string): string | null;
  setItem(key: string, value: string): void;
  removeItem?(key: string): void;
}

/** `undefined` = use the host storage; `null` = disabled; object = injected. */
let injectedStorage: MaterialPreviewStorage | null | undefined;

/** Test hook: replace the storage with a fake (or `null` to disable it). */
export function setMaterialPreviewStorageForTests(storage: MaterialPreviewStorage | null): void {
  injectedStorage = storage;
}

/** Test hook: go back to resolving the host `localStorage`. */
export function resetMaterialPreviewStorageForTests(): void {
  injectedStorage = undefined;
}

function resolveStorage(): MaterialPreviewStorage | null {
  if (injectedStorage !== undefined) return injectedStorage;
  try {
    if (typeof localStorage === 'undefined') return null;
    return localStorage;
  } catch {
    // A host that blocks storage access simply has no persisted preference.
    return null;
  }
}

/** Whether a value is one of the three real preview modes. */
export function isMaterialThumbnailMode(value: unknown): value is MaterialThumbnailMode {
  return typeof value === 'string'
    && (MATERIAL_THUMBNAIL_MODES as readonly string[]).includes(value);
}

/** Serialize one mode into the versioned payload; invalid input stores default. */
export function serializeMaterialPreviewMode(mode: unknown): string {
  return JSON.stringify({
    version: MATERIAL_PREVIEW_STORAGE_VERSION,
    mode: isMaterialThumbnailMode(mode) ? mode : MATERIAL_THUMBNAIL_DEFAULT_MODE,
  });
}

/**
 * Parse a stored payload back into a real mode.
 *
 * Anything unreadable, oversized, of another version, or carrying an unknown
 * mode is the default Cube. Extra fields are ignored.
 */
export function parseMaterialPreviewMode(raw: unknown): MaterialThumbnailMode {
  if (typeof raw !== 'string' || raw.length === 0 || raw.length > MAX_RAW_LENGTH) {
    return MATERIAL_THUMBNAIL_DEFAULT_MODE;
  }
  let parsed: unknown;
  try {
    parsed = JSON.parse(raw);
  } catch {
    return MATERIAL_THUMBNAIL_DEFAULT_MODE;
  }
  if (typeof parsed !== 'object' || parsed === null || Array.isArray(parsed)) {
    return MATERIAL_THUMBNAIL_DEFAULT_MODE;
  }
  const record = parsed as Record<string, unknown>;
  if (record.version !== MATERIAL_PREVIEW_STORAGE_VERSION) {
    return MATERIAL_THUMBNAIL_DEFAULT_MODE;
  }
  return isMaterialThumbnailMode(record.mode) ? record.mode : MATERIAL_THUMBNAIL_DEFAULT_MODE;
}

/** Read the raw stored payload; a blocked/throwing storage is `null`. */
export function readMaterialPreviewStorage(
  storage: MaterialPreviewStorage | null = resolveStorage(),
): string | null {
  if (storage === null) return null;
  try {
    const raw = storage.getItem(MATERIAL_PREVIEW_STORAGE_KEY);
    return typeof raw === 'string' ? raw : null;
  } catch {
    return null;
  }
}

/** Write one raw payload; `false` when storage is unavailable or refused. */
export function writeMaterialPreviewStorage(
  raw: string,
  storage: MaterialPreviewStorage | null = resolveStorage(),
): boolean {
  if (storage === null) return false;
  try {
    storage.setItem(MATERIAL_PREVIEW_STORAGE_KEY, raw);
    return true;
  } catch {
    return false;
  }
}

/**
 * Forget the stored choice; `false` when storage is unavailable or refused.
 *
 * A storage fake without `removeItem` still resets to the default payload so
 * the next read is Cube.
 */
export function clearMaterialPreviewStorage(
  storage: MaterialPreviewStorage | null = resolveStorage(),
): boolean {
  if (storage === null) return false;
  try {
    if (typeof storage.removeItem === 'function') {
      storage.removeItem(MATERIAL_PREVIEW_STORAGE_KEY);
    } else {
      storage.setItem(
        MATERIAL_PREVIEW_STORAGE_KEY,
        serializeMaterialPreviewMode(MATERIAL_THUMBNAIL_DEFAULT_MODE),
      );
    }
    return true;
  } catch {
    return false;
  }
}

/** Read and validate the persisted mode (never throws; missing storage = Cube). */
export function loadMaterialThumbnailMode(
  storage: MaterialPreviewStorage | null = resolveStorage(),
): MaterialThumbnailMode {
  if (storage === null) return MATERIAL_THUMBNAIL_DEFAULT_MODE;
  try {
    return parseMaterialPreviewMode(storage.getItem(MATERIAL_PREVIEW_STORAGE_KEY));
  } catch {
    return MATERIAL_THUMBNAIL_DEFAULT_MODE;
  }
}

/** Persist one mode; `false` when storage is unavailable or refused the write. */
export function saveMaterialThumbnailMode(
  mode: unknown,
  storage: MaterialPreviewStorage | null = resolveStorage(),
): boolean {
  return writeMaterialPreviewStorage(serializeMaterialPreviewMode(mode), storage);
}
