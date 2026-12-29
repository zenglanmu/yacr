// Live BIM View Control Bar scale: pure model, component dispatch and the
// 2026 light-chrome style contract.
//
// The scale control reads the drawing's real `cad_status.scales` /
// `cad_status.activeScale` block and dispatches `CANNOSCALE <name>` through the
// ordinary shell funnel. These tests pin the honest states (set, fallback,
// unset, unavailable), the exact command lines, the component's use of the
// shared reader/dispatcher (never a local status write) and the measured strip
// style. The desktop UI tests do not load a CSS engine, so the style values are
// asserted as text, like the other BIM style suites.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readModule } from './helpers.ts';
import {
  SCALE_PENDING_KEY,
  scaleCommand,
  scaleOptions,
  scaleReadout,
  viewBarItems,
} from '../src/domains/bim/viewbar-model.ts';

const SCALES = [
  { name: '1:100', paperUnits: 1, drawingUnits: 100, factor: 0.01 },
  { name: '1:50', paperUnits: 1, drawingUnits: 50, factor: 0.02 },
  { name: '1 : 25', paperUnits: 1, drawingUnits: 25, factor: 0.04 },
] as const;
const ACTIVE = { name: '1:100', value: 0.01, named: true } as const;
const SCALE_READY = { scales: SCALES, activeScale: ACTIVE } as const;

test('the scale readout resolves the active name against the stored rows', () => {
  assert.deepEqual(scaleReadout(SCALE_READY), {
    state: 'set',
    name: '1:100',
    ratio: '1:100',
    named: true,
    pendingKey: null,
  });
  // Matching is case-insensitive like the host; the stored row gives the ratio.
  const lower = scaleReadout({
    scales: [{ name: '1:100', paperUnits: 2, drawingUnits: 200, factor: 0.01 }],
    activeScale: { name: '1:100', value: 0.01, named: true },
  });
  assert.deepEqual(lower, {
    state: 'set',
    name: '1:100',
    ratio: '2:200',
    named: true,
    pendingKey: null,
  });
  // The active name is shown verbatim (trimmed), not rewritten to the row name.
  const spaced = scaleReadout({
    scales: SCALES,
    activeScale: { name: '  1 : 25 ', value: 0.04, named: true },
  });
  assert.equal(spaced.name, '1 : 25');
  assert.equal(spaced.ratio, '1:25');
  assert.equal(spaced.state, 'set');
});

test('an active name with no stored row is a fallback, never an invented ratio', () => {
  const readout = scaleReadout({
    scales: SCALES,
    activeScale: { name: 'custom', value: 0.3, named: false },
  });
  assert.deepEqual(readout, {
    state: 'fallback',
    name: 'custom',
    ratio: null,
    named: false,
    pendingKey: null,
  });
  // An older host may report only the active block; the name is still shown.
  const activeOnly = scaleReadout({ activeScale: { name: '1:100', value: 0.01, named: true } });
  assert.equal(activeOnly.name, '1:100');
  assert.equal(activeOnly.ratio, null);
  assert.equal(activeOnly.state, 'fallback');
});

test('a missing active scale is unset when a list is reported', () => {
  assert.deepEqual(scaleReadout({ scales: SCALES }), {
    state: 'unset',
    name: null,
    ratio: null,
    named: false,
    pendingKey: null,
  });
  assert.deepEqual(scaleReadout({ scales: SCALES, activeScale: null }), {
    state: 'unset',
    name: null,
    ratio: null,
    named: false,
    pendingKey: null,
  });
  // An explicitly empty scale list is still real data: unset, not pending.
  assert.deepEqual(scaleReadout({ scales: [] }), {
    state: 'unset',
    name: null,
    ratio: null,
    named: false,
    pendingKey: null,
  });
  assert.deepEqual(scaleOptions({ scales: [] }), []);
});

test('without any scale data the readout is unavailable and names the pending sentence', () => {
  for (const status of [undefined, null, {}, { activeScale: null }]) {
    assert.deepEqual(scaleReadout(status), {
      state: 'unavailable',
      name: null,
      ratio: null,
      named: false,
      pendingKey: 'bim.viewbar.scale.pending',
    });
  }
  assert.equal(SCALE_PENDING_KEY, 'bim.viewbar.scale.pending');
  assert.deepEqual(scaleOptions(undefined), []);
});

test('the dropdown options are the drawing scale rows in host order', () => {
  const options = scaleOptions(SCALE_READY);
  assert.deepEqual(options.map(option => option.name), ['1:100', '1:50', '1 : 25']);
  assert.deepEqual(options.map(option => option.ratio), ['1:100', '1:50', '1:25']);
  assert.deepEqual(options.map(option => option.selected), [true, false, false]);
  assert.deepEqual(options.map(option => option.disabled), [false, false, false]);
  assert.deepEqual(options.map(option => option.command), [
    'CANNOSCALE 1:100',
    'CANNOSCALE 1:50',
    'CANNOSCALE "1 : 25"',
  ]);
  // Selected matches the active name case-insensitively.
  const selected = scaleOptions({
    scales: SCALES,
    activeScale: { name: '1:50', value: 0.02, named: true },
  });
  assert.deepEqual(selected.map(option => option.selected), [false, true, false]);
  // An unspellable row stays visible, disabled, with its real name.
  const quoted = scaleOptions({
    scales: [{ name: 'odd"name', paperUnits: 1, drawingUnits: 1, factor: 1 }],
    activeScale: { name: 'odd"name', value: 1, named: true },
  });
  assert.equal(quoted.length, 1);
  assert.equal(quoted[0].name, 'odd"name');
  assert.equal(quoted[0].command, null);
  assert.equal(quoted[0].disabled, true);
  assert.equal(quoted[0].selected, true);
});

test('scaleCommand spells the typed CANNOSCALE line or refuses unspellable names', () => {
  assert.equal(scaleCommand('1:100'), 'CANNOSCALE 1:100');
  assert.equal(scaleCommand(' 1:50 '), 'CANNOSCALE 1:50');
  assert.equal(scaleCommand('1 : 25'), 'CANNOSCALE "1 : 25"');
  assert.equal(scaleCommand(''), null);
  assert.equal(scaleCommand('   '), null);
  assert.equal(scaleCommand(null), null);
  assert.equal(scaleCommand('bad"name'), null);
  assert.equal(scaleCommand('bad\nname'), null);
  assert.equal(scaleCommand('bad\u0001name'), null);
});

test('viewBarItems keeps the scale row live only over real scale data', () => {
  const base = { visualStyle: 'SHADED', shadows: { phase: 'ready', enabled: true } } as const;
  const ready = viewBarItems({ ...base, scale: SCALE_READY });
  const scale = ready.find(item => item.id === 'scale');
  assert.ok(scale);
  assert.equal(scale.pendingKey, null);
  assert.equal(scale.command, 'CANNOSCALE 1:100');

  const unset = viewBarItems({ ...base, scale: { scales: SCALES } });
  assert.equal(unset.find(item => item.id === 'scale')?.command, null);
  assert.equal(unset.find(item => item.id === 'scale')?.pendingKey, null);

  for (const missing of [undefined, null, {}]) {
    const item = viewBarItems({ ...base, scale: missing }).find(entry => entry.id === 'scale');
    assert.ok(item);
    assert.equal(item.command, null);
    assert.equal(item.pendingKey, 'bim.viewbar.scale.pending');
  }

  // The other rows are unchanged by the scale data.
  assert.deepEqual(
    ready.map(item => [item.id, item.command, item.pendingKey]),
    [
      ['scale', 'CANNOSCALE 1:100', null],
      ['detail', null, 'bim.viewbar.detail.pending'],
      ['visualStyle', 'VSCURRENT WIREFRAME', null],
      ['shadows', 'SHADOWS OFF', null],
      ['crop', null, 'bim.viewbar.crop.panel'],
      ['hide', 'HIDEOBJECTS', null],
      ['isolate', 'ISOLATEOBJECTS', null],
      ['unhide', 'UNISOLATEOBJECTS', null],
    ],
  );
});

test('the component reads the host scale, dispatches CANNOSCALE and mirrors nothing locally', async () => {
  const component = await readModule('domains/bim/ViewControlBar.tsx');
  assert.match(component, /scaleReadout/);
  assert.match(component, /scaleOptions/);
  assert.match(component, /scaleCommand/);
  assert.match(component, /activeScale/);
  assert.match(component, /shell\.canCommand\('CANNOSCALE'\)/);
  assert.match(component, /shell\.runCommand\(command\)/);
  // The select is controlled by the host status; no local state copy and no
  // direct write into `shell.status`.
  assert.match(component, /value=\{selected\}/);
  assert.match(component, /data-scale-state=\{activeScale\.state\}/);
  assert.doesNotMatch(component, /shell\.status\s*=/);
  assert.doesNotMatch(component, /setScale/);
  // No new IPC and no guessed default scale.
  assert.doesNotMatch(component, /\binvoke\(/);
  assert.doesNotMatch(component, /'1:1'|"1:1"/);
  // User-facing text comes from the catalogs: no hard-coded CJK, no brand name.
  assert.doesNotMatch(component, /[\u4e00-\u9fff]/);
  assert.doesNotMatch(component, /revit|autodesk/i);
});

test('the viewbar model carries no hard-coded CJK or brand name', async () => {
  const model = await readModule('domains/bim/viewbar-model.ts');
  assert.doesNotMatch(model, /[\u4e00-\u9fff]/);
  assert.doesNotMatch(model, /revit|autodesk/i);
});

function stripComments(css) {
  return css.replace(/\/\*[\s\S]*?\*\//g, '');
}

function rules(css) {
  const text = stripComments(css);
  const out = [];
  for (const chunk of text.split('}')) {
    const open = chunk.indexOf('{');
    if (open === -1) continue;
    const selector = chunk.slice(0, open).replace(/\s+/g, ' ').trim();
    if (selector === '') continue;
    out.push({ selector, body: chunk.slice(open + 1) });
  }
  return out;
}

function declarations(css, selector) {
  const found = rules(css).find(entry => entry.selector === selector);
  assert.ok(found, `missing rule: ${selector}`);
  const out = {};
  for (const part of found.body.split(';')) {
    const colon = part.indexOf(':');
    if (colon < 0) continue;
    out[part.slice(0, colon).trim()] = part.slice(colon + 1).replace(/\s+/g, ' ').trim();
  }
  return out;
}

test('the scale style follows the 2026 light strip reference', async () => {
  const css = await readModule('domains/bim/viewbar.css');
  const bar = declarations(css, ':root[data-domain="bim"] .bim-viewbar');
  assert.equal(bar.background, '#f2f2f2');
  assert.equal(bar.border, '1px solid #d9d9d9');
  assert.equal(bar['border-radius'], '2px');
  assert.equal(bar.padding, '2px 4px');
  assert.equal(bar.gap, '2px');

  const button = declarations(css, ':root[data-domain="bim"] .bim-viewbar__button');
  assert.equal(button.width, '22px');
  assert.equal(button.height, '22px');
  assert.equal(button.background, 'transparent');
  assert.equal(button.border, '1px solid transparent');
  assert.equal(button['border-radius'], '2px');
  assert.equal(button.color, '#3c3c3c');

  const icon = declarations(css, ':root[data-domain="bim"] .bim-viewbar__button .icon');
  assert.equal(icon.width, '16px');
  assert.equal(icon.height, '16px');

  const hover = declarations(css, ':root[data-domain="bim"] .bim-viewbar__button:hover:not(:disabled)');
  assert.equal(hover.background, '#e5f1fb');
  assert.equal(hover['border-color'], '#b3d7f2');

  const disabled = declarations(css, ':root[data-domain="bim"] .bim-viewbar__button:disabled');
  assert.equal(disabled.color, '#a6a6a6');
  assert.equal(disabled.cursor, 'default');

  const pending = declarations(css, ':root[data-domain="bim"] .bim-viewbar__button.is-pending');
  assert.equal(pending['border-style'], 'dashed');
  assert.equal(pending.opacity, '.7');

  const on = declarations(css, ':root[data-domain="bim"] .bim-viewbar__button.is-on');
  assert.equal(on.color, '#0078d4');
  assert.equal(on.background, '#e5f1fb');

  const select = declarations(css, ':root[data-domain="bim"] .bim-viewbar__scale-select');
  assert.equal(select.height, '22px');
  assert.equal(select['font-size'], '12px');
  assert.equal(select.background, 'transparent');
  assert.equal(select.border, '1px solid transparent');
  assert.equal(select['max-width'], '14ch');

  const selectHover = declarations(css, ':root[data-domain="bim"] .bim-viewbar__scale-select:hover:not(:disabled)');
  assert.equal(selectHover.background, '#e5f1fb');
  assert.equal(selectHover['border-color'], '#b3d7f2');

  const selectDisabled = declarations(css, ':root[data-domain="bim"] .bim-viewbar__scale-select:disabled');
  assert.equal(selectDisabled.color, '#8a8a8a');
  assert.equal(selectDisabled.opacity, '.75');

  const readout = declarations(css, ':root[data-domain="bim"] .bim-viewbar__scale-readout');
  assert.equal(readout['font-size'], '12px');
  assert.equal(readout.color, '#3c3c3c');
  assert.equal(readout['font-variant-numeric'], 'tabular-nums');

  const sep = declarations(css, ':root[data-domain="bim"] .bim-viewbar__sep');
  assert.equal(sep.width, '1px');
  assert.equal(sep.background, '#d0d0d0');
});

test('every viewbar style rule stays scoped to the BIM profile', async () => {
  const css = await readModule('domains/bim/viewbar.css');
  const all = rules(css);
  assert.ok(all.length > 0);
  for (const entry of all) {
    assert.ok(
      entry.selector.startsWith(':root[data-domain="bim"]'),
      `rule escaped the BIM scope: ${entry.selector}`,
    );
  }
  assert.doesNotMatch(css, /revit|autodesk/i);
  assert.doesNotMatch(css, /[\u4e00-\u9fff]/);
});
