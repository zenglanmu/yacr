// ViewCube right-click context menu contract.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import {
  standardViewForMenuId,
  VIEWCUBE_MENU_IDS,
  VIEWCUBE_SECTION_IDS,
  VIEWCUBE_STANDARD_VIEW_IDS,
  viewCubeMenu,
} from '../src/cad/viewcube-menu.ts';
import { STANDARD_VIEWS } from '../src/cad/view3d.ts';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');

function physicalLines(source) {
  return source.endsWith('\n') ? source.slice(0, -1).split('\n').length : source.split('\n').length;
}

function sectionItems(menu, id) {
  return menu.sections.find(section => section.id === id).items;
}

test('the ViewCube menu keeps Home, the seven standard views, 2D/3D and Projection in fixed order', () => {
  const menu = viewCubeMenu(true, true, false, () => false);
  assert.deepEqual(menu.sections.map(section => section.id), [
    'viewcube.views',
    'viewcube.standard_views',
    'viewcube.mode',
  ]);
  assert.deepEqual(VIEWCUBE_SECTION_IDS, {
    views: 'viewcube.views',
    standardViews: 'viewcube.standard_views',
    mode: 'viewcube.mode',
  });
  assert.deepEqual(VIEWCUBE_MENU_IDS, {
    home: 'viewcube.home',
    switch23: 'viewcube.switch_2d_3d',
    projection: 'viewcube.projection',
  });
  assert.deepEqual(sectionItems(menu, 'viewcube.views'), [
    { id: 'viewcube.home', key: 'viewcube.home', command: null, enabled: true, icon: 'home' },
  ]);
  assert.deepEqual(sectionItems(menu, 'viewcube.mode'), [
    { id: 'viewcube.switch_2d_3d', key: 'ribbon.command.view_switch2d3d', command: 'SWITCH2D3D', enabled: true, icon: 'view' },
    { id: 'viewcube.projection', key: 'view.projection', command: 'PROJECTION', enabled: false, icon: 'axes' },
  ]);
  const denied = viewCubeMenu(false, false, false, () => false);
  assert.ok(denied.sections.flatMap(section => section.items).every(item => item.enabled === false));
});

test('the seven standard views follow STANDARD_VIEWS order with stable ids, existing labels and no command', () => {
  const menu = viewCubeMenu(true, true, true, () => false);
  const rows = sectionItems(menu, 'viewcube.standard_views');
  assert.deepEqual(rows.map(row => [row.id, row.key, row.command, row.enabled]), [
    ['viewcube.view.top', 'view.standard.top', null, false],
    ['viewcube.view.bottom', 'view.standard.bottom', null, false],
    ['viewcube.view.front', 'view.standard.front', null, false],
    ['viewcube.view.back', 'view.standard.back', null, false],
    ['viewcube.view.left', 'view.standard.left', null, false],
    ['viewcube.view.right', 'view.standard.right', null, false],
    ['viewcube.view.isometric', 'view.standard.isometric', null, false],
  ]);
  assert.deepEqual(VIEWCUBE_STANDARD_VIEW_IDS, {
    top: 'viewcube.view.top',
    bottom: 'viewcube.view.bottom',
    front: 'viewcube.view.front',
    back: 'viewcube.view.back',
    left: 'viewcube.view.left',
    right: 'viewcube.view.right',
    isometric: 'viewcube.view.isometric',
  });
  assert.deepEqual(STANDARD_VIEWS.map(entry => entry.standardView), [
    'top', 'bottom', 'front', 'back', 'left', 'right', 'isometric',
  ]);
  assert.deepEqual(rows.map(row => row.key), STANDARD_VIEWS.map(entry => entry.labelKey));
  for (const entry of STANDARD_VIEWS) {
    assert.equal(standardViewForMenuId(VIEWCUBE_STANDARD_VIEW_IDS[entry.standardView]), entry.standardView);
  }
  assert.equal(standardViewForMenuId('viewcube.home'), null);
  assert.equal(standardViewForMenuId('viewcube.switch_2d_3d'), null);
  assert.equal(standardViewForMenuId('viewcube.projection'), null);
});

test('the seven standard-view rows reuse STANDARD_VIEWS icons and stay disabled-compatible', () => {
  const menu = viewCubeMenu(true, true, true, () => false);
  const rows = sectionItems(menu, 'viewcube.standard_views');
  assert.deepEqual(rows.map(row => row.icon), STANDARD_VIEWS.map(entry => entry.icon));
  assert.deepEqual(rows.map(row => row.icon), [
    'viewTop', 'viewBottom', 'viewFront', 'viewBack', 'viewLeft', 'viewRight', 'viewIsometric',
  ]);
  // Disabled rows keep their icon: the glyph is a label aid, not an action.
  assert.ok(rows.every(row => row.enabled === false && typeof row.icon === 'string'));
});

test('standard-view enabled follows per-view availability and disabled rows stay visible', () => {
  const asked = [];
  const onlyLeft = viewCubeMenu(false, false, false, view => {
    asked.push(view);
    return view === 'left';
  });
  assert.deepEqual(asked, ['top', 'bottom', 'front', 'back', 'left', 'right', 'isometric']);
  const rows = sectionItems(onlyLeft, 'viewcube.standard_views');
  assert.equal(rows.length, 7);
  assert.deepEqual(rows.map(row => [row.id, row.enabled]), [
    ['viewcube.view.top', false],
    ['viewcube.view.bottom', false],
    ['viewcube.view.front', false],
    ['viewcube.view.back', false],
    ['viewcube.view.left', true],
    ['viewcube.view.right', false],
    ['viewcube.view.isometric', false],
  ]);
  // The other sections keep their own admission booleans.
  assert.deepEqual(sectionItems(onlyLeft, 'viewcube.views').map(row => row.enabled), [false]);
  assert.deepEqual(sectionItems(onlyLeft, 'viewcube.mode').map(row => row.enabled), [false, false]);
});

test('standard-view rows add no command, IPC, storage or i18n key', async () => {
  const model = await readModule('cad/viewcube-menu.ts');
  const hook = await readModule('components/ViewCubeContextMenu.tsx');
  const menu = viewCubeMenu(true, true, true, () => false);
  const rows = sectionItems(menu, 'viewcube.standard_views');
  assert.ok(rows.every(row => row.command === null), 'standard views carry no command token');
  assert.equal(menu.sections.flatMap(section => section.items).some(item => item.command === 'STANDARDVIEW'), false);
  for (const [name, source] of [['viewcube-menu.ts', model], ['ViewCubeContextMenu.tsx', hook]]) {
    assert.equal(/@tauri-apps/.test(source), false, `${name}: no Tauri import`);
    assert.equal(
      /\b(localStorage|sessionStorage|indexedDB|fetch|invoke|XMLHttpRequest|WebSocket)\b/.test(source),
      false,
      `${name}: no IPC or storage`,
    );
    assert.equal(/STANDARDVIEW/.test(source), false, `${name}: no STANDARDVIEW command token`);
    assert.equal(/[\u3400-\u9fff\uf900-\ufaff]/.test(source), false, `${name}: no hardcoded CJK`);
  }
  assert.equal(/\b(window|document)\b/.test(model), false, 'menu model is DOM-free');
  const labelKeys = [...new Set(menu.sections.flatMap(section => section.items).map(item => item.key))].sort();
  assert.deepEqual(labelKeys, [
    'ribbon.command.view_switch2d3d',
    'view.projection',
    'view.standard.back',
    'view.standard.bottom',
    'view.standard.front',
    'view.standard.isometric',
    'view.standard.left',
    'view.standard.right',
    'view.standard.top',
    'viewcube.home',
  ]);
  for (const catalog of [zh, en]) {
    for (const key of labelKeys) {
      assert.equal(typeof catalog[key], 'string', key);
      assert.ok(catalog[key].trim().length > 0, key);
    }
  }
});

test('ViewCube wires right-click through a portalled shared menu and routes standard views by id', async () => {
  const hook = await readModule('components/ViewCubeContextMenu.tsx');
  assert.ok(hook.includes("import { createPortal } from 'react-dom'"));
  assert.ok(hook.includes("import { ContextMenu } from './ContextMenu.tsx'"));
  assert.ok(hook.includes('viewCubeMenu('));
  assert.ok(hook.includes("standardViewAvailable(shell, 'isometric')"));
  assert.ok(hook.includes('view => standardViewAvailable(shell, view)'));
  assert.ok(hook.includes("shell.canCommand('SWITCH2D3D')"));
  assert.ok(hook.includes("shell.canCommand('PROJECTION')"));
  assert.ok(hook.includes('const view = standardViewForMenuId(item.id);'));
  assert.ok(hook.includes('shell.runStandardView(view);'));
  assert.ok(hook.includes('item.id === VIEWCUBE_MENU_IDS.home'));
  assert.ok(hook.includes("shell.runStandardView('isometric')"));
  assert.ok(hook.includes('if (item.command !== null) shell.runCommand(item.command)'));
  assert.equal(
    /runCommand\((?!item\.command\))/.test(hook),
    false,
    'only item.command reaches runCommand',
  );
  assert.equal(
    /runStandardView\((?!view\)|'isometric'\))/.test(hook),
    false,
    'standard views and Home are the only runStandardView targets',
  );
  assert.ok(hook.includes('document.body'));
  assert.equal(/[\u3400-\u9fff\uf900-\ufaff]/.test(hook), false, 'no hardcoded CJK');

  const view = await readModule('components/ViewCube.tsx');
  assert.ok(view.includes("import { useViewCubeContextMenu } from './ViewCubeContextMenu.tsx'"));
  assert.ok(view.includes('const cubeMenu = useViewCubeContextMenu(visible);'));
  assert.ok(view.includes('onContextMenu={cubeMenu.onContextMenu}'));
  assert.ok(view.includes('onContextMenu={menu.onContextMenu}'));
  assert.ok(view.includes('{menu.menu}'));
  assert.ok(view.includes('menu={cubeMenu}'));
});

test('ViewCube menu files stay within the 1000-line code ceiling', async () => {
  for (const name of ['cad/viewcube-menu.ts', 'components/ViewCubeContextMenu.tsx']) {
    const source = await readModule(name);
    const lines = physicalLines(source);
    assert.ok(lines > 0 && lines <= 1000, `${name} is ${lines} lines`);
  }
});
