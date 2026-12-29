// Concept named custom tray split structure (round 182).
//
// `ConceptCustomTrays.tsx` keeps the window states, refs, effects, drag
// coordination and the tray-layout writes other than the menu actions; the
// menu state, placement, dismissal, keyboard handling and menu actions live in
// `useCustomTrayMenu.ts`. The panel section and the checked panel menu render
// in display-only siblings; this suite pins that boundary, the named exports
// and the host's compatibility wrapper, the rendered DOM contract, the exact
// import sets, the no-cycle rule, display-only views, state ownership and the
// line headroom so no view grows back into the window or writes the shared
// stores directly.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import { BANNED, DOCKED, HOOK, HOST, MENU, PANEL, VIEW_NAMES, count, importSet, physicalLines } from "./host-keeps.ts";

test('the split files stay within the line budget and carry no brand or development wording', async () => {
  const host = await readModule(HOST);
  const hook = await readModule(HOOK);
  const panel = await readModule(PANEL);
  const menu = await readModule(MENU);

  const hostLines = physicalLines(host);
  assert.ok(hostLines >= 380 && hostLines <= 460, `ConceptCustomTrays.tsx is ${hostLines} lines`);
  for (const [name, source] of [['useCustomTrayMenu.ts', hook], ['CustomTrayPanel.tsx', panel], ['CustomTrayMenu.tsx', menu]] as const) {
    const lines = physicalLines(source);
    assert.ok(lines > 0 && lines <= 1000, `${name} is ${lines} lines`);
  }

  const sources = [
    ['ConceptCustomTrays.tsx', host],
    ['useCustomTrayMenu.ts', hook],
    ['CustomTrayPanel.tsx', panel],
    ['CustomTrayMenu.tsx', menu],
  ] as const;
  for (const [name, source] of sources) {
    assert.ok(!/[\u4e00-\u9fff]/.test(source), `${name}: no hardcoded CJK copy`);
    assert.doesNotMatch(source, /SketchUp|Trimble|2026|2027/, `${name}: no brand or year`);
    assert.doesNotMatch(source, BANNED, `${name}: no brand or development wording`);
  }

  // Every literal copy key the four modules render exists in both catalogs.
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  const keys = new Set<string>();
  for (const [, source] of sources) {
    for (const match of source.matchAll(/\bt\('([^']+)'/g)) keys.add(match[1]);
  }
  for (const key of [
    'concept.traywindow.drag_hint',
    'concept.traywindow.close',
    'concept.traywindow.panel_drag_hint',
    'concept.tray.close_panel',
    'concept.traywindow.menu_named',
    'concept.trays.manage',
    'concept.trays.empty',
  ]) {
    assert.ok(keys.has(key), `the split keeps t('${key}')`);
  }
  for (const key of keys) {
    assert.ok(
      key.startsWith('concept.trays.') || key.startsWith('concept.tray.') || key.startsWith('concept.traywindow.'),
      key,
    );
    assert.equal(typeof zh[key], 'string', `zh-CN ${key}`);
    assert.equal(typeof en[key], 'string', `en ${key}`);
    assert.ok(zh[key].trim().length > 0 && en[key].trim().length > 0, key);
    assert.doesNotMatch(zh[key], BANNED, `zh-CN ${key}`);
    assert.doesNotMatch(en[key], BANNED, `en ${key}`);
  }

  // The dock choice label keys also exist in both catalogs.
  const dockKeys = [...new Set([...menu.matchAll(/labelKey: '([^']+)'/g)].map(match => match[1]))].sort();
  assert.deepEqual(dockKeys, [
    'concept.tray.dock_float',
    'concept.tray.dock_left',
    'concept.tray.dock_right',
  ]);
  for (const key of dockKeys) {
    assert.ok((zh[key] ?? '').trim().length > 0, `zh-CN ${key}`);
    assert.ok((en[key] ?? '').trim().length > 0, `en ${key}`);
  }
});
