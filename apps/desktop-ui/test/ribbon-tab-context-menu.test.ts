// Ribbon tab context menu contract.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import { RIBBON_TAB_MENU_IDS, ribbonTabMenu } from '../src/ribbon/ribbon-tab-menu.ts';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');

test('the ribbon tab menu toggles collapse/expand and closes through RIBBONCLOSE', () => {
  const expanded = ribbonTabMenu(false, true);
  assert.deepEqual(expanded.sections.map(section => section.id), ['ribbon.display', 'ribbon.close']);
  const items = expanded.sections.flatMap(section => section.items);
  assert.deepEqual(items.map(item => [item.id, item.key, item.command, item.enabled]), [
    [RIBBON_TAB_MENU_IDS.toggleCollapsed, 'ribbon.collapse', null, true],
    [RIBBON_TAB_MENU_IDS.close, 'ribbon.close', 'RIBBONCLOSE', true],
  ]);
  const collapsed = ribbonTabMenu(true, true);
  assert.equal(collapsed.sections[0].items[0].key, 'ribbon.expand');
  const denied = ribbonTabMenu(false, false);
  assert.equal(denied.sections[1].items[0].enabled, false, 'unadmitted RIBBONCLOSE stays visible but disabled');
});

test('the band and collapsed menu bar both wire right-click through the shared menu', async () => {
  const hook = await readModule('components/RibbonTabContextMenu.tsx');
  assert.ok(hook.includes("import { ContextMenu } from './ContextMenu.tsx'"));
  assert.ok(hook.includes('ribbonTabMenu(collapsed, shell.canCommand(\'RIBBONCLOSE\'))'));
  assert.ok(hook.includes('item.id === RIBBON_TAB_MENU_IDS.toggleCollapsed'));
  assert.ok(hook.includes('shell.setRibbonCollapsed(value => !value)'));
  assert.ok(hook.includes('if (item.command !== null) shell.runCommand(item.command)'));
  assert.equal(/[\u3400-\u9fff\uf900-\ufaff]/.test(hook), false, 'no hardcoded CJK');

  const ribbon = await readModule('components/Ribbon.tsx');
  assert.ok(ribbon.includes("import { useRibbonTabContextMenu } from './RibbonTabContextMenu.tsx'"));
  assert.ok(ribbon.includes('const ribbonTabMenu = useRibbonTabContextMenu(false)'));
  assert.ok(ribbon.includes('onContextMenu={ribbonTabMenu.onContextMenu}'));
  assert.ok(ribbon.includes('{ribbonTabMenu.menu}'));

  const menubar = await readModule('components/RibbonMenuBar.tsx');
  assert.ok(menubar.includes('useRibbonTabContextMenu(showExpand)'));
  assert.ok(menubar.includes('onContextMenu={showExpand ? ribbonTabMenu.onContextMenu : undefined}'));
  assert.ok(menubar.includes('{showExpand ? ribbonTabMenu.menu : null}'));

  for (const catalog of [zh, en]) {
    for (const key of ['ribbon.collapse', 'ribbon.expand', 'ribbon.close']) {
      assert.equal(typeof catalog[key], 'string', key);
      assert.ok(catalog[key].trim().length > 0, key);
    }
  }
});
