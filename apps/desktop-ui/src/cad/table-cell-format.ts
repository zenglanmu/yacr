// Table Cell Format dialog model (pure data, no React/DOM).
//
// The dialog edits the current table cell's stored data-format triple
// (`cad_status.tableCell.format`: `dataType` / `unitType` / `formatString`)
// through the existing typed `TABLEDIT FORMAT <row> <col> DATATYPE … UNIT …
// FMT …` command. The triple, the data-type/unit compatibility table and the
// rendered numeric subset mirror `cad_domain::TableCellFormat`:
//
// * `General` / `Text` store no format string and render the raw cell text;
// * `Decimal Number` renders `%lu2` + required `%pr0..8` + optional
//   `%zs4/8/12`, `%ds<code>`, `%th<code>`, `%ps[prefix,suffix]`, `%ct8[factor]`;
// * `Whole Number` renders `%lu2` + optional `%th<code>` and `%ps[...]`;
// * `Percentage`, `Currency`, `Date`, `Angle` and `Point` are real stored data
//   types with no rendering rule in this build: the dialog lets the user store
//   them and says so, and the preview reports `unsupported_data_type` instead
//   of inventing formatting rules.
//
// Every field the model does not carry has no editable control: the dialog
// marks a symbol field, a negative-format field and the Point X-Y-Z separators
// as unsupported placeholders. The preview mirrors the display path's fallback
// rule (keep the raw text and report the refusal), so an unsupported format is
// explained, never silently rendered as if it worked.
import { tableCellOf } from './cad-status.ts';
import type {
  CadStatus,
  CadTableCellFormatStatus,
  CadTableCellStatus,
} from './cad-status.ts';
import { DEFAULT_DECIMAL_FORMAT, DEFAULT_WHOLE_FORMAT, TABLE_CELL_DATA_TYPES, TABLE_CELL_DATA_TYPE_LABEL_KEYS, TABLE_CELL_PRECISIONS, TABLE_CELL_UNIT_LABEL_KEYS, TABLE_CELL_UNIT_TYPES, TABLE_ZERO_SUPPRESSIONS, TABLE_ZERO_SUPPRESSION_LABEL_KEYS, allowedUnitsForDataType, buildNumericFormatString, emptySpec, failed, isPrintableAscii, parseAsciiSeparator, parseNumericFormat, parseNumericFormatImpl, parseTableCellDataType, parseTableUnitType, separatorCode, tableCellDataTypeAllowsUnit, tableCellDataTypeRendersHere, tableCellFormatDraft, tableCellFormatEditableSpec, tableCellFormatState, tableFormatReasonKey } from "./types-type.ts";
import type { NumericFormatParseResult, NumericFormatSpec, TableCellDataTypeName, TableCellFormatDraft, TableCellUnitTypeName, TableFormatReason, TableZeroSuppression } from "./types-type.ts";

interface StructuredBase {
  readonly dataType: TableCellDataTypeName;
  readonly spec: NumericFormatSpec;
}

function structuredBase(draft: TableCellFormatDraft): StructuredBase | null {
  const dataType = parseTableCellDataType(draft.dataType);
  if (!dataType) return null;
  if (dataType !== 'Decimal Number' && dataType !== 'Whole Number') return null;
  const parsed = parseNumericFormatImpl(dataType, draft.formatString, false);
  if (!parsed.ok) return null;
  return { dataType, spec: parsed.spec };
}

function editStructured(
  draft: TableCellFormatDraft,
  edit: (base: StructuredBase) => NumericFormatSpec,
): TableCellFormatDraft {
  const base = structuredBase(draft);
  if (!base) return draft;
  return {
    ...draft,
    formatString: buildNumericFormatString(base.dataType, edit(base)),
  };
}

/** Change the data type, keeping a compatible unit and a fitting default format. */
export function tableCellFormatSetDataType(
  draft: TableCellFormatDraft,
  dataType: TableCellDataTypeName,
): TableCellFormatDraft {
  const previousUnit = parseTableUnitType(draft.unitType);
  const unitType = previousUnit !== null && tableCellDataTypeAllowsUnit(dataType, previousUnit)
    ? previousUnit
    : 'Unitless';
  let formatString = draft.formatString;
  if (dataType === 'General' || dataType === 'Text') {
    formatString = '';
  } else if (dataType === 'Decimal Number') {
    if (!parseNumericFormat(dataType, formatString).ok) formatString = DEFAULT_DECIMAL_FORMAT;
  } else if (dataType === 'Whole Number') {
    if (!parseNumericFormat(dataType, formatString).ok) formatString = DEFAULT_WHOLE_FORMAT;
  }
  return { dataType, unitType, formatString };
}

/** Change the unit; an incompatible pair is refused (the draft stays as it was). */
export function tableCellFormatSetUnit(
  draft: TableCellFormatDraft,
  unitType: TableCellUnitTypeName,
): TableCellFormatDraft {
  const dataType = parseTableCellDataType(draft.dataType);
  if (!dataType || !tableCellDataTypeAllowsUnit(dataType, unitType)) return draft;
  return { ...draft, unitType };
}

/** Replace the raw format string (FMT) verbatim. */
export function tableCellFormatSetFormatString(
  draft: TableCellFormatDraft,
  formatString: string,
): TableCellFormatDraft {
  return { ...draft, formatString };
}

/** Reset the format string to the canonical supported default for the data type. */
export function tableCellFormatResetFormat(draft: TableCellFormatDraft): TableCellFormatDraft {
  const dataType = parseTableCellDataType(draft.dataType);
  if (dataType === 'Decimal Number') return { ...draft, formatString: DEFAULT_DECIMAL_FORMAT };
  if (dataType === 'Whole Number') return { ...draft, formatString: DEFAULT_WHOLE_FORMAT };
  return { ...draft, formatString: '' };
}

/** Set Decimal precision (`%pr0`..`%pr8`); anything else leaves the draft unchanged. */
export function tableCellFormatSetPrecision(
  draft: TableCellFormatDraft,
  precision: string | number,
): TableCellFormatDraft {
  const text = String(precision).trim();
  if (!/^[0-8]$/.test(text)) return draft;
  const value = Number(text);
  return editStructured(draft, base => {
    if (base.dataType !== 'Decimal Number') return base.spec;
    return { ...base.spec, precision: value };
  });
}

/** Set zero suppression for Decimal Number. */
export function tableCellFormatSetZeroSuppression(
  draft: TableCellFormatDraft,
  choice: TableZeroSuppression,
): TableCellFormatDraft {
  if (!(TABLE_ZERO_SUPPRESSIONS as readonly string[]).includes(choice)) return draft;
  return editStructured(draft, base => {
    if (base.dataType !== 'Decimal Number') return base.spec;
    return { ...base.spec, zeroSuppression: choice };
  });
}

function editSeparator(
  draft: TableCellFormatDraft,
  field: 'decimalSeparator' | 'listSeparator',
  char: string,
): TableCellFormatDraft {
  if (char !== '' && separatorCode(char) === null) return draft;
  return editStructured(draft, base => {
    if (field === 'decimalSeparator' && base.dataType !== 'Decimal Number') return base.spec;
    const value = char === '' ? null : char;
    return field === 'decimalSeparator'
      ? { ...base.spec, decimalSeparator: value }
      : { ...base.spec, listSeparator: value };
  });
}

/** Set the decimal separator character (`''` clears `%ds`). */
export function tableCellFormatSetDecimalSeparator(
  draft: TableCellFormatDraft,
  char: string,
): TableCellFormatDraft {
  return editSeparator(draft, 'decimalSeparator', char);
}

/** Set the list (thousands) separator character (`''` clears `%th`). */
export function tableCellFormatSetListSeparator(
  draft: TableCellFormatDraft,
  char: string,
): TableCellFormatDraft {
  return editSeparator(draft, 'listSeparator', char);
}

function editAffix(draft: TableCellFormatDraft, field: 'prefix' | 'suffix', value: string): TableCellFormatDraft {
  // `%ps[prefix,suffix]` has no escape syntax: `]` ends the code and a comma in
  // the prefix would be read as the separator, so those inputs are refused.
  if (value.includes(']') || /[\u0000-\u001f\u007f]/.test(value)) return draft;
  if (field === 'prefix' && value.includes(',')) return draft;
  return editStructured(draft, base => {
    if (base.dataType !== 'Decimal Number' && base.dataType !== 'Whole Number') return base.spec;
    return field === 'prefix'
      ? { ...base.spec, prefix: value }
      : { ...base.spec, suffix: value };
  });
}

/** Set the prefix (`%ps[prefix,…]`). */
export function tableCellFormatSetPrefix(draft: TableCellFormatDraft, prefix: string): TableCellFormatDraft {
  return editAffix(draft, 'prefix', prefix);
}

/** Set the suffix (`%ps[…,suffix]`). */
export function tableCellFormatSetSuffix(draft: TableCellFormatDraft, suffix: string): TableCellFormatDraft {
  return editAffix(draft, 'suffix', suffix);
}

/** Set the Decimal Number conversion factor (`%ct8[factor]`, `''` clears it). */
export function tableCellFormatSetConversionFactor(
  draft: TableCellFormatDraft,
  factor: string,
): TableCellFormatDraft {
  if (factor.includes(']') || /[\u0000-\u001f\u007f]/.test(factor)) return draft;
  return editStructured(draft, base => {
    if (base.dataType !== 'Decimal Number') return base.spec;
    const text = factor.trim();
    return { ...base.spec, conversionFactor: text === '' ? null : text };
  });
}

/** Which controls are editable for the current draft, and why the rest are not. */
export interface TableCellFormatFieldState {
  readonly dataType: boolean;
  readonly unit: boolean;
  readonly formatString: boolean;
  readonly precision: boolean;
  readonly zeroSuppression: boolean;
  readonly decimalSeparator: boolean;
  readonly listSeparator: boolean;
  readonly prefix: boolean;
  readonly suffix: boolean;
  readonly conversionFactor: boolean;
  /** No symbol field exists in the model; always `false` (pending placeholder). */
  readonly symbol: boolean;
  /** No negative-format field exists in the model; always `false`. */
  readonly negative: boolean;
  /** No Point X-Y-Z separator model exists; always `false`. */
  readonly xyz: boolean;
  /** Recognised data type that is stored verbatim but not rendered here. */
  readonly storedOnly: boolean;
  /** Parse refusal of the current format string, or `null` when it is in the subset. */
  readonly parseErrorKey: string | null;
}

/** The control-enable matrix for one draft (mirrors the model's real capabilities). */
export function tableCellFormatFieldState(draft: TableCellFormatDraft): TableCellFormatFieldState {
  const dataType = parseTableCellDataType(draft.dataType);
  if (dataType === null) {
    return {
      dataType: true,
      unit: true,
      formatString: false,
      precision: false,
      zeroSuppression: false,
      decimalSeparator: false,
      listSeparator: false,
      prefix: false,
      suffix: false,
      conversionFactor: false,
      symbol: false,
      negative: false,
      xyz: false,
      storedOnly: false,
      parseErrorKey: tableFormatReasonKey('unknown_data_type'),
    };
  }
  const rendersHere = tableCellDataTypeRendersHere(dataType);
  const storedOnly = !rendersHere;
  const numeric = dataType === 'Decimal Number' || dataType === 'Whole Number';
  let parseErrorKey: string | null = null;
  if (rendersHere) {
    const parsed = parseNumericFormat(dataType, draft.formatString);
    if (!parsed.ok) parseErrorKey = tableFormatReasonKey(parsed.reason);
  }
  const structured = numeric
    && parseNumericFormatImpl(dataType, draft.formatString, false).ok;
  const decimal = structured && dataType === 'Decimal Number';
  return {
    dataType: true,
    unit: true,
    formatString: numeric || storedOnly,
    precision: decimal,
    zeroSuppression: decimal,
    decimalSeparator: decimal,
    listSeparator: structured,
    prefix: structured,
    suffix: structured,
    conversionFactor: decimal,
    symbol: false,
    negative: false,
    xyz: false,
    storedOnly,
    parseErrorKey,
  };
}

/** The draft-level validation error (command safety + model compatibility). */
export function tableCellFormatDraftErrorKey(draft: TableCellFormatDraft): string | null {
  const dataType = parseTableCellDataType(draft.dataType);
  if (dataType === null) return 'table_cell_format.error.unknown_data_type';
  const unitType = parseTableUnitType(draft.unitType);
  if (unitType === null) return 'table_cell_format.error.unknown_unit_type';
  if (!tableCellDataTypeAllowsUnit(dataType, unitType)) return 'table_cell_format.error.unit_mismatch';
  // `FMT` takes the rest of the line verbatim; a control character or leading/
  // trailing whitespace could not round-trip through the command line.
  if (/[\u0000-\u001f\u007f]/.test(draft.formatString)) return 'table_cell_format.error.format_invalid';
  if (draft.formatString !== draft.formatString.trim()) return 'table_cell_format.error.format_invalid';
  if (tableCellDataTypeRendersHere(dataType)) {
    const parsed = parseNumericFormat(dataType, draft.formatString);
    if (!parsed.ok) return tableFormatReasonKey(parsed.reason);
  }
  return null;
}

/** One preview outcome: rendered text, or the raw fallback plus its reason. */
export interface TableCellFormatPreview {
  /** The rendered text, or the raw sample when the format refused it. */
  readonly text: string;
  /** Catalog key of the refusal, or `null` when the format rendered. */
  readonly errorKey: string | null;
}

function previewFallback(raw: string, reason: TableFormatReason): TableCellFormatPreview {
  return { text: raw, errorKey: tableFormatReasonKey(reason) };
}

function groupDigits(digits: string, separator: string | null): string {
  if (separator === null || digits.length <= 3) return digits;
  let out = '';
  const head = digits.length % 3;
  if (head !== 0) out += digits.slice(0, head);
  let index = head;
  while (index < digits.length) {
    if (out !== '') out += separator;
    out += digits.slice(index, index + 3);
    index += 3;
  }
  return out;
}

function renderDecimal(
  spec: NumericFormatSpec,
  value: number,
): { readonly ok: true; readonly text: string } | { readonly ok: false; readonly reason: TableFormatReason } {
  let numeric = value;
  if (spec.conversionFactor !== null && spec.conversionFactor !== '') {
    const factor = Number(spec.conversionFactor);
    if (!Number.isFinite(factor) || factor === 0) return { ok: false, reason: 'invalid_conversion_factor' };
    numeric *= factor;
    if (!Number.isFinite(numeric)) return { ok: false, reason: 'non_finite_value' };
  }
  if (!Number.isFinite(numeric)) return { ok: false, reason: 'non_finite_value' };
  if (Object.is(numeric, -0)) numeric = 0;
  const precision = spec.precision ?? 0;
  const fixed = numeric.toFixed(precision);
  if (/[eE]/.test(fixed)) return { ok: false, reason: 'non_finite_value' };
  const negative = fixed.startsWith('-');
  const body = negative ? fixed.slice(1) : fixed;
  const dot = body.indexOf('.');
  const integerPart = dot >= 0 ? body.slice(0, dot) : body;
  let fraction = dot >= 0 ? body.slice(dot + 1) : '';
  if (spec.zeroSuppression === 'trailing' || spec.zeroSuppression === 'both') {
    while (fraction.endsWith('0')) fraction = fraction.slice(0, -1);
  }
  const suppressIntegerZero = (spec.zeroSuppression === 'leading' || spec.zeroSuppression === 'both')
    && integerPart === '0' && fraction.length > 0;
  const integer = suppressIntegerZero ? '' : groupDigits(integerPart, spec.listSeparator);
  let out = negative ? '-' : '';
  out += integer;
  if (fraction.length > 0) out += (spec.decimalSeparator ?? '.') + fraction;
  return { ok: true, text: spec.prefix + out + spec.suffix };
}

const NUMERIC_SAMPLE = /^[+-]?(?:\d+(?:\.\d*)?|\.\d+)(?:[eE][+-]?\d+)?$/;
const INTEGER_SAMPLE = /^[+-]?\d+$/;
const INT64_MIN = -(2n ** 63n);
const INT64_MAX = 2n ** 63n - 1n;

function renderWholeInteger(spec: NumericFormatSpec, negative: boolean, digits: string): string {
  const grouped = groupDigits(digits, spec.listSeparator);
  return `${spec.prefix}${negative ? '-' : ''}${grouped}${spec.suffix}`;
}

/**
 * Preview a draft against a sample raw cell value.
 *
 * The value-kind choice mirrors `render_cell_display_text` in
 * `cad_domain::TableEntity::cell_format_display`: Decimal Number parses a
 * finite number, Whole Number parses an integer (or an integral number), and
 * every other type passes the raw text to `TableCellFormat::render`. A refused
 * format keeps the raw text and reports its stable reason, exactly like the
 * derived display fallback.
 */
export function tableCellFormatPreview(
  draft: TableCellFormatDraft,
  sample: string,
): TableCellFormatPreview {
  const dataType = parseTableCellDataType(draft.dataType);
  if (dataType === null) return previewFallback(sample, 'unknown_data_type');
  const unitType = parseTableUnitType(draft.unitType);
  if (unitType === null) return previewFallback(sample, 'unknown_unit_type');
  if (!tableCellDataTypeAllowsUnit(dataType, unitType)) return previewFallback(sample, 'type_unit_mismatch');
  if (dataType === 'General' || dataType === 'Text') {
    if (draft.formatString !== '') return previewFallback(sample, 'format_not_allowed');
    return { text: sample, errorKey: null };
  }
  if (!tableCellDataTypeRendersHere(dataType)) {
    if (sample === '') return { text: '', errorKey: null };
    return previewFallback(sample, 'unsupported_data_type');
  }
  const parsed = parseNumericFormat(dataType, draft.formatString);
  if (!parsed.ok) return previewFallback(sample, parsed.reason);
  const spec = parsed.spec;
  if (sample === '') return { text: '', errorKey: null };
  if (dataType === 'Decimal Number') {
    const trimmed = sample.trim();
    if (!NUMERIC_SAMPLE.test(trimmed)) return previewFallback(sample, 'value_not_renderable');
    const value = Number(trimmed);
    if (!Number.isFinite(value)) return previewFallback(sample, 'non_finite_value');
    const rendered = renderDecimal(spec, value);
    if (!rendered.ok) return previewFallback(sample, rendered.reason);
    return { text: rendered.text, errorKey: null };
  }
  // Whole Number
  const trimmed = sample.trim();
  if (INTEGER_SAMPLE.test(trimmed)) {
    const integer = BigInt(trimmed);
    if (integer < INT64_MIN || integer > INT64_MAX) {
      return previewFallback(sample, 'value_not_renderable');
    }
    const negative = integer < 0n;
    const digits = (negative ? -integer : integer).toString();
    return { text: renderWholeInteger(spec, negative, digits), errorKey: null };
  }
  if (!NUMERIC_SAMPLE.test(trimmed)) return previewFallback(sample, 'value_not_renderable');
  const number = Number(trimmed);
  if (!Number.isFinite(number)) return previewFallback(sample, 'non_finite_value');
  if (!Number.isInteger(number)) return previewFallback(sample, 'value_not_renderable');
  if (!Number.isSafeInteger(number)) return previewFallback(sample, 'value_not_renderable');
  const negative = number < 0;
  const digits = Math.abs(number).toString();
  return { text: renderWholeInteger(spec, negative, digits), errorKey: null };
}

/** The lock class of the cell's `state` byte for format edits. */
export type TableCellFormatLockState = 'editable' | 'locked' | 'read_only';

/** The format-lock bit (`TableCellState::FORMAT_LOCKED`, 0x10). */
export const TABLE_CELL_FORMAT_LOCKED_BIT = 0x10;
/** The format read-only bit (`TableCellState::FORMAT_READ_ONLY`, 0x20). */
export const TABLE_CELL_FORMAT_READ_ONLY_BIT = 0x20;

/** Mirror `TableCellState::blocks_format_edit`: content locks do not block format edits. */
export function tableCellFormatLockState(state: number | null | undefined): TableCellFormatLockState {
  if (typeof state !== 'number') return 'editable';
  if ((state & TABLE_CELL_FORMAT_LOCKED_BIT) !== 0) return 'locked';
  if ((state & TABLE_CELL_FORMAT_READ_ONLY_BIT) !== 0) return 'read_only';
  return 'editable';
}

/** The catalog refusal key for a blocked format edit, or `null` when editable. */
export function tableCellFormatLockedReasonKey(state: number | null | undefined): string | null {
  const lock = tableCellFormatLockState(state);
  if (lock === 'locked') return 'table_cell_format.error.format_locked';
  if (lock === 'read_only') return 'table_cell_format.error.format_read_only';
  return null;
}

/** One dialog plan: the real command to send (or why there is none). */
export interface TableCellFormatPlan {
  readonly command: string | null;
  readonly changed: boolean;
  readonly errorKey: string | null;
}

function positiveCellCoordinate(value: number): boolean {
  return typeof value === 'number' && Number.isInteger(value) && value > 0;
}

/**
 * Assemble the real `TABLEDIT FORMAT <row> <col> DATATYPE … UNIT … FMT …` line.
 *
 * Only an actually changed triple produces a command. The canonical data-type
 * and unit names are sent (so `Decimal Number` keeps its two-token spelling),
 * `FMT` is last because it consumes the rest of the line, and an empty format
 * string is the trailing bare `FMT` token the host parser reads as `""`. A
 * locked or read-only format refuses the write with the same reason the host
 * names (`tabledit.format_locked`), and a malformed draft is refused before any
 * line is assembled.
 */
export function tableCellFormatPlan(
  format: CadTableCellFormatStatus,
  draft: TableCellFormatDraft,
  address: { readonly row: number; readonly col: number },
  state?: number | null,
): TableCellFormatPlan {
  if (!positiveCellCoordinate(address.row) || !positiveCellCoordinate(address.col)) {
    return { command: null, changed: false, errorKey: 'table_cell_format.error.no_cell' };
  }
  const draftError = tableCellFormatDraftErrorKey(draft);
  if (draftError !== null) return { command: null, changed: false, errorKey: draftError };
  const baselineDataType = parseTableCellDataType(format.dataType) ?? format.dataType;
  const baselineUnitType = parseTableUnitType(format.unitType) ?? format.unitType;
  const currentDataType = parseTableCellDataType(draft.dataType) ?? draft.dataType;
  const currentUnitType = parseTableUnitType(draft.unitType) ?? draft.unitType;
  const changed = currentDataType !== baselineDataType
    || currentUnitType !== baselineUnitType
    || draft.formatString !== format.formatString;
  if (!changed) return { command: null, changed: false, errorKey: null };
  const lockKey = tableCellFormatLockedReasonKey(state);
  if (lockKey !== null) return { command: null, changed: true, errorKey: lockKey };
  const head = `TABLEDIT FORMAT ${address.row} ${address.col} `
    + `DATATYPE ${currentDataType} UNIT ${currentUnitType} FMT`;
  const command = draft.formatString === '' ? head : `${head} ${draft.formatString}`;
  return { command, changed: true, errorKey: null };
}
export { DEFAULT_DECIMAL_FORMAT, DEFAULT_WHOLE_FORMAT, TABLE_CELL_DATA_TYPES, TABLE_CELL_DATA_TYPE_LABEL_KEYS, TABLE_CELL_PRECISIONS, TABLE_CELL_UNIT_LABEL_KEYS, TABLE_CELL_UNIT_TYPES, TABLE_ZERO_SUPPRESSIONS, TABLE_ZERO_SUPPRESSION_LABEL_KEYS, allowedUnitsForDataType, buildNumericFormatString, parseNumericFormat, parseTableCellDataType, parseTableUnitType, tableCellDataTypeAllowsUnit, tableCellDataTypeRendersHere, tableCellFormatDraft, tableCellFormatEditableSpec, tableCellFormatState, tableFormatReasonKey } from "./types-type.ts";
export type { NumericFormatParseResult, NumericFormatSpec, TableCellDataTypeName, TableCellFormatDraft, TableCellUnitTypeName, TableFormatReason, TableZeroSuppression } from "./types-type.ts";
