// Quick Access Toolbar placement contract (rounds 68/69/70).
//
// The official Quick Access Tools option moves the one QAT strip between the
// title/menu row and the mechanical CommandManager. The placement is
// presentation state persisted across restarts under one versioned key owned
// by the store (storage-level details live in `qat-location-persist.test.ts`);
// cross-window sync lives in the always-mounted `QatLocationStorageSync.tsx`
// component (`qat-location-storage-sync.test.ts`). Its pure rules are imported
// directly, while the component wiring is pinned as source contracts because
// the Node test runner has no JSX loader.
import test, { afterEach, beforeEach } from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { readCatalog, readModule } from './helpers.ts';
import {
  qatLocationSnapshot,
  qatShownInCommandManager,
  qatShownInTitleBar,
  resetQatLocation,
  setQatLocation,
  setQatLocationStorageForTests,
  subscribeQatLocation,
} from '../src/domains/ui/qat-location-store.ts';

const STORE = 'domains/ui/qat-location-store.ts';
const SYNC = 'domains/ui/QatLocationStorageSync.tsx';
const WORKSPACE = 'components/Workspace.tsx';
const QAT = 'components/QuickAccessToolbar.tsx';
const TITLEBAR = 'components/TitleBar.tsx';
const BAND = 'domains/ui/DomainRibbonBand.tsx';
const DIALOG = 'domains/ui/CommandManagerCustomizeDialog.tsx';
const CSS = 'domains/mechanical/mechanical-chrome.css';
const DIALOG_CSS = 'domains/ui/commandmanager-customize.css';
const CJK = /[\u3400-\u4dbf\u4e00-\u9fff\u3000-\u303f\uff00-\uffef]/;

function physicalLines(text) {
  return text.endsWith('\n') ? text.slice(0, -1).split('\n').length : text.split('\n').length;
}

function stripComments(source) {
  return source
    .replace(/\/\*[\s\S]*?\*\//g, '')
    .replace(/(^|[^:])\/\/[^\n]*/g, '$1');
}

function between(source, start, end) {
  const from = source.indexOf(start);
  assert.ok(from >= 0, `missing ${start}`);
  const to = source.indexOf(end, from);
  assert.ok(to > from, `missing ${end} after ${start}`);
  return source.slice(from, to);
}

function placement(overrides = {}) {
  return {
    location: 'menuBar',
    mechanical: true,
    ribbonVisible: true,
    commandManagerEnabled: true,
    viewer: false,
    ...overrides,
  };
}

beforeEach(() => {
  setQatLocationStorageForTests(null);
  resetQatLocation();
});
afterEach(() => {
  setQatLocationStorageForTests(null);
});

test('the store defaults to the menu bar and publishes immutable changes', () => {
  const initial = qatLocationSnapshot();
  assert.equal(initial.location, 'menuBar', 'the existing title-row placement is the default');
  assert.equal(Object.isFrozen(initial), true);

  let calls = 0;
  const unsubscribe = subscribeQatLocation(() => { calls += 1; });

  setQatLocation('menuBar');
  assert.equal(calls, 0, 'setting the current placement publishes nothing');
  assert.equal(qatLocationSnapshot(), initial, 'an unchanged snapshot stays referentially stable');

  setQatLocation('commandManager');
  assert.equal(calls, 1, 'a real move publishes once');
  const moved = qatLocationSnapshot();
  assert.equal(moved.location, 'commandManager');
  assert.equal(Object.isFrozen(moved), true);
  assert.notEqual(moved, initial);
  assert.equal(initial.location, 'menuBar', 'the previous snapshot is unchanged');

  setQatLocation('commandManager');
  assert.equal(calls, 1, 'repeating the same placement publishes nothing');

  resetQatLocation();
  assert.equal(calls, 2, 'reset publishes the default');
  assert.equal(qatLocationSnapshot().location, 'menuBar');

  unsubscribe();
  setQatLocation('commandManager');
  assert.equal(calls, 2, 'unsubscribed listeners are not called');
  resetQatLocation();
});

test('only the below mechanical CommandManager hosts the QAT; every other case falls back to the title', () => {
  assert.equal(qatShownInCommandManager(placement({ location: 'menuBar' })), false);
  assert.equal(qatShownInTitleBar(placement({ location: 'menuBar' })), true);

  assert.equal(qatShownInCommandManager(placement({ location: 'commandManager' })), true);
  assert.equal(qatShownInTitleBar(placement({ location: 'commandManager' })), false);

  // Other domain-ribbon profiles (BIM above band), the drafting ribbon and the
  // concept menu have no below-placed CommandManager: the title keeps the QAT.
  assert.equal(qatShownInCommandManager(placement({ location: 'commandManager', mechanical: false })), false);
  assert.equal(qatShownInTitleBar(placement({ location: 'commandManager', mechanical: false })), true);

  // A disabled CommandManager band is absent too: fall back instead of losing
  // the toolbar (Quick Access Tools cannot be turned off).
  assert.equal(qatShownInCommandManager(placement({ location: 'commandManager', commandManagerEnabled: false })), false);
  assert.equal(qatShownInTitleBar(placement({ location: 'commandManager', commandManagerEnabled: false })), true);

  // The explicit ribbon flag hides the whole top band: the title row keeps the
  // QAT rather than leaving it in a region that is not rendered.
  assert.equal(qatShownInCommandManager(placement({ location: 'commandManager', ribbonVisible: false })), false);
  assert.equal(qatShownInTitleBar(placement({ location: 'commandManager', ribbonVisible: false })), true);

  // The read-only viewer has no CommandManager band and keeps the title row
  // (with its OPEN-only QAT, per the existing viewer rule).
  assert.equal(qatShownInCommandManager(placement({ location: 'commandManager', viewer: true })), false);
  assert.equal(qatShownInTitleBar(placement({ location: 'commandManager', viewer: true })), true);
});

test('TitleBar renders the shared QAT only when the resolution is the title row', async () => {
  const titlebar = await readModule(TITLEBAR);
  assert.ok(titlebar.includes("import { QuickAccessToolbar } from './QuickAccessToolbar.tsx';"));
  assert.ok(titlebar.includes(
    'const qatLocation = useSyncExternalStore(subscribeQatLocation, qatLocationSnapshot, qatLocationSnapshot);',
  ));
  assert.ok(titlebar.includes(
    'const ribbonDisplay = useSyncExternalStore(subscribeRibbonDisplay, ribbonDisplaySnapshot, ribbonDisplaySnapshot);',
  ));
  assert.ok(titlebar.includes('const qatInCommandManager = qatShownInCommandManager({'));
  assert.ok(titlebar.includes('location: qatLocation.location,'));
  assert.ok(titlebar.includes('mechanical,'));
  assert.ok(titlebar.includes('ribbonVisible: shell.chromeVisibility.ribbon,'));
  assert.ok(titlebar.includes('commandManagerEnabled: ribbonDisplay.enabled,'));
  assert.ok(titlebar.includes('viewer,'));
  assert.ok(
    titlebar.includes('{qatInCommandManager ? null : <QuickAccessToolbar />}'),
    'the title row renders the shared QAT only when it is not in the CommandManager',
  );
  assert.equal(titlebar.includes('QatCustomizeMenu'), false, 'no second QAT copy in the title component');
  assert.equal(titlebar.includes("id: 'PLOT'"), false, 'the QAT entries live once in the shared component');
});

test('DomainRibbonBand mounts the same QAT under the CommandManager only for the commandManager placement', async () => {
  const band = await readModule(BAND);
  assert.ok(band.includes("import { QuickAccessToolbar } from '../../components/QuickAccessToolbar.tsx';"));
  assert.ok(band.includes(
    'const qatLocation = useSyncExternalStore(subscribeQatLocation, qatLocationSnapshot, qatLocationSnapshot);',
  ));
  assert.ok(band.includes('const qatInCommandManager = below && qatShownInCommandManager({'));
  assert.ok(band.includes('mechanical: below,'));
  assert.ok(band.includes('ribbonVisible: shell.chromeVisibility.ribbon,'));
  assert.ok(band.includes('commandManagerEnabled,'));
  assert.ok(band.includes('viewer: shell.viewerMode,'));
  const render = between(band, '{shell.toolbarVisible && qatInCommandManager ? (', ') : null}');
  assert.ok(render.includes('<div className="ribbon__qat-row">'));
  assert.ok(render.includes('<QuickAccessToolbar />'));

  const bandFirst = band.indexOf('{below ? band : tabStrip}');
  const stripSecond = band.indexOf('{below ? tabStrip : band}');
  const qatAt = band.indexOf('<QuickAccessToolbar />');
  assert.ok(
    bandFirst > 0 && bandFirst < stripSecond && stripSecond < qatAt,
    'below renders band → tab strip → QAT row, so the toolbar sits under the CommandManager',
  );
  assert.equal((band.match(/role="tablist"/g) ?? []).length, 1, 'one tablist, not a copy');
  // The arrow-key handler queries `[role="tab"]`; that selector is not a
  // second tab template, so count the JSX attribute occurrences only.
  assert.equal((band.match(/role="tab"(?!\])/g) ?? []).length, 1, 'one tab button template');
  assert.equal((band.match(/role="tabpanel"/g) ?? []).length, 1, 'one panel container');
  assert.equal(band.includes('QatCustomizeMenu'), false, 'the band reuses the shared QAT, no copy');
  assert.ok(
    band.indexOf('if (!commandManagerEnabled) return customizeDialog;') < qatAt,
    'a disabled CommandManager renders no band QAT, so the title fallback owns it',
  );
  assert.ok(band.indexOf('if (!active) return null;') < qatAt);
});

test('the shared QAT keeps the command order, groups, admission, viewer filter and customise menu', async () => {
  const qat = await readModule(QAT);
  const ids = ['NEW', 'OPEN', 'SAVE', 'PLOT', 'UNDO', 'REDO'];
  let last = -1;
  for (const id of ids) {
    const at = qat.indexOf(`id: '${id}'`);
    assert.ok(at > last, `${id} appears once in the expected order`);
    last = at;
    assert.ok(qat.includes(`action: () => shell.runCommand('${id}')`), `${id} keeps its shared dispatch`);
  }
  assert.ok(
    qat.includes("id: 'NEW', icon: 'new', labelKey: 'qat.new', action: () => shell.runCommand('NEW'), group: 'file'"),
  );
  assert.ok(
    qat.includes("id: 'OPEN', icon: 'open', labelKey: 'file.open', action: () => shell.runCommand('OPEN'), group: 'file'"),
  );
  assert.ok(
    qat.includes("id: 'SAVE', icon: 'save', labelKey: 'qat.save', action: () => shell.runCommand('SAVE'), group: 'file'"),
  );
  assert.ok(
    qat.includes("id: 'PLOT', icon: 'printer', labelKey: 'file.plot', action: () => shell.runCommand('PLOT'), group: 'file'"),
  );
  assert.ok(
    qat.includes("id: 'UNDO', icon: 'undo', labelKey: 'toolbar.undo', action: () => shell.runCommand('UNDO'), group: 'history'"),
  );
  assert.ok(
    qat.includes("id: 'REDO', icon: 'redo', labelKey: 'toolbar.redo', action: () => shell.runCommand('REDO'), group: 'history'"),
  );
  assert.ok(qat.includes('const domain = useRenderedDomain(shell.status);'));
  assert.ok(qat.includes("const mechanical = domain === 'mechanical';"));
  assert.ok(qat.includes("...(mechanical ? [{ id: 'PLOT'"));
  assert.ok(qat.includes("const visibleQat = viewer ? qat.filter(item => item.id === 'OPEN') : qat;"));
  assert.ok(qat.includes("const enabled = Boolean(item.action) && shell.canCommand(item.id);"));
  assert.ok(qat.includes('const startsGroup = index > 0 && visibleQat[index - 1]?.group !== item.group;'));
  assert.ok(qat.includes('return shell.toolbarVisible ? ('));
  assert.ok(qat.includes(`<div className="qat" role="toolbar" aria-label={t('qat.label')}>`));
  assert.ok(
    qat.indexOf('{viewer ? null : (') < qat.indexOf('<QatCustomizeMenu />'),
    'the customize menu stays hidden from the read-only viewer',
  );
  assert.ok(qat.includes('unavailableReasonKey(item.id, { status: shell.status, pending: shell.pending, domain })'));
});

test('the Toolbars page QAT section exposes the real placement radio group over the store', async () => {
  const dialog = await readModule(DIALOG);
  assert.ok(dialog.includes('subscribeQatLocation'));
  assert.ok(dialog.includes('qatLocationSnapshot'));
  assert.ok(dialog.includes('setQatLocation'));
  assert.ok(dialog.includes('const qatLocation = useSyncExternalStore('));

  const page = between(
    dialog,
    "{activeTab === 'toolbars' ? (",
    '<footer className="cm-customize__footer">',
  );
  assert.ok(page.includes('role="radiogroup"'));
  assert.ok(page.includes('aria-labelledby="cm-customize-qat-title"'));
  assert.equal((page.match(/name="cm-customize-qat-location"/g) ?? []).length, 2);
  assert.equal((page.match(/type="radio"/g) ?? []).length, 2);
  assert.ok(page.includes("checked={qatLocation.location === 'menuBar'}"));
  assert.ok(page.includes("checked={qatLocation.location === 'commandManager'}"));
  assert.ok(page.includes("onChange={() => setQatLocation('menuBar')}"));
  assert.ok(page.includes("onChange={() => setQatLocation('commandManager')}"));
  assert.ok(page.includes("t('ribbon.qat_in_menu_bar')"));
  assert.ok(page.includes("t('ribbon.qat_in_commandmanager')"));
  assert.ok(page.includes('type="checkbox"'), 'the existing QAT visibility checkbox remains');
  assert.ok(page.includes('checked={shell.toolbarVisible}'));
  assert.ok(page.includes('disabled={shell.viewerMode}'), 'the placement options follow viewer availability');
  assert.ok(page.includes("shell.runCommand(shell.toolbarVisible ? '-TOOLBAR HIDE' : 'TOOLBAR')"));
  assert.equal(
    (page.match(/runCommand\(/g) ?? []).length,
    1,
    'the placement radios dispatch no command; only the existing visibility checkbox does',
  );
});

test('the Toolbars reset restores the placement to the menu-bar default', async () => {
  const dialog = await readModule(DIALOG);
  assert.ok(dialog.includes("&& qatLocation.location === 'menuBar';"));
  const resetBody = between(
    dialog,
    'function resetToolbarsToDefaults(): void {',
    'function onTabKeyDown',
  );
  assert.ok(resetBody.includes("if (qatLocation.location !== 'menuBar') setQatLocation('menuBar');"));
  assert.ok(resetBody.includes('resetContextToolbar();'));
  assert.ok(resetBody.includes('if (!shell.toolbarVisible) shell.runCommand(QAT_SHOW_COMMAND);'));
});

test('the placement adds no command or IPC; the store owns its one key and the mounted sync owns the one storage listener', async () => {
  const files = [
    ['qat', await readModule(QAT)],
    ['titlebar', await readModule(TITLEBAR)],
    ['band', await readModule(BAND)],
    ['dialog', await readModule(DIALOG)],
  ];
  for (const [label, source] of files) {
    for (const token of ['invoke(', 'queueCadCommand', 'localStorage', 'sessionStorage', 'indexedDB', 'cad_command', 'fetch(', '@tauri-apps']) {
      assert.equal(source.includes(token), false, `${label} must not add ${token}`);
    }
  }
  const store = stripComments(await readModule(STORE));
  for (const token of ['invoke(', 'queueCadCommand', 'sessionStorage', 'indexedDB', 'cad_command', 'fetch(', '@tauri-apps']) {
    assert.equal(store.includes(token), false, `the store must not add ${token}`);
  }
  for (const token of ["from 'react'", 'document.', 'window.', 'addEventListener', 'runCommand']) {
    assert.equal(store.includes(token), false, `the store must not use ${token}`);
  }
  assert.equal(
    store.split('localStorage').length - 1,
    1,
    'the store reads the host localStorage getter exactly once (the guarded fallback)',
  );
  assert.equal(store.split('yacr.mechanical.qatLocation').length - 1, 1, 'the store names exactly one key');
  assert.equal(store.includes('QAT_LOCATION_STORAGE_VERSION = 1'), true);
  for (const access of ['storage.getItem(', 'storage.setItem(', 'storage.removeItem(']) {
    assert.equal(store.split(access).length - 1, 1, `the store has one ${access.trim()} call site`);
  }
  assert.equal((await readModule(QAT)).includes('addEventListener'), false, 'the QAT component adds no listener');
  assert.equal((await readModule(TITLEBAR)).includes('addEventListener'), false, 'TitleBar adds no listener');
  assert.equal(
    ((await readModule(BAND)).match(/addEventListener/g) ?? []).length,
    5,
    'the band keeps exactly its five existing listeners',
  );
  const sync = stripComments(await readModule(SYNC));
  assert.ok(
    sync.includes("window.addEventListener('storage', onStorage);"),
    'the always-mounted QAT location sync owns the one storage listener',
  );
  assert.ok(
    sync.includes("window.removeEventListener('storage', onStorage)"),
    'the mounted QAT location sync removes its storage listener',
  );
  assert.equal(sync.includes('yacr.mechanical.qatLocation'), false, 'the sync reuses the store key constant');
  const workspace = await readModule(WORKSPACE);
  assert.equal(
    (workspace.match(/<QatLocationStorageSync\s*\/>/g) ?? []).length,
    1,
    'Workspace mounts the always-present QAT location sync once',
  );
  assert.equal(
    (workspace.match(/window\.addEventListener/g) ?? []).length,
    0,
    'Workspace adds no window listener itself',
  );
  const dialog = await readModule(DIALOG);
  assert.equal(
    [...dialog.matchAll(/runCommand\(/g)].length,
    3,
    'the dialog keeps its three existing command call sites',
  );
});

test('the two placement labels exist in both catalogs', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  assert.equal(zh['ribbon.qat_in_menu_bar'], '在菜单栏中显示');
  assert.equal(en['ribbon.qat_in_menu_bar'], 'Show in the Menu Bar');
  assert.equal(zh['ribbon.qat_in_commandmanager'], '在 CommandManager 中显示');
  assert.equal(en['ribbon.qat_in_commandmanager'], 'Show in the CommandManager');
  assert.deepEqual(Object.keys(zh).sort(), Object.keys(en).sort(), 'both catalogs share one key set');
});

test('the CommandManager QAT row and dialog radios stay mechanical-scoped and under the file-size gate', async () => {
  const css = await readModule(CSS);
  const rule = css.match(
    /:root\[data-domain="mechanical"\] \.domain-ribbon--tabs-below \.ribbon__qat-row\s*\{([^}]*)\}/,
  );
  assert.ok(rule, 'the QAT row rule exists');
  assert.match(rule[1], /display:\s*flex;/);
  assert.match(rule[1], /align-items:\s*center;/);
  assert.match(rule[1], /background:\s*var\(--mech-band\);/);
  assert.match(rule[1], /border-bottom:\s*1px solid var\(--mech-rule\);/);
  assert.equal(/\border\s*:/.test(rule[1]), false, 'placement comes from the DOM, not CSS order');

  const dialogCss = await readModule(DIALOG_CSS);
  assert.ok(dialogCss.includes('.cm-customize__qat-location'));
  assert.ok(dialogCss.includes('input[type="radio"]'));
  for (const [label, text] of [
    ['mechanical-chrome.css', css],
    ['commandmanager-customize.css', dialogCss],
    ['QuickAccessToolbar.tsx', await readModule(QAT)],
    ['qat-location-store.ts', await readModule(STORE)],
    ['qat-location.test.ts', await readFile(new URL(import.meta.url), 'utf8')],
  ]) {
    const lines = physicalLines(text);
    assert.ok(lines > 0 && lines <= 1000, `${label} has ${lines} lines`);
  }
  assert.equal(CJK.test(await readModule(QAT)), false, 'QuickAccessToolbar.tsx has no hardcoded CJK');
  assert.equal(CJK.test(await readModule(STORE)), false, 'qat-location-store.ts has no hardcoded CJK');
});
