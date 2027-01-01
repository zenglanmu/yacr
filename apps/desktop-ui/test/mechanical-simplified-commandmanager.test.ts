// Mechanical Simplified Interface: the CommandManager subset (round 41, plus
// the round-96 document kinds).
//
// The reference Simplified Interface shows a Basic Modeling Tools first tab
// with six large buttons with text, followed by the ordinary Features, Sketch
// and Evaluate tabs. This build adds no command, action, IPC, storage key or
// stylesheet: the Basic tab reuses the real SKETCH/LINE/RECTANG/CIRCLE/POLYGON/
// ARC commands and their existing catalog labels, and the other three tabs are
// the exact registered tab objects. The part context keeps that set; the
// assembly and drawing contexts lead with Basic Assembly Tools / Basic Drawing
// Tools, whose six rows reuse existing Assembly/Drawing tab commands, actions,
// labels and glyphs. The chrome selects the set from the host-derived
// `cad_status.documentKind` only for the mechanical profile while the existing
// Simplified Interface store is on (absent/unknown values fall back to part);
// the CommandManager display store (hidden/order/compact) is untouched.
import test, { afterEach, beforeEach } from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { readCatalog, readModule } from './helpers.ts';
import {
  MECHANICAL_RIBBON_TABS_BY_KIND,
  MECHANICAL_RIBBON_TABS,
  MECHANICAL_SIMPLIFIED_RIBBON_TABS,
  MECHANICAL_SIMPLIFIED_RIBBON_TABS_BY_KIND,
  mechanicalDocumentKind,
} from '../src/domains/mechanical/ribbon.ts';
import { MECHANICAL_MENU } from '../src/domains/mechanical/menu.ts';
import { MECHANICAL_HELP_ENTRIES } from '../src/domains/mechanical/mechanical-help.ts';
import { COMMAND_CATALOG } from '../src/commands/catalog.ts';
import { commandOwnerDomains } from '../src/commands/command-domains.ts';
import { SHELL_ACTIONS } from '../src/ribbon/actions.ts';
import type { RibbonItem, RibbonTab } from '../src/ribbon/ribbon-model.ts';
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
import { ASSEMBLY_SIMPLIFIED_IDS, ASSEMBLY_SIMPLIFIED_LABEL_KEYS, BAND, BASIC_ASSEMBLY_ROWS, BASIC_COMMANDS, BASIC_DRAWING_ROWS, CHROME, DIALOG, DRAWING_SIMPLIFIED_IDS, DRAWING_SIMPLIFIED_LABEL_KEYS, RIBBON, SIMPLIFIED_IDS, SIMPLIFIED_LABEL_KEYS, basicTab, en, panelItems, physicalLines, simplifiedTabs, zh } from "./document-kind.ts";
import type { BasicRowSpec } from "./document-kind.ts";

test('the chrome-facing kind mapping falls back to the part set for absent or unknown tokens', () => {
  assert.equal(mechanicalDocumentKind('part'), 'part');
  assert.equal(mechanicalDocumentKind('assembly'), 'assembly');
  assert.equal(mechanicalDocumentKind('drawing'), 'drawing');
  for (const value of [undefined, null, '', 'sheet', 'PART', 'Assembly', 1, {}, []]) {
    assert.equal(
      mechanicalDocumentKind(value),
      'part',
      `${String(value)} falls back to the part tab set`,
    );
  }
  assert.equal(
    MECHANICAL_SIMPLIFIED_RIBBON_TABS_BY_KIND[mechanicalDocumentKind('drawing')],
    MECHANICAL_SIMPLIFIED_RIBBON_TABS_BY_KIND.drawing,
  );
});

test('the reference names reuse existing labels and the Help Center adds only the simplified SKETCH row', () => {
  const keys = new Set<string>();
  for (const tab of simplifiedTabs()) {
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
    [...new Set(simplifiedTabs().map(tab => tab.labelKey))]
      .filter(key => !normalTabKeys.has(key))
      .sort(),
    [
      'mechanical.tab.basic_assembly_tools',
      'mechanical.tab.basic_drawing_tools',
      'mechanical.tab.basic_modeling_tools',
    ],
    'the only new tab-title keys are the three Basic tools tabs',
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

  assert.equal(MECHANICAL_HELP_ENTRIES.length, 186, 'the Help Center keeps the real SKETCH and menu TOOLBAR rows');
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
    orderedRibbonTabs(MECHANICAL_SIMPLIFIED_RIBBON_TABS_BY_KIND.assembly, []).map(tab => tab.id),
    ASSEMBLY_SIMPLIFIED_IDS,
    'the assembly set uses its own registration order',
  );
  assert.deepEqual(
    visibleRibbonTabs(
      MECHANICAL_SIMPLIFIED_RIBBON_TABS_BY_KIND.drawing,
      new Set(['mechanical.drawing']),
    ).map(tab => tab.id),
    ['mechanical.basic_drawing_tools', 'mechanical.sketch', 'mechanical.evaluate'],
    'the shared hidden set hides the Drawing full tab in the drawing set',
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
        'mechanical.markup',
        'mechanical.layout',
        'mechanical.view',
        'mechanical.options',
      ],
      'turning simplified off returns the original nine tabs with the same saved order (Basic ignored)',
    );
  } finally {
    unsubscribeSimplified();
    unsubscribeDisplay();
  }
});

test('the mechanical chrome selects the simplified tabs only while the mode is on and the ordinary tabs by document kind', async () => {
  const chrome = await readModule(CHROME);
  assert.ok(
    chrome.includes('MECHANICAL_SIMPLIFIED_RIBBON_TABS_BY_KIND')
    && chrome.includes('MECHANICAL_RIBBON_TABS_BY_KIND')
    && chrome.includes('mechanicalDocumentKind')
    && chrome.includes("from './mechanical/ribbon.ts';"),
    'the chrome imports the per-kind ordinary and simplified tab sets and the kind normalizer',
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
  const kindAt = chrome.indexOf('const simplifiedKind = mechanicalDocumentKind');
  const hostKindAt = chrome.indexOf('const hostKind = shell.status?.documentKind;');
  const ordinaryKindAt = chrome.indexOf('const ordinaryKind: MechanicalDocumentKind | null =');
  const viewerAt = chrome.indexOf('if (shell.viewerMode) return null;');
  const surfaceAt = chrome.indexOf("if (profile.surface === 'menu')");
  assert.ok(
    hookAt > 0 && hookAt < viewerAt && viewerAt < surfaceAt,
    'the store hook is unconditional and runs before the viewer/surface returns',
  );
  assert.ok(
    kindAt > hookAt && kindAt < viewerAt,
    'the documentKind read is unconditional and runs before the viewer/surface returns',
  );
  assert.ok(
    hostKindAt > kindAt && hostKindAt < ordinaryKindAt && ordinaryKindAt < viewerAt,
    'the ordinary CommandManager kind read is unconditional and runs before the viewer/surface returns',
  );
  assert.ok(
    chrome.includes('const simplifiedKind = mechanicalDocumentKind(shell.status?.documentKind);'),
    'the simplified tab kind comes from the host-derived status documentKind',
  );
  assert.ok(
    chrome.includes('const hostKind = shell.status?.documentKind;'),
    'the ordinary tab kind comes from the same host-derived status documentKind',
  );
  assert.match(
    chrome,
    /const ordinaryKind: MechanicalDocumentKind \| null =\s*hostKind === 'part' \|\| hostKind === 'assembly' \|\| hostKind === 'drawing'\s*\?\s*hostKind\s*:\s*null;/,
    'only the three known host tokens select an ordinary per-kind set; absent/unknown kinds select none',
  );
  assert.ok(chrome.includes("const registered = domain === 'bim' && layout.ribbon"));
  assert.ok(chrome.includes('? withBimContextualTab(layout.ribbon, shell.status?.selection)'));
  assert.ok(chrome.includes(': layout.ribbon;'));
  assert.match(
    chrome,
    /const normalTabs = mechanical && ordinaryKind !== null\s*\?\s*MECHANICAL_RIBBON_TABS_BY_KIND\[ordinaryKind\]\s*:\s*registered;/,
    'mechanical with a known document kind selects the ordinary per-kind set; absent/unknown kinds and every other domain keep the registered nine tabs',
  );
  assert.match(
    chrome,
    /const tabs = mechanical && simplified\s*\?\s*MECHANICAL_SIMPLIFIED_RIBBON_TABS_BY_KIND\[simplifiedKind\]\s*:\s*normalTabs;/,
    'mechanical+simplified selects the simplified tab set for the document kind; the off state keeps the ordinary selection',
  );
  assert.ok(chrome.includes("const tabsPosition = domain === 'mechanical' ? 'below' : 'above';"));
  assert.match(
    chrome,
    /const bandKey = mechanical\s*\?\s*simplified\s*\?\s*`mechanical-simplified-\$\{simplifiedKind\}`\s*:\s*ordinaryKind !== null\s*\?\s*`mechanical-\$\{ordinaryKind\}-band`\s*:\s*'mechanical-band'\s*:\s*'mechanical-band';/,
    'the band key includes the document kind for both simplified and ordinary mechanical modes; missing kinds and other profiles keep the stable key',
  );
  assert.ok(
    chrome.includes('<DomainRibbonBand key={bandKey} tabs={tabs} tabsPosition={tabsPosition} showCustomTabs={mechanical && !simplified} />'),
    'the band remounts when the mechanical Simplified Interface mode or document kind changes',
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
  assert.ok(band.includes('<CommandManagerCustomizeDialog tabs={allTabs} onClose={() => setCustomizeOpen(false)} />'));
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
  const normalTokens = new Set(
    MECHANICAL_RIBBON_TABS
      .flatMap(tab => tab.panels.flatMap(panel => [...panel.items]))
      .flatMap(item => [
        ...(typeof item.command === 'string' ? [`command:${item.command}`] : []),
        ...(typeof item.action === 'string' ? [`action:${item.action}`] : []),
      ]),
  );
  for (const row of [...BASIC_ASSEMBLY_ROWS, ...BASIC_DRAWING_ROWS]) {
    const token = row.command !== undefined ? `command:${row.command}` : `action:${row.action}`;
    assert.ok(
      normalTokens.has(token),
      `${row.id} reuses an existing normal ribbon dispatch token, not a new command or action`,
    );
  }
  const suite = await readFile(new URL(import.meta.url), 'utf8');
  assert.ok(physicalLines(suite) <= 1000, `this suite has ${physicalLines(suite)} lines`);
});
