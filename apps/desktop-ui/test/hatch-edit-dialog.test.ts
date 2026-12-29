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
import { CJK, DEV_TONE, GRADIENT_EDIT, PATTERN_EDIT, PRODUCT, SOLID_EDIT, en, zh } from "./bare-selector.ts";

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
