// DesignCenter Folders/History model (pure data + helpers, no React/DOM).
//
// This is the read-only folder browser slice: `ADCENTER` opens a chrome-local
// float, `ADCNAVIGATE <path>` opens and loads one local folder, and `ADCCLOSE`
// closes it. The host's request-carrying read (`cad_designcenter_folder` /
// `kind: "designCenterFolder"`) lists one user-named local folder on a native
// carrier: entry names, whether each entry is a folder, and the size when the
// host can report it. Nothing is read recursively and no file content is read.
//
// What this model never does: index drawing content (blocks, layers, styles,
// xrefs, layouts), insert/attach anything, redefine blocks, open drawings in a
// second window, show thumbnails, search, or model Favorites. Those are
// explicitly pending in the UI. History lists locations visited through the
// folder browser during this session only (newest first, at most 20); it is
// not the cross-session History store and it is never mixed with `recentFiles`.
import type { Invoke } from '../host/invoke.ts';

/** The request-carrying host read for one local folder. */
export const DESIGN_CENTER_FOLDER_COMMAND = 'cad_designcenter_folder';

/** The wire `kind` the host answers with. */
export const DESIGN_CENTER_FOLDER_KIND = 'designCenterFolder';

/** The typed word that opens the DesignCenter float. */
export const ADCENTER_COMMAND = 'ADCENTER';

/** The typed word that closes the DesignCenter float (idempotent). */
export const ADCCLOSE_COMMAND = 'ADCCLOSE';

/** The typed word that opens the float and loads one path. */
export const ADCNAVIGATE_COMMAND = 'ADCNAVIGATE';

/** How many locations this session's History keeps (newest first). */
export const DESIGN_CENTER_HISTORY_LIMIT = 20;

/** The two real tabs plus the disabled Open Drawings placeholder. */
export interface DesignCenterTab {
  readonly id: 'folders' | 'history' | 'openDrawings';
  readonly labelKey: string;
  readonly pending: boolean;
}

/** Tab order: Folders, History, then the disabled Open Drawings placeholder. */
export const DESIGN_CENTER_TABS: readonly DesignCenterTab[] = Object.freeze([
  Object.freeze({ id: 'folders', labelKey: 'design_center.tab.folders', pending: false }),
  Object.freeze({ id: 'history', labelKey: 'design_center.tab.history', pending: false }),
  Object.freeze({
    id: 'openDrawings',
    labelKey: 'design_center.tab.open_drawings',
    pending: true,
  }),
]);

/** A tab that has real content in this slice. */
export type DesignCenterTabId = 'folders' | 'history';

/** The toolbar actions that stay disabled because their models are not built. */
export interface DesignCenterPendingAction {
  readonly id: 'insert' | 'redefine' | 'search' | 'favorites';
  readonly labelKey: string;
}

/** Disabled action order: Insert, Redefine, Search, Favorites. */
export const DESIGN_CENTER_PENDING_ACTIONS: readonly DesignCenterPendingAction[] = Object.freeze([
  Object.freeze({ id: 'insert', labelKey: 'design_center.action.insert' }),
  Object.freeze({ id: 'redefine', labelKey: 'design_center.action.redefine' }),
  Object.freeze({ id: 'search', labelKey: 'design_center.action.search' }),
  Object.freeze({ id: 'favorites', labelKey: 'design_center.action.favorites' }),
]);

/** One entry of a listed folder, normalised from the host answer. */
export interface DesignCenterEntry {
  /** The entry's name within the folder (never a full path). */
  readonly name: string;
  /** Whether the entry itself is a folder. */
  readonly isDirectory: boolean;
  /** Byte length when the host could report it, otherwise `null`. */
  readonly size: number | null;
}

/** One normalised `cad_designcenter_folder` answer. */
export interface DesignCenterFolderAnswer {
  /** Always `true`: the read never writes or edits anything. */
  readonly readOnly: boolean;
  /** The resolved folder path the entries belong to. */
  readonly path: string;
  /** The parent folder path, or `null` at a filesystem root. */
  readonly parent: string | null;
  /** The entries in host order (folders first, then by name). */
  readonly entries: readonly DesignCenterEntry[];
  /** `true` when the folder had more entries than the host's bound. */
  readonly truncated: boolean;
}

/**
 * The path part of an `ADCNAVIGATE` line, or `null` when the line is not that
 * selector.
 *
 * The command word is matched case-insensitively; the path keeps its original
 * case (local paths are case-sensitive). The bare word returns an empty string
 * (still this selector — the chrome answers it and never forwards it to the
 * router). One pair of wrapping double quotes is removed so a path with spaces
 * can be typed as `ADCNAVIGATE "C:\My Drawings"`; an unmatched quote is kept
 * verbatim and left to the host's path refusal.
 */
export function designCenterNavigatePath(text: unknown): string | null {
  const line = String(text ?? '').trim();
  if (line.length === 0) return null;
  const match = /^adcnavigate(?:\s+([\s\S]*))?$/i.exec(line);
  if (match === null) return null;
  const raw = (match[1] ?? '').trim();
  if (raw.length >= 2 && raw.startsWith('"') && raw.endsWith('"')) {
    return raw.slice(1, -1).trim();
  }
  return raw;
}

function finiteUint(value: unknown): value is number {
  return typeof value === 'number' && Number.isInteger(value) && value >= 0 && Number.isFinite(value);
}

function parseEntry(raw: unknown): DesignCenterEntry | null {
  if (raw === null || raw === undefined || typeof raw !== 'object') return null;
  const item = raw as Record<string, unknown>;
  if (typeof item.name !== 'string' || item.name.length === 0) return null;
  if (typeof item.isDirectory !== 'boolean') return null;
  const rawSize = item.size;
  if (rawSize !== null && rawSize !== undefined && !finiteUint(rawSize)) return null;
  return {
    name: item.name,
    isDirectory: item.isDirectory,
    size: typeof rawSize === 'number' ? rawSize : null,
  };
}

/**
 * Parse one `cad_designcenter_folder` answer, or `null` when it is malformed.
 *
 * A host answer that does not declare `readOnly: true`, or that carries an
 * entry without a name/folder flag or with a negative/non-integer size, is
 * refused as a whole instead of being partly shown or guessed at. A missing
 * `size` is accepted as "unavailable" (`null`); an old host that does not know
 * the command fails at the invoke boundary with its own error, never here.
 */
export function parseDesignCenterFolderAnswer(value: unknown): DesignCenterFolderAnswer | null {
  if (value === null || value === undefined || typeof value !== 'object') return null;
  const raw = value as Record<string, unknown>;
  const path = raw.path;
  const parent = raw.parent;
  const truncated = raw.truncated;
  if (raw.readOnly !== true) return null;
  if (typeof path !== 'string' || path.trim().length === 0) return null;
  if (parent !== null && parent !== undefined && typeof parent !== 'string') return null;
  if (typeof truncated !== 'boolean') return null;
  if (!Array.isArray(raw.entries)) return null;
  const entries: DesignCenterEntry[] = [];
  for (const item of raw.entries) {
    const parsed = parseEntry(item);
    if (parsed === null) return null;
    entries.push(parsed);
  }
  return Object.freeze({
    readOnly: true,
    path,
    parent: typeof parent === 'string' && parent.length > 0 ? parent : null,
    entries: Object.freeze(entries),
    truncated,
  });
}

/**
 * Read one local folder through `cad_designcenter_folder`.
 *
 * A host refusal (missing path, not a folder, permission denied, unreadable,
 * or `unsupported-runtime: designCenterFolder` on a carrier without a
 * filesystem) is thrown with the host's verbatim reason so the panel can show
 * it unchanged. The reason is re-thrown as the host's raw text (without the
 * `Error: ` wrapper `String(error)` would add), so callers and tests see exactly
 * the host's message. A malformed answer is refused too.
 */
export async function readDesignCenterFolder(
  invoke: Invoke,
  path: string,
): Promise<DesignCenterFolderAnswer> {
  let answer: unknown;
  try {
    answer = await invoke(DESIGN_CENTER_FOLDER_COMMAND, { path });
  } catch (error) {
    // Keep only the host's own words: strip the `Error: ` prefix that an
    // `Error` instance would add, never rewriting or neutralizing the message.
    const text = error instanceof Error ? error.message : String(error ?? '');
    throw text;
  }
  const parsed = parseDesignCenterFolderAnswer(answer);
  if (parsed === null || parsed.readOnly !== true) {
    throw new Error(
      'designcenter.invalid_answer: the host did not return a read-only folder listing',
    );
  }
  return parsed;
}

/** Folders first, then case-insensitive by name, with the raw name as tie-break. */
export function sortDesignCenterEntries(
  entries: readonly DesignCenterEntry[],
): DesignCenterEntry[] {
  return [...entries].sort((a, b) => {
    if (a.isDirectory !== b.isDirectory) return a.isDirectory ? -1 : 1;
    const left = a.name.toLowerCase();
    const right = b.name.toLowerCase();
    if (left !== right) return left < right ? -1 : 1;
    if (a.name === b.name) return 0;
    return a.name < b.name ? -1 : 1;
  });
}

/** Join one entry name onto a folder path using that path's own separator. */
export function joinDesignCenterPath(parent: string, name: string): string {
  if (parent.endsWith('/') || parent.endsWith('\\')) return `${parent}${name}`;
  const separator = parent.includes('\\') ? '\\' : '/';
  return `${parent}${separator}${name}`;
}

/** The catalog key naming one entry's kind (folder or file). */
export function designCenterEntryKindKey(isDirectory: boolean): string {
  return isDirectory ? 'design_center.kind.folder' : 'design_center.kind.file';
}

/**
 * The size cell text: the real byte count, or the localized "unavailable"
 * label when the host could not report one (folders, symbolic links, entries
 * whose metadata failed). Never a fabricated zero.
 */
export function designCenterEntrySizeText(size: number | null, unavailable: string): string {
  return size === null ? unavailable : String(size);
}

// --- Session History ---------------------------------------------------------
//
// Module-level store so closing and reopening the float keeps the locations
// visited during this session. Newest first, exact-path deduped (revisiting a
// path moves it to the front), capped at DESIGN_CENTER_HISTORY_LIMIT. This is
// deliberately session-only: it is not persisted, and it is not `recentFiles`.

let history: readonly string[] = Object.freeze([]);
const HISTORY_LISTENERS = new Set<() => void>();

/** The current session History (newest first). Referentially stable. */
export function designCenterHistorySnapshot(): readonly string[] {
  return history;
}

/** Subscribe to History changes. */
export function subscribeDesignCenterHistory(listener: () => void): () => void {
  HISTORY_LISTENERS.add(listener);
  return () => { HISTORY_LISTENERS.delete(listener); };
}

/** Record one successful folder visit (dedupe, move to front, bound to 20). */
export function recordDesignCenterLocation(path: string): void {
  const trimmed = path.trim();
  if (trimmed.length === 0) return;
  const next = [trimmed, ...history.filter(entry => entry !== trimmed)]
    .slice(0, DESIGN_CENTER_HISTORY_LIMIT);
  if (next.length === history.length && next.every((entry, index) => entry === history[index])) {
    return;
  }
  history = Object.freeze(next);
  for (const listener of [...HISTORY_LISTENERS]) listener();
}

/** Reset the session History. Contract tests call this between cases. */
export function resetDesignCenterHistory(): void {
  if (history.length === 0) return;
  history = Object.freeze([]);
  for (const listener of [...HISTORY_LISTENERS]) listener();
}
