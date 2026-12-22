// Hatch Edit dialog contract (bare `HATCHEDIT`).
//
// The Rust lane is the authority for the write: the dialog only assembles the
// typed `HATCHEDIT <option>` lines the host already implements (one option per
// line), the fields come from `cad_status.hatchEdit`, and a value the grammar
// cannot express is refused locally instead of being sent. This suite pins the
// frontend surface: the bare-token routing (argument forms never intercepted),
// the projection narrowing (including the additive pattern origin and its old-
// host degradation), the real-vs-disabled split, the exact command spelling of
// the fields, the fill switch and the two result actions, the two-tab dialog
// structure, and the bilingual copy with no development wording.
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

test('the dialog has the two tabs and the reference groups, with no separate writer', async () => {
  const dialog = await readModule('components/HatchEditDialog.tsx');
  const pages = await readModule('components/HatchEditTabPages.tsx');
  assert.ok(dialog.includes('shell.submitCommand(line)'), 'the one command funnel');
  assert.equal(/cad_command|invoke\(/.test(dialog), false, 'no direct IPC in the dialog');
  assert.equal(/cad_command|invoke\(/.test(pages), false, 'no direct IPC in the pages');
  // The official footer: Preview / OK / Cancel / Help plus More Options; no Apply.
  assert.ok(dialog.includes("t('dialog.options.ok')"));
  assert.ok(dialog.includes("t('dialog.options.cancel')"));
  assert.ok(dialog.includes("t('dialog.options.help')"));
  assert.ok(dialog.includes("t('dialog.options.help_pending')"), 'Help is the shared pending sentence');
  assert.equal(dialog.includes("t('dialog.options.apply')"), false, 'no extra Apply in the reference footer');
  assert.ok(dialog.includes('data-pending'), 'the unwritable controls are marked pending');
  assert.ok(dialog.includes('role="tablist"'));
  assert.ok(dialog.includes("t(entry === 'hatch' ? 'hatch_edit.tab.hatch' : 'hatch_edit.tab.gradient')"));
  assert.ok(dialog.includes('<HatchEditHatchPage'));
  assert.ok(dialog.includes('<HatchEditGradientPage'));
  // The reference groups: left Type and pattern / Angle and scale / Hatch origin,
  // right Boundaries / Options (with the more options behind the expander).
  for (const key of [
    'hatch_edit.group.type_pattern',
    'hatch_edit.group.angle_scale',
    'hatch_edit.group.origin',
    'hatch_edit.group.fill_type',
    'hatch_edit.group.gradient',
  ]) {
    assert.ok(pages.includes(key), `page group ${key}`);
  }
  for (const key of [
    'ribbon.panel.hatch_boundaries',
    'ribbon.panel.hatch_options',
    'hatch_edit.more_options',
  ]) {
    assert.ok(dialog.includes(key), `dialog group ${key}`);
  }
  // Real write paths surfaced by the dialog.
  for (const reference of [
    'HATCH_EDIT_ACTIONS.recreateBoundary',
    'HATCH_EDIT_ACTIONS.separate',
    'HATCH_EDIT_ASSOCIATION.disassociate',
  ]) {
    assert.ok(dialog.includes(reference), reference);
  }
  // No preview picture and no development wording in the sources.
  for (const source of [dialog, pages]) {
    assert.equal(PRODUCT.test(source), false, 'no reference product name');
    assert.equal(CJK.test(source), false, 'no hardcoded CJK (i18n only)');
    assert.equal(/hatch_edit\.hint|hatch_edit\.real_fields|hatch_edit\.pattern_only_reason/.test(source), false);
  }
  const model = await readModule('cad/hatch-edit.ts');
  assert.equal(PRODUCT.test(model), false);
  assert.equal(CJK.test(model), false);
});

test('the dialog copy is bilingual, free of reference-product wording and development tone', () => {
  const keys = [
    'hatch_edit.applied',
    'hatch_edit.associate.hint',
    'hatch_edit.background.none',
    'hatch_edit.boundary.add_pick_points',
    'hatch_edit.boundary.add_select_objects',
    'hatch_edit.boundary.recreate',
    'hatch_edit.boundary.remove',
    'hatch_edit.boundary.select_objects',
    'hatch_edit.boundary_set',
    'hatch_edit.disassociate',
    'hatch_edit.draw_order.boundary',
    'hatch_edit.draw_order.front',
    'hatch_edit.draw_order.keep',
    'hatch_edit.gradient.angle',
    'hatch_edit.gradient.centered',
    'hatch_edit.gradient.colors',
    'hatch_edit.gradient.one_color',
    'hatch_edit.gradient.shade',
    'hatch_edit.gradient.two_color',
    'hatch_edit.gradient_stored',
    'hatch_edit.group.angle_scale',
    'hatch_edit.group.fill_type',
    'hatch_edit.group.gradient',
    'hatch_edit.group.origin',
    'hatch_edit.group.type_pattern',
    'hatch_edit.more_options',
    'hatch_edit.no_document',
    'hatch_edit.no_selection',
    'hatch_edit.option.inherit',
    'hatch_edit.origin.default_extents',
    'hatch_edit.origin.set_new',
    'hatch_edit.origin.specified',
    'hatch_edit.origin.x',
    'hatch_edit.origin.y',
    'hatch_edit.pattern_only',
    'hatch_edit.pattern_placeholder',
    'hatch_edit.preview',
    'hatch_edit.tab.gradient',
    'hatch_edit.tab.hatch',
    'hatch_edit.tabs',
    'hatch_edit.target',
    'hatch_edit.title',
    'hatch_edit.unavailable',
    'hatch_edit.unchanged',
    'hatch_edit.color.bylayer',
    'hatch_edit.color.aci',
    'hatch_edit.color.keep_stored',
    'hatch_edit.color.byblock_note',
    'hatch_edit.color.truecolour_note',
    'hatch_edit.transparency.bylayer',
    'hatch_edit.transparency.percent',
    'hatch_edit.transparency.keep_stored',
    'hatch_edit.unchanged',
    'hatch_edit.applied',
    'hatch_edit.error.failed',
    'hatch_edit.error.partial',
    'hatch_edit.error.pattern_name',
    'hatch_edit.error.angle',
    'hatch_edit.error.scale',
    'hatch_edit.error.color',
    'hatch_edit.error.transparency',
    'hatch_edit.error.layer',
    'hatch_edit.error.origin',
    'hatch_edit.field.associative',
    ...HATCH_EDIT_FIELDS.map(field => field.labelKey),
    ...HATCH_EDIT_PENDING.flatMap(row => [row.labelKey, row.reasonKey]).filter(key => key.startsWith('hatch_edit.')),
    'hatch_edit.pattern_type.user',
    'hatch_edit.pattern_type.predefined',
    'hatch_edit.pattern_type.custom',
  ];
  for (const key of keys) {
    assert.ok(en[key], `en ${key}`);
    assert.ok(zh[key], `zh ${key}`);
    assert.equal(PRODUCT.test(en[key]), false, `en ${key} names no reference product`);
    assert.equal(PRODUCT.test(zh[key]), false, `zh ${key} names no reference product`);
    assert.equal(DEV_TONE.test(en[key]), false, `en ${key} has no development tone`);
    assert.equal(DEV_TONE.test(zh[key]), false, `zh ${key} has no development tone`);
    assert.equal(en[key].trim().length > 0, true, `en ${key} is not empty`);
  }
  // The English copy is English and the Chinese copy is Chinese.
  assert.equal(CJK.test(en['hatch_edit.title']), false);
  assert.equal(CJK.test(zh['hatch_edit.title']), true);
  // The development-toned rows and long pending explanations are gone.
  for (const removed of [
    'hatch_edit.hint',
    'hatch_edit.real_fields',
    'hatch_edit.pattern_only_reason',
    'hatch_edit.pending.gradient',
    'hatch_edit.pending.gradient.reason',
    'hatch_edit.pending.boundaries.reason',
    'hatch_edit.pending.preview',
    'hatch_edit.pending.preview.reason',
    'hatch_edit.associative.yes',
    'hatch_edit.associative.no',
    'hatch_edit.gradient.single_color',
  ]) {
    assert.equal(removed in en, false, `en still has ${removed}`);
    assert.equal(removed in zh, false, `zh still has ${removed}`);
  }
  // Placeholder sets match for the parameterised rows.
  const placeholder = /(?<!\\)\{([A-Za-z_][A-Za-z0-9_]*)\}/g;
  for (const key of ['hatch_edit.target', 'hatch_edit.applied', 'hatch_edit.error.failed',
    'hatch_edit.error.partial', 'hatch_edit.gradient_stored']) {
    assert.deepEqual(
      [...en[key].matchAll(placeholder)].map(match => match[1]).sort(),
      [...zh[key].matchAll(placeholder)].map(match => match[1]).sort(),
      key,
    );
  }
});

test('the association row is real: DISASSOCIATE is submitted and no pending row claims otherwise', () => {
  assert.equal(hatchEditAssociationState(null), 'missing');
  assert.equal(hatchEditAssociationState(PATTERN_EDIT), 'unassociated');
  assert.equal(hatchEditAssociationState({ ...PATTERN_EDIT, associative: true }), 'associated');
  assert.equal(HATCH_EDIT_ASSOCIATION.associate, 'HATCHEDIT ASSOCIATE');
  assert.equal(HATCH_EDIT_ASSOCIATION.disassociate, 'HATCHEDIT DISASSOCIATE');
  assert.equal(HATCH_EDIT_PENDING.some(row => row.id === 'associative'), false,
    'association editing is no longer a pending row');
});
