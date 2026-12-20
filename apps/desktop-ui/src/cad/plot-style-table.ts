// Plot Style Table inspector model (pure data + helpers, no React/DOM).
//
// Bare `STYLESMANAGER` is a chrome-local selector that opens the read-only
// Plot Style Table inspector. The host's request-carrying read
// (`cad_plot_style_table` / `kind: "plotStyleTable"`) reads one user-named
// `.ctb`/`.stb` file on a native carrier, parses it with acadrust's `plot_style`
// codec and returns the real metadata and entries. This dialog shows what the
// file says and **never** applies, edits or saves the table; the Rust side
// attaches `readOnly: true` / `applied: false` and the frontend refuses an
// answer that does not carry both.
import type { Invoke } from '../host/invoke.ts';

/** The request-carrying host read for one plot style table file. */
export const PLOT_STYLE_TABLE_COMMAND = 'cad_plot_style_table';

/** The command-line selector that opens the read-only inspector. */
export const STYLESMANAGER_COMMAND = 'STYLESMANAGER';

/** The two inspector tabs, in dialog order. */
export type PlotStyleTableTabId = 'general' | 'table';

/** One inspector tab. */
export interface PlotStyleTableTab {
  readonly id: PlotStyleTableTabId;
  readonly labelKey: string;
}

/** The tab order: General, then TableView. */
export const PLOT_STYLE_TABLE_TABS: readonly PlotStyleTableTab[] = Object.freeze([
  Object.freeze({ id: 'general', labelKey: 'plot_style_table.tab.general' }),
  Object.freeze({ id: 'table', labelKey: 'plot_style_table.tab.table' }),
]);

/** TableView columns, in display order. */
export interface PlotStyleTableColumn {
  readonly id: string;
  readonly labelKey: string;
}

export const PLOT_STYLE_TABLE_COLUMNS: readonly PlotStyleTableColumn[] = Object.freeze([
  Object.freeze({ id: 'name', labelKey: 'plot_style_table.column.name' }),
  Object.freeze({ id: 'aci', labelKey: 'plot_style_table.column.aci' }),
  Object.freeze({ id: 'color', labelKey: 'plot_style_table.column.color' }),
  Object.freeze({ id: 'lineweight', labelKey: 'plot_style_table.column.lineweight' }),
  Object.freeze({ id: 'screening', labelKey: 'plot_style_table.column.screening' }),
  Object.freeze({ id: 'grayscale', labelKey: 'plot_style_table.column.grayscale' }),
  Object.freeze({ id: 'pen', labelKey: 'plot_style_table.column.pen' }),
]);

/** One inspected entry of a CTB (colour-indexed) or STB (named) table. */
export interface PlotStyleEntryRow {
  /** ACI colour index (1..=255) for a CTB entry; `null` for an STB style. */
  readonly aci: number | null;
  readonly name: string;
  readonly localizedName: string;
  readonly description: string;
  readonly color: readonly [number, number, number] | null;
  readonly resolvedColor: readonly [number, number, number] | null;
  readonly lineweight: number;
  readonly lineweightMm: number | null;
  readonly screening: number;
  readonly screeningFactor: number;
  readonly colorPolicy: number;
  readonly grayscale: boolean;
  readonly physicalPenNumber: number;
  readonly virtualPenNumber: number;
  readonly linepatternSize: number;
  readonly linetype: number;
  readonly adaptiveLinetype: boolean;
  readonly fillStyle: number;
  readonly endStyle: number;
  readonly joinStyle: number;
}

/** One normalised `cad_plot_style_table` answer. */
export interface PlotStyleTableAnswer {
  readonly readOnly: boolean;
  readonly applied: boolean;
  readonly path: string;
  readonly name: string;
  readonly isStb: boolean;
  readonly description: string;
  readonly scaleFactor: number;
  readonly applyFactor: boolean;
  readonly customLineweightDisplayUnits: number;
  readonly lineweights: readonly number[];
  readonly entries: readonly PlotStyleEntryRow[];
  readonly loadWarnings: readonly string[];
}

/**
 * Whether typed text is the bare `STYLESMANAGER` selector.
 *
 * Only the single whole token matches: `-STYLESMANAGER`, `STYLESMANAGER x` and
 * near names stay router lines. The typed word works without an open drawing.
 */
export function isPlotStyleTableDialogCommand(text: unknown): boolean {
  return String(text ?? '').trim().toUpperCase() === STYLESMANAGER_COMMAND;
}

function finiteNumber(value: unknown): value is number {
  return typeof value === 'number' && Number.isFinite(value);
}

function rgbTriple(value: unknown): readonly [number, number, number] | null {
  if (!Array.isArray(value) || value.length !== 3) return null;
  const r: unknown = value[0];
  const g: unknown = value[1];
  const b: unknown = value[2];
  if (!finiteNumber(r) || !finiteNumber(g) || !finiteNumber(b)) return null;
  if (r < 0 || r > 255 || g < 0 || g > 255 || b < 0 || b > 255) return null;
  return Object.freeze([Math.round(r), Math.round(g), Math.round(b)] as [number, number, number]);
}

function nonNegativeInteger(value: unknown, fallback: number): number {
  return finiteNumber(value) && Number.isInteger(value) && value >= 0 ? value : fallback;
}

function parseEntry(raw: unknown): PlotStyleEntryRow | null {
  const item = raw as Record<string, unknown> | null | undefined;
  if (item === null || item === undefined || typeof item !== 'object') return null;
  const name = item.name;
  if (typeof name !== 'string') return null;
  const lineweight = item.lineweight;
  const screening = item.screening;
  if (!finiteNumber(lineweight) || !finiteNumber(screening)) return null;
  const aci = finiteNumber(item.aci) && Number.isInteger(item.aci) && item.aci >= 0
    ? item.aci
    : null;
  const lineweightMm = finiteNumber(item.lineweightMm) ? item.lineweightMm : null;
  const screeningFactor = finiteNumber(item.screeningFactor)
    ? item.screeningFactor
    : Math.min(Math.max(screening, 0), 100) / 100;
  return {
    aci,
    name,
    localizedName: typeof item.localizedName === 'string' ? item.localizedName : '',
    description: typeof item.description === 'string' ? item.description : '',
    color: rgbTriple(item.color),
    resolvedColor: rgbTriple(item.resolvedColor),
    lineweight,
    lineweightMm,
    screening,
    screeningFactor,
    colorPolicy: nonNegativeInteger(item.colorPolicy, 0),
    grayscale: item.grayscale === true,
    physicalPenNumber: nonNegativeInteger(item.physicalPenNumber, 0),
    virtualPenNumber: nonNegativeInteger(item.virtualPenNumber, 0),
    linepatternSize: finiteNumber(item.linepatternSize) ? item.linepatternSize : 0,
    linetype: nonNegativeInteger(item.linetype, 0),
    adaptiveLinetype: item.adaptiveLinetype === true,
    fillStyle: nonNegativeInteger(item.fillStyle, 0),
    endStyle: nonNegativeInteger(item.endStyle, 0),
    joinStyle: nonNegativeInteger(item.joinStyle, 0),
  };
}

/**
 * Normalise one `cad_plot_style_table` answer.
 *
 * Returns `null` when the mandatory envelope fields are absent or not the
 * shape the host contract declares; malformed entry rows are dropped rather
 * than repaired. The caller refuses a null answer instead of showing an empty
 * table that would read as "the file has no entries".
 */
export function parsePlotStyleTableAnswer(answer: unknown): PlotStyleTableAnswer | null {
  const source = answer as Record<string, unknown> | null | undefined;
  if (source === null || source === undefined || typeof source !== 'object') return null;
  const path = source.path;
  const name = source.name;
  const rawEntries = source.entries;
  if (typeof path !== 'string' || typeof name !== 'string') return null;
  if (!Array.isArray(rawEntries)) return null;
  const entries = rawEntries
    .map(parseEntry)
    .filter((row): row is PlotStyleEntryRow => row !== null);
  const lineweights = Array.isArray(source.lineweights)
    ? source.lineweights.filter(finiteNumber)
    : [];
  const loadWarnings = Array.isArray(source.loadWarnings)
    ? source.loadWarnings.filter((note): note is string => typeof note === 'string' && note.length > 0)
    : [];
  return {
    readOnly: source.readOnly === true,
    applied: source.applied === true,
    path,
    name,
    isStb: source.isStb === true,
    description: typeof source.description === 'string' ? source.description : '',
    scaleFactor: finiteNumber(source.scaleFactor) ? source.scaleFactor : 1,
    applyFactor: source.applyFactor === true,
    customLineweightDisplayUnits: nonNegativeInteger(source.customLineweightDisplayUnits, 0),
    lineweights,
    entries,
    loadWarnings,
  };
}

/**
 * Read one `.ctb`/`.stb` file through `cad_plot_style_table`.
 *
 * A host refusal is thrown with the host's verbatim reason. A success that
 * does not declare `readOnly: true` / `applied: false` is refused too, so a
 * malformed answer can never be presented as an applied table.
 */
export async function readPlotStyleTable(
  invoke: Invoke,
  path: string,
): Promise<PlotStyleTableAnswer> {
  const answer = await invoke(PLOT_STYLE_TABLE_COMMAND, { path });
  const parsed = parsePlotStyleTableAnswer(answer);
  if (parsed === null || parsed.readOnly !== true || parsed.applied !== false) {
    throw new Error(
      'plotstyle.invalid_answer: the host did not return a read-only plot style table inspection',
    );
  }
  return parsed;
}

/** The catalog key for the client-side empty-path check, or `null` when not empty. */
export function plotStylePathErrorKey(path: string): string | null {
  return path.trim().length === 0 ? 'plot_style_table.path_required' : null;
}

/** The catalog key naming the table type (CTB vs STB). */
export function plotStyleTableTypeKey(isStb: boolean): string {
  return isStb ? 'plot_style_table.type.stb' : 'plot_style_table.type.ctb';
}

/** `#RRGGBB` for a stored RGB triple (0..=255). */
export function formatPlotStyleColor(rgb: readonly [number, number, number]): string {
  return `#${rgb.map(part => Math.round(part).toString(16).padStart(2, '0')).join('').toUpperCase()}`;
}

/** The effective colour of an entry as a hex string, or `null` for object colour. */
export function plotStyleEntryColorHex(entry: PlotStyleEntryRow): string | null {
  const rgb = entry.resolvedColor ?? entry.color;
  return rgb === null ? null : formatPlotStyleColor(rgb);
}

/** A compact finite number (at most three decimals) for read-only display. */
export function formatPlotStyleNumber(value: number): string {
  if (!Number.isFinite(value)) return '';
  return String(Math.round(value * 1000) / 1000);
}

/** The effective lineweight text (`0.25 mm`), or `null` for object lineweight. */
export function plotStyleEntryLineweightMm(entry: PlotStyleEntryRow): string | null {
  return entry.lineweightMm === null ? null : `${formatPlotStyleNumber(entry.lineweightMm)} mm`;
}

/** The pen column text: the physical pen number, or an em dash when unset. */
export function plotStyleEntryPen(entry: PlotStyleEntryRow): string {
  return entry.physicalPenNumber > 0 ? String(entry.physicalPenNumber) : '—';
}

/** Entry display name, adding the localized name only when it differs. */
export function plotStyleEntryDisplayName(entry: PlotStyleEntryRow): string {
  const localized = entry.localizedName.trim();
  return localized.length > 0 && localized !== entry.name ? `${entry.name} (${localized})` : entry.name;
}
