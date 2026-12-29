// Split out of `design-center.ts` (piece 2) to keep both files within the 500-line gate.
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
export { cleanDesignCenterToken, finiteUint, isFiniteNumber, isRecord, nullableBoolean, nullableNumber, parseBlockRow, parseEntry, parseLayerRow, parseLinetypeRow, parseTextStyleRow };
