// AutoCAD 2024 Drafting Settings remaining tabs: pure placeholder descriptors,
// official field order, disabled + pending rendering contract, real vs disabled
// controls and bilingual catalog coverage.
import test from 'node:test';
import assert from 'node:assert/strict';
import {
  OBJECT_SNAP_3D_PLACEHOLDERS,
  OBJECT_SNAP_MODE_COLUMNS,
  OBJECT_SNAP_TRACKING_PLACEHOLDER,
  OBJECT_SNAP_TRACKING_SETTINGS_PENDING,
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
    'drafting-settings-snap-style-rectangular',
    'drafting-settings-snap-style-isometric',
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
      'drafting_settings.snap_grid.snap_style',
      'drafting_settings.snap_grid.grid_style',
      'drafting_settings.snap_grid.grid_spacing',
      'drafting_settings.snap_grid.grid_behavior',
    ],
  );
  const byId = new Map(fields.map(field => [field.id, field]));
  assert.equal(byId.get('drafting-settings-snap-x-spacing').value, '0.5000');
  assert.equal(byId.get('drafting-settings-snap-y-spacing').value, '0.5000');
  assert.equal(byId.get('drafting-settings-equal-xy-spacing').checked, true);
  // The snap type (`SNAPTYPE`) and the polar distance (`POLARDIST`) are real
  // controls now, so only the snap *style* stays a placeholder.
  assert.equal(byId.get('drafting-settings-snap-style-rectangular').checked, true);
  assert.equal(
    byId.get('drafting-settings-snap-style-rectangular').name,
    byId.get('drafting-settings-snap-style-isometric').name,
  );
  assert.equal(byId.get('drafting-settings-snap-style-isometric').checked, undefined);
  assert.equal(byId.get('drafting-settings-grid-x-spacing').value, '0.5000');
  assert.equal(byId.get('drafting-settings-grid-y-spacing').value, '0.5000');
  assert.equal(byId.get('drafting-settings-major-line-every').value, '5');
  assert.equal(byId.get('drafting-settings-adaptive-grid').checked, true);
  assert.equal(byId.get('drafting-settings-grid-beyond-limits').checked, true);
  const gridStyle = SNAP_GRID_PLACEHOLDERS.columns[1].groups[0];
  assert.equal(gridStyle.prefaceKey, 'drafting_settings.snap_grid.display_dotted_grid');
});

test('the Polar page keeps only the object snap tracking settings pending', () => {
  // The polar tokens are real now (`AUTOSNAP` bit 8 / `POLARANG` / `POLARADDANG` /
  // `POLARMODE` bit 1 and 4); only OTRACK's two settings remain placeholders.
  assert.deepEqual(OBJECT_SNAP_TRACKING_SETTINGS_PENDING.map(field => field.id), [
    'drafting-settings-polar-track-orthogonally',
    'drafting-settings-polar-track-all-angles',
  ]);
  const [orthogonal, allAngles] = OBJECT_SNAP_TRACKING_SETTINGS_PENDING;
  assert.equal(orthogonal.kind, 'radio');
  assert.equal(allAngles.kind, 'radio');
  assert.equal(orthogonal.name, allAngles.name);
  assert.equal(orthogonal.checked, true);
  assert.equal(allAngles.checked, undefined);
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
    ...OBJECT_SNAP_TRACKING_SETTINGS_PENDING,
    ...fieldsOf(OBJECT_SNAP_3D_PLACEHOLDERS),
    OBJECT_SNAP_TRACKING_PLACEHOLDER,
    ...(SNAP_GRID_PLACEHOLDERS.topFields ?? []),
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
  // The 3D Object Snap page is placeholder-only. The Polar page now owns real
  // controls (the polar tokens), so it renders its OTRACK rows as individual
  // pending fields and never dispatches a command itself — the dialog owns every
  // write (one `SETVAR` per control through the shared funnel).
  const polar = await readModule('components/drafting-settings-polar-tracking-tab.tsx');
  const snap3d = await readModule('components/drafting-settings-3d-object-snap-tab.tsx');
  assert.ok(snap3d.includes('<PendingLayout layout='));
  assert.equal(snap3d.includes('onChange={'), false);
  assert.equal(snap3d.includes('onClick={'), false);
  assert.equal(snap3d.includes('runCommand'), false);
  assert.ok(snap3d.includes('OBJECT_SNAP_3D_PLACEHOLDERS'));
  assert.ok(polar.includes('OBJECT_SNAP_TRACKING_SETTINGS_PENDING'));
  // The tab reports and requests; it never talks to the host directly.
  assert.equal(polar.includes('runCommand'), false);
  assert.equal(polar.includes('invoke'), false);
  assert.equal(polar.includes('SETVAR AUTOSNAP'), false);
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
  assert.ok(dialog.includes('<PolarTrackingTab'));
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
    ...OBJECT_SNAP_TRACKING_SETTINGS_PENDING.map(field => field.labelKey),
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
