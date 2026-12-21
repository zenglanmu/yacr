// OSMODE bitcode + Drafting Settings Object Snap page contracts: tolerant status
// reader, strict parse validation, bit arithmetic, and the 14 official rows.
import test from 'node:test';
import assert from 'node:assert/strict';
import {
  OSNAP_MODE_BITS,
  OSNAP_MODE_MAX,
  OSNAP_MODE_MODELLED_BITS,
  osnapModeAllows,
  osnapModeWithBit,
  osnapModeWithModelledBits,
  statusOsnapMode,
} from '../src/cad/cad-status-shape.ts';
import { parseCadStatus } from '../src/cad/cad-status.ts';
import { readCatalog, readModule } from './helpers.ts';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');

// The minimal status the parser accepts (same shape as cad.test.ts `empty`).
const empty = {
  documentLabel: null, entityCount: null, loading: false, importProgress: null,
  error: null, canOpen: true, canNew: true, gridEnabled: true,
  snapGridEnabled: false, snapSpacing: 10, orthoEnabled: false, iblEnabled: false,
  canSave: false, canPlot: false, canFit: false, backend: null, adapter: null,
  camera: null, importCount: 0, frameCount: 0, cursorWorld: null,
  selection: { count: 0, empty: true, rows: [], mixedKeys: [] },
};

test('statusOsnapMode tolerates an older host and rejects malformed values', () => {
  for (const status of [null, undefined, {}, { osnapMode: undefined }, { osnapMode: null },
    { osnapMode: '4133' }, { osnapMode: 1.5 }, { osnapMode: -1 }, { osnapMode: 32768 },
    { osnapMode: Number.NaN }, { osnapMode: Number.POSITIVE_INFINITY }]) {
    assert.equal(statusOsnapMode(status), null);
  }
  assert.equal(statusOsnapMode({ osnapMode: 0 }), 0);
  assert.equal(statusOsnapMode({ osnapMode: 4133 }), 4133);
  assert.equal(statusOsnapMode({ osnapMode: OSNAP_MODE_MAX }), 32767);
});

test('parseCadStatus validates cad_status.osnapMode strictly and optionally', () => {
  // Absent (older host) still parses unchanged.
  assert.equal(parseCadStatus(empty), empty);
  for (const osnapMode of [0, 4133, 32767]) {
    const value = { ...empty, osnapMode };
    assert.equal(parseCadStatus(value), value);
    assert.equal(parseCadStatus(value).osnapMode, osnapMode);
  }
  for (const osnapMode of [-1, 32768, 1.5, '4133', null, Number.NaN,
    Number.POSITIVE_INFINITY, Number.NEGATIVE_INFINITY]) {
    assert.throws(() => parseCadStatus({ ...empty, osnapMode }), /CAD_STATUS_INVALID/,
      `osnapMode ${String(osnapMode)}`);
  }
});

test('the OSMODE bit helpers filter the six modelled modes and preserve other bits', () => {
  assert.deepEqual(OSNAP_MODE_BITS, {
    endpoint: 1, midpoint: 2, center: 4, quadrant: 16, intersection: 32, perpendicular: 128,
  });
  assert.equal(OSNAP_MODE_MODELLED_BITS, 183);
  // Official initial value 4133 = 1 + 4 + 32 + 4096 (extension unmodelled).
  const initial = 4133;
  assert.equal(osnapModeAllows(initial, OSNAP_MODE_BITS.endpoint), true);
  assert.equal(osnapModeAllows(initial, OSNAP_MODE_BITS.center), true);
  assert.equal(osnapModeAllows(initial, OSNAP_MODE_BITS.intersection), true);
  assert.equal(osnapModeAllows(initial, OSNAP_MODE_BITS.midpoint), false);
  assert.equal(osnapModeAllows(initial, OSNAP_MODE_BITS.quadrant), false);
  assert.equal(osnapModeAllows(initial, OSNAP_MODE_BITS.perpendicular), false);
  // Turning midpoint on adds bit 2 and leaves the unmodelled 4096 bit alone.
  assert.equal(osnapModeWithBit(initial, OSNAP_MODE_BITS.midpoint, true), 4135);
  assert.equal(osnapModeWithBit(4135, OSNAP_MODE_BITS.midpoint, false), 4133);
  // Clearing endpoint leaves the other bits untouched.
  assert.equal(osnapModeWithBit(initial, OSNAP_MODE_BITS.endpoint, false), 4132);
  // Select All / Clear All change the six modelled bits only.
  assert.equal(osnapModeWithModelledBits(initial, true), 4279);
  assert.equal(osnapModeWithModelledBits(initial, true) & 4096, 4096);
  assert.equal(osnapModeWithModelledBits(initial, false), 4096);
  assert.equal(osnapModeWithModelledBits(initial, false) & OSNAP_MODE_MODELLED_BITS, 0);
});

test('the Object Snap page renders the official 14 rows in order with 6 real and 8 disabled', async () => {
  const component = await readModule('components/DraftingSettingsDialog.tsx');
  const tab = await readModule('components/drafting-settings-object-snap-tab.tsx');
  const fields = await readModule('components/drafting-settings-fields.ts');
  const order = [
    'drafting_settings.osnap.endpoint',
    'drafting_settings.osnap.midpoint',
    'drafting_settings.osnap.center',
    'drafting_settings.osnap.geometric_center',
    'drafting_settings.osnap.node',
    'drafting_settings.osnap.quadrant',
    'drafting_settings.osnap.intersection',
    'drafting_settings.osnap.extension',
    'drafting_settings.osnap.insertion',
    'drafting_settings.osnap.perpendicular',
    'drafting_settings.osnap.tangent',
    'drafting_settings.osnap.nearest',
    'drafting_settings.osnap.apparent_intersection',
    'drafting_settings.osnap.parallel',
  ];
  const positions = order.map(key => fields.indexOf(`'${key}'`));
  assert.equal(positions.every(index => index >= 0), true, 'every official label is referenced');
  assert.deepEqual(positions, [...positions].sort((a, b) => a - b),
    'the 14 official rows keep the official left-column then right-column order');
  // Exactly six rows are modelled; the other eight are disabled with a short
  // neutral reason.
  assert.equal((fields.match(/modelled: true/g) ?? []).length, 6);
  assert.equal((fields.match(/modelled: false/g) ?? []).length, 8);
  assert.ok(tab.includes('const disabled = !item.modelled || osnapModeDisabled;'));
  assert.ok(tab.includes('disabled={disabled}'));
  assert.ok(tab.includes("data-pending={item.modelled ? undefined : 'true'}"));
  assert.ok(tab.includes("const reason = item.modelled ? undefined : unavailable;"));
  assert.ok(tab.includes('title={reason}'));
  assert.ok(tab.includes("t('drafting_settings.unavailable')"));
  assert.ok(tab.includes('drafting-settings__osnap-modes'));
  assert.ok(tab.includes('drafting-settings__info'));
  assert.equal(tab.includes('drafting-settings__mode-pending'), false);
  assert.equal(tab.includes('not_modelled'), false);
  // Real writes: mode bits via SETVAR OSMODE, Select All / Clear All via the
  // modelled-bit helper; no local state mirror.
  assert.ok(component.includes('SETVAR OSMODE ${osnapModeWithBit(osnapMode, bit, next)}'));
  assert.ok(component.includes('SETVAR OSMODE ${osnapModeWithModelledBits(osnapMode, next)}'));
  assert.ok(component.includes("shell.canCommand('SETVAR OSMODE 0')"));
  assert.ok(component.includes("statusOsnapMode(status)"));
  assert.ok(tab.includes("t('drafting_settings.osnap.select_all')"));
  assert.ok(tab.includes("t('drafting_settings.osnap.clear_all')"));
  // F11 tracking is a disabled placeholder, never a live switch and never an
  // AUTOSNAP write from this page. (`AUTOSNAP` bit 8 is the polar tracking
  // switch, which lives on the Polar page; bit 16 is stored but no tracking
  // point is acquired, so the row stays disabled.)
  assert.ok(tab.includes('<PendingField field={OBJECT_SNAP_TRACKING_PLACEHOLDER} />'));
  assert.ok(tab.includes('OBJECT_SNAP_TRACKING_PLACEHOLDER'));
  assert.ok(fields.includes("id: 'drafting-settings-f11-object-snap-tracking'"));
  assert.ok(fields.includes("labelKey: 'drafting_settings.osnap.tracking_on'"));
  assert.equal(tab.includes('SETVAR AUTOSNAP'), false);
  assert.equal(component.includes('drafting-settings-osnap-tracking'), false);
  // Existing F3 master switch stays on the OSNAP toggle.
  assert.ok(component.includes('if (osnapDisabled || next === osnapOn) return;'));
  assert.ok(component.includes("await runCommand('OSNAP')"));
  // No hardcoded CJK.
  for (const source of [component, tab, fields]) {
    assert.equal(/[\u3400-\u4dbf\u4e00-\u9fff\u3000-\u303f\uff00-\uffef]/.test(source), false);
  }
});

test('every new Object Snap key exists in both catalogs', async () => {
  const keys = [
    'drafting_settings.osnap.modes_title',
    'drafting_settings.osnap.select_all',
    'drafting_settings.osnap.clear_all',
    'drafting_settings.osnap.mode_unavailable',
    'drafting_settings.osnap.tracking_help',
    'drafting_settings.osnap.tracking_on',
    'drafting_settings.osnap_unavailable',
    'drafting_settings.unavailable',
    'drafting_settings.osnap.endpoint',
    'drafting_settings.osnap.midpoint',
    'drafting_settings.osnap.center',
    'drafting_settings.osnap.geometric_center',
    'drafting_settings.osnap.node',
    'drafting_settings.osnap.quadrant',
    'drafting_settings.osnap.intersection',
    'drafting_settings.osnap.extension',
    'drafting_settings.osnap.insertion',
    'drafting_settings.osnap.perpendicular',
    'drafting_settings.osnap.tangent',
    'drafting_settings.osnap.nearest',
    'drafting_settings.osnap.apparent_intersection',
    'drafting_settings.osnap.parallel',
  ];
  const component = [
    await readModule('components/DraftingSettingsDialog.tsx'),
    await readModule('components/drafting-settings-fields.ts'),
    await readModule('components/drafting-settings-object-snap-tab.tsx'),
  ].join('\n');
  for (const key of keys) {
    assert.equal(typeof en[key], 'string', `en missing ${key}`);
    assert.equal(typeof zh[key], 'string', `zh missing ${key}`);
    assert.ok(en[key].trim().length > 0, `en empty ${key}`);
    assert.ok(zh[key].trim().length > 0, `zh empty ${key}`);
    assert.ok(component.includes(key), `component does not reference ${key}`);
  }
  assert.equal(en['drafting_settings.unavailable'], 'Currently unavailable');
  assert.equal(en['drafting_settings.osnap.select_all'], 'Select All');
  assert.equal(en['drafting_settings.osnap.clear_all'], 'Clear All');
  assert.equal(en['drafting_settings.osnap.apparent_intersection'], 'Apparent intersection');
});
