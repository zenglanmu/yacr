// Hatch Edit dialog contract (bare `HATCHEDIT`).
//
// The Rust lane is the authority for the write: the dialog only assembles the
// typed `HATCHEDIT <option>` lines the host already implements (one option per
// line), the fields come from `cad_status.hatchEdit`, and a value the grammar
// cannot express is refused locally instead of being sent. This suite pins the
// frontend surface: the bare-token routing (argument forms never intercepted),
// the projection narrowing, the real-vs-pending split, the exact command
// spelling, the chrome-surface wiring and the bilingual copy.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import { localSelectorFor } from '../src/commands/local-selectors.ts';
import {
  HATCH_EDIT_ASSOCIATION,
  HATCH_EDIT_FIELDS,
  HATCH_EDIT_PENDING,
  decimal,
  hatchEditDraftFrom,
  hatchEditAssociationState,
  hatchEditFieldKey,
  hatchEditFieldState,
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
  loopCount: 2,
  associative: false,
};

const SOLID_EDIT: CadHatchEditStatus = {
  ...PATTERN_EDIT,
  fill: 'solid',
  pattern: null,
  scale: null,
  angle: null,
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
  ];
  for (const row of broken) {
    assert.equal(hatchEditStatusOf({ hatchEdit: row }), null, JSON.stringify(row));
  }
  // A gradient block that parses is kept verbatim.
  const gradient = hatchEditStatusOf({
    hatchEdit: { ...PATTERN_EDIT, fill: 'gradient', gradient: { name: 'SPHERICAL', twoColor: false } },
  });
  assert.deepEqual(gradient?.gradient, { name: 'SPHERICAL', twoColor: false });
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
  // A solid fill has no pattern fields to seed.
  const solid = hatchEditDraftFrom(SOLID_EDIT);
  assert.equal(solid.pattern, '');
  assert.equal(solid.angle, '');
  assert.equal(solid.scale, '');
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
    style: 'OUTER',
    color: { kind: 'aci', aci: 30 },
    transparency: { kind: 'percent', percent: 40 },
    layer: 'HATCH 2',
  };
  const plan = hatchEditPlan(PATTERN_EDIT, draft);
  assert.deepEqual(plan.problems, []);
  assert.deepEqual(plan.lines, [
    'HATCHEDIT PATTERN ANSI37',
    'HATCHEDIT PATTERNTYPE CUSTOM',
    'HATCHEDIT ANGLE 30',
    'HATCHEDIT SCALE 4',
    'HATCHEDIT STYLE OUTER',
    'HATCHEDIT COLOR 30',
    'HATCHEDIT TRANSPARENCY 40',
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

test('a non-pattern fill ignores the pattern fields instead of sending refused options', () => {
  const draft: HatchEditDraft = {
    ...hatchEditDraftFrom(SOLID_EDIT),
    pattern: 'ANSI31',
    angle: '45',
    scale: '2',
    style: 'IGNORE',
  };
  const plan = hatchEditPlan(SOLID_EDIT, draft);
  assert.deepEqual(plan.problems, []);
  assert.deepEqual(plan.lines, ['HATCHEDIT STYLE IGNORE']);
  assert.equal(hatchEditFieldState(SOLID_EDIT, 'pattern'), 'patternOnly');
  assert.equal(hatchEditFieldState(SOLID_EDIT, 'angle'), 'patternOnly');
  assert.equal(hatchEditFieldState(SOLID_EDIT, 'scale'), 'patternOnly');
  assert.equal(hatchEditFieldState(SOLID_EDIT, 'layer'), 'live');
  assert.equal(hatchEditFieldState(PATTERN_EDIT, 'pattern'), 'live');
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

test('every real field names the option it writes and every pending row carries a reason', () => {
  const options = HATCH_EDIT_FIELDS.map(field => field.option);
  assert.deepEqual(options, [
    'PATTERNTYPE', 'PATTERN', 'ANGLE', 'SCALE', 'COLOR', 'TRANSPARENCY', 'LAYER', 'STYLE',
  ]);
  assert.equal(hatchEditFieldKey('patternType'), 'hatch_edit.field.pattern_type');
  assert.equal(hatchEditFieldKey('scale'), 'hatch_edit.field.scale');
  const ids = HATCH_EDIT_PENDING.map(row => row.id);
  assert.deepEqual(ids, [
    'gradient', 'customPatternFile', 'boundaries', 'annotative', 'preview',
    'inheritProperties',
  ]);
  for (const row of HATCH_EDIT_PENDING) {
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

test('OK and Apply go through the one funnel and never a second writer', async () => {
  const dialog = await readModule('components/HatchEditDialog.tsx');
  assert.ok(dialog.includes('shell.submitCommand(line)'), 'the one command funnel');
  assert.equal(/cad_command|invoke\(/.test(dialog), false, 'no direct IPC in the dialog');
  assert.ok(dialog.includes("t('dialog.options.apply')"));
  assert.ok(dialog.includes("t('dialog.options.help_pending')"), 'Help is the shared pending sentence');
  assert.ok(dialog.includes('data-pending'), 'the unwritable controls are marked pending');
  assert.equal(PRODUCT.test(dialog), false, 'no reference product name');
  assert.equal(CJK.test(dialog), false, 'no hardcoded CJK (i18n only)');

  const model = await readModule('cad/hatch-edit.ts');
  assert.equal(PRODUCT.test(model), false);
  assert.equal(CJK.test(model), false);
});

test('the dialog copy is bilingual and free of reference-product wording', () => {
  const keys = [
    'hatch_edit.title',
    'hatch_edit.hint',
    'hatch_edit.no_document',
    'hatch_edit.no_selection',
    'hatch_edit.fill.solid',
    'hatch_edit.fill.pattern',
    'hatch_edit.fill.gradient',
    'hatch_edit.target',
    'hatch_edit.pattern_placeholder',
    'hatch_edit.color.bylayer',
    'hatch_edit.color.aci',
    'hatch_edit.color.keep_stored',
    'hatch_edit.color.byblock_note',
    'hatch_edit.color.truecolour_note',
    'hatch_edit.transparency.bylayer',
    'hatch_edit.transparency.percent',
    'hatch_edit.transparency.keep_stored',
    'hatch_edit.pattern_only_reason',
    'hatch_edit.gradient_stored',
    'hatch_edit.gradient.two_color',
    'hatch_edit.gradient.single_color',
    'hatch_edit.real_fields',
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
    'hatch_edit.field.associative',
    'hatch_edit.associative.yes',
    'hatch_edit.associative.no',
    'hatch_edit.disassociate',
    'hatch_edit.associate.hint',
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
    assert.equal(en[key].trim().length > 0, true, `en ${key} is not empty`);
  }
  // The English copy is English and the Chinese copy is Chinese.
  assert.equal(CJK.test(en['hatch_edit.title']), false);
  assert.equal(CJK.test(zh['hatch_edit.title']), true);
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
