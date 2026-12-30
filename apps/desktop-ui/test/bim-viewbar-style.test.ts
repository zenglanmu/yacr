// BIM View Control Bar visual style: live selector model, command lines,
// admission, pending fallback, component contract and the BIM-scoped style.
//
// The visual-style row reads the host's real `cad_status.visualStyle` token and
// offers the three admitted styles (`VSCURRENT WIREFRAME|SHADED|XRAY`) through
// the ordinary shell funnel. Admission asks about the real parameterized line
// (the bare `VSCURRENT` name requires an argument and is never the probe).
// Unknown or missing host tokens keep the existing pending explanation.
// Labels reuse the existing `view.gallery.visual_styles.wireframe|shaded|xray`
// keys in both catalogs; no new catalog key is introduced.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readModule } from './helpers.ts';
import {
  VISUAL_STYLE_TOKENS,
  itemEnabled,
  viewBarDisabledReason,
  viewBarItems,
  visualStyleLabelKey,
  visualStyleOptions,
  visualStyleReadout,
} from '../src/domains/bim/viewbar-model.ts';
import { visualStyleCommand } from '../src/ribbon/visual-styles-gallery.ts';

const BASE = {
  visualStyle: 'SHADED',
  shadows: { phase: 'ready', enabled: true },
  scale: {
    scales: [{ name: '1:100', paperUnits: 1, drawingUnits: 100, factor: 0.01 }],
    activeScale: { name: '1:100', value: 0.01, named: true },
  },
  documentOpen: true,
};

function styleItem(overrides = {}) {
  const item = viewBarItems({ ...BASE, ...overrides })
    .find(entry => entry.id === 'visualStyle');
  assert.ok(item, 'missing visual style control');
  return item;
}

test('the style tokens and commands are the three real VSCURRENT lines', () => {
  assert.deepEqual([...VISUAL_STYLE_TOKENS], ['WIREFRAME', 'SHADED', 'XRAY']);
  assert.equal(visualStyleCommand('WIREFRAME'), 'VSCURRENT WIREFRAME');
  assert.equal(visualStyleCommand('SHADED'), 'VSCURRENT SHADED');
  assert.equal(visualStyleCommand('XRAY'), 'VSCURRENT XRAY');
  for (const token of VISUAL_STYLE_TOKENS) {
    assert.equal(
      visualStyleOptions().find(option => option.token === token)?.command,
      visualStyleCommand(token),
    );
  }
});

test('the style options are ordered, labeled from existing catalog keys and frozen', () => {
  const options = visualStyleOptions();
  assert.deepEqual(options.map(option => option.token), ['WIREFRAME', 'SHADED', 'XRAY']);
  assert.deepEqual(options.map(option => option.labelKey), [
    'view.gallery.visual_styles.wireframe',
    'view.gallery.visual_styles.shaded',
    'view.gallery.visual_styles.xray',
  ]);
  assert.deepEqual(options.map(option => option.command), [
    'VSCURRENT WIREFRAME',
    'VSCURRENT SHADED',
    'VSCURRENT XRAY',
  ]);
  assert.equal(visualStyleLabelKey('WIREFRAME'), 'view.gallery.visual_styles.wireframe');
  assert.equal(visualStyleLabelKey('SHADED'), 'view.gallery.visual_styles.shaded');
  assert.equal(visualStyleLabelKey('XRAY'), 'view.gallery.visual_styles.xray');
  assert.ok(Object.isFrozen(options));
  for (const option of options) assert.ok(Object.isFrozen(option));
});

test('the style row is a live selector for admitted host tokens', () => {
  for (const token of ['WIREFRAME', 'SHADED', 'XRAY']) {
    const item = styleItem({ visualStyle: token });
    assert.equal(item.labelKey, 'draw.kind.vscurrent');
    assert.equal(item.icon, 'view');
    assert.equal(item.command, null);
    assert.equal(item.action, null);
    assert.equal(item.pendingKey, null);
    assert.equal(item.select, 'visualStyle');
    assert.equal(item.visualStyleToken, token);
    // The options are the single dispatch surface of the style row.
    const admittedCommands = new Set(visualStyleOptions().map(option => option.command));
    assert.equal(admittedCommands.has(`VSCURRENT ${token}`), true);
  }
  // Host aliases resolve to the canonical token the options use.
  const alias = styleItem({ visualStyle: 'X-RAY' });
  assert.equal(alias.select, 'visualStyle');
  assert.equal(alias.visualStyleToken, 'XRAY');
  assert.equal(alias.pendingKey, null);
  assert.equal(styleItem({ visualStyle: ' 2d ' }).visualStyleToken, 'WIREFRAME');
  assert.deepEqual(visualStyleReadout('X-RAY'), { token: 'XRAY', raw: 'X-RAY' });
});

test('missing or unknown style keeps the pending row, disabled', () => {
  for (const visualStyle of [undefined, null, '', '  ', 'SKETCHY', 'CONCEPTUAL', 3, {}, []]) {
    const item = styleItem({ visualStyle });
    assert.equal(item.labelKey, 'draw.kind.vscurrent');
    assert.equal(item.command, null);
    assert.equal(item.action, null);
    assert.equal(item.pendingKey, 'bim.viewbar.visual_style.unreadable');
    assert.equal(item.select, null);
    assert.equal(item.visualStyleToken, null);
    assert.equal(itemEnabled(item, () => true), false);
    assert.equal(viewBarDisabledReason(item, () => true), 'pending');
  }
});

test('the live style row is admitted by real VSCURRENT <TOKEN> lines, not the bare name', () => {
  const live = styleItem({ visualStyle: 'SHADED' });
  assert.equal(viewBarDisabledReason(live, command => command === 'VSCURRENT WIREFRAME'), null);
  assert.equal(viewBarDisabledReason(live, command => command === 'VSCURRENT SHADED'), null);
  assert.equal(viewBarDisabledReason(live, command => command === 'VSCURRENT XRAY'), null);
  assert.equal(viewBarDisabledReason(live, command => command === 'VSCURRENT'), 'unavailable');
  assert.equal(viewBarDisabledReason(live, () => false), 'unavailable');
  assert.equal(itemEnabled(live, command => command === 'VSCURRENT XRAY'), true);
  assert.equal(itemEnabled(live, command => command === 'VSCURRENT'), false);
});

test('the live style row changes no other control', () => {
  const list = viewBarItems({ ...BASE, visualStyle: 'WIREFRAME' });
  assert.deepEqual(
    list.map(entry => [entry.id, entry.command, entry.action, entry.pendingKey]),
    [
      ['scale', 'CANNOSCALE 1:100', null, null],
      ['detail', null, null, 'bim.viewbar.detail.pending'],
      ['visualStyle', null, null, null],
      ['shadows', 'SHADOWS OFF', null, null],
      ['crop', null, 'viewRange', null],
      ['hide', 'HIDEOBJECTS', null, null],
      ['isolate', 'ISOLATEOBJECTS', null, null],
      ['unhide', 'UNISOLATEOBJECTS', null, null],
    ],
  );
  for (const entry of list) {
    const tokens = [entry.command, entry.action, entry.pendingKey]
      .filter(value => value !== null);
    assert.ok(tokens.length <= 1, `${entry.id} carried two tokens`);
  }
});

test('the component renders the style select from host status and dispatches the real line', async () => {
  const component = await readModule('domains/bim/ViewControlBar.tsx');
  assert.match(component, /visualStyleReadout\(shell\.status\?\.visualStyle\)/);
  assert.match(component, /visualStyleOptions\(\)/);
  assert.match(component, /visualStyleToken\(event\.target\.value\)/);
  assert.match(component, /className="bim-viewbar__style-select"/);
  assert.match(component, /aria-label=\{t\('view\.gallery\.visual_styles'\)\}/);
  assert.match(component, /value=\{current\}/);
  assert.match(component, /disabled=\{!admitted\}/);
  assert.match(component, /viewBarDisabledReason\(item, shell\.canCommand\)/);
  assert.match(component, /shell\.runCommand\(visualStyleCommand\(token\)\)/);
  assert.match(component, /<option key=\{choice\.token\} value=\{choice\.token\}>/);
  // The component never probes the bare VSCURRENT name (it needs an argument)
  // and never cycles a style locally.
  assert.doesNotMatch(component, /canCommand\('VSCURRENT'\)/);
  assert.doesNotMatch(component, /visualStyleToggleCommand|nextStyleToken/);
  // Controlled by host status: no local mirror, no status write, no new IPC.
  assert.doesNotMatch(component, /shell\.status\s*=/);
  assert.doesNotMatch(component, /setStyle|setVisualStyle/);
  assert.doesNotMatch(component, /\binvoke\(/);
  // User-facing copy comes from the catalogs: no hard-coded CJK or brand name.
  assert.doesNotMatch(component, /[\u4e00-\u9fff]/);
  assert.doesNotMatch(component, /revit|autodesk/i);
});

test('the model stays pure, reuses the existing gallery keys and carries no raw copy', async () => {
  const model = await readModule('domains/bim/viewbar-model.ts');
  assert.match(model, /visualStyleOptions/);
  assert.match(model, /view\.gallery\.visual_styles\.wireframe/);
  assert.match(model, /view\.gallery\.visual_styles\.shaded/);
  assert.match(model, /view\.gallery\.visual_styles\.xray/);
  assert.match(model, /VSCURRENT/);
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

test('the style select follows the BIM strip and stays scoped', async () => {
  const css = await readModule('domains/bim/viewbar.css');
  const style = declarations(css, ':root[data-domain="bim"] .bim-viewbar__style-select');
  assert.equal(style.height, '22px');
  assert.equal(style['font-size'], '12px');
  assert.equal(style.background, 'transparent');
  assert.equal(style.border, '1px solid transparent');
  assert.equal(style['max-width'], '16ch');

  const hover = declarations(
    css,
    ':root[data-domain="bim"] .bim-viewbar__style-select:hover:not(:disabled)',
  );
  assert.equal(hover.background, '#e5f1fb');
  assert.equal(hover['border-color'], '#b3d7f2');

  const focus = declarations(
    css,
    ':root[data-domain="bim"] .bim-viewbar__style-select:focus-visible',
  );
  assert.equal(focus.outline, '2px solid #0078d4');

  const disabled = declarations(
    css,
    ':root[data-domain="bim"] .bim-viewbar__style-select:disabled',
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
