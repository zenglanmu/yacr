// BIM View Control Bar state / accessibility / layout audit.
//
// This suite pins the user-visible contract of the bar across the states the
// audit walked: no document, open document, no scales, unset/fallback scale,
// missing/unknown detail level, missing/unknown visual style, shadows
// loading/ready/error, crop open/closed and live hide/isolate actions. It
// checks the pure model rows, the catalog keys every label/title/aria reference
// uses (existence only, never a hard-coded catalog total), the component markup
// that carries those references, and the BIM-scoped CSS layout rules.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import {
  DETAIL_LEVELS,
  DETAIL_PENDING_KEY,
  SCALE_PENDING_KEY,
  VIEWBAR_ORDER,
  VISUAL_STYLE_TOKENS,
  detailOptions,
  itemEnabled,
  scaleOptions,
  shadowsToggleCommand,
  viewBarDisabledReason,
  viewBarItems,
  visualStyleOptions,
} from '../src/domains/bim/viewbar-model.ts';
import { SHELL_ACTIONS } from '../src/ribbon/actions.ts';

const SCALES = [
  { name: '1:100', paperUnits: 1, drawingUnits: 100, factor: 0.01 },
  { name: '1 : 50', paperUnits: 1, drawingUnits: 50, factor: 0.02 },
];
const SCALE_READY = {
  scales: SCALES,
  activeScale: { name: '1:100', value: 0.01, named: true },
};
const BASE = {
  visualStyle: 'SHADED',
  shadows: { phase: 'ready', enabled: true },
  scale: SCALE_READY,
  detailLevel: 'medium',
  documentOpen: true,
};

function items(overrides = {}) {
  return viewBarItems({ ...BASE, ...overrides });
}

function byId(id, overrides = {}) {
  const item = items(overrides).find(entry => entry.id === id);
  assert.ok(item, `missing control ${id}`);
  return item;
}

test('the fully live state renders every row with the exact model fields', () => {
  const list = items();
  assert.deepEqual(list.map(item => item.id), [...VIEWBAR_ORDER]);
  assert.deepEqual(list.map(item => item.id), [
    'scale',
    'detail',
    'visualStyle',
    'shadows',
    'crop',
    'hide',
    'isolate',
    'unhide',
  ]);

  assert.deepEqual(
    list.map(item => [item.id, item.labelKey, item.icon, item.command, item.action, item.hintKey, item.pendingKey, item.select]),
    [
      ['scale', 'bim.viewbar.scale', 'scale', 'CANNOSCALE 1:100', null, null, null, 'scale'],
      ['detail', 'bim.viewbar.detail', 'filter', null, null, null, null, 'detail'],
      ['visualStyle', 'draw.kind.vscurrent', 'view', null, null, null, null, 'visualStyle'],
      ['shadows', 'draw.kind.shadows', 'sun', 'SHADOWS OFF', null, null, null, null],
      ['crop', 'bim.viewbar.crop', 'selectAll', null, SHELL_ACTIONS.viewRange, 'bim.viewbar.crop.panel', null, null],
      ['hide', 'draw.kind.hideobjects', 'clearSelection', 'HIDEOBJECTS', null, null, null, null],
      ['isolate', 'draw.kind.isolateobjects', 'layers', 'ISOLATEOBJECTS', null, null, null, null],
      ['unhide', 'draw.kind.unisolateobjects', 'eye', 'UNISOLATEOBJECTS', null, null, null, null],
    ],
  );

  // Selector rows expose the current host token and the option dispatch lines.
  const scale = byId('scale');
  assert.equal(scale.detailToken, null);
  assert.equal(scale.visualStyleToken, null);
  assert.deepEqual([...scale.optionCommands], ['CANNOSCALE 1:100', 'CANNOSCALE "1 : 50"']);
  assert.equal(byId('detail').detailToken, 'medium');
  assert.equal(byId('visualStyle').visualStyleToken, 'SHADED');
});

test('every row obeys the pending / dispatch token rules in every state', () => {
  const states = [
    items(),
    items({ scale: undefined }),
    items({ scale: { scales: SCALES } }),
    items({ scale: { scales: [] } }),
    items({ scale: { scales: SCALES, activeScale: { name: 'custom', value: 0.3, named: false } } }),
    items({ detailLevel: 'coarse' }),
    items({ detailLevel: 'ultra' }),
    items({ visualStyle: 'X-RAY' }),
    items({ visualStyle: 'SKETCHY' }),
    items({ visualStyle: null }),
    items({ shadows: { phase: 'loading', enabled: null } }),
    items({ shadows: { phase: 'error', enabled: null } }),
    items({ shadows: { phase: 'ready', enabled: false } }),
    items({ documentOpen: false }),
  ];
  for (const list of states) {
    assert.deepEqual(list.map(item => item.id), [...VIEWBAR_ORDER]);
    for (const item of list) {
      const tokens = [item.command, item.action, item.pendingKey].filter(value => value !== null);
      assert.ok(tokens.length <= 1, `${item.id} carried two dispatch tokens or dispatch+pending`);
      if (item.pendingKey !== null) {
        // A pending row never carries a command or action, and is always disabled.
        assert.equal(item.command, null, `${item.id} pending command`);
        assert.equal(item.action, null, `${item.id} pending action`);
        assert.equal(viewBarDisabledReason(item, () => true), 'pending', `${item.id} pending reason`);
        assert.equal(itemEnabled(item, () => true), false, `${item.id} pending enabled`);
      }
      if (item.id !== 'scale' && item.select !== 'detail' && item.select !== 'visualStyle') {
        assert.equal(
          tokens.length,
          1,
          `${item.id} must carry exactly one dispatch, action or pending key`,
        );
      }
    }
  }
});

test('scale row: no data, unset, live list, unspellable and fallback states', () => {
  const missing = byId('scale', { scale: undefined });
  assert.equal(missing.pendingKey, SCALE_PENDING_KEY);
  assert.equal(missing.command, null);
  assert.equal(missing.action, null);
  assert.equal(missing.select, null);
  assert.equal(missing.optionCommands, null);
  assert.equal(viewBarDisabledReason(missing, () => true), 'pending');

  // A reported but empty list is real data: readout, not pending, no fake option.
  const empty = byId('scale', { scale: { scales: [] } });
  assert.equal(empty.pendingKey, null);
  assert.equal(empty.command, null);
  assert.equal(empty.select, null);
  assert.equal(empty.optionCommands, null);

  // A list without an active scale is a live selector, not a pending row.
  const unset = byId('scale', { scale: { scales: SCALES } });
  assert.equal(unset.pendingKey, null);
  assert.equal(unset.command, null);
  assert.equal(unset.select, 'scale');
  assert.deepEqual([...unset.optionCommands], ['CANNOSCALE 1:100', 'CANNOSCALE "1 : 50"']);
  assert.equal(itemEnabled(unset, command => command === 'CANNOSCALE 1:100'), true);
  assert.equal(itemEnabled(unset, () => false), false);
  assert.equal(viewBarDisabledReason(unset, () => false), 'unavailable');

  // The active name outside the stored rows stays verbatim and adds no option.
  const fallback = byId('scale', {
    scale: { scales: SCALES, activeScale: { name: 'custom', value: 0.3, named: false } },
  });
  assert.equal(fallback.command, 'CANNOSCALE custom');
  assert.equal(fallback.pendingKey, null);
  assert.equal(fallback.select, 'scale');
  assert.equal(fallback.optionCommands.includes('CANNOSCALE custom'), false);
  assert.equal(itemEnabled(fallback, command => command === 'CANNOSCALE custom'), true);

  // An unspellable row stays visible in the list but contributes no command.
  const odd = scaleOptions({
    scales: [{ name: 'odd"name', paperUnits: 1, drawingUnits: 1, factor: 1 }],
    activeScale: { name: 'odd"name', value: 1, named: true },
  });
  assert.equal(odd.length, 1);
  assert.equal(odd[0].name, 'odd"name');
  assert.equal(odd[0].command, null);
  assert.equal(odd[0].disabled, true);
  assert.equal(odd[0].selected, true);
});

test('detail and visual style rows keep their pending and live selector states', () => {
  for (const missing of [undefined, null, '', '  ', 'ultra', 3, {}]) {
    const detail = byId('detail', { detailLevel: missing });
    assert.equal(detail.pendingKey, DETAIL_PENDING_KEY);
    assert.equal(detail.command, null);
    assert.equal(detail.action, null);
    assert.equal(detail.select, null);
    assert.equal(detail.detailToken, null);
    assert.equal(itemEnabled(detail, () => true), false);
  }
  for (const token of DETAIL_LEVELS) {
    const detail = byId('detail', { detailLevel: token });
    assert.equal(detail.pendingKey, null);
    assert.equal(detail.command, null);
    assert.equal(detail.action, null);
    assert.equal(detail.select, 'detail');
    assert.equal(detail.detailToken, token);
    assert.equal(itemEnabled(detail, command => command === `DETAIL ${token.toUpperCase()}`), true);
    assert.equal(itemEnabled(detail, command => command === 'DETAIL'), false);
    assert.equal(viewBarDisabledReason(detail, () => false), 'unavailable');
  }

  for (const missing of [undefined, null, '', '  ', 'SKETCHY', 'CONCEPTUAL', 3, {}, []]) {
    const style = byId('visualStyle', { visualStyle: missing });
    assert.equal(style.pendingKey, 'bim.viewbar.visual_style.unreadable');
    assert.equal(style.command, null);
    assert.equal(style.action, null);
    assert.equal(style.select, null);
    assert.equal(style.visualStyleToken, null);
    assert.equal(itemEnabled(style, () => true), false);
  }
  for (const token of VISUAL_STYLE_TOKENS) {
    const style = byId('visualStyle', { visualStyle: token });
    assert.equal(style.pendingKey, null);
    assert.equal(style.command, null);
    assert.equal(style.action, null);
    assert.equal(style.select, 'visualStyle');
    assert.equal(style.visualStyleToken, token);
    assert.equal(itemEnabled(style, command => command === `VSCURRENT ${token}`), true);
    assert.equal(itemEnabled(style, command => command === 'VSCURRENT'), false);
    assert.equal(viewBarDisabledReason(style, () => false), 'unavailable');
  }
  // Host aliases resolve to the canonical token the options expose.
  assert.equal(byId('visualStyle', { visualStyle: 'X-RAY' }).visualStyleToken, 'XRAY');
  assert.equal(byId('visualStyle', { visualStyle: ' 2d ' }).visualStyleToken, 'WIREFRAME');
});

test('shadows loading, ready and error never fabricate a toggle', () => {
  for (const [shadows, key] of [
    [{ phase: 'loading', enabled: null }, 'bim.viewbar.shadows.loading'],
    [{ phase: 'error', enabled: null }, 'bim.viewbar.shadows.error'],
    [{ phase: 'ready', enabled: null }, 'bim.viewbar.shadows.loading'],
  ]) {
    assert.equal(shadowsToggleCommand(shadows), null, JSON.stringify(shadows));
    const item = byId('shadows', { shadows });
    assert.equal(item.command, null, JSON.stringify(shadows));
    assert.equal(item.action, null, JSON.stringify(shadows));
    assert.equal(item.pendingKey, key, JSON.stringify(shadows));
    assert.equal(itemEnabled(item, () => true), false);
    assert.equal(viewBarDisabledReason(item, () => true), 'pending');
  }
  const on = byId('shadows', { shadows: { phase: 'ready', enabled: true } });
  assert.equal(on.command, 'SHADOWS OFF');
  assert.equal(on.pendingKey, null);
  assert.equal(itemEnabled(on, command => command === 'SHADOWS OFF'), true);
  assert.equal(viewBarDisabledReason(on, () => false), 'unavailable');
  const off = byId('shadows', { shadows: { phase: 'ready', enabled: false } });
  assert.equal(off.command, 'SHADOWS ON');
  assert.equal(off.pendingKey, null);
  assert.equal(shadowsToggleCommand({ phase: 'ready', enabled: false }), 'SHADOWS ON');
  // SHADOWS CAST is a different command and never reachable from this bar.
  assert.equal(on.command.includes('CAST'), false);
});

test('crop follows the open-document fact, and hide/isolate follow admission', () => {
  for (const documentOpen of [true]) {
    const crop = byId('crop', { documentOpen });
    assert.equal(crop.command, null);
    assert.equal(crop.action, SHELL_ACTIONS.viewRange);
    assert.equal(crop.pendingKey, null);
    assert.equal(crop.hintKey, 'bim.viewbar.crop.panel');
    // Chrome-local: CAD command admission never disables it.
    assert.equal(itemEnabled(crop, () => false), true);
    assert.equal(viewBarDisabledReason(crop, () => false), null);
  }
  for (const documentOpen of [false, undefined]) {
    const crop = byId('crop', { documentOpen });
    assert.equal(crop.command, null);
    assert.equal(crop.action, null);
    assert.equal(crop.hintKey, null);
    assert.equal(crop.pendingKey, 'bim.viewbar.crop.panel');
    assert.equal(itemEnabled(crop, () => true), false);
  }
  for (const [id, command] of [
    ['hide', 'HIDEOBJECTS'],
    ['isolate', 'ISOLATEOBJECTS'],
    ['unhide', 'UNISOLATEOBJECTS'],
  ]) {
    const live = byId(id);
    assert.equal(live.command, command);
    assert.equal(live.action, null);
    assert.equal(live.pendingKey, null);
    assert.equal(itemEnabled(live, value => value === command), true);
    assert.equal(itemEnabled(live, () => false), false);
    assert.equal(viewBarDisabledReason(live, () => false), 'unavailable');
    // Disabled by admission never changes the tooltip key or invents a command.
    assert.equal(live.labelKey.startsWith('draw.kind.'), true);
  }
});

test('select options correspond to the host tokens and the real command lines', () => {
  assert.deepEqual(scaleOptions(SCALE_READY).map(option => option.name), ['1:100', '1 : 50']);
  assert.deepEqual(scaleOptions(SCALE_READY).map(option => option.ratio), ['1:100', '1:50']);
  assert.deepEqual(scaleOptions(SCALE_READY).map(option => option.selected), [true, false]);
  assert.deepEqual(scaleOptions(SCALE_READY).map(option => option.disabled), [false, false]);
  assert.deepEqual(scaleOptions(SCALE_READY).map(option => option.command), [
    'CANNOSCALE 1:100',
    'CANNOSCALE "1 : 50"',
  ]);
  assert.deepEqual(scaleOptions(undefined), []);

  const detail = detailOptions();
  assert.deepEqual(detail.map(option => option.token), ['coarse', 'medium', 'fine']);
  assert.deepEqual(detail.map(option => option.command), [
    'DETAIL COARSE',
    'DETAIL MEDIUM',
    'DETAIL FINE',
  ]);
  assert.deepEqual(detail.map(option => option.labelKey), [
    'bim.viewbar.detail.coarse',
    'bim.viewbar.detail.medium',
    'bim.viewbar.detail.fine',
  ]);

  const style = visualStyleOptions();
  assert.deepEqual(style.map(option => option.token), ['WIREFRAME', 'SHADED', 'XRAY']);
  assert.deepEqual(style.map(option => option.command), [
    'VSCURRENT WIREFRAME',
    'VSCURRENT SHADED',
    'VSCURRENT XRAY',
  ]);
  assert.deepEqual(style.map(option => option.labelKey), [
    'view.gallery.visual_styles.wireframe',
    'view.gallery.visual_styles.shaded',
    'view.gallery.visual_styles.xray',
  ]);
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

function assertVisible(style, selector) {
  assert.notEqual(style.display, 'none', `${selector} must not be display:none`);
  assert.notEqual(style.visibility, 'hidden', `${selector} must not be hidden`);
  if (style.opacity !== undefined) {
    assert.ok(Number(style.opacity) > 0, `${selector} must stay visible`);
  }
  if (style.color !== undefined) {
    assert.notEqual(style.color, 'transparent', `${selector} text must be visible`);
  }
}

test('the bar wraps instead of overflowing and every control keeps its hit target', async () => {
  const css = await readModule('domains/bim/viewbar.css');
  const bar = declarations(css, ':root[data-domain="bim"] .bim-viewbar');
  assert.equal(bar.display, 'inline-flex');
  assert.equal(bar['flex-wrap'], 'wrap');
  assert.equal(bar['max-width'], 'calc(100% - 20px)');
  assert.equal(bar['min-width'], undefined);

  const group = declarations(css, ':root[data-domain="bim"] .bim-viewbar__group');
  assert.equal(group['flex'], '0 0 auto');
  assert.equal(group['max-width'], '100%');
  assert.equal(group['min-width'], '0');

  const button = declarations(css, ':root[data-domain="bim"] .bim-viewbar__button');
  assert.ok(parseFloat(button.width) >= 22, 'button width >= 22px');
  assert.ok(parseFloat(button.height) >= 22, 'button height >= 22px');
  assert.equal(button['flex'], '0 0 auto');

  for (const selector of [
    ':root[data-domain="bim"] .bim-viewbar__scale-select',
    ':root[data-domain="bim"] .bim-viewbar__detail-select',
    ':root[data-domain="bim"] .bim-viewbar__style-select',
  ]) {
    const select = declarations(css, selector);
    assert.ok(parseFloat(select.height) >= 22, `${selector} height >= 22px`);
    assert.equal(select['min-width'], '0', `${selector} can shrink inside the wrapping bar`);
    assert.ok(parseFloat(select['max-width']) >= 14, `${selector} max-width fits localized labels`);
  }
  // Localized Chinese labels and "Wireframe"/"X-Ray" must not be clipped at 10ch.
  assert.equal(declarations(css, ':root[data-domain="bim"] .bim-viewbar__detail-select')['max-width'], '16ch');
  assert.equal(declarations(css, ':root[data-domain="bim"] .bim-viewbar__style-select')['max-width'], '16ch');
  assert.equal(declarations(css, ':root[data-domain="bim"] .bim-viewbar__scale-select')['max-width'], '14ch');

  const cut = declarations(css, ':root[data-domain="bim"] .bim-viewbar__cut');
  assert.ok(parseFloat(cut.height) >= 22, 'cut input height >= 22px');

  // Pending/error text and readouts stay visible and can shrink with ellipsis.
  for (const selector of [
    ':root[data-domain="bim"] .bim-viewbar__note',
    ':root[data-domain="bim"] .bim-viewbar__readout',
    ':root[data-domain="bim"] .bim-viewbar__scale-readout',
  ]) {
    const style = declarations(css, selector);
    assertVisible(style, selector);
    assert.equal(style['min-width'], '0', `${selector} can shrink`);
    assert.equal(style['white-space'], 'nowrap', `${selector} stays on one line`);
  }
  assert.equal(declarations(css, ':root[data-domain="bim"] .bim-viewbar__note')['max-width'], '32ch');

  const pendingButton = declarations(css, ':root[data-domain="bim"] .bim-viewbar__button.is-pending');
  assert.equal(pendingButton['border-style'], 'dashed');
  assert.ok(Number(pendingButton.opacity) > 0, 'pending button stays visible');

  // Every stylesheet rule remains scoped to the BIM profile.
  const all = rules(css);
  assert.ok(all.length > 0);
  for (const entry of all) {
    assert.ok(
      entry.selector.startsWith(':root[data-domain="bim"]'),
      `rule escaped the BIM scope: ${entry.selector}`,
    );
  }
});

test('every label, title and aria reference is an existing catalog key', async () => {
  const catalogs = {
    'zh-CN': await readCatalog('zh-CN'),
    en: await readCatalog('en'),
  };
  const keys = new Set();
  const states = [
    BASE,
    { ...BASE, scale: undefined },
    { ...BASE, scale: { scales: [] } },
    { ...BASE, scale: { scales: SCALES } },
    { ...BASE, detailLevel: 'ultra', visualStyle: 'SKETCHY' },
    {
      ...BASE,
      visualStyle: null,
      detailLevel: null,
      shadows: { phase: 'error', enabled: null },
      documentOpen: false,
    },
    { ...BASE, shadows: { phase: 'loading', enabled: null } },
  ];
  for (const state of states) {
    for (const item of viewBarItems(state)) {
      keys.add(item.labelKey);
      if (item.pendingKey !== null) keys.add(item.pendingKey);
      if (item.hintKey !== null) keys.add(item.hintKey);
    }
  }
  for (const option of [...detailOptions(), ...visualStyleOptions()]) {
    keys.add(option.labelKey);
  }

  // Every literal key in the component/model (comments removed) must exist too.
  const keyLiteral = /['"]([a-z][A-Za-z0-9_]*(?:\.[A-Za-z0-9_]+)+)['"]/g;
  const stripCodeComments = source => source
    .replace(/\/\*[\s\S]*?\*\//g, '')
    .replace(/^\s*\/\/.*$/gm, '');
  for (const name of ['domains/bim/ViewControlBar.tsx', 'domains/bim/viewbar-model.ts']) {
    const source = stripCodeComments(await readModule(name));
    for (const match of source.matchAll(keyLiteral)) keys.add(match[1]);
  }

  assert.ok(keys.size > 0);
  for (const locale of ['zh-CN', 'en']) {
    const catalog = catalogs[locale];
    for (const key of keys) {
      assert.equal(typeof catalog[key], 'string', `${locale} missing catalog key ${key}`);
      assert.ok(catalog[key].trim().length > 0, `${locale} empty catalog key ${key}`);
    }
  }
});

test('the component carries accessible names, tooltips and honest pending markup', async () => {
  const component = await readModule('domains/bim/ViewControlBar.tsx');
  assert.match(component, /role="toolbar"/);
  assert.match(component, /aria-label=\{t\('bim\.viewbar\.label'\)\}/);

  // The shared button renderer names every icon button and keeps pending rows disabled.
  const renderButton = component.slice(
    component.indexOf('const renderButton'),
    component.indexOf('const renderScale'),
  );
  assert.match(renderButton, /title=\{title\}/);
  assert.match(renderButton, /aria-label=\{label\}/);
  assert.match(renderButton, /disabled=\{viewBarDisabledReason\(item, shell\.canCommand\) !== null\}/);
  assert.match(renderButton, /data-pending=\{pending \? 'true' : undefined\}/);
  assert.match(renderButton, /item\.action !== null/);
  assert.match(renderButton, /shell\.runAction\(item\.action\)/);
  assert.match(renderButton, /item\.command !== null/);
  assert.match(renderButton, /shell\.runCommand\(item\.command\)/);
  assert.doesNotMatch(renderButton, /\binvoke\(/);
  // Pending rows use the pending sentence as their tooltip/accessible name;
  // live rows use their label, or the crop panel hint when one exists.
  assert.match(component, /item\.pendingKey === null \? t\(item\.labelKey\) : t\(item\.pendingKey\)/);
  assert.match(component, /item\.pendingKey === null && item\.hintKey !== null \? t\(item\.hintKey\) : pendingLabel\(item\)/);

  // Each select has an accessible name, tooltip, controlled host value and disabled gate.
  for (const select of ['scale', 'detail', 'style']) {
    const className = select === 'scale'
      ? 'bim-viewbar__scale-select'
      : select === 'detail'
        ? 'bim-viewbar__detail-select'
        : 'bim-viewbar__style-select';
    let index = component.indexOf(`className="${className}"`);
    if (index < 0) index = component.indexOf(`'bim-viewbar__${className.split('__')[1]}'`);
    assert.ok(index >= 0, `missing select ${className}`);
    const block = component.slice(index, index + 900);
    assert.match(block, /aria-label=/, `${select} select aria-label`);
    assert.match(block, /title=/, `${select} select title`);
    assert.match(block, /value=\{/, `${select} select controlled value`);
    assert.match(block, /disabled=\{/, `${select} select disabled gate`);
  }
  assert.match(component, /aria-label=\{t\('status\.annotation_scale\.select'\)\}/);
  assert.match(component, /title=\{t\('status\.annotation_scale\.title'\)\}/);
  assert.match(component, /aria-label=\{t\('bim\.viewbar\.detail'\)\}/);
  assert.match(component, /aria-label=\{t\('view\.gallery\.visual_styles'\)\}/);
  assert.match(component, /title=\{t\('draw\.kind\.vscurrent'\)\}/);
  assert.match(component, /<option[\s\S]{0,80}value=\{choice\.name\}/);
  assert.match(component, /<option[\s\S]{0,80}value=\{choice\.token\}/);

  // The cut field and clear button name themselves and carry the pending hint.
  assert.match(component, /title=\{cutTitle\}/);
  assert.match(component, /aria-label=\{t\('bim\.viewbar\.cut'\)\}/);
  assert.match(component, /const cutTitle = cutEnabled \? t\('bim\.viewbar\.cut\.hint'\) : t\('bim\.viewbar\.cut\.pending'\)/);

  // Pending visual style names its reason, not the generic control label.
  assert.match(component, /const pendingTitle = t\('bim\.viewbar\.visual_style\.unreadable'\)/);
  assert.match(component, /title=\{pendingTitle\}/);
  assert.match(component, /aria-label=\{pendingTitle\}/);

  // The component renders no hard-coded copy, no brand and no IPC of its own.
  assert.doesNotMatch(component, /\binvoke\(/);
  assert.doesNotMatch(component, /[\u4e00-\u9fff]/);
  assert.doesNotMatch(component, /revit|autodesk|autocad/i);
});

test('the shadows control marks pending/error honestly in markup and accessibility', async () => {
  const component = await readModule('domains/bim/ViewControlBar.tsx');
  // Only the ready state exposes a pressed value; loading/error leave it unset.
  assert.match(
    component,
    /aria-pressed=\{shadows\.phase === 'ready' && shadows\.enabled !== null \? shadows\.enabled : undefined\}/,
  );
  // The pending state gets the same dashed treatment and data marker as other rows.
  assert.match(component, /shadowPending \? 'is-pending' : ''/);
  assert.match(component, /data-pending=\{shadowPending \? 'true' : undefined\}/);
  assert.match(component, /const shadowPending = shadowItem\.pendingKey !== null/);
  // Loading is a polite status; a read failure is an assertive alert.
  assert.match(component, /role=\{shadows\.phase === 'error' \? 'alert' : 'status'\}/);
  assert.match(component, /shadowNote !== '' \? shadowNote : t\('draw\.kind\.shadows'\)/);
  assert.match(component, /const shadowNote = shadows\.phase === 'error'/);
  assert.match(component, /t\('bim\.viewbar\.shadows\.error', \{ reason: shadows\.reason \}\)/);
  assert.match(component, /t\('bim\.viewbar\.shadows\.loading'\)/);
  // No toggle is dispatched without a real command line.
  assert.match(component, /const line = shadowsToggleCommand\(shadows\)/);
  assert.match(component, /if \(line !== null\)/);
  // The error state is visually distinct but still visible.
  assert.match(component, /shadows\.phase === 'error' \? 'is-error' : ''/);
  assert.doesNotMatch(component, /'SHADOWS /);
});

test('the component, model and stylesheet carry no CJK, brand or developer note', async () => {
  for (const name of [
    'domains/bim/ViewControlBar.tsx',
    'domains/bim/viewbar-model.ts',
    'domains/bim/viewbar.css',
  ]) {
    const source = await readModule(name);
    assert.doesNotMatch(source, /[\u4e00-\u9fff]/, `${name} has hard-coded CJK`);
    assert.doesNotMatch(source, /revit|autodesk|autocad/i, `${name} names a product`);
    assert.doesNotMatch(source, /\b(TODO|FIXME|HACK|XXX)\b/, `${name} carries a developer note`);
  }
  // The model stays pure and does not import host/IPC modules.
  const model = await readModule('domains/bim/viewbar-model.ts');
  assert.doesNotMatch(model, /\binvoke\(|@tauri-apps|cad_command/);
});

test('the component gates itself on the BIM desktop carrier and the plan mode cut', async () => {
  const component = await readModule('domains/bim/ViewControlBar.tsx');
  // No document / start page / compact layout: the bar is absent, not a fake row.
  assert.match(component, /const active = rendered === 'bim' && !shell\.mobile && shell\.documentVisible/);
  assert.match(component, /if \(!active\) return null;/);
  assert.match(component, /documentOpen: shell\.documentOpen/);
  // The plan cut height is 2D-only and additionally gated by the real command.
  assert.match(component, /const planMode = shell\.status\?\.view\?\.mode === '2d'/);
  assert.match(component, /const cutEnabled = planMode && shell\.canCommand\('VIEWRANGE'\)/);
  assert.match(component, /disabled=\{!cutEnabled \|\| cut === null\}/);
  assert.match(component, /if \(!cutEnabled\) return;/);
});
