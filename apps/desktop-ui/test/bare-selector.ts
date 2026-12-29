// Split out of `hatch-edit-dialog.test.ts` (piece 2) to keep both files within the 500-line gate.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import { localSelectorFor } from '../src/commands/local-selectors.ts';
import {
  HATCH_EDIT_ACTIONS,
  HATCH_EDIT_ASSOCIATION,
  HATCH_EDIT_FIELDS,
  HATCH_EDIT_FILL_SWITCH,
  HATCH_EDIT_PENDING,
  HATCH_EDIT_UNAVAILABLE_KEY,
  decimal,
  hatchEditCanRecreate,
  hatchEditCanSeparate,
  hatchEditDraftFrom,
  hatchEditAssociationState,
  hatchEditFieldKey,
  hatchEditFieldState,
  hatchEditOriginAvailable,
  hatchEditPendingReasonKey,
  hatchEditPlan,
  hatchEditStatusOf,
  isHatchEditDialogCommand,
} from '../src/cad/hatch-edit.ts';
import type { CadHatchEditStatus, HatchEditDraft } from '../src/cad/hatch-edit.ts';
import {
  chromeSurfaceSnapshot,
  closeHatchEdit,
  openDimensionStyle,
  openHatchEdit,
  resetChromeSurfaces,
} from '../src/chrome/surfaces.ts';


const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');
const PRODUCT = /autocad|2024/i;
const CJK = /[\u3400-\u9fff]/;
const DEV_TONE = /not modelled|this build|host refuses|reference implementation|pending/i;

/** A pattern hatch exactly as the host projects it. */
const PATTERN_EDIT: CadHatchEditStatus = {
  entityId: '42',
  layer: 'WALLS',
  fill: 'pattern',
  patternType: 'PREDEFINED',
  pattern: 'ANSI31',
  scale: 2.5,
  angle: 45,
  style: 'NORMAL',
  color: { mode: 'explicit', rgb: [255, 0, 0], aci: 1 },
  transparency: { mode: 'explicit', percent: 25 },
  gradient: null,
  patternOrigin: [0, 0],
  loopCount: 2,
  associative: false,
};

const SOLID_EDIT: CadHatchEditStatus = {
  ...PATTERN_EDIT,
  fill: 'solid',
  pattern: null,
  scale: null,
  angle: null,
  patternOrigin: null,
};

const GRADIENT_EDIT: CadHatchEditStatus = {
  ...PATTERN_EDIT,
  fill: 'gradient',
  pattern: null,
  scale: null,
  angle: null,
  patternOrigin: null,
  gradient: { name: 'LINEAR', twoColor: true },
};

test('bare HATCHEDIT is the dialog selector while every option form stays the router\'s', () => {
  assert.equal(isHatchEditDialogCommand('HATCHEDIT'), true);
  assert.equal(isHatchEditDialogCommand(' hatchEdit '), true);
  for (const line of [
    'HATCHEDIT ANGLE 45',
    'HATCHEDIT SCALE 2',
    'HATCHEDIT PATTERN ANSI31',
    'HATCHEDIT PATTERNTYPE CUSTOM',
    'HATCHEDIT STYLE OUTER',
    'HATCHEDIT COLOR 30',
    'HATCHEDIT TRANSPARENCY 40',
    'HATCHEDIT LAYER WALLS',
    'HATCHEDIT ORIGIN 1 2',
    'HATCHEDIT DRAWORDER FRONT',
    'HATCHEDIT SEPARATE',
    'HATCHEDIT RECREATEBOUNDARY',
    'HATCHEDIT ADDBOUNDARIES',
    '-HATCHEDIT COLOR 3',
  ]) {
    assert.equal(isHatchEditDialogCommand(line), false, line);
  }
  assert.deepEqual(localSelectorFor('HATCHEDIT', 'desktop'), { kind: 'hatchEdit' });
  assert.deepEqual(localSelectorFor(' hatchEdit ', 'mobile'), { kind: 'hatchEdit' });
  // Every argument form keeps reaching the host: never intercepted.
  for (const line of ['HATCHEDIT ANGLE 45', 'HATCHEDIT PATTERN ANSI31', '-HATCHEDIT COLOR 3']) {
    assert.equal(localSelectorFor(line, 'desktop'), null, line);
  }
});

test('the hatchEdit block is narrowed strictly and never invented', () => {
  assert.equal(hatchEditStatusOf(null), null);
  assert.equal(hatchEditStatusOf({}), null);
  assert.deepEqual(hatchEditStatusOf({ hatchEdit: PATTERN_EDIT }), PATTERN_EDIT);
  const broken = [
    { ...PATTERN_EDIT, fill: 'mesh' },
    { ...PATTERN_EDIT, patternType: 'SOLID' },
    { ...PATTERN_EDIT, style: 'FANCY' },
    { ...PATTERN_EDIT, entityId: '  ' },
    { ...PATTERN_EDIT, loopCount: -1 },
    { ...PATTERN_EDIT, associative: 'no' },
    { ...PATTERN_EDIT, color: { mode: 'explicit', rgb: [1, 2], aci: null } },
    { ...PATTERN_EDIT, color: { mode: 'explicit', rgb: [1, 2, 3], aci: 999 } },
    { ...PATTERN_EDIT, transparency: { mode: 'explicit', percent: 200 } },
    { ...PATTERN_EDIT, gradient: { name: 'LINEAR' } },
    // The origin row is two finite numbers or null: anything else drops the block.
    { ...PATTERN_EDIT, patternOrigin: [1] },
    { ...PATTERN_EDIT, patternOrigin: [1, 'x'] },
    { ...PATTERN_EDIT, patternOrigin: '0 0' },
    { ...PATTERN_EDIT, patternOrigin: [1, Number.POSITIVE_INFINITY] },
  ];
  for (const row of broken) {
    assert.equal(hatchEditStatusOf({ hatchEdit: row }), null, JSON.stringify(row));
  }
  // A gradient block that parses is kept verbatim; a non-zero origin is kept.
  const gradient = hatchEditStatusOf({
    hatchEdit: { ...PATTERN_EDIT, fill: 'gradient', gradient: { name: 'SPHERICAL', twoColor: false } },
  });
  assert.deepEqual(gradient?.gradient, { name: 'SPHERICAL', twoColor: false });
  const shifted = hatchEditStatusOf({ hatchEdit: { ...PATTERN_EDIT, patternOrigin: [1.5, -2] } });
  assert.deepEqual(shifted?.patternOrigin, [1.5, -2]);

  // An older host that omits the additive origin row still parses; the origin is
  // then `null` and the dialog keeps the origin controls disabled.
  const legacy = { ...PATTERN_EDIT } as Record<string, unknown>;
  delete legacy.patternOrigin;
  const old = hatchEditStatusOf({ hatchEdit: legacy });
  assert.ok(old, 'the block still parses without the additive row');
  assert.equal(old.patternOrigin, null);
  assert.equal(hatchEditOriginAvailable(old), false);
});

test('the draft is the stored state, in the command\'s units', () => {
  const draft = hatchEditDraftFrom(PATTERN_EDIT);
  assert.equal(draft.patternType, 'PREDEFINED');
  assert.equal(draft.pattern, 'ANSI31');
  assert.equal(draft.angle, '45', 'degrees, as the ANGLE option takes them');
  assert.equal(draft.scale, '2.5');
  assert.equal(draft.style, 'NORMAL');
  assert.equal(draft.layer, 'WALLS');
  assert.deepEqual(draft.color, { kind: 'aci', aci: 1 });
  assert.deepEqual(draft.transparency, { kind: 'percent', percent: 25 });
  assert.equal(draft.fill, 'keep');
  assert.equal(draft.drawOrder, 'keep');
  assert.equal(draft.originMode, 'current');
  assert.equal(draft.originX, '0');
  assert.equal(draft.originY, '0');

  // A non-zero stored origin seeds the specified mode with the exact values.
  const shifted = hatchEditDraftFrom({ ...PATTERN_EDIT, patternOrigin: [1.5, -2] });
  assert.equal(shifted.originMode, 'specified');
  assert.equal(shifted.originX, '1.5');
  assert.equal(shifted.originY, '-2');

  // ByLayer seeds the writable ByLayer token.
  assert.deepEqual(
    hatchEditDraftFrom({ ...PATTERN_EDIT, color: { mode: 'bylayer', rgb: null, aci: null }, transparency: { mode: 'bylayer', percent: null } }).color,
    { kind: 'bylayer' },
  );
  // A stored form the command cannot write is kept, not rounded to something else.
  assert.deepEqual(
    hatchEditDraftFrom({ ...PATTERN_EDIT, color: { mode: 'byblock', rgb: null, aci: null } }).color,
    { kind: 'keep' },
  );
  assert.deepEqual(
    hatchEditDraftFrom({ ...PATTERN_EDIT, color: { mode: 'explicit', rgb: [1, 2, 3], aci: null } }).color,
    { kind: 'keep' },
  );
  // 95 percent transparent is stored but outside the option's 0..=90 bound.
  assert.deepEqual(
    hatchEditDraftFrom({ ...PATTERN_EDIT, transparency: { mode: 'explicit', percent: 95 } }).transparency,
    { kind: 'keep' },
  );
  // A solid fill has no pattern fields to seed and no origin.
  const solid = hatchEditDraftFrom(SOLID_EDIT);
  assert.equal(solid.pattern, '');
  assert.equal(solid.angle, '');
  assert.equal(solid.scale, '');
  assert.equal(solid.originX, '');
  assert.equal(solid.originY, '');
});

test('an unchanged draft writes nothing', () => {
  const plan = hatchEditPlan(PATTERN_EDIT, hatchEditDraftFrom(PATTERN_EDIT));
  assert.deepEqual(plan.lines, []);
  assert.deepEqual(plan.problems, []);
});

test('changed fields assemble one typed line each, in the documented order', () => {
  const draft: HatchEditDraft = {
    ...hatchEditDraftFrom(PATTERN_EDIT),
    pattern: 'ANSI37',
    patternType: 'CUSTOM',
    angle: '30',
    scale: '4',
    originMode: 'specified',
    originX: '1.5',
    originY: '-2',
    style: 'OUTER',
    color: { kind: 'aci', aci: 30 },
    transparency: { kind: 'percent', percent: 40 },
    drawOrder: 'front',
    layer: 'HATCH 2',
  };
  const plan = hatchEditPlan(PATTERN_EDIT, draft);
  assert.deepEqual(plan.problems, []);
  assert.deepEqual(plan.lines, [
    'HATCHEDIT PATTERN ANSI37',
    'HATCHEDIT PATTERNTYPE CUSTOM',
    'HATCHEDIT ANGLE 30',
    'HATCHEDIT SCALE 4',
    'HATCHEDIT ORIGIN 1.5 -2',
    'HATCHEDIT STYLE OUTER',
    'HATCHEDIT COLOR 30',
    'HATCHEDIT TRANSPARENCY 40',
    'HATCHEDIT DRAWORDER FRONT',
    // A layer name keeps its spaces: the LAYER option takes the rest of the line.
    'HATCHEDIT LAYER HATCH 2',
  ]);
});

test('only the changed field is sent', () => {
  const plan = hatchEditPlan(PATTERN_EDIT, { ...hatchEditDraftFrom(PATTERN_EDIT), angle: '-15.5' });
  assert.deepEqual(plan.lines, ['HATCHEDIT ANGLE -15.5']);
  const byLayer = hatchEditPlan(PATTERN_EDIT, {
    ...hatchEditDraftFrom(PATTERN_EDIT),
    color: { kind: 'bylayer' },
    transparency: { kind: 'bylayer' },
  });
  assert.deepEqual(byLayer.lines, ['HATCHEDIT COLOR BYLAYER', 'HATCHEDIT TRANSPARENCY BYLAYER']);
});

test('HATCHEDIT ORIGIN is generated only from a reported origin and in plain decimals', () => {
  // Use current origin on a displaced pattern sends the origin back to zero.
  const reset = hatchEditPlan(
    { ...PATTERN_EDIT, patternOrigin: [1.5, -2] },
    { ...hatchEditDraftFrom({ ...PATTERN_EDIT, patternOrigin: [1.5, -2] }), originMode: 'current' },
  );
  assert.deepEqual(reset.lines, ['HATCHEDIT ORIGIN 0 0']);
  // Specifying the stored origin again writes nothing.
  const same = hatchEditDraftFrom({ ...PATTERN_EDIT, patternOrigin: [1.5, -2] });
  assert.deepEqual(hatchEditPlan({ ...PATTERN_EDIT, patternOrigin: [1.5, -2] }, same).lines, []);
  // A malformed origin is refused locally and blocks the whole draft.
  const malformed = hatchEditPlan(PATTERN_EDIT, {
    ...hatchEditDraftFrom(PATTERN_EDIT),
    originMode: 'specified',
    originX: 'west',
    originY: '0',
    layer: 'DOORS',
  });
  assert.deepEqual(malformed.lines, []);
  assert.equal(malformed.problems[0]?.key, 'hatch_edit.error.origin');
  // An old host without the additive row writes no ORIGIN line, even if a
  // specified value is present in the draft (the controls are disabled there).
  const legacy = { ...PATTERN_EDIT, patternOrigin: null };
  const old = hatchEditPlan(legacy, {
    ...hatchEditDraftFrom(legacy),
    originMode: 'specified',
    originX: '5',
    originY: '6',
  });
  assert.deepEqual(old.lines, []);
  assert.deepEqual(old.problems, []);
  // A solid/gradient fill skips ORIGIN (the host refuses it as not-pattern).
  const solid = hatchEditPlan(SOLID_EDIT, {
    ...hatchEditDraftFrom(SOLID_EDIT),
    originMode: 'specified',
    originX: '5',
    originY: '6',
  });
  assert.deepEqual(solid.lines, []);
  assert.deepEqual(solid.problems, []);
});

test('DRAWORDER front/back and SEPARATE/RECREATEBOUNDARY use real host commands', () => {
  const base = hatchEditDraftFrom(PATTERN_EDIT);
  assert.deepEqual(hatchEditPlan(PATTERN_EDIT, { ...base, drawOrder: 'front' }).lines,
    ['HATCHEDIT DRAWORDER FRONT']);
  assert.deepEqual(hatchEditPlan(PATTERN_EDIT, { ...base, drawOrder: 'behind' }).lines,
    ['HATCHEDIT DRAWORDER BEHIND']);
  assert.equal(HATCH_EDIT_ACTIONS.separate, 'HATCHEDIT SEPARATE');
  assert.equal(HATCH_EDIT_ACTIONS.recreateBoundary, 'HATCHEDIT RECREATEBOUNDARY');
  // The result actions gate on the stored loop count.
  assert.equal(hatchEditCanSeparate(PATTERN_EDIT), true, 'two loops can be split');
  assert.equal(hatchEditCanSeparate({ ...PATTERN_EDIT, loopCount: 1 }), false);
  assert.equal(hatchEditCanRecreate(PATTERN_EDIT), true);
  assert.equal(hatchEditCanRecreate({ ...PATTERN_EDIT, loopCount: 0 }), false);
  assert.equal(hatchEditCanSeparate(null), false);
  assert.equal(hatchEditCanRecreate(null), false);
  // `DRAWORDER BOUNDARY` is a host refusal and is never generated: the action
  // constants are the two commands above and the draft has no boundary mode.
  for (const line of [
    ...Object.values(HATCH_EDIT_ACTIONS),
    ...Object.values(HATCH_EDIT_FILL_SWITCH),
    ...hatchEditPlan(PATTERN_EDIT, {
      ...base,
      drawOrder: 'front',
    }).lines,
  ]) {
    assert.notEqual(line, 'HATCHEDIT DRAWORDER BOUNDARY');
    assert.equal(/DRAWORDER BOUNDARY/.test(line), false, line);
  }
});

test('the fill switch drafts SOLID/GRADIENT and skips the now-invalid pattern lines', () => {
  assert.equal(HATCH_EDIT_FILL_SWITCH.solid, 'HATCHEDIT SOLID');
  assert.equal(HATCH_EDIT_FILL_SWITCH.gradient, 'HATCHEDIT GRADIENT');
  // Pattern -> gradient: only GRADIENT; the pattern edits are not sent (the host
  // refuses ANGLE/SCALE/PATTERN/ORIGIN on a gradient fill).
  const toGradient = hatchEditPlan(PATTERN_EDIT, {
    ...hatchEditDraftFrom(PATTERN_EDIT),
    fill: 'gradient',
    pattern: 'ANSI37',
    angle: '10',
    scale: '3',
    originMode: 'specified',
    originX: '1',
    originY: '2',
  });
  assert.deepEqual(toGradient.lines, ['HATCHEDIT GRADIENT']);
  // Solid -> gradient.
  assert.deepEqual(
    hatchEditPlan(SOLID_EDIT, { ...hatchEditDraftFrom(SOLID_EDIT), fill: 'gradient' }).lines,
    ['HATCHEDIT GRADIENT'],
  );
  // Gradient -> solid.
  assert.deepEqual(
    hatchEditPlan(GRADIENT_EDIT, { ...hatchEditDraftFrom(GRADIENT_EDIT), fill: 'solid' }).lines,
    ['HATCHEDIT SOLID'],
  );
  // Choosing the current fill writes nothing.
  assert.deepEqual(
    hatchEditPlan(GRADIENT_EDIT, { ...hatchEditDraftFrom(GRADIENT_EDIT), fill: 'gradient' }).lines,
    [],
  );
  assert.deepEqual(
    hatchEditPlan(SOLID_EDIT, { ...hatchEditDraftFrom(SOLID_EDIT), fill: 'solid' }).lines,
    [],
  );
  // With a fill switch the display fields still travel.
  assert.deepEqual(
    hatchEditPlan(PATTERN_EDIT, {
      ...hatchEditDraftFrom(PATTERN_EDIT),
      fill: 'solid',
      color: { kind: 'bylayer' },
    }).lines,
    ['HATCHEDIT SOLID', 'HATCHEDIT COLOR BYLAYER'],
  );
});

test('a non-pattern fill ignores the pattern fields instead of sending refused options', () => {
  const draft: HatchEditDraft = {
    ...hatchEditDraftFrom(SOLID_EDIT),
    pattern: 'ANSI31',
    angle: '45',
    scale: '2',
    originMode: 'specified',
    originX: '5',
    originY: '6',
    style: 'IGNORE',
  };
  const plan = hatchEditPlan(SOLID_EDIT, draft);
  assert.deepEqual(plan.problems, []);
  assert.deepEqual(plan.lines, ['HATCHEDIT STYLE IGNORE']);
  assert.equal(hatchEditFieldState(SOLID_EDIT, 'pattern'), 'patternOnly');
  assert.equal(hatchEditFieldState(SOLID_EDIT, 'angle'), 'patternOnly');
  assert.equal(hatchEditFieldState(SOLID_EDIT, 'scale'), 'patternOnly');
  assert.equal(hatchEditFieldState(SOLID_EDIT, 'origin'), 'patternOnly');
  assert.equal(hatchEditFieldState(SOLID_EDIT, 'layer'), 'live');
  assert.equal(hatchEditFieldState(SOLID_EDIT, 'drawOrder'), 'live');
  assert.equal(hatchEditFieldState(PATTERN_EDIT, 'pattern'), 'live');
  assert.equal(hatchEditFieldState(PATTERN_EDIT, 'origin'), 'live');
  assert.equal(hatchEditFieldState(null, 'pattern'), 'missing');
});

test('a draft the grammar cannot express yields a problem and no lines at all', () => {
  const base = hatchEditDraftFrom(PATTERN_EDIT);
  const cases: readonly (readonly [Partial<HatchEditDraft>, string])[] = [
    [{ pattern: 'ANSI 31' }, 'hatch_edit.error.pattern_name'],
    [{ pattern: '' }, 'hatch_edit.error.pattern_name'],
    [{ angle: 'forty' }, 'hatch_edit.error.angle'],
    [{ scale: '0' }, 'hatch_edit.error.scale'],
    [{ scale: '-2' }, 'hatch_edit.error.scale'],
    [{ scale: 'abc' }, 'hatch_edit.error.scale'],
    [{ color: { kind: 'aci', aci: 0 } }, 'hatch_edit.error.color'],
    [{ color: { kind: 'aci', aci: 300 } }, 'hatch_edit.error.color'],
    [{ transparency: { kind: 'percent', percent: 91 } }, 'hatch_edit.error.transparency'],
    [{ originMode: 'specified', originX: 'x', originY: '1' }, 'hatch_edit.error.origin'],
    [{ originMode: 'specified', originX: '1', originY: '' }, 'hatch_edit.error.origin'],
    [{ layer: '   ' }, 'hatch_edit.error.layer'],
  ];
  for (const [patch, key] of cases) {
    const plan = hatchEditPlan(PATTERN_EDIT, { ...base, ...patch });
    assert.deepEqual(plan.lines, [], JSON.stringify(patch));
    assert.equal(plan.problems[0]?.key, key, JSON.stringify(patch));
  }
  // A refusal elsewhere still blocks a valid change: no half-applied draft.
  const mixed = hatchEditPlan(PATTERN_EDIT, { ...base, layer: 'DOORS', scale: '0' });
  assert.deepEqual(mixed.lines, []);
});

test('numbers are spelled as plain decimals (the grammar refuses exponents)', () => {
  assert.equal(decimal(45, 9), '45');
  assert.equal(decimal(2.5, 12), '2.5');
  assert.equal(decimal(-0.25, 9), '-0.25');
  assert.equal(decimal(0.000001, 9), '0.000001');
  assert.equal(decimal(0.0000000001, 9), '0', 'too small for the digit budget, never an exponent');
  assert.equal(/e/i.test(decimal(1e-7, 9)), false);
});

test('every real field names the option it writes and every disabled row carries the neutral reason', () => {
  const options = HATCH_EDIT_FIELDS.map(field => field.option);
  assert.deepEqual(options, [
    'PATTERNTYPE', 'PATTERN', 'ANGLE', 'SCALE', 'ORIGIN', 'COLOR', 'TRANSPARENCY',
    'LAYER', 'STYLE', 'DRAWORDER',
  ]);
  assert.equal(hatchEditFieldKey('patternType'), 'hatch_edit.field.pattern_type');
  assert.equal(hatchEditFieldKey('scale'), 'hatch_edit.field.scale');
  assert.equal(hatchEditFieldKey('origin'), 'hatch_edit.field.origin');
  assert.equal(hatchEditFieldKey('drawOrder'), 'hatch_edit.field.draw_order');
  const ids = HATCH_EDIT_PENDING.map(row => row.id);
  assert.deepEqual(ids, [
    'background', 'swatch', 'customPatternFile', 'double', 'relativeToPaperSpace',
    'spacing', 'isoPenWidth', 'pickPoints', 'selectObjects', 'removeBoundaries',
    'selectBoundaryObjects', 'annotative', 'inheritProperties', 'preview',
    'clickToSetOrigin', 'defaultBoundaryExtents', 'storeDefaultOrigin', 'oneColor',
    'twoColor', 'gradientColors', 'gradientShade', 'gradientPatterns',
    'gradientCentered', 'gradientAngle', 'drawOrderBoundary', 'boundaryRetention',
    'gapTolerance', 'boundarySet',
  ]);
  assert.equal(HATCH_EDIT_UNAVAILABLE_KEY, 'hatch_edit.unavailable');
  assert.equal(hatchEditPendingReasonKey('swatch'), 'hatch_edit.unavailable');
  assert.equal(hatchEditPendingReasonKey('unknown'), null);
  for (const row of HATCH_EDIT_PENDING) {
    assert.equal(row.reasonKey, 'hatch_edit.unavailable', row.id);
    assert.ok(zh[row.reasonKey], `zh reason ${row.reasonKey}`);
    assert.ok(en[row.reasonKey], `en reason ${row.reasonKey}`);
    assert.ok(zh[row.labelKey], `zh label ${row.labelKey}`);
    assert.ok(en[row.labelKey], `en label ${row.labelKey}`);
  }
});

test('the dialog is wired through the chrome surfaces and the one funnel', async () => {
  resetChromeSurfaces();
  openHatchEdit();
  assert.equal(chromeSurfaceSnapshot().hatchEdit, true);
  openDimensionStyle();
  assert.equal(chromeSurfaceSnapshot().dimensionStyle, true);
  assert.equal(chromeSurfaceSnapshot().hatchEdit, false, 'one chrome float at a time');
  closeHatchEdit();
  assert.equal(chromeSurfaceSnapshot().hatchEdit, false);
  closeHatchEdit();
  assert.equal(chromeSurfaceSnapshot().hatchEdit, false, 'the close is idempotent');
  resetChromeSurfaces();

  const surfaces = await readModule('chrome/surfaces.ts');
  assert.ok(surfaces.includes('readonly hatchEdit: boolean'));
  assert.ok(surfaces.includes('export function openHatchEdit()'));
  assert.ok(surfaces.includes('export function closeHatchEdit()'));
  assert.ok(surfaces.includes('if (!state.hatchEdit) return;'), 'the close is idempotent');

  const chrome = await readModule('components/ChromeSurfaces.tsx');
  assert.ok(chrome.includes('import { HatchEditDialog }'));
  assert.ok(chrome.includes('<HatchEditDialog onClose={closeHatchEdit} />'));

  const app = await readModule('App.tsx');
  assert.ok(app.includes('openHatchEdit,'), 'the shell host answers the selector');
  assert.ok(app.includes('openHatchEdit: openHatchEdit') || app.includes('    openHatchEdit,'),
    'the host object names the opener');

  const selectors = await readModule('commands/local-selectors.ts');
  assert.ok(selectors.includes("case 'hatchEdit': openHatchEdit(); break;"));
  assert.ok(selectors.includes('isHatchEditDialogCommand'), 'the bare token is the selector');
});
export { CJK, DEV_TONE, GRADIENT_EDIT, PATTERN_EDIT, PRODUCT, SOLID_EDIT, en, zh };
