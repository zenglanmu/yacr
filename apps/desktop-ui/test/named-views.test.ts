// View Manager (bare VIEW dialog) model and source contract.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import {
  NAMED_VIEW_CURRENT,
  NAMED_VIEW_PROPERTY_GROUPS,
  NEW_VIEW_TABS,
  formatNamedViewNumber,
  isNamedViewsDialogCommand,
  namedViewActionCommand,
  namedViewActionDisabledReason,
  namedViewActionTransition,
  namedViewActions,
  namedViewActiveSpace,
  namedViewCurrentValueKey,
  namedViewDeleteCommand,
  namedViewFilter,
  namedViewFovText,
  namedViewNameErrorKey,
  namedViewPendingKey,
  namedViewPointText,
  namedViewPropertyValue,
  namedViewRestoreCommand,
  namedViewSaveCommand,
  namedViewSelected,
  namedViewSelectionIs,
  namedViewSelectionKey,
  namedViewSpaceKey,
  namedViewStoredRows,
  namedViewSuccessKey,
  namedViewTree,
  newViewTabStep,
  quoteNamedViewName,
} from '../src/cad/named-views.ts';
import { localSelectorFor } from '../src/commands/local-selectors.ts';
import { commandTextForHost, splitCommandText } from '../src/commands/command-text.ts';
import { ARGUMENT_COMMANDS } from '../src/commands/gating.ts';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');

const views = [
  { name: 'Plan', is3d: false, space: 'model' },
  { name: 'Iso', is3d: true, space: 'model' },
  { name: 'Sheet A', is3d: false, space: 'paper' },
  { name: 'Block View', is3d: true, space: 'block' },
];

function rowByKey(key) {
  for (const group of NAMED_VIEW_PROPERTY_GROUPS) {
    for (const row of group.rows) {
      if (row.key === key) return row;
    }
  }
  return null;
}

test('bare VIEW is the dialog selector while VIEW <args> stays an argument command', () => {
  assert.equal(isNamedViewsDialogCommand('VIEW'), true);
  assert.equal(isNamedViewsDialogCommand(' view '), true);
  assert.equal(isNamedViewsDialogCommand('VIEW SAVE A'), false);
  assert.equal(isNamedViewsDialogCommand('VIEWER'), false);
  assert.deepEqual(localSelectorFor('VIEW', 'desktop'), { kind: 'namedViews' });
  assert.deepEqual(localSelectorFor('view', 'mobile'), { kind: 'namedViews' });
  assert.equal(localSelectorFor('VIEW SAVE Front', 'desktop'), null);
  assert.equal(localSelectorFor('VIEW RESTORE Front', 'desktop'), null);
});

test('named view command builders quote names and keep the host VIEW grammar', () => {
  assert.equal(namedViewNameErrorKey(''), 'named_views.error.name_required');
  assert.equal(namedViewNameErrorKey('   '), 'named_views.error.name_required');
  assert.equal(namedViewNameErrorKey('a\nb'), 'named_views.error.name_invalid');
  assert.equal(namedViewNameErrorKey('Plan "A"'), 'named_views.error.name_quote');
  assert.equal(namedViewNameErrorKey('WINDOW'), null, 'VIEW SAVE has no WINDOW form');
  assert.equal(namedViewNameErrorKey('Window frame'), null);
  assert.equal(quoteNamedViewName(' Plan A '), '"Plan A"');
  assert.equal(quoteNamedViewName('Plan "A"'), null);
  assert.equal(namedViewSaveCommand(' Plan A '), 'VIEW SAVE "Plan A"');
  assert.equal(namedViewSaveCommand(''), null);
  assert.equal(namedViewSaveCommand('a\tb'), null);
  assert.equal(namedViewSaveCommand('Plan "A"'), null);
  assert.equal(namedViewRestoreCommand('Front'), 'VIEW RESTORE "Front"');
  assert.equal(namedViewRestoreCommand('  Level 1  '), 'VIEW RESTORE "Level 1"');
  assert.equal(namedViewRestoreCommand(''), null);
  assert.equal(namedViewRestoreCommand('Plan "A"'), null);
  assert.equal(namedViewDeleteCommand('Front'), 'VIEW DELETE "Front"');
  assert.equal(namedViewDeleteCommand('a\nb'), null);
  assert.equal(namedViewActionCommand('restore', 'Plan A'), 'VIEW RESTORE "Plan A"');
  assert.equal(namedViewActionCommand('delete', 'Plan A'), 'VIEW DELETE "Plan A"');
  assert.equal(namedViewActionCommand('save', 'Plan A'), 'VIEW SAVE "Plan A"');
  assert.equal(namedViewSpaceKey('model'), 'named_views.space.model');
  assert.equal(namedViewSpaceKey('paper'), 'named_views.space.paper');
  assert.equal(namedViewSpaceKey('block'), 'named_views.space.block');
  assert.equal(namedViewSpaceKey('other'), 'named_views.space.model');
});

test('VIEW admission accepts quoted names, preserves name case and rejects bad quotes', () => {
  const view = ARGUMENT_COMMANDS.VIEW;
  assert.ok(view);
  for (const line of [
    'SAVE "Plan A"',
    'RESTORE "Level 1"',
    'DELETE "Plan A"',
    'LIST',
    'save Plan A',
  ]) {
    assert.equal(view.parse(line), true, line);
  }
  for (const line of [
    '',
    'SAVE',
    'SAVE ""',
    'SAVE "unterminated',
    'SAVE "A" extra',
    'RESTORE "A""B"',
    'LIST extra',
    'BOGUS',
  ]) {
    assert.equal(view.parse(line), false, line);
  }
  const line = 'VIEW SAVE "Plan A"';
  assert.equal(commandTextForHost(splitCommandText(line), line), line);
  const typed = 'view RESTORE "Level 1"';
  assert.equal(
    commandTextForHost(splitCommandText(typed), typed),
    'VIEW RESTORE "Level 1"',
    'the selector is normalized while the quoted name keeps its case',
  );
});

test('Views tree groups real rows by space and keeps Preset Views pending', () => {
  const tree = namedViewTree(views);
  assert.equal(tree.labelKey, 'named_views.tree.label');
  assert.equal(tree.currentLabelKey, 'named_views.tree.current');
  assert.deepEqual(tree.groups.map(group => group.id), ['model', 'layout', 'block', 'preset']);
  assert.deepEqual(tree.groups[0].views.map(view => view.name), ['Plan', 'Iso']);
  assert.deepEqual(tree.groups[1].views.map(view => view.name), ['Sheet A']);
  assert.deepEqual(tree.groups[2].views.map(view => view.name), ['Block View']);
  assert.equal(tree.groups[0].pending, false);
  assert.equal(tree.groups[2].pending, false);
  assert.equal(tree.groups[3].pending, true);
  assert.equal(tree.groups[3].views.length, 0);
  // No Block Views group when the host has no block-space rows.
  const plain = namedViewTree(views.filter(view => view.space !== 'block'));
  assert.deepEqual(plain.groups.map(group => group.id), ['model', 'layout', 'preset']);
  // Local filter is case-insensitive and matches names only.
  assert.deepEqual(namedViewFilter(views, ' iso ').map(view => view.name), ['Iso']);
  assert.equal(namedViewFilter(views, '').length, 4);
  const filtered = namedViewTree(views, 'sheet');
  assert.deepEqual(filtered.groups.find(group => group.id === 'layout')?.views.map(view => view.name), ['Sheet A']);
  assert.deepEqual(filtered.groups.find(group => group.id === 'model')?.views, []);
  // A document with no saved views still builds the honest empty tree.
  const empty = namedViewTree([]);
  assert.deepEqual(empty.groups.map(group => group.id), ['model', 'layout', 'preset']);
  assert.equal(empty.groups.every(group => group.views.length === 0), true);
  assert.equal(empty.groups[2].pending, true);
});

test('selection helpers and the Current View line use the real active space', () => {
  assert.equal(namedViewActiveSpace(undefined), 'model');
  assert.equal(namedViewActiveSpace({ kind: 'model' }), 'model');
  assert.equal(namedViewActiveSpace({ kind: 'paper', id: 2 }), 'paper');
  assert.equal(namedViewCurrentValueKey({ kind: 'model' }), 'named_views.current_view.model');
  assert.equal(namedViewCurrentValueKey({ kind: 'paper', id: 2 }), 'named_views.current_view.paper');
  assert.equal(namedViewSelectionKey(NAMED_VIEW_CURRENT), 'current');
  assert.equal(namedViewSelectionKey({ kind: 'view', name: 'Iso' }), 'view:Iso');
  assert.equal(namedViewSelectionIs({ kind: 'view', name: 'Iso' }, 'Iso'), true);
  assert.equal(namedViewSelectionIs(NAMED_VIEW_CURRENT, 'Iso'), false);
  assert.equal(namedViewSelected(views, { kind: 'view', name: 'Iso' })?.space, 'model');
  assert.equal(namedViewSelected(views, { kind: 'view', name: 'Missing' }), null);
  assert.equal(namedViewSelected(views, NAMED_VIEW_CURRENT), null);
});

test('property groups follow the official order with real read-back and honest pending reasons', () => {
  assert.deepEqual(
    NAMED_VIEW_PROPERTY_GROUPS.map(group => group.id),
    ['general', 'animation', 'view', 'clipping'],
  );
  assert.deepEqual(
    NAMED_VIEW_PROPERTY_GROUPS.map(group => group.labelKey),
    ['named_views.group.general', 'named_views.group.animation',
      'named_views.group.view', 'named_views.group.clipping'],
  );
  const general = NAMED_VIEW_PROPERTY_GROUPS[0];
  assert.deepEqual(general.rows.slice(0, 3).map(row => row.key), ['name', 'space', 'type']);
  assert.deepEqual(general.rows.slice(0, 3).map(row => row.valueKind), ['name', 'space', 'type']);
  assert.deepEqual(general.rows.slice(3).map(row => row.key), [
    'category', 'viewport_association', 'ucs', 'restore_ortho_ucs', 'set_relative_to',
    'layer_snapshot', 'annotation_scale', 'visual_style', 'background', 'live_section',
  ]);
  assert.equal(general.rows.slice(3).every(row => row.valueKind === 'pending'), true);
  assert.equal(
    general.rows.slice(3).every(row => row.pendingReason === 'not_stored'),
    true,
    'General fields have no stored field in the saved-view model',
  );
  const animation = NAMED_VIEW_PROPERTY_GROUPS[1];
  assert.equal(animation.rows.length, 22);
  assert.equal(animation.rows.every(row => row.valueKind === 'pending'), true);
  assert.equal(animation.rows.every(row => row.pendingReason === 'not_stored'), true);
  const view = NAMED_VIEW_PROPERTY_GROUPS[2];
  assert.deepEqual(view.rows.map(row => row.key), [
    'camera_x', 'camera_y', 'camera_z', 'target_x', 'target_y', 'target_z',
    'roll_angle', 'height', 'width', 'perspective', 'lens_length', 'field_of_view',
  ]);
  assert.deepEqual(view.rows.map(row => row.valueKind), [
    'camera_x', 'camera_y', 'camera_z', 'target_x', 'target_y', 'target_z',
    'pending', 'pending', 'pending', 'perspective', 'pending', 'field_of_view',
  ]);
  for (const key of ['roll_angle', 'height', 'width', 'lens_length']) {
    assert.equal(rowByKey(key)?.pendingReason, 'not_stored', key);
  }
  const clipping = NAMED_VIEW_PROPERTY_GROUPS[3];
  assert.deepEqual(clipping.rows.map(row => row.key), ['front_plane', 'back_plane', 'clipping']);
  assert.equal(clipping.rows.every(row => row.valueKind === 'pending'), true);
  assert.equal(clipping.rows.every(row => row.pendingReason === 'not_stored'), true);

  // A legacy host row (no additive camera/workPlane/viewRange): only
  // Name/Space/Display type are real; every stored-but-unprojected camera row
  // says `not_projected`, while genuinely unmodeled fields say `not_stored`.
  const iso = views[1];
  const pendingOf = (key: string, reason: string) => ({
    kind: 'pending' as const,
    reason,
  });
  assert.deepEqual(
    namedViewPropertyValue(rowByKey('name'), { kind: 'view', name: 'Iso' }, iso, { kind: 'model' }),
    { kind: 'text', text: 'Iso' },
  );
  assert.deepEqual(
    namedViewPropertyValue(rowByKey('space'), { kind: 'view', name: 'Iso' }, iso, { kind: 'model' }),
    { kind: 'key', key: 'named_views.space.model' },
  );
  assert.deepEqual(
    namedViewPropertyValue(rowByKey('type'), { kind: 'view', name: 'Iso' }, iso, { kind: 'model' }),
    { kind: 'key', key: 'named_views.kind.3d' },
  );
  assert.deepEqual(
    namedViewPropertyValue(rowByKey('type'), { kind: 'view', name: 'Sheet A' }, views[2], { kind: 'model' }),
    { kind: 'key', key: 'named_views.kind.2d' },
  );
  for (const key of ['camera_x', 'camera_y', 'camera_z', 'target_x', 'target_y', 'target_z',
    'perspective', 'field_of_view']) {
    assert.deepEqual(
      namedViewPropertyValue(rowByKey(key), { kind: 'view', name: 'Iso' }, iso, { kind: 'model' }),
      pendingOf(key, 'not_projected'),
      key,
    );
  }
  for (const key of ['roll_angle', 'height', 'width', 'lens_length',
    'front_plane', 'back_plane', 'clipping']) {
    assert.deepEqual(
      namedViewPropertyValue(rowByKey(key), { kind: 'view', name: 'Iso' }, iso, { kind: 'model' }),
      pendingOf(key, 'not_stored'),
      key,
    );
  }
  // Current row: real Name/Space; display type and camera fields unprojected,
  // genuinely unmodeled fields not stored.
  assert.deepEqual(
    namedViewPropertyValue(rowByKey('name'), NAMED_VIEW_CURRENT, null, { kind: 'model' }),
    { kind: 'key', key: 'named_views.tree.current' },
  );
  assert.deepEqual(
    namedViewPropertyValue(rowByKey('space'), NAMED_VIEW_CURRENT, null, { kind: 'paper', id: 1 }),
    { kind: 'key', key: 'named_views.space.paper' },
  );
  assert.deepEqual(
    namedViewPropertyValue(rowByKey('type'), NAMED_VIEW_CURRENT, null, { kind: 'model' }),
    pendingOf('type', 'not_projected'),
  );
  assert.deepEqual(
    namedViewPropertyValue(rowByKey('camera_x'), NAMED_VIEW_CURRENT, null, { kind: 'model' }),
    pendingOf('camera_x', 'not_projected'),
  );
  assert.deepEqual(
    namedViewPropertyValue(rowByKey('height'), NAMED_VIEW_CURRENT, null, { kind: 'model' }),
    pendingOf('height', 'not_stored'),
  );
  assert.deepEqual(
    namedViewPropertyValue(rowByKey('name'), { kind: 'view', name: 'Missing' }, null, { kind: 'model' }),
    pendingOf('name', 'not_projected'),
  );
  assert.equal(namedViewPendingKey('not_stored'), 'named_views.pending.not_stored');
  assert.equal(namedViewPendingKey('not_projected'), 'named_views.pending.not_projected');
  assert.equal(namedViewPendingKey('not_applicable'), 'named_views.pending.not_applicable');
});

const orthoWorkPlane = {
  origin: [0, 0, 0.5],
  u: [1, 0, 0],
  v: [0, 1, 0],
};
const orthoRange = {
  top: 3, cut: 1.5, bottom: 0, depth: -1.5,
  crop: { minX: -10, minY: -5, maxX: 10, maxY: 5 },
};
const orthoView = {
  name: 'Plan', is3d: false, space: 'model',
  camera: {
    eye: [1.5, -2, 3], target: [0, 0, 0.5], up: [0, 0, 1],
    projection: 'orthographic', orthoScale: 2.5,
  },
  workPlane: orthoWorkPlane,
  viewRange: orthoRange,
};
const perspView = {
  name: 'Iso', is3d: true, space: 'model',
  camera: {
    eye: [10, 20, 30], target: [0, 0, 0], up: [0, 1, 0],
    projection: 'perspective', perspectiveFovRadians: Math.PI / 4,
  },
  workPlane: { origin: [1, 2, 3], u: [1, 0, 0], v: [0, 0, 1] },
  viewRange: { top: 2, cut: 1, bottom: 0, depth: -1 },
};

test('saved views show their own real camera values and pending counts stay exact', () => {
  const planSelection = { kind: 'view' as const, name: 'Plan' };
  const isoSelection = { kind: 'view' as const, name: 'Iso' };
  const realValue = (key: string, view: unknown, selection: unknown) =>
    namedViewPropertyValue(rowByKey(key), selection as never, view as never, { kind: 'model' });

  assert.deepEqual(realValue('camera_x', orthoView, planSelection), { kind: 'text', text: '1.5' });
  assert.deepEqual(realValue('camera_y', orthoView, planSelection), { kind: 'text', text: '-2' });
  assert.deepEqual(realValue('camera_z', orthoView, planSelection), { kind: 'text', text: '3' });
  assert.deepEqual(realValue('target_x', orthoView, planSelection), { kind: 'text', text: '0' });
  assert.deepEqual(realValue('target_y', orthoView, planSelection), { kind: 'text', text: '0' });
  assert.deepEqual(realValue('target_z', orthoView, planSelection), { kind: 'text', text: '0.5' });
  assert.deepEqual(realValue('perspective', orthoView, planSelection), {
    kind: 'key', key: 'named_views.value.no',
  });
  assert.deepEqual(realValue('field_of_view', orthoView, planSelection), {
    kind: 'pending', reason: 'not_applicable',
  });

  // Selecting a different view shows that view's own stored values.
  assert.deepEqual(realValue('camera_x', perspView, isoSelection), { kind: 'text', text: '10' });
  assert.deepEqual(realValue('camera_z', perspView, isoSelection), { kind: 'text', text: '30' });
  assert.deepEqual(realValue('target_y', perspView, isoSelection), { kind: 'text', text: '0' });
  assert.deepEqual(realValue('perspective', perspView, isoSelection), {
    kind: 'key', key: 'named_views.value.yes',
  });
  assert.deepEqual(realValue('field_of_view', perspView, isoSelection), {
    kind: 'text', text: '45°',
  });

  const count = (view: unknown, selection: unknown) => {
    let total = 0;
    let pending = 0;
    for (const group of NAMED_VIEW_PROPERTY_GROUPS) {
      for (const row of group.rows) {
        total += 1;
        const value = namedViewPropertyValue(
          row,
          selection as never,
          view as never,
          { kind: 'model' },
        );
        if (value.kind === 'pending') pending += 1;
      }
    }
    return { total, pending, real: total - pending };
  };
  assert.deepEqual(count(perspView, isoSelection), { total: 50, pending: 39, real: 11 });
  assert.deepEqual(count(orthoView, planSelection), { total: 50, pending: 40, real: 10 });
  // A legacy host row without the additive camera keeps the original 47/50 pending.
  assert.deepEqual(count(views[1], isoSelection), { total: 50, pending: 47, real: 3 });
  assert.deepEqual(count(null, NAMED_VIEW_CURRENT), { total: 50, pending: 48, real: 2 });
});

test('stored camera/work-plane/view-range rows show real values and never fabricate', () => {
  const byKey = (view: unknown, key: string) =>
    namedViewStoredRows(view as never).find(row => row.key === key)?.value;
  const expectedKeys = [
    'camera_up', 'projection', 'ortho_scale', 'perspective_fov',
    'work_plane_origin', 'work_plane_u', 'work_plane_v',
    'view_range_top', 'view_range_cut', 'view_range_bottom', 'view_range_depth',
    'view_range_crop',
  ];
  assert.deepEqual(namedViewStoredRows(orthoView as never).map(row => row.key), expectedKeys);
  assert.deepEqual(byKey(orthoView, 'camera_up'), { kind: 'text', text: '(0, 0, 1)' });
  assert.deepEqual(byKey(orthoView, 'projection'), {
    kind: 'key', key: 'named_views.projection.orthographic',
  });
  assert.deepEqual(byKey(orthoView, 'ortho_scale'), { kind: 'text', text: '2.5' });
  assert.deepEqual(byKey(orthoView, 'perspective_fov'), {
    kind: 'pending', reason: 'not_applicable',
  });
  assert.deepEqual(byKey(orthoView, 'work_plane_origin'), { kind: 'text', text: '(0, 0, 0.5)' });
  assert.deepEqual(byKey(orthoView, 'work_plane_u'), { kind: 'text', text: '(1, 0, 0)' });
  assert.deepEqual(byKey(orthoView, 'work_plane_v'), { kind: 'text', text: '(0, 1, 0)' });
  assert.deepEqual(byKey(orthoView, 'view_range_top'), { kind: 'text', text: '3' });
  assert.deepEqual(byKey(orthoView, 'view_range_cut'), { kind: 'text', text: '1.5' });
  assert.deepEqual(byKey(orthoView, 'view_range_bottom'), { kind: 'text', text: '0' });
  assert.deepEqual(byKey(orthoView, 'view_range_depth'), { kind: 'text', text: '-1.5' });
  assert.deepEqual(byKey(orthoView, 'view_range_crop'), {
    kind: 'text', text: '(-10, -5) - (10, 5)',
  });

  assert.deepEqual(byKey(perspView, 'camera_up'), { kind: 'text', text: '(0, 1, 0)' });
  assert.deepEqual(byKey(perspView, 'projection'), {
    kind: 'key', key: 'named_views.projection.perspective',
  });
  assert.deepEqual(byKey(perspView, 'perspective_fov'), { kind: 'text', text: '0.7854' });
  assert.deepEqual(byKey(perspView, 'ortho_scale'), { kind: 'pending', reason: 'not_applicable' });
  assert.deepEqual(byKey(perspView, 'work_plane_origin'), { kind: 'text', text: '(1, 2, 3)' });
  assert.deepEqual(byKey(perspView, 'work_plane_v'), { kind: 'text', text: '(0, 0, 1)' });
  assert.deepEqual(byKey(perspView, 'view_range_top'), { kind: 'text', text: '2' });
  assert.deepEqual(byKey(perspView, 'view_range_crop'), {
    kind: 'key', key: 'named_views.value.none',
  });

  // Legacy row: absent additive blocks are pending, never defaulted to zeros.
  for (const row of namedViewStoredRows(views[1])) {
    assert.deepEqual(row.value, { kind: 'pending', reason: 'not_projected' }, row.key);
  }
});

test('stored value display helpers stay deterministic', () => {
  assert.equal(formatNamedViewNumber(-0), '0');
  assert.equal(formatNamedViewNumber(1.23456), '1.2346');
  assert.equal(formatNamedViewNumber(1.5), '1.5');
  assert.equal(formatNamedViewNumber(Number.NaN), '—');
  assert.equal(namedViewPointText([1, -2.5, 3]), '(1, -2.5, 3)');
  assert.equal(namedViewFovText(Math.PI / 4), '45°');
  assert.equal(namedViewFovText(Math.PI / 2), '90°');
});

test('action states enable only the real row actions and keep pending controls disabled', () => {
  const current = namedViewActions({ selection: NAMED_VIEW_CURRENT, hasDocument: true, busy: false });
  assert.deepEqual(current, {
    setCurrent: false, newView: true, updateLayers: false,
    editBoundaries: false, delete: false, apply: false, help: false,
  });
  const saved = namedViewActions({
    selection: { kind: 'view', name: 'Iso' }, hasDocument: true, busy: false,
  });
  assert.equal(saved.setCurrent, true);
  assert.equal(saved.delete, true);
  assert.equal(saved.newView, true);
  assert.equal(saved.updateLayers, false);
  assert.equal(saved.editBoundaries, false);
  assert.equal(saved.apply, false);
  assert.equal(saved.help, false);
  // A name that cannot be quoted disables every action that addresses the row.
  const unquotable = namedViewActions({
    selection: { kind: 'view', name: 'Plan "A"' }, hasDocument: true, busy: false,
  });
  assert.equal(unquotable.setCurrent, false);
  assert.equal(unquotable.delete, false);
  assert.equal(unquotable.apply, false);
  assert.equal(unquotable.newView, true);
  assert.equal(
    namedViewActionDisabledReason('setCurrent', {
      selection: { kind: 'view', name: 'Plan "A"' }, hasDocument: true, busy: false,
    }),
    'named_views.error.name_quote',
  );
  assert.equal(
    namedViewActionDisabledReason('delete', {
      selection: { kind: 'view', name: 'Plan' }, hasDocument: false, busy: false,
    }),
    'named_views.no_document',
  );
  assert.equal(
    namedViewActionDisabledReason('setCurrent', {
      selection: NAMED_VIEW_CURRENT, hasDocument: true, busy: false,
    }),
    'named_views.pending.current_row',
  );
  assert.equal(
    namedViewActionDisabledReason('apply', {
      selection: { kind: 'view', name: 'Iso' }, hasDocument: true, busy: false,
    }),
    'named_views.pending.apply',
  );
  assert.equal(
    namedViewActionDisabledReason('apply', {
      selection: NAMED_VIEW_CURRENT, hasDocument: false, busy: true,
    }),
    'named_views.pending.apply',
  );
  assert.equal(
    namedViewActionDisabledReason('updateLayers', {
      selection: { kind: 'view', name: 'Iso' }, hasDocument: true, busy: false,
    }),
    'named_views.pending.update_layers',
  );
  assert.equal(
    namedViewActionDisabledReason('editBoundaries', {
      selection: { kind: 'view', name: 'Iso' }, hasDocument: true, busy: false,
    }),
    'named_views.pending.edit_boundaries',
  );
  assert.equal(
    namedViewActionDisabledReason('help', {
      selection: { kind: 'view', name: 'Iso' }, hasDocument: true, busy: false,
    }),
    'named_views.pending.help',
  );
  const noDocument = namedViewActions({
    selection: { kind: 'view', name: 'Iso' }, hasDocument: false, busy: false,
  });
  assert.equal(noDocument.setCurrent, false);
  assert.equal(noDocument.newView, false);
  assert.equal(noDocument.delete, false);
  assert.equal(noDocument.apply, false);
  const busy = namedViewActions({
    selection: { kind: 'view', name: 'Iso' }, hasDocument: true, busy: true,
  });
  assert.equal(busy.setCurrent, false);
  assert.equal(busy.newView, false);
  assert.equal(busy.delete, false);
  assert.equal(busy.apply, false);
});

test('action transitions wait, succeed on fresh host status and report host words', () => {
  const baseStatus = {
    views: [
      { name: 'Plan', is3d: false, space: 'model' },
      { name: 'Plan A', is3d: false, space: 'model' },
    ],
    error: null,
  };
  const baseline = { status: baseStatus, statusError: '', commandResult: null };
  const accepted = (command: string) => ({ kind: 'accepted', command });
  const freshViews = (views: unknown[], error: string | null = null) => ({
    ...baseStatus,
    views,
    commandLog: ['VIEW'],
    error,
  });

  // Set Current (restore): accepted + fresh status with the row still present.
  assert.equal(
    namedViewActionTransition({
      action: 'restore',
      targetName: 'Plan',
      baseline,
      status: freshViews(baseStatus.views),
      commandResult: accepted('VIEW RESTORE "Plan"'),
    }).kind,
    'succeeded',
  );
  assert.deepEqual(
    namedViewActionTransition({
      action: 'restore',
      targetName: 'Plan',
      baseline,
      status: freshViews(baseStatus.views, 'view.unknown: there is no saved view named `Plan`'),
      commandResult: accepted('VIEW RESTORE "Plan"'),
    }),
    { kind: 'failed', failure: { kind: 'host', detail: 'view.unknown: there is no saved view named `Plan`' } },
  );
  // Delete: success is the fresh status no longer listing the row.
  assert.equal(
    namedViewActionTransition({
      action: 'delete',
      targetName: 'Plan',
      baseline,
      status: freshViews(baseStatus.views.filter(view => view.name !== 'Plan')),
      commandResult: accepted('VIEW DELETE "Plan"'),
    }).kind,
    'succeeded',
  );
  assert.deepEqual(
    namedViewActionTransition({
      action: 'delete',
      targetName: 'Plan',
      baseline,
      status: freshViews(baseStatus.views, 'view.name_required: refused'),
      commandResult: accepted('VIEW DELETE "Plan"'),
    }),
    { kind: 'failed', failure: { kind: 'host', detail: 'view.name_required: refused' } },
  );
  assert.equal(
    namedViewActionTransition({
      action: 'delete',
      targetName: 'Plan',
      baseline,
      status: freshViews(baseStatus.views, 'view.name_required: refused'),
      commandResult: accepted('VIEW DELETE "Plan"'),
    }).kind,
    'failed',
  );
  // Save: success is the fresh status listing the new row; a queued refusal or
  // a local admission failure keeps the host's/command's own words.
  assert.equal(
    namedViewActionTransition({
      action: 'save',
      targetName: 'Plan B',
      baseline,
      status: freshViews([...baseStatus.views, { name: 'Plan B', is3d: false, space: 'model' }]),
      commandResult: accepted('VIEW SAVE "Plan B"'),
    }).kind,
    'succeeded',
  );
  assert.deepEqual(
    namedViewActionTransition({
      action: 'save',
      targetName: 'Plan B',
      baseline,
      status: baseStatus,
      commandResult: { kind: 'failed', error: 'host refused VIEW SAVE' },
    }),
    { kind: 'failed', failure: { kind: 'host', detail: 'host refused VIEW SAVE' } },
  );
  assert.deepEqual(
    namedViewActionTransition({
      action: 'save',
      targetName: 'Plan B',
      baseline,
      status: baseStatus,
      commandResult: { kind: 'unsupported', command: 'VIEW SAVE "Plan B"', reasonKey: 'command.unsupported' },
    }),
    {
      kind: 'failed',
      failure: { kind: 'local', key: 'command.unsupported', params: { command: 'VIEW SAVE "Plan B"' } },
    },
  );
  // Accepted but no fresh host status yet: keep waiting, never fake success.
  assert.deepEqual(
    namedViewActionTransition({
      action: 'save',
      targetName: 'Plan B',
      baseline,
      status: baseStatus,
      commandResult: accepted('VIEW SAVE "Plan B"'),
    }),
    { kind: 'wait' },
  );
  assert.equal(namedViewSuccessKey('restore'), 'named_views.notice.restored');
  assert.equal(namedViewSuccessKey('delete'), 'named_views.notice.deleted');
  assert.equal(namedViewSuccessKey('save'), 'named_views.notice.saved');
});

test('New View / Shot Properties tab order and roving keyboard steps', () => {
  assert.deepEqual(NEW_VIEW_TABS.map(tab => tab.id), ['view', 'shot']);
  assert.deepEqual(NEW_VIEW_TABS.map(tab => tab.labelKey), ['new_view.tab.view', 'new_view.tab.shot']);
  assert.equal(newViewTabStep('view', 'ArrowRight'), 'shot');
  assert.equal(newViewTabStep('shot', 'ArrowRight'), 'view');
  assert.equal(newViewTabStep('view', 'ArrowLeft'), 'shot');
  assert.equal(newViewTabStep('shot', 'ArrowLeft'), 'view');
  assert.equal(newViewTabStep('shot', 'Home'), 'view');
  assert.equal(newViewTabStep('view', 'End'), 'shot');
  assert.equal(newViewTabStep('view', 'Enter'), null);
});

test('View Manager layout, real vs pending controls and New dialog contract', async () => {
  const dialog = await readModule('components/NamedViewsDialog.tsx');
  const model = await readModule('cad/named-views.ts');
  const hook = await readModule('cad/use-named-view-actions.ts');
  assert.ok(dialog.includes('createPortal('));
  assert.ok(dialog.includes('role="dialog"'));
  assert.ok(dialog.includes('aria-modal="true"'));
  assert.ok(dialog.includes('viewsOf(shell.status)'));
  assert.ok(dialog.includes("activeSpaceOf(shell.status)"));
  assert.ok(hook.includes('useNamedViewActionController'));
  assert.ok(hook.includes('shell.submitCommand(command)'));
  assert.ok(hook.includes('namedViewActionTransition'));
  assert.ok(dialog.includes('useNamedViewActionController()'));
  assert.ok(dialog.includes("controller.submit('restore', view.name)"));
  assert.ok(dialog.includes("controller.submit('delete', target)"));
  assert.ok(model.includes('VIEW SAVE ${quoted}'));
  assert.ok(model.includes('VIEW RESTORE ${quoted}'));
  assert.ok(model.includes('VIEW DELETE ${quoted}'));
  assert.ok(dialog.includes("t('named_views.delete_confirm', { name: confirmDelete })"));
  assert.ok(dialog.includes("import './named-views.css'"));
  assert.ok(dialog.includes("t('named_views.title')"));
  assert.ok(dialog.includes("t('named_views.current_view_label')"));
  assert.ok(dialog.includes('NAMED_VIEW_PROPERTY_GROUPS'));
  assert.ok(dialog.includes("t('named_views.column.view')"));
  assert.ok(dialog.includes("t('named_views.column.value')"));
  assert.ok(dialog.includes('data-property-group={group.id}'));
  assert.ok(dialog.includes('data-pending="true"'));
  // Official shell: no search filter, hint, row badges, stored-data group,
  // bottom save form or immediate-apply note.
  assert.equal(dialog.includes('type="search"'), false);
  assert.equal(dialog.includes('named-views__filter'), false);
  assert.equal(dialog.includes('named_views.search_label'), false);
  assert.equal(dialog.includes('named_views.hint'), false);
  assert.equal(dialog.includes('named-views__badge'), false);
  assert.equal(dialog.includes('namedViewStoredRows'), false);
  assert.equal(dialog.includes('named_views.stored.title'), false);
  assert.equal(dialog.includes('named_views.stored.select_view'), false);
  assert.equal(dialog.includes('data-property-group="stored"'), false);
  assert.equal(dialog.includes('data-stored-property'), false);
  assert.equal(dialog.includes('named-views__save'), false);
  assert.equal(dialog.includes('named_views.name_label'), false);
  assert.equal(dialog.includes("t('named_views.save')"), false);
  assert.equal(dialog.includes('named-views__instant'), false);
  assert.equal(dialog.includes('named_views.ok_note'), false);
  assert.equal(dialog.includes("controller.submit('save', draft)"), false);
  assert.ok(dialog.includes('<fieldset className="named-views__views">'));
  assert.ok(dialog.includes("t(tree.labelKey)"));
  assert.ok(dialog.includes('namedViewPendingKey(value.reason)'));
  assert.ok(dialog.includes("t('named_views.no_document')"));
  assert.ok(dialog.includes('propertyValueText(row.value, t)'));
  // No-view and command-failure states stay explicit (empty tree note, error alert).
  assert.ok(dialog.includes("t('named_views.tree.empty')"));
  assert.ok(dialog.includes('named_views.error.failed'));
  assert.ok(dialog.includes('role="alert"'));
  assert.ok(dialog.includes('role="tree"'));
  assert.ok(dialog.includes('role="treeitem"'));
  assert.ok(dialog.includes('trapTabKey(event, dialogRef.current)'));
  assert.ok(dialog.includes("restoreFocus(restore)"));
  assert.ok(dialog.includes('currentRowRef.current?.focus'));

  // Official action column order: Set Current, New..., Update Layers, Edit Boundaries..., Delete.
  const actionLabels = [
    "t('named_views.set_current')",
    "t('named_views.new')",
    "t('named_views.update_layers')",
    "t('named_views.edit_boundaries')",
    "t('named_views.delete')",
  ];
  const actionIndexes = actionLabels.map(label => dialog.indexOf(label));
  for (const index of actionIndexes) assert.ok(index >= 0);
  for (let i = 1; i < actionIndexes.length; i += 1) {
    assert.ok(actionIndexes[i - 1] < actionIndexes[i], actionLabels[i]);
  }
  // Real actions use their computed enablement; pending actions carry disabled + data-pending.
  assert.ok(dialog.includes('disabled={!actions.setCurrent}'));
  assert.ok(dialog.includes('disabled={!actions.newView}'));
  assert.ok(dialog.includes('disabled={!actions.delete}'));
  assert.ok(dialog.includes('setConfirmDelete(selection.name)'));
  assert.ok(dialog.includes('onClick={deleteSelected}'));
  assert.ok(dialog.includes('onClick={restoreSelected}'));
  assert.ok(dialog.includes('title={t(\'named_views.pending.update_layers\')}'));
  assert.ok(dialog.includes('title={t(\'named_views.pending.edit_boundaries\')}'));

  // Footer order and semantics: OK / Cancel close, Apply is disabled pending
  // (no editable properties) and Help is pending.
  const footerStart = dialog.indexOf('<footer className="named-views__footer">');
  assert.ok(footerStart >= 0);
  const footer = dialog.slice(footerStart, dialog.indexOf('</footer>', footerStart));
  const footerLabels = [
    "t('dialog.options.ok')",
    "t('dialog.options.cancel')",
    "t('dialog.options.apply')",
    "t('dialog.options.help')",
  ];
  const footerIndexes = footerLabels.map(label => footer.indexOf(label));
  for (const index of footerIndexes) assert.ok(index >= 0);
  for (let i = 1; i < footerIndexes.length; i += 1) {
    assert.ok(footerIndexes[i - 1] < footerIndexes[i], footerLabels[i]);
  }
  assert.ok(footer.includes("title={t('named_views.pending.apply')}"));
  assert.equal(footer.includes('disabled={!actions.apply}'), false);
  assert.equal(footer.includes('onClick={restoreSelected}'), false);
  assert.ok(dialog.includes("t('named_views.pending.apply')"));
  assert.equal(dialog.includes('named_views.apply_pending'), false);
  assert.ok(dialog.includes('role="status"'));
  assert.ok(footer.includes("title={t('named_views.pending.help')}"));
  assert.equal(dialog.includes('dialog.options.help_pending'), false);

  // Size and shell CSS stay close to the official 587×388 manager.
  const css = await readModule('components/named-views.css');
  assert.ok(css.includes('width: min(587px, calc(100vw - 32px))'));
  assert.ok(css.includes('height: auto;'));
  assert.ok(css.includes('max-height: min(388px, calc(100vh - 32px))'));
  assert.equal(css.includes('.named-views__hint'), false);
  assert.equal(css.includes('.named-views__filter'), false);
  assert.equal(css.includes('.named-views__badge'), false);
  assert.equal(css.includes('.named-views__save'), false);
  assert.equal(css.includes('.named-views__instant'), false);
  assert.ok(css.includes('.named-views__views'));

  // New View / Shot Properties shell.
  const newStart = dialog.indexOf('export function NewViewDialog');
  assert.ok(newStart > 0);
  const newDialog = dialog.slice(newStart);
  assert.ok(newDialog.includes('createPortal('));
  assert.ok(newDialog.includes('role="dialog"'));
  assert.ok(newDialog.includes('aria-modal="true"'));
  assert.ok(newDialog.includes("t('new_view.title')"));
  assert.ok(newDialog.includes("t('new_view.name_label')"));
  assert.ok(newDialog.includes("t('new_view.category_label')"));
  assert.ok(newDialog.includes("t('new_view.type_label')"));
  assert.ok(newDialog.includes("t('new_view.boundary')"));
  assert.ok(newDialog.includes("t('new_view.boundary_current')"));
  assert.ok(newDialog.includes("t('new_view.boundary_window')"));
  assert.ok(newDialog.includes("t('new_view.boundary_pick')"));
  assert.ok(newDialog.includes('NEW_VIEW_TABS.map'));
  assert.ok(dialog.includes('role="tablist"'));
  assert.ok(dialog.includes('role="tab"'));
  assert.ok(newDialog.includes("t('new_view.save_layer_snapshot')"));
  assert.ok(newDialog.includes("t('new_view.ucs_label')"));
  assert.ok(newDialog.includes("t('new_view.live_section_label')"));
  assert.ok(newDialog.includes("t('new_view.visual_style_label')"));
  assert.ok(newDialog.includes("t('new_view.background')"));
  assert.ok(newDialog.includes("t('new_view.save_sun_properties')"));
  assert.ok(newDialog.includes("t('new_view.current_override')"));
  assert.ok(newDialog.includes("t('new_view.pending')"));
  assert.ok(newDialog.includes("t('new_view.pending_control')"));
  assert.ok(newDialog.includes("t('new_view.shot_pending')"));
  assert.ok(newDialog.includes("t('new_view.name_note')"));
  assert.ok(newDialog.includes("t('named_views.pending.help')"));
  assert.equal(newDialog.includes('dialog.options.help_pending'), false);
  assert.equal(newDialog.includes('new_view.ok_pending'), false);
  assert.ok(newDialog.includes('disabled'));
  assert.ok(newDialog.includes('data-pending="true"'));
  assert.ok(newDialog.includes('nameRef.current?.focus'));
  assert.ok(newDialog.includes('newViewTabStep(current, event.key)'));
  assert.ok(newDialog.includes("controller.submit('save', name)"));
  assert.equal(newDialog.includes('submitCommand'), false, 'New dialog submits through the controller');
  // The name input is the only editable control; it is only busy-disabled.
  const nameInput = newDialog.match(/<input[^>]*id="new-view-name"[^>]*>/)?.[0] ?? '';
  assert.ok(nameInput.length > 0);
  assert.ok(nameInput.includes('disabled={busy}'));

  // User-visible copy and source carry no reference product name, no pending CJK.
  assert.equal(/autocad/i.test(dialog), false, 'no product name in dialog source');
  assert.equal(/autocad/i.test(model), false, 'no product name in model source');
  assert.equal(/autocad/i.test(hook), false, 'no product name in controller source');
  assert.equal(/[\u3400-\u9fff\uf900-\ufaff]/.test(dialog), false, 'no hardcoded CJK');
  assert.equal(/[\u3400-\u9fff\uf900-\ufaff]/.test(model), false, 'no hardcoded CJK');
  assert.equal(/[\u3400-\u9fff\uf900-\ufaff]/.test(hook), false, 'no hardcoded CJK');

  const surfaces = await readModule('components/ChromeSurfaces.tsx');
  assert.ok(surfaces.includes("import { NamedViewsDialog } from './NamedViewsDialog.tsx'"));
  assert.ok(surfaces.includes('{state.namedViews ? <NamedViewsDialog onClose={closeNamedViews} /> : null}'));
  const app = await readModule('App.tsx');
  assert.ok(app.includes('openNamedViews,'));
  assert.ok(app.includes('openQuickSelect,'));
  assert.ok(app.includes('openResources:'));
});

test('i18n covers View Manager, property groups, New dialog and neutral copy', () => {
  const requiredKeys = [
    'named_views.title', 'named_views.hint', 'named_views.current_view_label',
    'named_views.current_view.model', 'named_views.current_view.paper',
    'named_views.tree.label', 'named_views.tree.current', 'named_views.tree.model',
    'named_views.tree.layout', 'named_views.tree.block', 'named_views.tree.preset',
    'named_views.tree.preset_pending', 'named_views.tree.empty',
    'named_views.props_label', 'named_views.column.view', 'named_views.column.value',
    'named_views.pending.apply', 'named_views.pending.busy',
    'named_views.pending.select_view', 'named_views.pending.help',
    'named_views.pending.update_layers',
    'named_views.pending.edit_boundaries', 'named_views.pending.current_row',
    'named_views.no_document',
    'named_views.notice.restored', 'named_views.notice.deleted', 'named_views.notice.saved',
    'named_views.stored.camera_up',
    'named_views.stored.projection', 'named_views.stored.ortho_scale',
    'named_views.stored.perspective_fov', 'named_views.stored.work_plane_origin',
    'named_views.stored.work_plane_u', 'named_views.stored.work_plane_v',
    'named_views.stored.view_range_top', 'named_views.stored.view_range_cut',
    'named_views.stored.view_range_bottom', 'named_views.stored.view_range_depth',
    'named_views.stored.view_range_crop', 'named_views.projection.orthographic',
    'named_views.projection.perspective', 'named_views.value.yes',
    'named_views.value.no', 'named_views.value.none',
    'named_views.pending.not_stored', 'named_views.pending.not_projected',
    'named_views.pending.not_applicable',
    'named_views.set_current', 'named_views.new', 'named_views.update_layers',
    'named_views.edit_boundaries', 'named_views.restore', 'named_views.delete',
    'named_views.delete_confirm',
    'named_views.kind.2d', 'named_views.kind.3d', 'named_views.space.model',
    'named_views.space.paper', 'named_views.space.block',
    'named_views.error.name_required', 'named_views.error.name_invalid',
    'named_views.error.name_quote', 'named_views.error.failed',
    'named_views.group.general', 'named_views.group.animation',
    'named_views.group.view', 'named_views.group.clipping',
    'new_view.title', 'new_view.name_label', 'new_view.name_note',
    'new_view.category_label', 'new_view.category_none', 'new_view.type_label',
    'new_view.type_still', 'new_view.boundary', 'new_view.boundary_current',
    'new_view.boundary_window', 'new_view.boundary_pick', 'new_view.tabs_label',
    'new_view.tab.view', 'new_view.tab.shot', 'new_view.settings',
    'new_view.save_layer_snapshot', 'new_view.ucs_label', 'new_view.ucs_world',
    'new_view.live_section_label', 'new_view.live_section_none',
    'new_view.visual_style_label', 'new_view.visual_style_current',
    'new_view.background', 'new_view.background_default', 'new_view.background_preview',
    'new_view.background_browse', 'new_view.save_sun_properties',
    'new_view.current_override', 'new_view.pending', 'new_view.pending_control',
    'new_view.shot_pending',
    'draw.kind.view', 'draw.kind.view.hint',
  ];
  for (const catalog of [zh, en]) {
    for (const key of requiredKeys) {
      assert.equal(typeof catalog[key], 'string', key);
      assert.ok(catalog[key].trim().length > 0, key);
    }
    for (const group of NAMED_VIEW_PROPERTY_GROUPS) {
      assert.ok(catalog[group.labelKey]?.trim().length > 0, group.labelKey);
      for (const row of group.rows) {
        assert.ok(row.labelKey.startsWith('named_views.prop.'), row.key);
        assert.ok(catalog[row.labelKey]?.trim().length > 0, row.labelKey);
      }
    }
    for (const tab of NEW_VIEW_TABS) {
      assert.ok(catalog[tab.labelKey]?.trim().length > 0, tab.labelKey);
    }
    // Copy rule: no reference product name and no "2024 official" wording.
    for (const [key, value] of Object.entries(catalog)) {
      if (!key.startsWith('named_views.') && !key.startsWith('new_view.')
        && key !== 'draw.kind.view' && key !== 'draw.kind.view.hint') continue;
      assert.equal(/autocad/i.test(value), false, key);
      assert.equal(/2024/.test(value), false, key);
      assert.equal(/官方/.test(value), false, key);
      assert.equal(
        /not model|in this build|this build|this host|older host|未建模|本构建|本宿主/i.test(value),
        false,
        key,
      );
    }
  }
  assert.equal(en['named_views.title'], 'View Manager');
  assert.equal(zh['named_views.title'], '视图管理器');
  assert.equal(en['draw.kind.view'], 'View Manager');
  assert.equal(en['named_views.current_view_label'], 'Current View:');
  assert.equal(en['named_views.current_view.model'], 'Current');
  assert.equal(en['named_views.current_view.paper'], 'Current');
  assert.equal(zh['named_views.current_view.model'], '当前');
  assert.equal(zh['named_views.current_view.paper'], '当前');
  assert.equal(en['named_views.tree.current'], 'Current');
  assert.equal(en['named_views.tree.model'], 'Model Views');
  assert.equal(en['named_views.tree.layout'], 'Layout Views');
  assert.equal(en['named_views.tree.preset'], 'Preset Views');
  assert.equal(en['named_views.set_current'], 'Set Current');
  assert.equal(en['named_views.restore'], 'Set Current');
  assert.equal(en['named_views.new'], 'New...');
  assert.equal(en['named_views.update_layers'], 'Update Layers');
  assert.equal(en['named_views.edit_boundaries'], 'Edit Boundaries...');
  assert.equal(en['named_views.delete'], 'Delete');
  assert.equal(en['named_views.column.view'], 'View');
  for (const label of [
    'General', 'Animation', 'View', 'Clipping', 'Camera X', 'Camera Y', 'Camera Z',
    'Target X', 'Target Y', 'Target Z', 'Roll angle', 'Height', 'Width', 'Perspective',
    'Lens length (mm)', 'Field of View', 'Front Plane', 'Back Plane',
  ]) {
    assert.ok(Object.values(en).includes(label), label);
  }
  assert.equal(en['new_view.title'], 'New View / Shot Properties');
  assert.equal(en['new_view.name_label'], 'View name:');
  assert.equal(en['new_view.category_label'], 'View category:');
  assert.equal(en['new_view.category_none'], '<None>');
  assert.equal(en['new_view.type_label'], 'View type:');
  assert.equal(en['new_view.type_still'], 'Still');
  assert.equal(en['new_view.boundary'], 'Boundary');
  assert.equal(en['new_view.boundary_current'], 'Current display');
  assert.equal(en['new_view.boundary_window'], 'Define window');
  assert.equal(en['new_view.tab.view'], 'View Properties');
  assert.equal(en['new_view.tab.shot'], 'Shot Properties');
  assert.equal(en['new_view.save_layer_snapshot'], 'Save layer snapshot with view');
  assert.equal(en['new_view.ucs_label'], 'UCS:');
  assert.equal(en['new_view.live_section_label'], 'Live section:');
  assert.equal(en['new_view.visual_style_label'], 'Visual style:');
  assert.equal(en['new_view.background'], 'Background');
  assert.equal(en['new_view.save_sun_properties'], 'Save sun properties with view');
  assert.equal(en['new_view.current_override'], 'Current override: None');
  assert.equal(en['named_views.hint'], "Manage the drawing's saved views.");
  assert.equal(zh['named_views.hint'], '管理图形中的命名视图。');
  assert.equal(en['named_views.tree.preset_pending'], 'Preset views are unavailable.');
  assert.match(en['named_views.pending.not_stored'], /^Not stored$/);
  assert.match(zh['named_views.pending.not_stored'], /^未存储$/);
  assert.match(en['named_views.pending.not_projected'], /^Not available$/);
  assert.match(zh['named_views.pending.not_projected'], /^不可用$/);
  assert.match(en['named_views.pending.not_applicable'], /^Not applicable$/);
  assert.match(zh['named_views.pending.not_applicable'], /^不适用$/);
  assert.equal(en['named_views.pending.help'], 'Help is unavailable.');
  assert.equal(zh['named_views.pending.help'], '帮助暂不可用。');
  // Removed shell elements no longer keep user-facing copy.
  for (const key of [
    'named_views.search_label', 'named_views.search_placeholder', 'named_views.no_match',
    'named_views.pending.value', 'named_views.pending.note', 'named_views.ok_note',
    'named_views.save', 'named_views.name_label', 'named_views.name_placeholder',
    'named_views.empty', 'named_views.stored.title', 'named_views.stored.select_view',
  ]) {
    assert.equal(key in en, false, key);
    assert.equal(key in zh, false, key);
  }
  assert.match(en['named_views.no_document'], /No drawing is open/);
  assert.match(zh['named_views.no_document'], /未打开图形/);
  assert.match(en['named_views.error.name_quote'], /double quotes/);
  assert.match(zh['named_views.error.name_quote'], /双引号/);
  assert.match(en['named_views.pending.busy'], /command/);
  assert.match(zh['named_views.pending.busy'], /命令/);
  assert.match(en['named_views.pending.select_view'], /Select a saved view/);
  assert.match(zh['named_views.pending.select_view'], /已保存视图/);
  assert.match(en['named_views.pending.apply'], /No editable view properties/);
  assert.match(zh['named_views.pending.apply'], /可编辑视图属性/);
  for (const action of ['restored', 'deleted', 'saved']) {
    assert.match(en[`named_views.notice.${action}`], /\{name\}/, action);
    assert.match(zh[`named_views.notice.${action}`], /\{name\}/, action);
  }
  assert.match(en['named_views.notice.restored'], /Current view set/);
  assert.match(zh['named_views.notice.restored'], /当前视图已设为/);
  assert.match(en['new_view.name_note'], /current display/);
  assert.match(zh['new_view.name_note'], /当前显示/);
  assert.match(en['new_view.pending'], /Other settings are unavailable/);
  assert.match(zh['new_view.pending'], /其余设置/);
});
