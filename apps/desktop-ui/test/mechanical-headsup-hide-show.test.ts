// The mechanical heads-up hide/show menu: one eye dropdown with the four real
// session-visibility commands, opened through the shared ContextMenu.
//
// Pure model tests and source checks only; no DOM and no browser.
import test from 'node:test';
import assert from 'node:assert/strict';
import {
  HEADSUP_HIDE_OBJECTS_ID,
  HEADSUP_HIDE_SHOW_COMMANDS,
  HEADSUP_HIDE_SHOW_SECTION_ID,
  HEADSUP_ISOLATE_OBJECTS_ID,
  HEADSUP_SHOW_OBJECTS_ID,
  HEADSUP_UNISOLATE_OBJECTS_ID,
  headsupHideShowCommandForMenuId,
  headsupHideShowEnabled,
  headsupHideShowMenu,
} from '../src/domains/mechanical/headsup-hide-show.ts';
import { MECHANICAL_HEADSUP_ITEMS } from '../src/domains/mechanical/headsup.ts';
import { admitCommandText, setCommandCatalog } from '../src/commands/commands.ts';
import { commandOwnerDomains } from '../src/commands/command-domains.ts';
import { HOST_NAMES, readCatalog, readModule } from './helpers.ts';

setCommandCatalog(HOST_NAMES);

const TOOLBAR = 'domains/mechanical/HeadsUpToolbar.tsx';
const MODEL = 'domains/mechanical/headsup-hide-show.ts';
const SHARED_MENU = 'components/ContextMenu.tsx';
const DOC_WITHOUT_SELECTION = {
  documentLabel: 'untitled',
  loading: false,
  canOpen: true,
  canNew: true,
  canSave: true,
  canPlot: true,
  canFit: true,
  selection: null,
};
const DOC_WITH_ONE_SELECTED = {
  ...DOC_WITHOUT_SELECTION,
  selection: { count: 1 },
};

function items(menu) {
  return menu.sections.flatMap(section => section.items);
}

function physicalLines(source) {
  return source.endsWith('\n') ? source.slice(0, -1).split('\n').length : source.split('\n').length;
}

test('the hide/show menu lists the four visibility commands with stable ids and keys', () => {
  const menu = headsupHideShowMenu(() => false);
  assert.deepEqual(menu.sections.map(section => section.id), [HEADSUP_HIDE_SHOW_SECTION_ID]);
  assert.equal(HEADSUP_HIDE_SHOW_SECTION_ID, 'headsup.hide_show');
  assert.equal(HEADSUP_HIDE_OBJECTS_ID, 'headsup.hideobjects');
  assert.equal(HEADSUP_SHOW_OBJECTS_ID, 'headsup.showobjects');
  assert.equal(HEADSUP_ISOLATE_OBJECTS_ID, 'headsup.isolateobjects');
  assert.equal(HEADSUP_UNISOLATE_OBJECTS_ID, 'headsup.unisolateobjects');
  assert.deepEqual([...HEADSUP_HIDE_SHOW_COMMANDS], [
    'HIDEOBJECTS',
    'SHOWOBJECTS',
    'ISOLATEOBJECTS',
    'UNISOLATEOBJECTS',
  ]);
  const rows = items(menu);
  assert.deepEqual(rows.map(row => [row.id, row.key, row.command, row.enabled]), [
    ['headsup.hideobjects', 'draw.kind.hideobjects', 'HIDEOBJECTS', false],
    ['headsup.showobjects', 'draw.kind.showobjects', 'SHOWOBJECTS', false],
    ['headsup.isolateobjects', 'draw.kind.isolateobjects', 'ISOLATEOBJECTS', false],
    ['headsup.unisolateobjects', 'draw.kind.unisolateobjects', 'UNISOLATEOBJECTS', false],
  ]);
});

test('per-command availability drives enabled and disabled rows stay visible', () => {
  const asked = [];
  const menu = headsupHideShowMenu(command => {
    asked.push(command);
    return command === 'SHOWOBJECTS';
  });
  assert.deepEqual(asked, ['HIDEOBJECTS', 'SHOWOBJECTS', 'ISOLATEOBJECTS', 'UNISOLATEOBJECTS']);
  const rows = items(menu);
  assert.equal(rows.length, 4);
  assert.deepEqual(rows.map(row => [row.id, row.enabled]), [
    ['headsup.hideobjects', false],
    ['headsup.showobjects', true],
    ['headsup.isolateobjects', false],
    ['headsup.unisolateobjects', false],
  ]);
  const all = headsupHideShowMenu(() => true);
  assert.ok(items(all).every(row => row.enabled === true));
  const none = headsupHideShowMenu(() => false);
  assert.ok(items(none).every(row => row.enabled === false));
});

test('hide/show use the eye glyphs and isolate/unisolate use the layers glyph', () => {
  assert.deepEqual(
    items(headsupHideShowMenu(() => false)).map(row => row.icon),
    ['eyeOff', 'eye', 'layers', 'layers'],
  );
  assert.deepEqual(
    items(headsupHideShowMenu(() => true)).map(row => row.icon),
    ['eyeOff', 'eye', 'layers', 'layers'],
  );
});

test('the eye button is enabled when at least one visibility command is admitted', () => {
  assert.equal(headsupHideShowEnabled(() => false), false);
  for (const command of ['HIDEOBJECTS', 'SHOWOBJECTS', 'ISOLATEOBJECTS', 'UNISOLATEOBJECTS']) {
    assert.equal(headsupHideShowEnabled(admitted => admitted === command), true, command);
  }
  assert.equal(headsupHideShowEnabled(() => true), true);
});

test('each menu item id maps to its visibility command and nothing else', () => {
  assert.equal(headsupHideShowCommandForMenuId('headsup.hideobjects'), 'HIDEOBJECTS');
  assert.equal(headsupHideShowCommandForMenuId('headsup.showobjects'), 'SHOWOBJECTS');
  assert.equal(headsupHideShowCommandForMenuId('headsup.isolateobjects'), 'ISOLATEOBJECTS');
  assert.equal(headsupHideShowCommandForMenuId('headsup.unisolateobjects'), 'UNISOLATEOBJECTS');
  assert.equal(headsupHideShowCommandForMenuId('headsup.view.top'), null);
  assert.equal(headsupHideShowCommandForMenuId('mechanical.headsup.hide'), null);
  assert.equal(headsupHideShowCommandForMenuId(''), null);
});

test('the old independent hide/show buttons are gone from the heads-up rows', () => {
  const ids = MECHANICAL_HEADSUP_ITEMS.map(item => item.id);
  assert.equal(ids.includes('mechanical.headsup.hide'), false);
  assert.equal(ids.includes('mechanical.headsup.show'), false);
  const eye = MECHANICAL_HEADSUP_ITEMS.find(item => item.id === 'mechanical.headsup.hide_show');
  assert.ok(eye, 'the single eye menu entry exists');
  assert.equal(eye.labelKey, 'toolbar.hide_show');
  assert.equal(eye.icon, 'eye');
  assert.equal(eye.group, 'hideShow');
  assert.equal(eye.menu, 'hideShow');
  assert.equal(eye.command, undefined);
  assert.equal(eye.standardView, undefined);
});

test('the eye button opens the portalled shared menu and reads real admission', async () => {
  const source = await readModule(TOOLBAR);
  assert.ok(source.includes("import { createPortal } from 'react-dom'"));
  assert.ok(source.includes("import { ContextMenu } from '../../components/ContextMenu.tsx'"));
  assert.ok(source.includes('headsupHideShowEnabled(command => shell.canCommand(command))'));
  assert.ok(source.includes('headsupHideShowMenu(command => shell.canCommand(command))'));
  assert.ok(source.includes('const isHideShow = button.id === MECHANICAL_HEADSUP_HIDE_SHOW_ID;'));
  assert.ok(source.includes("aria-haspopup={isMenu ? 'menu' : undefined}"));
  assert.ok(source.includes('aria-expanded={isMenu ? menuOpen : undefined}'));
  assert.ok(source.includes(
    'const menuOpen = isOrientation ? orientationAnchor !== null : isHideShow ? hideShowAnchor !== null : viewSettingsAnchor !== null;',
  ));
  assert.ok(source.includes('setHideShowAnchor({ x: rect.left, y: rect.bottom })'));
  assert.ok(source.includes('anchor={hideShowAnchor}'));
  assert.ok(source.includes('document.body'));
  assert.equal(source.includes("'HIDEOBJECTS'"), false, 'the toolbar carries no hardcoded command');
  assert.equal(source.includes('"HIDEOBJECTS"'), false, 'the toolbar carries no hardcoded command');
  assert.equal(source.includes("'SHOWOBJECTS'"), false, 'the toolbar carries no hardcoded command');
  assert.equal(source.includes('"SHOWOBJECTS"'), false, 'the toolbar carries no hardcoded command');
  assert.equal(source.includes("'ISOLATEOBJECTS'"), false, 'the toolbar carries no hardcoded command');
  assert.equal(source.includes('"ISOLATEOBJECTS"'), false, 'the toolbar carries no hardcoded command');
  assert.equal(source.includes("'UNISOLATEOBJECTS'"), false, 'the toolbar carries no hardcoded command');
  assert.equal(source.includes('"UNISOLATEOBJECTS"'), false, 'the toolbar carries no hardcoded command');
});

test('chosen rows close the menu and run the mapped command through runCommand', async () => {
  const source = await readModule(TOOLBAR);
  const menuStart = source.indexOf('menu={headsupHideShowMenu(');
  assert.ok(menuStart >= 0, 'the hide/show menu is wired');
  const start = source.indexOf('onRun={item => {', menuStart);
  const end = source.indexOf('onDismiss=', start);
  assert.ok(start > menuStart && end > start, 'the hide/show onRun is distinct');
  const onRun = source.slice(start, end);
  assert.ok(onRun.includes('setHideShowAnchor(null)'));
  assert.ok(onRun.includes('const command = headsupHideShowCommandForMenuId(item.id);'));
  assert.ok(onRun.includes('if (command !== null) shell.runCommand(command);'));
  assert.equal(onRun.includes("'HIDEOBJECTS'"), false);
  assert.equal(onRun.includes("'SHOWOBJECTS'"), false);
  assert.equal(onRun.includes("'ISOLATEOBJECTS'"), false);
  assert.equal(onRun.includes("'UNISOLATEOBJECTS'"), false);
  assert.ok(source.includes('onDismiss={() => setHideShowAnchor(null)}'));
});

test('a disabled row cannot run: the shared ContextMenu is the only dispatcher', async () => {
  const shared = await readModule(SHARED_MENU);
  assert.ok(shared.includes('onClick={() => { if (!disabled) onRun(item); }}'));
  assert.ok(shared.includes('if (item?.enabled === true) onRun(item);'));
  const model = await readModule(MODEL);
  assert.equal(/runCommand|onRun|invoke|fetch/.test(model), false, 'the model never dispatches');
});

test('re-clicking the eye button while open does not immediately reopen it', async () => {
  const source = await readModule(TOOLBAR);
  assert.ok(source.includes('const hideShowOpenRef = useRef(false);'));
  assert.ok(source.includes('const suppressHideShowClickRef = useRef(false);'));
  assert.ok(source.includes('hideShowOpenRef.current = hideShowAnchor !== null;'));
  assert.ok(source.includes('suppressHideShowClickRef.current = hideShowOpenRef.current;'));
  const branchStart = source.indexOf('if (isHideShow) {');
  const branchEnd = source.indexOf('if (button.standardView)', branchStart);
  assert.ok(branchStart >= 0 && branchEnd > branchStart);
  const branch = source.slice(branchStart, branchEnd);
  const suppress = branch.indexOf('if (suppressHideShowClickRef.current && event.detail !== 0) {');
  const open = branch.indexOf('setHideShowAnchor({ x: rect.left, y: rect.bottom });');
  assert.ok(suppress >= 0, 'the pointer press is suppressed');
  assert.ok(open > suppress, 'the suppression guard precedes the reopen');
  assert.ok(branch.slice(suppress, open).includes('return;'), 'a suppressed click returns before reopening');
  assert.equal(branch.includes('runCommand'), false, 'the menu button opens instead of running');
});

test('Escape, outside presses, keyboard and focus stay with the shared ContextMenu', async () => {
  const source = await readModule(TOOLBAR);
  assert.ok(source.includes('<ContextMenu'));
  assert.ok(source.includes('anchor={hideShowAnchor}'));
  assert.ok(source.includes('onDismiss={() => setHideShowAnchor(null)}'));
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
  const shared = await readModule(SHARED_MENU);
  assert.ok(shared.includes("key === 'Escape'"));
  assert.ok(shared.includes("document.addEventListener('pointerdown', onPointerDown, true)"));
  assert.ok(shared.includes("rootRef.current?.focus?.({ preventScroll: true })"));
  assert.ok(shared.includes("window.addEventListener('keydown', onKeyDown, true)"));
});

test('the hide/show model is DOM-free, pure and adds no command, IPC or storage', async () => {
  const model = await readModule(MODEL);
  assert.equal(/\b(window|document)\b/.test(model), false, 'menu model is DOM-free');
  assert.equal(/[\u3400-\u9fff\uf900-\ufaff]/.test(model), false, 'no hardcoded CJK');
  assert.equal(/@tauri-apps/.test(model), false, 'no Tauri import');
  assert.equal(
    /\b(localStorage|sessionStorage|indexedDB|fetch|invoke|XMLHttpRequest|WebSocket)\b/.test(model),
    false,
    'no IPC or storage',
  );
  const toolbar = await readModule(TOOLBAR);
  for (const banned of ['invoke(', '@tauri-apps', 'localStorage', 'sessionStorage', 'indexedDB', "'cad_command'", '"cad_command"', 'fetch(']) {
    assert.equal(toolbar.includes(banned), false, `the toolbar must not add ${banned}`);
  }
  assert.equal(/[\u3400-\u9fff\uf900-\ufaff]/.test(toolbar), false, 'no hardcoded CJK');
});

test('the hide/show labels resolve in both catalogs without changing draw.kind copy', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  for (const catalog of [zh, en]) {
    for (const key of [
      'toolbar.hide_show',
      'draw.kind.hideobjects',
      'draw.kind.showobjects',
      'draw.kind.isolateobjects',
      'draw.kind.unisolateobjects',
    ]) {
      assert.equal(typeof catalog[key], 'string', key);
      assert.ok(catalog[key].trim().length > 0, key);
    }
  }
  assert.equal(zh['toolbar.hide_show'], '隐藏/显示');
  assert.equal(en['toolbar.hide_show'], 'Hide/Show');
  assert.equal(zh['draw.kind.hideobjects'], '隐藏对象');
  assert.equal(zh['draw.kind.showobjects'], '显示对象');
  assert.equal(en['draw.kind.hideobjects'], 'Hide Objects');
  assert.equal(en['draw.kind.showobjects'], 'Show Objects');
  assert.equal(zh['draw.kind.isolateobjects'], '隔离对象');
  assert.equal(zh['draw.kind.unisolateobjects'], '取消对象隔离');
  assert.equal(en['draw.kind.isolateobjects'], 'Isolate Objects');
  assert.equal(en['draw.kind.unisolateobjects'], 'Unhide All Objects');
});

test('the four visibility commands are real and admitted through the shared path', () => {
  for (const command of ['HIDEOBJECTS', 'SHOWOBJECTS', 'ISOLATEOBJECTS', 'UNISOLATEOBJECTS']) {
    assert.ok(HOST_NAMES.includes(command), `${command} is in the host vocabulary`);
    assert.deepEqual([...commandOwnerDomains(command)], [], `${command} is shared base`);
  }
  assert.deepEqual(admitCommandText('ISOLATEOBJECTS', { status: DOC_WITH_ONE_SELECTED, domain: 'mechanical' }), {
    kind: 'admitted',
    command: 'ISOLATEOBJECTS',
    reasonKey: null,
  });
  assert.deepEqual(admitCommandText('ISOLATEOBJECTS', { status: DOC_WITHOUT_SELECTION, domain: 'mechanical' }), {
    kind: 'unavailable',
    command: 'ISOLATEOBJECTS',
    reasonKey: 'draw.kind.isolateobjects.hint',
  });
  assert.deepEqual(admitCommandText('UNISOLATEOBJECTS', { status: DOC_WITHOUT_SELECTION, domain: 'mechanical' }), {
    kind: 'admitted',
    command: 'UNISOLATEOBJECTS',
    reasonKey: null,
  });
  for (const domain of ['cad2d', 'bim', 'concept', 'mechanical']) {
    assert.equal(
      admitCommandText('ISOLATEOBJECTS', { status: DOC_WITH_ONE_SELECTED, domain }).kind,
      'admitted',
      `${domain}: ISOLATEOBJECTS is shared base`,
    );
    assert.equal(
      admitCommandText('UNISOLATEOBJECTS', { status: DOC_WITHOUT_SELECTION, domain }).kind,
      'admitted',
      `${domain}: UNISOLATEOBJECTS is shared base`,
    );
  }
});

test('the heads-up hide/show files stay within the 1000-line code ceiling', async () => {
  for (const name of [MODEL, TOOLBAR, 'domains/mechanical/headsup.ts']) {
    const source = await readModule(name);
    const lines = physicalLines(source);
    assert.ok(lines > 0 && lines <= 1000, `${name} is ${lines} lines`);
  }
});
