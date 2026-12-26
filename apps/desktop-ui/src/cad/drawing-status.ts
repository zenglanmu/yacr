// Drawing-space status rows: layout tabs, title-block fields and active space.
//
// Split from `cad-status.ts` to keep that module under the file-size ceiling; the
// public types are re-exported there so callers keep one import site.
export interface CadLayoutTab {
  readonly id: number;
  readonly name: string;
  readonly supported: boolean;
  readonly reason: string | null;
  readonly viewportCount: number;
  readonly titleFields?: readonly CadTitleField[];
  /** The layout's stored page setup; absent on an older host. */
  readonly paper?: CadLayoutPaperStatus | null;
}

/** The stored plot area kind (`PlotSettingsRecord.plot_type` token). */
export type CadLayoutPlotType = 'display' | 'extents' | 'limits' | 'view' | 'window' | 'layout';

/** Stored unprintable margins in the paper's own units. */
export interface CadPlotMargins {
  readonly left: number;
  readonly top: number;
  readonly right: number;
  readonly bottom: number;
}

/** The stored page setup of one paper layout (`cad_status.layouts[].paper`). */
export interface CadLayoutPaperStatus {
  readonly name: string;
  readonly width: number;
  readonly height: number;
  readonly scaleNumerator: number;
  readonly scaleDenominator: number;
  readonly rotation: number;
  readonly provenance: 'imported' | 'authored' | 'default';
  /** Stored printer/plotter device name; absent on a host that reports none. */
  readonly plotDevice?: string | null;
  /** Stored plot style sheet name; absent on a host that reports none. */
  readonly plotStyle?: string | null;
  /** Stored plot area kind; absent on an older host. */
  readonly plotType?: CadLayoutPlotType | null;
  /** Stored unprintable margins; absent on an older host. */
  readonly margins?: CadPlotMargins | null;
}

export interface CadTitleField {
  readonly field: string;
  readonly value: string;
}

export type CadActiveSpace =
  | { readonly kind: 'model' }
  | { readonly kind: 'paper'; readonly id: number };

/** The active paper layout's current layout viewport state (`cad_status.viewport`). */
export interface CadStatusViewport {
  /** Whether the viewport's model content is switched off (`MVIEW OFF`); the frame stays visible. */
  readonly off: boolean;
}

function nonNegativeInteger(raw: unknown): boolean {
  return typeof raw === 'number' && Number.isSafeInteger(raw) && raw >= 0;
}

function isTitleField(value: unknown): boolean {
  if (value === null || typeof value !== 'object' || Array.isArray(value)) return false;
  const fields = value as Record<string, unknown>;
  return typeof fields['field'] === 'string' && fields['field'] !== ''
    && typeof fields['value'] === 'string';
}

function isFiniteNumber(raw: unknown): boolean {
  return typeof raw === 'number' && Number.isFinite(raw);
}

/** An additive read-only plot name: absent/null is "not reported", a present
 * value must be a non-empty string (the host omits the key at its default). */
function isOptionalPlotName(raw: unknown): boolean {
  return raw === undefined || raw === null
    || (typeof raw === 'string' && raw.trim() !== '');
}

const PLOT_TYPE_TOKENS: readonly string[] = Object.freeze([
  'display', 'extents', 'limits', 'view', 'window', 'layout',
]);

function isOptionalPlotType(raw: unknown): boolean {
  return raw === undefined || raw === null
    || (typeof raw === 'string' && PLOT_TYPE_TOKENS.includes(raw));
}

function isOptionalPlotMargins(raw: unknown): boolean {
  if (raw === undefined || raw === null) return true;
  if (typeof raw !== 'object' || Array.isArray(raw)) return false;
  const margins = raw as Record<string, unknown>;
  return ['left', 'top', 'right', 'bottom'].every(key => {
    const value = margins[key];
    return typeof value === 'number' && Number.isFinite(value) && value >= 0;
  });
}

function isLayoutPaper(value: unknown): boolean {
  if (value === null || typeof value !== 'object' || Array.isArray(value)) return false;
  const paper = value as Record<string, unknown>;
  return typeof paper.name === 'string'
    && isFiniteNumber(paper.width) && (paper.width as number) >= 0
    && isFiniteNumber(paper.height) && (paper.height as number) >= 0
    && isFiniteNumber(paper.scaleNumerator) && (paper.scaleNumerator as number) > 0
    && isFiniteNumber(paper.scaleDenominator) && (paper.scaleDenominator as number) > 0
    && (paper.rotation === 0 || paper.rotation === 90 || paper.rotation === 180 || paper.rotation === 270)
    && (paper.provenance === 'imported' || paper.provenance === 'authored' || paper.provenance === 'default')
    && isOptionalPlotName(paper.plotDevice)
    && isOptionalPlotName(paper.plotStyle)
    && isOptionalPlotType(paper.plotType)
    && isOptionalPlotMargins(paper.margins);
}

export function isLayoutTab(value: unknown): boolean {
  if (!value || typeof value !== 'object' || Array.isArray(value)) return false;
  const tab = value as Record<string, unknown>;
  return nonNegativeInteger(tab.id)
    && typeof tab.name === 'string'
    && typeof tab.supported === 'boolean'
    && (tab.reason === null || typeof tab.reason === 'string')
    && nonNegativeInteger(tab.viewportCount)
    && (tab.titleFields === undefined
      || (Array.isArray(tab.titleFields) && tab.titleFields.every(isTitleField)))
    && (tab.paper === undefined || tab.paper === null || isLayoutPaper(tab.paper));
}

export function isActiveSpace(value: unknown): boolean {
  if (value === null || typeof value !== 'object' || Array.isArray(value)) return false;
  const space = value as Record<string, unknown>;
  if (space.kind !== 'model' && space.kind !== 'paper') return false;
  return space.kind !== 'paper' || nonNegativeInteger(space.id);
}

export interface CadBomRow {
  readonly item: number;
  readonly part: string;
  readonly quantity: number;
  readonly values?: Readonly<Record<string, string>>;
  readonly derived?: Readonly<Record<string, string>>;
}

export interface CadBomDerivedColumn {
  readonly key: string;
  readonly header: string;
  readonly width: number;
  readonly source: string;
}

export interface CadBomColumn {
  readonly key: string;
  readonly header: string;
  readonly width: number;
}

export interface CadDrawingBom {
  readonly sheet: number;
  readonly rows: readonly CadBomRow[];
  readonly headers: readonly [string, string, string];
  readonly widths: readonly [number, number, number];
  readonly textHeight: number;
  readonly extraColumns: readonly CadBomColumn[];
  readonly derivedColumns: readonly CadBomDerivedColumn[];
  readonly templates: readonly string[];
  readonly rollup: boolean;
  readonly sources: number;
}

/** One document-level drawing revision row (`cad_status.revisions[]`). */
export interface CadRevisionStatus {
  readonly label: string;
  readonly description: string;
  /** The stored revision date token; absent on an older host (treated as empty). */
  readonly date?: string;
  /** The stored approver token; absent on an older host (treated as empty). */
  readonly approved?: string;
}

// The host writes a date/approver as one token of at most 32 UTF-8 bytes with
// no whitespace or control characters; an older host omits both keys and an
// empty string is the stored "absent" value.
function isRevisionDetail(raw: unknown): boolean {
  if (raw === undefined) return true;
  if (typeof raw !== 'string') return false;
  if (raw === '') return true;
  return !/[\u0000-\u001f\u007f-\u009f]/.test(raw)
    && !/\s/.test(raw)
    && new TextEncoder().encode(raw).length <= 32;
}

export function isRevisionRow(value: unknown): boolean {
  if (value === null || typeof value !== 'object' || Array.isArray(value)) return false;
  const row = value as Record<string, unknown>;
  return typeof row.label === 'string' && /^[A-Z]+$/.test(row.label)
    && typeof row.description === 'string' && row.description.trim() !== ''
    && !/[\u0000-\u001f\u007f-\u009f]/.test(row.description)
    && isRevisionDetail(row.date) && isRevisionDetail(row.approved);
}

export function isRevisions(value: unknown): boolean {
  return Array.isArray(value) && value.every(isRevisionRow);
}

function isBomRow(value: unknown): boolean {
  if (value === null || typeof value !== 'object' || Array.isArray(value)) return false;
  const row = value as Record<string, unknown>;
  return typeof row.item === 'number' && Number.isSafeInteger(row.item) && row.item > 0
    && typeof row.part === 'string' && row.part !== ''
    && typeof row.quantity === 'number' && Number.isSafeInteger(row.quantity) && row.quantity >= 0;
}

function isBomValues(value: unknown): boolean {
  if (value === undefined) return true;
  if (value === null || typeof value !== 'object' || Array.isArray(value)) return false;
  return Object.entries(value as Record<string, unknown>).every(
    ([key, text]) => /^[A-Z][A-Z0-9_]{0,15}$/.test(key) && typeof text === 'string',
  );
}

function isBomDerivedColumn(value: unknown): boolean {
  if (value === null || typeof value !== 'object' || Array.isArray(value)) return false;
  const column = value as Record<string, unknown>;
  return typeof column.key === 'string' && /^[A-Z][A-Z0-9_]{0,15}$/.test(column.key)
    && typeof column.header === 'string' && column.header !== ''
    && typeof column.width === 'number' && Number.isFinite(column.width) && column.width > 0
    && typeof column.source === 'string' && column.source !== '';
}

function isBomColumn(value: unknown): boolean {
  if (value === null || typeof value !== 'object' || Array.isArray(value)) return false;
  const column = value as Record<string, unknown>;
  return typeof column.key === 'string' && /^[A-Z][A-Z0-9_]{0,15}$/.test(column.key)
    && typeof column.header === 'string' && column.header !== ''
    && typeof column.width === 'number' && Number.isFinite(column.width) && column.width > 0;
}

function isTriple(value: unknown, ok: (item: unknown) => boolean): boolean {
  return Array.isArray(value) && value.length === 3 && value.every(ok);
}

export function isDrawingBom(value: unknown): boolean {
  if (value === null || typeof value !== 'object' || Array.isArray(value)) return false;
  const bom = value as Record<string, unknown>;
  return typeof bom.sheet === 'number' && Number.isSafeInteger(bom.sheet) && bom.sheet >= 0
    && Array.isArray(bom.rows) && bom.rows.every(isBomRow)
    && isTriple(bom.headers, header => typeof header === 'string' && header !== '')
    && isTriple(bom.widths, width => typeof width === 'number' && Number.isFinite(width) && width > 0)
    && typeof bom.textHeight === 'number' && Number.isFinite(bom.textHeight) && bom.textHeight > 0
    && Array.isArray(bom.extraColumns) && bom.extraColumns.every(isBomColumn)
    && Array.isArray(bom.derivedColumns) && bom.derivedColumns.every(isBomDerivedColumn)
    && Array.isArray(bom.templates) && bom.templates.every(name => typeof name === 'string' && name !== '')
    && typeof bom.rollup === 'boolean'
    && typeof bom.sources === 'number' && Number.isSafeInteger(bom.sources) && bom.sources >= 0
    && bom.rows.every((row: unknown) =>
      row !== null && typeof row === 'object' && isBomValues((row as { values?: unknown }).values));
}
