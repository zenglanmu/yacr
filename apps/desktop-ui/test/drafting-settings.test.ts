// Drafting Settings dialog (bare DSETTINGS): selector
// route, chrome surface, live host wiring, the seven official pages, honest
// unmodelled pages and the bilingual catalog.
import test from 'node:test';
import assert from 'node:assert/strict';
import { localSelectorFor } from '../src/commands/local-selectors.ts';
import { isDSettingsCommand } from '../src/commands/chrome-commands.ts';
import {
  chromeSurfaceSnapshot,
  closeDraftingSettings,
  openDraftingSettings,
  openPointStyleDialog,
  resetChromeSurfaces,
} from '../src/chrome/surfaces.ts';
import { readCatalog, readModule } from './helpers.ts';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');

// The dialog was split into focused submodules to keep every file under the
// 1000-line ceiling; structural contract tests read the whole module set.
const DRAFTING_SETTINGS_MODULES = [
  'components/DraftingSettingsDialog.tsx',
  'components/drafting-settings-fields.ts',
  'components/drafting-settings-placeholders.tsx',
  'components/drafting-settings-snap-grid-tab.tsx',
  'components/drafting-settings-polar-tracking-tab.tsx',
  'components/drafting-settings-object-snap-tab.tsx',
  'components/drafting-settings-3d-object-snap-tab.tsx',
  'components/drafting-settings-dynamic-input-tab.tsx',
  'components/drafting-settings-quick-properties-tab.tsx',
  'components/drafting-settings-selection-cycling-tab.tsx',
];

async function readDraftingSettingsSource() {
  const parts = await Promise.all(DRAFTING_SETTINGS_MODULES.map(name => readModule(name)));
  return parts.join('\n');
}

test('DSETTINGS opens the drafting settings surface on every layout', () => {
  assert.equal(isDSettingsCommand('DSETTINGS'), true);
  assert.equal(isDSettingsCommand(' dsettings '), true);
  assert.equal(isDSettingsCommand('DSETTINGS 1'), false);
  assert.deepEqual(localSelectorFor('DSETTINGS', 'desktop'), { kind: 'draftingSettings' });
  assert.deepEqual(localSelectorFor('dsettings', 'mobile'), { kind: 'draftingSettings' });
  // OPTIONS is untouched: it still opens the Options dialog with no tab.
  assert.deepEqual(localSelectorFor('OPTIONS', 'desktop'), { kind: 'options', tab: null });
  assert.deepEqual(localSelectorFor('options', 'mobile'), { kind: 'options', tab: null });
});

test('the chrome surface store opens and closes draftingSettings idempotently', () => {
  resetChromeSurfaces();
  assert.equal(chromeSurfaceSnapshot().draftingSettings, false);
  openDraftingSettings();
  assert.equal(chromeSurfaceSnapshot().draftingSettings, true);
  // One chrome float at a time: opening another surface closes this dialog.
  openPointStyleDialog();
  assert.equal(chromeSurfaceSnapshot().draftingSettings, false);
  openDraftingSettings();
  closeDraftingSettings();
  assert.equal(chromeSurfaceSnapshot().draftingSettings, false);
  closeDraftingSettings();
  assert.equal(chromeSurfaceSnapshot().draftingSettings, false, 'a repeat close is a success');
  resetChromeSurfaces();
});

test('the dialog is mounted through the shared surface and uses the modal tab pattern', async () => {
  const component = await readModule('components/DraftingSettingsDialog.tsx');
  assert.ok(component.includes('createPortal('));
  assert.ok(component.includes('role="dialog"'));
  assert.ok(component.includes('aria-modal="true"'));
  assert.ok(component.includes('aria-labelledby="drafting-settings-heading"'));
  assert.ok(component.includes('role="tablist"'));
  assert.ok(component.includes('role="tab"'));
  assert.ok(component.includes('role="tabpanel"'));
  assert.ok(component.includes("event.key !== 'Escape'"));
  assert.ok(component.includes('onPointerDown={event => { if (event.target === event.currentTarget) onClose(); }}'));
  assert.ok(component.includes("import './drafting-settings.css'"));
  assert.ok(component.includes('shell.openOptionsPopup()'), 'Options... opens the real Options dialog');
  assert.ok(component.includes("t('drafting_settings.ok')"));
  assert.ok(component.includes("t('drafting_settings.cancel')"));
  assert.ok(component.includes("t('drafting_settings.help')"));
  assert.ok(component.includes("t('drafting_settings.help_unavailable')"));
  assert.equal(/[\u3400-\u4dbf\u4e00-\u9fff\u3000-\u303f\uff00-\uffef]/.test(component), false, 'no hardcoded CJK');

  const surfaces = await readModule('chrome/surfaces.ts');
  assert.ok(surfaces.includes('readonly draftingSettings: boolean'));
  assert.ok(surfaces.includes('draftingSettings: false,'));
  assert.ok(surfaces.includes('export function openDraftingSettings()'));
  assert.ok(surfaces.includes('export function closeDraftingSettings()'));
  const chrome = await readModule('components/ChromeSurfaces.tsx');
  assert.ok(chrome.includes('{state.draftingSettings ? <DraftingSettingsDialog onClose={closeDraftingSettings} /> : null}'));
  const app = await readModule('App.tsx');
  assert.ok(app.includes('openDraftingSettings,'));
  const selectors = await readModule('commands/local-selectors.ts');
  assert.ok(selectors.includes("case 'draftingSettings': openDraftingSettings(); break;"));
});

test('the dialog wires live host status to the real command and setting channels', async () => {
  const component = await readModule('components/DraftingSettingsDialog.tsx');
  // Reads the host status only.
  assert.ok(component.includes('status?.snapGridEnabled === true'));
  assert.ok(component.includes('status?.gridEnabled === true'));
  assert.ok(component.includes('status?.snapEnabled === true'));
  assert.ok(component.includes('status?.snapSpacing'));
  assert.ok(component.includes('statusDynMode(status)'));
  assert.ok(component.includes('statusDynamicPrompt(status)'));
  // Real router command strings.
  assert.ok(component.includes("'SETVAR SNAP ON'"));
  assert.ok(component.includes("'SETVAR SNAP OFF'"));
  assert.ok(component.includes("'SETVAR GRID ON'"));
  assert.ok(component.includes("'SETVAR GRID OFF'"));
  assert.ok(component.includes('`SETVAR SNAPUNIT ${spacingText.trim()}`'));
  assert.ok(component.includes("'OSNAP'"));
  assert.ok(component.includes('if (osnapDisabled || next === osnapOn) return;'),
    'the OSNAP toggle is only sent when the target state differs from the host');
  // Dynamic input writes the existing cad_set_setting keys through writeSetting.
  assert.ok(component.includes("from '../host/invoke.ts'"));
  assert.ok(component.includes("from '../options/options.ts'"));
  assert.ok(component.includes('writeSetting(invoke, key, value)'));
  assert.ok(component.includes("writeInteraction('dynMode'"));
  assert.ok(component.includes("writeInteraction('dynamicPrompt'"));
  // Polar distance follows the real snap type: Grid snap greys it out only when
  // the polar block is known, while the OK commit path stays the existing one.
  assert.ok(component.includes('polarDistanceLockedByGridSnap(polarKnown, polar.snapType)'));
  assert.ok(component.includes('const polarDistanceUnavailable = busy || !hasDocument || !polarKnown;'));
  assert.ok(component.includes('polarDistanceDisabled={polarDistanceUnavailable}'));
  assert.ok(component.includes('!polarDistanceUnavailable && polarDistanceAdmitted'));
  // No fabricated invoke channel and no optimistic local mirrors of host state.
  assert.equal(/invoke\s*\(/.test(component), false, 'the dialog must not call invoke directly');
  assert.ok(!component.includes('const [snap'));
  assert.ok(!component.includes('const [grid'));
  assert.ok(!component.includes('const [osnap'));
  assert.ok(!component.includes('const [dynamic'));
  assert.ok(!component.includes('const [pointerInput'));
});

test('OK commits drafts and every failure surfaces a localized error', async () => {
  const dialog = await readModule('components/DraftingSettingsDialog.tsx');
  // The shared command funnel clears the old error, surfaces a failed command
  // through command_failed and always releases the busy guard.
  assert.ok(dialog.includes("setError(t('drafting_settings.error.command_failed'"));
  assert.ok(dialog.includes('setError(null);'));
  assert.ok(dialog.includes('if (busy) return;'));
  assert.ok(dialog.includes('setBusy(true);'));
  assert.ok(dialog.includes('finally {'));
  assert.ok(dialog.includes('setBusy(false);'));
  // Setting writes surface a refusal or a thrown failure through
  // settings_refused; both the dynamic-input and Quick Properties paths use it.
  assert.ok(dialog.includes("if (result.kind !== 'accepted')"));
  assert.ok(dialog.includes("setError(t('drafting_settings.error.settings_refused'"));
  assert.ok(dialog.includes("writeSetting(invoke, key, value)"));
  // OK validates the drafts, commits them through the existing commands, jumps
  // back to the owning page on a validation failure and closes on success.
  const okStart = dialog.indexOf('async function confirmOk()');
  const okEnd = dialog.indexOf('function onTabKeyDown', okStart);
  assert.ok(okStart >= 0 && okEnd > okStart, 'confirmOk is present');
  const ok = dialog.slice(okStart, okEnd);
  assert.ok(ok.includes("setActiveTab('snapGrid')"));
  assert.ok(ok.includes("t('drafting_settings.error.snap_spacing_invalid')"));
  assert.ok(ok.includes("t('drafting_settings.error.polar_distance_invalid')"));
  assert.ok(ok.includes('`SETVAR SNAPUNIT ${spacingText.trim()}`'));
  assert.ok(ok.includes('polarDistanceCommand(distance)'));
  assert.ok(ok.includes('onClose();'));
  // The tab modules report through callbacks only and never talk to the host
  // or dispatch a command themselves.
  for (const name of [
    'components/drafting-settings-object-snap-tab.tsx',
    'components/drafting-settings-3d-object-snap-tab.tsx',
    'components/drafting-settings-polar-tracking-tab.tsx',
    'components/drafting-settings-dynamic-input-tab.tsx',
    'components/drafting-settings-quick-properties-tab.tsx',
    'components/drafting-settings-selection-cycling-tab.tsx',
    'components/drafting-settings-snap-grid-tab.tsx',
  ]) {
    const source = await readModule(name);
    assert.equal(source.includes('runCommand'), false, `${name} never dispatches`);
    assert.equal(source.includes('invoke('), false, `${name} never invokes`);
  }
});

test('the seven pages exist and mount the official tab components', async () => {
  const component = await readDraftingSettingsSource();
  const dialog = await readModule('components/DraftingSettingsDialog.tsx');
  for (const page of [
    'snapGrid', 'polarTracking', 'objectSnap', 'objectSnap3d',
    'dynamicInput', 'quickProperties', 'selectionCycling',
  ]) {
    assert.ok(dialog.includes(`'${page}'`), `${page} page is wired`);
  }
  assert.ok(dialog.includes('<SnapGridTab'));
  assert.ok(dialog.includes('<PolarTrackingTab'));
  assert.ok(dialog.includes('<ObjectSnapTab'));
  assert.ok(dialog.includes('<ObjectSnap3DTab />'));
  assert.ok(dialog.includes('<DynamicInputTab'));
  assert.ok(dialog.includes('<QuickPropertiesTab'));
  assert.ok(dialog.includes('<SelectionCyclingTab'));
  // The page list has no standalone Object Snap Tracking page; tracking lives on Object Snap.
  assert.ok(!component.includes('objectSnapTracking'));
  assert.ok(!component.includes('drafting_settings.tab.object_snap_tracking'));
  // The developer boundary blocks, pending tags and unmodelled copy are gone
  // from every page module.
  assert.equal(
    /drafting_settings\.unmodelled|pending_tag|DraftingSettingsBoundary|boundary\(/.test(component),
    false,
    'no boundary block or pending tag remains',
  );
  // The local snap-spacing gate mirrors the host SNAPUNIT grammar.
  assert.ok(component.includes('isPositiveSnapSpacing'));
  assert.ok(component.includes('Number.isFinite(value) && value > 0'));
  for (const fake of ['polar_on', 'tracking_on', 'grid_spacing_x', 'osnap_mode_endpoint', 'object_snap_3d_on', 'quick_properties_on']) {
    assert.equal(en[`drafting_settings.${fake}`], undefined, `${fake} must have no fake control`);
  }
});

test('each remaining page uses the official group boxes and ordering', async () => {
  const objectSnap = await readModule('components/drafting-settings-object-snap-tab.tsx');
  assert.ok(objectSnap.includes('drafting-settings__top-row'));
  assert.ok(objectSnap.includes('drafting-settings__osnap-modes'));
  assert.ok(objectSnap.includes("t('drafting_settings.osnap.modes_title')"));
  assert.ok(objectSnap.includes("t('drafting_settings.osnap.tracking_help')"));
  assert.ok(objectSnap.indexOf('drafting_settings.object_snap_on')
    < objectSnap.indexOf('drafting_settings.osnap.modes_title'));

  const osnap3d = await readModule('components/drafting-settings-3d-object-snap-tab.tsx');
  const fields = await readModule('components/drafting-settings-fields.ts');
  assert.ok(osnap3d.includes('drafting-settings__two-columns'));
  assert.ok(osnap3d.includes('<PendingGroupBox group={left} />'));
  assert.ok(osnap3d.includes('<PendingGroupBox group={right} />'));
  assert.ok(osnap3d.includes('OBJECT_SNAP_3D_PLACEHOLDERS.warningKey'));
  assert.ok(fields.indexOf("drafting_settings.osnap3d.modes.vertex")
    < fields.indexOf("drafting_settings.osnap3d.modes.nearest_to_face"));
  assert.ok(fields.indexOf("drafting_settings.osnap3d.cloud.node")
    < fields.indexOf("drafting_settings.osnap3d.cloud.centerline"));
  assert.equal(fields.includes('drafting_settings.osnap3d.modes.node'), false,
    'the 3D modes group has the six official rows');

  const polar = await readModule('components/drafting-settings-polar-tracking-tab.tsx');
  assert.ok(polar.includes('drafting-settings__two-columns'));
  const polarGroups = [
    'drafting_settings.polar.angle_settings',
    'drafting_settings.polar.tracking_settings',
    'drafting_settings.polar.angle_measurement',
  ];
  const polarPositions = polarGroups.map(key => polar.indexOf(key));
  assert.equal(polarPositions.every(index => index >= 0), true);
  assert.deepEqual(polarPositions, [...polarPositions].sort((a, b) => a - b));
  assert.ok(polar.includes('<fieldset className="drafting-settings__group-box'));

  const dynamicInput = await readModule('components/drafting-settings-dynamic-input-tab.tsx');
  const dynamicGroups = [
    'drafting_settings.dynamic_pointer',
    'drafting_settings.dynamic_dimension',
    'drafting_settings.dyn.pointer_preview',
    'drafting_settings.dyn.dimension_preview',
    'drafting_settings.dyn.dynamic_prompts',
    'drafting_settings.dyn.tooltip_appearance',
  ];
  const dynamicPositions = dynamicGroups.map(key => dynamicInput.indexOf(key));
  assert.equal(dynamicPositions.every(index => index >= 0), true);
  assert.deepEqual(dynamicPositions, [...dynamicPositions].sort((a, b) => a - b));
  assert.ok(dynamicInput.includes('drafting-settings__two-columns'));

  const quick = await readModule('components/drafting-settings-quick-properties-tab.tsx');
  const quickGroups = [
    'drafting_settings.qp.display_on_selection',
    'drafting_settings.qp.palette_display',
    'drafting_settings.qp.palette_location',
    'drafting_settings.qp.palette_behavior',
  ];
  const quickPositions = quickGroups.map(key => quick.indexOf(key));
  assert.equal(quickPositions.every(index => index >= 0), true);
  assert.deepEqual(quickPositions, [...quickPositions].sort((a, b) => a - b));

  const selection = await readModule('components/drafting-settings-selection-cycling-tab.tsx');
  assert.ok(selection.includes("t('drafting_settings.sc.group')"));
  assert.ok(selection.includes('<fieldset className="drafting-settings__group-box">'));
});

test('Snap and Grid uses the two-column layout in official order without duplicates or Apply', async () => {
  const snap = await readModule('components/drafting-settings-snap-grid-tab.tsx');
  const fields = await readModule('components/drafting-settings-fields.ts');
  const dialog = await readModule('components/DraftingSettingsDialog.tsx');
  const css = await readModule('components/drafting-settings.css');
  // Top row: Snap On left, Grid On right; then the left column in official
  // order and the right-hand grid groups after it.
  const leftOrder = [
    'id="drafting-settings-snap-on"',
    'id="drafting-settings-grid-on"',
    'drafting_settings.snap_grid.snap_spacing_group',
    'drafting_settings.snap_grid.snap_x_spacing',
    'drafting_settings.snap_grid.snap_y_spacing',
    'drafting_settings.snap_grid.equal_xy_spacing',
    'drafting_settings.snap_grid.polar_spacing',
    'drafting_settings.snap_grid.polar_distance',
    'drafting_settings.snap_grid.snap_type',
    'drafting_settings.snap_grid.grid_snap',
    'drafting_settings.snap_grid.rectangular_snap',
    'drafting_settings.snap_grid.isometric_snap',
    'drafting_settings.snap_grid.polar_snap',
  ];
  const positions = leftOrder.map(marker => snap.indexOf(marker));
  assert.equal(positions.every(index => index >= 0), true, 'every Snap/Grid marker is rendered');
  assert.deepEqual(positions, [...positions].sort((a, b) => a - b), 'Snap/Grid keeps the official order');
  assert.ok(
    snap.indexOf('drafting_settings.snap_grid.snap_type')
      < snap.indexOf('SNAP_GRID_PLACEHOLDERS.columns.map'),
    'the right-column grid groups follow the left column',
  );
  // No duplicated Snap spacing or misnamed Snap style group.
  assert.equal((snap.match(/snap_spacing_group/g) ?? []).length, 1);
  assert.equal(snap.includes('snap_style'), false);
  assert.equal(fields.includes('snap_spacing_group'), false);
  assert.equal(fields.includes('snap_style'), false);
  assert.equal(fields.includes('drafting-settings-snap-x-spacing'), false);
  // Two columns in the stylesheet.
  assert.ok(css.includes('.drafting-settings__snap-grid {'));
  assert.ok(css.includes('grid-template-columns: minmax(0, 1fr) minmax(0, 1fr);'));
  // No Apply: the dialog's OK handler remains the only commit path.
  for (const source of [snap, dialog]) {
    assert.equal(source.includes('snap_spacing_apply'), false);
    assert.equal(source.includes('spacingApplyDisabled'), false);
    assert.equal(source.includes('polarDistanceApplyDisabled'), false);
  }
  assert.equal(snap.includes('type="submit"'), false);
  assert.equal(snap.includes('onApplySpacing'), false);
  assert.equal(snap.includes('onApplyPolarDistance'), false);
  assert.equal(dialog.includes('applySnapSpacing'), false);
  assert.equal(dialog.includes('applyPolarDistance'), false);
  const okStart = dialog.indexOf('async function confirmOk()');
  const okEnd = dialog.indexOf('function onTabKeyDown', okStart);
  assert.ok(okStart >= 0 && okEnd > okStart, 'confirmOk is present');
  const ok = dialog.slice(okStart, okEnd);
  assert.ok(ok.includes('SETVAR SNAPUNIT ${spacingText.trim()}'));
  assert.ok(ok.includes('polarDistanceCommand(distance)'));
  assert.ok(ok.includes('onClose();'));
  // The page does not explain the implementation; the hint and boundary block
  // are gone and disabled controls carry a short neutral reason.
  assert.equal(snap.includes('DraftingSettingsBoundary'), false);
  assert.equal(snap.includes('unmodelled'), false);
  assert.equal(snap.includes('pending_tag'), false);
  assert.equal(dialog.includes('drafting_settings.hint'), false);
  assert.ok(snap.includes("t('drafting_settings.unavailable')"));
  assert.equal(/AutoCAD|2024/.test(snap), false, 'no reference product name in the page');
  assert.equal(
    /not modelled|in this build|this build|未建模|本构建|本宿主/i.test(snap),
    false,
    'no developer tone in the page',
  );
});

test('Snap and Grid keeps the real fields and mirrors the single SNAPUNIT value', async () => {
  const snap = await readModule('components/drafting-settings-snap-grid-tab.tsx');
  const dialog = await readModule('components/DraftingSettingsDialog.tsx');
  // Top switches stay live from the host echo.
  assert.ok(snap.includes('checked={snapOn}'));
  assert.ok(snap.includes('checked={gridOn}'));
  assert.ok(snap.includes('onChange={event => { onToggleSnap(event.target.checked); }}'));
  assert.ok(snap.includes('onChange={event => { onToggleGrid(event.target.checked); }}'));
  // One real SNAPUNIT value: X is the editable field, Y mirrors it read-only.
  assert.ok(snap.includes('id="drafting-settings-snap-x-spacing"'));
  assert.ok(snap.includes('id="drafting-settings-snap-y-spacing"'));
  assert.ok(snap.includes('onChange={event => onSpacingChange(event.target.value)}'));
  assert.equal((snap.match(/onChange=\{event => onSpacingChange\(/g) ?? []).length, 1,
    'only the X field writes the single SNAPUNIT value');
  assert.ok(snap.includes('value={spacingText}'));
  const yStart = snap.indexOf('id="drafting-settings-snap-y-spacing"');
  const yBlock = snap.slice(yStart, snap.indexOf('/>', yStart));
  assert.ok(yStart > 0 && yBlock.includes('value={spacingText}'));
  assert.ok(yBlock.includes('readOnly'));
  assert.ok(yBlock.includes('disabled'));
  assert.equal(yBlock.includes('onChange='), false, 'the Y mirror cannot write an independent value');
  assert.ok(snap.includes("t('drafting_settings.snap_grid.snap_xy_same')"));
  // Snap type stays real: Grid snap / PolarSnap write SNAPTYPE.
  assert.ok(snap.includes('checked={snapType === 0}'));
  assert.ok(snap.includes('checked={snapType === 1}'));
  assert.ok(snap.includes('onChange={() => { onSelectSnapType(0); }}'));
  assert.ok(snap.includes('onChange={() => { onSelectSnapType(1); }}'));
  assert.ok(snap.includes('id="drafting-settings-snap-style-rectangular"'));
  assert.ok(snap.includes('id="drafting-settings-snap-style-isometric"'));
  // Polar distance is a real POLARDIST draft disabled by Grid snap.
  assert.ok(snap.includes('id="drafting-settings-polar-distance"'));
  assert.ok(snap.includes('value={polarDistanceText}'));
  assert.ok(snap.includes('disabled={polarDistanceDisabled || polarDistanceGridSnapLocked}'));
  assert.ok(snap.includes('onChange={event => onPolarDistanceChange(event.target.value)}'));
  assert.ok(snap.includes('polarDistanceGridSnapLocked'));
  // The dialog derives the lock from the reported snap type only when known.
  assert.ok(dialog.includes('polarDistanceLockedByGridSnap(polarKnown, polar.snapType)'));
  assert.ok(dialog.includes('const polarDistanceUnavailable = busy || !hasDocument || !polarKnown;'));
  assert.ok(dialog.includes('polarDistanceDisabled={polarDistanceUnavailable}'));
  // Existing commands and read-back remain the only write path.
  assert.ok(dialog.includes("'SETVAR SNAP ON'"));
  assert.ok(dialog.includes("'SETVAR GRID ON'"));
  assert.ok(dialog.includes('`SETVAR SNAPUNIT ${spacingText.trim()}`'));
  assert.ok(dialog.includes('polarDistanceCommand(distance)'));
  assert.ok(dialog.includes('snapTypeCommand(next)'));
});

test('disabled Snap and Grid controls point at a short neutral reason', async () => {
  const fields = await readModule('components/drafting-settings-fields.ts');
  const placeholders = await readModule('components/drafting-settings-placeholders.tsx');
  const snap = await readModule('components/drafting-settings-snap-grid-tab.tsx');
  assert.ok(fields.includes('readonly reasonKey?: string;'));
  assert.ok(placeholders.includes("field.reasonKey ?? 'drafting_settings.unavailable'"));
  assert.ok(placeholders.includes('title={reason}'));
  assert.ok(placeholders.includes('export function PendingGroupBox'));
  const boxStart = placeholders.indexOf('export function PendingGroupBox');
  const boxEnd = placeholders.indexOf('/** Render a complete placeholder layout', boxStart);
  const box = placeholders.slice(boxStart, boxEnd > boxStart ? boxEnd : placeholders.length);
  assert.equal(box.includes('pending_tag'), false);
  assert.equal(box.includes('unmodelled'), false);
  assert.ok(snap.includes("t('drafting_settings.unavailable')"));
  for (const key of ['drafting_settings.unavailable', 'drafting_settings.snap_grid.snap_xy_same',
    'drafting_settings.snap_grid.polar_distance_grid_snap']) {
    assert.equal(typeof en[key], 'string', `en missing ${key}`);
    assert.equal(typeof zh[key], 'string', `zh missing ${key}`);
    assert.ok(en[key].length <= 48, `${key} reason stays short`);
    assert.ok(zh[key].length <= 24, `${key} reason stays short`);
  }
  assert.equal(en['drafting_settings.unavailable'], 'Currently unavailable');
  assert.equal(zh['drafting_settings.unavailable'], '当前不可用');
  assert.equal(en['drafting_settings.help_unavailable'], 'Help is unavailable.');
  assert.equal(zh['drafting_settings.help_unavailable'], '帮助不可用。');
  assert.equal(/autocad|2024|host|build|model|未建模|本构建|本宿主/i.test(en['drafting_settings.unavailable']), false);
  assert.equal(/host|build|model|未建模|本构建|本宿主/i.test(zh['drafting_settings.unavailable']), false);
  assert.equal(/autocad|2024|host|build|model|未建模|本构建|本宿主/i.test(en['drafting_settings.help_unavailable']), false);
  assert.equal(/host|build|model|未建模|本构建|本宿主/i.test(zh['drafting_settings.help_unavailable']), false);
});

test('the catalog carries the pages and every dialog key in both languages', async () => {
  assert.equal(en['drafting_settings.title'], 'Drafting Settings');
  assert.equal(zh['drafting_settings.title'], '草图设置');
  const tabIds = [
    'snap_grid', 'polar_tracking', 'object_snap', 'object_snap_3d',
    'dynamic_input', 'quick_properties', 'selection_cycling',
  ];
  assert.deepEqual(
    tabIds.map(key => en[`drafting_settings.tab.${key}`]),
    ['Snap and Grid', 'Polar Tracking', 'Object Snap', '3D Object Snap',
      'Dynamic Input', 'Quick Properties', 'Selection Cycling'],
  );
  assert.deepEqual(
    tabIds.map(key => zh[`drafting_settings.tab.${key}`]),
    ['捕捉和栅格', '极轴追踪', '对象捕捉', '三维对象捕捉',
      '动态输入', '快捷特性', '选择循环'],
  );
  // Official group labels and captions on the remaining pages.
  assert.equal(en['drafting_settings.osnap.modes_title'], 'Object Snap modes');
  assert.equal(en['drafting_settings.osnap3d.point_cloud'], 'Point Cloud');
  assert.equal(en['drafting_settings.polar.angle_settings'], 'Polar Angle Settings');
  assert.equal(en['drafting_settings.polar.tracking_settings'], 'Object Snap Tracking Settings');
  assert.equal(en['drafting_settings.polar.angle_measurement'], 'Polar Angle measurement');
  assert.equal(en['drafting_settings.dynamic_pointer'], 'Enable Pointer Input');
  assert.equal(en['drafting_settings.dynamic_dimension'], 'Enable Dimension Input where possible');
  assert.equal(en['drafting_settings.qp.palette_display'], 'Palette Display');
  assert.equal(en['drafting_settings.qp.palette_location'], 'Palette Location');
  assert.equal(en['drafting_settings.qp.palette_behavior'], 'Palette behavior');
  assert.equal(en['drafting_settings.sc.group'], 'Selection Cycling');
  assert.equal(zh['drafting_settings.osnap.modes_title'], '对象捕捉模式');
  assert.equal(zh['drafting_settings.qp.palette_display'], '面板显示');
  assert.equal(zh['drafting_settings.sc.group'], '选择循环');
  const component = await readDraftingSettingsSource();
  const referenced = [...new Set(
    [...component.matchAll(/drafting_settings\.[A-Za-z0-9_.]+/g)].map(match => match[0]),
  )];
  assert.ok(referenced.length >= 100, `expected the page copy keys, got ${referenced.length}`);
  for (const key of referenced) {
    assert.equal(typeof en[key], 'string', `en missing ${key}`);
    assert.equal(typeof zh[key], 'string', `zh missing ${key}`);
    assert.ok(en[key].trim().length > 0, `en empty ${key}`);
    assert.ok(zh[key].trim().length > 0, `zh empty ${key}`);
    const placeholders = text => [...text.matchAll(/\{([A-Za-z_][A-Za-z0-9_]*)\}/g)]
      .map(match => match[1]).sort();
    assert.deepEqual(placeholders(en[key]), placeholders(zh[key]), `placeholder sets differ in ${key}`);
  }
  // Every Drafting Settings string stays neutral: no reference product name,
  // no developer tone and no implementation vocabulary.
  for (const key of Object.keys(en).filter(name => name.startsWith('drafting_settings.'))) {
    assert.equal(
      /autocad|2024|not model|in this build|this build|this host|host reports|host does not|未建模|本构建|本宿主|参考占位|参考实现|官方|开发|disabled placeholder|reference default/i
        .test(en[key])
        || /autocad|2024|not model|in this build|this build|this host|host reports|host does not|未建模|本构建|本宿主|参考占位|参考实现|官方|开发|disabled placeholder|reference default/i
          .test(zh[key]),
      false,
      `developer or reference wording in ${key}`,
    );
  }
  for (const key of ['drafting_settings.error.command_failed', 'drafting_settings.error.settings_refused']) {
    assert.ok(en[key].includes('{reason}'), `en ${key} keeps the placeholder`);
    assert.ok(zh[key].includes('{reason}'), `zh ${key} keeps the placeholder`);
  }
  assert.match(en['draw.kind.dsettings.hint'], /Drafting Settings dialog/);
  assert.doesNotMatch(en['draw.kind.dsettings.hint'], /Options dialog/);
});

test('the seven page tabs stay on one row so the underline is continuous', async () => {
  const css = await readModule('components/drafting-settings.css');
  const stripStart = css.indexOf('.drafting-settings__tabs {');
  const tabStart = css.indexOf('.drafting-settings__tab {');
  assert.ok(stripStart >= 0 && tabStart > stripStart, 'both rules exist in order');
  const strip = css.slice(stripStart, tabStart);
  // A wrapped strip leaves the first row sitting above the border and breaks
  // the page underline, so the strip is explicitly a one-row scroller.
  assert.ok(strip.includes('flex-wrap: nowrap'), 'the tab strip never wraps');
  assert.equal(/flex-wrap:\s*wrap;/.test(strip), false, 'no wrapping rule remains');
  assert.ok(strip.includes('overflow-x: auto'), 'narrow widths scroll instead of stacking pages');
  const tab = css.slice(tabStart, css.indexOf('.drafting-settings__tab:hover'));
  assert.ok(tab.includes('white-space: nowrap'), 'a page label never breaks inside its tab');
  assert.ok(tab.includes('flex: 0 0 auto'), 'a tab keeps its intrinsic width');
});

test('the dialog width follows the active page and stays responsive', async () => {
  const css = await readModule('components/drafting-settings.css');
  const dialog = await readModule('components/DraftingSettingsDialog.tsx');
  assert.ok(dialog.includes('data-tab={activeTab}'));
  assert.ok(css.includes('width: min(476px, calc(100vw - 32px));'));
  assert.ok(css.includes('.drafting-settings[data-tab="objectSnap"]'));
  assert.ok(css.includes('width: min(589px, calc(100vw - 32px));'));
  assert.ok(css.includes('.drafting-settings[data-tab="dynamicInput"]'));
  assert.ok(css.includes('width: min(678px, calc(100vw - 32px));'));
  // The panel keeps a minimum height near the reference dialog, the body
  // scrolls on short viewports and the two-column pages stack on narrow ones.
  assert.ok(css.includes('min-height: 330px;'));
  assert.ok(css.includes('max-height: calc(100dvh - 32px);'));
  assert.ok(css.includes('overflow-y: auto;'));
  assert.ok(css.includes('@media (max-width: 640px)'));
  assert.ok(css.includes('.drafting-settings__two-columns { flex-wrap: wrap; }'));
  assert.ok(css.includes('.drafting-settings__snap-grid { grid-template-columns: minmax(0, 1fr); }'));
});
