// Mechanical drawing Symbols panel tool filter (round 284).
//
// The Markup tab's seven symbol buttons open the `drawing.symbols` tray panel
// and ask it to show only one tool section (balloon, datum feature, geometric
// tolerance, surface finish, hole callout, weld symbol); the general Symbols
// button clears that request and shows all seven. The request is a pure
// session-local store (`domains/drawing/symbol-tool.ts`), the actions are
// shell action tokens wired through `PANEL_ACTIONS`, and the panel wraps each
// tool block in a `data-symbol-tool` section with a `hidden` filter.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import { SHELL_ACTIONS } from '../src/ribbon/actions.ts';
import { PANEL_ACTIONS } from '../src/chrome/panel-actions.ts';
import { domainStoreSnapshot, resetDomainStore } from '../src/domains/store.ts';
import {
  clearDrawingSymbolTool,
  currentDrawingSymbolTool,
  drawingSymbolToolSnapshot,
  requestDrawingSymbolTool,
  resetDrawingSymbolToolStore,
  subscribeDrawingSymbolToolStore,
} from '../src/domains/drawing/symbol-tool.ts';
import { MECHANICAL_RIBBON_TABS } from '../src/domains/mechanical/ribbon.ts';

const TOOLS = [
  ['balloon', 'drawingBalloon'],
  ['balloon_stack', 'drawingBalloonStack'],
  ['datum_feature', 'drawingDatumFeature'],
  ['geom_tol', 'drawingGeomTol'],
  ['surface_finish', 'drawingSurfaceFinish'],
  ['hole_callout', 'drawingHoleCallout'],
  ['weld_symbol', 'drawingWeldSymbol'],
] as const;

test('the symbol tool store starts clear and tracks one requested section', () => {
  resetDrawingSymbolToolStore();
  assert.equal(currentDrawingSymbolTool(), null, 'the initial state shows all seven tool sections');
  assert.equal(drawingSymbolToolSnapshot().tool, null);
  assert.equal(drawingSymbolToolSnapshot().revision, 0);
  for (const [tool] of TOOLS) {
    requestDrawingSymbolTool(tool);
    assert.equal(currentDrawingSymbolTool(), tool, `${tool} is the requested section`);
    assert.equal(drawingSymbolToolSnapshot().tool, tool);
  }
  clearDrawingSymbolTool();
  assert.equal(currentDrawingSymbolTool(), null, 'clearing returns to all sections');
  resetDrawingSymbolToolStore();
  assert.equal(currentDrawingSymbolTool(), null, 'the test reset drops the request');
  assert.equal(drawingSymbolToolSnapshot().revision, 0);
});

test('the symbol tool store notifies subscribers on request, clear and reset', () => {
  resetDrawingSymbolToolStore();
  let calls = 0;
  const unsubscribe = subscribeDrawingSymbolToolStore(() => { calls += 1; });
  try {
    requestDrawingSymbolTool('balloon');
    assert.equal(calls, 1);
    requestDrawingSymbolTool('weld_symbol');
    assert.equal(calls, 2, 'a different tool notifies again');
    const revision = drawingSymbolToolSnapshot().revision;
    assert.ok(revision >= 2);
    clearDrawingSymbolTool();
    assert.equal(calls, 3, 'clearing notifies');
    clearDrawingSymbolTool();
    assert.equal(calls, 3, 'clearing an already-clear store is a no-op');
    requestDrawingSymbolTool('hole_callout');
    resetDrawingSymbolToolStore();
    assert.equal(calls, 5, 'the test reset notifies once');
    assert.equal(currentDrawingSymbolTool(), null);
  } finally {
    unsubscribe();
    resetDrawingSymbolToolStore();
  }
});

test('the seven Markup symbol rows use their own shell action tokens', () => {
  const markup = MECHANICAL_RIBBON_TABS.find(tab => tab.id === 'mechanical.markup');
  assert.ok(markup, 'the Markup tab exists');
  const items = [...markup.panels[0].items];
  assert.equal(items.length, 15, 'the Markup panel keeps its fifteen rows');
  assert.equal(items.filter(item => typeof item.command === 'string').length, 6, 'six command rows remain');
  assert.equal(items.filter(item => typeof item.action === 'string').length, 9, 'nine action rows remain');
  const rows = items.filter(item => typeof item.action === 'string' && item.action !== SHELL_ACTIONS.drawingNote);
  assert.equal(rows.length, 8, 'the Symbols row plus the seven tools');
  assert.equal(rows[0].id, 'mechanical.markup.symbols');
  assert.equal(rows[0].action, SHELL_ACTIONS.drawingSymbols, 'the general Symbols row keeps the shared token');
  const expected = [
    ['mechanical.markup.balloon', 'drawingBalloon', 'draw.kind.balloon', 'circle'],
    ['mechanical.markup.balloon_stack', 'drawingBalloonStack', 'draw.kind.balloonstack', 'circle'],
    ['mechanical.markup.datum_feature', 'drawingDatumFeature', 'draw.kind.datumfeature', 'axes'],
    ['mechanical.markup.geom_tol', 'drawingGeomTol', 'draw.kind.geomtol', 'check'],
    ['mechanical.markup.surface_finish', 'drawingSurfaceFinish', 'draw.kind.surfacefinish', 'check'],
    ['mechanical.markup.hole_callout', 'drawingHoleCallout', 'draw.kind.holecallout', 'pencil'],
    ['mechanical.markup.weld_symbol', 'drawingWeldSymbol', 'drawing.item.weld_symbol', 'hatch'],
  ] as const;
  for (const [id, token, labelKey, icon] of expected) {
    const item = items.find(entry => entry.id === id);
    assert.ok(item, `${id} exists`);
    assert.equal(item.action, token, `${id} carries its own symbol tool action`);
    assert.equal(item.labelKey, labelKey);
    assert.equal(item.icon, icon);
    assert.equal(item.command, undefined);
    assert.equal(item.pendingKey, undefined);
  }
  assert.equal(
    items.find(item => item.id === 'mechanical.markup.weld_symbol')?.hintKey,
    'drawing.item.weld_symbol.hint',
    'the weld symbol row keeps its existing hint',
  );
  for (const [, token] of TOOLS) {
    assert.equal(SHELL_ACTIONS[token as keyof typeof SHELL_ACTIONS], token);
  }
});

test('the panel actions request one tool and focus the Symbols panel; the general action clears', () => {
  for (const [tool, token] of TOOLS) {
    resetDomainStore();
    resetDrawingSymbolToolStore();
    assert.equal(typeof PANEL_ACTIONS[token], 'function', `${token} is a panel action`);
    PANEL_ACTIONS[token]();
    assert.equal(domainStoreSnapshot().focusedPanel, 'drawing.symbols', `${token} opens the Symbols panel`);
    assert.equal(domainStoreSnapshot().trayHidden, false, `${token} shows the tray`);
    assert.equal(currentDrawingSymbolTool(), tool, `${token} requests ${tool}`);
    assert.equal(domainStoreSnapshot().focusedPanel, 'drawing.symbols');
  }
  resetDomainStore();
  resetDrawingSymbolToolStore();
  PANEL_ACTIONS.drawingBalloon();
  assert.equal(currentDrawingSymbolTool(), 'balloon');
  PANEL_ACTIONS.drawingSymbols();
  assert.equal(currentDrawingSymbolTool(), null, 'the general Symbols action clears the filter');
  assert.equal(domainStoreSnapshot().focusedPanel, 'drawing.symbols');
  PANEL_ACTIONS.drawingSymbols();
  assert.equal(currentDrawingSymbolTool(), null);
  assert.equal(typeof PANEL_ACTIONS.drawingNote, 'function');
  PANEL_ACTIONS.drawingNote();
  assert.equal(domainStoreSnapshot().focusedPanel, 'drawing.note_panel');
  assert.equal(currentDrawingSymbolTool(), null, 'the Note action never touches the symbol tool filter');
});

test('the Symbols panel wraps its seven blocks in data-symbol-tool sections with a hidden filter', async () => {
  const source = await readModule('domains/drawing/SymbolsPanel.tsx');
  for (const [tool] of TOOLS) {
    assert.ok(source.includes(`data-symbol-tool="${tool}"`), `the panel names the ${tool} section`);
    assert.ok(
      source.includes(`hidden={activeTool !== null && activeTool !== '${tool}'}`),
      `the ${tool} section hides unless it is the requested tool`,
    );
  }
  assert.equal(
    (source.match(/data-symbol-tool=/g) ?? []).length,
    7,
    'exactly seven tool sections exist',
  );
  assert.equal(
    (source.match(/<section/g) ?? []).length,
    7,
    'each tool section is its own section',
  );
  assert.ok(source.includes("useSyncExternalStore"), 'the panel reads the tool store reactively');
  assert.ok(source.includes('subscribeDrawingSymbolToolStore'), 'the panel subscribes to the tool store');
  assert.ok(source.includes('currentDrawingSymbolTool'), 'the panel reads the current tool');
  assert.ok(source.includes('className="drawing-fields"'), 'the shared drawing fields root stays');
  assert.ok(
    source.indexOf("t('drawing.symbols.hint')") < source.indexOf('data-symbol-tool="balloon"'),
    'the general hint stays outside the per-tool sections',
  );
  assert.ok(
    source.indexOf('data-symbol-tool="weld_symbol"') < source.indexOf("t('drawing.symbols.weld_title')"),
    'the weld title lives inside its own section',
  );
  assert.ok(!/[\u4e00-\u9fff]/.test(source), 'no hardcoded Chinese in the panel');
  const lines = source.endsWith('\n') ? source.slice(0, -1).split('\n').length : source.split('\n').length;
  assert.ok(lines <= 1000, `SymbolsPanel.tsx has ${lines} lines`);
  const css = await readModule('style.css');
  assert.ok(
    css.includes('.drawing-symbols__tool { display: contents; }'),
    'the visible sections keep their fields as direct flex items of the shared column',
  );
  assert.ok(
    css.includes('.drawing-symbols__tool[hidden] { display: none; }'),
    'the hidden sections stay hidden despite the contents rule',
  );
});

test('the symbol tool store stays pure and the i18n key count stays 11553', async () => {
  const store = await readModule('domains/drawing/symbol-tool.ts');
  assert.ok(!store.includes("from 'react'"), 'the store has no React dependency');
  assert.ok(!store.includes('document.'), 'the store touches no DOM');
  assert.ok(!store.includes('window.'), 'the store touches no window');
  assert.ok(!/[\u4e00-\u9fff]/.test(store), 'no hardcoded Chinese in the store');
  const storeLines = store.endsWith('\n') ? store.slice(0, -1).split('\n').length : store.split('\n').length;
  assert.ok(storeLines <= 200, `symbol-tool.ts has ${storeLines} lines`);

  const zh = await readCatalog('zh-CN') as Record<string, string>;
  const en = await readCatalog('en') as Record<string, string>;
  assert.equal(Object.keys(zh).length, 11553);
  assert.equal(Object.keys(en).length, 11553);
  assert.deepEqual(Object.keys(zh).sort(), Object.keys(en).sort());
  for (const key of [
    'draw.kind.balloon.hint',
    'draw.kind.datumfeature.hint',
    'draw.kind.geomtol.hint',
    'draw.kind.surfacefinish.hint',
    'draw.kind.holecallout.hint',
  ]) {
    assert.equal(zh[key], undefined, `no new ${key} key`);
    assert.equal(en[key], undefined, `no new ${key} key`);
  }
});
