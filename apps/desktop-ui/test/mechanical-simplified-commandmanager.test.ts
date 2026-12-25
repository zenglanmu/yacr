// Mechanical Simplified Interface: the CommandManager subset (round 41).
//
// The reference Simplified Interface shows a Basic Modeling Tools first tab
// with six large buttons with text, followed by the ordinary Features, Sketch
// and Evaluate tabs. This build adds no command, action, IPC, storage key or
// stylesheet: the Basic tab reuses the real SKETCH/LINE/RECTANG/CIRCLE/POLYGON/
// ARC commands and their existing catalog labels, and the other three tabs are
// the exact registered tab objects. The chrome selects the subset only for the
// mechanical profile while the existing Simplified Interface store is on; the
// CommandManager display store (hidden/order/compact) is untouched.
import test, { afterEach, beforeEach } from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { readCatalog, readModule } from './helpers.ts';
import {
  MECHANICAL_RIBBON_TABS,
  MECHANICAL_SIMPLIFIED_RIBBON_TABS,
} from '../src/domains/mechanical/ribbon.ts';
import { MECHANICAL_MENU } from '../src/domains/mechanical/menu.ts';
import { MECHANICAL_HELP_ENTRIES } from '../src/domains/mechanical/mechanical-help.ts';
import { COMMAND_CATALOG } from '../src/commands/catalog.ts';
import { commandOwnerDomains } from '../src/commands/command-domains.ts';
import {
  resetRibbonDisplayState,
  ribbonDisplaySnapshot,
  setHiddenIds,
  setTabOrder,
  subscribeRibbonDisplay,
} from '../src/domains/ui/ribbon-display-store.ts';
import { orderedRibbonTabs } from '../src/domains/ui/ribbon-tab-order.ts';
import { visibleRibbonTabs } from '../src/domains/ui/ribbon-tab-visibility.ts';
import {
  resetSimplifiedInterfaceState,
  setSimplifiedInterface,
  simplifiedInterfaceEnabled,
  subscribeSimplifiedInterface,
} from '../src/domains/mechanical/simplified-interface-store.ts';

const RIBBON = 'domains/mechanical/ribbon.ts';
const CHROME = 'domains/chrome.tsx';
const BAND = 'domains/ui/DomainRibbonBand.tsx';
const DIALOG = 'domains/ui/CommandManagerCustomizeDialog.tsx';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');

const SIMPLIFIED_IDS = [
  'mechanical.basic_modeling_tools',
  'mechanical.features',
  'mechanical.sketch',
  'mechanical.evaluate',
];
const SIMPLIFIED_LABEL_KEYS = [
  'mechanical.tab.basic_modeling_tools',
  'mechanical.tab.features',
  'mechanical.tab.sketch',
  'mechanical.tab.evaluate',
];
const BASIC_COMMANDS = [
  ['SKETCH', 'draw.kind.sketch', 'spline'],
  ['LINE', 'draw.kind.line', 'line'],
  ['RECTANG', 'draw.kind.rectang', 'rectang'],
  ['CIRCLE', 'draw.kind.circle', 'circle'],
  ['POLYGON', 'draw.kind.polygon', 'polygon'],
  ['ARC', 'draw.kind.arc', 'arc'],
];

function physicalLines(text: string): number {
  return text.endsWith('\n') ? text.slice(0, -1).split('\n').length : text.split('\n').length;
}

function basicTab() {
  const tab = MECHANICAL_SIMPLIFIED_RIBBON_TABS.find(entry => entry.id === 'mechanical.basic_modeling_tools');
  assert.ok(tab, 'the Basic Modeling Tools tab exists');
  return tab;
}

beforeEach(() => {
  resetRibbonDisplayState();
  resetSimplifiedInterfaceState();
});

afterEach(() => {
  resetRibbonDisplayState();
  resetSimplifiedInterfaceState();
});

test('the simplified CommandManager has four reference tabs and reuses the real Features/Sketch/Evaluate tabs', () => {
  assert.equal(Object.isFrozen(MECHANICAL_SIMPLIFIED_RIBBON_TABS), true, 'the simplified tab list is frozen');
  assert.deepEqual(MECHANICAL_SIMPLIFIED_RIBBON_TABS.map(tab => tab.id), SIMPLIFIED_IDS);
  assert.deepEqual(MECHANICAL_SIMPLIFIED_RIBBON_TABS.map(tab => tab.labelKey), SIMPLIFIED_LABEL_KEYS);
  assert.equal(MECHANICAL_SIMPLIFIED_RIBBON_TABS.every(tab => Object.isFrozen(tab)), true);
  assert.equal(MECHANICAL_SIMPLIFIED_RIBBON_TABS[0].accent, undefined, 'Basic Modeling Tools is not an accented File tab');
  assert.equal(
    MECHANICAL_SIMPLIFIED_RIBBON_TABS.find(tab => !tab.accent)?.id,
    'mechanical.basic_modeling_tools',
    'the band opens on the first non-accented tab: Basic Modeling Tools',
  );
  for (const id of ['mechanical.features', 'mechanical.sketch', 'mechanical.evaluate']) {
    const full = MECHANICAL_RIBBON_TABS.find(tab => tab.id === id);
    const simplified = MECHANICAL_SIMPLIFIED_RIBBON_TABS.find(tab => tab.id === id);
    assert.ok(full, `${id} is a registered full tab`);
    assert.equal(simplified, full, `${id} reuses the exact registered tab object`);
  }
  assert.equal(MECHANICAL_RIBBON_TABS.length, 7, 'the normal CommandManager keeps its seven tabs');
  assert.deepEqual(
    MECHANICAL_RIBBON_TABS.map(tab => tab.id),
    [
      'mechanical.features',
      'mechanical.sketch',
      'mechanical.assembly',
      'mechanical.drawing',
      'mechanical.evaluate',
      'mechanical.view',
      'mechanical.options',
    ],
    'the off-state tabs keep their reference order',
  );
  assert.equal(zh['mechanical.tab.basic_modeling_tools'], '基本建模工具');
  assert.equal(en['mechanical.tab.basic_modeling_tools'], 'Basic Modeling Tools');
  assert.deepEqual(Object.keys(zh).sort(), Object.keys(en).sort(), 'both catalogs keep the same key set');
});

test('Basic Modeling Tools owns one panel with the six real large text buttons', () => {
  const tab = basicTab();
  assert.equal(tab.panels.length, 1, 'Basic Modeling Tools has one panel');
  const panel = tab.panels[0];
  assert.equal(panel.titleKey, 'mechanical.tab.basic_modeling_tools', 'the panel title reuses the tab key');
  assert.equal(Object.isFrozen(panel), true);
  assert.equal(Object.isFrozen(panel.items), true);
  assert.equal(panel.items.length, 6, 'exactly the six reference buttons');
  assert.deepEqual(
    panel.items.map(item => ({
      command: item.command,
      labelKey: item.labelKey,
      icon: item.icon,
      large: item.large,
      action: item.action,
      pendingKey: item.pendingKey,
      standardView: item.standardView,
      viewPreset: item.viewPreset,
      variants: item.variants,
    })),
    BASIC_COMMANDS.map(([command, labelKey, icon]) => ({
      command,
      labelKey,
      icon,
      large: true,
      action: undefined,
      pendingKey: undefined,
      standardView: undefined,
      viewPreset: undefined,
      variants: undefined,
    })),
    'each button is one real command with large text, no action/pending/variants',
  );
  assert.equal(new Set(panel.items.map(item => item.id)).size, 6, 'the six row ids are distinct');
  for (const [command, labelKey, icon] of BASIC_COMMANDS) {
    const catalogRow = COMMAND_CATALOG.find(entry => entry.id === command);
    assert.ok(catalogRow, `${command} is a real command in the shared catalog`);
    assert.equal(catalogRow.labelKey, labelKey, `${command} reuses its catalog label key`);
    assert.equal(catalogRow.icon, icon, `${command} reuses its catalog glyph`);
    const owners = commandOwnerDomains(command);
    assert.ok(
      owners.length === 0 || owners.includes('mechanical'),
      `${command} is admitted in the mechanical domain`,
    );
  }
});

test('the reference names reuse existing labels and the Help Center adds only the simplified SKETCH row', () => {
  const keys = new Set<string>();
  for (const tab of MECHANICAL_SIMPLIFIED_RIBBON_TABS) {
    keys.add(tab.labelKey);
    for (const panel of tab.panels) {
      keys.add(panel.titleKey);
      for (const item of panel.items) keys.add(item.labelKey);
    }
  }
  for (const key of keys) {
    assert.ok(zh[key], `zh-CN resolves ${key}`);
    assert.ok(en[key], `en resolves ${key}`);
  }
  const basic = basicTab();
  assert.deepEqual(
    basic.panels[0].items.map(item => item.labelKey),
    BASIC_COMMANDS.map(([, labelKey]) => labelKey),
    'the six buttons use the existing draw.kind labels',
  );
  assert.equal(zh['draw.kind.rectang'], '矩形', 'the reference Corner Rectangle reuses the Rectangle label');
  assert.equal(en['draw.kind.rectang'], 'Rectangle');
  assert.equal(zh['draw.kind.arc'], '圆弧', 'the reference Centerpoint Arc reuses the Arc label');
  assert.equal(en['draw.kind.arc'], 'Arc');
  assert.equal(zh['draw.kind.sketch'], '草图（SKETCH）');
  assert.equal(en['draw.kind.sketch'], 'Sketch (SKETCH)');

  const normalTabKeys = new Set(MECHANICAL_RIBBON_TABS.map(tab => tab.labelKey));
  assert.deepEqual(
    MECHANICAL_SIMPLIFIED_RIBBON_TABS.map(tab => tab.labelKey).filter(key => !normalTabKeys.has(key)),
    ['mechanical.tab.basic_modeling_tools'],
    'the only new tab-title key is Basic Modeling Tools',
  );
  const normalKeys = new Set<string>();
  for (const tab of [...MECHANICAL_RIBBON_TABS, ...MECHANICAL_MENU]) {
    normalKeys.add(tab.labelKey);
    for (const panel of tab.panels) {
      normalKeys.add(panel.titleKey);
      for (const item of panel.items) normalKeys.add(item.labelKey);
    }
  }
  assert.equal(
    normalKeys.has('draw.kind.sketch'),
    false,
    'draw.kind.sketch is an existing catalog key, not an added normal-ribbon row',
  );

  assert.equal(MECHANICAL_HELP_ENTRIES.length, 156, 'the Help Center keeps the real SKETCH and menu TOOLBAR rows');
  const sketchHelp = MECHANICAL_HELP_ENTRIES.find(
    entry => entry.kind === 'command' && entry.command === 'SKETCH',
  );
  assert.ok(sketchHelp, 'the simplified Basic SKETCH command is a real Help Center row');
  assert.equal(sketchHelp.id, 'mechanical.basic.sketch');
  assert.equal(sketchHelp.labelKey, 'draw.kind.sketch');
  assert.equal(sketchHelp.category, 'mechanical.tab.basic_modeling_tools');
  assert.equal(
    MECHANICAL_HELP_ENTRIES.filter(entry => entry.kind === 'command' && entry.command === 'SKETCH').length,
    1,
    'the simplified-only SKETCH row appears once',
  );
  assert.equal(
    MECHANICAL_MENU.some(tab => tab.panels.some(panel => panel.items.some(item => item.command === 'SKETCH'))),
    false,
    'the menu gains no SKETCH row from this subset',
  );
});

test('the simplified tabs keep the shared hidden and order semantics without resetting the display store', () => {
  assert.deepEqual(
    orderedRibbonTabs(MECHANICAL_SIMPLIFIED_RIBBON_TABS, []).map(tab => tab.id),
    SIMPLIFIED_IDS,
    'an empty order uses registration order',
  );
  assert.deepEqual(
    orderedRibbonTabs(
      MECHANICAL_SIMPLIFIED_RIBBON_TABS,
      MECHANICAL_RIBBON_TABS.map(tab => tab.id),
    ).map(tab => tab.id),
    ['mechanical.features', 'mechanical.sketch', 'mechanical.evaluate', 'mechanical.basic_modeling_tools'],
    'known saved ids keep their order and the unlisted Basic tab is appended',
  );
  assert.deepEqual(
    orderedRibbonTabs(
      MECHANICAL_SIMPLIFIED_RIBBON_TABS,
      ['mechanical.evaluate', 'mechanical.options', 'mechanical.sketch'],
    ).map(tab => tab.id),
    ['mechanical.evaluate', 'mechanical.sketch', 'mechanical.basic_modeling_tools', 'mechanical.features'],
    'unknown full-tab ids are ignored and the unlisted Basic tab is appended in registration order',
  );
  const hidden = new Set([
    'mechanical.features',
    'mechanical.options',
    'mechanical.assembly',
  ]);
  assert.deepEqual(
    visibleRibbonTabs(MECHANICAL_SIMPLIFIED_RIBBON_TABS, hidden).map(tab => tab.id),
    ['mechanical.basic_modeling_tools', 'mechanical.sketch', 'mechanical.evaluate'],
    'hidden full-tab ids hide only the shared tabs; unknown ids have no effect',
  );
  assert.deepEqual(
    [...hidden],
    ['mechanical.features', 'mechanical.options', 'mechanical.assembly'],
    'the hidden set is not mutated',
  );
  assert.deepEqual(
    visibleRibbonTabs(
      MECHANICAL_SIMPLIFIED_RIBBON_TABS,
      new Set(['mechanical.basic_modeling_tools']),
    ).map(tab => tab.id),
    ['mechanical.features', 'mechanical.sketch', 'mechanical.evaluate'],
    'the Basic tab is hidden through the same helper when its id is hidden',
  );

  setHiddenIds(new Set(['mechanical.features']));
  setTabOrder([
    'mechanical.evaluate',
    'mechanical.sketch',
    'mechanical.features',
    'mechanical.basic_modeling_tools',
  ]);
  const before = ribbonDisplaySnapshot();
  let ribbonNotifications = 0;
  const unsubscribeDisplay = subscribeRibbonDisplay(() => { ribbonNotifications += 1; });
  let simplifiedNotifications = 0;
  const unsubscribeSimplified = subscribeSimplifiedInterface(() => { simplifiedNotifications += 1; });
  try {
    setSimplifiedInterface(true);
    assert.equal(simplifiedInterfaceEnabled(), true);
    assert.equal(simplifiedNotifications, 1, 'the simplified store notifies its subscribers once');
    assert.equal(ribbonDisplaySnapshot(), before, 'turning simplified on leaves the display store snapshot untouched');
    assert.equal(ribbonNotifications, 0, 'turning simplified on publishes no display-store change');
    assert.deepEqual(
      orderedRibbonTabs(MECHANICAL_SIMPLIFIED_RIBBON_TABS, ribbonDisplaySnapshot().order).map(tab => tab.id),
      ['mechanical.evaluate', 'mechanical.sketch', 'mechanical.features', 'mechanical.basic_modeling_tools'],
      'the simplified render reads the same saved order',
    );
    assert.deepEqual(
      visibleRibbonTabs(
        orderedRibbonTabs(MECHANICAL_SIMPLIFIED_RIBBON_TABS, ribbonDisplaySnapshot().order),
        ribbonDisplaySnapshot().hiddenIds,
      ).map(tab => tab.id),
      ['mechanical.evaluate', 'mechanical.sketch', 'mechanical.basic_modeling_tools'],
      'the simplified render layers the same hidden set on top of the saved order',
    );

    setSimplifiedInterface(false);
    assert.equal(simplifiedNotifications, 2, 'turning simplified off notifies once');
    assert.equal(ribbonDisplaySnapshot(), before, 'turning simplified off leaves the display store snapshot untouched');
    assert.equal(ribbonNotifications, 0, 'turning simplified off publishes no display-store change');
    assert.deepEqual(
      orderedRibbonTabs(MECHANICAL_RIBBON_TABS, ribbonDisplaySnapshot().order).map(tab => tab.id),
      [
        'mechanical.evaluate',
        'mechanical.sketch',
        'mechanical.features',
        'mechanical.assembly',
        'mechanical.drawing',
        'mechanical.view',
        'mechanical.options',
      ],
      'turning simplified off returns the original seven tabs with the same saved order (Basic ignored)',
    );
  } finally {
    unsubscribeSimplified();
    unsubscribeDisplay();
  }
});

test('the mechanical chrome selects the simplified tabs only while the mode is on and keeps the original tabs otherwise', async () => {
  const chrome = await readModule(CHROME);
  assert.ok(
    chrome.includes("import { MECHANICAL_SIMPLIFIED_RIBBON_TABS } from './mechanical/ribbon.ts';"),
    'the chrome imports the simplified tab subset',
  );
  assert.match(
    chrome,
    /import \{[\s\S]*?\bsimplifiedInterfaceEnabled\b[\s\S]*?\bsubscribeSimplifiedInterface\b[\s\S]*?\} from '\.\/mechanical\/simplified-interface-store\.ts';/,
    'the chrome imports the boolean selector and the subscription',
  );
  assert.ok(chrome.includes("import React, { useSyncExternalStore } from 'react';"));
  assert.ok(chrome.includes('const NO_SIMPLIFIED_SUBSCRIBE = () => () => undefined;'));
  assert.ok(chrome.includes('const NO_SIMPLIFIED_ENABLED = () => false;'));
  assert.ok(chrome.includes("const mechanical = domain === 'mechanical';"));
  assert.ok(chrome.includes('const simplified = useSyncExternalStore('));
  assert.ok(chrome.includes('mechanical ? subscribeSimplifiedInterface : NO_SIMPLIFIED_SUBSCRIBE'));
  assert.ok(chrome.includes('mechanical ? simplifiedInterfaceEnabled : NO_SIMPLIFIED_ENABLED'));
  assert.equal(chrome.includes('simplifiedInterfaceSnapshot'), false, 'the object snapshot is not used as a boolean');
  const hookAt = chrome.indexOf('const simplified = useSyncExternalStore(');
  const viewerAt = chrome.indexOf('if (shell.viewerMode) return null;');
  const surfaceAt = chrome.indexOf("if (profile.surface === 'menu')");
  assert.ok(
    hookAt > 0 && hookAt < viewerAt && viewerAt < surfaceAt,
    'the store hook is unconditional and runs before the viewer/surface returns',
  );
  assert.ok(chrome.includes("const registered = domain === 'bim' && layout.ribbon"));
  assert.ok(chrome.includes('? withBimContextualTab(layout.ribbon, shell.status?.selection)'));
  assert.ok(chrome.includes(': layout.ribbon;'));
  assert.ok(
    chrome.includes('const tabs = mechanical && simplified ? MECHANICAL_SIMPLIFIED_RIBBON_TABS : registered;'),
    'mechanical+simplified selects the subset; every other case keeps the registered tabs',
  );
  assert.ok(chrome.includes("const tabsPosition = domain === 'mechanical' ? 'below' : 'above';"));
  assert.ok(
    chrome.includes("const bandKey = domain === 'mechanical' && simplified ? 'mechanical-simplified-band' : 'mechanical-band';"),
    'the band key changes only for mechanical+simplified; every other case keeps the stable key',
  );
  assert.ok(
    chrome.includes('<DomainRibbonBand key={bandKey} tabs={tabs} tabsPosition={tabsPosition} />'),
    'the band remounts when the mechanical Simplified Interface mode changes',
  );
  assert.equal((chrome.match(/tabsPosition=/g) ?? []).length, 1, 'one band call site');
  for (const writer of [
    'setSimplifiedInterface',
    'toggleSimplifiedInterface',
    'resetSimplifiedInterfaceState',
    'hydrateSimplifiedInterface',
  ]) {
    assert.equal(chrome.includes(writer), false, `the chrome must not call ${writer}`);
  }
  assert.ok(chrome.includes('return <Ribbon />;'), 'the drafting ribbon path is untouched');
});

test('the band and Customize dialog keep the shared display store and add no simplified branch', async () => {
  const dialog = await readModule(DIALOG);
  assert.equal(dialog.includes('simplified'), false, 'the Customize dialog has no Simplified Interface branch');
  assert.equal(dialog.includes('MECHANICAL_SIMPLIFIED_RIBBON_TABS'), false);
  assert.equal(dialog.includes('MECHANICAL_RIBBON_TABS'), false, 'the dialog lists the tabs it receives, not a hardcoded set');
  const band = await readModule(BAND);
  assert.ok(band.includes('const ribbonDisplay = useSyncExternalStore(subscribeRibbonDisplay, ribbonDisplaySnapshot, ribbonDisplaySnapshot);'));
  assert.ok(band.includes('<CommandManagerCustomizeDialog tabs={tabs} onClose={() => setCustomizeOpen(false)} />'));
  assert.equal(band.includes('simplified-interface-store'), false, 'the band reads the tabs prop and its display store only');
  const ribbon = await readModule(RIBBON);
  // The source comment may name the shared store module; only real code
  // imports/references count, so drop comments before the store check.
  const ribbonCode = ribbon
    .replace(/\/\*[\s\S]*?\*\//g, '')
    .replace(/\/\/[^\n]*/g, '');
  assert.equal(ribbonCode.includes('simplified-interface-store'), false);
  assert.equal(
    ribbonCode.includes('ribbon-display-store'),
    false,
    'ribbon.ts has no real import/reference to the shared display store',
  );
});

test('the simplified subset adds no command, IPC, storage key or stylesheet and stays under the line gate', async () => {
  const ribbon = await readModule(RIBBON);
  const chrome = await readModule(CHROME);
  for (const [label, text] of [['ribbon.ts', ribbon], ['chrome.tsx', chrome]]) {
    for (const banned of [
      'invoke(',
      '@tauri-apps',
      'queueCadCommand',
      'cad_command',
      'localStorage',
      'sessionStorage',
      'indexedDB',
      'fetch(',
      'document.cookie',
      'yacr.',
    ]) {
      assert.equal(text.includes(banned), false, `${label} must not add ${banned}`);
    }
    assert.equal(/[\u3400-\u9fff\uf900-\ufaff]/.test(text), false, `${label}: no hardcoded CJK`);
    assert.equal(text.includes('.css'), false, `${label} adds no stylesheet reference`);
    assert.ok(physicalLines(text) <= 1000, `${label} has ${physicalLines(text)} lines`);
  }
  assert.equal(ribbon.includes("from '../commands/"), false, 'ribbon data imports no command/router module');
  for (const [command] of BASIC_COMMANDS) {
    assert.ok(
      COMMAND_CATALOG.some(entry => entry.id === command),
      `${command} is pre-existing in the shared catalog, not a new command`,
    );
  }
  const suite = await readFile(new URL(import.meta.url), 'utf8');
  assert.ok(physicalLines(suite) <= 1000, `this suite has ${physicalLines(suite)} lines`);
});
