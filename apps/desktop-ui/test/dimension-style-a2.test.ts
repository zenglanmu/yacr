// DimStyle Batch A2 (minor 73): Alternate Units + Tolerances status strict
// parse, old-host omission, derived controls, layout pending→real, modify-plan
// assignments/refusals and bilingual catalog coverage.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import { isDimStyleStatus } from '../src/cad/cad-status-parse-dim-style.ts';
import {
  DIM_STYLE_ALL_FIELDS,
  DIM_STYLE_FIELD_VARIABLES,
  dimStyleDraft,
  dimStyleFieldDescriptionKey,
  dimStyleFieldErrorKey,
  dimStyleFieldLabelKey,
  dimStyleModifyCommand,
  dimStyleModifyPlan,
} from '../src/properties/dimension-style.ts';
import {
  DIM_STYLE_ALT_UNIT_FORMAT_OPTIONS,
  DIM_STYLE_TOLERANCE_METHOD_OPTIONS,
  DIM_STYLE_TOLERANCE_VERTICAL_OPTIONS,
  dimStyleA2ZeroBits,
  dimStyleAlternateUnitsEnabled,
  dimStyleAltPostfixCompose,
  dimStyleAltPostfixView,
  dimStyleApplyA2ZeroBit,
  dimStyleApplyAltPostfixPrefix,
  dimStyleApplyAltPostfixSuffix,
  dimStyleApplyToleranceMethod,
  dimStyleDisabledBy,
  dimStyleToleranceMethod,
} from '../src/properties/dimension-style-a2.ts';
import {
  DIM_STYLE_LAYOUT_FIELDS,
  DIM_STYLE_PENDING_ENTRIES,
  DIM_STYLE_TAB_LAYOUT,
} from '../src/properties/dimension-style-layout.ts';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');

const baseRow = {
  name: 'Standard',
  current: true,
  textHeight: 2.5,
  arrowSize: 2.5,
  extOffset: 0.625,
  extBeyond: 1.25,
  textGap: 0.625,
  scale: 1,
  decimals: 4,
  centerMark: 0,
  linearFactor: 1,
  rounding: 0,
  textStyleName: 'Standard',
  textVertical: 1,
  postfix: '',
  suppressExt1: false,
  suppressExt2: false,
  suppressDim1: false,
  suppressDim2: false,
};

const A2_FIELDS = [
  'displayAlternateUnits', 'altUnitFormat', 'altDecimals', 'altMultiplier',
  'altRound', 'altPost', 'altZeroSuppression',
  'toleranceGenerate', 'toleranceLimits', 'toleranceDecimals',
  'toleranceUpper', 'toleranceLower', 'toleranceVertical', 'toleranceZeroSuppression',
  'altToleranceDecimals', 'altToleranceZeroSuppression',
] as const;

function tabGroup(tabId: string, groupId: string) {
  const tab = DIM_STYLE_TAB_LAYOUT.find(candidate => candidate.id === tabId);
  return tab?.groups.find(group => group.id === groupId);
}

test('Batch A2 status fields are optional for an older host and strictly validated when present', () => {
  assert.equal(isDimStyleStatus(baseRow), true, 'old host row without A2 fields parses');
  const full = {
    ...baseRow,
    displayAlternateUnits: true,
    altUnitFormat: 3,
    altDecimals: 4,
    altMultiplier: 25.4,
    altRound: 0.25,
    altPost: '[]',
    altZeroSuppression: 12,
    toleranceGenerate: true,
    toleranceLimits: false,
    toleranceDecimals: 4,
    toleranceUpper: 0.2,
    toleranceLower: -0.1,
    toleranceVertical: 2,
    toleranceZeroSuppression: 15,
    altToleranceDecimals: 4,
    altToleranceZeroSuppression: 8,
  };
  assert.equal(isDimStyleStatus(full), true, 'new host row with every A2 field parses');
  for (const boundary of [
    { altUnitFormat: 1 }, { altUnitFormat: 8 }, { altDecimals: 0 }, { altDecimals: 8 },
    { altZeroSuppression: 0 }, { altZeroSuppression: 15 }, { toleranceVertical: 0 },
    { toleranceVertical: 2 }, { toleranceZeroSuppression: 0 }, { altToleranceDecimals: 0 },
    { altToleranceZeroSuppression: 15 }, { altMultiplier: 0.001 }, { altRound: 0 },
  ]) {
    assert.equal(isDimStyleStatus({ ...baseRow, ...boundary }), true, JSON.stringify(boundary));
  }
  for (const [field, value] of [
    ['displayAlternateUnits', 'yes'],
    ['altUnitFormat', 0], ['altUnitFormat', 9], ['altUnitFormat', '3'],
    ['altDecimals', -1], ['altDecimals', 9],
    ['altMultiplier', 0], ['altMultiplier', -1], ['altMultiplier', '25.4'],
    ['altRound', -0.1], ['altPost', 5],
    ['altZeroSuppression', -1], ['altZeroSuppression', 16],
    ['toleranceGenerate', 1], ['toleranceLimits', 'true'],
    ['toleranceDecimals', 9], ['toleranceUpper', '0.1'], ['toleranceLower', Number.POSITIVE_INFINITY],
    ['toleranceVertical', -1], ['toleranceVertical', 3],
    ['toleranceZeroSuppression', 16],
    ['altToleranceDecimals', 9], ['altToleranceZeroSuppression', 16],
  ]) {
    assert.equal(
      isDimStyleStatus({ ...baseRow, [field]: value }),
      false,
      `${field}=${JSON.stringify(value)} must be refused`,
    );
  }
});

test('draft defaults and modify plan cover all sixteen Batch A2 fields without clamping', () => {
  const draft = dimStyleDraft(baseRow);
  assert.deepEqual(
    A2_FIELDS.map(field => draft[field]),
    ['false', '2', '3', '0.0394', '0', '', '0', 'false', 'false', '2', '0', '0', '1', '8', '3', '0'],
  );
  assert.deepEqual(dimStyleModifyPlan(baseRow, draft), { assignments: [], errorKey: null, changed: false });

  const changed = {
    ...draft,
    displayAlternateUnits: 'true',
    altUnitFormat: '3',
    altDecimals: '4',
    altMultiplier: '25.4',
    altRound: '0.25',
    altPost: 'mm',
    altZeroSuppression: '12',
    toleranceGenerate: 'true',
    toleranceLimits: 'true',
    toleranceDecimals: '4',
    toleranceUpper: '0.2',
    toleranceLower: '0.1',
    toleranceVertical: '2',
    toleranceZeroSuppression: '15',
    altToleranceDecimals: '4',
    altToleranceZeroSuppression: '8',
  };
  const plan = dimStyleModifyPlan(baseRow, changed);
  assert.equal(plan.errorKey, null);
  assert.equal(plan.changed, true);
  assert.deepEqual(plan.assignments, [
    ['DIMALTU', '3'],
    ['DIMALTD', '4'],
    ['DIMALTF', '25.4'],
    ['DIMALTRND', '0.25'],
    ['DIMALTZ', '12'],
    ['DIMTDEC', '4'],
    ['DIMTP', '0.2'],
    ['DIMTM', '0.1'],
    ['DIMTOLJ', '2'],
    ['DIMTZIN', '15'],
    ['DIMALTTD', '4'],
    ['DIMALTTZ', '8'],
    ['DIMAPOST', 'mm'],
    ['DIMALT', 'ON'],
    ['DIMTOL', 'ON'],
    ['DIMLIM', 'ON'],
  ]);
  assert.equal(
    dimStyleModifyCommand('Standard', plan.assignments),
    'DIMSTYLE MODIFY Standard DIMALTU 3 DIMALTD 4 DIMALTF 25.4 DIMALTRND 0.25 DIMALTZ 12 ' +
      'DIMTDEC 4 DIMTP 0.2 DIMTM 0.1 DIMTOLJ 2 DIMTZIN 15 DIMALTTD 4 DIMALTTZ 8 ' +
      'DIMAPOST mm DIMALT ON DIMTOL ON DIMLIM ON',
  );

  // Empty DIMAPOST and `<>` are equivalent: opening the dialog writes nothing,
  // and clearing a stored template writes the canonical bare placeholder.
  assert.equal(dimStyleModifyPlan({ ...baseRow, altPost: 'R<>mm' }, draft).assignments.length > 0, true);
  assert.deepEqual(dimStyleModifyPlan({ ...baseRow, altPost: '<>' }, draft).assignments, []);
  assert.deepEqual(dimStyleModifyPlan({ ...baseRow, altPost: 'R<>mm' }, draft).assignments,
    [['DIMAPOST', '<>']]);
  const custom = { ...baseRow, altPost: ' mm' };
  assert.equal(dimStyleModifyPlan(custom, { ...dimStyleDraft(custom), altPost: ' mm' }).assignments.length, 0);

  for (const [field, value, key] of [
    ['altUnitFormat', '0', 'dim_style.error.integer_range'],
    ['altUnitFormat', '9', 'dim_style.error.integer_range'],
    ['altDecimals', '-1', 'dim_style.error.integer_range'],
    ['altDecimals', '9', 'dim_style.error.integer_range'],
    ['altMultiplier', '0', 'dim_style.error.positive'],
    ['altMultiplier', '-1', 'dim_style.error.positive'],
    ['altRound', '-0.1', 'dim_style.error.nonnegative'],
    ['altZeroSuppression', '16', 'dim_style.error.integer_range'],
    ['toleranceDecimals', '9', 'dim_style.error.integer_range'],
    ['toleranceUpper', 'abc', 'dim_style.error.number'],
    ['toleranceLower', 'abc', 'dim_style.error.number'],
    ['toleranceVertical', '3', 'dim_style.error.integer_range'],
    ['toleranceZeroSuppression', '16', 'dim_style.error.integer_range'],
    ['altToleranceDecimals', '9', 'dim_style.error.integer_range'],
    ['altToleranceZeroSuppression', '16', 'dim_style.error.integer_range'],
    ['altPost', 'a"b', 'dim_style.error.value'],
    ['displayAlternateUnits', 'maybe', 'dim_style.error.value'],
    ['toleranceGenerate', 'maybe', 'dim_style.error.value'],
    ['toleranceLimits', '1', 'dim_style.error.value'],
  ]) {
    assert.equal(dimStyleFieldErrorKey(field, value), key, `${field}=${value}`);
    const bad = dimStyleModifyPlan(baseRow, { ...draft, [field]: value });
    assert.equal(bad.errorKey, key, `${field}=${value} plan`);
    assert.equal(bad.changed, false);
    assert.deepEqual(bad.assignments, []);
  }
});

test('derived A2 controls map the stored codes, bit fields and disable rules', () => {
  const draft = dimStyleDraft(baseRow);
  assert.equal(dimStyleToleranceMethod(draft), 'none');
  assert.equal(dimStyleToleranceMethod({ ...draft, toleranceGenerate: 'true', toleranceUpper: '0.1', toleranceLower: '0.1' }), 'symmetrical');
  assert.equal(dimStyleToleranceMethod({ ...draft, toleranceGenerate: 'true', toleranceUpper: '0.2', toleranceLower: '0.1' }), 'deviation');
  assert.equal(dimStyleToleranceMethod({ ...draft, toleranceLimits: 'true' }), 'limits');
  assert.equal(dimStyleToleranceMethod({ ...draft, textGap: '-0.625' }), 'basic');
  assert.equal(dimStyleToleranceMethod({ ...draft, toleranceGenerate: 'true', toleranceLimits: 'true' }), 'custom');

  const symmetrical = dimStyleApplyToleranceMethod({ ...draft, toleranceGenerate: 'true', toleranceUpper: '0.2', toleranceLower: '0.1' }, 'symmetrical');
  assert.equal(symmetrical.toleranceGenerate, 'true');
  assert.equal(symmetrical.toleranceLimits, 'false');
  assert.equal(symmetrical.toleranceLower, '0.2');
  assert.equal(dimStyleToleranceMethod(symmetrical), 'symmetrical');
  const deviation = dimStyleApplyToleranceMethod(symmetrical, 'deviation');
  assert.equal(deviation.toleranceGenerate, 'true');
  assert.equal(deviation.toleranceLimits, 'false');
  assert.equal(deviation.toleranceLower, '0.2');
  const limits = dimStyleApplyToleranceMethod(draft, 'limits');
  assert.equal(limits.toleranceGenerate, 'false');
  assert.equal(limits.toleranceLimits, 'true');
  const basic = dimStyleApplyToleranceMethod(draft, 'basic');
  assert.equal(basic.toleranceGenerate, 'false');
  assert.equal(basic.toleranceLimits, 'false');
  assert.equal(basic.textGap, '-0.625');
  const none = dimStyleApplyToleranceMethod(basic, 'none');
  assert.equal(none.textGap, '0.625');
  assert.equal(dimStyleToleranceMethod(none), 'none');
  assert.equal(dimStyleApplyToleranceMethod(basic, 'symmetrical').textGap, '0.625');
  assert.deepEqual(DIM_STYLE_TOLERANCE_METHOD_OPTIONS.map(option => option.value),
    ['none', 'symmetrical', 'deviation', 'limits', 'basic']);

  assert.equal(dimStyleAlternateUnitsEnabled(draft), false);
  assert.equal(dimStyleAlternateUnitsEnabled({ ...draft, displayAlternateUnits: 'true' }), true);
  assert.equal(dimStyleDisabledBy('altOff', draft), true);
  assert.equal(dimStyleDisabledBy('altOff', { ...draft, displayAlternateUnits: 'true' }), false);
  assert.equal(dimStyleDisabledBy('toleranceNoValue', draft), true);
  assert.equal(dimStyleDisabledBy('toleranceNoValue', { ...draft, toleranceGenerate: 'true' }), false);
  assert.equal(dimStyleDisabledBy('toleranceNoValue', basic), true);
  assert.equal(dimStyleDisabledBy('toleranceLower', { ...draft, toleranceGenerate: 'true', toleranceUpper: '0.1', toleranceLower: '0.1' }), false);
  assert.equal(dimStyleDisabledBy('toleranceLower', { ...draft, toleranceGenerate: 'true', toleranceUpper: '0.2', toleranceLower: '0.1' }), false);
  assert.equal(dimStyleDisabledBy('toleranceVertical', limits), true);
  assert.equal(dimStyleDisabledBy('toleranceVertical', { ...draft, toleranceGenerate: 'true' }), false);

  for (const field of ['altZeroSuppression', 'toleranceZeroSuppression', 'altToleranceZeroSuppression'] as const) {
    assert.deepEqual(dimStyleA2ZeroBits({ ...draft, [field]: '0' }, field),
      { leading: false, trailing: false, zeroFeet: true, zeroInches: true });
    assert.deepEqual(dimStyleA2ZeroBits({ ...draft, [field]: '12' }, field),
      { leading: true, trailing: true, zeroFeet: true, zeroInches: true });
    assert.deepEqual(dimStyleA2ZeroBits({ ...draft, [field]: '5' }, field),
      { leading: true, trailing: false, zeroFeet: false, zeroInches: false });
    const base = { ...draft, [field]: '0' };
    assert.equal(dimStyleApplyA2ZeroBit(base, field, 'leading', true)[field], '4');
    assert.equal(dimStyleApplyA2ZeroBit(base, field, 'zeroInches', false)[field], '3');
    assert.equal(dimStyleApplyA2ZeroBit({ ...draft, [field]: '12' }, field, 'trailing', false)[field], '4');
    assert.equal(dimStyleApplyA2ZeroBit({ ...draft, [field]: '15' }, field, 'leading', false)[field], '11');
  }

  assert.deepEqual(dimStyleAltPostfixView(''), { kind: 'template', prefix: '', suffix: '' });
  assert.deepEqual(dimStyleAltPostfixView('<>'), { kind: 'template', prefix: '', suffix: '' });
  assert.deepEqual(dimStyleAltPostfixView('[]<>mm'), { kind: 'template', prefix: '[]', suffix: 'mm' });
  assert.deepEqual(dimStyleAltPostfixView(' mm'), { kind: 'custom', text: ' mm' });
  assert.deepEqual(dimStyleAltPostfixView('<><>'), { kind: 'custom', text: '<><>' });
  assert.equal(dimStyleAltPostfixCompose('[]', ' mm'), '[]<> mm');
  const prefixed = dimStyleApplyAltPostfixPrefix(draft, '[');
  assert.equal(prefixed.altPost, '[<>');
  const suffixed = dimStyleApplyAltPostfixSuffix(prefixed, ']');
  assert.equal(suffixed.altPost, '[<>]');
  assert.equal(dimStyleApplyAltPostfixPrefix({ ...draft, altPost: ' mm' }, 'R').altPost, ' mm');
  assert.deepEqual(DIM_STYLE_ALT_UNIT_FORMAT_OPTIONS.map(option => option.value),
    ['1', '2', '3', '4', '5', '6', '7', '8']);
  assert.deepEqual(DIM_STYLE_TOLERANCE_VERTICAL_OPTIONS.map(option => option.value), ['0', '1', '2']);
});

test('the A2 controls are real rows and the remaining unmodeled controls stay pending', () => {
  for (const field of A2_FIELDS) {
    assert.ok(DIM_STYLE_ALL_FIELDS.includes(field), field);
    assert.ok(DIM_STYLE_LAYOUT_FIELDS.includes(field), field);
    assert.match(DIM_STYLE_FIELD_VARIABLES[field], /^DIM/);
  }
  assert.equal(DIM_STYLE_LAYOUT_FIELDS.length, 70);
  assert.equal(DIM_STYLE_PENDING_ENTRIES.length, 12);
  const pendingIds = DIM_STYLE_PENDING_ENTRIES.map(entry => entry.id);
  for (const still of ['altSubUnitsFactor', 'altSubUnitSuffix', 'altPlacement', 'toleranceAlignment']) {
    assert.equal(pendingIds.includes(still), true, `${still} stays pending`);
  }
  const alternate = tabGroup('alternateUnits', 'alternate_units');
  assert.ok(alternate?.entries.some(entry => entry.kind === 'field' && entry.field === 'displayAlternateUnits'));
  assert.ok(alternate?.entries.some(entry => entry.kind === 'field' && entry.field === 'altUnitFormat' && entry.control === 'select'));
  assert.ok(alternate?.entries.some(entry => entry.kind === 'altPostfix'));
  const altZero = tabGroup('alternateUnits', 'alternate_zero_suppression');
  assert.ok(altZero?.entries.some(entry => entry.kind === 'altZeroSuppression'));
  const tolFormat = tabGroup('tolerances', 'tolerance_format');
  assert.ok(tolFormat?.entries.some(entry => entry.kind === 'toleranceMethod'));
  assert.ok(tolFormat?.entries.some(entry => entry.kind === 'field' && entry.field === 'toleranceVertical' && entry.control === 'select'));
  assert.equal(tolFormat?.entries.some(entry => entry.kind === 'pending' && entry.id === 'toleranceAlignment'), true);
  const tolZero = tabGroup('tolerances', 'tolerance_zero_suppression');
  assert.ok(tolZero?.entries.some(entry => entry.kind === 'toleranceZeroSuppression'));
  const altTol = tabGroup('tolerances', 'alternate_unit_tolerance');
  assert.ok(altTol?.entries.some(entry => entry.kind === 'field' && entry.field === 'altToleranceDecimals'));
  assert.ok(altTol?.entries.some(entry => entry.kind === 'altToleranceZeroSuppression'));
});

test('modify dialog and catalogs expose the A2 controls, derived states and notes', async () => {
  const modify = await readModule('components/DimensionStyleModify.tsx');
  for (const needle of [
    'DimensionStyleModifyAltPostfix', 'DimensionStyleModifyToleranceMethod',
    'DimensionStyleModifyZeroGroup', 'conditionDisabled', 'dimStyleDisabledBy',
    'dimStyleToleranceMethod', "entry.kind === 'altPostfix'", "entry.kind === 'toleranceMethod'",
    "entry.kind === 'altZeroSuppression'",
  ]) assert.ok(modify.includes(needle), needle);
  const a2 = await readModule('components/DimensionStyleModifyA2.tsx');
  for (const needle of [
    'data-control="altPostfix"', 'data-control="toleranceMethod"', 'data-control={field}',
    'dimStyleApplyA2ZeroBit', 'dimStyleApplyToleranceMethod', 'dimStyleApplyAltPostfixPrefix',
    'dimStyleApplyAltPostfixSuffix',
  ]) assert.ok(a2.includes(needle), needle);
  const layout = await readModule('properties/dimension-style-layout.ts');
  for (const needle of [
    'altPostfix()', 'toleranceMethod()', "a2ZeroBits('altZeroSuppression'",
    "a2ZeroBits('toleranceZeroSuppression'", "a2ZeroBits('altToleranceZeroSuppression'",
    "disabledWhen: 'altOff'",
  ]) assert.ok(layout.includes(needle), needle);

  for (const field of A2_FIELDS) {
    for (const key of [dimStyleFieldLabelKey(field), dimStyleFieldDescriptionKey(field)]) {
      assert.ok(en[key]?.trim().length > 0, `en:${key}`);
      assert.ok(zh[key]?.trim().length > 0, `zh:${key}`);
      assert.equal(/AutoCAD|2024/.test(en[key]), false, `en:${key}`);
      assert.equal(/AutoCAD|2024/.test(zh[key]), false, `zh:${key}`);
    }
  }
  const optionKeys = [
    ...DIM_STYLE_ALT_UNIT_FORMAT_OPTIONS.map(option => option.labelKey),
    ...DIM_STYLE_TOLERANCE_VERTICAL_OPTIONS.map(option => option.labelKey),
    ...DIM_STYLE_TOLERANCE_METHOD_OPTIONS.map(option => option.labelKey),
    'dim_style.tolerance_method.label', 'dim_style.tolerance_method.custom',
    'dim_style.alt_postfix.custom', 'dim_style.note.alternateUnits',
    'dim_style.note.altPostfix', 'dim_style.note.altZero',
    'dim_style.note.toleranceMethod', 'dim_style.note.toleranceZero',
    'dim_style.note.altToleranceZero',
  ];
  for (const key of optionKeys) {
    assert.ok(en[key]?.trim().length > 0, `en:${key}`);
    assert.ok(zh[key]?.trim().length > 0, `zh:${key}`);
    assert.equal(/AutoCAD|2024/.test(en[key]), false, `en:${key}`);
    assert.equal(/AutoCAD|2024/.test(zh[key]), false, `zh:${key}`);
    const placeholders = (text: string) => (text.match(/\{[A-Za-z_][A-Za-z0-9_]*\}/g) ?? []).sort().join(',');
    assert.equal(placeholders(en[key]), placeholders(zh[key]), `placeholders:${key}`);
  }
});
