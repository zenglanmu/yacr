// Split out of `table-cell-format.ts` (piece 2) to keep both files within the 500-line gate.
import { tableCellOf } from './cad-status.ts';
import type {
  CadStatus,
  CadTableCellFormatStatus,
  CadTableCellStatus,
} from './cad-status.ts';


/** The nine canonical data-type names, in dialog order. */
export const TABLE_CELL_DATA_TYPES = Object.freeze([
  'General',
  'Text',
  'Percentage',
  'Currency',
  'Date',
  'Angle',
  'Decimal Number',
  'Point',
  'Whole Number',
] as const);

export type TableCellDataTypeName = (typeof TABLE_CELL_DATA_TYPES)[number];

/** The seven canonical unit-type names. */
export const TABLE_CELL_UNIT_TYPES = Object.freeze([
  'Unitless',
  'Distance',
  'Angle',
  'Area',
  'Volume',
  'Currency',
  'Percentage',
] as const);

export type TableCellUnitTypeName = (typeof TABLE_CELL_UNIT_TYPES)[number];

/** Zero-suppression choices the rendered Decimal subset supports. */
export const TABLE_ZERO_SUPPRESSIONS = Object.freeze([
  'none',
  'leading',
  'trailing',
  'both',
] as const);

export type TableZeroSuppression = (typeof TABLE_ZERO_SUPPRESSIONS)[number];

/** The Decimal Number precision values (`%pr0`..`%pr8`). */
export const TABLE_CELL_PRECISIONS = Object.freeze([0, 1, 2, 3, 4, 5, 6, 7, 8] as const);

/** The supported default format strings for the two rendered numeric types. */
export const DEFAULT_DECIMAL_FORMAT = '%lu2%pr2';
export const DEFAULT_WHOLE_FORMAT = '%lu2';

/** Label keys for the nine data types (four are shared with the ribbon). */
export const TABLE_CELL_DATA_TYPE_LABEL_KEYS: Readonly<Record<TableCellDataTypeName, string>> = Object.freeze({
  General: 'ribbon.table.datatype.general',
  Text: 'ribbon.table.datatype.text',
  Percentage: 'ribbon.table.datatype.percentage',
  Currency: 'ribbon.table.datatype.currency',
  Date: 'ribbon.table.datatype.date',
  Angle: 'ribbon.table.datatype.angle',
  'Decimal Number': 'ribbon.table.datatype.decimal_number',
  Point: 'ribbon.table.datatype.point',
  'Whole Number': 'ribbon.table.datatype.whole_number',
});

/** Label keys for the seven unit kinds. */
export const TABLE_CELL_UNIT_LABEL_KEYS: Readonly<Record<TableCellUnitTypeName, string>> = Object.freeze({
  Unitless: 'table_cell_format.unit.unitless',
  Distance: 'table_cell_format.unit.distance',
  Angle: 'table_cell_format.unit.angle',
  Area: 'table_cell_format.unit.area',
  Volume: 'table_cell_format.unit.volume',
  Currency: 'table_cell_format.unit.currency',
  Percentage: 'table_cell_format.unit.percentage',
});

/** Label keys for the four zero-suppression choices. */
export const TABLE_ZERO_SUPPRESSION_LABEL_KEYS: Readonly<Record<TableZeroSuppression, string>> = Object.freeze({
  none: 'table_cell_format.zero.none',
  leading: 'table_cell_format.zero.leading',
  trailing: 'table_cell_format.zero.trailing',
  both: 'table_cell_format.zero.both',
});

/** The stable reason codes mirroring `cad_domain::TableFormatReason`. */
export type TableFormatReason =
  | 'unknown_data_type'
  | 'unknown_unit_type'
  | 'type_unit_mismatch'
  | 'format_not_allowed'
  | 'unknown_format_code'
  | 'unsupported_format_code'
  | 'code_not_allowed_for_type'
  | 'malformed_format_code'
  | 'duplicate_format_code'
  | 'unexpected_literal'
  | 'missing_linear_code'
  | 'missing_precision_code'
  | 'invalid_precision'
  | 'invalid_zero_suppression'
  | 'invalid_separator'
  | 'invalid_conversion_factor'
  | 'non_finite_value'
  | 'value_not_renderable'
  | 'unsupported_data_type';

/** The catalog key for a stable format reason code. */
export function tableFormatReasonKey(reason: TableFormatReason): string {
  return `table_cell_format.reason.${reason}`;
}

/** Parse a stored data-type token exactly like `TableCellDataType::parse`. */
export function parseTableCellDataType(token: string): TableCellDataTypeName | null {
  const key = String(token ?? '')
    .trim()
    .toLowerCase()
    .split(/\s+/)
    .filter(part => part.length > 0)
    .join(' ');
  switch (key) {
    case 'general': return 'General';
    case 'text': return 'Text';
    case 'percentage': return 'Percentage';
    case 'currency': return 'Currency';
    case 'date': return 'Date';
    case 'angle': return 'Angle';
    case 'decimal number':
    case 'decimalnumber':
    case 'decimal': return 'Decimal Number';
    case 'point': return 'Point';
    case 'whole number':
    case 'wholenumber':
    case 'whole': return 'Whole Number';
    default: return null;
  }
}

/** Parse a stored unit-type token exactly like `TableUnitType::parse`. */
export function parseTableUnitType(token: string): TableCellUnitTypeName | null {
  const key = String(token ?? '')
    .trim()
    .toLowerCase()
    .split(/\s+/)
    .filter(part => part.length > 0)
    .join(' ');
  switch (key) {
    case '':
    case 'unitless':
    case 'no units':
    case 'nounits':
    case 'none': return 'Unitless';
    case 'distance': return 'Distance';
    case 'angle': return 'Angle';
    case 'area': return 'Area';
    case 'volume': return 'Volume';
    case 'currency': return 'Currency';
    case 'percentage': return 'Percentage';
    default: return null;
  }
}

/** Whether the data type accepts the unit kind (the model's compatibility table). */
export function tableCellDataTypeAllowsUnit(
  dataType: TableCellDataTypeName,
  unitType: TableCellUnitTypeName,
): boolean {
  switch (dataType) {
    case 'General':
    case 'Text':
    case 'Date':
    case 'Point':
      return unitType === 'Unitless';
    case 'Percentage':
      return unitType === 'Unitless' || unitType === 'Percentage';
    case 'Currency':
      return unitType === 'Unitless' || unitType === 'Currency';
    case 'Angle':
      return unitType === 'Unitless' || unitType === 'Angle';
    case 'Decimal Number':
    case 'Whole Number':
      return unitType === 'Unitless' || unitType === 'Distance'
        || unitType === 'Area' || unitType === 'Volume';
    default:
      return false;
  }
}

/** The unit options the dialog offers for one data type. */
export function allowedUnitsForDataType(dataType: TableCellDataTypeName): readonly TableCellUnitTypeName[] {
  return Object.freeze(TABLE_CELL_UNIT_TYPES.filter(unit => tableCellDataTypeAllowsUnit(dataType, unit)));
}

/** Whether `TableCellFormat::render` has a rendering rule for this type. */
export function tableCellDataTypeRendersHere(dataType: TableCellDataTypeName): boolean {
  return dataType === 'General' || dataType === 'Text'
    || dataType === 'Decimal Number' || dataType === 'Whole Number';
}

/** The editable draft: the stored triple with canonical type/unit tokens when recognised. */
export interface TableCellFormatDraft {
  /** Canonical data-type name, or the stored token when it is not recognised. */
  readonly dataType: string;
  /** Canonical unit-type name, or the stored token when it is not recognised. */
  readonly unitType: string;
  /** The stored format string (FMT), verbatim. */
  readonly formatString: string;
}

/** Seed the dialog draft from the host's real `tableCell.format` projection. */
export function tableCellFormatDraft(format: CadTableCellFormatStatus): TableCellFormatDraft {
  return {
    dataType: parseTableCellDataType(format.dataType) ?? format.dataType,
    unitType: parseTableUnitType(format.unitType) ?? format.unitType,
    formatString: format.formatString,
  };
}

/** The dialog's availability: a picked cell that carries the real format block. */
export function tableCellFormatState(
  status: Partial<CadStatus> | null | undefined,
): { readonly cell: CadTableCellStatus; readonly format: CadTableCellFormatStatus } | null {
  const cell = tableCellOf(status);
  if (!cell || !cell.format) return null;
  return { cell, format: cell.format };
}

/** The parsed structured fields of the rendered numeric subset. */
export interface NumericFormatSpec {
  readonly precision: number | null;
  readonly zeroSuppression: TableZeroSuppression;
  readonly decimalSeparator: string | null;
  readonly listSeparator: string | null;
  readonly prefix: string;
  readonly suffix: string;
  readonly conversionFactor: string | null;
}

export type NumericFormatParseResult =
  | { readonly ok: true; readonly spec: NumericFormatSpec }
  | { readonly ok: false; readonly reason: TableFormatReason };

function emptySpec(precision: number | null): NumericFormatSpec {
  return {
    precision,
    zeroSuppression: 'none',
    decimalSeparator: null,
    listSeparator: null,
    prefix: '',
    suffix: '',
    conversionFactor: null,
  };
}

function failed(reason: TableFormatReason): NumericFormatParseResult {
  return { ok: false, reason };
}

function isPrintableAscii(value: number): boolean {
  return Number.isInteger(value) && value >= 32 && value <= 126;
}

function parseAsciiSeparator(digits: string): string | null {
  const value = Number(digits);
  return isPrintableAscii(value) ? String.fromCharCode(value) : null;
}

/**
 * Parse the rendered numeric format-string subset for one data type.
 *
 * This mirrors `NumericSpec::parse` in `cad_domain::TableEntity::cell_format`:
 * the same code set, the same per-type allowances and the same refusal reasons.
 * `General` / `Text` accept only the empty string; stored-only data types have
 * no structured parse (the result is an empty spec and the caller does not rely
 * on it).
 */
export function parseNumericFormat(
  dataType: TableCellDataTypeName,
  formatString: string,
): NumericFormatParseResult {
  return parseNumericFormatImpl(dataType, formatString, true);
}

function parseNumericFormatImpl(
  dataType: TableCellDataTypeName,
  formatString: string,
  validateFactor: boolean,
): NumericFormatParseResult {
  if (dataType === 'General' || dataType === 'Text') {
    return formatString === '' ? { ok: true, spec: emptySpec(null) } : failed('format_not_allowed');
  }
  if (!tableCellDataTypeRendersHere(dataType)) {
    return { ok: true, spec: emptySpec(null) };
  }
  const decimal = dataType === 'Decimal Number';
  const spec: {
    precision: number | null;
    zeroSuppression: TableZeroSuppression;
    decimalSeparator: string | null;
    listSeparator: string | null;
    prefix: string;
    suffix: string;
    conversionFactor: string | null;
  } = {
    precision: null,
    zeroSuppression: 'none',
    decimalSeparator: null,
    listSeparator: null,
    prefix: '',
    suffix: '',
    conversionFactor: null,
  };
  let seenLinear = false;
  let seenPrecision = false;
  let seenZero = false;
  let seenDecimal = false;
  let seenList = false;
  let seenAffix = false;
  let seenConversion = false;
  let index = 0;
  const length = formatString.length;
  const takeDigits = (): string | null => {
    const start = index;
    while (index < length && formatString[index] >= '0' && formatString[index] <= '9') index += 1;
    return index === start ? null : formatString.slice(start, index);
  };
  while (index < length) {
    if (formatString[index] !== '%') return failed('unexpected_literal');
    index += 1;
    const codeStart = index;
    while (index < length && /[A-Za-z]/.test(formatString[index]) && index - codeStart < 3) {
      index += 1;
    }
    const code = formatString.slice(codeStart, index);
    if (code === 'lu') {
      if (seenLinear) return failed('duplicate_format_code');
      const digits = takeDigits();
      if (digits === null) return failed('malformed_format_code');
      if (digits !== '2') return failed('unsupported_format_code');
      seenLinear = true;
    } else if (code === 'pr') {
      if (!decimal) return failed('code_not_allowed_for_type');
      if (seenPrecision) return failed('duplicate_format_code');
      const digits = takeDigits();
      if (digits === null) return failed('malformed_format_code');
      const value = Number(digits);
      if (!Number.isInteger(value) || value < 0 || value > 8) return failed('invalid_precision');
      spec.precision = value;
      seenPrecision = true;
    } else if (code === 'zs') {
      if (!decimal) return failed('code_not_allowed_for_type');
      if (seenZero) return failed('duplicate_format_code');
      const digits = takeDigits();
      if (digits === null) return failed('malformed_format_code');
      const value = Number(digits);
      if (value === 4) spec.zeroSuppression = 'leading';
      else if (value === 8) spec.zeroSuppression = 'trailing';
      else if (value === 12) spec.zeroSuppression = 'both';
      else if (value === 1 || value === 2 || value === 3) return failed('unsupported_format_code');
      else return failed('invalid_zero_suppression');
      seenZero = true;
    } else if (code === 'ds') {
      if (!decimal) return failed('code_not_allowed_for_type');
      if (seenDecimal) return failed('duplicate_format_code');
      const digits = takeDigits();
      if (digits === null) return failed('malformed_format_code');
      const separator = parseAsciiSeparator(digits);
      if (separator === null) return failed('invalid_separator');
      spec.decimalSeparator = separator;
      seenDecimal = true;
    } else if (code === 'th') {
      if (seenList) return failed('duplicate_format_code');
      const digits = takeDigits();
      if (digits === null) return failed('malformed_format_code');
      const separator = parseAsciiSeparator(digits);
      if (separator === null) return failed('invalid_separator');
      spec.listSeparator = separator;
      seenList = true;
    } else if (code === 'ps') {
      if (seenAffix) return failed('duplicate_format_code');
      if (formatString[index] !== '[') return failed('malformed_format_code');
      index += 1;
      const contentStart = index;
      while (index < length && formatString[index] !== ']') index += 1;
      if (index >= length) return failed('malformed_format_code');
      const content = formatString.slice(contentStart, index);
      index += 1;
      const comma = content.indexOf(',');
      if (comma >= 0) {
        spec.prefix = content.slice(0, comma);
        spec.suffix = content.slice(comma + 1);
      } else {
        spec.prefix = content;
      }
      seenAffix = true;
    } else if (code === 'ct') {
      if (!decimal) return failed('code_not_allowed_for_type');
      if (seenConversion) return failed('duplicate_format_code');
      if (index >= length || !(formatString[index] >= '0' && formatString[index] <= '9')) {
        return failed('malformed_format_code');
      }
      const digits = takeDigits();
      if (digits !== '8') return failed('unsupported_format_code');
      if (formatString[index] !== '[') return failed('malformed_format_code');
      index += 1;
      const factorStart = index;
      while (index < length && formatString[index] !== ']') index += 1;
      if (index >= length) return failed('malformed_format_code');
      const factorText = formatString.slice(factorStart, index);
      index += 1;
      const factor = Number(factorText);
      if (validateFactor
        && (factorText.trim() === '' || !Number.isFinite(factor) || factor === 0)) {
        return failed('invalid_conversion_factor');
      }
      spec.conversionFactor = factorText;
      seenConversion = true;
    } else {
      return failed('unknown_format_code');
    }
  }
  if (!seenLinear) return failed('missing_linear_code');
  if (decimal && spec.precision === null) return failed('missing_precision_code');
  return {
    ok: true,
    spec: {
      precision: spec.precision,
      zeroSuppression: spec.zeroSuppression,
      decimalSeparator: spec.decimalSeparator,
      listSeparator: spec.listSeparator,
      prefix: spec.prefix,
      suffix: spec.suffix,
      conversionFactor: spec.conversionFactor,
    },
  };
}

/**
 * The structured editing view of a draft.
 *
 * Identical to [`parseNumericFormat`] except the conversion factor is kept
 * verbatim even while it is transiently invalid (`"0"`, `"0."`, empty), so the
 * form controls stay editable and the strict parse/preview still reports the
 * `invalid_conversion_factor` refusal.
 */
export function tableCellFormatEditableSpec(
  draft: TableCellFormatDraft,
): NumericFormatSpec | null {
  const dataType = parseTableCellDataType(draft.dataType);
  if (!dataType) return null;
  if (dataType !== 'Decimal Number' && dataType !== 'Whole Number') return null;
  const parsed = parseNumericFormatImpl(dataType, draft.formatString, false);
  return parsed.ok ? parsed.spec : null;
}

/** Encode one single-character separator as its printable ASCII code, or `null`. */
function separatorCode(separator: string): string | null {
  if (separator.length !== 1) return null;
  const code = separator.charCodeAt(0);
  return isPrintableAscii(code) ? String(code) : null;
}

/** Build the canonical format string for the parsed structured fields. */
export function buildNumericFormatString(
  dataType: TableCellDataTypeName,
  spec: NumericFormatSpec,
): string {
  let out = '%lu2';
  if (dataType === 'Decimal Number') {
    const precision = spec.precision === null ? 2 : Math.min(8, Math.max(0, spec.precision));
    out += `%pr${precision}`;
    if (spec.zeroSuppression === 'leading') out += '%zs4';
    else if (spec.zeroSuppression === 'trailing') out += '%zs8';
    else if (spec.zeroSuppression === 'both') out += '%zs12';
    if (spec.decimalSeparator !== null) {
      const code = separatorCode(spec.decimalSeparator);
      if (code !== null) out += `%ds${code}`;
    }
  }
  if (spec.listSeparator !== null) {
    const code = separatorCode(spec.listSeparator);
    if (code !== null) out += `%th${code}`;
  }
  if (spec.prefix !== '' || spec.suffix !== '') {
    out += spec.suffix === ''
      ? `%ps[${spec.prefix}]`
      : `%ps[${spec.prefix},${spec.suffix}]`;
  }
  if (dataType === 'Decimal Number' && spec.conversionFactor !== null && spec.conversionFactor !== '') {
    out += `%ct8[${spec.conversionFactor}]`;
  }
  return out;
}
export { emptySpec, failed, isPrintableAscii, parseAsciiSeparator, parseNumericFormatImpl, separatorCode };
