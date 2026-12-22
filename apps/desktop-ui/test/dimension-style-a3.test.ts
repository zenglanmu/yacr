// DimStyle Batch A3 (minor 75): Annotative, extension-line linetypes, sub-unit
// factors/suffixes and the derived scale-for-dimension-features controls.
// Covers optional/strict status parsing, old-host defaults, the annotative ↔
// DIMSCALE linkage, modify-plan assignments, layout pending reduction and the
// bilingual catalogs.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import { parseCadStatus } from '../src/cad/cad-status.ts';
import { dimStylesOf } from '../src/cad/cad-status-shape.ts';
import { isDimStyleStatus } from '../src/cad/cad-status-parse-dim-style.ts';
import {
  DIM_STYLE_ALL_FIELDS,
  DIM_STYLE_FIELD_VARIABLES,
  dimStyleDraft,
  dimStyleFieldDescriptionKey,
  dimStyleFieldErrorKey,
  dimStyleFieldInputMode,
  dimStyleFieldKind,
  dimStyleFieldLabelKey,
  dimStyleModifyCommand,
  dimStyleModifyPlan,
} from '../src/properties/dimension-style.ts';
import {
  dimStyleAnnotativeEnabled,
  dimStyleApplyAnnotative,
  dimStyleApplyScale,
  dimStyleApplyScaleMode,
  dimStyleScaleLocked,
  dimStyleScaleMode,
  dimStyleScaleToLayout,
  resolveDimStyleStatus,
} from '../src/properties/dimension-style-a3.ts';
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

const baseStatus = {
  documentLabel: 'plan.dwg', entityCount: 1, loading: false, importProgress: null,
  error: null, canOpen: true, canNew: true, gridEnabled: true, snapGridEnabled: false,
  snapSpacing: 10, orthoEnabled: false, iblEnabled: false, canSave: true, canPlot: true,
  canFit: true, backend: null, adapter: null, camera: null, importCount: 0, frameCount: 0,
  cursorWorld: null,
  selection: { count: 0, empty: true, rows: [], mixedKeys: [] },
};

const A3_FIELDS = [
  'annotative', 'extLineLinetype1', 'extLineLinetype2',
  'subUnitsFactor', 'subUnitSuffix', 'altSubUnitsFactor', 'altSubUnitSuffix',
] as const;

function tabGroup(tabId: string, groupId: string) {
  const tab = DIM_STYLE_TAB_LAYOUT.find(candidate => candidate.id === tabId);
  return tab?.groups.find(group => group.id === groupId);
}

test('Batch A3 status fields are optional for an older host and strictly validated when present', () => {
  assert.equal(isDimStyleStatus(baseRow), true, 'old host row without A3 fields parses');
  const full = {
    ...baseRow,
    annotative: true,
    extLineLinetype1: 'DASHED',
    extLineLinetype2: 'ByLayer',
    subUnitsFactor: 50,
    subUnitSuffix: ' mm',
    altSubUnitsFactor: 25,
    altSubUnitSuffix: 'in',
  };
  assert.equal(isDimStyleStatus(full), true, 'new host row with every A3 field parses');
  for (const boundary of [
    { annotative: false }, { subUnitsFactor: 0.001 }, { altSubUnitsFactor: 1000000 },
    { subUnitSuffix: '' }, { altSubUnitSuffix: '' },
  ]) {
    assert.equal(isDimStyleStatus({ ...baseRow, ...boundary }), true, JSON.stringify(boundary));
  }
  for (const [field, value] of [
    ['annotative', 'yes'], ['annotative', 1],
    ['extLineLinetype1', 1], ['extLineLinetype2', null],
    ['subUnitsFactor', 0], ['subUnitsFactor', -1], ['subUnitsFactor', '100'],
    ['subUnitSuffix', 5],
    ['altSubUnitsFactor', 0], ['altSubUnitsFactor', Number.POSITIVE_INFINITY],
    ['altSubUnitSuffix', false],
  ] as const) {
    assert.equal(
      isDimStyleStatus({ ...baseRow, [field]: value }),
      false,
      `${field}=${JSON.stringify(value)} must be refused`,
    );
  }
  assert.throws(
    () => parseCadStatus({ ...baseStatus, dimStyles: [{ ...baseRow, annotative: 'yes' }] }),
    /CAD_STATUS_INVALID/,
  );
  const parsed = parseCadStatus({ ...baseStatus, dimStyles: [full] });
  assert.equal(dimStylesOf(parsed).length, 1);
  const draft = dimStyleDraft(dimStylesOf(parsed)[0]);
  assert.deepEqual(
    A3_FIELDS.map(field => draft[field]),
    ['true', 'DASHED', 'ByLayer', '50', ' mm', '25', 'in'],
  );
});

test('old host omission and malformed values resolve to the documented defaults without extra writes', () => {
  const parsed = parseCadStatus({ ...baseStatus, dimStyles: [baseRow] });
  const legacyDraft = dimStyleDraft(dimStylesOf(parsed)[0]);
  assert.deepEqual(
    A3_FIELDS.map(field => legacyDraft[field]),
    ['false', 'ByBlock', 'ByBlock', '100', '', '100', ''],
  );
  assert.deepEqual(
    dimStyleModifyPlan(baseRow, legacyDraft),
    { assignments: [], errorKey: null, changed: false },
    'opening an older-host row emits no A3 assignments',
  );

  const malformed = {
    ...baseRow,
    annotative: 'yes',
    extLineLinetype1: 3,
    extLineLinetype2: null,
    subUnitsFactor: 0,
    subUnitSuffix: 7,
    altSubUnitsFactor: -5,
    altSubUnitSuffix: false,
  };
  const resolved = resolveDimStyleStatus(malformed);
  assert.equal(resolved.annotative, false);
  assert.equal(resolved.extLineLinetype1, 'ByBlock');
  assert.equal(resolved.extLineLinetype2, 'ByBlock');
  assert.equal(resolved.subUnitsFactor, 100);
  assert.equal(resolved.subUnitSuffix, '');
  assert.equal(resolved.altSubUnitsFactor, 100);
  assert.equal(resolved.altSubUnitSuffix, '');
  const resolvedDraft = dimStyleDraft(malformed);
  assert.deepEqual(
    A3_FIELDS.map(field => resolvedDraft[field]),
    ['false', 'ByBlock', 'ByBlock', '100', '', '100', ''],
  );
  assert.deepEqual(
    dimStyleModifyPlan(malformed, resolvedDraft),
    { assignments: [], errorKey: null, changed: false },
    'a malformed row resolved to defaults does not rewrite them',
  );
});

test('the A3 controls are real rows and only four unmodeled controls stay pending', () => {
  assert.deepEqual(
    A3_FIELDS.map(field => DIM_STYLE_FIELD_VARIABLES[field]),
    ['DIMANNO', 'DIMLTEX1', 'DIMLTEX2', 'DIMTMZF', 'DIMTMZS', 'DIMALTMZF', 'DIMALTMZS'],
  );
  for (const field of A3_FIELDS) {
    assert.ok(DIM_STYLE_ALL_FIELDS.includes(field), field);
    assert.ok(DIM_STYLE_LAYOUT_FIELDS.includes(field), field);
    assert.match(DIM_STYLE_FIELD_VARIABLES[field], /^DIM/);
  }
  assert.equal(DIM_STYLE_LAYOUT_FIELDS.length, 77);
  assert.deepEqual(
    DIM_STYLE_PENDING_ENTRIES.map(entry => entry.id),
    ['breakSize', 'linearJogHeight', 'altPlacement', 'toleranceAlignment'],
  );
  for (const entry of DIM_STYLE_PENDING_ENTRIES) {
    assert.equal(entry.variable, undefined, `${entry.id} has no documented variable`);
    assert.ok(en[entry.labelKey]?.trim().length > 0, `en:${entry.labelKey}`);
    assert.ok(zh[entry.labelKey]?.trim().length > 0, `zh:${entry.labelKey}`);
  }

  const extension = tabGroup('lines', 'extension_lines');
  assert.ok(extension);
  for (const field of ['extLineLinetype1', 'extLineLinetype2']) {
    const entry = extension.entries.find(candidate => candidate.kind === 'field' && candidate.field === field);
    assert.ok(entry, field);
    assert.equal(entry.kind === 'field' ? entry.control : null, 'select');
    assert.equal(entry.kind === 'field' ? entry.optionSource : null, 'linetype');
  }
  const zero = tabGroup('primaryUnits', 'zero_suppression');
  assert.ok(zero);
  assert.ok(zero.entries.some(entry => entry.kind === 'field' && entry.field === 'subUnitsFactor'));
  assert.ok(zero.entries.some(entry => entry.kind === 'field' && entry.field === 'subUnitSuffix'));
  assert.equal(zero.entries.some(entry => entry.kind === 'pending'), false);
  const altZero = tabGroup('alternateUnits', 'alternate_zero_suppression');
  assert.ok(altZero);
  assert.ok(altZero.entries.some(entry => entry.kind === 'field'
    && entry.field === 'altSubUnitsFactor' && entry.disabledWhen === 'altOff'));
  assert.ok(altZero.entries.some(entry => entry.kind === 'field'
    && entry.field === 'altSubUnitSuffix' && entry.disabledWhen === 'altOff'));
  const scale = tabGroup('fit', 'dimension_feature_scale');
  assert.ok(scale);
  assert.deepEqual(scale.entries.map(entry => entry.kind), ['scaleForFeatures']);
  const scaleEntry = scale.entries[0];
  assert.deepEqual([...scaleEntry.fields], ['annotative', 'scale']);

  assert.equal(dimStyleFieldKind('extLineLinetype1'), 'select');
  assert.equal(dimStyleFieldKind('extLineLinetype2'), 'select');
  assert.equal(dimStyleFieldKind('subUnitSuffix'), 'text');
  assert.equal(dimStyleFieldKind('altSubUnitSuffix'), 'text');
  assert.equal(dimStyleFieldKind('annotative'), 'boolean');
  assert.equal(dimStyleFieldInputMode('subUnitSuffix'), 'text');
  assert.equal(dimStyleFieldInputMode('subUnitsFactor'), 'decimal');
});

test('annotative and scale-to-layout drive DIMSCALE zero', () => {
  const draft = dimStyleDraft(baseRow);
  assert.equal(dimStyleAnnotativeEnabled(draft), false);
  assert.equal(dimStyleScaleToLayout(draft), false);
  assert.equal(dimStyleScaleMode(draft), 'overall');
  assert.equal(dimStyleScaleLocked(draft), false);

  const layoutOnly = dimStyleApplyScaleMode({ ...draft, scale: '2' }, 'layout');
  assert.equal(layoutOnly.scale, '0');
  assert.equal(layoutOnly.annotative, 'false', 'DIMSCALE 0 does not turn Annotative on');
  assert.equal(dimStyleScaleToLayout(layoutOnly), true);
  assert.equal(dimStyleScaleMode(layoutOnly), 'layout');
  assert.deepEqual(
    dimStyleModifyPlan(baseRow, layoutOnly).assignments,
    [['DIMSCALE', '0']],
  );

  const overall = dimStyleApplyScaleMode({ ...draft, scale: '0' }, 'overall');
  assert.equal(overall.scale, '1');
  assert.equal(dimStyleApplyScaleMode({ ...draft, scale: '2.5' }, 'overall').scale, '2.5');

  const on = dimStyleApplyAnnotative(draft, true);
  assert.equal(on.annotative, 'true');
  assert.equal(on.scale, '0');
  assert.equal(dimStyleAnnotativeEnabled(on), true);
  assert.equal(dimStyleScaleToLayout(on), true);
  assert.equal(dimStyleScaleLocked(on), true);
  assert.equal(dimStyleApplyScaleMode(on, 'overall').scale, '0', 'Annotative locks the scale');
  assert.equal(dimStyleApplyScale(on, '3').scale, '0', 'Annotative locks the scale input');
  const onPlan = dimStyleModifyPlan(baseRow, on);
  assert.equal(onPlan.errorKey, null);
  assert.deepEqual(onPlan.assignments, [['DIMSCALE', '0'], ['DIMANNO', 'ON']]);
  assert.equal(
    dimStyleModifyCommand('Standard', onPlan.assignments),
    'DIMSTYLE MODIFY Standard DIMSCALE 0 DIMANNO ON',
  );

  const off = dimStyleApplyAnnotative(on, false);
  assert.equal(off.annotative, 'false');
  assert.equal(off.scale, '1');
  assert.equal(dimStyleApplyAnnotative({ ...draft, scale: '4' }, false).scale, '4');
  assert.equal(dimStyleApplyScale(draft, '7').scale, '7');

  const styleOn = { ...baseRow, annotative: true, scale: 0 };
  const offPlan = dimStyleModifyPlan(styleOn, dimStyleApplyAnnotative(dimStyleDraft(styleOn), false));
  assert.equal(offPlan.errorKey, null);
  assert.deepEqual(offPlan.assignments, [['DIMSCALE', '1'], ['DIMANNO', 'OFF']]);

  const styleZero = { ...baseRow, scale: 0 };
  const annotOnly = dimStyleModifyPlan(styleZero, dimStyleApplyAnnotative(dimStyleDraft(styleZero), true));
  assert.deepEqual(annotOnly.assignments, [['DIMANNO', 'ON']],
    'a stored scale of 0 needs only DIMANNO ON');

  const bad = dimStyleModifyPlan(baseRow, { ...draft, annotative: 'true', scale: '2' });
  assert.equal(bad.errorKey, 'dim_style.error.annotative_scale');
  assert.equal(bad.changed, false);
  assert.deepEqual(bad.assignments, []);
  assert.equal(dimStyleFieldErrorKey('scale', '0'), null);
  assert.equal(dimStyleFieldErrorKey('scale', '-2'), 'dim_style.error.nonnegative');
});

test('batch A3 modify plan emits DIMANNO DIMLTEX1/2 DIMTMZF/ZS DIMALTMZF/ZS only when changed', () => {
  const draft = dimStyleDraft(baseRow);
  const changed = {
    ...draft,
    extLineLinetype1: 'DASHED',
    extLineLinetype2: 'ByLayer',
    subUnitsFactor: '50',
    subUnitSuffix: ' mm',
    altSubUnitsFactor: '25',
    altSubUnitSuffix: 'in',
  };
  const plan = dimStyleModifyPlan(baseRow, changed);
  assert.equal(plan.errorKey, null);
  assert.equal(plan.changed, true);
  assert.deepEqual(plan.assignments, [
    ['DIMTMZF', '50'],
    ['DIMALTMZF', '25'],
    ['DIMLTEX1', 'DASHED'],
    ['DIMLTEX2', 'ByLayer'],
    ['DIMTMZS', '" mm"'],
    ['DIMALTMZS', 'in'],
  ]);
  assert.equal(
    dimStyleModifyCommand('Standard', plan.assignments),
    'DIMSTYLE MODIFY Standard DIMTMZF 50 DIMALTMZF 25 DIMLTEX1 DASHED ' +
      'DIMLTEX2 ByLayer DIMTMZS " mm" DIMALTMZS in',
  );

  const explicitDefaults = {
    ...baseRow,
    annotative: false,
    extLineLinetype1: 'ByBlock',
    extLineLinetype2: 'ByBlock',
    subUnitsFactor: 100,
    subUnitSuffix: '',
    altSubUnitsFactor: 100,
    altSubUnitSuffix: '',
  };
  assert.deepEqual(
    dimStyleModifyPlan(explicitDefaults, dimStyleDraft(explicitDefaults)),
    { assignments: [], errorKey: null, changed: false },
  );

  const clearing = dimStyleModifyPlan(
    { ...baseRow, subUnitSuffix: 'mm', altSubUnitSuffix: 'in' },
    { ...draft, subUnitSuffix: '', altSubUnitSuffix: '' },
  );
  assert.equal(clearing.errorKey, null);
  assert.deepEqual(clearing.assignments, [['DIMTMZS', '""'], ['DIMALTMZS', '""']]);

  for (const [field, value, key] of [
    ['subUnitsFactor', '0', 'dim_style.error.positive'],
    ['subUnitsFactor', 'abc', 'dim_style.error.number'],
    ['altSubUnitsFactor', '-1', 'dim_style.error.positive'],
    ['subUnitSuffix', 'a"b', 'dim_style.error.value'],
    ['altSubUnitSuffix', 'a\nb', 'dim_style.error.value'],
    ['extLineLinetype1', '', 'dim_style.error.value'],
    ['extLineLinetype2', 'a"b', 'dim_style.error.value'],
    ['annotative', 'maybe', 'dim_style.error.value'],
  ] as const) {
    assert.equal(dimStyleFieldErrorKey(field, value), key, `${field}=${JSON.stringify(value)}`);
    const bad = dimStyleModifyPlan(baseRow, { ...draft, [field]: value });
    assert.equal(bad.errorKey, key, `${field}=${JSON.stringify(value)} plan`);
    assert.equal(bad.changed, false);
    assert.deepEqual(bad.assignments, []);
  }
});

test('batch A3 labels, errors and modify sources are bilingual and neutral', async () => {
  for (const field of A3_FIELDS) {
    for (const key of [dimStyleFieldLabelKey(field), dimStyleFieldDescriptionKey(field)]) {
      assert.ok(en[key]?.trim().length > 0, `en:${key}`);
      assert.ok(zh[key]?.trim().length > 0, `zh:${key}`);
      assert.equal(/AutoCAD|2024|not model|未建模|this build|pending/i.test(en[key]), false, `en:${key}`);
      assert.equal(/AutoCAD|2024|not model|未建模|本构建|pending/i.test(zh[key]), false, `zh:${key}`);
    }
  }
  for (const key of ['dim_style.scale.layout', 'dim_style.error.annotative_scale']) {
    assert.ok(en[key]?.trim().length > 0, `en:${key}`);
    assert.ok(zh[key]?.trim().length > 0, `zh:${key}`);
    assert.equal(/AutoCAD|2024/.test(en[key]), false, `en:${key}`);
    assert.equal(/AutoCAD|2024/.test(zh[key]), false, `zh:${key}`);
  }
  assert.equal(en['dim_style.field.annotative'], 'Annotative');
  assert.equal(zh['dim_style.field.annotative'], '注释性');
  assert.equal(en['dim_style.scale.layout'], 'Scale dimensions to layout');
  assert.equal(zh['dim_style.scale.layout'], '将标注缩放到布局');

  const modify = await readModule('components/DimensionStyleModify.tsx');
  const modifyA3 = await readModule('components/DimensionStyleModifyA3.tsx');
  const layout = await readModule('properties/dimension-style-layout.ts');
  for (const source of [modify, modifyA3, layout]) {
    assert.equal(/[\u3400-\u9fff\uf900-\ufaff]/.test(source), false, 'no hardcoded CJK');
    assert.equal(/AutoCAD|2024/.test(source), false, 'no reference product name');
  }
  for (const needle of [
    "import { DimensionStyleModifyScale } from './DimensionStyleModifyA3.tsx';",
    "entry.kind === 'scaleForFeatures'",
    'data-pending="true"',
  ]) assert.ok(modify.includes(needle), needle);
  for (const needle of [
    'data-control="scaleForFeatures"',
    'dimStyleAnnotativeEnabled',
    'dimStyleApplyAnnotative',
    'dimStyleApplyScaleMode',
    'dimStyleApplyScale',
    'dimStyleScaleToLayout',
    'id="dim-style-annotative"',
    'id="dim-style-scale-layout"',
    'id="dim-style-scale-overall"',
    'id="dim-style-scale"',
    "t('dim_style.scale.layout')",
    "t('dim_style.field.annotative')",
    "aria-label={t('dim_style.field.scale')}",
    'disabled={scaleLocked}',
    'const scaleLocked = disabled || annotative;',
    'checked={annotative}',
  ]) assert.ok(modifyA3.includes(needle), needle);
  for (const needle of [
    "selectField('extLineLinetype1', 'linetype')",
    "selectField('extLineLinetype2', 'linetype')",
    "field('subUnitsFactor')",
    "field('subUnitSuffix')",
    "field('altSubUnitsFactor', undefined, 'altOff')",
    "field('altSubUnitSuffix', undefined, 'altOff')",
    "kind: 'scaleForFeatures'",
    "pending('breakSize', 'dim_style.pending.break_size', 'input', { reference: '0.1250' })",
  ]) assert.ok(layout.includes(needle), needle);
});
