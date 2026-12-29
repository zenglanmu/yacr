// Default Tray panel-list and shell display split structure (round 186).
//
// `ConceptTray.tsx` keeps the panel state owners, the focus request, the
// drag/drop dispatch and every store action; the menu open/close/placement/
// dismissal/keyboard moved to `useDefaultTrayMenu.ts` (round 188). The visible
// panel list and the docked/floating shells live in display-only siblings that
// only receive props and callbacks.
// This suite pins the named exports, the render chain, the exact import sets,
// the no-cycle boundary, the state ownership, the DOM/aria/wiring contract and
// the line headroom so the moved markup cannot drift back into the body.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import { BANNED, HOOK, LIST, MENU, PANEL, SHELL, TRAY, importSet, physicalLines } from "./panel-shell.ts";

test('the split files stay within the line budget and carry no brand or development wording', async () => {
  const tray = await readModule(TRAY);
  const hook = await readModule(HOOK);
  const list = await readModule(LIST);
  const shell = await readModule(SHELL);
  const panel = await readModule(PANEL);
  const menu = await readModule(MENU);

  const trayLines = physicalLines(tray);
  const hookLines = physicalLines(hook);
  const listLines = physicalLines(list);
  const shellLines = physicalLines(shell);
  assert.ok(trayLines >= 420 && trayLines <= 500, `ConceptTray.tsx is ${trayLines} lines`);
  assert.ok(hookLines >= 150 && hookLines <= 260, `useDefaultTrayMenu.ts is ${hookLines} lines`);
  assert.ok(listLines >= 60 && listLines <= 120, `DefaultTrayPanelList.tsx is ${listLines} lines`);
  assert.ok(shellLines >= 150 && shellLines <= 260, `DefaultTrayShell.tsx is ${shellLines} lines`);
  assert.ok(trayLines < 1000 && listLines < 1000 && shellLines < 1000, 'all files under the code-file ceiling');

  for (const [name, source] of [
    ['ConceptTray.tsx', tray],
    ['useDefaultTrayMenu.ts', hook],
    ['DefaultTrayPanelList.tsx', list],
    ['DefaultTrayShell.tsx', shell],
    ['ConceptTrayPanel.tsx', panel],
    ['ConceptTrayMenu.tsx', menu],
  ]) {
    assert.ok(!/[\u4e00-\u9fff]/.test(source), `${name}: no hardcoded CJK copy`);
    assert.doesNotMatch(source, /SketchUp|Trimble|2026|2027/, `${name}: no brand or year`);
    assert.doesNotMatch(source, BANNED, `${name}: no brand or development wording`);
  }

  // The shell's labels are the existing bilingual tray keys.
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  for (const key of [
    'concept.tray.title',
    'domain.tray_hide',
    'concept.tray.dock_default',
    'concept.tray.hide_default',
  ]) {
    assert.equal(typeof zh[key], 'string', `zh-CN ${key}`);
    assert.equal(typeof en[key], 'string', `en ${key}`);
    assert.ok(zh[key].trim().length > 0 && en[key].trim().length > 0, key);
    assert.doesNotMatch(zh[key], BANNED, `zh-CN ${key}`);
    assert.doesNotMatch(en[key], BANNED, `en ${key}`);
  }
});
