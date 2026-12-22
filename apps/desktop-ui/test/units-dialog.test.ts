// Drawing Units dialog model + bare UNITS selector + declared unit status.
import test from 'node:test';
import assert from 'node:assert/strict';
import { HOST_NAMES, readCatalog, readModule } from './helpers.ts';
import { localSelectorFor } from '../src/commands/local-selectors.ts';
import { isUnitsArgument } from '../src/commands/argument-command-predicates.ts';
import { admitCommandText, setCommandCatalog } from '../src/commands/commands.ts';
import { parseCadUnits } from '../src/cad/units-format.ts';
import type { CadUnits } from '../src/cad/units-format.ts';
import {
  directionPresetForDegrees,
  formatBaseDegrees,
  isUnitsDialogCommand,
  unitsDialogPlan,
  unitsDraft,
  unitsDraftErrorKey,
} from '../src/cad/units-dialog.ts';
import {
  BASE_ANGLE_OPTIONS,
  directionBaseDegrees,
  directionDegreesText,
  directionDraft,
  directionDraftErrorKey,
  directionPlan,
  draftDegreesText,
  presetDegrees,
  presetDegreesLabel,
} from '../src/cad/units-direction.ts';
import {
  SAMPLE_LENGTHS,
  sampleUnitsFormat,
  unitsSampleOutput,
} from '../src/cad/units-sample-output.ts';

setCommandCatalog([...HOST_NAMES]);

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');

const base: CadUnits = {
  lengthUnit: 'mm',
  lengthFormat: 'decimal',
  lengthPrecision: 4,
  angleFormat: 'decimal_degrees',
  anglePrecision: 4,
  angleBaseDegrees: 0,
  angleClockwise: false,
};

test('bare UNITS opens the dialog while typed and dash forms stay commands', () => {
  assert.equal(isUnitsDialogCommand('UNITS'), true);
  assert.equal(isUnitsDialogCommand(' units '), true);
  assert.equal(isUnitsDialogCommand('-UNITS'), false);
  assert.equal(isUnitsDialogCommand('UNITS mm 2'), false);
  assert.equal(isUnitsDialogCommand('UNITS LENGTH decimal'), false);
  assert.deepEqual(localSelectorFor('UNITS', 'desktop'), { kind: 'unitsDialog' });
  assert.deepEqual(localSelectorFor(' units ', 'mobile'), { kind: 'unitsDialog' });
  assert.equal(localSelectorFor('-UNITS', 'desktop'), null);
  assert.equal(localSelectorFor('UNITS ANGLE dms 3', 'desktop'), null);
});

test('the local UNITS grammar mirrors the host and admits every dialog command', () => {
  for (const ok of [
    'mm 2', 'unitless 0', 'millimeter 8', 'cm 4',
    'LENGTH architectural', 'ANGLE dms 3', 'ANGLE direction north CW',
    'ANGLE DIRECTION other 45.5 CCW', 'ANGLE DIRECTION east',
    'ANGLE DIRECTION west clockwise',
  ]) {
    assert.equal(isUnitsArgument(ok), true, ok);
  }
  for (const bad of [
    '', 'mm', 'mm 9', 'parsec 2', 'mm 2 extra', 'LENGTH', 'LENGTH bogus',
    'ANGLE dms', 'ANGLE dms 9', 'ANGLE bogus 2', 'ANGLE DIRECTION',
    'ANGLE DIRECTION other', 'ANGLE DIRECTION north 45', 'ANGLE DIRECTION east CW CW',
    'ANGLE DIRECTION east 1 2',
  ]) {
    assert.equal(isUnitsArgument(bad), false, bad);
  }
  const doc = { documentLabel: 'plan.dwg', loading: false };
  for (const line of [
    'UNITS cm 2', '-UNITS LENGTH architectural', 'UNITS ANGLE dms 3',
    'UNITS ANGLE DIRECTION other 45.5 CW',
  ]) {
    assert.equal(admitCommandText(line, { status: doc }).kind, 'admitted', line);
  }
  assert.equal(admitCommandText('UNITS mm 9', { status: doc }).kind, 'unsupported');
});

test('the units draft maps stored values and the plan emits only changed commands', () => {
  const draft = unitsDraft(base);
  assert.equal(draft.lengthUnit, 'mm');
  assert.equal(draft.directionPreset, 'east');
  assert.equal(draft.directionDegrees, '0');
  assert.deepEqual(unitsDialogPlan(base, draft), { commands: [], errorKey: null, changed: false });

  assert.deepEqual(
    unitsDialogPlan(base, { ...draft, lengthUnit: 'cm', lengthPrecision: '2' }),
    { commands: ['UNITS cm 2'], errorKey: null, changed: true },
  );
  assert.deepEqual(
    unitsDialogPlan(base, { ...draft, lengthFormat: 'architectural' }),
    { commands: ['UNITS LENGTH architectural'], errorKey: null, changed: true },
  );
  assert.deepEqual(
    unitsDialogPlan(base, { ...draft, angleFormat: 'degrees_minutes_seconds', anglePrecision: '3' }),
    { commands: ['UNITS ANGLE dms 3'], errorKey: null, changed: true },
  );
  assert.deepEqual(
    unitsDialogPlan(base, { ...draft, directionPreset: 'north', angleClockwise: true }),
    { commands: ['UNITS ANGLE DIRECTION north CW'], errorKey: null, changed: true },
  );
  assert.deepEqual(
    unitsDialogPlan(base, { ...draft, directionPreset: 'other', directionDegrees: '45.5' }),
    { commands: ['UNITS ANGLE DIRECTION other 45.5 CCW'], errorKey: null, changed: true },
  );
  assert.deepEqual(
    unitsDialogPlan(base, {
      ...draft,
      lengthUnit: 'cm',
      lengthPrecision: '2',
      lengthFormat: 'fractional',
      angleFormat: 'surveyors_units',
      anglePrecision: '1',
      directionPreset: 'other',
      directionDegrees: '45.5',
      angleClockwise: true,
    }),
    {
      commands: [
        'UNITS cm 2',
        'UNITS LENGTH fractional',
        'UNITS ANGLE surveyors 1',
        'UNITS ANGLE DIRECTION other 45.5 CW',
      ],
      errorKey: null,
      changed: true,
    },
  );
  // The stored 45.5 base is already Other at 45.5: no direction command is invented.
  const otherBase: CadUnits = { ...base, angleBaseDegrees: 45.5 };
  const otherDraft = unitsDraft(otherBase);
  assert.equal(otherDraft.directionPreset, 'other');
  assert.equal(otherDraft.directionDegrees, '45.5');
  assert.deepEqual(unitsDialogPlan(otherBase, otherDraft), { commands: [], errorKey: null, changed: false });
});

test('invalid values and an unreported declared unit are refused locally', () => {
  const draft = unitsDraft(base);
  assert.equal(unitsDraftErrorKey({ ...draft, lengthPrecision: '9' }), 'units_dialog.error.precision');
  assert.equal(unitsDraftErrorKey({ ...draft, anglePrecision: 'x' }), 'units_dialog.error.precision');
  assert.equal(
    unitsDraftErrorKey({ ...draft, directionPreset: 'other', directionDegrees: 'abc' }),
    'units_dialog.error.base_angle',
  );
  assert.equal(
    unitsDraftErrorKey({ ...draft, directionPreset: 'other', directionDegrees: 'Infinity' }),
    'units_dialog.error.base_angle',
  );
  assert.equal(
    unitsDraftErrorKey({ ...draft, directionPreset: 'other', directionDegrees: '1e2' }),
    null,
  );
  const legacy: CadUnits = { ...base };
  delete (legacy as { lengthUnit?: string }).lengthUnit;
  const legacyDraft = unitsDraft(legacy);
  assert.equal(legacyDraft.lengthUnit, '');
  assert.equal(
    unitsDialogPlan(legacy, { ...legacyDraft, lengthPrecision: '2' }).errorKey,
    'units_dialog.error.unit_required',
  );
  assert.deepEqual(
    unitsDialogPlan(legacy, { ...legacyDraft, lengthUnit: 'm', lengthPrecision: '2' }),
    { commands: ['UNITS m 2'], errorKey: null, changed: true },
  );
  assert.deepEqual(
    unitsDialogPlan(legacy, { ...legacyDraft, lengthFormat: 'scientific' }),
    { commands: ['UNITS LENGTH scientific'], errorKey: null, changed: true },
  );
  assert.equal(directionPresetForDegrees(0), 'east');
  assert.equal(directionPresetForDegrees(-0), 'east');
  assert.equal(directionPresetForDegrees(90), 'north');
  assert.equal(directionPresetForDegrees(180), 'west');
  assert.equal(directionPresetForDegrees(270), 'south');
  assert.equal(directionPresetForDegrees(45), 'other');
  assert.equal(formatBaseDegrees(45.5), '45.5');
  assert.equal(formatBaseDegrees(-0), '0');
});

test('units parsing carries the additive declared unit and stays older-host tolerant', () => {
  const raw = {
    lengthFormat: 'decimal', lengthPrecision: 4,
    angleFormat: 'decimal_degrees', anglePrecision: 4,
    angleBaseDegrees: 0, angleClockwise: false,
  };
  assert.equal(parseCadUnits({ ...raw, lengthUnit: 'mm' })?.lengthUnit, 'mm');
  assert.equal(parseCadUnits(raw)?.lengthUnit, undefined);
  assert.throws(() => parseCadUnits({ ...raw, lengthUnit: 'parsecs' }), /CAD_STATUS_INVALID/);
});

test('the Drawing Units dialog mounts through the shared chrome surface and keys exist', async () => {
  const dialog = await readModule('components/UnitsDialog.tsx');
  assert.ok(dialog.includes('createPortal('));
  assert.ok(dialog.includes('unitsDraft(units)'));
  assert.ok(dialog.includes('await shell.submitCommand(line)'));
  assert.ok(dialog.includes("import './units-dialog.css'"));
  assert.equal(/[\u3400-\u9fff\uf900-\ufaff]/.test(dialog), false, 'no hardcoded CJK');
  const surfaces = await readModule('chrome/surfaces.ts');
  assert.ok(surfaces.includes('readonly unitsDialog: boolean'));
  assert.ok(surfaces.includes('export function openUnitsDialog()'));
  assert.ok(surfaces.includes('export function closeUnitsDialog()'));
  const chrome = await readModule('components/ChromeSurfaces.tsx');
  assert.ok(chrome.includes('{state.unitsDialog ? <UnitsDialog onClose={closeUnitsDialog} /> : null}'));
  const app = await readModule('App.tsx');
  assert.ok(app.includes('openUnitsDialog,'));
  const selectors = await readModule('commands/local-selectors.ts');
  assert.ok(selectors.includes("case 'unitsDialog': openUnitsDialog(); break;"));
  for (const catalog of [zh, en]) {
    for (const key of ['units_dialog.title', 'units_dialog.no_document',
      'units_dialog.no_units', 'units_dialog.section_length', 'units_dialog.section_angle',
      'units_dialog.length_unit', 'units_dialog.unit.drawing', 'units_dialog.unit.mm',
      'units_dialog.unit.cm', 'units_dialog.unit.m', 'units_dialog.unit.in', 'units_dialog.unit.ft',
      'units_dialog.unit.unknown', 'units_dialog.length_format',
      'units_dialog.length_format.scientific', 'units_dialog.length_format.decimal',
      'units_dialog.length_format.engineering', 'units_dialog.length_format.architectural',
      'units_dialog.length_format.fractional', 'units_dialog.precision', 'units_dialog.angle_format',
      'units_dialog.angle_format.decimal_degrees', 'units_dialog.angle_format.degrees_minutes_seconds',
      'units_dialog.angle_format.gradians', 'units_dialog.angle_format.radians',
      'units_dialog.angle_format.surveyors_units', 'units_dialog.direction',
      'units_dialog.direction.east', 'units_dialog.direction.north', 'units_dialog.direction.west',
      'units_dialog.direction.south', 'units_dialog.direction.other',
      'units_dialog.direction_degrees', 'units_dialog.clockwise', 'units_dialog.apply',
      'units_dialog.error.precision', 'units_dialog.error.base_angle',
      'units_dialog.error.unit_required', 'units_dialog.error.failed',
      'draw.kind.units', 'draw.kind.units.hint', 'draw.kind.dashunits', 'draw.kind.dashunits.hint']) {
      assert.equal(typeof catalog[key], 'string', key);
      assert.ok(catalog[key].trim().length > 0, key);
    }
  }
  assert.match(en['draw.kind.units.hint'], /dialog/i);
  assert.match(en['draw.kind.dashunits.hint'], /report/i);
});

test('Direction Control maps base angles, validates Other and preserves the clockwise sense', () => {
  assert.deepEqual(
    BASE_ANGLE_OPTIONS.map(option => [option.preset, option.degrees]),
    [['east', 0], ['north', 90], ['west', 180], ['south', 270]],
  );
  assert.equal(presetDegreesLabel('east'), '0.00');
  assert.equal(presetDegreesLabel('north'), '90.00');
  assert.equal(presetDegreesLabel('west'), '180.00');
  assert.equal(presetDegreesLabel('south'), '270.00');
  assert.equal(presetDegreesLabel('other'), null);
  assert.equal(presetDegrees('south'), 270);
  assert.equal(presetDegrees('other'), null);

  const draft = directionDraft(base);
  assert.deepEqual(draft, { preset: 'east', degrees: '0' });
  assert.deepEqual(directionPlan(base, draft), {
    command: null, errorKey: null, changed: false, baseDegrees: 0,
  });
  assert.deepEqual(directionPlan(base, { preset: 'north', degrees: '90' }), {
    command: 'UNITS ANGLE DIRECTION north CCW', errorKey: null, changed: true, baseDegrees: 90,
  });
  assert.deepEqual(directionPlan({ ...base, angleClockwise: true }, { preset: 'other', degrees: '45.5' }), {
    command: 'UNITS ANGLE DIRECTION other 45.5 CW', errorKey: null, changed: true, baseDegrees: 45.5,
  });
  assert.deepEqual(directionDraft({ ...base, angleBaseDegrees: 45.5 }), {
    preset: 'other', degrees: '45.5',
  });
  const unchangedOther = directionPlan(
    { ...base, angleBaseDegrees: 45.5 },
    { preset: 'other', degrees: '45.5' },
  );
  assert.equal(unchangedOther.changed, false);
  assert.equal(unchangedOther.command, null);

  assert.equal(directionDraftErrorKey({ preset: 'other', degrees: 'abc' }), 'units_direction.error.angle');
  assert.equal(directionDraftErrorKey({ preset: 'other', degrees: 'Infinity' }), 'units_direction.error.angle');
  assert.equal(directionDraftErrorKey({ preset: 'other', degrees: '1e2' }), null);
  assert.equal(directionDraftErrorKey({ preset: 'north', degrees: 'junk' }), null);
  assert.equal(directionBaseDegrees({ preset: 'other', degrees: '45' }), 45);
  assert.equal(directionBaseDegrees({ preset: 'other', degrees: 'bad' }), null);
  assert.equal(directionDegreesText({ preset: 'other', degrees: ' 45.50 ' }), '45.5');
  assert.equal(directionDegreesText({ preset: 'other', degrees: 'bad' }), null);
  assert.equal(draftDegreesText(draft, 'north'), '90');
  assert.equal(draftDegreesText({ preset: 'north', degrees: '90' }, 'other'), '90');
  const invalid = directionPlan(base, { preset: 'other', degrees: 'nope' });
  assert.equal(invalid.command, null);
  assert.equal(invalid.errorKey, 'units_direction.error.angle');
  assert.equal(invalid.changed, false);
});

test('Sample Output derives real length and angle samples from the draft', () => {
  assert.deepEqual(SAMPLE_LENGTHS, [1.5, 2, 0]);
  const draft = unitsDraft(base);
  const decimal = unitsSampleOutput(draft);
  assert.equal(decimal.valid, true);
  assert.equal(decimal.lengthText, '1.5000, 2.0000, 0.0000');
  assert.equal(decimal.angleText, '45.0000\u00B0');

  const arch = unitsSampleOutput({
    ...draft,
    lengthFormat: 'architectural',
    lengthPrecision: '4',
    angleFormat: 'surveyors_units',
    anglePrecision: '1',
  });
  assert.equal(arch.valid, true);
  assert.equal(arch.lengthText, `0'-1 1/2", 0'-2", 0'-0"`);
  assert.equal(arch.angleText, `N 45d0'0.0" E`);

  const fractional = unitsSampleOutput({ ...draft, lengthFormat: 'fractional', lengthPrecision: '1' });
  assert.equal(fractional.lengthText, '1 1/2, 2, 0');
  const scientific = unitsSampleOutput({ ...draft, lengthFormat: 'scientific', lengthPrecision: '2' });
  assert.equal(scientific.lengthText, '1.50E+00, 2.00E+00, 0.00E+00');
  const engineering = unitsSampleOutput({ ...draft, lengthFormat: 'engineering', lengthPrecision: '2' });
  assert.equal(engineering.lengthText, `0'-1.50", 0'-2.00", 0'-0.00"`);

  const rotated = unitsSampleOutput({ ...draft, directionPreset: 'north', angleClockwise: false });
  assert.equal(rotated.angleText, '315.0000\u00B0');
  const clockwise = unitsSampleOutput({ ...draft, angleFormat: 'degrees_minutes_seconds', anglePrecision: '0', angleClockwise: true });
  assert.equal(clockwise.angleText, `315d0'0"`);

  assert.equal(sampleUnitsFormat({ ...draft, lengthPrecision: '9' }), null);
  assert.deepEqual(unitsSampleOutput({ ...draft, lengthPrecision: '9' }), {
    valid: false, lengthText: null, angleText: null,
  });
  assert.deepEqual(unitsSampleOutput({ ...draft, directionPreset: 'other', directionDegrees: 'abc' }), {
    valid: false, lengthText: null, angleText: null,
  });
});

test('Drawing Units renders the official groups, real Sample Output and disabled model gaps', async () => {
  const dialog = await readModule('components/UnitsDialog.tsx');
  const css = await readModule('components/units-dialog.css');
  const groupOrder = [
    'units_dialog.section_length',
    'units_dialog.section_angle',
    'units_dialog.section_insertion_scale',
    'units_dialog.section_sample_output',
    'units_dialog.section_lighting',
  ];
  const indexes = groupOrder.map(key => dialog.indexOf(key));
  assert.ok(indexes.every(index => index >= 0), 'every official group is rendered');
  assert.deepEqual([...indexes].sort((left, right) => left - right), indexes, 'official group order');
  assert.ok(dialog.includes('units-dialog__layout'), 'two-column layout container');
  assert.ok(css.includes('width: min(350px, calc(100vw - 32px))'), 'official 350 width with responsive clamp');
  assert.ok(css.includes('grid-template-columns: minmax(0, 1fr) minmax(0, 1fr)'), 'Length/Angle two columns');
  assert.ok(css.includes('.units-dialog__group--wide { grid-column: 1 / -1; }'), 'full-width groups span both columns');
  assert.ok(dialog.includes('unitsSampleOutput(activeDraft)'));
  assert.ok(dialog.includes('if (!plan.changed)'), 'unchanged OK closes without sending commands');
  assert.ok(dialog.includes('disabled={disabled || !plan || plan.errorKey !== null}'), 'OK stays enabled with no draft changes');
  assert.ok(dialog.includes('units_dialog.direction_button'));
  assert.ok(dialog.includes('UnitsDirectionDialog'));
  const footerStart = dialog.indexOf('className="units-dialog__footer"');
  const footerEnd = dialog.indexOf('</footer>', footerStart);
  assert.ok(footerStart >= 0 && footerEnd > footerStart, 'footer is rendered');
  const footer = dialog.slice(footerStart, footerEnd);
  const footerKeys = [
    'dialog.options.ok', 'dialog.options.cancel',
    'units_dialog.direction_button', 'dialog.options.help',
  ];
  const footerIndexes = footerKeys.map(key => footer.indexOf(`t('${key}')`));
  assert.ok(footerIndexes.every(index => index >= 0), 'OK / Cancel / Direction... / Help are present');
  assert.deepEqual(
    [...footerIndexes].sort((left, right) => left - right),
    footerIndexes,
    'official footer order',
  );
  assert.equal(footer.includes('units_dialog.reset'), false, 'no Reset in the footer');
  assert.ok(footer.includes("t('dialog.options.help_pending')"));
  assert.equal(dialog.includes('units_dialog.hint'), false, 'no top hint paragraph');
  assert.equal(dialog.includes('units-dialog__hint'), false, 'no top hint element');
  assert.equal(dialog.includes('length_unit_ext'), false, 'no host lengthUnit extension row');
  assert.equal(dialog.includes('id="units-length-unit"'), false, 'Length only has Type and Precision');
  assert.ok(dialog.includes('id="units-length-format"'));
  assert.ok(dialog.includes('id="units-length-precision"'));
  assert.ok(dialog.includes('id="units-angle-format"'));
  assert.ok(dialog.includes('id="units-angle-precision"'));
  assert.ok(dialog.includes('id="units-angle-clockwise"'));
  assert.ok(dialog.includes('id="units-insertion-scale"'));
  assert.ok(dialog.includes('id="units-lighting-units"'));
  assert.ok(dialog.includes("t('units_dialog.insertion_scale_unavailable')"));
  assert.ok(dialog.includes("t('units_dialog.lighting_unavailable')"));
  assert.ok(dialog.includes("t('units_dialog.value_unknown')"));
  assert.equal(dialog.includes('pending_value'), false, 'no Not modelled option text');
  assert.equal(dialog.includes('insertion_scale_pending'), false, 'no pending paragraph');
  assert.equal(dialog.includes('lighting_pending'), false, 'no pending paragraph');
  assert.equal(dialog.includes('units_dialog.pending_note'), false, 'no pending note');
  assert.equal(dialog.includes('id="units-direction-preset"'), false, 'inline Base direction removed');
  assert.equal(dialog.includes('id="units-direction-degrees"'), false, 'inline Base angle removed');
  assert.ok((dialog.match(/data-pending="true"/g) ?? []).length >= 3, 'disabled controls carry data-pending');

  const direction = await readModule('components/UnitsDirectionDialog.tsx');
  assert.ok(direction.includes('createPortal('));
  assert.ok(direction.includes('await shell.submitCommand(command)'));
  assert.ok(direction.includes("t('units_direction.base_angle')"));
  assert.ok(direction.includes("t('units_direction.angle')"));
  assert.ok(direction.includes("t('units_direction.pick_type')"));
  assert.ok(direction.includes("t('units_direction.pick')"));
  assert.ok(direction.includes('data-pending="true"'));
  assert.ok(direction.includes("disabled={disabled || activeDraft.preset !== 'other'}"));
  assert.ok(direction.includes("t('dialog.options.ok')"));
  assert.ok(direction.includes("t('dialog.options.cancel')"));
  assert.equal(/[\u3400-\u9fff\uf900-\ufaff]/.test(direction), false, 'no hardcoded CJK');

  for (const catalog of [zh, en]) {
    for (const key of [
      'units_dialog.direction_button', 'units_dialog.section_insertion_scale',
      'units_dialog.insertion_scale_label', 'units_dialog.insertion_scale_unavailable',
      'units_dialog.value_unknown', 'units_dialog.section_sample_output',
      'units_dialog.sample_length', 'units_dialog.sample_angle',
      'units_dialog.section_lighting', 'units_dialog.lighting_label',
      'units_dialog.lighting_unavailable',
      'units_direction.title', 'units_direction.base_angle', 'units_direction.angle',
      'units_direction.pick_type', 'units_direction.pick', 'units_direction.pick_pending',
      'units_direction.error.angle', 'units_direction.error.failed',
    ]) {
      assert.equal(typeof catalog[key], 'string', key);
      assert.ok(catalog[key].trim().length > 0, key);
    }
  }
  for (const key of [
    'units_dialog.insertion_scale_unavailable', 'units_dialog.lighting_unavailable',
    'units_dialog.value_unknown',
  ]) {
    assert.equal(/\b(AutoCAD|2024)\b|not modelled|未建模/i.test(en[key]), false, key);
    assert.equal(/\b(AutoCAD|2024)\b|未建模/i.test(zh[key]), false, key);
  }
  assert.equal(direction.includes('units_direction.hint'), false, 'no top hint in Direction Control');
  assert.equal(direction.includes('pick-pending'), false, 'Pick an Angle keeps only a short title');
});
