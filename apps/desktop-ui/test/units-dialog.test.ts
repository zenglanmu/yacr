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
    for (const key of ['units_dialog.title', 'units_dialog.hint', 'units_dialog.no_document',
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
      'units_dialog.reset', 'units_dialog.error.precision', 'units_dialog.error.base_angle',
      'units_dialog.error.unit_required', 'units_dialog.error.failed',
      'draw.kind.units', 'draw.kind.units.hint', 'draw.kind.dashunits', 'draw.kind.dashunits.hint']) {
      assert.equal(typeof catalog[key], 'string', key);
      assert.ok(catalog[key].trim().length > 0, key);
    }
  }
  assert.match(en['draw.kind.units.hint'], /dialog/i);
  assert.match(en['draw.kind.dashunits.hint'], /report/i);
});
