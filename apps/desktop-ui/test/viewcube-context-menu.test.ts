// ViewCube right-click context menu contract.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import { VIEWCUBE_MENU_IDS, viewCubeMenu } from '../src/cad/viewcube-menu.ts';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');

test('the ViewCube menu lists Home, 2D/3D and Projection with shared admission', () => {
  const menu = viewCubeMenu(true, true, false);
  assert.deepEqual(menu.sections.map(section => section.id), ['viewcube.views', 'viewcube.mode']);
  const items = menu.sections.flatMap(section => section.items);
  assert.deepEqual(items.map(item => [item.id, item.key, item.command, item.enabled]), [
    [VIEWCUBE_MENU_IDS.home, 'viewcube.home', null, true],
    [VIEWCUBE_MENU_IDS.switch23, 'ribbon.command.view_switch2d3d', 'SWITCH2D3D', true],
    [VIEWCUBE_MENU_IDS.projection, 'view.projection', 'PROJECTION', false],
  ]);
  const denied = viewCubeMenu(false, false, false);
  assert.ok(denied.sections.flatMap(section => section.items).every(item => item.enabled === false));
});

test('ViewCube wires right-click through a portalled shared menu', async () => {
  const hook = await readModule('components/ViewCubeContextMenu.tsx');
  assert.ok(hook.includes("import { createPortal } from 'react-dom'"));
  assert.ok(hook.includes("import { ContextMenu } from './ContextMenu.tsx'"));
  assert.ok(hook.includes('viewCubeMenu('));
  assert.ok(hook.includes("standardViewAvailable(shell, 'isometric')"));
  assert.ok(hook.includes("shell.canCommand('SWITCH2D3D')"));
  assert.ok(hook.includes("shell.canCommand('PROJECTION')"));
  assert.ok(hook.includes('item.id === VIEWCUBE_MENU_IDS.home'));
  assert.ok(hook.includes("shell.runStandardView('isometric')"));
  assert.ok(hook.includes('if (item.command !== null) shell.runCommand(item.command)'));
  assert.ok(hook.includes('document.body'));
  assert.equal(/[\u3400-\u9fff\uf900-\ufaff]/.test(hook), false, 'no hardcoded CJK');

  const view = await readModule('components/ViewCube.tsx');
  assert.ok(view.includes("import { useViewCubeContextMenu } from './ViewCubeContextMenu.tsx'"));
  assert.ok(view.includes('const cubeMenu = useViewCubeContextMenu();'));
  assert.ok(view.includes('onContextMenu={cubeMenu.onContextMenu}'));
  assert.ok(view.includes('onContextMenu={menu.onContextMenu}'));
  assert.ok(view.includes('{menu.menu}'));
  assert.ok(view.includes('menu={cubeMenu}'));

  for (const catalog of [zh, en]) {
    for (const key of ['viewcube.home', 'ribbon.command.view_switch2d3d', 'view.projection']) {
      assert.equal(typeof catalog[key], 'string', key);
      assert.ok(catalog[key].trim().length > 0, key);
    }
  }
});
