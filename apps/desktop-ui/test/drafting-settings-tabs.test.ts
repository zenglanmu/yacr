// AutoCAD 2024 Drafting Settings remaining tabs: pure placeholder descriptors,
// official field order, disabled + pending rendering contract, real vs disabled
// controls and bilingual catalog coverage.
import test from 'node:test';
import assert from 'node:assert/strict';
import {
  OBJECT_SNAP_3D_PLACEHOLDERS,
  OBJECT_SNAP_MODE_COLUMNS,
  OBJECT_SNAP_TRACKING_PLACEHOLDER,
  POLAR_TRACKING_PLACEHOLDERS,
  SNAP_GRID_PLACEHOLDERS,
} from '../src/components/drafting-settings-fields.ts';
import { readCatalog, readModule } from './helpers.ts';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');

function fieldsOf(layout) {
  return layout.columns.flatMap(column => column.groups.flatMap(group => group.fields));
}

function labelsOf(layout) {
  const keys = [];
  for (const field of layout.topFields ?? []) keys.push(field.labelKey);
  for (const field of layout.actionFields ?? []) keys.push(field.labelKey);
  for (const column of layout.columns) {
    for (const group of column.groups) {
      keys.push(group.titleKey);
      if (group.prefaceKey) keys.push(group.prefaceKey);
      for (const field of group.fields) keys.push(field.labelKey);
    }
  }
  if (layout.warningKey) keys.push(layout.warningKey);
  return keys;
}

test('Snap and Grid placeholders keep the official 2024 field list and order', () => {
  const fields = fieldsOf(SNAP_GRID_PLACEHOLDERS);
  assert.deepEqual(fields.map(field => field.id), [
    'drafting-settings-snap-x-spacing',
    'drafting-settings-snap-y-spacing',
    'drafting-settings-equal-xy-spacing',
    'drafting-settings-polar-distance',
    'drafting-settings-snap-type-grid',
    'drafting-settings-snap-type-rectangular',
    'drafting-settings-snap-type-isometric',
    'drafting-settings-snap-type-polar',
    'drafting-settings-grid-style-2d',
    'drafting-settings-grid-style-block',
    'drafting-settings-grid-style-sheet',
    'drafting-settings-grid-x-spacing',
    'drafting-settings-grid-y-spacing',
    'drafting-settings-major-line-every',
    'drafting-settings-adaptive-grid',
    'drafting-settings-grid-subdivision',
    'drafting-settings-grid-beyond-limits',
    'drafting-settings-grid-dynamic-ucs',
  ]);
  assert.deepEqual(
    SNAP_GRID_PLACEHOLDERS.columns.flatMap(column => column.groups.map(group => group.titleKey)),
    [
      'drafting_settings.snap_grid.snap_spacing_group',
      'drafting_settings.snap_grid.polar_spacing',
      'drafting_settings.snap_grid.snap_type',
      'drafting_settings.snap_grid.grid_style',
      'drafting_settings.snap_grid.grid_spacing',
      'drafting_settings.snap_grid.grid_behavior',
    ],
  );
  const byId = new Map(fields.map(field => [field.id, field]));
  assert.equal(byId.get('drafting-settings-snap-x-spacing').value, '0.5000');
  assert.equal(byId.get('drafting-settings-snap-y-spacing').value, '0.5000');
  assert.equal(byId.get('drafting-settings-equal-xy-spacing').checked, true);
  assert.equal(byId.get('drafting-settings-polar-distance').value, '0.0000');
  assert.equal(byId.get('drafting-settings-snap-type-grid').checked, true);
  assert.equal(byId.get('drafting-settings-snap-type-rectangular').checked, true);
  assert.equal(byId.get('drafting-settings-snap-type-rectangular').nested, true);
  assert.equal(byId.get('drafting-settings-snap-type-isometric').nested, true);
  assert.equal(byId.get('drafting-settings-snap-type-isometric').checked, undefined);
  assert.equal(byId.get('drafting-settings-grid-x-spacing').value, '0.5000');
  assert.equal(byId.get('drafting-settings-grid-y-spacing').value, '0.5000');
  assert.equal(byId.get('drafting-settings-major-line-every').value, '5');
  assert.equal(byId.get('drafting-settings-adaptive-grid').checked, true);
  assert.equal(byId.get('drafting-settings-grid-beyond-limits').checked, true);
  const gridStyle = SNAP_GRID_PLACEHOLDERS.columns[1].groups[0];
  assert.equal(gridStyle.prefaceKey, 'drafting_settings.snap_grid.display_dotted_grid');
  // Polar Snaps / Grid snap are radios and all snap-type rows share radio names
  // only within their subgroup.
  assert.equal(byId.get('drafting-settings-snap-type-polar').kind, 'radio');
});

test('Polar Tracking placeholders cover the official 2024 controls and states', () => {
  assert.deepEqual(POLAR_TRACKING_PLACEHOLDERS.topFields.map(field => field.id), [
    'drafting-settings-polar-on',
  ]);
  assert.equal(POLAR_TRACKING_PLACEHOLDERS.topFields[0].labelKey, 'drafting_settings.polar.tracking_on');
  assert.equal(POLAR_TRACKING_PLACEHOLDERS.topFields[0].checked, true);
  const fields = fieldsOf(POLAR_TRACKING_PLACEHOLDERS);
  assert.deepEqual(fields.map(field => field.id), [
    'drafting-settings-polar-increment',
    'drafting-settings-polar-additional',
    'drafting-settings-polar-angle-list',
    'drafting-settings-polar-new',
    'drafting-settings-polar-delete',
    'drafting-settings-polar-track-orthogonally',
    'drafting-settings-polar-track-all-angles',
    'drafting-settings-polar-absolute',
    'drafting-settings-polar-relative',
  ]);
  assert.deepEqual(
    POLAR_TRACKING_PLACEHOLDERS.columns.flatMap(column => column.groups.map(group => group.titleKey)),
    [
      'drafting_settings.polar.angle_settings',
      'drafting_settings.polar.tracking_settings',
      'drafting_settings.polar.angle_measurement',
    ],
  );
  const byId = new Map(fields.map(field => [field.id, field]));
  assert.equal(byId.get('drafting-settings-polar-increment').kind, 'select');
  assert.equal(byId.get('drafting-settings-polar-increment').value, '90');
  assert.ok(byId.get('drafting-settings-polar-increment').options.includes('90'));
  assert.equal(byId.get('drafting-settings-polar-additional').kind, 'checkbox');
  assert.equal(byId.get('drafting-settings-polar-angle-list').kind, 'listbox');
  assert.equal(byId.get('drafting-settings-polar-new').kind, 'button');
  assert.equal(byId.get('drafting-settings-polar-delete').kind, 'button');
  assert.equal(byId.get('drafting-settings-polar-track-orthogonally').checked, true);
  assert.equal(
    byId.get('drafting-settings-polar-track-orthogonally').name,
    byId.get('drafting-settings-polar-track-all-angles').name,
  );
  assert.equal(byId.get('drafting-settings-polar-track-all-angles').checked, undefined);
  assert.equal(byId.get('drafting-settings-polar-absolute').checked, true);
  assert.equal(
    byId.get('drafting-settings-polar-absolute').name,
    byId.get('drafting-settings-polar-relative').name,
  );
  assert.equal(byId.get('drafting-settings-polar-relative').checked, undefined);
});

test('3D Object Snap placeholders cover the F4 switch, both mode columns and actions', () => {
  assert.deepEqual(OBJECT_SNAP_3D_PLACEHOLDERS.topFields.map(field => field.id), [
    'drafting-settings-3d-snap-on',
  ]);
  assert.equal(OBJECT_SNAP_3D_PLACEHOLDERS.topFields[0].labelKey, 'drafting_settings.osnap3d.on');
  assert.equal(OBJECT_SNAP_3D_PLACEHOLDERS.topFields[0].checked, false);
  const left = OBJECT_SNAP_3D_PLACEHOLDERS.columns[0].groups[0];
  const right = OBJECT_SNAP_3D_PLACEHOLDERS.columns[1].groups[0];
  assert.equal(left.titleKey, 'drafting_settings.osnap.modes_title');
  assert.equal(right.titleKey, 'drafting_settings.osnap3d.point_cloud');
  assert.deepEqual(left.fields.map(field => field.labelKey), [
    'drafting_settings.osnap3d.modes.vertex',
    'drafting_settings.osnap3d.modes.midpoint_on_edge',
    'drafting_settings.osnap3d.modes.center_of_face',
    'drafting_settings.osnap3d.modes.node',
    'drafting_settings.osnap3d.modes.knot',
    'drafting_settings.osnap3d.modes.perpendicular',
    'drafting_settings.osnap3d.modes.nearest_to_face',
  ]);
  assert.deepEqual(right.fields.map(field => field.labelKey), [
    'drafting_settings.osnap3d.cloud.node',
    'drafting_settings.osnap3d.cloud.intersection',
    'drafting_settings.osnap3d.cloud.edge',
    'drafting_settings.osnap3d.cloud.corner',
    'drafting_settings.osnap3d.cloud.nearest_to_plane',
    'drafting_settings.osnap3d.cloud.perpendicular_to_plane',
    'drafting_settings.osnap3d.cloud.perpendicular_to_edge',
    'drafting_settings.osnap3d.cloud.centerline',
  ]);
  assert.ok(left.fields.every(field => field.kind === 'checkbox'));
  assert.ok(right.fields.every(field => field.kind === 'checkbox'));
  assert.deepEqual(OBJECT_SNAP_3D_PLACEHOLDERS.actionFields.map(field => field.id), [
    'drafting-settings-3d-select-all',
    'drafting-settings-3d-clear-all',
  ]);
  assert.ok(OBJECT_SNAP_3D_PLACEHOLDERS.actionFields.every(field => field.kind === 'button'));
  assert.equal(OBJECT_SNAP_3D_PLACEHOLDERS.warningKey, 'drafting_settings.osnap3d.warning');
  // Every placeholder id across the four tabs is unique.
  const ids = [
    ...fieldsOf(SNAP_GRID_PLACEHOLDERS),
    ...fieldsOf(POLAR_TRACKING_PLACEHOLDERS),
    ...fieldsOf(OBJECT_SNAP_3D_PLACEHOLDERS),
    OBJECT_SNAP_TRACKING_PLACEHOLDER,
    ...(SNAP_GRID_PLACEHOLDERS.topFields ?? []),
    ...(POLAR_TRACKING_PLACEHOLDERS.topFields ?? []),
    ...(OBJECT_SNAP_3D_PLACEHOLDERS.topFields ?? []),
    ...(OBJECT_SNAP_3D_PLACEHOLDERS.actionFields ?? []),
  ].map(field => field.id);
  assert.equal(new Set(ids).size, ids.length);
});

test('Object Snap F11 is a disabled placeholder descriptor and the 14 modes keep 6/8', () => {
  assert.equal(OBJECT_SNAP_TRACKING_PLACEHOLDER.kind, 'checkbox');
  assert.equal(OBJECT_SNAP_TRACKING_PLACEHOLDER.id, 'drafting-settings-f11-object-snap-tracking');
  assert.equal(OBJECT_SNAP_TRACKING_PLACEHOLDER.labelKey, 'drafting_settings.osnap.tracking_on');
  assert.equal(OBJECT_SNAP_TRACKING_PLACEHOLDER.checked, false);
  const modes = OBJECT_SNAP_MODE_COLUMNS.flat();
  assert.equal(modes.length, 14);
  assert.equal(modes.filter(mode => mode.modelled).length, 6);
  assert.equal(modes.filter(mode => !mode.modelled).length, 8);
  assert.deepEqual(
    modes.filter(mode => mode.modelled).map(mode => mode.id),
    ['endpoint', 'midpoint', 'center', 'quadrant', 'intersection', 'perpendicular'],
  );
});

test('every placeholder is rendered by disabled + data-pending controls with no write handler', async () => {
  const placeholders = await readModule('components/drafting-settings-placeholders.tsx');
  // Every kind branch sets disabled + data-pending and none attaches a write
  // handler; readOnly keeps disabled controlled inputs warning-free.
  assert.ok(placeholders.includes('disabled'));
  assert.ok(placeholders.includes('readOnly'));
  assert.ok(placeholders.includes('data-pending="true"'));
  assert.equal(placeholders.includes('onChange={'), false);
  assert.equal(placeholders.includes('onClick={'), false);
  for (const kind of ["case 'checkbox':", "case 'radio':", "case 'text':",
    "case 'select':", "case 'listbox':", "case 'button':"]) {
    assert.ok(placeholders.includes(kind), `renderer covers ${kind}`);
  }
  // Tab modules: Polar and 3D only mount placeholders (no live control); Snap
  // and Grid keeps its real toggles/spacing apart from the placeholder layout.
  const polar = await readModule('components/drafting-settings-polar-tracking-tab.tsx');
  const snap3d = await readModule('components/drafting-settings-3d-object-snap-tab.tsx');
  for (const source of [polar, snap3d]) {
    assert.ok(source.includes('<PendingLayout layout='));
    assert.equal(source.includes('onChange={'), false);
    assert.equal(source.includes('onClick={'), false);
    assert.equal(source.includes('runCommand'), false);
  }
  assert.ok(polar.includes('POLAR_TRACKING_PLACEHOLDERS'));
  assert.ok(snap3d.includes('OBJECT_SNAP_3D_PLACEHOLDERS'));
  const snap = await readModule('components/drafting-settings-snap-grid-tab.tsx');
  assert.ok(snap.includes('SNAP_GRID_PLACEHOLDERS'));
  assert.ok(snap.includes('onToggleSnap'));
  assert.ok(snap.includes('onToggleGrid'));
  assert.ok(snap.includes('onApplySpacing'));
  assert.ok(snap.includes('onSpacingChange'));
  assert.ok(snap.includes("t('drafting_settings.snap_on')"));
  assert.ok(snap.includes("t('drafting_settings.grid_on')"));
  assert.ok(snap.includes("t('drafting_settings.snap_spacing_apply')"));
  const osnap = await readModule('components/drafting-settings-object-snap-tab.tsx');
  assert.ok(osnap.includes('OBJECT_SNAP_TRACKING_PLACEHOLDER'));
  assert.ok(osnap.includes('<PendingField field={OBJECT_SNAP_TRACKING_PLACEHOLDER} />'));
  assert.ok(osnap.includes('OBJECT_SNAP_MODE_COLUMNS'));
  assert.ok(osnap.includes('onToggleMode'));
  assert.ok(osnap.includes('onSetAllModes'));
  assert.ok(osnap.includes('onToggleObjectSnap'));
  // No hardcoded CJK in any new module.
  for (const name of [
    'components/drafting-settings-fields.ts',
    'components/drafting-settings-placeholders.tsx',
    'components/drafting-settings-snap-grid-tab.tsx',
    'components/drafting-settings-polar-tracking-tab.tsx',
    'components/drafting-settings-object-snap-tab.tsx',
    'components/drafting-settings-3d-object-snap-tab.tsx',
  ]) {
    const source = await readModule(name);
    assert.equal(/[\u3400-\u4dbf\u4e00-\u9fff\u3000-\u303f\uff00-\uffef]/.test(source), false, name);
  }
});

test('the dialog mounts the four tab components and keeps the real controls live', async () => {
  const dialog = await readModule('components/DraftingSettingsDialog.tsx');
  assert.ok(dialog.includes('<SnapGridTab'));
  assert.ok(dialog.includes('<PolarTrackingTab />'));
  assert.ok(dialog.includes('<ObjectSnapTab'));
  assert.ok(dialog.includes('<ObjectSnap3DTab />'));
  assert.ok(dialog.includes("'SETVAR SNAP ON'"));
  assert.ok(dialog.includes("'SETVAR GRID ON'"));
  assert.ok(dialog.includes('`SETVAR SNAPUNIT ${spacingText.trim()}`'));
  assert.ok(dialog.includes("await runCommand('OSNAP')"));
  assert.ok(dialog.includes('SETVAR OSMODE ${osnapModeWithBit(osnapMode, bit, next)}'));
  assert.ok(dialog.includes('SETVAR OSMODE ${osnapModeWithModelledBits(osnapMode, next)}'));
});

test('every placeholder descriptor key exists in both catalogs', () => {
  const keys = new Set([
    ...labelsOf(SNAP_GRID_PLACEHOLDERS),
    ...labelsOf(POLAR_TRACKING_PLACEHOLDERS),
    ...labelsOf(OBJECT_SNAP_3D_PLACEHOLDERS),
    OBJECT_SNAP_TRACKING_PLACEHOLDER.labelKey,
    'drafting_settings.pending_tag',
    'drafting_settings.unmodelled.title',
    ...OBJECT_SNAP_MODE_COLUMNS.flat().map(mode => mode.labelKey),
  ]);
  for (const key of keys) {
    assert.equal(typeof en[key], 'string', `en missing ${key}`);
    assert.equal(typeof zh[key], 'string', `zh missing ${key}`);
    assert.ok(en[key].trim().length > 0, `en empty ${key}`);
    assert.ok(zh[key].trim().length > 0, `zh empty ${key}`);
  }
  assert.equal(en['drafting_settings.snap_grid.major_line_every'], 'Major line every:');
  assert.equal(en['drafting_settings.polar.track_orthogonally_only'], 'Track orthogonally only');
  assert.equal(en['drafting_settings.osnap3d.on'], '3D Object Snap On (F4)');
  assert.equal(en['drafting_settings.osnap3d.point_cloud'], 'Point Cloud');
  assert.equal(en['drafting_settings.osnap.tracking_on'], 'Object Snap Tracking On (F11)');
});
