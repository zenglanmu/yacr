// Split out of `table-style.ts` (piece 2) to keep both files within the 500-line gate.
import { tableStyleOf } from './cad-status.ts';
import type {
  CadStatus,
  CadTableStyleBorderStatus,
  CadTableStyleColorStatus,
  CadTableStyleRowStatus,
  CadTableStyleStatus,
} from './cad-status.ts';
import {
  parseTableCellDataType,
  parseTableUnitType,
  tableCellFormatDraftErrorKey,
} from './table-cell-format.ts';
import type { TableCellFormatDraft } from './table-cell-format.ts';


export type TableRowKey = 'data' | 'title' | 'header';
export type TableStyleDirection = 'down' | 'up';
export type TableAlignmentCode = 'TL' | 'TC' | 'TR' | 'ML' | 'MC' | 'MR' | 'BL' | 'BC' | 'BR';
export type TableBorderEdge = 'top' | 'right' | 'bottom' | 'left';

export const TABLE_ALIGNMENT_CODES: readonly TableAlignmentCode[] = Object.freeze([
  'TL', 'TC', 'TR', 'ML', 'MC', 'MR', 'BL', 'BC', 'BR',
]);

export const TABLE_ROW_KEYS: readonly TableRowKey[] = Object.freeze(['data', 'title', 'header']);
export const TABLE_BORDER_EDGES: readonly TableBorderEdge[] = Object.freeze([
  'top', 'right', 'bottom', 'left',
]);

/** The canonical lineweights (millimetres) the typed `LINEWEIGHT` field accepts. */
export const TABLE_LINEWEIGHT_OPTIONS: readonly string[] = Object.freeze([
  '0.00', '0.05', '0.09', '0.13', '0.15', '0.18', '0.20', '0.25', '0.30', '0.35', '0.40',
  '0.50', '0.53', '0.60', '0.70', '0.80', '0.90', '1.00', '1.06', '1.20', '1.40', '1.58',
  '2.00', '2.11',
]);

/** The spacing a double-line border gets when the checkbox turns on and none is stored. */
export const TABLE_BORDER_DEFAULT_DOUBLE_SPACING = '0.045';

export interface TableBorderDraft {
  /** Whether the edge is drawn (planned through the row's `BORDER <edge> …` fields). */
  readonly visible: boolean;
  /** Double-line spacing in drawing units; `'0'` is a single line. */
  readonly spacing: string;
}

export type TableBordersDraft = Readonly<Record<TableBorderEdge, TableBorderDraft>>;

export interface TableRowDraft {
  readonly textHeight: string;
  readonly textStyleName: string;
  readonly alignment: TableAlignmentCode;
  /** Row text colour: `'BYLAYER'`, `'aci:N'`, or a stored true colour `'#rrggbb'`. */
  readonly textColor: string;
  /** Row fill: `'NONE'`, `'aci:N'`, or a stored true colour `'#rrggbb'`. */
  readonly fillColor: string;
  /** Four-edge border colour: `'BYLAYER'`, `'aci:N'`, `'#rrggbb'` or `'MIXED'`. */
  readonly borderColor: string;
  /** Four-edge lineweight: `'BYLAYER'`, canonical millimetres or `'MIXED'`. */
  readonly lineweight: string;
  /** The four edges' own visibility and double-line spacing. */
  readonly borders: TableBordersDraft;
  /** The row's data format triple (data type / unit / format string). */
  readonly format: TableCellFormatDraft;
}

export interface TableStyleDraft {
  readonly name: string;
  readonly description: string;
  readonly horizontalMargin: string;
  readonly verticalMargin: string;
  readonly titleShown: boolean;
  readonly headerShown: boolean;
  /** The table's flow direction (`down` is the official default). */
  readonly direction: TableStyleDirection;
  readonly rows: Readonly<Record<TableRowKey, TableRowDraft>>;
}

export interface TableStylePlan {
  readonly command: string | null;
  readonly errorKey: string | null;
  readonly changed: boolean;
}

const CONTROL_CHARS = /[\u0000-\u001f\u007f]/;
const DECIMAL = /^\d+(?:\.\d+)?$/;
const ACI_TOKEN = /^aci:(\d+)$/;

/** Whether typed text is the bare `TABLESTYLE` dialog selector. */
export function isTableStyleDialogCommand(text: unknown): boolean {
  return String(text ?? '').trim().toUpperCase() === 'TABLESTYLE';
}

/** The selected TABLE's style snapshot, or `null` when none is reported. */
export function tableStyleState(
  status: Partial<CadStatus> | null | undefined,
): CadTableStyleStatus | null {
  return tableStyleOf(status);
}

/** Format one stored decimal for an input without trailing noise. */
export function formatTableNumber(value: number): string {
  if (!Number.isFinite(value)) return '';
  const clean = Object.is(value, -0) ? 0 : value;
  return String(Number(clean.toPrecision(12)));
}

function rgbHex(rgb: readonly number[]): string {
  return `#${rgb
    .map(channel => Math.max(0, Math.min(255, Math.round(channel))).toString(16).padStart(2, '0'))
    .join('')}`;
}

function statusColorToken(
  color: CadTableStyleColorStatus | null | undefined,
  absent: string,
): string {
  if (color === null || color === undefined) return absent;
  if (typeof color.aci === 'number') return `aci:${color.aci}`;
  return rgbHex(color.rgb);
}

function lineweightToken(hundredths: number | null | undefined): string {
  if (hundredths === null || hundredths === undefined) return 'BYLAYER';
  return (hundredths / 100).toFixed(2);
}

function borderDraft(border: CadTableStyleBorderStatus | undefined): TableBorderDraft {
  if (!border) return { visible: true, spacing: '0' };
  return { visible: border.visible, spacing: formatTableNumber(border.doubleSpacing) };
}

interface TableRowAppearance {
  readonly textColor: string;
  readonly fillColor: string;
  readonly borderColor: string;
  readonly lineweight: string;
  readonly borders: TableBordersDraft;
}

/** The stored row fields in draft-token form (old hosts fall back to defaults). */
function rowAppearance(row: CadTableStyleRowStatus): TableRowAppearance {
  const borders = row.borders;
  const colors = TABLE_BORDER_EDGES.map(edge =>
    statusColorToken(borders ? borders[edge].color : undefined, 'BYLAYER'));
  const weights = TABLE_BORDER_EDGES.map(edge =>
    lineweightToken(borders ? borders[edge].lineweightHundredths : undefined));
  return {
    textColor: statusColorToken(row.textColor, 'BYLAYER'),
    fillColor: statusColorToken(row.fillColor, 'NONE'),
    borderColor: colors.every(token => token === colors[0]) ? colors[0] : 'MIXED',
    lineweight: weights.every(token => token === weights[0]) ? weights[0] : 'MIXED',
    borders: {
      top: borderDraft(borders?.top),
      right: borderDraft(borders?.right),
      bottom: borderDraft(borders?.bottom),
      left: borderDraft(borders?.left),
    },
  };
}

/** The default stored data-format triple (General / Unitless / empty). */
export function defaultTableRowFormat(): TableCellFormatDraft {
  return { dataType: 'General', unitType: 'Unitless', formatString: '' };
}

/** The row's stored format draft; an older host without the key uses the default. */
function rowFormatDraft(row: CadTableStyleRowStatus): TableCellFormatDraft {
  const format = row.format;
  if (!format) return defaultTableRowFormat();
  return {
    dataType: parseTableCellDataType(format.dataType) ?? format.dataType,
    unitType: parseTableUnitType(format.unitType) ?? format.unitType,
    formatString: format.formatString,
  };
}

/** Whether two row format drafts agree after canonicalising the type/unit tokens. */
function sameRowFormat(a: TableCellFormatDraft, b: TableCellFormatDraft): boolean {
  const dataType = (value: string) => parseTableCellDataType(value) ?? value;
  const unitType = (value: string) => parseTableUnitType(value) ?? value;
  return dataType(a.dataType) === dataType(b.dataType)
    && unitType(a.unitType) === unitType(b.unitType)
    && a.formatString === b.formatString;
}

function rowDraft(row: CadTableStyleRowStatus): TableRowDraft {
  const appearance = rowAppearance(row);
  return {
    textHeight: formatTableNumber(row.textHeight),
    textStyleName: row.textStyleName,
    alignment: (TABLE_ALIGNMENT_CODES.find(code => code === row.alignment) ?? 'MC'),
    textColor: appearance.textColor,
    fillColor: appearance.fillColor,
    borderColor: appearance.borderColor,
    lineweight: appearance.lineweight,
    borders: appearance.borders,
    format: rowFormatDraft(row),
  };
}

/** The effective row values for a kind (title/header inherit data when linked). */
export function effectiveTableRow(
  style: CadTableStyleStatus,
  kind: TableRowKey,
): CadTableStyleRowStatus {
  if (kind === 'title') return style.titleRow ?? style.dataRow;
  if (kind === 'header') return style.headerRow ?? style.dataRow;
  return style.dataRow;
}

/** Whether a title/header row currently inherits the data row values. */
export function tableRowLinked(style: CadTableStyleStatus, kind: TableRowKey): boolean {
  if (kind === 'title') return style.titleRow === undefined || style.titleRow === null;
  if (kind === 'header') return style.headerRow === undefined || style.headerRow === null;
  return false;
}

/** Seed the dialog draft from the selected table's real style snapshot. */
export function tableStyleDraft(style: CadTableStyleStatus): TableStyleDraft {
  return {
    name: style.name,
    description: style.description,
    horizontalMargin: formatTableNumber(style.horizontalMargin),
    verticalMargin: formatTableNumber(style.verticalMargin),
    titleShown: !style.titleSuppressed,
    headerShown: !style.headerSuppressed,
    direction: style.direction === 'up' ? 'up' : 'down',
    rows: {
      data: rowDraft(style.dataRow),
      title: rowDraft(effectiveTableRow(style, 'title')),
      header: rowDraft(effectiveTableRow(style, 'header')),
    },
  };
}

function parseNonNegative(raw: unknown): number | null {
  const text = String(raw ?? '').trim();
  if (!DECIMAL.test(text)) return null;
  const value = Number(text);
  return Number.isFinite(value) && value >= 0 ? value : null;
}

function parsePositive(raw: unknown): number | null {
  const value = parseNonNegative(raw);
  return value !== null && value > 0 ? value : null;
}

function spacingNumber(text: string): number | null {
  return parseNonNegative(text);
}

function aciIndexOf(token: string): number | null {
  const match = ACI_TOKEN.exec(token.trim());
  if (!match) return null;
  const index = Number(match[1]);
  return Number.isInteger(index) && index >= 1 && index <= 255 ? index : null;
}

function mapBorders(
  borders: TableBordersDraft,
  update: (border: TableBorderDraft, edge: TableBorderEdge) => TableBorderDraft,
): TableBordersDraft {
  return {
    top: update(borders.top, 'top'),
    right: update(borders.right, 'right'),
    bottom: update(borders.bottom, 'bottom'),
    left: update(borders.left, 'left'),
  };
}

/** Whether the row draft has a double-line border on any edge. */
export function tableRowDoubleLine(row: TableRowDraft): boolean {
  return TABLE_BORDER_EDGES.some(edge => (spacingNumber(row.borders[edge].spacing) ?? 0) > 0);
}

/** The spacing shown for the row set: the first double-line edge, else the top edge. */
export function tableRowBorderSpacing(row: TableRowDraft): string {
  const doubled = TABLE_BORDER_EDGES.find(edge =>
    (spacingNumber(row.borders[edge].spacing) ?? 0) > 0);
  return row.borders[doubled ?? 'top'].spacing;
}

/** Toggle the double-line state, applying one spacing to all four edges. */
export function tableRowSetDoubleLine(row: TableRowDraft, on: boolean): Partial<TableRowDraft> {
  const current = tableRowBorderSpacing(row);
  const chosen = on
    ? ((spacingNumber(current) ?? 0) > 0 ? current.trim() : TABLE_BORDER_DEFAULT_DOUBLE_SPACING)
    : '0';
  return { borders: mapBorders(row.borders, border => ({ ...border, spacing: chosen })) };
}

/** Change the double-line spacing on all four edges of the row set. */
export function tableRowSetBorderSpacing(row: TableRowDraft, spacing: string): Partial<TableRowDraft> {
  return { borders: mapBorders(row.borders, border => ({ ...border, spacing })) };
}

export type TableBorderButtonId =
  | 'all'
  | 'outside'
  | 'inside'
  | 'bottom'
  | 'left'
  | 'top'
  | 'right'
  | 'none';

/** The draft patch one real border-pattern button applies. */
export function tableBorderButtonPatch(
  row: TableRowDraft,
  id: TableBorderButtonId,
): Partial<TableRowDraft> {
  if (id === 'all') {
    return { borders: mapBorders(row.borders, border => ({ ...border, visible: true })) };
  }
  if (id === 'none') {
    return { borders: mapBorders(row.borders, border => ({ ...border, visible: false })) };
  }
  if (id === 'top' || id === 'right' || id === 'bottom' || id === 'left') {
    const edge: TableBorderEdge = id;
    return {
      borders: mapBorders(row.borders, (border, key) => (
        key === edge ? { ...border, visible: !border.visible } : border
      )),
    };
  }
  return {};
}

/** Whether a real border-pattern button is currently pressed for this row. */
export function tableBorderButtonPressed(row: TableRowDraft, id: TableBorderButtonId): boolean {
  if (id === 'all') return TABLE_BORDER_EDGES.every(edge => row.borders[edge].visible);
  if (id === 'none') return TABLE_BORDER_EDGES.every(edge => !row.borders[edge].visible);
  if (id === 'top' || id === 'right' || id === 'bottom' || id === 'left') {
    return row.borders[id].visible;
  }
  return false;
}

type ColorField = 'textColor' | 'fillColor' | 'borderColor';

/** The typed `COLOR`/`FILL`/`BORDERCOLOR` token for a writable draft value. */
function colorCommandToken(field: ColorField, token: string): string | null {
  const symbolic = field === 'fillColor' ? 'NONE' : 'BYLAYER';
  if (token === symbolic) return symbolic;
  const index = aciIndexOf(token);
  return index === null ? null : String(index);
}

function colorFieldErrorKey(
  field: ColorField,
  draftToken: string,
  baselineToken: string,
  forceAll: boolean,
): string | null {
  if (draftToken === baselineToken) {
    // An unchanged stored value (including a true colour or a mixed border set)
    // is kept verbatim: the plan does not write it unless the style is renamed.
    if (!forceAll) return null;
    return colorCommandToken(field, draftToken) === null
      ? 'table_style.error.appearance_unexpressible'
      : null;
  }
  return colorCommandToken(field, draftToken) === null
    ? 'table_style.error.color_invalid'
    : null;
}

function lineweightFieldErrorKey(
  draftToken: string,
  baselineToken: string,
  forceAll: boolean,
): string | null {
  const writable = draftToken === 'BYLAYER' || TABLE_LINEWEIGHT_OPTIONS.includes(draftToken);
  if (draftToken === baselineToken) {
    if (!forceAll) return null;
    return writable ? null : 'table_style.error.appearance_unexpressible';
  }
  return writable ? null : 'table_style.error.lineweight_invalid';
}

function spacingErrorKey(text: string): string | null {
  const trimmed = text.trim();
  if (trimmed.length === 0) return 'table_style.error.spacing_required';
  if (/^-\d+(?:\.\d+)?$/.test(trimmed)) return 'table_style.error.spacing_negative';
  if (!DECIMAL.test(trimmed) || !Number.isFinite(Number(trimmed))) {
    return 'table_style.error.spacing_invalid';
  }
  return null;
}

/** Local validation key for the draft, or `null` when every field is usable. */
export function tableStyleDraftErrorKey(
  style: CadTableStyleStatus,
  draft: TableStyleDraft,
): string | null {
  const name = draft.name.trim();
  if (name.length === 0) return 'table_style.error.name_required';
  if (CONTROL_CHARS.test(name) || /\s/.test(name)) return 'table_style.error.name_invalid';
  const description = draft.description.trim();
  if (CONTROL_CHARS.test(description)) return 'table_style.error.description_invalid';
  const nameChanged = name !== style.name;
  if (!nameChanged && description.length === 0 && style.description.trim().length > 0) {
    return 'table_style.error.description_clear_unsupported';
  }
  for (const margin of [draft.horizontalMargin, draft.verticalMargin]) {
    const text = String(margin ?? '').trim();
    if (text.length === 0) return 'table_style.error.margin_required';
    if (/^-\d+(?:\.\d+)?$/.test(text)) return 'table_style.error.margin_negative';
    if (!DECIMAL.test(text) || !Number.isFinite(Number(text))) {
      return 'table_style.error.margin_invalid';
    }
  }
  if (draft.direction !== 'down' && draft.direction !== 'up') {
    return 'table_style.error.direction_invalid';
  }
  for (const kind of TABLE_ROW_KEYS) {
    const row = draft.rows[kind];
    const height = String(row.textHeight ?? '').trim();
    if (height.length === 0) return 'table_style.error.height_required';
    if (!DECIMAL.test(height) || !Number.isFinite(Number(height))) {
      return 'table_style.error.height_invalid';
    }
    if (Number(height) <= 0) return 'table_style.error.height_positive';
    const textStyle = row.textStyleName.trim();
    if (textStyle.length === 0) return 'table_style.error.text_style_required';
    if (CONTROL_CHARS.test(textStyle) || /\s/.test(textStyle)) {
      return 'table_style.error.text_style_invalid';
    }
    if (!TABLE_ALIGNMENT_CODES.includes(row.alignment)) return 'table_style.error.alignment_invalid';
    const baseline = rowAppearance(effectiveTableRow(style, kind));
    const colorError = colorFieldErrorKey('textColor', row.textColor, baseline.textColor, nameChanged)
      ?? colorFieldErrorKey('fillColor', row.fillColor, baseline.fillColor, nameChanged)
      ?? colorFieldErrorKey('borderColor', row.borderColor, baseline.borderColor, nameChanged);
    if (colorError !== null) return colorError;
    const lineweightError = lineweightFieldErrorKey(
      row.lineweight,
      baseline.lineweight,
      nameChanged,
    );
    if (lineweightError !== null) return lineweightError;
    // Row data format: an unchanged stored triple is kept verbatim; a changed
    // (or rename-resent) triple must be a writable canonical pair and pass the
    // same checks the cell format dialog applies. `TABLESTYLE` carries `FMT`
    // as one token, so whitespace inside the format string is refused.
    const baselineFormat = rowFormatDraft(effectiveTableRow(style, kind));
    if (nameChanged || !sameRowFormat(row.format, baselineFormat)) {
      const formatError = tableCellFormatDraftErrorKey(row.format);
      if (formatError !== null) return formatError;
      if (/\s/.test(row.format.formatString)) return 'table_cell_format.error.format_invalid';
    }
    for (const edge of TABLE_BORDER_EDGES) {
      const draftEdge = row.borders[edge];
      const baseEdge = baseline.borders[edge];
      const unchanged = draftEdge.visible === baseEdge.visible
        && draftEdge.spacing.trim() === baseEdge.spacing.trim();
      if (unchanged && !nameChanged) continue;
      const spacingError = spacingErrorKey(draftEdge.spacing);
      if (spacingError !== null) {
        return unchanged ? 'table_style.error.appearance_unexpressible' : spacingError;
      }
    }
  }
  return null;
}
export { ACI_TOKEN, CONTROL_CHARS, DECIMAL, aciIndexOf, borderDraft, colorCommandToken, colorFieldErrorKey, lineweightFieldErrorKey, lineweightToken, mapBorders, parseNonNegative, parsePositive, rgbHex, rowAppearance, rowDraft, rowFormatDraft, sameRowFormat, spacingErrorKey, spacingNumber, statusColorToken };
export type { ColorField, TableRowAppearance };
