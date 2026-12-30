// BIM View Control Bar detail level: live selector model, command lines,
// component dispatch and the BIM-scoped style contract.
//
// The detail row reads the host's real `cad_status.detailLevel` token and
// dispatches `DETAIL COARSE|MEDIUM|FINE` through the ordinary shell funnel.
// Admission asks about the real parameterized line (`DETAIL COARSE` etc.),
// never the bare `DETAIL` name, because the router requires an argument. When
// the host reports no readable level the row falls back to the existing
// pending explanation (disabled). The option catalog keys
// `bim.viewbar.detail.coarse|medium|fine` are added by the registry; these
// tests pin the model's label-key references and do not depend on the catalog
// copies already existing.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readModule } from './helpers.ts';
import {
  DETAIL_LEVELS,
  DETAIL_PENDING_KEY,
  detailCommand,
  detailLevelToken,
  detailOptions,
  detailReadout,
  itemEnabled,
  viewBarDisabledReason,
  viewBarItems,
} from '../src/domains/bim/viewbar-model.ts';

const BASE = {
  visualStyle: 'SHADED',
  shadows: { phase: 'ready', enabled: true },
  scale: {
    scales: [{ name: '1:100', paperUnits: 1, drawingUnits: 100, factor: 0.01 }],
    activeScale: { name: '1:100', value: 0.01, named: true },
  },
  documentOpen: true,
};

function detailItem(overrides = {}) {
  const item = viewBarItems({ ...BASE, ...overrides }).find(entry => entry.id === 'detail');
  assert.ok(item, 'missing detail control');
  return item;
}

test('detailLevelToken admits only coarse, medium and fine', () => {
  assert.deepEqual([...DETAIL_LEVELS], ['coarse', 'medium', 'fine']);
  assert.equal(detailLevelToken('coarse'), 'coarse');
  assert.equal(detailLevelToken('medium'), 'medium');
  assert.equal(detailLevelToken('fine'), 'fine');
  assert.equal(detailLevelToken(' FINE '), 'fine');
  assert.equal(detailLevelToken('Medium'), 'medium');
  for (const bad of [undefined, null, '', '  ', 'high', 'detailed', 'COARSE2', 3, {}, [], true]) {
    assert.equal(detailLevelToken(bad), null, `${String(bad)} must not be admitted`);
  }
});

test('the detail dispatch lines are exact', () => {
  assert.equal(detailCommand('coarse'), 'DETAIL COARSE');
  assert.equal(detailCommand('medium'), 'DETAIL MEDIUM');
  assert.equal(detailCommand('fine'), 'DETAIL FINE');
});

test('the detail options are the three reference levels in order with catalog keys', () => {
  const options = detailOptions();
  assert.deepEqual(options.map(option => option.token), ['coarse', 'medium', 'fine']);
  assert.deepEqual(options.map(option => option.labelKey), [
    'bim.viewbar.detail.coarse',
    'bim.viewbar.detail.medium',
    'bim.viewbar.detail.fine',
  ]);
  assert.deepEqual(options.map(option => option.command), [
    'DETAIL COARSE',
    'DETAIL MEDIUM',
    'DETAIL FINE',
  ]);
  assert.ok(Object.isFrozen(options));
  for (const option of options) assert.ok(Object.isFrozen(option));
});

test('the detail readout falls back to pending without a readable host token', () => {
  assert.equal(DETAIL_PENDING_KEY, 'bim.viewbar.detail.pending');
  for (const status of [undefined, null, {}, { detailLevel: null }, { detailLevel: 'ultra' }, 3]) {
    assert.deepEqual(detailReadout(status), {
      token: null,
      pendingKey: 'bim.viewbar.detail.pending',
    });
  }
  for (const token of ['coarse', 'medium', 'fine']) {
    assert.deepEqual(detailReadout({ detailLevel: token }), {
      token,
      pendingKey: null,
    });
  }
});

test('the detail row is a live selector over real host data and pending without it', () => {
  for (const token of ['coarse', 'medium', 'fine']) {
    const item = detailItem({ detail: { detailLevel: token } });
    assert.equal(item.labelKey, 'bim.viewbar.detail');
    assert.equal(item.icon, 'filter');
    assert.equal(item.command, null);
    assert.equal(item.action, null);
    assert.equal(item.pendingKey, null);
    assert.equal(item.select, 'detail');
    assert.equal(item.detailToken, token);
  }
  // The raw value may also be supplied directly or inside the shared status.
  assert.equal(detailItem({ detailLevel: 'coarse' }).detailToken, 'coarse');
  assert.equal(
    detailItem({ scale: { ...BASE.scale, detailLevel: 'medium' } }).detailToken,
    'medium',
  );

  // No readable host token keeps the existing pending row, disabled.
  for (const overrides of [
    {},
    { detail: { detailLevel: 'ultra' } },
    { detail: null, scale: { ...BASE.scale, detailLevel: 'medium' } },
  ]) {
    const item = detailItem(overrides);
    assert.equal(item.labelKey, 'bim.viewbar.detail');
    assert.equal(item.pendingKey, 'bim.viewbar.detail.pending');
    assert.equal(item.command, null);
    assert.equal(item.action, null);
    assert.equal(item.select, null);
    assert.equal(item.detailToken, null);
    assert.equal(itemEnabled(item, () => true), false);
    assert.equal(viewBarDisabledReason(item, () => true), 'pending');
  }
});

test('the live detail row changes no other control', () => {
  const list = viewBarItems({ ...BASE, detail: { detailLevel: 'medium' } });
  assert.deepEqual(
    list.map(entry => [entry.id, entry.command, entry.action, entry.pendingKey]),
    [
      ['scale', 'CANNOSCALE 1:100', null, null],
      ['detail', null, null, null],
      ['visualStyle', 'VSCURRENT WIREFRAME', null, null],
      ['shadows', 'SHADOWS OFF', null, null],
      ['crop', null, 'viewRange', null],
      ['hide', 'HIDEOBJECTS', null, null],
      ['isolate', 'ISOLATEOBJECTS', null, null],
      ['unhide', 'UNISOLATEOBJECTS', null, null],
    ],
  );
});

test('the live detail row is admitted by its real DETAIL <LEVEL> commands, not the bare name', () => {
  const live = detailItem({ detailLevel: 'medium' });
  assert.equal(viewBarDisabledReason(live, command => command === 'DETAIL COARSE'), null);
  assert.equal(viewBarDisabledReason(live, command => command === 'DETAIL FINE'), null);
  assert.equal(viewBarDisabledReason(live, command => command === 'DETAIL'), 'unavailable');
  assert.equal(viewBarDisabledReason(live, () => false), 'unavailable');
  assert.equal(itemEnabled(live, command => command === 'DETAIL MEDIUM'), true);
  assert.equal(itemEnabled(live, command => command === 'DETAIL'), false);
});

test('the component renders the detail select from host status and dispatches the real line', async () => {
  const component = await readModule('domains/bim/ViewControlBar.tsx');
  assert.match(component, /detailReadout\(shell\.status\)/);
  assert.match(component, /detailOptions\(\)/);
  assert.match(component, /detailLevelToken\(event\.target\.value\)/);
  assert.match(component, /className="bim-viewbar__detail-select"/);
  assert.match(component, /aria-label=\{t\('bim\.viewbar\.detail'\)\}/);
  assert.match(component, /value=\{current\}/);
  assert.match(component, /disabled=\{!admitted\}/);
  assert.match(component, /shell\.canCommand\(detailCommand\(choice\.token\)\)/);
  assert.match(component, /shell\.runCommand\(detailCommand\(token\)\)/);
  assert.match(component, /<option key=\{choice\.token\} value=\{choice\.token\}>/);
  // The component asks about the real parameterized lines, never bare DETAIL.
  assert.doesNotMatch(component, /canCommand\('DETAIL'\)/);
  // The select is controlled by host status; no local mirror, no status write
  // and no new IPC.
  assert.doesNotMatch(component, /shell\.status\s*=/);
  assert.doesNotMatch(component, /setDetail/);
  assert.doesNotMatch(component, /\binvoke\(/);
  // User-facing copy comes from the catalogs: no hard-coded CJK or brand name.
  assert.doesNotMatch(component, /[\u4e00-\u9fff]/);
  assert.doesNotMatch(component, /revit|autodesk/i);
});

test('the model stays pure and carries no raw copy or brand name', async () => {
  const model = await readModule('domains/bim/viewbar-model.ts');
  assert.match(model, /detailLevel/);
  assert.match(model, /DETAIL \$\{token\.toUpperCase\(\)\}/);
  assert.doesNotMatch(model, /\binvoke\(/);
  assert.doesNotMatch(model, /cad_command|@tauri-apps/);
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

test('the detail select style follows the BIM strip and stays scoped', async () => {
  const css = await readModule('domains/bim/viewbar.css');
  const detail = declarations(css, ':root[data-domain="bim"] .bim-viewbar__detail-select');
  assert.equal(detail.height, '22px');
  assert.equal(detail['font-size'], '12px');
  assert.equal(detail.background, 'transparent');
  assert.equal(detail.border, '1px solid transparent');
  assert.equal(detail['max-width'], '10ch');

  const hover = declarations(
    css,
    ':root[data-domain="bim"] .bim-viewbar__detail-select:hover:not(:disabled)',
  );
  assert.equal(hover.background, '#e5f1fb');
  assert.equal(hover['border-color'], '#b3d7f2');

  const focus = declarations(
    css,
    ':root[data-domain="bim"] .bim-viewbar__detail-select:focus-visible',
  );
  assert.equal(focus.outline, '2px solid #0078d4');

  const disabled = declarations(
    css,
    ':root[data-domain="bim"] .bim-viewbar__detail-select:disabled',
  );
  assert.equal(disabled.color, '#8a8a8a');
  assert.equal(disabled.opacity, '.75');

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
