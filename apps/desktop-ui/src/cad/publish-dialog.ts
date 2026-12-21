// Publish Sheets dialog model (pure data, no React/DOM).
//
// Bare `PUBLISH` opens this sheet picker in the chrome. The list is the host's
// real `cad_status.layouts` (the paper-space layouts of the open drawing; the
// reserved model row is never a sheet). The dialog lets the user check the
// layouts to publish, reorder them (the order is the PDF page order), select
// all or clear, and choose one `.pdf` destination. It only builds the typed
// line `PUBLISH PDF <path.pdf> [layout...]` and submits it through the one
// command funnel; the host owns validation, rendering, the atomic write and
// every named refusal (`publish.*`, `unsupported-runtime: publish`).
import type { CadLayoutTab } from './drawing-status.ts';
import type { Invoke } from '../host/invoke.ts';

/** The request-carrying host read for one `.dsd` sheet-list file. */
export const DSD_READ_COMMAND = 'cad_dsd';

/** One paper-space layout row the dialog can publish, from `cad_status.layouts`. */
export interface PublishLayoutRow {
  readonly id: number;
  readonly name: string;
  readonly viewportCount: number;
  /** The stored paper-size name, or `null` when the host reported no page setup. */
  readonly paperName: string | null;
}

/** One rendered sheet row: its publish state and 1-based order when selected. */
export interface PublishSheetRow extends PublishLayoutRow {
  readonly checked: boolean;
  readonly order: number | null;
}

/** A status-like object carrying the host's layout tabs. */
export interface PublishStatusLike {
  readonly layouts?: readonly CadLayoutTab[];
}

/**
 * Whether typed text is the bare Publish Sheets dialog selector.
 *
 * Only exactly one token (whitespace-trimmed, case-insensitive) `PUBLISH`
 * matches. `-PUBLISH`, `AUTOPUBLISH` and every argument form
 * (`PUBLISH PDF ...`, `PUBLISH DSD ...`) stay router lines.
 */
export function isPublishDialogCommand(text: unknown): boolean {
  return String(text ?? '').trim().toUpperCase() === 'PUBLISH';
}

/**
 * Project the host's `cad_status.layouts` onto publishable paper sheets.
 *
 * The host's layout tabs already exclude the reserved model row; the defensive
 * `id !== 0` filter keeps a model row from ever becoming a page even if an
 * older carrier sends one. Empty layouts are listed (the host owns the
 * `publish.empty_layout` refusal), so the user sees what the drawing really
 * has rather than a pruned list.
 */
export function publishLayoutsOf(
  status: PublishStatusLike | null | undefined,
): readonly PublishLayoutRow[] {
  const layouts = status?.layouts;
  const list = Array.isArray(layouts) ? layouts : [];
  return list
    .filter(layout => layout.id !== 0)
    .map(layout => ({
      id: layout.id,
      name: layout.name,
      viewportCount: layout.viewportCount,
      paperName: layout.paper?.name ?? null,
    }));
}

/** The default selection: every paper layout in status order. */
export function publishDefaultSelection(rows: readonly PublishLayoutRow[]): readonly number[] {
  return rows.map(row => row.id);
}

/** Toggle one layout; a newly checked layout is appended to the publish order. */
export function togglePublishSelection(
  selected: readonly number[],
  id: number,
): readonly number[] {
  return selected.includes(id)
    ? selected.filter(candidate => candidate !== id)
    : [...selected, id];
}

/**
 * Move one selected layout one step earlier (`-1`) or later (`+1`) in the
 * publish order. An unselected id or a move past either end is unchanged.
 */
export function movePublishSelection(
  selected: readonly number[],
  id: number,
  direction: -1 | 1,
): readonly number[] {
  const index = selected.indexOf(id);
  const target = index + direction;
  if (index < 0 || target < 0 || target >= selected.length) return [...selected];
  const next = [...selected];
  const swap = next[target];
  next[target] = next[index];
  next[index] = swap;
  return next;
}

/**
 * The rows in the dialog's visible order: selected layouts first in publish
 * order, then the unchecked layouts in status order. A stale selected id that
 * the current status no longer reports is ignored (never guessed into a row).
 */
export function publishSheetRows(
  rows: readonly PublishLayoutRow[],
  selected: readonly number[],
): readonly PublishSheetRow[] {
  const byId = new Map(rows.map(row => [row.id, row]));
  const orderedSelected: PublishSheetRow[] = [];
  const seen = new Set<number>();
  for (const id of selected) {
    if (seen.has(id)) continue;
    const row = byId.get(id);
    if (!row) continue;
    seen.add(id);
    orderedSelected.push({ ...row, checked: true, order: orderedSelected.length + 1 });
  }
  const unchecked: PublishSheetRow[] = rows
    .filter(row => !seen.has(row.id))
    .map(row => ({ ...row, checked: false, order: null }));
  return [...orderedSelected, ...unchecked];
}

/** Whether `path` is one destination path ending in `.pdf` (case-insensitive). */
export function publishPathValid(path: string): boolean {
  const trimmed = path.trim();
  if (trimmed === '') return false;
  if (/[\u0000-\u001f\u007f-\u009f]/.test(trimmed)) return false;
  return trimmed.toLowerCase().endsWith('.pdf');
}

/** One quote-aware command token, or `null` when the value cannot be spelled. */
function publishToken(value: string): string | null {
  if (value === '') return null;
  if (/[\u0000-\u001f\u007f-\u009f"]/.test(value)) return null;
  return /\s/.test(value) ? `"${value}"` : value;
}

/**
 * The typed `PUBLISH PDF <path.pdf> [layout...]` line, or `null` outside the
 * dialog's grammar.
 *
 * The path and every layout name are kept with their typed case. A value with
 * whitespace is double-quoted (the host parser is quote-aware); a value with a
 * control character or a double quote cannot be spelled unambiguously and is
 * refused here instead of being mangled. The selected order is the page order.
 * An empty selection returns `null`: the dialog publishes only the sheets the
 * user checked, and never silently falls back to "all layouts". Checking every
 * listed layout in status order is the host's existing "all non-empty paper
 * layouts" form (`PUBLISH PDF <path>` with no layout argument), so empty
 * layouts are skipped instead of being refused as an explicit selection.
 */
export function publishCommand(
  path: string,
  rows: readonly PublishLayoutRow[],
  selected: readonly number[],
): string | null {
  const trimmed = path.trim();
  if (!publishPathValid(trimmed)) return null;
  if (selected.length === 0) return null;
  if (new Set(selected).size !== selected.length) return null;
  const pathToken = publishToken(trimmed);
  if (pathToken === null) return null;
  const byId = new Map(rows.map(row => [row.id, row]));
  if (
    selected.length === rows.length
    && rows.every((row, index) => selected[index] === row.id)
  ) {
    return `PUBLISH PDF ${pathToken}`;
  }
  const layoutTokens: string[] = [];
  for (const id of selected) {
    const row = byId.get(id);
    if (!row) return null;
    const token = publishToken(row.name);
    if (token === null) return null;
    layoutTokens.push(token);
  }
  return `PUBLISH PDF ${pathToken} ${layoutTokens.join(' ')}`;
}

// --- DSD sheet-list read-only preview (`cad_dsd` / `PUBLISH DSD ...`) ------

/** One preserved `key=value` pair from a DSD file. */
export interface DsdKeyValueRow {
  readonly key: string;
  readonly value: string;
}

/** One `[DWF6Sheet:<name>]` row, in file (publish) order. */
export interface DsdSheetRow {
  readonly index: number;
  readonly section: string;
  readonly sheetName: string;
  readonly dwg: string;
  readonly layout: string;
  readonly setup: string;
  readonly originalSheetPath: string | null;
  readonly hasPlotPort: boolean | null;
  readonly has3ddwf: boolean | null;
  readonly unknownKeys: readonly DsdKeyValueRow[];
}

/** The `[Target]` section. The password value is never part of this shape. */
export interface DsdTargetRow {
  readonly targetType: string;
  readonly dwf: string | null;
  readonly out: string | null;
  readonly hasPwd: boolean;
  readonly unknownKeys: readonly DsdKeyValueRow[];
}

/** One unmodeled DSD section, preserved whole. */
export interface DsdUnknownSectionRow {
  readonly name: string;
  readonly keys: readonly DsdKeyValueRow[];
}

/** One normalised `cad_dsd` answer. */
export interface DsdAnswer {
  readonly readOnly: boolean;
  readonly applied: boolean;
  readonly path: string;
  readonly name: string;
  readonly version: string;
  readonly minorVersion: string;
  readonly sheets: readonly DsdSheetRow[];
  readonly target: DsdTargetRow;
  readonly blockData: readonly DsdKeyValueRow[];
  readonly sheetSetProperties: readonly DsdKeyValueRow[];
  readonly unknownSections: readonly DsdUnknownSectionRow[];
  readonly versionUnknownKeys: readonly DsdKeyValueRow[];
  readonly minorVersionUnknownKeys: readonly DsdKeyValueRow[];
  readonly hasPwd: boolean;
}

/** One unknown key, tagged with the section it came from. */
export interface DsdUnknownPair {
  readonly source: string;
  readonly key: string;
  readonly value: string;
}

function isRecord(value: unknown): value is Record<string, unknown> {
  return value !== null && typeof value === 'object' && !Array.isArray(value);
}

function parseKeyValueRows(value: unknown): readonly DsdKeyValueRow[] | null {
  if (!Array.isArray(value)) return null;
  const rows: DsdKeyValueRow[] = [];
  for (const item of value) {
    if (!isRecord(item)) continue;
    if (typeof item.key !== 'string' || typeof item.value !== 'string') continue;
    rows.push({ key: item.key, value: item.value });
  }
  return rows;
}

function parseNullableString(value: unknown): string | null {
  return typeof value === 'string' ? value : null;
}

function parseNullableBoolean(value: unknown): boolean | null {
  return typeof value === 'boolean' ? value : null;
}

function parseDsdSheet(raw: unknown): DsdSheetRow | null {
  if (!isRecord(raw)) return null;
  const index = raw.index;
  if (typeof index !== 'number' || !Number.isInteger(index) || index < 1) return null;
  const section = raw.section;
  const sheetName = raw.sheetName;
  const dwg = raw.dwg;
  const layout = raw.layout;
  const setup = raw.setup;
  if (
    typeof section !== 'string'
    || typeof sheetName !== 'string'
    || typeof dwg !== 'string'
    || typeof layout !== 'string'
    || typeof setup !== 'string'
  ) {
    return null;
  }
  const unknownKeys = parseKeyValueRows(raw.unknownKeys);
  if (unknownKeys === null) return null;
  return {
    index,
    section,
    sheetName,
    dwg,
    layout,
    setup,
    originalSheetPath: parseNullableString(raw.originalSheetPath),
    hasPlotPort: parseNullableBoolean(raw.hasPlotPort),
    has3ddwf: parseNullableBoolean(raw.has3ddwf),
    unknownKeys,
  };
}

function parseDsdTarget(raw: unknown): DsdTargetRow | null {
  if (!isRecord(raw)) return null;
  if (typeof raw.targetType !== 'string' || typeof raw.hasPwd !== 'boolean') return null;
  const unknownKeys = parseKeyValueRows(raw.unknownKeys);
  if (unknownKeys === null) return null;
  return {
    targetType: raw.targetType,
    dwf: parseNullableString(raw.dwf),
    out: parseNullableString(raw.out),
    hasPwd: raw.hasPwd,
    unknownKeys,
  };
}

/**
 * Normalise one `cad_dsd` answer.
 *
 * Returns `null` when the mandatory envelope fields are absent or malformed.
 * Malformed sheet rows are dropped rather than repaired; unknown rows are
 * kept. Only `hasPwd` is read for the password: a `pwd` value is never copied
 * into the normalised answer, so it cannot be displayed even if a carrier
 * mistakenly sent one.
 */
export function normalizeDsdAnswer(answer: unknown): DsdAnswer | null {
  if (!isRecord(answer)) return null;
  const path = answer.path;
  const name = answer.name;
  const version = answer.version;
  const minorVersion = answer.minorVersion;
  if (
    typeof path !== 'string'
    || typeof name !== 'string'
    || typeof version !== 'string'
    || typeof minorVersion !== 'string'
  ) {
    return null;
  }
  if (!Array.isArray(answer.sheets)) return null;
  const sheets: DsdSheetRow[] = [];
  for (const raw of answer.sheets) {
    const parsed = parseDsdSheet(raw);
    if (parsed !== null) sheets.push(parsed);
  }
  const target = parseDsdTarget(answer.target);
  if (target === null) return null;
  const blockData = parseKeyValueRows(answer.blockData);
  const sheetSetProperties = parseKeyValueRows(answer.sheetSetProperties);
  const versionUnknownKeys = parseKeyValueRows(answer.versionUnknownKeys);
  const minorVersionUnknownKeys = parseKeyValueRows(answer.minorVersionUnknownKeys);
  if (
    blockData === null
    || sheetSetProperties === null
    || versionUnknownKeys === null
    || minorVersionUnknownKeys === null
    || !Array.isArray(answer.unknownSections)
  ) {
    return null;
  }
  const unknownSections: DsdUnknownSectionRow[] = [];
  for (const raw of answer.unknownSections) {
    if (!isRecord(raw) || typeof raw.name !== 'string') continue;
    const keys = parseKeyValueRows(raw.keys);
    if (keys === null) continue;
    unknownSections.push({ name: raw.name, keys });
  }
  return {
    readOnly: answer.readOnly === true,
    applied: answer.applied === true,
    path,
    name,
    version,
    minorVersion,
    sheets,
    target,
    blockData,
    sheetSetProperties,
    unknownSections,
    versionUnknownKeys,
    minorVersionUnknownKeys,
    hasPwd: answer.hasPwd === true || target.hasPwd,
  };
}

/**
 * Read one `.dsd` sheet list through `cad_dsd`.
 *
 * A host refusal is thrown with the host's verbatim reason. A success that
 * does not declare `readOnly: true` / `applied: false` is refused too, so a
 * malformed answer can never be presented as an applied sheet list.
 */
export async function readDsd(invoke: Invoke, path: string): Promise<DsdAnswer> {
  const answer = await invoke(DSD_READ_COMMAND, { path });
  const parsed = normalizeDsdAnswer(answer);
  if (parsed === null || parsed.readOnly !== true || parsed.applied !== false) {
    throw new Error(
      'publish.dsd.invalid_answer: the host did not return a read-only DSD sheet-list inspection',
    );
  }
  return parsed;
}

/** Whether `path` is one sheet-list path ending in `.dsd` (case-insensitive). */
export function dsdPathValid(path: string): boolean {
  const trimmed = path.trim();
  if (trimmed === '') return false;
  if (/[\u0000-\u001f\u007f-\u009f]/.test(trimmed)) return false;
  return trimmed.toLowerCase().endsWith('.dsd');
}

/**
 * The typed `PUBLISH DSD <path.dsd> PDF <path.pdf>` line, or `null` when a
 * path cannot be spelled unambiguously (empty, wrong extension, control
 * character or double quote). The host owns matching the DSD sheets to the
 * open document and every `publish.dsd.*` refusal.
 */
export function publishDsdCommand(dsdPath: string, pdfPath: string): string | null {
  const dsd = dsdPath.trim();
  const pdf = pdfPath.trim();
  if (!dsdPathValid(dsd) || !publishPathValid(pdf)) return null;
  const dsdToken = publishToken(dsd);
  const pdfToken = publishToken(pdf);
  if (dsdToken === null || pdfToken === null) return null;
  return `PUBLISH DSD ${dsdToken} PDF ${pdfToken}`;
}

/** Every unknown key of the answer, tagged with its source section. */
export function dsdUnknownPairs(answer: DsdAnswer): readonly DsdUnknownPair[] {
  const out: DsdUnknownPair[] = [];
  const push = (source: string, rows: readonly DsdKeyValueRow[]): void => {
    for (const row of rows) out.push({ source, key: row.key, value: row.value });
  };
  push('DWF6Version', answer.versionUnknownKeys);
  push('DWF6MinorVersion', answer.minorVersionUnknownKeys);
  push('Target', answer.target.unknownKeys);
  for (const sheet of answer.sheets) push(sheet.sheetName, sheet.unknownKeys);
  for (const section of answer.unknownSections) push(section.name, section.keys);
  return out;
}
