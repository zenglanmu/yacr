// Table Cell Format dialog contract.
//
// The host is the authority: the dialog reads the real
// `cad_status.tableCell.format` triple, mirrors the implemented
// `TableCellFormat::render` subset for its preview, and assembles the existing
// `TABLEDIT FORMAT <row> <col> DATATYPE … UNIT … FMT …` line for OK/Apply.
// Unsupported data types stay storable and say why they do not render; fields
// with no model (symbol, negative format, Point X-Y-Z) stay disabled; a locked
// or read-only format disables the write. This suite pins the pure model, the
// strict status parse, the chrome-surface wiring and the bilingual copy.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import { parseCadStatus } from '../src/cad/cad-status.ts';
import {
  DEFAULT_DECIMAL_FORMAT,
  DEFAULT_WHOLE_FORMAT,
  TABLE_CELL_DATA_TYPES,
  TABLE_CELL_DATA_TYPE_LABEL_KEYS,
  TABLE_CELL_PRECISIONS,
  TABLE_CELL_UNIT_LABEL_KEYS,
  TABLE_CELL_UNIT_TYPES,
  TABLE_ZERO_SUPPRESSIONS,
  TABLE_ZERO_SUPPRESSION_LABEL_KEYS,
  allowedUnitsForDataType,
  buildNumericFormatString,
  parseNumericFormat,
  parseTableCellDataType,
  parseTableUnitType,
  tableCellDataTypeAllowsUnit,
  tableCellDataTypeRendersHere,
  tableCellFormatDraft,
  tableCellFormatDraftErrorKey,
  tableCellFormatEditableSpec,
  tableCellFormatFieldState,
  tableCellFormatLockState,
  tableCellFormatLockedReasonKey,
  tableCellFormatPlan,
  tableCellFormatPreview,
  tableCellFormatResetFormat,
  tableCellFormatSetConversionFactor,
  tableCellFormatSetDataType,
  tableCellFormatSetDecimalSeparator,
  tableCellFormatSetFormatString,
  tableCellFormatSetListSeparator,
  tableCellFormatSetPrefix,
  tableCellFormatSetPrecision,
  tableCellFormatSetSuffix,
  tableCellFormatSetUnit,
  tableCellFormatSetZeroSuppression,
  tableCellFormatState,
  tableFormatReasonKey,
} from '../src/cad/table-cell-format.ts';
import type { TableCellFormatDraft } from '../src/cad/table-cell-format.ts';
import { ARGUMENT_COMMANDS } from '../src/commands/gating.ts';
import {
  chromeSurfaceSnapshot,
  closeTableCellFormatDialog,
  openTableCellFormatDialog,
  openTableStyleDialog,
  resetChromeSurfaces,
} from '../src/chrome/surfaces.ts';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');
const PRODUCT = /autocad|2024/i;
const CJK = /[\u3400-\u9fff\uf900-\ufaff]/;

const baseStatus = {
  documentLabel: 'plan.dwg', entityCount: 1, loading: false, importProgress: null,
  error: null, canOpen: true, canNew: true, gridEnabled: true, snapGridEnabled: false,
  snapSpacing: 10, orthoEnabled: false, iblEnabled: false, canSave: true, canPlot: true, canFit: true,
  backend: null, adapter: null, camera: null, importCount: 0, frameCount: 0,
  cursorWorld: null,
  selection: { count: 0, empty: true, rows: [], mixedKeys: [] },
};

const ADDRESS = { row: 4, col: 2 };

function draftOf(dataType: string, unitType: string, formatString = ''): TableCellFormatDraft {
  return { dataType, unitType, formatString };
}

test('format state is seeded from the real tableCell.format block and old hosts stay unavailable', () => {
  const format = {
    dataType: 'Decimal Number', unitType: 'Distance', formatString: '%lu2%pr2%th44',
  };
  const status = parseCadStatus({
    ...baseStatus,
    tableCell: { entityId: '7', row: 2, col: 1, rows: 3, cols: 2, format },
  });
  const state = tableCellFormatState(status);
  assert.equal(state?.cell.row, 2);
  assert.equal(state?.cell.col, 1);
  assert.deepEqual(state?.format, format);
  // An old host reports an address without the format block: there is no
  // format state to seed from and the dialog entry stays disabled.
  const old = parseCadStatus({
    ...baseStatus,
    tableCell: { entityId: '7', row: 2, col: 1, rows: 3, cols: 2 },
  });
  assert.equal(tableCellFormatState(old), null);
  assert.equal(tableCellFormatState(null), null);
  assert.equal(tableCellFormatState({}), null);
});

test('the nine data types and unit compatibility mirror the domain model', () => {
  assert.deepEqual([...TABLE_CELL_DATA_TYPES], [
    'General', 'Text', 'Percentage', 'Currency', 'Date',
    'Angle', 'Decimal Number', 'Point', 'Whole Number',
  ]);
  assert.equal(TABLE_CELL_UNIT_TYPES.length, 7);
  const expectedUnits: Readonly<Record<string, readonly string[]>> = {
    General: ['Unitless'],
    Text: ['Unitless'],
    Percentage: ['Unitless', 'Percentage'],
    Currency: ['Unitless', 'Currency'],
    Date: ['Unitless'],
    Angle: ['Unitless', 'Angle'],
    'Decimal Number': ['Unitless', 'Distance', 'Area', 'Volume'],
    Point: ['Unitless'],
    'Whole Number': ['Unitless', 'Distance', 'Area', 'Volume'],
  };
  for (const dataType of TABLE_CELL_DATA_TYPES) {
    assert.deepEqual([...allowedUnitsForDataType(dataType)], expectedUnits[dataType], dataType);
  }
  assert.equal(tableCellDataTypeRendersHere('General'), true);
  assert.equal(tableCellDataTypeRendersHere('Text'), true);
  assert.equal(tableCellDataTypeRendersHere('Decimal Number'), true);
  assert.equal(tableCellDataTypeRendersHere('Whole Number'), true);
  for (const storedOnly of ['Percentage', 'Currency', 'Date', 'Angle', 'Point'] as const) {
    assert.equal(tableCellDataTypeRendersHere(storedOnly), false, storedOnly);
  }
  assert.equal(parseTableCellDataType('decimalnumber'), 'Decimal Number');
  assert.equal(parseTableCellDataType('Decimal Number'), 'Decimal Number');
  assert.equal(parseTableCellDataType(' whole '), 'Whole Number');
  assert.equal(parseTableCellDataType('Custom'), null);
  assert.equal(parseTableUnitType(''), 'Unitless');
  assert.equal(parseTableUnitType('No Units'), 'Unitless');
  assert.equal(parseTableUnitType('Distance'), 'Distance');
  assert.equal(parseTableUnitType('Furlong'), null);
  assert.equal(tableCellDataTypeAllowsUnit('General', 'Distance'), false);
  assert.equal(tableCellDataTypeAllowsUnit('Decimal Number', 'Distance'), true);
  // The draft keeps an unrecognised stored token instead of guessing a type.
  assert.deepEqual(
    tableCellFormatDraft({ dataType: 'decimalnumber', unitType: 'No Units', formatString: '%lu2%pr2' }),
    { dataType: 'Decimal Number', unitType: 'Unitless', formatString: '%lu2%pr2' },
  );
  assert.deepEqual(
    tableCellFormatDraft({ dataType: 'Custom', unitType: 'Furlong', formatString: 'raw' }),
    { dataType: 'Custom', unitType: 'Furlong', formatString: 'raw' },
  );
});

test('field enablement follows the official dependency rules per data type', () => {
  const general = tableCellFormatFieldState(draftOf('General', 'Unitless'));
  assert.equal(general.dataType, true);
  assert.equal(general.unit, true);
  assert.equal(general.formatString, false);
  for (const field of ['precision', 'zeroSuppression', 'decimalSeparator', 'listSeparator',
    'prefix', 'suffix', 'conversionFactor', 'symbol', 'negative', 'xyz'] as const) {
    assert.equal(general[field], false, `General ${field}`);
  }
  assert.equal(general.storedOnly, false);
  assert.equal(general.parseErrorKey, null);

  const decimal = tableCellFormatFieldState(draftOf('Decimal Number', 'Unitless', DEFAULT_DECIMAL_FORMAT));
  assert.equal(decimal.formatString, true);
  for (const field of ['precision', 'zeroSuppression', 'decimalSeparator', 'listSeparator',
    'prefix', 'suffix', 'conversionFactor'] as const) {
    assert.equal(decimal[field], true, `Decimal ${field}`);
  }
  // The model has no symbol / negative-format / Point X-Y-Z fields.
  assert.equal(decimal.symbol, false);
  assert.equal(decimal.negative, false);
  assert.equal(decimal.xyz, false);
  assert.equal(decimal.parseErrorKey, null);

  const whole = tableCellFormatFieldState(draftOf('Whole Number', 'Unitless', DEFAULT_WHOLE_FORMAT));
  assert.equal(whole.formatString, true);
  assert.equal(whole.precision, false);
  assert.equal(whole.zeroSuppression, false);
  assert.equal(whole.decimalSeparator, false);
  assert.equal(whole.conversionFactor, false);
  assert.equal(whole.listSeparator, true);
  assert.equal(whole.prefix, true);
  assert.equal(whole.suffix, true);

  for (const storedOnly of ['Percentage', 'Currency', 'Date', 'Angle', 'Point'] as const) {
    const unit = storedOnly === 'Date' || storedOnly === 'Point' ? 'Unitless' : storedOnly;
    const state = tableCellFormatFieldState(draftOf(storedOnly, unit, ''));
    assert.equal(state.storedOnly, true, storedOnly);
    assert.equal(state.formatString, true, `${storedOnly} keeps the raw stored string editable`);
    for (const field of ['precision', 'zeroSuppression', 'decimalSeparator', 'listSeparator',
      'prefix', 'suffix', 'conversionFactor'] as const) {
      assert.equal(state[field], false, `${storedOnly} ${field}`);
    }
    assert.equal(state.parseErrorKey, null, storedOnly);
  }

  const invalidDecimal = tableCellFormatFieldState(draftOf('Decimal Number', 'Unitless', '%lu1%pr2'));
  assert.equal(invalidDecimal.formatString, true, 'the raw string stays editable to fix it');
  assert.equal(invalidDecimal.precision, false, 'structured controls disable on a parse refusal');
  assert.equal(invalidDecimal.parseErrorKey, tableFormatReasonKey('unsupported_format_code'));

  const invalidGeneral = tableCellFormatFieldState(draftOf('General', 'Unitless', '%lu2'));
  assert.equal(invalidGeneral.formatString, false);
  assert.equal(invalidGeneral.parseErrorKey, tableFormatReasonKey('format_not_allowed'));

  const unknown = tableCellFormatFieldState(draftOf('Custom', 'Unitless', ''));
  assert.equal(unknown.formatString, false);
  assert.equal(unknown.parseErrorKey, tableFormatReasonKey('unknown_data_type'));

  // A transiently invalid conversion factor keeps the structured controls
  // editable (so the user can finish typing "0.01"), while the strict parse
  // and preview still report the refusal.
  const invalidFactor = draftOf('Decimal Number', 'Unitless', '%lu2%pr2%ct8[0]');
  const factorFields = tableCellFormatFieldState(invalidFactor);
  assert.equal(factorFields.precision, true);
  assert.equal(factorFields.conversionFactor, true);
  assert.equal(factorFields.parseErrorKey, tableFormatReasonKey('invalid_conversion_factor'));
  assert.equal(tableCellFormatEditableSpec(invalidFactor)?.conversionFactor, '0');
  assert.equal(
    tableCellFormatSetConversionFactor(invalidFactor, '0.01').formatString,
    '%lu2%pr2%ct8[0.01]',
  );
  const strict = parseNumericFormat('Decimal Number', '%lu2%pr2%ct8[0]');
  assert.equal(strict.ok, false);
  if (!strict.ok) assert.equal(strict.reason, 'invalid_conversion_factor');
  assert.deepEqual(tableCellFormatPreview(invalidFactor, '1'), {
    text: '1', errorKey: tableFormatReasonKey('invalid_conversion_factor'),
  });
});

test('structured setters rebuild the real format-string subset', () => {
  let draft = tableCellFormatDraft({ dataType: 'General', unitType: 'Unitless', formatString: '' });
  draft = tableCellFormatSetDataType(draft, 'Decimal Number');
  assert.deepEqual(draft, {
    dataType: 'Decimal Number', unitType: 'Unitless', formatString: '%lu2%pr2',
  });
  draft = tableCellFormatSetPrecision(draft, '3');
  assert.equal(draft.formatString, '%lu2%pr3');
  draft = tableCellFormatSetZeroSuppression(draft, 'both');
  assert.equal(draft.formatString, '%lu2%pr3%zs12');
  draft = tableCellFormatSetDecimalSeparator(draft, ',');
  assert.equal(draft.formatString, '%lu2%pr3%zs12%ds44');
  draft = tableCellFormatSetListSeparator(draft, '.');
  assert.equal(draft.formatString, '%lu2%pr3%zs12%ds44%th46');
  draft = tableCellFormatSetPrefix(draft, '$');
  assert.equal(draft.formatString, '%lu2%pr3%zs12%ds44%th46%ps[$]');
  draft = tableCellFormatSetSuffix(draft, ' USD');
  assert.equal(draft.formatString, '%lu2%pr3%zs12%ds44%th46%ps[$, USD]');
  draft = tableCellFormatSetConversionFactor(draft, '0.01');
  assert.equal(draft.formatString, '%lu2%pr3%zs12%ds44%th46%ps[$, USD]%ct8[0.01]');
  const parsed = parseNumericFormat('Decimal Number', draft.formatString);
  assert.equal(parsed.ok, true);
  if (parsed.ok) {
    assert.equal(parsed.spec.precision, 3);
    assert.equal(parsed.spec.zeroSuppression, 'both');
    assert.equal(parsed.spec.decimalSeparator, ',');
    assert.equal(parsed.spec.listSeparator, '.');
    assert.equal(parsed.spec.prefix, '$');
    assert.equal(parsed.spec.suffix, ' USD');
    assert.equal(parsed.spec.conversionFactor, '0.01');
  }
  // Clearing an optional field removes its code again.
  draft = tableCellFormatSetConversionFactor(draft, '');
  assert.equal(draft.formatString, '%lu2%pr3%zs12%ds44%th46%ps[$, USD]');
  draft = tableCellFormatSetDecimalSeparator(draft, '');
  draft = tableCellFormatSetListSeparator(draft, '');
  draft = tableCellFormatSetPrefix(draft, '');
  draft = tableCellFormatSetSuffix(draft, '');
  assert.equal(draft.formatString, '%lu2%pr3%zs12');
  assert.equal(
    tableCellFormatSetFormatString(draft, '%lu2%pr1').formatString,
    '%lu2%pr1',
    'the raw FMT string stays directly editable',
  );

  // Invalid inputs are refused locally without corrupting the draft.
  assert.equal(tableCellFormatSetPrecision(draft, '9').formatString, draft.formatString);
  assert.equal(tableCellFormatSetPrecision(draft, '-1').formatString, draft.formatString);
  assert.equal(tableCellFormatSetPrecision(draft, '2.5').formatString, draft.formatString);
  assert.equal(tableCellFormatSetDecimalSeparator(draft, '€').formatString, draft.formatString);
  assert.equal(tableCellFormatSetListSeparator(draft, ',,,').formatString, draft.formatString);
  assert.equal(tableCellFormatSetPrefix(draft, 'a,b').formatString, draft.formatString);
  assert.equal(tableCellFormatSetPrefix(draft, 'a]b').formatString, draft.formatString);
  assert.equal(tableCellFormatSetConversionFactor(draft, '1]2').formatString, draft.formatString);

  // Whole Number accepts only %lu2 + %th + %ps.
  let whole = tableCellFormatDraft({ dataType: 'Whole Number', unitType: 'Unitless', formatString: '%lu2' });
  whole = tableCellFormatSetListSeparator(whole, ',');
  assert.equal(whole.formatString, '%lu2%th44');
  whole = tableCellFormatSetPrefix(whole, '#');
  whole = tableCellFormatSetSuffix(whole, '@');
  assert.equal(whole.formatString, '%lu2%th44%ps[#,@]');
  assert.equal(tableCellFormatSetPrecision(whole, '2').formatString, whole.formatString);
  assert.equal(tableCellFormatSetConversionFactor(whole, '0.5').formatString, whole.formatString);
  assert.equal(tableCellFormatSetZeroSuppression(whole, 'both').formatString, whole.formatString);

  // Unit compatibility is enforced when the data type changes or a unit is set.
  let typed = tableCellFormatSetDataType(
    tableCellFormatDraft({ dataType: 'Decimal Number', unitType: 'Distance', formatString: '%lu2%pr2' }),
    'General',
  );
  assert.deepEqual(typed, { dataType: 'General', unitType: 'Unitless', formatString: '' });
  typed = tableCellFormatSetDataType(typed, 'Whole Number');
  assert.deepEqual(typed, { dataType: 'Whole Number', unitType: 'Unitless', formatString: '%lu2' });
  assert.deepEqual(tableCellFormatSetUnit(typed, 'Currency'), typed, 'incompatible unit is refused');
  assert.equal(tableCellFormatSetUnit(typed, 'Area').unitType, 'Area');
  const kept = tableCellFormatSetDataType(
    tableCellFormatDraft({ dataType: 'Decimal Number', unitType: 'Area', formatString: '%lu2%pr2' }),
    'Whole Number',
  );
  assert.equal(kept.unitType, 'Area', 'a still-compatible unit is kept');
  assert.equal(kept.formatString, '%lu2', 'a Decimal-only format is replaced for Whole Number');
  assert.equal(buildNumericFormatString('Decimal Number', {
    precision: null, zeroSuppression: 'none', decimalSeparator: null,
    listSeparator: null, prefix: '', suffix: '', conversionFactor: null,
  }), DEFAULT_DECIMAL_FORMAT);
  assert.equal(tableCellFormatResetFormat(draftOf('Decimal Number', 'Unitless', 'bad')).formatString, DEFAULT_DECIMAL_FORMAT);
  assert.equal(tableCellFormatResetFormat(draftOf('Whole Number', 'Unitless', 'bad')).formatString, DEFAULT_WHOLE_FORMAT);
  assert.equal(tableCellFormatResetFormat(draftOf('General', 'Unitless', 'bad')).formatString, '');
  assert.equal(TABLE_CELL_PRECISIONS.length, 9);
  assert.equal(TABLE_ZERO_SUPPRESSIONS.length, 4);
});

test('preview mirrors the rendered subset and reports unsupported reasons', () => {
  const decimal = (formatString: string) => draftOf('Decimal Number', 'Unitless', formatString);
  assert.deepEqual(tableCellFormatPreview(draftOf('General', 'Unitless'), '1234'), {
    text: '1234', errorKey: null,
  });
  assert.deepEqual(tableCellFormatPreview(draftOf('Text', 'Unitless'), 'abc'), {
    text: 'abc', errorKey: null,
  });
  assert.deepEqual(tableCellFormatPreview(draftOf('General', 'Unitless', '%lu2'), 'abc'), {
    text: 'abc', errorKey: tableFormatReasonKey('format_not_allowed'),
  });
  assert.deepEqual(tableCellFormatPreview(decimal('%lu2%pr2%th44%ps[$,]'), '1234.5'), {
    text: '$1,234.50', errorKey: null,
  });
  assert.deepEqual(tableCellFormatPreview(decimal('%lu2%pr2%ct8[0.01]'), '1234'), {
    text: '12.34', errorKey: null,
  });
  assert.deepEqual(tableCellFormatPreview(decimal('%lu2%pr4%zs4'), '0.5'), {
    text: '.5000', errorKey: null,
  });
  assert.deepEqual(tableCellFormatPreview(decimal('%lu2%pr4%zs8'), '1.5'), {
    text: '1.5', errorKey: null,
  });
  assert.deepEqual(tableCellFormatPreview(decimal('%lu2%pr4%zs12'), '0.5'), {
    text: '.5', errorKey: null,
  });
  assert.deepEqual(tableCellFormatPreview(decimal('%lu2%pr2%ds44%th46'), '1234.5'), {
    text: '1.234,50', errorKey: null,
  });
  assert.deepEqual(tableCellFormatPreview(decimal('%lu2%pr2'), 'abc'), {
    text: 'abc', errorKey: tableFormatReasonKey('value_not_renderable'),
  });
  // A numeric type parses its spec before the empty-cell short-circuit, matching
  // the domain renderer.
  assert.deepEqual(tableCellFormatPreview(decimal('%lu2'), ''), {
    text: '', errorKey: tableFormatReasonKey('missing_precision_code'),
  });
  assert.deepEqual(tableCellFormatPreview(decimal('%lu2%pr2'), ''), {
    text: '', errorKey: null,
  });
  assert.deepEqual(tableCellFormatPreview(draftOf('Whole Number', 'Unitless', '%lu2%th44'), '1234'), {
    text: '1,234', errorKey: null,
  });
  assert.deepEqual(tableCellFormatPreview(draftOf('Whole Number', 'Unitless', '%lu2'), '-1234'), {
    text: '-1234', errorKey: null,
  });
  assert.deepEqual(tableCellFormatPreview(draftOf('Whole Number', 'Unitless', '%lu2'), '12.5'), {
    text: '12.5', errorKey: tableFormatReasonKey('value_not_renderable'),
  });
  assert.deepEqual(tableCellFormatPreview(draftOf('Whole Number', 'Unitless', '%lu2'), 'abc'), {
    text: 'abc', errorKey: tableFormatReasonKey('value_not_renderable'),
  });
  assert.deepEqual(tableCellFormatPreview(draftOf('Percentage', 'Percentage', ''), '123'), {
    text: '123', errorKey: tableFormatReasonKey('unsupported_data_type'),
  });
  assert.deepEqual(tableCellFormatPreview(draftOf('Point', 'Unitless', ''), ''), {
    text: '', errorKey: null,
  });
  assert.deepEqual(tableCellFormatPreview(draftOf('General', 'Distance', ''), '123'), {
    text: '123', errorKey: tableFormatReasonKey('type_unit_mismatch'),
  });
  assert.deepEqual(tableCellFormatPreview(decimal('%zz%lu2%pr2'), '1'), {
    text: '1', errorKey: tableFormatReasonKey('unknown_format_code'),
  });
  assert.deepEqual(tableCellFormatPreview(decimal('%lu1%pr2'), '1'), {
    text: '1', errorKey: tableFormatReasonKey('unsupported_format_code'),
  });
  assert.deepEqual(tableCellFormatPreview(draftOf('Whole Number', 'Unitless', '%lu2%pr2'), '1'), {
    text: '1', errorKey: tableFormatReasonKey('code_not_allowed_for_type'),
  });
  assert.deepEqual(tableCellFormatPreview(decimal('%pr2'), '1'), {
    text: '1', errorKey: tableFormatReasonKey('missing_linear_code'),
  });
  assert.deepEqual(tableCellFormatPreview(decimal('abc%lu2%pr2'), '1'), {
    text: '1', errorKey: tableFormatReasonKey('unexpected_literal'),
  });
  assert.deepEqual(tableCellFormatPreview(draftOf('Custom', 'Unitless', ''), '1'), {
    text: '1', errorKey: tableFormatReasonKey('unknown_data_type'),
  });
});

test('plan assembles the real TABLEDIT FORMAT triple grammar', () => {
  const base = { dataType: 'General', unitType: 'Unitless', formatString: '' };
  const unchanged = tableCellFormatDraft(base);
  assert.deepEqual(tableCellFormatPlan(base, unchanged, ADDRESS), {
    command: null, changed: false, errorKey: null,
  });

  const decimal = tableCellFormatSetDataType(unchanged, 'Decimal Number');
  const plan = tableCellFormatPlan(base, decimal, ADDRESS);
  assert.equal(plan.changed, true);
  assert.equal(plan.errorKey, null);
  assert.equal(
    plan.command,
    'TABLEDIT FORMAT 4 2 DATATYPE Decimal Number UNIT Unitless FMT %lu2%pr2',
  );
  assert.equal(
    ARGUMENT_COMMANDS.TABLEDIT.parse('FORMAT 4 2 DATATYPE Decimal Number UNIT Unitless FMT %lu2%pr2'),
    true,
    'the assembled line passes the local TABLEDIT FORMAT grammar',
  );

  // Changing only precision still sends the full real triple (FMT last).
  const precision = tableCellFormatSetPrecision(
    draftOf('Decimal Number', 'Unitless', '%lu2%pr2'),
    '3',
  );
  assert.equal(
    tableCellFormatPlan(
      { dataType: 'Decimal Number', unitType: 'Unitless', formatString: '%lu2%pr2' },
      precision,
      ADDRESS,
    ).command,
    'TABLEDIT FORMAT 4 2 DATATYPE Decimal Number UNIT Unitless FMT %lu2%pr3',
  );

  // Unit-only change is explicit.
  const area = tableCellFormatSetUnit(draftOf('Decimal Number', 'Unitless', '%lu2%pr2'), 'Area');
  assert.equal(
    tableCellFormatPlan(
      { dataType: 'Decimal Number', unitType: 'Unitless', formatString: '%lu2%pr2' },
      area,
      ADDRESS,
    ).command,
    'TABLEDIT FORMAT 4 2 DATATYPE Decimal Number UNIT Area FMT %lu2%pr2',
  );

  // Clearing the format string is the trailing bare FMT token.
  const decimalBase = {
    dataType: 'Decimal Number', unitType: 'Unitless', formatString: '%lu2%pr2',
  };
  const general = tableCellFormatSetDataType(
    draftOf('Decimal Number', 'Unitless', '%lu2%pr2'),
    'General',
  );
  const cleared = tableCellFormatPlan(decimalBase, general, ADDRESS);
  assert.equal(cleared.command, 'TABLEDIT FORMAT 4 2 DATATYPE General UNIT Unitless FMT');
  assert.equal(
    ARGUMENT_COMMANDS.TABLEDIT.parse('FORMAT 4 2 DATATYPE General UNIT Unitless FMT'),
    true,
  );

  // Unsupported data types are real stored writes; the preview explains that
  // they do not render, and the plan still assembles the real triple.
  const percentage = tableCellFormatSetUnit(
    tableCellFormatSetDataType(unchanged, 'Percentage'),
    'Percentage',
  );
  const stored = tableCellFormatPlan(base, percentage, ADDRESS);
  assert.equal(stored.errorKey, null);
  assert.equal(
    stored.command,
    'TABLEDIT FORMAT 4 2 DATATYPE Percentage UNIT Percentage FMT',
  );
  assert.equal(
    ARGUMENT_COMMANDS.TABLEDIT.parse('FORMAT 4 2 DATATYPE Percentage UNIT Percentage FMT'),
    true,
  );
});

test('plan refuses malformed drafts, incompatible units and bad addresses locally', () => {
  const base = { dataType: 'General', unitType: 'Unitless', formatString: '' };
  const changed = tableCellFormatSetDataType(tableCellFormatDraft(base), 'Decimal Number');
  for (const [draft, key] of [
    [draftOf('Custom', 'Unitless', ''), 'table_cell_format.error.unknown_data_type'],
    [draftOf('Decimal Number', 'Furlong', '%lu2%pr2'), 'table_cell_format.error.unknown_unit_type'],
    [draftOf('General', 'Distance', ''), 'table_cell_format.error.unit_mismatch'],
    [draftOf('Decimal Number', 'Unitless', '%lu1%pr2'), tableFormatReasonKey('unsupported_format_code')],
    [draftOf('General', 'Unitless', 'raw'), tableFormatReasonKey('format_not_allowed')],
    [draftOf('Decimal Number', 'Unitless', ' %lu2%pr2'), 'table_cell_format.error.format_invalid'],
    [draftOf('Decimal Number', 'Unitless', '%lu2%pr2\nX'), 'table_cell_format.error.format_invalid'],
    [draftOf('Percentage', 'Percentage', '%lu2%pr2%zs4%ct8[0]'), null],
  ] as const) {
    const errorKey = tableCellFormatDraftErrorKey(draft);
    assert.equal(errorKey, key, JSON.stringify(draft));
    const plan = tableCellFormatPlan(base, draft, ADDRESS);
    if (key !== null) {
      assert.equal(plan.command, null, JSON.stringify(draft));
      assert.equal(plan.errorKey, key, JSON.stringify(draft));
    }
  }
  assert.equal(tableCellFormatPlan(base, changed, { row: 0, col: 1 }).errorKey,
    'table_cell_format.error.no_cell');
  assert.equal(tableCellFormatPlan(base, changed, { row: 1, col: -2 }).errorKey,
    'table_cell_format.error.no_cell');
});

test('format lock and read-only states block the write, content locks do not', () => {
  assert.equal(tableCellFormatLockState(undefined), 'editable');
  assert.equal(tableCellFormatLockState(0), 'editable');
  assert.equal(tableCellFormatLockState(0x01), 'editable', 'content lock is a different class');
  assert.equal(tableCellFormatLockState(0x02), 'editable', 'content read-only is a different class');
  assert.equal(tableCellFormatLockState(0x10), 'locked');
  assert.equal(tableCellFormatLockState(0x20), 'read_only');
  assert.equal(tableCellFormatLockState(0x30), 'locked');
  assert.equal(tableCellFormatLockedReasonKey(0x10), 'table_cell_format.error.format_locked');
  assert.equal(tableCellFormatLockedReasonKey(0x20), 'table_cell_format.error.format_read_only');
  assert.equal(tableCellFormatLockedReasonKey(0x01), null);

  const base = { dataType: 'General', unitType: 'Unitless', formatString: '' };
  const draft = tableCellFormatSetDataType(tableCellFormatDraft(base), 'Decimal Number');
  const locked = tableCellFormatPlan(base, draft, ADDRESS, 0x10);
  assert.equal(locked.command, null);
  assert.equal(locked.errorKey, 'table_cell_format.error.format_locked');
  const readOnly = tableCellFormatPlan(base, draft, ADDRESS, 0x20);
  assert.equal(readOnly.command, null);
  assert.equal(readOnly.errorKey, 'table_cell_format.error.format_read_only');
  // Format edits stay admissible under a content lock, exactly like the host.
  const contentLocked = tableCellFormatPlan(base, draft, ADDRESS, 0x01);
  assert.equal(contentLocked.errorKey, null);
  assert.equal(contentLocked.command,
    'TABLEDIT FORMAT 4 2 DATATYPE Decimal Number UNIT Unitless FMT %lu2%pr2');
  // An unchanged draft opens no write even while the format is locked.
  const unchanged = tableCellFormatPlan(base, tableCellFormatDraft(base), ADDRESS, 0x10);
  assert.deepEqual(unchanged, { command: null, changed: false, errorKey: null });
});

test('the dialog mounts through the shared chrome surface and uses the real funnel', async () => {
  const dialog = await readModule('components/TableCellFormatDialog.tsx');
  assert.ok(dialog.includes('createPortal('));
  assert.ok(dialog.includes('tableCellFormatState(shell.status)'));
  assert.ok(dialog.includes('tableCellFormatPreview(values, sample)'));
  assert.ok(dialog.includes('await shell.submitCommand(plan.command)'));
  assert.ok(dialog.includes("import './table-cell-format.css'"));
  assert.equal(CJK.test(dialog), false, 'no hardcoded CJK');
  assert.equal(PRODUCT.test(dialog), false, 'does not name the reference product');

  const actions = await readModule('ribbon/actions.ts');
  assert.ok(actions.includes("tableCellFormat: 'tableCellFormat'"));
  const panelActions = await readModule('chrome/panel-actions.ts');
  assert.ok(panelActions.includes('openTableCellFormatDialog'));
  assert.ok(panelActions.includes('tableCellFormat: openTableCellFormatDialog'));
  const surfaces = await readModule('chrome/surfaces.ts');
  assert.ok(surfaces.includes('readonly tableCellFormat: boolean'));
  assert.ok(surfaces.includes('export function openTableCellFormatDialog()'));
  assert.ok(surfaces.includes('export function closeTableCellFormatDialog()'));
  const chrome = await readModule('components/ChromeSurfaces.tsx');
  assert.ok(chrome.includes(
    '{state.tableCellFormat ? <TableCellFormatDialog onClose={closeTableCellFormatDialog} /> : null}',
  ));

  resetChromeSurfaces();
  assert.equal(chromeSurfaceSnapshot().tableCellFormat, false);
  openTableStyleDialog();
  assert.equal(chromeSurfaceSnapshot().tableStyle, true);
  openTableCellFormatDialog();
  assert.equal(chromeSurfaceSnapshot().tableCellFormat, true);
  assert.equal(chromeSurfaceSnapshot().tableStyle, false, 'opening closes the other chrome float');
  closeTableCellFormatDialog();
  assert.equal(chromeSurfaceSnapshot().tableCellFormat, false);
  closeTableCellFormatDialog();
  assert.equal(chromeSurfaceSnapshot().tableCellFormat, false, 'closing twice is a success');
  resetChromeSurfaces();
});

test('the new dialog copy exists in both languages and names no reference product', () => {
  const keys = new Set<string>([
    'table_cell_format.title',
    'table_cell_format.hint',
    'table_cell_format.no_document',
    'table_cell_format.no_cell',
    'table_cell_format.target',
    'table_cell_format.section.general',
    'table_cell_format.section.additional',
    'table_cell_format.section.symbol',
    'table_cell_format.section.xyz',
    'table_cell_format.section.examples',
    'table_cell_format.field.data_type',
    'table_cell_format.field.unit',
    'table_cell_format.field.format',
    'table_cell_format.field.precision',
    'table_cell_format.field.zero_suppression',
    'table_cell_format.field.decimal_separator',
    'table_cell_format.field.list_separator',
    'table_cell_format.field.conversion_factor',
    'table_cell_format.field.prefix',
    'table_cell_format.field.suffix',
    'table_cell_format.field.symbol',
    'table_cell_format.field.negative',
    'table_cell_format.field.xyz_x',
    'table_cell_format.field.xyz_y',
    'table_cell_format.field.xyz_z',
    'table_cell_format.field.example_value',
    'table_cell_format.format_placeholder',
    'table_cell_format.note.format_disabled',
    'table_cell_format.note.parse_error',
    'table_cell_format.note.stored_only',
    'table_cell_format.note.symbol_pending',
    'table_cell_format.note.negative_pending',
    'table_cell_format.note.xyz_pending',
    'table_cell_format.note.locked_hint',
    'table_cell_format.preview',
    'table_cell_format.preview_ok',
    'table_cell_format.preview_fallback',
    'table_cell_format.reset',
    'table_cell_format.pending.title',
    'table_cell_format.pending.note',
    'table_cell_format.applied',
    'table_cell_format.error.failed',
    'table_cell_format.error.unknown_data_type',
    'table_cell_format.error.unknown_unit_type',
    'table_cell_format.error.unit_mismatch',
    'table_cell_format.error.format_invalid',
    'table_cell_format.error.format_locked',
    'table_cell_format.error.format_read_only',
    'table_cell_format.error.no_cell',
    'ribbon.table.pending.data_format_unreported',
  ]);
  for (const [dataType, labelKey] of Object.entries(TABLE_CELL_DATA_TYPE_LABEL_KEYS)) {
    keys.add(labelKey);
    assert.equal(typeof labelKey, 'string', dataType);
  }
  for (const labelKey of Object.values(TABLE_CELL_UNIT_LABEL_KEYS)) keys.add(labelKey);
  for (const labelKey of Object.values(TABLE_ZERO_SUPPRESSION_LABEL_KEYS)) keys.add(labelKey);
  for (const reason of [
    'unknown_data_type', 'unknown_unit_type', 'type_unit_mismatch', 'format_not_allowed',
    'unknown_format_code', 'unsupported_format_code', 'code_not_allowed_for_type',
    'malformed_format_code', 'duplicate_format_code', 'unexpected_literal',
    'missing_linear_code', 'missing_precision_code', 'invalid_precision',
    'invalid_zero_suppression', 'invalid_separator', 'invalid_conversion_factor',
    'non_finite_value', 'value_not_renderable', 'unsupported_data_type',
  ] as const) {
    keys.add(tableFormatReasonKey(reason));
  }
  for (const key of keys) {
    assert.equal(typeof zh[key], 'string', `zh-CN ${key}`);
    assert.equal(typeof en[key], 'string', `en ${key}`);
    assert.ok(zh[key].trim().length > 0, key);
    assert.ok(en[key].trim().length > 0, key);
    assert.equal(PRODUCT.test(zh[key]), false, key);
    assert.equal(PRODUCT.test(en[key]), false, key);
    assert.equal(CJK.test(en[key]), false, `${key}: en has no CJK`);
    const placeholders = (text: string) => [...text.matchAll(/\{([A-Za-z_][A-Za-z0-9_]*)\}/g)]
      .map(match => match[1]).sort();
    assert.deepEqual(placeholders(zh[key]), placeholders(en[key]), `${key} placeholders`);
  }
  // Every `table_cell_format.*` key added in both catalogs is non-empty and free
  // of the reference product name; there are no one-sided entries.
  const zhDialogKeys = Object.keys(zh).filter(key => key.startsWith('table_cell_format.'));
  const enDialogKeys = Object.keys(en).filter(key => key.startsWith('table_cell_format.'));
  assert.deepEqual(zhDialogKeys.sort(), enDialogKeys.sort());
  assert.ok(zhDialogKeys.length >= 79, 'the dialog copy is complete');
  for (const key of zhDialogKeys) {
    assert.equal(PRODUCT.test(zh[key]), false, key);
    assert.equal(PRODUCT.test(en[key]), false, key);
    assert.equal(CJK.test(en[key]), false, `${key}: en has no CJK`);
  }
  assert.match(en['table_cell_format.hint'], /TABLEDIT FORMAT/);
  assert.doesNotMatch(en['table_cell_format.hint'], /not implemented/i);
});
