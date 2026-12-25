// The mechanical heads-up view-orientation menu: seven standard views built
// from STANDARD_VIEWS and opened by the toolbar's isometric button through the
// shared ContextMenu.
import test from 'node:test';
import assert from 'node:assert/strict';
import {
  HEADSUP_STANDARD_VIEW_IDS,
  HEADSUP_VIEW_SECTION_ID,
  headsupStandardViewForMenuId,
  headsupStandardViewMenu,
} from '../src/domains/mechanical/headsup-orientation.ts';
import { MECHANICAL_HEADSUP_ORIENTATION_ID } from '../src/domains/mechanical/headsup.ts';
import { STANDARD_VIEWS } from '../src/cad/view3d.ts';
import { readCatalog, readModule } from './helpers.ts';

const TOOLBAR = 'domains/mechanical/HeadsUpToolbar.tsx';
const DATA = 'domains/mechanical/headsup-orientation.ts';

function physicalLines(source) {
  return source.endsWith('\n') ? source.slice(0, -1).split('\n').length : source.split('\n').length;
}

function items(menu) {
  return menu.sections.flatMap(section => section.items);
}

test('the orientation menu lists the seven standard views in STANDARD_VIEWS order', () => {
  const menu = headsupStandardViewMenu(() => false);
  assert.deepEqual(menu.sections.map(section => section.id), [HEADSUP_VIEW_SECTION_ID]);
  assert.equal(HEADSUP_VIEW_SECTION_ID, 'headsup.standard_views');
  assert.deepEqual(HEADSUP_STANDARD_VIEW_IDS, {
    top: 'headsup.view.top',
    bottom: 'headsup.view.bottom',
    front: 'headsup.view.front',
    back: 'headsup.view.back',
    left: 'headsup.view.left',
    right: 'headsup.view.right',
    isometric: 'headsup.view.isometric',
  });
  const rows = items(menu);
  assert.deepEqual(rows.map(row => [row.id, row.key, row.command, row.enabled]), [
    ['headsup.view.top', 'view.standard.top', null, false],
    ['headsup.view.bottom', 'view.standard.bottom', null, false],
    ['headsup.view.front', 'view.standard.front', null, false],
    ['headsup.view.back', 'view.standard.back', null, false],
    ['headsup.view.left', 'view.standard.left', null, false],
    ['headsup.view.right', 'view.standard.right', null, false],
    ['headsup.view.isometric', 'view.standard.isometric', null, false],
  ]);
  assert.deepEqual(rows.map(row => row.key), STANDARD_VIEWS.map(entry => entry.labelKey));
  for (const entry of STANDARD_VIEWS) {
    assert.equal(headsupStandardViewForMenuId(HEADSUP_STANDARD_VIEW_IDS[entry.standardView]), entry.standardView);
  }
  assert.equal(headsupStandardViewForMenuId('headsup.view.unknown'), null);
  assert.equal(headsupStandardViewForMenuId(MECHANICAL_HEADSUP_ORIENTATION_ID), null);
  assert.equal(MECHANICAL_HEADSUP_ORIENTATION_ID, 'mechanical.headsup.isometric');
});

test('per-view availability drives enabled and disabled rows stay visible', () => {
  const asked = [];
  const menu = headsupStandardViewMenu(view => {
    asked.push(view);
    return view === 'left';
  });
  assert.deepEqual(asked, ['top', 'bottom', 'front', 'back', 'left', 'right', 'isometric']);
  const rows = items(menu);
  assert.equal(rows.length, 7);
  assert.deepEqual(rows.map(row => [row.id, row.enabled]), [
    ['headsup.view.top', false],
    ['headsup.view.bottom', false],
    ['headsup.view.front', false],
    ['headsup.view.back', false],
    ['headsup.view.left', true],
    ['headsup.view.right', false],
    ['headsup.view.isometric', false],
  ]);
  const all = headsupStandardViewMenu(() => true);
  assert.ok(items(all).every(row => row.enabled === true));
});

test('each standard-view row reuses its STANDARD_VIEWS icon, even when disabled', () => {
  const rows = items(headsupStandardViewMenu(() => false));
  assert.deepEqual(rows.map(row => row.icon), STANDARD_VIEWS.map(entry => entry.icon));
  assert.deepEqual(rows.map(row => row.icon), [
    'viewTop', 'viewBottom', 'viewFront', 'viewBack', 'viewLeft', 'viewRight', 'viewIsometric',
  ]);
});

test('the orientation button opens the portalled shared menu instead of running the view', async () => {
  const source = await readModule(TOOLBAR);
  assert.ok(source.includes("import { createPortal } from 'react-dom'"));
  assert.ok(source.includes("import { ContextMenu } from '../../components/ContextMenu.tsx'"));
  assert.ok(source.includes('headsupStandardViewMenu('));
  assert.ok(source.includes('getBoundingClientRect()'));
  assert.ok(source.includes('document.body'));
  assert.ok(source.includes('const isOrientation = button.id === MECHANICAL_HEADSUP_ORIENTATION_ID;'));
  assert.ok(source.includes("aria-haspopup={isMenu ? 'menu' : undefined}"));
  assert.ok(source.includes('aria-expanded={isMenu ? menuOpen : undefined}'));
  assert.ok(source.includes('title={t(button.labelKey)}'));
  const data = await readModule('domains/mechanical/headsup.ts');
  assert.ok(data.includes("labelKey: 'view.standard_label'"));
  assert.ok(source.includes('setOrientationAnchor({ x: rect.left, y: rect.bottom })'));
  assert.equal(source.includes("runStandardView('isometric')"), false, 'the button must not run isometric directly');

  const start = source.indexOf('if (isOrientation) {');
  const end = source.indexOf('if (button.standardView)', start);
  assert.ok(start >= 0 && end > start, 'the orientation branch must be distinct');
  const orientationBranch = source.slice(start, end);
  assert.ok(orientationBranch.includes('setOrientationAnchor'));
  assert.ok(orientationBranch.includes('getBoundingClientRect()'));
  assert.equal(orientationBranch.includes('runStandardView'), false, 'the orientation click only opens the menu');

  assert.ok(source.includes('shell.runStandardView(button.standardView)'));
  assert.ok(source.includes('shell.runCommand(button.command)'));
});

test('menu rows route standard views through runStandardView and never runCommand', async () => {
  const source = await readModule(TOOLBAR);
  const start = source.indexOf('onRun={item => {');
  const end = source.indexOf('onDismiss=', start);
  assert.ok(start >= 0 && end > start);
  const onRun = source.slice(start, end);
  assert.ok(onRun.includes('setOrientationAnchor(null)'));
  assert.ok(onRun.includes('const view = headsupStandardViewForMenuId(item.id);'));
  assert.ok(onRun.includes('if (view !== null) shell.runStandardView(view);'));
  assert.equal(onRun.includes('runCommand'), false, 'menu rows never reach the name-only command funnel');
});

test('Escape, outside presses and keyboard traversal stay with the shared ContextMenu', async () => {
  const source = await readModule(TOOLBAR);
  assert.ok(source.includes('<ContextMenu'));
  assert.ok(source.includes('menu={headsupStandardViewMenu(view => standardViewAvailable(shell, view))}'));
  assert.ok(source.includes('anchor={orientationAnchor}'));
  assert.ok(source.includes('onDismiss={() => setOrientationAnchor(null)}'));
  // The shared ContextMenu stays the only menu dismissal path. The toolbar's
  // one allowed listener is the drag-out Escape cancellation; it installs no
  // outside-press/pointer/click listener and handles no menu keys itself.
  const listeners = [...source.matchAll(/addEventListener\('([^']+)'/g)].map(match => match[1]);
  assert.deepEqual(listeners, ['keydown'], 'only the drag-out keydown cancel listener is installed');
  assert.ok(
    source.includes("window.addEventListener('keydown', onKeyDown, true);"),
    'the drag-out Escape cancel listener is on window keydown',
  );
  assert.equal(/addEventListener\('(?:pointerdown|mousedown|click|contextmenu)/.test(source), false, 'no outside-press or click dismissal listener');
  assert.equal(source.includes('document.addEventListener('), false, 'the toolbar installs no document dismissal listeners');
  assert.equal(source.includes('onKeyDown={'), false, 'the toolbar handles no menu keys through a JSX handler');
  assert.ok(
    source.includes("if (event.key === 'Escape') dragCancelledRef.current = true;"),
    'the drag-out Escape cancel listener exists',
  );
  assert.equal(
    source.split("'Escape'").length - 1,
    1,
    'Escape is only the drag-out cancel check, not menu dismissal',
  );
});

test('the orientation menu adds no command, storage or unsanctioned IPC', async () => {
  const model = await readModule(DATA);
  const toolbar = await readModule(TOOLBAR);
  const rows = items(headsupStandardViewMenu(() => true));
  assert.ok(rows.every(row => row.command === null), 'standard views carry no command token');
  for (const [name, source] of [['headsup-orientation.ts', model], ['HeadsUpToolbar.tsx', toolbar]]) {
    assert.equal(/@tauri-apps/.test(source), false, `${name}: no Tauri import`);
    assert.equal(
      /\b(localStorage|sessionStorage|indexedDB|fetch|XMLHttpRequest|WebSocket)\b/.test(source),
      false,
      `${name}: no storage or network`,
    );
    assert.equal(/[\u3400-\u9fff\uf900-\ufaff]/.test(source), false, `${name}: no hardcoded CJK`);
  }
  // The orientation menu itself adds no IPC. The toolbar's one sanctioned
  // host read is the existing display read (`readDisplay` / `DISPLAY_COMMAND`
  // inside display.ts); everything else stays banned.
  assert.equal(
    /\b(localStorage|sessionStorage|indexedDB|fetch|invoke|XMLHttpRequest|WebSocket)\b/.test(model),
    false,
    'headsup-orientation.ts: no IPC or storage',
  );
  const invokeImport = "import { invoke } from '../../host/invoke.ts';";
  assert.ok(toolbar.includes(invokeImport), 'the toolbar passes the one shared invoke');
  assert.ok(
    toolbar.includes("import { readDisplay } from '../concept/display.ts';"),
    'the toolbar reuses the existing display read',
  );
  assert.equal(
    toolbar.split('readDisplay(invoke)').length - 1,
    1,
    'exactly one sanctioned display read',
  );
  const withoutSanctionedRead = toolbar
    .replace(invokeImport, '')
    .replace('readDisplay(invoke)', '');
  assert.equal(/\binvoke\b/.test(withoutSanctionedRead), false, 'the toolbar has no other invoke call');
  assert.equal(toolbar.includes('invoke('), false, 'the toolbar invokes no other IPC command directly');
  for (const banned of [
    "'cad_display'",
    '"cad_display"',
    "'cad_command'",
    '"cad_command"',
    'queueCadCommand',
    'submitCommand',
  ]) {
    assert.equal(toolbar.includes(banned), false, `the toolbar must not add ${banned}`);
  }
  assert.equal(/\b(window|document)\b/.test(model), false, 'menu model is DOM-free');
  assert.equal(/runCommand/.test(model), false, 'menu model has no command dispatch');
  const labelKeys = [...new Set(rows.map(row => row.key))].sort();
  assert.deepEqual(labelKeys, [...STANDARD_VIEWS.map(entry => entry.labelKey)].sort());
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  for (const catalog of [zh, en]) {
    for (const key of labelKeys) {
      assert.equal(typeof catalog[key], 'string', key);
      assert.ok(catalog[key].trim().length > 0, key);
    }
  }
});

test('the heads-up orientation files stay within the 1000-line code ceiling', async () => {
  for (const name of [DATA, TOOLBAR, 'domains/mechanical/headsup.ts']) {
    const source = await readModule(name);
    const lines = physicalLines(source);
    assert.ok(lines > 0 && lines <= 1000, `${name} is ${lines} lines`);
  }
});
