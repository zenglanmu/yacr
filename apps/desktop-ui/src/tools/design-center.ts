// DesignCenter Folders/History/content model (pure data + helpers, no React/DOM).
//
// This is the read-only folder browser plus the drawing content index:
// `ADCENTER` opens a chrome-local float, `ADCNAVIGATE <path>` opens and loads
// one local folder, and `ADCCLOSE` closes it. The host's request-carrying read
// (`cad_designcenter_folder` / `kind: "designCenterFolder"`) lists one
// user-named local folder on a native carrier: entry names, whether each entry
// is a folder, and the size when the host can report it. Selecting a drawing
// file (or typing its path) opens the read-only content index
// (`cad_designcenter_content` / `kind: "designCenterContent"`): real blocks,
// layers, linetypes, text styles and dimension styles parsed from a temporary
// import. Nothing is read recursively; folder listing still reads no file
// content.
//
// What this model never does: insert dimension styles, open drawings in a
// second window, show thumbnails, search, or model Favorites. Those are
// explicitly pending or unsupported in the UI. Inserting a block copies the
// selected block definition and its dependencies into the current drawing
// through the build extension command `ADCINSERT "<path>" BLOCK "<name>"`;
// redefining an existing block sends the same command with a trailing
// `REDEFINE` and is enabled only when the current drawing's block status
// confirms a same-name block. Inserting a layer, linetype or text style uses
// `ADCINSERT "<path>" <LAYER|LINETYPE|STYLE> "<name>"`; its local same-name
// conflict, missing dependency and source refusals stay on the host.
// History lists locations visited
// through the folder browser during this session only (newest first, at most
// 20); it is not the cross-session History store and it is never mixed with
// `recentFiles`.
import type { Invoke } from '../host/invoke.ts';
import { ADCCLOSE_COMMAND, ADCENTER_COMMAND, ADCNAVIGATE_COMMAND, DESIGN_CENTER_CONTENT_COMMAND, DESIGN_CENTER_CONTENT_KIND, DESIGN_CENTER_FOLDER_COMMAND, DESIGN_CENTER_FOLDER_KIND, DESIGN_CENTER_HISTORY_LIMIT, DESIGN_CENTER_PENDING_ACTIONS, DESIGN_CENTER_TABS, cleanDesignCenterToken, designCenterContentHasDefinition, designCenterDefinitionKind, designCenterInsertCommand, designCenterInsertDefinitionCommand, designCenterNavigatePath, designCenterRedefineCommand, finiteUint, isFiniteNumber, isRecord, nullableBoolean, nullableNumber, parseBlockRow, parseDesignCenterFolderAnswer, parseEntry, parseLayerRow, parseLinetypeRow, parseTextStyleRow, readDesignCenterFolder } from "./folder-command.ts";
import type { DesignCenterBlock, DesignCenterContentAnswer, DesignCenterContentCounts, DesignCenterDefinitionKind, DesignCenterDefinitionSelection, DesignCenterDimStyle, DesignCenterEntry, DesignCenterFolderAnswer, DesignCenterLayer, DesignCenterLinetype, DesignCenterPendingAction, DesignCenterTab, DesignCenterTabId, DesignCenterTextStyle } from "./folder-command.ts";

function parseDimStyleRow(raw: unknown): DesignCenterDimStyle | null {
  if (!isRecord(raw)) return null;
  if (typeof raw.name !== 'string' || raw.name.length === 0) return null;
  if (!isFiniteNumber(raw.textHeight) || !isFiniteNumber(raw.arrowSize)) return null;
  if (!isFiniteNumber(raw.scale)) return null;
  if (typeof raw.textStyle !== 'string') return null;
  if (typeof raw.decimals !== 'number' || !Number.isInteger(raw.decimals)) return null;
  return Object.freeze({
    name: raw.name,
    textHeight: raw.textHeight,
    arrowSize: raw.arrowSize,
    scale: raw.scale,
    textStyle: raw.textStyle,
    decimals: raw.decimals,
  });
}

function parseRows<T>(raw: unknown, parse: (row: unknown) => T | null): readonly T[] | null {
  if (!Array.isArray(raw)) return null;
  const rows: T[] = [];
  for (const item of raw) {
    const parsed = parse(item);
    if (parsed === null) return null;
    rows.push(parsed);
  }
  return Object.freeze(rows);
}

function parseCounts(raw: unknown): DesignCenterContentCounts | null {
  if (!isRecord(raw)) return null;
  const keys = ['blocks', 'layers', 'linetypes', 'textStyles', 'dimStyles'] as const;
  for (const key of keys) {
    if (!finiteUint(raw[key])) return null;
  }
  return Object.freeze({
    blocks: raw.blocks as number,
    layers: raw.layers as number,
    linetypes: raw.linetypes as number,
    textStyles: raw.textStyles as number,
    dimStyles: raw.dimStyles as number,
  });
}

/**
 * Parse one `cad_designcenter_content` answer, or `null` when it is malformed.
 *
 * A host answer that does not declare `readOnly: true`, names a format other
 * than `dxf`/`dwg`, or carries a malformed row/count is refused as a whole
 * instead of being partly shown or guessed at.
 */
export function parseDesignCenterContentAnswer(value: unknown): DesignCenterContentAnswer | null {
  if (!isRecord(value)) return null;
  if (value.readOnly !== true) return null;
  const path = value.path;
  if (typeof path !== 'string' || path.trim().length === 0) return null;
  const format = value.format;
  if (format !== 'dxf' && format !== 'dwg') return null;
  const truncated = value.truncated;
  if (typeof truncated !== 'boolean') return null;
  const blocks = parseRows(value.blocks, parseBlockRow);
  const layers = parseRows(value.layers, parseLayerRow);
  const linetypes = parseRows(value.linetypes, parseLinetypeRow);
  const textStyles = parseRows(value.textStyles, parseTextStyleRow);
  const dimStyles = parseRows(value.dimStyles, parseDimStyleRow);
  const counts = parseCounts(value.counts);
  if (blocks === null || layers === null || linetypes === null) return null;
  if (textStyles === null || dimStyles === null || counts === null) return null;
  return Object.freeze({
    readOnly: true,
    path,
    format,
    blocks,
    layers,
    linetypes,
    textStyles,
    dimStyles,
    counts,
    truncated,
  });
}

/**
 * Read one drawing's definition index through `cad_designcenter_content`.
 *
 * A host refusal (missing, unreadable, too large, unsupported format, corrupt
 * drawing, or `unsupported-runtime: designCenterContent` on a carrier without a
 * filesystem) is thrown with the host's verbatim reason so the panel can show
 * it unchanged. A malformed answer is refused too.
 */
export async function readDesignCenterContent(
  invoke: Invoke,
  path: string,
): Promise<DesignCenterContentAnswer> {
  let answer: unknown;
  try {
    answer = await invoke(DESIGN_CENTER_CONTENT_COMMAND, { path });
  } catch (error) {
    const text = error instanceof Error ? error.message : String(error ?? '');
    throw text;
  }
  const parsed = parseDesignCenterContentAnswer(answer);
  if (parsed === null || parsed.readOnly !== true) {
    throw new Error(
      'designcenter.invalid_answer: the host did not return a read-only drawing content index',
    );
  }
  return parsed;
}

/** Format one RGB triple as `#rrggbb`. */
export function designCenterHexColor(rgb: readonly [number, number, number]): string {
  return `#${rgb.map(channel => channel.toString(16).padStart(2, '0')).join('')}`;
}

/** Sum of the real per-category row totals. */
export function designCenterContentTotal(counts: DesignCenterContentCounts): number {
  return counts.blocks + counts.layers + counts.linetypes + counts.textStyles + counts.dimStyles;
}

/** Display a real boolean, or the unavailable placeholder for a missing value. */
export function designCenterFlagText(
  value: boolean | null,
  yes: string,
  no: string,
  unavailable: string,
): string {
  if (value === null) return unavailable;
  return value ? yes : no;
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

// --- Current drawing block status (Redefine enable check) --------------------
//
// `cad_status.blocks` lists the current drawing's real block definitions
// (`name`, `memberCount`, `basePoint`). The panel uses it to enable Redefine
// only when a same-name block really exists. An older host that omits `blocks`,
// or any malformed row, answers `null` (unknown) so the action stays disabled
// instead of guessing a target.

/** One well-formed current-drawing block row read from `cad_status.blocks`. */
export interface DesignCenterCurrentBlock {
  readonly name: string | null;
  readonly memberCount: number;
}

function asciiFold(value: string): string {
  return value.trim().replace(/[A-Z]/g, letter => letter.toLowerCase());
}

/**
 * Normalise `cad_status.blocks`, or `null` when the status or any row is
 * missing/malformed (an older host that omits `blocks` included).
 */
export function designCenterCurrentBlocks(
  status: unknown,
): readonly DesignCenterCurrentBlock[] | null {
  if (!isRecord(status)) return null;
  const blocks = status.blocks;
  if (!Array.isArray(blocks)) return null;
  const rows: DesignCenterCurrentBlock[] = [];
  for (const raw of blocks) {
    if (!isRecord(raw)) return null;
    const name = raw.name;
    if (name !== null && typeof name !== 'string') return null;
    if (!finiteUint(raw.memberCount)) return null;
    const memberCount = raw.memberCount;
    rows.push(Object.freeze({ name, memberCount }));
  }
  return Object.freeze(rows);
}

/**
 * Whether the current drawing has a block called `name` (ASCII case-insensitive
 * and trimmed, matching the host's block lookup), or `null` when the status
 * cannot answer.
 */
export function designCenterCurrentBlockExists(status: unknown, name: string): boolean | null {
  const target = asciiFold(name);
  if (target.length === 0) return null;
  const blocks = designCenterCurrentBlocks(status);
  if (blocks === null) return null;
  return blocks.some(block => block.name !== null && asciiFold(block.name) === target);
}

/**
 * The stored member count of the current drawing's block called `name`, or
 * `null` when no such block exists or the status cannot answer. Used only to
 * confirm a fresh host status update after Redefine, never to guess a target.
 */
export function designCenterCurrentBlockMemberCount(
  status: unknown,
  name: string,
): number | null {
  const target = asciiFold(name);
  if (target.length === 0) return null;
  const blocks = designCenterCurrentBlocks(status);
  if (blocks === null) return null;
  const found = blocks.find(block => block.name !== null && asciiFold(block.name) === target);
  return found === undefined ? null : found.memberCount;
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
export { ADCCLOSE_COMMAND, ADCENTER_COMMAND, ADCNAVIGATE_COMMAND, DESIGN_CENTER_CONTENT_COMMAND, DESIGN_CENTER_CONTENT_KIND, DESIGN_CENTER_FOLDER_COMMAND, DESIGN_CENTER_FOLDER_KIND, DESIGN_CENTER_HISTORY_LIMIT, DESIGN_CENTER_PENDING_ACTIONS, DESIGN_CENTER_TABS, designCenterContentHasDefinition, designCenterDefinitionKind, designCenterInsertCommand, designCenterInsertDefinitionCommand, designCenterNavigatePath, designCenterRedefineCommand, parseDesignCenterFolderAnswer, readDesignCenterFolder } from "./folder-command.ts";
export type { DesignCenterBlock, DesignCenterContentAnswer, DesignCenterContentCounts, DesignCenterDefinitionKind, DesignCenterDefinitionSelection, DesignCenterDimStyle, DesignCenterEntry, DesignCenterFolderAnswer, DesignCenterLayer, DesignCenterLinetype, DesignCenterPendingAction, DesignCenterTab, DesignCenterTabId, DesignCenterTextStyle } from "./folder-command.ts";
