// Split out of `named-views.test.ts` (piece 2) to keep both files within the 500-line gate.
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
export { en, orthoRange, orthoView, orthoWorkPlane, perspView, rowByKey, views, zh };
