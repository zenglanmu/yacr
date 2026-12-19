// Polar tracking (F10) contract: the six session tokens, the AUTOSNAP/POLARMODE
// bitcodes, the SETVAR lines the chrome writes, the live tracking readout and the
// status-bar/accelerator wiring. Nothing here mirrors a value: every assertion is
// about a pure projection of `cad_status` or about the one command it dispatches.
import test from 'node:test';
import assert from 'node:assert/strict';
import {
  AUTOSNAP_POLAR_TRACKING,
  DEFAULT_AUTOSNAP,
  DEFAULT_POLAR_INCREMENT,
  MAX_POLAR_ADDITIONAL_ANGLES,
  POLAR_ANGLE_PRESETS,
  POLARMODE_ADDITIONAL_ANGLES,
  POLARMODE_RELATIVE_TO_LAST_SEGMENT,
  SNAP_TYPE_GRID,
  SNAP_TYPE_POLAR,
  formatPolarAngle,
  parsePolarAngle,
  parsePolarDistance,
  polarAdditionalCommand,
  polarAdditionalText,
  polarDistanceCommand,
  polarIncrementCommand,
  polarIncrementOptions,
  polarModeCommand,
  polarTrackingCommand,
  polarTrackingView,
  snapTypeCommand,
  statusPolarAdditionalOn,
  statusPolarRelative,
  statusPolarSettings,
  statusPolarTrackingOn,
} from '../src/cad/polar-tracking.ts';
import { dispatchPolarTracking, polarToggle } from '../src/cad/cad.ts';
import {
  DEFAULT_STATUS_BAR_ITEMS,
  STATUS_BAR_ITEM_IDS,
  STATUS_BAR_ITEM_KEYS,
  STATUS_BAR_MENU_IDS,
  statusBarCustomizeMenu,
} from '../src/chrome/statusbar-items.ts';
import { parseCadStatus } from '../src/cad/cad-status-parse.ts';
import { readCatalog, readModule } from './helpers.ts';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');

/** A minimal valid `cad_status` payload the parser accepts. */
function baseStatus(extra) {
  return {
    documentLabel: null,
    entityCount: null,
    loading: false,
    importProgress: null,
    error: null,
    canOpen: true,
    canNew: true,
    canSave: false,
    canPlot: false,
    canFit: false,
    gridEnabled: true,
    snapGridEnabled: false,
    snapSpacing: 10,
    orthoEnabled: false,
    iblEnabled: false,
    backend: null,
    adapter: null,
    camera: null,
    importCount: 0,
    frameCount: 0,
    cursorWorld: null,
    selection: { count: 0, empty: true, rows: [], mixedKeys: [] },
    ...extra,
  };
}

test('the polar defaults are the documented session initial values', () => {
  assert.equal(DEFAULT_AUTOSNAP, 63);
  assert.equal(AUTOSNAP_POLAR_TRACKING, 8);
  assert.equal(DEFAULT_POLAR_INCREMENT, 90);
  assert.equal(SNAP_TYPE_GRID, 0);
  assert.equal(SNAP_TYPE_POLAR, 1);
  assert.deepEqual([...POLAR_ANGLE_PRESETS], [5, 10, 15, 18, 22.5, 30, 45, 90]);
  assert.equal(MAX_POLAR_ADDITIONAL_ANGLES, 10);
  // An older payload without the block reads the same documented defaults.
  const resolved = statusPolarSettings({});
  assert.equal(resolved.autosnap, 63);
  assert.equal(resolved.incrementDegrees, 90);
  assert.deepEqual([...resolved.additionalAngles], []);
  assert.equal(resolved.mode, 0);
  assert.equal(resolved.distance, 0);
  assert.equal(resolved.snapType, 0);
});

test('the polar switch reads the AUTOSNAP bit and never fabricates a chip', () => {
  const withBlock = autosnap => ({ polar: { ...statusPolarSettings({}), autosnap } });
  assert.deepEqual(polarToggle(withBlock(63), true), { on: true, disabled: false });
  assert.deepEqual(polarToggle(withBlock(55), true), { on: false, disabled: false });
  assert.deepEqual(polarToggle(withBlock(11), true), { on: true, disabled: false });
  // Admission is the shell's, not a local guess.
  assert.deepEqual(polarToggle(withBlock(63), false), { on: true, disabled: true });
  // No block (older host), no status or a non-integer mask renders no chip.
  for (const status of [null, undefined, {}, { polar: null }, { polar: { autosnap: '63' } }, { polar: { autosnap: 63.5 } }]) {
    assert.equal(polarToggle(status, true), null);
  }
  assert.equal(statusPolarTrackingOn({}), true);
  assert.equal(statusPolarTrackingOn(withBlock(55)), false);
});

test('the F10 command writes the whole AUTOSNAP mask so no other bit is lost', () => {
  const settings = { polar: { ...statusPolarSettings({}), autosnap: 63 } };
  assert.equal(polarTrackingCommand(settings, false), 'SETVAR AUTOSNAP 55');
  assert.equal(polarTrackingCommand(settings, true), 'SETVAR AUTOSNAP 63');
  // A mask without bit 8 turns it on; the marker/tooltip/tracking bits survive.
  const off = { polar: { ...statusPolarSettings({}), autosnap: 23 } };
  assert.equal(polarTrackingCommand(off, true), 'SETVAR AUTOSNAP 31');
  // An unknown status falls back to the documented default mask.
  assert.equal(polarTrackingCommand(null, true), 'SETVAR AUTOSNAP 63');
  assert.equal(polarTrackingCommand(null, false), 'SETVAR AUTOSNAP 55');
});

test('the F10 dispatch flips the reported state', () => {
  const calls = [];
  const run = command => calls.push(command);
  dispatchPolarTracking({ polar: { ...statusPolarSettings({}), autosnap: 63 } }, run);
  dispatchPolarTracking({ polar: { ...statusPolarSettings({}), autosnap: 55 } }, run);
  assert.deepEqual(calls, ['SETVAR AUTOSNAP 55', 'SETVAR AUTOSNAP 63']);
});

test('the token commands carry their value', () => {
  assert.equal(polarIncrementCommand(45), 'SETVAR POLARANG 45');
  assert.equal(polarAdditionalCommand([45, 135]), 'SETVAR POLARADDANG 45;135');
  assert.equal(polarAdditionalCommand([]), 'SETVAR POLARADDANG ""');
  assert.equal(polarDistanceCommand(2.5), 'SETVAR POLARDIST 2.5');
  assert.equal(snapTypeCommand(1), 'SETVAR SNAPTYPE 1');
  // POLARMODE bits: 4 = additional angles, 1 = relative measurement.
  assert.equal(polarModeCommand(0, POLARMODE_ADDITIONAL_ANGLES, true), 'SETVAR POLARMODE 4');
  assert.equal(polarModeCommand(4, POLARMODE_ADDITIONAL_ANGLES, false), 'SETVAR POLARMODE 0');
  assert.equal(polarModeCommand(4, POLARMODE_RELATIVE_TO_LAST_SEGMENT, true), 'SETVAR POLARMODE 5');
  assert.equal(statusPolarAdditionalOn({ polar: { ...statusPolarSettings({}), mode: 4 } }), true);
  assert.equal(statusPolarAdditionalOn({ polar: { ...statusPolarSettings({}), mode: 0 } }), false);
  assert.equal(statusPolarRelative({ polar: { ...statusPolarSettings({}), mode: 1 } }), true);
  assert.equal(statusPolarRelative({}), false);
});

test('the increment options keep a stored value outside the presets', () => {
  assert.deepEqual([...polarIncrementOptions(90)], [...POLAR_ANGLE_PRESETS]);
  // 12.5 is a legal POLARANG value and must show as itself, not as a neighbour.
  assert.deepEqual([...polarIncrementOptions(12.5)], [5, 10, 12.5, 15, 18, 22.5, 30, 45, 90]);
  assert.deepEqual([...polarIncrementOptions(0.5)], [0.5, 5, 10, 15, 18, 22.5, 30, 45, 90]);
});

test('the angle grammars refuse what the host refuses', () => {
  assert.equal(parsePolarAngle('45'), 45);
  assert.equal(parsePolarAngle(' 22.5 '), 22.5);
  assert.equal(parsePolarAngle('0'), 0);
  assert.equal(parsePolarAngle('359.9'), 359.9);
  for (const text of ['', '360', '-1', '45.', '.5', '4e1', 'abc', '45 45']) {
    assert.equal(parsePolarAngle(text), null, text);
  }
  assert.equal(parsePolarDistance('0'), 0);
  assert.equal(parsePolarDistance('2.5'), 2.5);
  for (const text of ['', '-1', '2.', '.5', '1e3', 'x']) {
    assert.equal(parsePolarDistance(text), null, text);
  }
});

test('the additional-angle list is shown with its canonical separators', () => {
  assert.equal(polarAdditionalText([45, 135]), '45; 135');
  assert.equal(polarAdditionalText([]), '');
});

test('the live tracking readout prints the distance and the angle', () => {
  assert.equal(polarTrackingView({}), null);
  assert.equal(polarTrackingView({ polarTracking: null }), null);
  assert.equal(polarTrackingView({ polarTracking: { angleDegrees: '45', distance: 1 } }), null);
  const view = polarTrackingView({ polarTracking: { angleDegrees: 45, distance: 10 } });
  assert.equal(view.angleDegrees, 45);
  assert.equal(view.distance, 10);
  assert.equal(view.text, '10.0000 < 45°');
  const fractional = polarTrackingView({ polarTracking: { angleDegrees: 22.5, distance: 2.35 } });
  assert.equal(fractional.text, '2.3500 < 22.5°');
  assert.equal(formatPolarAngle(0), '0');
  assert.equal(formatPolarAngle(90), '90');
});

test('the strict status parser accepts a real polar block and rejects a malformed one', () => {
  const block = {
    autosnap: 63,
    incrementDegrees: 90,
    additionalAngles: [45, 135],
    mode: 4,
    distance: 0,
    snapType: 1,
  };
  const parsed = parseCadStatus(baseStatus({ polar: block }));
  assert.equal(parsed.polar.autosnap, 63);
  assert.deepEqual([...parsed.polar.additionalAngles], [45, 135]);
  // A hint is optional and validated when present.
  const withHint = parseCadStatus(baseStatus({
    polar: block,
    polarTracking: { angleDegrees: 45, distance: 10 },
  }));
  assert.equal(withHint.polarTracking.angleDegrees, 45);

  const invalid = [
    { ...block, autosnap: 64 },
    { ...block, autosnap: 1.5 },
    { ...block, incrementDegrees: 0 },
    { ...block, incrementDegrees: 360 },
    { ...block, incrementDegrees: Number.NaN },
    { ...block, additionalAngles: [360] },
    { ...block, additionalAngles: [-1] },
    { ...block, additionalAngles: new Array(11).fill(10) },
    { ...block, mode: 16 },
    { ...block, distance: -1 },
    { ...block, snapType: 2 },
  ];
  for (const polar of invalid) {
    assert.throws(() => parseCadStatus(baseStatus({ polar })), /CAD_STATUS_INVALID/, JSON.stringify(polar));
  }
  for (const polarTracking of [
    { angleDegrees: -1, distance: 1 },
    { angleDegrees: 360, distance: 1 },
    { angleDegrees: 45, distance: -1 },
    { angleDegrees: 45 },
    { angleDegrees: 45, distance: '1' },
  ]) {
    assert.throws(
      () => parseCadStatus(baseStatus({ polar: block, polarTracking })),
      /CAD_STATUS_INVALID/,
      JSON.stringify(polarTracking),
    );
  }
});

test('the status bar carries a polar item with catalog copy', () => {
  assert.ok(STATUS_BAR_ITEM_IDS.includes('polar'));
  assert.ok(DEFAULT_STATUS_BAR_ITEMS.polar);
  assert.equal(STATUS_BAR_ITEM_KEYS.polar, 'status.toggle.polar');
  assert.equal(STATUS_BAR_MENU_IDS.polar, 'statusbar.polar');
  // The customization menu lists it inside the drafting group, after ORTHO.
  const menu = statusBarCustomizeMenu(DEFAULT_STATUS_BAR_ITEMS);
  const drafting = menu.sections.find(section => section.id === 'statusbar.drafting');
  assert.ok(drafting);
  assert.deepEqual(
    drafting.items.map(item => item.id),
    ['statusbar.grid', 'statusbar.ortho', 'statusbar.polar', 'statusbar.snap', 'statusbar.osnap', 'statusbar.hover_preview'],
  );
  for (const key of ['status.toggle.polar', 'statusbar.polar', 'overlay.polar_tracking']) {
    assert.ok(zh[key] && zh[key].trim().length > 0, `zh-CN ${key}`);
    assert.ok(en[key] && en[key].trim().length > 0, `en ${key}`);
  }
  assert.match(zh['status.toggle.polar'], /极轴/);
  assert.match(en['status.toggle.polar'], /polar/i);
});

test('the status bar renders the POLAR chip from the host flag only', async () => {
  const source = await readModule('components/StatusBar.tsx');
  assert.ok(source.includes("polarToggle(shell.status, shell.canCommand('SETVAR AUTOSNAP 0'))"));
  assert.ok(source.includes('on={polar.on}'));
  assert.ok(source.includes('disabled={polar.disabled}'));
  assert.ok(source.includes('dispatchPolarTracking(shell.status, shell.runCommand)'));
  assert.ok(source.includes("label={t('status.toggle.polar')}"));
  assert.ok(source.includes('(F10)'));
  assert.ok(!source.includes('setPolarTracking'));
});

test('F10 is the one drafting accelerator whose command depends on the status', async () => {
  const shortcuts = await readModule('shell/use-shell-shortcuts.ts');
  assert.ok(shortcuts.includes("event.key === 'F10'"));
  assert.ok(shortcuts.includes('polarCommand()'));
  const app = await readModule('App.tsx');
  assert.ok(app.includes('polarCommand: () =>'));
  assert.ok(app.includes('polarTrackingCommand(status, !statusPolarTrackingOn(status))'));
});

test('the near-cursor overlay prints the live tracking readout', async () => {
  const source = await readModule('components/DynamicInput.tsx');
  assert.ok(source.includes('polarTrackingView(shell.status)'));
  assert.ok(source.includes('dynamic-input__polar'));
  assert.ok(source.includes("t('overlay.polar_tracking')"));
});

test('the Polar page wires real controls and keeps only object snap tracking pending', async () => {
  const source = await readModule('components/drafting-settings-polar-tracking-tab.tsx');
  assert.ok(source.includes('id="drafting-settings-polar-on"'));
  assert.ok(source.includes('id="drafting-settings-polar-increment"'));
  assert.ok(source.includes('id="drafting-settings-polar-additional"'));
  assert.ok(source.includes('id="drafting-settings-polar-angle-list"'));
  assert.ok(source.includes('id="drafting-settings-polar-absolute"'));
  assert.ok(source.includes('id="drafting-settings-polar-relative"'));
  // The OTRACK settings stay pending placeholders.
  assert.ok(source.includes('OBJECT_SNAP_TRACKING_SETTINGS_PENDING'));
  const dialog = await readModule('components/DraftingSettingsDialog.tsx');
  assert.ok(dialog.includes("shell.canCommand('SETVAR AUTOSNAP 0')"));
  assert.ok(dialog.includes("shell.canCommand('SETVAR POLARANG 90')"));
  assert.ok(dialog.includes("shell.canCommand('SETVAR POLARMODE 0')"));
  assert.ok(dialog.includes("shell.canCommand('SETVAR POLARDIST 0')"));
  assert.ok(dialog.includes("shell.canCommand('SETVAR SNAPTYPE 0')"));
  assert.ok(dialog.includes('polarTrackingCommand(status, next)'));
  assert.ok(dialog.includes('polarAdditionalCommand(angles)'));
  assert.ok(dialog.includes('polarModeCommand(polar.mode, 4, next)'));
  assert.ok(dialog.includes('polarModeCommand(polar.mode, 1, relative)'));
});
