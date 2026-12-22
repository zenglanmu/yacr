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
  readonly id: 'search' | 'favorites';
  readonly labelKey: string;
}

/** Disabled action order: Search, Favorites (Insert and Redefine are wired for blocks). */
export const DESIGN_CENTER_PENDING_ACTIONS: readonly DesignCenterPendingAction[] = Object.freeze([
  Object.freeze({ id: 'search', labelKey: 'design_center.action.search' }),
  Object.freeze({ id: 'favorites', labelKey: 'design_center.action.favorites' }),
]);

function cleanDesignCenterToken(value: string): string | null {
  const trimmed = value.trim();
  if (trimmed.length === 0 || /["\u0000-\u001f\u007f]/.test(trimmed)) return null;
  return trimmed;
}

/**
 * The exact typed line that inserts one block definition from a source drawing
 * into the current drawing, or `null` when the path/name cannot be quoted.
 *
 * The path and the block name are quoted tokens so spaces are preserved; a
 * double quote or control character inside either field is refused locally
 * instead of being sent as a different command line. The host validates the
 * drawing format, the block existence and the source read.
 */
export function designCenterInsertCommand(path: string, name: string): string | null {
  const cleanPath = cleanDesignCenterToken(path);
  const cleanName = cleanDesignCenterToken(name);
  if (cleanPath === null || cleanName === null) return null;
  return `ADCINSERT "${cleanPath}" BLOCK "${cleanName}"`;
}

/**
 * The exact typed line that redefines the existing block `name` in the current
 * drawing from a source drawing, or `null` when the path/name cannot be quoted.
 *
 * The quoting rule is the same as `designCenterInsertCommand`; the trailing
 * `REDEFINE` token asks the host to replace the existing definition in place.
 * The host refuses a missing target with `adcinsert.block_missing` and keeps
 * the drawing unchanged; the panel only enables this when the current block
 * status confirms a same-name block.
 */
export function designCenterRedefineCommand(path: string, name: string): string | null {
  const cleanPath = cleanDesignCenterToken(path);
  const cleanName = cleanDesignCenterToken(name);
  if (cleanPath === null || cleanName === null) return null;
  return `ADCINSERT "${cleanPath}" BLOCK "${cleanName}" REDEFINE`;
}

/** The non-block definition categories the Insert action can send. */
export type DesignCenterDefinitionKind = 'LAYER' | 'LINETYPE' | 'STYLE';

/** One selected insertable definition in the content index. */
export interface DesignCenterDefinitionSelection {
  readonly kind: DesignCenterDefinitionKind;
  readonly name: string;
}

/**
 * Map a typed kind token or a content-index category name onto the supported
 * non-block category, or `null` when the value is not one.
 *
 * Matching is trimmed and case-insensitive. `STYLE`, `TEXTSTYLE` and
 * `TEXT_STYLE` (and the `textStyles` category) all map to `STYLE`; singular and
 * plural category names are accepted. `BLOCK` has its own helpers, and
 * dimension styles stay unsupported (`null`).
 */
export function designCenterDefinitionKind(value: string): DesignCenterDefinitionKind | null {
  if (typeof value !== 'string') return null;
  const normalized = value.trim().replace(/[\s-]+/g, '_').toUpperCase();
  switch (normalized) {
    case 'LAYER':
    case 'LAYERS':
      return 'LAYER';
    case 'LINETYPE':
    case 'LINETYPES':
      return 'LINETYPE';
    case 'STYLE':
    case 'STYLES':
    case 'TEXTSTYLE':
    case 'TEXTSTYLES':
    case 'TEXT_STYLE':
    case 'TEXT_STYLES':
      return 'STYLE';
    default:
      return null;
  }
}

/**
 * The exact typed line that inserts one layer, linetype or text style from a
 * source drawing into the current drawing, or `null` when the path/name cannot
 * be quoted or the category is not insertable.
 *
 * The quoting rule is the same as `designCenterInsertCommand`; the kind token
 * is normalised to `LAYER`, `LINETYPE` or `STYLE`. The host validates the
 * drawing format, the definition existence, the same-name conflict and any
 * linetype dependency.
 */
export function designCenterInsertDefinitionCommand(
  path: string,
  kind: string,
  name: string,
): string | null {
  const cleanPath = cleanDesignCenterToken(path);
  const cleanName = cleanDesignCenterToken(name);
  const cleanKind = designCenterDefinitionKind(kind);
  if (cleanPath === null || cleanName === null || cleanKind === null) return null;
  return `ADCINSERT "${cleanPath}" ${cleanKind} "${cleanName}"`;
}

/**
 * Whether one content-index answer still carries the selected non-block
 * definition, so a refreshed index never keeps an Insert target that vanished.
 */
export function designCenterContentHasDefinition(
  content: DesignCenterContentAnswer,
  selection: DesignCenterDefinitionSelection,
): boolean {
  switch (selection.kind) {
    case 'LAYER':
      return content.layers.some(row => row.name === selection.name);
    case 'LINETYPE':
      return content.linetypes.some(row => row.name === selection.name);
    case 'STYLE':
      return content.textStyles.some(row => row.name === selection.name);
  }
}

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

// --- Drawing content index ---------------------------------------------------
//
// The read-only definition index of one drawing file (`cad_designcenter_content`
// / `kind: "designCenterContent"`): blocks, layers, linetypes, text styles and
// dimension styles parsed by the host from a temporary import. Nothing is
// inserted, redefined, opened as a second document or written to the current
// drawing; the answer is data only.

/** The request-carrying host read for one drawing's definition index. */
export const DESIGN_CENTER_CONTENT_COMMAND = 'cad_designcenter_content';

/** The wire `kind` the host answers with. */
export const DESIGN_CENTER_CONTENT_KIND = 'designCenterContent';

/** One real block definition of the inspected drawing. */
export interface DesignCenterBlock {
  readonly name: string;
  readonly memberCount: number;
}

/** One real layer table row of the inspected drawing. */
export interface DesignCenterLayer {
  readonly name: string;
  readonly visible: boolean;
  readonly off: boolean;
  readonly frozen: boolean;
  readonly locked: boolean;
  readonly plottable: boolean;
  readonly colorAci: number | null;
  readonly colorRgb: readonly [number, number, number];
  readonly linetype: string;
}

/** One real linetype table row of the inspected drawing. */
export interface DesignCenterLinetype {
  readonly name: string;
  readonly pattern: readonly number[];
  readonly cycle: number;
  readonly complex: boolean;
}

/** One real text style row of the inspected drawing. */
export interface DesignCenterTextStyle {
  readonly name: string;
  readonly fonts: readonly string[];
  readonly height: number | null;
  readonly widthFactor: number | null;
  readonly obliqueAngle: number | null;
  readonly vertical: boolean | null;
  readonly annotative: boolean | null;
}

/** One real dimension style row of the inspected drawing. */
export interface DesignCenterDimStyle {
  readonly name: string;
  readonly textHeight: number;
  readonly arrowSize: number;
  readonly scale: number;
  readonly textStyle: string;
  readonly decimals: number;
}

/** Real row totals per category, before the host's per-category row cap. */
export interface DesignCenterContentCounts {
  readonly blocks: number;
  readonly layers: number;
  readonly linetypes: number;
  readonly textStyles: number;
  readonly dimStyles: number;
}

/** One normalised `cad_designcenter_content` answer. */
export interface DesignCenterContentAnswer {
  /** Always `true`: the read never writes or edits anything. */
  readonly readOnly: boolean;
  /** The drawing path the rows were read from. */
  readonly path: string;
  /** The detected drawing format. */
  readonly format: 'dxf' | 'dwg';
  readonly blocks: readonly DesignCenterBlock[];
  readonly layers: readonly DesignCenterLayer[];
  readonly linetypes: readonly DesignCenterLinetype[];
  readonly textStyles: readonly DesignCenterTextStyle[];
  readonly dimStyles: readonly DesignCenterDimStyle[];
  readonly counts: DesignCenterContentCounts;
  /** `true` when any category held more rows than the host read limit. */
  readonly truncated: boolean;
}

function isRecord(value: unknown): value is Record<string, unknown> {
  return value !== null && typeof value === 'object' && !Array.isArray(value);
}

function isFiniteNumber(value: unknown): value is number {
  return typeof value === 'number' && Number.isFinite(value);
}

function nullableNumber(value: unknown): { ok: boolean; value: number | null } {
  if (value === null || value === undefined) return { ok: true, value: null };
  if (!isFiniteNumber(value)) return { ok: false, value: null };
  return { ok: true, value };
}

function nullableBoolean(value: unknown): { ok: boolean; value: boolean | null } {
  if (value === null || value === undefined) return { ok: true, value: null };
  if (typeof value !== 'boolean') return { ok: false, value: null };
  return { ok: true, value };
}

function parseBlockRow(raw: unknown): DesignCenterBlock | null {
  if (!isRecord(raw)) return null;
  if (typeof raw.name !== 'string' || raw.name.length === 0) return null;
  if (!finiteUint(raw.memberCount)) return null;
  return Object.freeze({ name: raw.name, memberCount: raw.memberCount });
}

function parseLayerRow(raw: unknown): DesignCenterLayer | null {
  if (!isRecord(raw)) return null;
  if (typeof raw.name !== 'string' || raw.name.length === 0) return null;
  for (const key of ['visible', 'off', 'frozen', 'locked', 'plottable'] as const) {
    if (typeof raw[key] !== 'boolean') return null;
  }
  if (raw.colorAci !== null && raw.colorAci !== undefined) {
    if (!finiteUint(raw.colorAci) || raw.colorAci > 255) return null;
  }
  if (!Array.isArray(raw.colorRgb) || raw.colorRgb.length !== 3) return null;
  if (!raw.colorRgb.every(channel => finiteUint(channel) && channel <= 255)) return null;
  if (typeof raw.linetype !== 'string') return null;
  const colorRgb: [number, number, number] = [
    raw.colorRgb[0] as number,
    raw.colorRgb[1] as number,
    raw.colorRgb[2] as number,
  ];
  return Object.freeze({
    name: raw.name,
    visible: raw.visible as boolean,
    off: raw.off as boolean,
    frozen: raw.frozen as boolean,
    locked: raw.locked as boolean,
    plottable: raw.plottable as boolean,
    colorAci: typeof raw.colorAci === 'number' ? raw.colorAci : null,
    colorRgb: Object.freeze(colorRgb),
    linetype: raw.linetype,
  });
}

function parseLinetypeRow(raw: unknown): DesignCenterLinetype | null {
  if (!isRecord(raw)) return null;
  if (typeof raw.name !== 'string' || raw.name.length === 0) return null;
  if (!Array.isArray(raw.pattern) || !raw.pattern.every(isFiniteNumber)) return null;
  if (!isFiniteNumber(raw.cycle)) return null;
  if (typeof raw.complex !== 'boolean') return null;
  return Object.freeze({
    name: raw.name,
    pattern: Object.freeze([...(raw.pattern as number[])]),
    cycle: raw.cycle,
    complex: raw.complex,
  });
}

function parseTextStyleRow(raw: unknown): DesignCenterTextStyle | null {
  if (!isRecord(raw)) return null;
  if (typeof raw.name !== 'string' || raw.name.length === 0) return null;
  if (!Array.isArray(raw.fonts) || !raw.fonts.every(font => typeof font === 'string')) return null;
  const height = nullableNumber(raw.height);
  const widthFactor = nullableNumber(raw.widthFactor);
  const obliqueAngle = nullableNumber(raw.obliqueAngle);
  const vertical = nullableBoolean(raw.vertical);
  const annotative = nullableBoolean(raw.annotative);
  if (!height.ok || !widthFactor.ok || !obliqueAngle.ok || !vertical.ok || !annotative.ok) return null;
  return Object.freeze({
    name: raw.name,
    fonts: Object.freeze([...(raw.fonts as string[])]),
    height: height.value,
    widthFactor: widthFactor.value,
    obliqueAngle: obliqueAngle.value,
    vertical: vertical.value,
    annotative: annotative.value,
  });
}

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
