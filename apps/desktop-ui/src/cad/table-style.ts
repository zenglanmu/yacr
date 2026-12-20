// Table Style editor model (pure data, no React/DOM).
//
// The Table Style dialog edits the selected TABLE's style snapshot. This build
// projects that snapshot from the one selected table (`cad_status.tableStyle`)
// and writes every modelled field through the existing typed
// `TABLESTYLE [<name>] [DESC ...] [MARGIN ...] [ROW <kind> HEIGHT ... TEXTSTYLE
// ... ALIGN ... COLOR ... FILL ... BORDERCOLOR ... LINEWEIGHT ... BORDER <edge>
// ...] [TITLE|HEADER ...]` command: text height/style/alignment, text colour,
// fill, four-edge border colour/lineweight, per-edge visibility/double-line
// spacing and the three row value sets. A style-name change starts from the
// host's named defaults, so the plan resends every exposed field to preserve
// the draft.
//
// Colour and lineweight draft tokens are the wire spellings the shared
// `ColorField` chooser emits (`BYLAYER`/`aci:N`/`#rrggbb`, or `NONE` for a fill)
// plus `MIXED`/`BYLAYER` sentinels for the uniform row fields:
//
//   * a stored true colour (`#rrggbb`, no canonical ACI index) is shown and
//     kept verbatim while unchanged — the typed grammar cannot write it, so a
//     pick of a palette colour is what replaces it;
//   * per-edge border colours/lineweights that differ across the four edges
//     show as `MIXED`; the `BORDERCOLOR`/`LINEWEIGHT` fields address all four
//     edges at once, so nothing is written until the user picks one value;
//   * renaming resends every modelled field, so a draft that still carries a
//     non-writable stored value (true colour, mixed edges or a non-canonical
//     lineweight) is refused locally instead of silently losing it.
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

function borderFieldsFor(
  edge: TableBorderEdge,
  draftEdge: TableBorderDraft,
  baseEdge: TableBorderDraft,
  forceAll: boolean,
): string[] {
  const draftSpacing = parseNonNegative(draftEdge.spacing) as number;
  const baseSpacing = parseNonNegative(baseEdge.spacing) ?? 0;
  const visibleChanged = draftEdge.visible !== baseEdge.visible;
  const spacingChanged = draftSpacing !== baseSpacing;
  if (!forceAll && !visibleChanged && !spacingChanged) return [];
  const edgeWord = edge.toUpperCase();
  const spacingText = draftEdge.spacing.trim();
  if (!draftEdge.visible) {
    const fields: string[] = [];
    if (forceAll || spacingChanged) {
      // `OFF` alone keeps a stored spacing, so state the spacing explicitly
      // before hiding when the style is re-sent or the spacing changed.
      fields.push(draftSpacing > 0
        ? `BORDER ${edgeWord} DOUBLE ${spacingText}`
        : `BORDER ${edgeWord} SINGLE`);
    }
    fields.push(`BORDER ${edgeWord} OFF`);
    return fields;
  }
  return [draftSpacing > 0
    ? `BORDER ${edgeWord} DOUBLE ${spacingText}`
    : `BORDER ${edgeWord} SINGLE`];
}

/** Build the one real `TABLESTYLE` write for the draft's changed fields. */
export function tableStylePlan(
  style: CadTableStyleStatus,
  draft: TableStyleDraft,
): TableStylePlan {
  const errorKey = tableStyleDraftErrorKey(style, draft);
  if (errorKey !== null) return { command: null, errorKey, changed: false };
  const name = draft.name.trim();
  const nameChanged = name !== style.name;
  const forceAll = nameChanged;
  const fields: string[] = [];

  const horizontal = parseNonNegative(draft.horizontalMargin) as number;
  const vertical = parseNonNegative(draft.verticalMargin) as number;
  if (forceAll || horizontal !== style.horizontalMargin || vertical !== style.verticalMargin) {
    fields.push(`MARGIN ${draft.horizontalMargin.trim()} ${draft.verticalMargin.trim()}`);
  }
  const baselineDirection: TableStyleDirection = style.direction === 'up' ? 'up' : 'down';
  if (forceAll || draft.direction !== baselineDirection) {
    fields.push(`DIRECTION ${draft.direction === 'up' ? 'UP' : 'DOWN'}`);
  }
  const titleSuppressed = !draft.titleShown;
  if (forceAll || titleSuppressed !== style.titleSuppressed) {
    fields.push(`TITLE ${titleSuppressed ? 'OFF' : 'ON'}`);
  }
  const headerSuppressed = !draft.headerShown;
  if (forceAll || headerSuppressed !== style.headerSuppressed) {
    fields.push(`HEADER ${headerSuppressed ? 'OFF' : 'ON'}`);
  }
  for (const kind of TABLE_ROW_KEYS) {
    const baselineRow = effectiveTableRow(style, kind);
    const baseline = rowAppearance(baselineRow);
    const row = draft.rows[kind];
    const height = parsePositive(row.textHeight) as number;
    const textStyle = row.textStyleName.trim();
    const rowFields: string[] = [];
    const differs = height !== baselineRow.textHeight
      || textStyle !== baselineRow.textStyleName
      || row.alignment !== baselineRow.alignment;
    if (forceAll || differs) {
      rowFields.push(
        `HEIGHT ${row.textHeight.trim()} TEXTSTYLE ${textStyle} ALIGN ${row.alignment}`,
      );
    }
    const baselineFormat = rowFormatDraft(baselineRow);
    if (forceAll || !sameRowFormat(row.format, baselineFormat)) {
      const dataType = parseTableCellDataType(row.format.dataType);
      const unitType = parseTableUnitType(row.format.unitType);
      if (dataType === null || unitType === null) {
        return { command: null, errorKey: 'table_cell_format.error.unknown_data_type', changed: false };
      }
      const formatFields = [`FORMAT DATATYPE ${dataType} UNIT ${unitType}`];
      if (row.format.formatString !== '') formatFields.push(`FMT ${row.format.formatString}`);
      rowFields.push(...formatFields);
    }
    if (forceAll || row.textColor !== baseline.textColor) {
      const token = colorCommandToken('textColor', row.textColor);
      if (token === null) {
        return { command: null, errorKey: 'table_style.error.color_invalid', changed: false };
      }
      rowFields.push(`COLOR ${token}`);
    }
    if (forceAll || row.fillColor !== baseline.fillColor) {
      const token = colorCommandToken('fillColor', row.fillColor);
      if (token === null) {
        return { command: null, errorKey: 'table_style.error.color_invalid', changed: false };
      }
      rowFields.push(`FILL ${token}`);
    }
    if (forceAll || row.borderColor !== baseline.borderColor) {
      const token = colorCommandToken('borderColor', row.borderColor);
      if (token === null) {
        return { command: null, errorKey: 'table_style.error.color_invalid', changed: false };
      }
      rowFields.push(`BORDERCOLOR ${token}`);
    }
    if (forceAll || row.lineweight !== baseline.lineweight) {
      const token = row.lineweight === 'BYLAYER' || TABLE_LINEWEIGHT_OPTIONS.includes(row.lineweight)
        ? row.lineweight
        : null;
      if (token === null) {
        return {
          command: null,
          errorKey: 'table_style.error.lineweight_invalid',
          changed: false,
        };
      }
      rowFields.push(`LINEWEIGHT ${token}`);
    }
    for (const edge of TABLE_BORDER_EDGES) {
      rowFields.push(...borderFieldsFor(edge, row.borders[edge], baseline.borders[edge], forceAll));
    }
    if (rowFields.length > 0) fields.push(`ROW ${kind.toUpperCase()}`, ...rowFields);
  }
  const description = draft.description.trim();
  const descriptionChanged = description !== style.description.trim();
  const writeDescription = description.length > 0 && (forceAll || descriptionChanged);
  const changed = nameChanged || fields.length > 0 || writeDescription;
  if (!changed) return { command: null, errorKey: null, changed: false };
  const parts = ['TABLESTYLE'];
  if (nameChanged) parts.push(name);
  parts.push(...fields);
  if (writeDescription) parts.push(`DESC ${description}`);
  return { command: parts.join(' '), errorKey: null, changed: true };
}

/**
 * Default name for the Create New form's copy. The typed `TABLESTYLE` grammar
 * takes the style name as one whitespace-delimited token, so the reference
 * `Copy of <base>` wording is rendered with an underscore instead of spaces.
 */
export function tableStyleCopyName(base: unknown): string {
  const clean = String(base ?? '').trim();
  return `${clean.length > 0 ? clean : 'Standard'}_Copy`;
}

/**
 * Create New plan: copy the selected table's style snapshot into a new style
 * name and assign it to the selected table through the same `TABLESTYLE` write.
 * A name that already matches the snapshot case-insensitively would be a rename
 * to itself, so it is refused locally as an existing name.
 */
export function tableStyleCreatePlan(
  style: CadTableStyleStatus,
  rawName: unknown,
): TableStylePlan {
  const name = String(rawName ?? '').trim();
  const draft: TableStyleDraft = { ...tableStyleDraft(style), name };
  return tableStyleNewDraftPlan(style, draft);
}

/**
 * Plan for the two-stage Create New flow's New Table Style form: the draft is
 * editable (name and fields), but the name still has to differ from the
 * snapshot's style name case-insensitively — otherwise the write would modify
 * the existing style instead of creating a new one.
 */
export function tableStyleNewDraftPlan(
  style: CadTableStyleStatus,
  draft: TableStyleDraft,
): TableStylePlan {
  if (draft.name.trim().toLowerCase() === style.name.toLowerCase()) {
    return { command: null, errorKey: 'table_style.error.name_exists', changed: false };
  }
  return tableStylePlan(style, draft);
}
