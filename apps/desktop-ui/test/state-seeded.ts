// Split out of `table-cell-format-dialog.test.ts` (piece 2) to keep both files within the 500-line gate.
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
export { ADDRESS, CJK, PRODUCT, baseStatus, draftOf, en, zh };
