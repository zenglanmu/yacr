// The Model Info Units page: real document values only, the shared UNITS draft
// and command plan, disabled controls with no backing command, and the measured
// stylesheet. Pure Node checks: the helpers are imported directly and the React
// component is asserted as text (no DOM, no build).
import test from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { readCatalog, readModule } from './helpers.ts';
import {
  ANGLE_FORMAT_TOKENS,
  DIRECTION_PRESETS,
  LENGTH_FORMAT_TOKENS,
  LENGTH_UNIT_TOKENS,
  PRECISION_OPTIONS,
  unitsDraft,
} from '../src/cad/units-dialog.ts';
import {
  MODEL_INFO_ANGLE_FORMAT_OPTIONS,
  MODEL_INFO_DIRECTION_OPTIONS,
  MODEL_INFO_LENGTH_FORMAT_OPTIONS,
  MODEL_INFO_LENGTH_UNIT_OPTIONS,
  MODEL_INFO_PRECISION_OPTIONS,
  modelInfoUnitsApplyDisabled,
  modelInfoUnitsDraft,
  modelInfoUnitsEditable,
  modelInfoUnitsPlan,
} from '../src/domains/concept/model-info-units.ts';

const FIXTURE = new URL('./fixtures/concept-model-info-units.json', import.meta.url);
const BANNED = /SketchUp|Trimble|2026|2027|未建模|尚未实现|not implemented|\bpending\b|\bADR\b|\bcontract\b|\bstub\b/i;

async function fixture() {
  return JSON.parse(await readFile(FIXTURE, 'utf8'));
}

const base = {
  lengthUnit: 'mm',
  lengthFormat: 'decimal',
  lengthPrecision: 4,
  angleFormat: 'decimal_degrees',
  anglePrecision: 1,
  angleBaseDegrees: 0,
  angleClockwise: false,
};

test('the Units options expose exactly the real document tokens', () => {
  assert.deepEqual(MODEL_INFO_LENGTH_UNIT_OPTIONS.map(option => option.token), LENGTH_UNIT_TOKENS);
  assert.deepEqual(
    MODEL_INFO_LENGTH_FORMAT_OPTIONS.map(option => option.token),
    LENGTH_FORMAT_TOKENS,
  );
  assert.deepEqual(
    MODEL_INFO_ANGLE_FORMAT_OPTIONS.map(option => option.token),
    ANGLE_FORMAT_TOKENS,
  );
  assert.deepEqual(MODEL_INFO_PRECISION_OPTIONS, PRECISION_OPTIONS);
  assert.deepEqual(
    MODEL_INFO_DIRECTION_OPTIONS.map(option => option.token),
    DIRECTION_PRESETS,
  );
  // No invented unit or format beyond the host token lists.
  assert.equal(MODEL_INFO_LENGTH_UNIT_OPTIONS.some(option => option.token === 'km'), false);
  assert.equal(MODEL_INFO_LENGTH_FORMAT_OPTIONS.some(option => option.token === 'radians'), false);
  assert.equal(MODEL_INFO_PRECISION_OPTIONS.some(value => value < 0 || value > 8), false);
  for (const option of [
    ...MODEL_INFO_LENGTH_UNIT_OPTIONS,
    ...MODEL_INFO_LENGTH_FORMAT_OPTIONS,
    ...MODEL_INFO_ANGLE_FORMAT_OPTIONS,
    ...MODEL_INFO_DIRECTION_OPTIONS,
  ]) {
    assert.equal(typeof option.labelKey, 'string');
    assert.ok(option.labelKey.length > 0);
  }
});

test('the Units page seeds the shared draft and writes only changed UNITS fields', () => {
  const draft = modelInfoUnitsDraft(base);
  assert.deepEqual(draft, unitsDraft(base));
  assert.deepEqual(
    modelInfoUnitsPlan(base, draft),
    { commands: [], errorKey: null, changed: false },
  );

  // Only the changed field emits a command; the direction preset stays real.
  assert.deepEqual(
    modelInfoUnitsPlan(base, { ...draft, lengthFormat: 'architectural' }),
    { commands: ['UNITS LENGTH architectural'], errorKey: null, changed: true },
  );
  assert.deepEqual(
    modelInfoUnitsPlan(base, { ...draft, anglePrecision: '3' }),
    { commands: ['UNITS ANGLE decimal 3'], errorKey: null, changed: true },
  );
  assert.deepEqual(
    modelInfoUnitsPlan(base, { ...draft, directionPreset: 'south' }),
    { commands: ['UNITS ANGLE DIRECTION south CCW'], errorKey: null, changed: true },
  );
  assert.deepEqual(
    modelInfoUnitsPlan(base, { ...draft, angleClockwise: true }),
    { commands: ['UNITS ANGLE DIRECTION east CW'], errorKey: null, changed: true },
  );

  // Every field in one draft: stable order length, length format, angle,
  // then base direction + clockwise sense.
  assert.deepEqual(
    modelInfoUnitsPlan(base, {
      ...draft,
      lengthUnit: 'cm',
      lengthPrecision: '3',
      lengthFormat: 'engineering',
      angleFormat: 'degrees_minutes_seconds',
      anglePrecision: '2',
      directionPreset: 'north',
      angleClockwise: true,
    }),
    {
      commands: [
        'UNITS cm 3',
        'UNITS LENGTH engineering',
        'UNITS ANGLE dms 2',
        'UNITS ANGLE DIRECTION north CW',
      ],
      errorKey: null,
      changed: true,
    },
  );

  // An existing Other base angle seeds its degrees and emits no command.
  const rotated = { ...base, angleBaseDegrees: 45.5 };
  const rotatedDraft = modelInfoUnitsDraft(rotated);
  assert.equal(rotatedDraft.directionPreset, 'other');
  assert.equal(rotatedDraft.directionDegrees, '45.5');
  assert.deepEqual(modelInfoUnitsPlan(rotated, rotatedDraft), {
    commands: [], errorKey: null, changed: false,
  });
  assert.deepEqual(
    modelInfoUnitsPlan(rotated, { ...rotatedDraft, directionDegrees: '30' }),
    { commands: ['UNITS ANGLE DIRECTION other 30 CCW'], errorKey: null, changed: true },
  );
});

test('missing units, invalid drafts and an unset length unit stay honest', () => {
  assert.equal(modelInfoUnitsDraft(null), null);
  assert.equal(modelInfoUnitsDraft(undefined), null);
  assert.equal(modelInfoUnitsPlan(null, null), null);
  assert.equal(modelInfoUnitsPlan(base, null), null);

  const draft = modelInfoUnitsDraft(base);
  const badPrecision = modelInfoUnitsPlan(base, { ...draft, lengthPrecision: '9' });
  assert.equal(badPrecision.errorKey, 'units_dialog.error.precision');
  assert.equal(badPrecision.changed, false);
  assert.deepEqual(badPrecision.commands, []);
  const badAngle = modelInfoUnitsPlan(
    base,
    { ...draft, directionPreset: 'other', directionDegrees: 'abc' },
  );
  assert.equal(badAngle.errorKey, 'units_dialog.error.base_angle');
  assert.equal(badAngle.changed, false);

  const legacy = { ...base };
  delete legacy.lengthUnit;
  const legacyDraft = modelInfoUnitsDraft(legacy);
  assert.equal(legacyDraft.lengthUnit, '');
  assert.equal(
    modelInfoUnitsPlan(legacy, { ...legacyDraft, lengthPrecision: '2' }).errorKey,
    'units_dialog.error.unit_required',
  );
  assert.deepEqual(
    modelInfoUnitsPlan(legacy, { ...legacyDraft, lengthUnit: 'm', lengthPrecision: '2' }),
    { commands: ['UNITS m 2'], errorKey: null, changed: true },
  );
  assert.deepEqual(
    modelInfoUnitsPlan(legacy, { ...legacyDraft, lengthFormat: 'scientific' }),
    { commands: ['UNITS LENGTH scientific'], errorKey: null, changed: true },
  );
});

test('the editable gate and Apply disable without a document, units or changes', () => {
  assert.equal(modelInfoUnitsEditable(true, base), true);
  assert.equal(modelInfoUnitsEditable(false, base), false);
  assert.equal(modelInfoUnitsEditable(true, null), false);
  assert.equal(modelInfoUnitsEditable(true, undefined), false);

  const unchanged = { commands: [], errorKey: null, changed: false };
  const changed = { commands: ['UNITS LENGTH decimal'], errorKey: null, changed: true };
  const invalid = { commands: [], errorKey: 'units_dialog.error.precision', changed: false };
  assert.equal(modelInfoUnitsApplyDisabled(true, unchanged, false), true);
  assert.equal(modelInfoUnitsApplyDisabled(true, changed, false), false);
  assert.equal(modelInfoUnitsApplyDisabled(true, changed, true), true, 'busy disables Apply');
  assert.equal(modelInfoUnitsApplyDisabled(true, invalid, false), true);
  assert.equal(modelInfoUnitsApplyDisabled(false, changed, false), true);
  assert.equal(modelInfoUnitsApplyDisabled(true, null, false), true);
});

test('the Units page edits through the shared shell submit funnel, never a fake write', async () => {
  const dialog = await readModule('domains/concept/ConceptModelInfoDialog.tsx');
  const page = await readModule('domains/concept/ConceptModelInfoUnitsPage.tsx');
  const helper = await readModule('domains/concept/model-info-units.ts');
  assert.ok(helper.includes('unitsDialogPlan('), 'the real UNITS plan is reused');
  assert.ok(helper.includes('unitsDraft('), 'the real UNITS draft is reused');
  assert.ok(dialog.includes("import { unitsDraft } from '../../cad/units-dialog.ts';"));
  assert.ok(dialog.includes('modelInfoUnitsPlan(units, activeDraft)'));
  assert.ok(dialog.includes('modelInfoUnitsDraft(units)'));
  assert.ok(dialog.includes('for (const line of plan.commands) await shell.submitCommand(line);'));
  assert.ok(dialog.includes("t('units_dialog.error.failed'"));
  assert.ok(dialog.includes('if (!plan || plan.errorKey !== null || !plan.changed || busy) return;'));
  assert.ok(dialog.includes('setDraft(null)'));
  assert.ok(page.includes('role="alert"'));
  assert.ok(page.includes('onClick={() => { void onApply(); }}'));
  assert.equal(page.includes('submitCommand'), false, 'the display page only calls the callback');
  const unitsStart = dialog.indexOf('function UnitsPage');
  const unitsEnd = dialog.indexOf('function renderPage');
  assert.ok(unitsStart >= 0 && unitsEnd > unitsStart);
  assert.equal(
    dialog.slice(unitsStart, unitsEnd).includes('runCommand('),
    false,
    'the Units page uses the awaiting submit funnel',
  );
  assert.equal(dialog.includes('modelInfoUnits(status)'), false, 'the read-only rows are gone');
  assert.equal(dialog.includes('units.formatRows'), false);
  assert.equal(dialog.includes('createPortal'), false);
  assert.equal(/[\u3400-\u9fff\uf900-\ufaff]/.test(dialog), false, 'no hardcoded CJK');
  assert.equal(/[\u3400-\u9fff\uf900-\ufaff]/.test(page), false, 'no hardcoded CJK');
});

test('the Units page stays disabled without a document or real units block', async () => {
  const dialog = await readModule('domains/concept/ConceptModelInfoDialog.tsx');
  const page = await readModule('domains/concept/ConceptModelInfoUnitsPage.tsx');
  assert.ok(dialog.includes("const hasDocument = Boolean(shell.status?.documentLabel) && !shell.status?.loading;"));
  assert.ok(dialog.includes('const disabled = busy || !editable || activeDraft === null;'));
  assert.ok(dialog.includes('const applyDisabled = modelInfoUnitsApplyDisabled(editable, plan, busy);'));
  assert.ok(dialog.includes('modelInfoUnitsEditable(hasDocument, units)'));
  assert.ok(dialog.includes("t('units_dialog.no_document')"));
  assert.ok(dialog.includes("t('concept.model_info.units.unavailable')"));
  assert.ok(page.includes('disabled={applyDisabled}'));
  assert.ok(page.includes('disabled={disabled}'));
  assert.ok(dialog.includes("t('concept.model_info.units.apply_no_changes')"));
  assert.ok(page.includes('aria-busy={busy || undefined}'));
  assert.equal(page.includes('options={lengthFormatOptions}'), true);

  const areaStart = page.indexOf('labelKey="concept.model_info.units.area"');
  const areaEnd = page.indexOf('/>', areaStart);
  const area = page.slice(areaStart, areaEnd);
  assert.ok(areaStart >= 0 && areaEnd > areaStart);
  assert.ok(area.includes('value=""'), 'Area shows no invented value');
  assert.ok(area.includes('options={unavailableOptions}'));
  assert.ok(area.includes('disabled'));
  assert.ok(area.includes('title={unavailableTitle}'));
  const volumeStart = page.indexOf('labelKey="concept.model_info.units.volume"');
  const volumeEnd = page.indexOf('/>', volumeStart);
  const volume = page.slice(volumeStart, volumeEnd);
  assert.ok(volume.includes('value=""'), 'Volume shows no invented value');
  assert.ok(volume.includes('disabled'));
  assert.ok(page.includes('concept.model_info.units.enable_length_snapping'));
  assert.ok(page.includes('concept.model_info.units.enable_angle_snapping'));
  assert.ok(page.includes('concept.model_info.units.display_units_format'));
  assert.ok(page.includes('concept.model_info.units.force_display_zero'));
  assert.ok(dialog.includes("'concept.model_info.units.length_unit_unset'"));
});

test('every Units catalog key exists in both locales without development copy', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  const zhKeys = Object.keys(zh).filter(key => key.startsWith('concept.model_info.')).sort();
  const enKeys = Object.keys(en).filter(key => key.startsWith('concept.model_info.')).sort();
  assert.deepEqual(zhKeys, enKeys);
  const added = [
    'concept.model_info.units.area',
    'concept.model_info.units.volume',
    'concept.model_info.units.length_unit_unset',
    'concept.model_info.units.display_units_format',
    'concept.model_info.units.force_display_zero',
    'concept.model_info.units.apply',
    'concept.model_info.units.apply_no_changes',
    'concept.model_info.units.apply_note',
  ];
  for (const key of added) {
    for (const [locale, catalog] of [['zh-CN', zh], ['en', en]]) {
      assert.equal(typeof catalog[key], 'string', `${locale} is missing ${key}`);
      assert.ok(catalog[key].trim().length > 0, `${locale} ${key} is empty`);
      assert.doesNotMatch(catalog[key], BANNED, `${locale} ${key} uses development wording`);
    }
  }
  for (const option of [
    ...MODEL_INFO_LENGTH_UNIT_OPTIONS,
    ...MODEL_INFO_LENGTH_FORMAT_OPTIONS,
    ...MODEL_INFO_ANGLE_FORMAT_OPTIONS,
    ...MODEL_INFO_DIRECTION_OPTIONS,
  ]) {
    assert.equal(typeof zh[option.labelKey], 'string', `zh-CN is missing ${option.labelKey}`);
    assert.equal(typeof en[option.labelKey], 'string', `en is missing ${option.labelKey}`);
  }
  for (const key of [
    'units_dialog.value_unknown',
    'units_dialog.direction_degrees',
    'units_dialog.clockwise',
    'units_dialog.error.failed',
    'units_dialog.error.precision',
    'units_dialog.error.base_angle',
    'units_dialog.error.unit_required',
  ]) {
    assert.equal(typeof zh[key], 'string', `zh-CN is missing ${key}`);
    assert.equal(typeof en[key], 'string', `en is missing ${key}`);
  }
});

test('the Units stylesheet keeps the measured select and action metrics', async () => {
  const fx = await fixture();
  const css = await readModule('domains/concept/concept-model-info.css');
  assert.match(
    css,
    new RegExp(`\\.concept-model-info__select \\{[\\s\\S]*?height:\\s*${fx.select.height}px[\\s\\S]*?border:\\s*1px solid ${fx.select.border}`),
  );
  assert.match(
    css,
    new RegExp(`\\.concept-model-info__select:disabled \\{[\\s\\S]*?background:\\s*${fx.select.disabledBackground}[\\s\\S]*?border-color:\\s*${fx.select.disabledBorder}[\\s\\S]*?color:\\s*${fx.select.disabledColor}`),
  );
  assert.match(
    css,
    new RegExp(`\\.concept-model-info__units-actions \\{[\\s\\S]*?display:\\s*${fx.actions.display}[\\s\\S]*?gap:\\s*${fx.actions.gap}`),
  );
  assert.match(
    css,
    new RegExp(`\\.concept-model-info__button--primary:not\\(:disabled\\) \\{[\\s\\S]*?background:\\s*${fx.apply.background}[\\s\\S]*?color:\\s*${fx.apply.color}`),
  );
  assert.match(
    css,
    new RegExp(`\\.concept-model-info__button--primary:hover:not\\(:disabled\\) \\{[\\s\\S]*?background:\\s*${fx.apply.hoverBackground}`),
  );
  assert.match(
    css,
    new RegExp(`\\.concept-model-info__apply-note \\{[\\s\\S]*?color:\\s*${fx.note.color}[\\s\\S]*?font-size:\\s*${fx.note.fontSize}`),
  );
  assert.match(
    css,
    new RegExp(`\\.concept-model-info__error \\{[\\s\\S]*?color:\\s*${fx.error.color}`),
  );
  // The existing window geometry stays unchanged by the editable page.
  const metrics = JSON.parse(
    await readFile(new URL('./fixtures/concept-model-info-metrics.json', import.meta.url), 'utf8'),
  );
  assert.match(css, new RegExp(`width:\\s*min\\(${metrics.window.width}px, calc\\(100vw - 32px\\)\\)`));
  assert.match(css, new RegExp(`height:\\s*${metrics.window.height}px`));
});
