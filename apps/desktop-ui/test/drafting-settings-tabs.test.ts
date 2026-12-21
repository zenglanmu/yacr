// Drafting Settings remaining tabs: pure placeholder descriptors,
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
import {
  SNAP_TYPE_GRID,
  SNAP_TYPE_POLAR,
  polarDistanceLockedByGridSnap,
} from '../src/cad/polar-tracking.ts';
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

test('Snap and Grid placeholders cover only the right-column grid groups', () => {
  assert.equal(SNAP_GRID_PLACEHOLDERS.columns.length, 1);
  assert.equal(SNAP_GRID_PLACEHOLDERS.columns[0].id, 'snap-grid-right');
  assert.deepEqual(
    SNAP_GRID_PLACEHOLDERS.columns[0].groups.map(group => group.titleKey),
    [
      'drafting_settings.snap_grid.grid_style',
      'drafting_settings.snap_grid.grid_spacing',
      'drafting_settings.snap_grid.grid_behavior',
    ],
  );
  const fields = fieldsOf(SNAP_GRID_PLACEHOLDERS);
  assert.deepEqual(fields.map(field => field.id), [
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
  // The duplicate Snap spacing group and the misnamed Snap style group are
  // gone: the tab now renders Snap spacing and Snap type as real groups.
  const titles = SNAP_GRID_PLACEHOLDERS.columns
    .flatMap(column => column.groups.map(group => group.titleKey));
  assert.equal(titles.includes('drafting_settings.snap_grid.snap_spacing_group'), false);
  assert.equal(titles.includes('drafting_settings.snap_grid.snap_style'), false);
  for (const staleId of [
    'drafting-settings-snap-x-spacing',
    'drafting-settings-snap-y-spacing',
    'drafting-settings-equal-xy-spacing',
    'drafting-settings-snap-style-rectangular',
    'drafting-settings-snap-style-isometric',
  ]) {
    assert.equal(fields.some(field => field.id === staleId), false, `${staleId} is not duplicated`);
  }
  const byId = new Map(fields.map(field => [field.id, field]));
  assert.equal(byId.get('drafting-settings-grid-x-spacing').value, '0.5000');
  assert.equal(byId.get('drafting-settings-grid-y-spacing').value, '0.5000');
  assert.equal(byId.get('drafting-settings-major-line-every').value, '5');
  assert.equal(byId.get('drafting-settings-adaptive-grid').checked, true);
  assert.equal(byId.get('drafting-settings-grid-beyond-limits').checked, true);
  const gridStyle = SNAP_GRID_PLACEHOLDERS.columns[0].groups[0];
  assert.equal(gridStyle.prefaceKey, 'drafting_settings.snap_grid.display_dotted_grid');
});

test('Grid snap greys out Polar distance only when the polar settings are known', () => {
  assert.equal(polarDistanceLockedByGridSnap(true, SNAP_TYPE_GRID), true);
  assert.equal(polarDistanceLockedByGridSnap(true, SNAP_TYPE_POLAR), false);
  assert.equal(
    polarDistanceLockedByGridSnap(false, SNAP_TYPE_GRID),
    false,
    'an unreported polar block never guesses the Grid snap linkage',
  );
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
    'drafting_settings.osnap3d.modes.knot',
    'drafting_settings.osnap3d.modes.perpendicular',
    'drafting_settings.osnap3d.modes.nearest_to_face',
  ]);
  assert.equal(left.fields.length, 6, 'the 3D Object Snap modes group has the six official rows');
  assert.equal(right.fields.length, 8, 'the Point Cloud group has the eight official rows');
  assert.equal(left.fields.find(field => field.id === 'drafting-settings-3d-center-of-face').checked, true);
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
  assert.ok(snap3d.includes('<PendingGroupBox'));
  assert.ok(snap3d.includes('<PendingField'));
  assert.equal(snap3d.includes('onChange={'), false);
  assert.equal(snap3d.includes('onClick={'), false);
  assert.equal(snap3d.includes('runCommand'), false);
  assert.equal(snap3d.includes('invoke('), false);
  assert.ok(snap3d.includes('OBJECT_SNAP_3D_PLACEHOLDERS'));
  assert.ok(snap3d.includes('drafting-settings__two-columns'));
  assert.ok(snap3d.includes('OBJECT_SNAP_3D_PLACEHOLDERS.warningKey'));
  assert.ok(polar.includes('OBJECT_SNAP_TRACKING_SETTINGS_PENDING'));
  // The tab reports and requests; it never talks to the host directly.
  assert.equal(polar.includes('runCommand'), false);
  assert.equal(polar.includes('invoke'), false);
  assert.equal(polar.includes('SETVAR AUTOSNAP'), false);
  const snap = await readModule('components/drafting-settings-snap-grid-tab.tsx');
  assert.ok(snap.includes('SNAP_GRID_PLACEHOLDERS'));
  assert.ok(snap.includes('onToggleSnap'));
  assert.ok(snap.includes('onToggleGrid'));
  assert.ok(snap.includes('onSpacingChange'));
  assert.ok(snap.includes('onPolarDistanceChange'));
  assert.ok(snap.includes('onSelectSnapType'));
  // No Apply button: the dialog's OK button is the only commit path.
  assert.equal(snap.includes('onApplySpacing'), false);
  assert.equal(snap.includes('onApplyPolarDistance'), false);
  assert.equal(snap.includes('snap_spacing_apply'), false);
  assert.equal(snap.includes('type="submit"'), false);
  assert.ok(snap.includes("t('drafting_settings.snap_on')"));
  assert.ok(snap.includes("t('drafting_settings.grid_on')"));
  assert.ok(snap.includes("t('drafting_settings.snap_grid.snap_spacing_group')"));
  assert.ok(snap.includes("t('drafting_settings.snap_grid.polar_spacing')"));
  assert.ok(snap.includes("t('drafting_settings.snap_grid.snap_type')"));
  assert.ok(snap.includes('id="drafting-settings-snap-x-spacing"'));
  assert.ok(snap.includes('id="drafting-settings-snap-y-spacing"'));
  assert.ok(snap.includes('id="drafting-settings-equal-xy-spacing"'));
  assert.ok(snap.includes('id="drafting-settings-polar-distance"'));
  assert.ok(snap.includes('id="drafting-settings-snap-type-grid"'));
  assert.ok(snap.includes('id="drafting-settings-snap-type-polar"'));
  assert.ok(snap.includes('disabled={polarDistanceDisabled || polarDistanceGridSnapLocked}'));
  assert.ok(snap.includes('polarDistanceGridSnapLocked'));
  assert.ok(snap.includes('<PendingGroupBox'));
  // The page no longer renders the duplicate placeholder layout, the boundary
  // block or the developer pending tag.
  assert.equal(snap.includes('DraftingSettingsBoundary'), false);
  assert.equal(snap.includes('PendingLayout'), false);
  assert.equal(snap.includes('pending_tag'), false);
  assert.equal(snap.includes('unmodelled'), false);
  assert.equal(/AutoCAD|2024/.test(snap), false, 'no reference product name in the page');
  assert.equal(
    /not modelled|in this build|this build|未建模|本构建|本宿主/i.test(snap),
    false,
    'no developer tone in the page',
  );
  // Disabled placeholders carry the short neutral reason, and the group-box
  // renderer never adds a pending tag or boundary note.
  assert.ok(placeholders.includes("field.reasonKey ?? 'drafting_settings.unavailable'"));
  assert.ok(placeholders.includes('title={reason}'));
  assert.ok(placeholders.includes('export function PendingGroupBox'));
  const boxStart = placeholders.indexOf('export function PendingGroupBox');
  const box = placeholders.slice(boxStart);
  assert.equal(box.includes('pending_tag'), false);
  assert.equal(box.includes('unmodelled'), false);
  const osnap = await readModule('components/drafting-settings-object-snap-tab.tsx');
  assert.ok(osnap.includes('OBJECT_SNAP_TRACKING_PLACEHOLDER'));
  assert.ok(osnap.includes('<PendingField field={OBJECT_SNAP_TRACKING_PLACEHOLDER} />'));
  assert.ok(osnap.includes('OBJECT_SNAP_MODE_COLUMNS'));
  assert.ok(osnap.includes('onToggleMode'));
  assert.ok(osnap.includes('onSetAllModes'));
  assert.ok(osnap.includes('onToggleObjectSnap'));
  assert.ok(osnap.includes('drafting-settings__osnap-modes'));
  assert.ok(osnap.includes('drafting-settings__info'));
  assert.ok(osnap.includes("t('drafting_settings.unavailable')"));
  assert.equal(osnap.includes('drafting-settings__mode-pending'), false);
  assert.equal(osnap.includes('not_modelled'), false);
  assert.equal(/AutoCAD|2024/.test(osnap), false, 'no reference product name in the page');
  assert.equal(
    /not modelled|in this build|this build|未建模|本构建|本宿主/i.test(osnap),
    false,
    'no developer tone in the page',
  );
  // No hardcoded CJK in any new module.
  for (const name of [
    'components/drafting-settings-fields.ts',
    'components/drafting-settings-placeholders.tsx',
    'components/drafting-settings-snap-grid-tab.tsx',
    'components/drafting-settings-polar-tracking-tab.tsx',
    'components/drafting-settings-object-snap-tab.tsx',
    'components/drafting-settings-3d-object-snap-tab.tsx',
    'components/drafting-settings-dynamic-input-tab.tsx',
    'components/drafting-settings-quick-properties-tab.tsx',
    'components/drafting-settings-selection-cycling-tab.tsx',
  ]) {
    const source = await readModule(name);
    assert.equal(/[\u3400-\u4dbf\u4e00-\u9fff\u3000-\u303f\uff00-\uffef]/.test(source), false, name);
  }
});

test('the dialog mounts all seven tab components and keeps the real controls live', async () => {
  const dialog = await readModule('components/DraftingSettingsDialog.tsx');
  assert.ok(dialog.includes('<SnapGridTab'));
  assert.ok(dialog.includes('<PolarTrackingTab'));
  assert.ok(dialog.includes('<ObjectSnapTab'));
  assert.ok(dialog.includes('<ObjectSnap3DTab />'));
  assert.ok(dialog.includes('<DynamicInputTab'));
  assert.ok(dialog.includes('<QuickPropertiesTab'));
  assert.ok(dialog.includes('<SelectionCyclingTab'));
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
    'drafting_settings.unavailable',
    'drafting_settings.snap_grid.snap_spacing_group',
    'drafting_settings.snap_grid.snap_x_spacing',
    'drafting_settings.snap_grid.snap_y_spacing',
    'drafting_settings.snap_grid.equal_xy_spacing',
    'drafting_settings.snap_grid.snap_xy_same',
    'drafting_settings.snap_grid.polar_spacing',
    'drafting_settings.snap_grid.polar_distance',
    'drafting_settings.snap_grid.polar_distance_grid_snap',
    'drafting_settings.snap_grid.snap_type',
    'drafting_settings.snap_grid.grid_snap',
    'drafting_settings.snap_grid.rectangular_snap',
    'drafting_settings.snap_grid.isometric_snap',
    'drafting_settings.snap_grid.polar_snap',
    ...OBJECT_SNAP_MODE_COLUMNS.flat().map(mode => mode.labelKey),
  ]);
  for (const key of keys) {
    assert.equal(typeof en[key], 'string', `en missing ${key}`);
    assert.equal(typeof zh[key], 'string', `zh missing ${key}`);
    assert.ok(en[key].trim().length > 0, `en empty ${key}`);
    assert.ok(zh[key].trim().length > 0, `zh empty ${key}`);
  }
  assert.equal(en['drafting_settings.snap_grid.major_line_every'], 'Major line every:');
  assert.equal(en['drafting_settings.snap_grid.snap_x_spacing'], 'Snap X spacing:');
  assert.equal(en['drafting_settings.snap_grid.snap_y_spacing'], 'Snap Y spacing:');
  assert.equal(en['drafting_settings.snap_grid.grid_style'], 'Grid style');
  assert.equal(en['drafting_settings.snap_grid.display_dotted_grid'], 'Display dotted grid in:');
  assert.equal(en['drafting_settings.snap_grid.polar_distance_grid_snap'], 'Available with PolarSnap.');
  assert.equal(en['drafting_settings.snap_grid.snap_xy_same'], 'X and Y spacing are the same.');
  assert.equal(en['drafting_settings.unavailable'], 'Currently unavailable');
  assert.equal(zh['drafting_settings.snap_grid.snap_x_spacing'], '捕捉 X 间距:');
  assert.equal(zh['drafting_settings.snap_grid.polar_distance_grid_snap'], '选择极轴捕捉后可用。');
  assert.equal(zh['drafting_settings.unavailable'], '当前不可用');
  assert.equal(en['drafting_settings.polar.track_orthogonally_only'], 'Track orthogonally only');
  assert.equal(en['drafting_settings.osnap3d.on'], '3D Object Snap On (F4)');
  assert.equal(en['drafting_settings.osnap3d.point_cloud'], 'Point Cloud');
  assert.equal(en['drafting_settings.osnap.tracking_on'], 'Object Snap Tracking On (F11)');

  // Removed duplicate/old Snap and Grid copy stays gone from both catalogs.
  for (const key of [
    'drafting_settings.hint',
    'drafting_settings.snap_spacing',
    'drafting_settings.snap_spacing_unit',
    'drafting_settings.snap_spacing_apply',
    'drafting_settings.unmodelled.grid_spacing',
    'drafting_settings.snap_grid.snap_style',
    'drafting_settings.snap_grid.polar_snap_note',
    'drafting_settings.snap_grid.polar_distance_note',
    'drafting_settings.pending_tag',
    'drafting_settings.unmodelled.title',
    'drafting_settings.unmodelled.object_snap_modes',
    'drafting_settings.unmodelled.object_snap_3d',
    'drafting_settings.osnap.not_modelled',
    'drafting_settings.osnap.not_modelled_hint',
    'drafting_settings.osnap.modes_hint',
    'drafting_settings.osnap3d.modes.node',
    'drafting_settings.polar.tracking_pending',
    'drafting_settings.qp.hint',
    'drafting_settings.sc.pending_behavior',
    'drafting_settings.dyn.pending',
  ]) {
    assert.equal(key in en, false, `en drops ${key}`);
    assert.equal(key in zh, false, `zh drops ${key}`);
  }

  // The Snap and Grid copy stays neutral: no reference product name, no
  // implementation vocabulary and no reference-product wording.
  const pageKeys = Object.keys(en).filter(key => key.startsWith('drafting_settings.snap_grid.'));
  assert.ok(pageKeys.length >= 25, `expected the Snap and Grid rows, got ${pageKeys.length}`);
  for (const key of pageKeys) {
    assert.equal(key in zh, true, `zh missing ${key}`);
    assert.ok(en[key].trim().length > 0, key);
    assert.ok(zh[key].trim().length > 0, key);
    assert.equal(
      /autocad|2024/i.test(en[key]) || /autocad|2024/i.test(zh[key]),
      false,
      `reference product name in ${key}`,
    );
    assert.equal(
      /not model|in this build|this build|this host|未建模|本构建|本宿主|参考实现|官方/i.test(en[key])
        || /not model|in this build|this build|this host|未建模|本构建|本宿主|参考实现|官方/i.test(zh[key]),
      false,
      `developer tone in ${key}`,
    );
  }
  for (const key of ['drafting_settings.unavailable', 'drafting_settings.snap_grid.snap_xy_same',
    'drafting_settings.snap_grid.polar_distance_grid_snap']) {
    assert.equal(typeof en[key], 'string', `en missing ${key}`);
    assert.equal(typeof zh[key], 'string', `zh missing ${key}`);
    assert.ok(en[key].trim().length > 0, key);
    assert.ok(zh[key].trim().length > 0, key);
    assert.equal(
      /autocad|2024|not model|this build|this host|未建模|本构建|本宿主|参考实现|官方/i.test(en[key])
        || /autocad|2024|not model|this build|this host|未建模|本构建|本宿主|参考实现|官方/i.test(zh[key]),
      false,
      `developer tone in ${key}`,
    );
  }
});
