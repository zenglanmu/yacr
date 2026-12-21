// DimStyle Batch A1 (minor 71): status strict parse, old-host omission,
// modify-plan assignments/refusals, derived controls, layout pending→real and
// bilingual catalog coverage.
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
  DIM_STYLE_ANGULAR_UNIT_FORMAT_OPTIONS,
  DIM_STYLE_ANGULAR_ZERO_SUPPRESSION_OPTIONS,
  DIM_STYLE_TEXT_DIRECTION_OPTIONS,
  DIM_STYLE_TEXT_FILL_OPTIONS,
  DIM_STYLE_TEXT_PLACEMENT_OPTIONS,
  dimStyleAngularZeroSuppressionBits,
  dimStyleApplyAngularZeroSuppressionBit,
  dimStyleApplyTextPlacement,
  dimStyleTextFillColorEnabled,
  dimStyleTextPlacement,
} from '../src/properties/dimension-style-a1.ts';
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

const A1_FIELDS = [
  'fixedLengthExt', 'fixedLengthExtLength', 'radiusJogAngle',
  'textFill', 'textFillColor', 'textDirection',
  'suppressOutsideArrows', 'textMove', 'placeTextManually',
  'angularUnitFormat', 'angularDecimals', 'angularZeroSuppression',
] as const;

function tabGroup(tabId, groupId) {
  const tab = DIM_STYLE_TAB_LAYOUT.find(candidate => candidate.id === tabId);
  return tab?.groups.find(group => group.id === groupId);
}

test('Batch A1 status fields are optional for an older host and strictly validated when present', () => {
  assert.equal(isDimStyleStatus(baseRow), true, 'old host row without A1 fields parses');
  const full = {
    ...baseRow,
    fixedLengthExt: true,
    fixedLengthExtLength: 2.5,
    radiusJogAngle: 60,
    textFill: 2,
    textFillColor: 4,
    textDirection: true,
    suppressOutsideArrows: true,
    textMove: 1,
    placeTextManually: true,
    angularUnitFormat: 2,
    angularDecimals: -1,
    angularZeroSuppression: 3,
  };
  assert.equal(isDimStyleStatus(full), true, 'new host row with every A1 field parses');
  // Boundary values that must stay valid.
  assert.equal(isDimStyleStatus({ ...baseRow, radiusJogAngle: 5, fixedLengthExtLength: 0.5 }), true);
  assert.equal(isDimStyleStatus({ ...baseRow, radiusJogAngle: 90, angularDecimals: 8 }), true);
  assert.equal(isDimStyleStatus({ ...baseRow, textFillColor: 256, angularDecimals: 0 }), true);
  assert.equal(isDimStyleStatus({ ...baseRow, textFillColor: 0, angularZeroSuppression: 0 }), true);
  for (const [field, value] of [
    ['fixedLengthExt', 'yes'],
    ['fixedLengthExtLength', 0],
    ['fixedLengthExtLength', -1],
    ['radiusJogAngle', 4],
    ['radiusJogAngle', 91],
    ['radiusJogAngle', '45'],
    ['textFill', 3],
    ['textFill', -1],
    ['textFillColor', 257],
    ['textFillColor', -1],
    ['textDirection', 1],
    ['suppressOutsideArrows', 'true'],
    ['textMove', 3],
    ['placeTextManually', 0],
    ['angularUnitFormat', 4],
    ['angularDecimals', -2],
    ['angularDecimals', 9],
    ['angularZeroSuppression', 4],
  ]) {
    assert.equal(
      isDimStyleStatus({ ...baseRow, [field]: value }),
      false,
      `${field}=${JSON.stringify(value)} must be refused`,
    );
  }
});

test('draft defaults and modify plan cover all twelve Batch A1 fields without clamping', () => {
  const draft = dimStyleDraft(baseRow);
  assert.deepEqual(
    A1_FIELDS.map(field => draft[field]),
    ['false', '1', '45', '0', '0', 'false', 'false', '0', 'false', '0', '0', '0'],
  );
  assert.deepEqual(dimStyleModifyPlan(baseRow, draft), { assignments: [], errorKey: null, changed: false });

  const changed = {
    ...draft,
    fixedLengthExt: 'true',
    fixedLengthExtLength: '2.5',
    radiusJogAngle: '60',
    textFill: '2',
    textFillColor: '4',
    textDirection: 'true',
    suppressOutsideArrows: 'true',
    textMove: '1',
    placeTextManually: 'true',
    angularUnitFormat: '2',
    angularDecimals: '-1',
    angularZeroSuppression: '3',
  };
  const plan = dimStyleModifyPlan(baseRow, changed);
  assert.equal(plan.errorKey, null);
  assert.equal(plan.changed, true);
  assert.deepEqual(plan.assignments, [
    ['DIMFXL', '2.5'],
    ['DIMJOGANG', '60'],
    ['DIMTFILL', '2'],
    ['DIMTFILLCLR', '4'],
    ['DIMTMOVE', '1'],
    ['DIMAUNIT', '2'],
    ['DIMADEC', '-1'],
    ['DIMAZIN', '3'],
    ['DIMFXLON', 'ON'],
    ['DIMTXTDIRECTION', 'ON'],
    ['DIMSOXD', 'ON'],
    ['DIMUPT', 'ON'],
  ]);
  assert.equal(
    dimStyleModifyCommand('Standard', plan.assignments),
    'DIMSTYLE MODIFY Standard DIMFXL 2.5 DIMJOGANG 60 DIMTFILL 2 DIMTFILLCLR 4 DIMTMOVE 1 ' +
      'DIMAUNIT 2 DIMADEC -1 DIMAZIN 3 DIMFXLON ON DIMTXTDIRECTION ON DIMSOXD ON DIMUPT ON',
  );

  for (const [field, value, key] of [
    ['fixedLengthExtLength', '0', 'dim_style.error.positive'],
    ['fixedLengthExtLength', '-1', 'dim_style.error.positive'],
    ['radiusJogAngle', '4.9', 'dim_style.error.radius_jog_angle_range'],
    ['radiusJogAngle', '90.1', 'dim_style.error.radius_jog_angle_range'],
    ['textFill', '3', 'dim_style.error.integer_range'],
    ['textFillColor', '257', 'dim_style.error.integer_range'],
    ['textFillColor', '-1', 'dim_style.error.integer_range'],
    ['textMove', '3', 'dim_style.error.integer_range'],
    ['angularUnitFormat', '4', 'dim_style.error.integer_range'],
    ['angularDecimals', '-2', 'dim_style.error.integer_range'],
    ['angularDecimals', '9', 'dim_style.error.integer_range'],
    ['angularZeroSuppression', '4', 'dim_style.error.integer_range'],
    ['fixedLengthExt', 'maybe', 'dim_style.error.value'],
    ['textDirection', 'maybe', 'dim_style.error.value'],
    ['suppressOutsideArrows', '1', 'dim_style.error.value'],
    ['placeTextManually', 'yes', 'dim_style.error.value'],
  ]) {
    assert.equal(dimStyleFieldErrorKey(field, value), key, `${field}=${value}`);
    const bad = dimStyleModifyPlan(baseRow, { ...draft, [field]: value });
    assert.equal(bad.errorKey, key, `${field}=${value} plan`);
    assert.equal(bad.changed, false);
    assert.deepEqual(bad.assignments, []);
  }
});

test('derived Batch A1 controls map the stored codes and gating', () => {
  const draft = dimStyleDraft(baseRow);
  assert.equal(dimStyleTextPlacement(draft), 'beside');
  assert.equal(dimStyleTextPlacement({ ...draft, textMove: '1' }), 'withLeader');
  assert.equal(dimStyleTextPlacement({ ...draft, textMove: '2' }), 'withoutLeader');
  assert.equal(dimStyleTextPlacement({ ...draft, textMove: '9' }), 'custom');
  assert.equal(dimStyleApplyTextPlacement(draft, 'withLeader').textMove, '1');
  assert.equal(dimStyleApplyTextPlacement(draft, 'withoutLeader').textMove, '2');
  assert.equal(dimStyleApplyTextPlacement(draft, 'beside').textMove, '0');
  assert.deepEqual(DIM_STYLE_TEXT_PLACEMENT_OPTIONS.map(option => option.code), ['0', '1', '2']);

  assert.deepEqual(dimStyleAngularZeroSuppressionBits({ ...draft, angularZeroSuppression: '0' }),
    { leading: false, trailing: false });
  assert.deepEqual(dimStyleAngularZeroSuppressionBits({ ...draft, angularZeroSuppression: '1' }),
    { leading: true, trailing: false });
  assert.deepEqual(dimStyleAngularZeroSuppressionBits({ ...draft, angularZeroSuppression: '2' }),
    { leading: false, trailing: true });
  assert.deepEqual(dimStyleAngularZeroSuppressionBits({ ...draft, angularZeroSuppression: '3' }),
    { leading: true, trailing: true });
  assert.equal(dimStyleApplyAngularZeroSuppressionBit({ ...draft, angularZeroSuppression: '0' }, 'leading', true).angularZeroSuppression, '1');
  assert.equal(dimStyleApplyAngularZeroSuppressionBit({ ...draft, angularZeroSuppression: '1' }, 'trailing', true).angularZeroSuppression, '3');
  assert.equal(dimStyleApplyAngularZeroSuppressionBit({ ...draft, angularZeroSuppression: '3' }, 'leading', false).angularZeroSuppression, '2');
  assert.equal(dimStyleApplyAngularZeroSuppressionBit({ ...draft, angularZeroSuppression: '2' }, 'trailing', false).angularZeroSuppression, '0');
  assert.deepEqual(DIM_STYLE_ANGULAR_ZERO_SUPPRESSION_OPTIONS.map(option => option.bit), ['leading', 'trailing']);

  assert.equal(dimStyleTextFillColorEnabled({ ...draft, textFill: '2' }), true);
  assert.equal(dimStyleTextFillColorEnabled({ ...draft, textFill: '1' }), false);
  assert.equal(dimStyleTextFillColorEnabled({ ...draft, textFill: '0' }), false);
  assert.deepEqual(DIM_STYLE_TEXT_FILL_OPTIONS.map(option => option.value), ['0', '1', '2']);
  assert.deepEqual(DIM_STYLE_ANGULAR_UNIT_FORMAT_OPTIONS.map(option => option.value), ['0', '1', '2', '3']);
  assert.deepEqual(DIM_STYLE_TEXT_DIRECTION_OPTIONS.map(option => option.value), ['false', 'true']);
});

test('the twelve Batch A1 controls are real rows and no longer pending', () => {
  for (const field of A1_FIELDS) {
    assert.ok(DIM_STYLE_ALL_FIELDS.includes(field), field);
    assert.ok(DIM_STYLE_LAYOUT_FIELDS.includes(field), field);
    assert.ok(DIM_STYLE_FIELD_VARIABLES[field].startsWith('DIM'), field);
  }
  const pendingIds = DIM_STYLE_PENDING_ENTRIES.map(entry => entry.id);
  for (const gone of [
    'fixedLengthExt', 'fixedLengthExtLength', 'radiusJogAngle',
    'fillColor', 'viewDirection', 'suppressArrows', 'fitTextPlacement',
    'placeTextManually', 'angularUnitFormat', 'angularPrecision',
    'angularZeroLeading', 'angularZeroTrailing',
  ]) {
    assert.equal(pendingIds.includes(gone), false, `${gone} must no longer be pending`);
  }
  assert.equal(DIM_STYLE_PENDING_ENTRIES.length, 36);

  const extension = tabGroup('lines', 'extension_lines');
  assert.deepEqual(
    extension.entries.filter(entry => entry.kind === 'field').map(entry => entry.field).slice(-2),
    ['fixedLengthExt', 'fixedLengthExtLength'],
  );
  const radius = tabGroup('symbols', 'radius_jog');
  assert.equal(radius.entries.some(entry => entry.kind === 'field' && entry.field === 'radiusJogAngle'), true);
  const appearance = tabGroup('text', 'text_appearance');
  assert.ok(appearance.entries.some(entry => entry.kind === 'textFill'
    && entry.fields.includes('textFill') && entry.fields.includes('textFillColor')));
  const placement = tabGroup('text', 'text_placement');
  assert.ok(placement.entries.some(entry => entry.kind === 'field'
    && entry.field === 'textDirection' && entry.control === 'select'));
  const fitOptions = tabGroup('fit', 'fit_options');
  assert.ok(fitOptions.entries.some(entry => entry.kind === 'field' && entry.field === 'suppressOutsideArrows'));
  const fitPlacement = tabGroup('fit', 'fit_text_placement');
  assert.ok(fitPlacement.entries.some(entry => entry.kind === 'textPlacement'
    && entry.fields.includes('textMove')));
  const fineTuning = tabGroup('fit', 'fine_tuning');
  assert.ok(fineTuning.entries.some(entry => entry.kind === 'field' && entry.field === 'placeTextManually'));
  const angular = tabGroup('primaryUnits', 'angular_dimensions');
  assert.ok(angular.entries.some(entry => entry.kind === 'field'
    && entry.field === 'angularUnitFormat' && entry.control === 'select'));
  assert.ok(angular.entries.some(entry => entry.kind === 'field' && entry.field === 'angularDecimals'));
  const angularZero = tabGroup('primaryUnits', 'angular_zero_suppression');
  assert.ok(angularZero.entries.some(entry => entry.kind === 'angularZeroSuppression'
    && entry.fields.includes('angularZeroSuppression')));
});

test('modify dialog sources and en/zh catalogs expose the A1 controls, notes and options', async () => {
  const modify = await readModule('components/DimensionStyleModify.tsx');
  for (const needle of [
    'DIM_STYLE_TEXT_FILL_OPTIONS',
    'DIM_STYLE_TEXT_PLACEMENT_OPTIONS',
    'DIM_STYLE_ANGULAR_ZERO_SUPPRESSION_OPTIONS',
    'dimStyleApplyTextPlacement',
    'dimStyleApplyAngularZeroSuppressionBit',
    'dimStyleTextFillColorEnabled',
    'data-control="textFill"',
    'data-control="textPlacement"',
    'data-control="angularZeroSuppression"',
    "entry.kind === 'textFill'",
    "entry.kind === 'textPlacement'",
    "entry.kind === 'angularZeroSuppression'",
    'data-mapping-note={entry.field}',
  ]) {
    assert.ok(modify.includes(needle), needle);
  }
  for (const field of A1_FIELDS) {
    const labelKey = dimStyleFieldLabelKey(field);
    const descriptionKey = dimStyleFieldDescriptionKey(field);
    for (const key of [labelKey, descriptionKey]) {
      assert.ok(en[key]?.trim().length > 0, `en:${key}`);
      assert.ok(zh[key]?.trim().length > 0, `zh:${key}`);
    }
  }
  const optionKeys = [
    ...DIM_STYLE_ANGULAR_UNIT_FORMAT_OPTIONS.map(option => option.labelKey),
    ...DIM_STYLE_TEXT_DIRECTION_OPTIONS.map(option => option.labelKey),
    ...DIM_STYLE_TEXT_FILL_OPTIONS.map(option => option.labelKey),
    ...DIM_STYLE_TEXT_PLACEMENT_OPTIONS.map(option => option.labelKey),
    ...DIM_STYLE_ANGULAR_ZERO_SUPPRESSION_OPTIONS.map(option => option.labelKey),
    'dim_style.fill.label', 'dim_style.fill.color_label',
    'dim_style.text_placement.custom', 'dim_style.error.radius_jog_angle_range',
    'dim_style.note.fixedLengthExt', 'dim_style.note.radiusJogAngle',
    'dim_style.note.textFill', 'dim_style.note.textDirection',
    'dim_style.note.suppressOutsideArrows', 'dim_style.note.textPlacement',
    'dim_style.note.placeTextManually', 'dim_style.note.angularUnits',
  ];
  for (const key of optionKeys) {
    assert.ok(en[key]?.trim().length > 0, `en:${key}`);
    assert.ok(zh[key]?.trim().length > 0, `zh:${key}`);
    assert.equal(/AutoCAD|2024/.test(en[key]), false, `en:${key}`);
    assert.equal(/AutoCAD|2024/.test(zh[key]), false, `zh:${key}`);
  }
});
