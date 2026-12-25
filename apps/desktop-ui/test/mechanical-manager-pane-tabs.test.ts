// Manager Pane tab customization (rounds 27/28): four real primary manager
// tabs, a visibility store that persists only hidden primary ids in one
// versioned localStorage entry, the tab's Customize... context menu and the
// Customize Manager Pane Tabs dialog. Pure data/store tests import the modules
// directly; the TSX wiring is a source-level contract because the Node test
// runner has no JSX loader. Storage is an in-memory fake; no DOM or host is
// touched.
import test, { afterEach, beforeEach } from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { readCatalog, readModule } from './helpers.ts';
import {
  MECHANICAL_MANAGER_CUSTOMIZE_ITEM_ID,
  MECHANICAL_MANAGER_CUSTOMIZE_KEY,
  MECHANICAL_MANAGER_CUSTOMIZE_TABS_KEY,
  MECHANICAL_MANAGER_MENU_SECTION,
  MECHANICAL_MANAGER_TABS,
  isPrimaryManagerTab,
  managerTabContextMenu,
  managerTabCustomizeItem,
  visibleManagerTabs,
} from '../src/domains/mechanical/manager-tabs.ts';
import {
  MANAGER_PANE_TABS_STORAGE_KEY,
  MANAGER_PANE_TABS_STORAGE_VERSION,
  managerTabVisible,
  managerTabsSnapshot,
  parseManagerTabsStorage,
  reloadManagerTabsForTests,
  resetManagerTabs,
  setManagerTabVisible,
  setManagerTabsStorageForTests,
  subscribeManagerTabs,
  toggleManagerTab,
} from '../src/domains/mechanical/manager-tabs-store.ts';
import {
  mechanicalManagerSnapshot,
  setMechanicalManager,
} from '../src/domains/mechanical/manager-store.ts';

const DATA = 'domains/mechanical/manager-tabs.ts';
const STORE = 'domains/mechanical/manager-tabs-store.ts';
const DIALOG = 'domains/mechanical/ManagerPaneTabsDialog.tsx';
const CSS = 'domains/mechanical/mechanical-manager-pane-tabs.css';
const TRAY = 'domains/ui/DomainTray.tsx';

const IDS = [
  'mechanical.tree',
  'mechanical.properties',
  'mechanical.configurations',
  'mechanical.display',
];

beforeEach(() => {
  setManagerTabsStorageForTests(null);
  resetManagerTabs();
  setMechanicalManager('mechanical.tree');
});

afterEach(() => {
  resetManagerTabs();
  setMechanicalManager('mechanical.tree');
  setManagerTabsStorageForTests(undefined);
});

function memoryStorage(initial = {}) {
  const entries = new Map(Object.entries(initial));
  const writes = [];
  const removes = [];
  return {
    entries,
    writes,
    removes,
    getItem(key) {
      return entries.has(key) ? entries.get(key) : null;
    },
    setItem(key, value) {
      writes.push({ key, value });
      entries.set(key, value);
    },
    removeItem(key) {
      removes.push(key);
      entries.delete(key);
    },
  };
}

function stripComments(source) {
  return source
    .replace(/\/\*[\s\S]*?\*\//g, '')
    .replace(/(^|[^:])\/\/[^\n]*/g, '$1');
}

function stripCssComments(css) {
  return css.replace(/\/\*[\s\S]*?\*\//g, '');
}

function physicalLines(text) {
  return text.endsWith('\n') ? text.slice(0, -1).split('\n').length : text.split('\n').length;
}

test('the four real primary manager tabs are pure data in strip order', async () => {
  assert.deepEqual(MECHANICAL_MANAGER_TABS.map(tab => tab.id), IDS);
  assert.deepEqual(
    MECHANICAL_MANAGER_TABS.map(tab => tab.labelKey),
    [
      'mechanical.manager.feature',
      'mechanical.manager.property',
      'mechanical.manager.configuration',
      'mechanical.manager.display',
    ],
  );
  assert.deepEqual(MECHANICAL_MANAGER_TABS.map(tab => tab.icon), ['view', 'properties', 'layers', 'palette']);
  assert.equal(Object.isFrozen(MECHANICAL_MANAGER_TABS), true);
  for (const tab of MECHANICAL_MANAGER_TABS) assert.equal(Object.isFrozen(tab), true, `${tab.id} is frozen`);
  assert.equal(
    MECHANICAL_MANAGER_TABS.some(tab => /dimxpert/i.test(tab.id) || /dimxpert/i.test(tab.labelKey)),
    false,
    'no fifth DimXpertManager row is fabricated',
  );
  assert.equal(MECHANICAL_MANAGER_TABS.length, 4);
  assert.equal(isPrimaryManagerTab('mechanical.tree'), true);
  assert.equal(isPrimaryManagerTab('mechanical.mates'), false);
  assert.equal(isPrimaryManagerTab(''), false);
  assert.deepEqual(visibleManagerTabs(new Set()).map(tab => tab.id), IDS);
  assert.deepEqual(
    visibleManagerTabs(new Set(['mechanical.properties'])).map(tab => tab.id),
    IDS.filter(id => id !== 'mechanical.properties'),
  );
  assert.deepEqual(
    visibleManagerTabs(new Set(['not-a-tab'])).map(tab => tab.id),
    IDS,
    'unknown hidden ids have no effect',
  );

  const source = stripComments(await readModule(DATA));
  for (const token of [
    'invoke(', '@tauri-apps', 'localStorage', 'sessionStorage', 'indexedDB', 'cad_command', "from 'react'", 'fetch(',
  ]) {
    assert.equal(source.includes(token), false, `the data module must not use ${token}`);
  }
  assert.doesNotMatch(source, /[\u4e00-\u9fff]/, 'the data module carries no hard-coded Chinese copy');
});

test('the tab shortcut menu offers one command-free Customize row', async () => {
  const menu = managerTabContextMenu();
  assert.equal(menu.sections.length, 1);
  assert.equal(menu.sections[0].id, MECHANICAL_MANAGER_MENU_SECTION);
  const items = menu.sections[0].items;
  assert.equal(items.length, 1, 'the menu has exactly one row');
  const item = items[0];
  assert.equal(item.id, MECHANICAL_MANAGER_CUSTOMIZE_ITEM_ID);
  assert.equal(item.id, 'manager-tabs.customize');
  assert.equal(item.key, MECHANICAL_MANAGER_CUSTOMIZE_KEY);
  assert.equal(item.key, 'mechanical.manager.customize');
  assert.equal(item.command, null, 'the row is not a CAD command');
  assert.equal(item.enabled, true, 'the row is always enabled');
  assert.equal(item.icon, 'settings', 'the row carries the settings glyph');
  assert.equal(item.checked, undefined, 'the row is an action, not a checkable state');
  assert.equal(item.pendingKey, undefined, 'the row is not pending');
  assert.notEqual(managerTabCustomizeItem(), item, 'each menu build gets a fresh row');

  const source = stripComments(await readModule(DATA));
  for (const token of [
    'invoke(', 'queueCadCommand', 'localStorage', 'sessionStorage', 'indexedDB', 'cad_command', 'fetch(', '@tauri-apps',
  ]) {
    assert.equal(source.includes(token), false, `the helper must not use ${token}`);
  }
});

test('the visibility store starts with all four visible and publishes immutable changes', () => {
  resetManagerTabs();
  const initial = managerTabsSnapshot();
  assert.equal(initial.hidden.size, 0);
  assert.equal(Object.isFrozen(initial), true);
  for (const id of IDS) assert.equal(managerTabVisible(id), true, `${id} starts visible`);
  assert.equal(managerTabVisible('mechanical.mates'), false, 'secondary managers are not customizable here');

  let calls = 0;
  const unsubscribe = subscribeManagerTabs(() => { calls += 1; });
  assert.equal(setManagerTabVisible('mechanical.properties', false), true);
  assert.equal(calls, 1);
  const hidden = managerTabsSnapshot();
  assert.notEqual(hidden, initial);
  assert.equal(Object.isFrozen(hidden), true);
  assert.deepEqual([...hidden.hidden], ['mechanical.properties']);
  assert.equal(initial.hidden.size, 0, 'the previous snapshot is not mutated');
  assert.equal(managerTabVisible('mechanical.properties'), false);
  assert.equal(managerTabVisible('mechanical.tree'), true);

  assert.equal(setManagerTabVisible('mechanical.properties', false), false, 'repeating the same state publishes nothing');
  assert.equal(setManagerTabVisible('mechanical.mates', false), false, 'unknown ids are refused');
  assert.equal(setManagerTabVisible('', true), false, 'empty ids are refused');
  assert.equal(calls, 1);

  assert.equal(setManagerTabVisible('mechanical.properties', true), true);
  assert.equal(calls, 2);
  assert.equal(managerTabVisible('mechanical.properties'), true);
  assert.equal(managerTabsSnapshot().hidden.size, 0);

  unsubscribe();
  setManagerTabVisible('mechanical.display', false);
  assert.equal(calls, 2, 'unsubscribe stops notifications');
  resetManagerTabs();
  assert.equal(managerTabsSnapshot().hidden.size, 0);
});

test('hiding the active primary manager switches to the first visible primary', () => {
  resetManagerTabs();
  setMechanicalManager('mechanical.tree');
  assert.equal(mechanicalManagerSnapshot().active, 'mechanical.tree');
  assert.equal(setManagerTabVisible('mechanical.properties', false), true);
  assert.equal(
    mechanicalManagerSnapshot().active,
    'mechanical.tree',
    'hiding an inactive tab keeps the active manager',
  );
  assert.equal(setManagerTabVisible('mechanical.tree', false), true);
  assert.equal(
    mechanicalManagerSnapshot().active,
    'mechanical.configurations',
    'the first still-visible primary is selected',
  );
  assert.equal(managerTabVisible('mechanical.tree'), false);

  // A secondary manager is not pulled into the primary fallback.
  setMechanicalManager('mechanical.mates');
  assert.equal(setManagerTabVisible('mechanical.display', false), true);
  assert.equal(
    mechanicalManagerSnapshot().active,
    'mechanical.mates',
    'hiding a primary while a secondary is active leaves that secondary active',
  );

  assert.equal(toggleManagerTab('mechanical.tree'), true);
  assert.equal(managerTabVisible('mechanical.tree'), true);
  assert.equal(mechanicalManagerSnapshot().active, 'mechanical.mates');
});

test('the store never hides the last visible manager', () => {
  resetManagerTabs();
  setManagerTabVisible('mechanical.properties', false);
  setManagerTabVisible('mechanical.configurations', false);
  setManagerTabVisible('mechanical.display', false);
  assert.deepEqual(visibleManagerTabs(managerTabsSnapshot().hidden).map(tab => tab.id), ['mechanical.tree']);
  const before = managerTabsSnapshot();
  let calls = 0;
  const unsubscribe = subscribeManagerTabs(() => { calls += 1; });
  assert.equal(setManagerTabVisible('mechanical.tree', false), false, 'hiding the last visible manager is refused');
  assert.equal(toggleManagerTab('mechanical.tree'), false, 'toggling the last visible manager is refused');
  assert.equal(calls, 0, 'a refused hide publishes nothing');
  assert.equal(managerTabsSnapshot(), before);
  assert.equal(managerTabVisible('mechanical.tree'), true);
  assert.equal(mechanicalManagerSnapshot().active, 'mechanical.tree');
  unsubscribe();
  resetManagerTabs();
  assert.deepEqual(visibleManagerTabs(managerTabsSnapshot().hidden).map(tab => tab.id), IDS);
});

test('reset restores every primary manager and is a no-op at the default', () => {
  resetManagerTabs();
  const initial = managerTabsSnapshot();
  let calls = 0;
  const unsubscribe = subscribeManagerTabs(() => { calls += 1; });
  resetManagerTabs();
  assert.equal(calls, 0, 'reset at the default publishes nothing');
  setManagerTabVisible('mechanical.tree', false);
  assert.equal(calls, 1);
  resetManagerTabs();
  assert.equal(calls, 2);
  assert.equal(managerTabsSnapshot().hidden.size, 0);
  assert.equal(managerTabsSnapshot(), initial, 'reset returns to the default snapshot');
  resetManagerTabs();
  assert.equal(calls, 2);
  unsubscribe();
});

test('the visibility store owns exactly one localStorage key and no IPC, command or React path', async () => {
  const store = stripComments(await readModule(STORE));
  for (const banned of [
    'invoke(', '@tauri-apps', 'sessionStorage', 'indexedDB', 'fetch(',
    "'cad_command'", '"cad_command"', "from 'react'", 'document.', 'window.',
  ]) {
    assert.equal(store.includes(banned), false, `the store must not add ${banned}`);
  }
  assert.equal(MANAGER_PANE_TABS_STORAGE_KEY, 'yacr.mechanical.managerPaneTabs');
  assert.equal(MANAGER_PANE_TABS_STORAGE_VERSION, 2);
  assert.equal(
    (store.match(/\.localStorage/g) ?? []).length,
    1,
    'the only host surface is one localStorage lookup',
  );
  assert.doesNotMatch(store, /\blocalStorage\.(getItem|setItem|removeItem)\(/, 'the store goes through the resolved handle');
  const keyLiterals = [...store.matchAll(/'(yacr\.[^']+)'/g)].map(match => match[1]);
  assert.deepEqual(keyLiterals, [MANAGER_PANE_TABS_STORAGE_KEY], 'the store names one yacr.* key');
  assert.ok(store.includes('storage.getItem(MANAGER_PANE_TABS_STORAGE_KEY)'), 'reads go through the single key');
  assert.ok(store.includes('storage.setItem(MANAGER_PANE_TABS_STORAGE_KEY'), 'writes go through the single key');
  assert.ok(store.includes('storage.removeItem(MANAGER_PANE_TABS_STORAGE_KEY)'), 'reset clears the same key');
  for (const bannedStorageCall of ['storage.clear(', 'storage.key(', 'Storage.key']) {
    assert.equal(store.includes(bannedStorageCall), false, `the store must not call ${bannedStorageCall}`);
  }
  assert.doesNotMatch(store, /[\u4e00-\u9fff]/, 'the store carries no hard-coded Chinese copy');
  assert.match(store, /mechanicalManagerSnapshot\(\)\.active === id/, 'the active manager is read from the shared manager store');
  assert.match(store, /setMechanicalManager\(next\.id\)/, 'hiding the active manager switches through the shared manager store');
  assert.match(store, /visibleManagerTabs\(hidden\)\.length <= 1/, 'the last-visible guard counts the real visible tabs');
});

test('visibility changes persist only the hidden primary ids under one versioned key', () => {
  const storage = memoryStorage();
  setManagerTabsStorageForTests(storage);
  setMechanicalManager('mechanical.configurations');
  assert.equal(managerTabsSnapshot().hidden.size, 0);
  assert.equal(storage.writes.length, 0, 'hydrating an empty store writes nothing');
  assert.equal(storage.removes.length, 0);

  assert.equal(setManagerTabVisible('mechanical.properties', false), true);
  assert.equal(storage.writes.length, 1);
  assert.equal(storage.writes[0].key, MANAGER_PANE_TABS_STORAGE_KEY);
  const first = JSON.parse(storage.writes[0].value);
  assert.deepEqual(Object.keys(first).sort(), ['hidden', 'order', 'version']);
  assert.equal(first.version, 2);
  assert.deepEqual(first.hidden, ['mechanical.properties']);
  assert.deepEqual(first.order, IDS, 'the full primary order is stored with hidden ids');
  assert.equal('active' in first, false, 'the active manager is never persisted');

  assert.equal(setManagerTabVisible('mechanical.display', false), true);
  assert.deepEqual(JSON.parse(storage.writes[1].value).hidden, [
    'mechanical.properties',
    'mechanical.display',
  ], 'hidden ids are stored in registered strip order');
  assert.deepEqual([...storage.entries.keys()], [MANAGER_PANE_TABS_STORAGE_KEY], 'only the one key exists');

  assert.equal(setManagerTabVisible('mechanical.mates', false), false, 'non-primary ids stay unpersisted');
  assert.equal(setManagerTabVisible('', false), false);
  assert.equal(setManagerTabVisible('mechanical.properties', false), false, 'a no-op publishes and writes nothing');
  assert.equal(storage.writes.length, 2, 'refused and no-op hides do not write storage');

  assert.equal(toggleManagerTab('mechanical.display'), true);
  assert.deepEqual(JSON.parse(storage.writes[2].value).hidden, ['mechanical.properties']);
  assert.equal(toggleManagerTab('mechanical.tree'), true);
  assert.deepEqual(JSON.parse(storage.writes[3].value).hidden, [
    'mechanical.tree',
    'mechanical.properties',
  ]);
  assert.equal(managerTabsSnapshot().hidden.has('mechanical.tree'), true);
  assert.equal(mechanicalManagerSnapshot().active, 'mechanical.configurations', 'persistence does not change the active manager');
  assert.deepEqual(storage.removes, []);
});

test('a fresh launch hydrates only real hidden primary ids from storage', () => {
  const storage = memoryStorage({
    [MANAGER_PANE_TABS_STORAGE_KEY]: JSON.stringify({
      version: 1,
      hidden: [
        'mechanical.properties',
        'mechanical.mates',
        'not-a-tab',
        7,
        null,
        'mechanical.properties',
        'mechanical.display',
      ],
    }),
    'yacr.something.else': 'must not be read',
  });
  setManagerTabsStorageForTests(storage);
  assert.deepEqual([...managerTabsSnapshot().hidden], [
    'mechanical.properties',
    'mechanical.display',
  ], 'unknown, secondary, non-string and duplicate entries are ignored');
  assert.equal(managerTabVisible('mechanical.properties'), false);
  assert.equal(managerTabVisible('mechanical.display'), false);
  assert.equal(managerTabVisible('mechanical.tree'), true);
  assert.equal(managerTabVisible('mechanical.configurations'), true);
  assert.equal(managerTabVisible('mechanical.mates'), false);
  assert.equal(storage.writes.length, 0, 'hydration never writes');

  reloadManagerTabsForTests();
  assert.deepEqual([...managerTabsSnapshot().hidden], [
    'mechanical.properties',
    'mechanical.display',
  ], 'reloading reads the same key again');
  assert.equal(storage.entries.get('yacr.something.else'), 'must not be read');
});

test('unreadable or all-hiding stored payloads fall back to all four visible', () => {
  const unusable = [
    '',
    'not json {',
    'null',
    '[]',
    '"mechanical.tree"',
    '{"version":3,"hidden":["mechanical.tree"]}',
    '{"version":1}',
    '{"version":1,"hidden":"mechanical.tree"}',
    '{"version":1,"hidden":{"mechanical.tree":true}}',
    JSON.stringify({
      version: 1,
      hidden: IDS.slice(),
    }),
    'x'.repeat(5000),
  ];
  for (const raw of unusable) {
    const storage = memoryStorage({ [MANAGER_PANE_TABS_STORAGE_KEY]: raw });
    setManagerTabsStorageForTests(storage);
    const snapshot = managerTabsSnapshot();
    assert.equal(snapshot.hidden.size, 0, `payload ${JSON.stringify(raw.slice(0, 40))} falls back to the default`);
    for (const id of IDS) assert.equal(managerTabVisible(id), true, `${id} is visible after fallback`);
    assert.equal(storage.writes.length, 0);
    assert.equal(storage.removes.length, 0);
  }

  // A payload hiding every primary manager is refused rather than persisted.
  assert.equal(parseManagerTabsStorage(JSON.stringify({ version: 1, hidden: IDS })), null);
  assert.deepEqual(
    [...parseManagerTabsStorage(JSON.stringify({
      version: 1,
      hidden: ['mechanical.mates', 'mechanical.properties'],
    }))],
    ['mechanical.properties'],
  );
});

test('the last-visible guard still holds after hydration and refuses to persist', () => {
  const storage = memoryStorage({
    [MANAGER_PANE_TABS_STORAGE_KEY]: JSON.stringify({
      version: 1,
      hidden: ['mechanical.properties', 'mechanical.configurations', 'mechanical.display'],
    }),
  });
  setManagerTabsStorageForTests(storage);
  assert.deepEqual(visibleManagerTabs(managerTabsSnapshot().hidden).map(tab => tab.id), ['mechanical.tree']);
  let calls = 0;
  const unsubscribe = subscribeManagerTabs(() => { calls += 1; });
  assert.equal(setManagerTabVisible('mechanical.tree', false), false);
  assert.equal(toggleManagerTab('mechanical.tree'), false);
  assert.equal(calls, 0, 'a refused hide publishes nothing');
  assert.equal(storage.writes.length, 0, 'a refused hide writes nothing');
  assert.equal(
    JSON.parse(storage.entries.get(MANAGER_PANE_TABS_STORAGE_KEY)).hidden.length,
    3,
    'the stored payload keeps the three hidden tabs',
  );
  unsubscribe();
});

test('reset clears the stored key and every hidden set keeps at least one primary visible', () => {
  const storage = memoryStorage();
  setManagerTabsStorageForTests(storage);
  setManagerTabVisible('mechanical.tree', false);
  setManagerTabVisible('mechanical.properties', false);
  assert.equal(storage.entries.has(MANAGER_PANE_TABS_STORAGE_KEY), true);
  let calls = 0;
  const unsubscribe = subscribeManagerTabs(() => { calls += 1; });
  resetManagerTabs();
  assert.equal(calls, 1);
  assert.equal(storage.entries.has(MANAGER_PANE_TABS_STORAGE_KEY), false, 'reset removes the key');
  assert.deepEqual(storage.removes, [MANAGER_PANE_TABS_STORAGE_KEY]);
  assert.equal(managerTabsSnapshot().hidden.size, 0);
  for (const id of IDS) assert.equal(managerTabVisible(id), true);
  assert.equal(
    visibleManagerTabs(managerTabsSnapshot().hidden).length,
    IDS.length,
    'all four primaries are visible after reset',
  );
  unsubscribe();

  reloadManagerTabsForTests();
  assert.equal(managerTabsSnapshot().hidden.size, 0, 'a restart after reset stays at the default');
});

test('reset at the default clears a stale entry without notifying listeners', () => {
  const storage = memoryStorage({
    [MANAGER_PANE_TABS_STORAGE_KEY]: '{"version":0,"hidden":["mechanical.tree"]}',
  });
  setManagerTabsStorageForTests(storage);
  assert.equal(managerTabsSnapshot().hidden.size, 0);
  let calls = 0;
  const unsubscribe = subscribeManagerTabs(() => { calls += 1; });
  resetManagerTabs();
  assert.equal(calls, 0, 'nothing changed in memory, so no listener is notified');
  assert.equal(storage.entries.has(MANAGER_PANE_TABS_STORAGE_KEY), false);
  assert.deepEqual(storage.removes, [MANAGER_PANE_TABS_STORAGE_KEY]);
  unsubscribe();
});

test('a blocked or throwing storage never breaks the visibility store', () => {
  const throwing = {
    getItem() { throw new Error('private mode'); },
    setItem() { throw new Error('quota'); },
    removeItem() { throw new Error('refused'); },
  };
  setManagerTabsStorageForTests(throwing);
  assert.equal(managerTabsSnapshot().hidden.size, 0, 'a throwing getItem hydrates to the default');
  assert.equal(setManagerTabVisible('mechanical.properties', false), true, 'state still changes in memory');
  assert.equal(managerTabVisible('mechanical.properties'), false);
  assert.equal(toggleManagerTab('mechanical.properties'), true);
  assert.equal(managerTabVisible('mechanical.properties'), true);
  resetManagerTabs();
  assert.equal(setManagerTabVisible('mechanical.display', false), true);
  assert.doesNotThrow(() => resetManagerTabs());
  assert.equal(managerTabsSnapshot().hidden.size, 0);

  setManagerTabsStorageForTests(null);
  assert.equal(setManagerTabVisible('mechanical.configurations', false), true, 'no storage still works in memory');
  assert.equal(managerTabVisible('mechanical.configurations'), false);
  resetManagerTabs();
  assert.equal(managerTabsSnapshot().hidden.size, 0);
});

test('the tray renders visible primary managers and wires the tab context menu', async () => {
  const tray = await readModule(TRAY);
  assert.match(tray, /visibleManagerTabs\(hiddenManagerTabs\)\.map/, 'primary tabs are filtered by session visibility');
  assert.match(tray, /useSyncExternalStore\(\s*subscribeManagerTabs,/, 'the tray re-renders when visibility changes');
  assert.match(tray, /managerTabContextMenu\(\)/, 'the right-click menu uses the pure context-menu model');
  assert.match(tray, /<ContextMenu/);
  assert.match(
    tray,
    /onRun=\{item => \{\s*if \(item\.id !== MECHANICAL_MANAGER_CUSTOMIZE_ITEM_ID\) return;/,
    'running Customize is the only handled menu action',
  );
  assert.match(tray, /setCustomizeOpen\(true\)/, 'running Customize opens the dialog');
  assert.match(
    tray,
    /<ManagerPaneTabsDialog onClose=\{\(\) => setCustomizeOpen\(false\)\} \/>/,
    'the dialog is mounted alongside the strip',
  );
  assert.match(tray, /onContextMenu=\{event => \{\s*event\.preventDefault\(\);/);
  assert.match(tray, /managerMenuTriggerRef\.current = event\.currentTarget;/);
  assert.match(tray, /setMoreOpen\(false\);\s*setTabMenu\(\{ x: event\.clientX, y: event\.clientY \}\);/, 'opening the tab menu closes More');
  assert.match(tray, /if \(options\?\.restoreFocus\)/, 'keyboard dismissal restores focus to the triggering tab');
  assert.match(tray, /setTabMenu\(null\);\s*setMoreOpen\(open => !open\);/, 'opening More closes the tab menu');
  assert.equal((tray.match(/onContextMenu=/g) ?? []).length, 1, 'only the primary manager tabs get the shortcut menu');
  assert.equal(tray.includes('dimxpert'), false);
  assert.equal(tray.includes('DimXpert'), false);
  assert.doesNotMatch(tray, /invoke\(|cad_command|@tauri-apps/, 'the manager-tab chrome adds no host command');
  assert.match(
    tray,
    /const activeId = managerEntries\.some\(entry => entry\.id === manager\) \|\| layout\.tray\.some\(panel => panel\.id === manager\) \? manager : primaryManagers\[0\]\?\.id;/,
    'the active manager falls back to the first visible primary',
  );
  assert.match(tray, /<section className="sw-tray__instructor"/, 'the Instructor section stays');
  assert.match(tray, /className="sw-tray__splitter"/, 'the resize separator stays');
  assert.match(tray, /role="menuitemradio"/, 'the secondary More menu stays');
});

test('the dialog lists the four real managers and writes the visibility store', async () => {
  const dialog = await readModule(DIALOG);
  assert.ok(dialog.includes("import { createPortal } from 'react-dom';"));
  assert.ok(dialog.includes('return createPortal('));
  assert.ok(dialog.includes('document.body,'));
  assert.ok(dialog.includes('role="dialog"'));
  assert.ok(dialog.includes('aria-modal="true"'));
  assert.ok(dialog.includes('aria-labelledby="sw-manager-tabs-title"'));
  assert.ok(dialog.includes('data-testid="manager-pane-tabs-dialog"'));
  assert.ok(dialog.includes('{t(MECHANICAL_MANAGER_CUSTOMIZE_TABS_KEY)}'));
  assert.ok(dialog.includes("label={t('layers.close')}"));
  assert.ok(dialog.includes('{orderedTabs.map(tab => {'), 'the dialog renders the persisted order');
  assert.ok(dialog.includes('const visible = !snapshot.hidden.has(tab.id);'));
  assert.ok(dialog.includes('const lastVisible = visible && visibleCount <= 1;'));
  assert.ok(dialog.includes('checked={visible}'));
  assert.ok(dialog.includes('disabled={lastVisible}'), 'the last visible checkbox is disabled');
  assert.ok(dialog.includes('onChange={() => { toggleManagerTab(tab.id); }}'));
  assert.ok(dialog.includes('{t(tab.labelKey)}'), 'rows reuse the existing manager labels');
  assert.ok(dialog.includes('useSyncExternalStore('));
  assert.ok(dialog.includes('subscribeManagerTabs'));
  assert.ok(dialog.includes('ManagerPaneTabsDialogProps'));
  assert.match(
    dialog,
    /import\s*\{[\s\S]*?\bmoveManagerTab\b[\s\S]*?\}\s*from '\.\/manager-tabs-store\.ts';/,
    'the dialog reorders through the shared manager tab store',
  );
  assert.match(
    dialog,
    /import\s*\{[\s\S]*?\bisPrimaryManagerTab\b[\s\S]*?\}\s*from '\.\/manager-tabs\.ts';/,
    'the dialog validates dragged manager ids',
  );
  for (const token of [
    'draggable',
    'onDragStart={event => {',
    'onDragOver={event => {',
    'onDragLeave={event => {',
    'onDrop={event => {',
    'onDragEnd={() => {',
    "event.dataTransfer.setData('text/plain', tab.id);",
    'moveManagerTab(',
    'isPrimaryManagerTab(sourceId)',
    'is-drop-before',
    'is-drop-after',
    'is-dragging',
    'suppressClickUntil',
  ]) {
    assert.ok(dialog.includes(token), `the dialog wiring stays visible: ${token}`);
  }
  assert.ok(dialog.includes('data-manager-id={tab.id}'), 'the row keeps its manager identity for drop targets');
  assert.equal(/dimxpert/i.test(stripComments(dialog)), false, 'the dialog fabricates no DimXpertManager row');
  assert.equal(/[\u3400-\u9fff\uf900-\ufaff]/.test(dialog), false, 'the dialog carries no hard-coded Chinese copy');
  for (const token of [
    'invoke(', 'queueCadCommand', 'localStorage', 'sessionStorage', 'indexedDB', 'fetch(', '@tauri-apps',
    'runCommand', 'submitCommand', 'cad_command',
  ]) {
    assert.equal(dialog.includes(token), false, `the dialog must not add ${token}`);
  }
});

test('the dialog dismisses through close, Escape and the backdrop and restores focus', async () => {
  const dialog = await readModule(DIALOG);
  assert.ok(dialog.includes('onPointerDown={event => { if (event.target === event.currentTarget) onClose(); }}'));
  assert.ok(dialog.includes("if (event.key !== 'Escape' || event.isComposing) return;"));
  assert.ok(dialog.includes("window.addEventListener('keydown', onKeyDown, true);"));
  assert.ok(dialog.includes("window.removeEventListener('keydown', onKeyDown, true);"));
  assert.ok(dialog.includes('event.preventDefault();') && dialog.includes('event.stopPropagation();'));
  assert.ok(dialog.includes('onClick={onClose}'));
  assert.ok(dialog.includes('previousFocus.current = document.activeElement;'));
  assert.ok(dialog.includes('if (previous instanceof HTMLElement && previous.isConnected) previous.focus({ preventScroll: true });'));
  assert.ok(dialog.includes('dialogRef.current?.focus?.({ preventScroll: true });'));
});

test('both catalogs carry the customize keys and all four manager labels', async () => {
  const [zh, en] = await Promise.all([readCatalog('zh-CN'), readCatalog('en')]);

  assert.deepEqual(Object.keys(zh).sort(), Object.keys(en).sort());
  assert.equal(zh['mechanical.manager.customize'], '自定义…');
  assert.equal(en['mechanical.manager.customize'], 'Customize…');
  assert.equal(zh['mechanical.manager.customize_tabs'], '自定义管理器窗格选项卡');
  assert.equal(en['mechanical.manager.customize_tabs'], 'Customize Manager Pane Tabs');
  assert.equal(MECHANICAL_MANAGER_CUSTOMIZE_KEY, 'mechanical.manager.customize');
  assert.equal(MECHANICAL_MANAGER_CUSTOMIZE_TABS_KEY, 'mechanical.manager.customize_tabs');
  for (const tab of MECHANICAL_MANAGER_TABS) {
    assert.equal(typeof zh[tab.labelKey], 'string', `zh-CN is missing ${tab.labelKey}`);
    assert.equal(typeof en[tab.labelKey], 'string', `en is missing ${tab.labelKey}`);
    assert.ok(zh[tab.labelKey].length > 0 && en[tab.labelKey].length > 0);
  }
  for (const value of [
    zh['mechanical.manager.customize'],
    en['mechanical.manager.customize'],
    zh['mechanical.manager.customize_tabs'],
    en['mechanical.manager.customize_tabs'],
  ]) {
    assert.doesNotMatch(value, /solidworks|sketchup|revit|autocad/i);
    assert.doesNotMatch(value, /未实现|pending|宿主|host|not implemented/i);
  }
});

test('the dialog stylesheet stays mechanical-scoped and self-contained', async () => {
  const css = await readModule(CSS);
  const clean = stripCssComments(css);
  const selectors = [];
  for (const match of clean.matchAll(/([^{}]+)\{/g)) selectors.push(match[1].trim());
  const dialogSelectors = selectors.filter(selector => selector.includes('.sw-manager-tabs'));
  assert.ok(dialogSelectors.length > 0, 'the stylesheet has dialog rules');
  for (const selector of dialogSelectors) {
    assert.ok(
      selector.startsWith(':root[data-domain="mechanical"]'),
      `every dialog selector is mechanical-scoped: ${selector}`,
    );
  }
  for (const token of [
    '.sw-manager-tabs__backdrop',
    '.sw-manager-tabs',
    '.sw-manager-tabs__head',
    '.sw-manager-tabs__list',
    '.sw-manager-tabs__row',
    'input[type="checkbox"]',
    ':focus-visible',
    ':disabled',
    'opacity:',
    '.sw-manager-tabs__row[draggable="true"]',
    '.sw-manager-tabs__row.is-dragging',
    '.sw-manager-tabs__row.is-drop-before::before',
    '.sw-manager-tabs__row.is-drop-after::before',
    'cursor: grab;',
    'cursor: grabbing;',
    'pointer-events: none;',
    '@media (max-width: 1024px)',
  ]) {
    assert.ok(clean.includes(token), `${token} is present`);
  }
  assert.doesNotMatch(css, /solidworks|sketchup|revit|autocad|https?:\/\/|@import|url\(/i);
  assert.doesNotMatch(css, /未实现|pending|宿主|host/i);
  assert.equal(/--[a-z0-9-]+\s*:/.test(clean), false, 'no shared token is redefined');
  assert.ok((await readModule(DIALOG)).includes("import './mechanical-manager-pane-tabs.css';"));
});

test('the touched manager-tab files stay under the code-file ceiling', async () => {
  const files = [
    ['manager-tabs.ts', await readModule(DATA)],
    ['manager-tabs-store.ts', await readModule(STORE)],
    ['ManagerPaneTabsDialog.tsx', await readModule(DIALOG)],
    ['mechanical-manager-pane-tabs.css', await readModule(CSS)],
    ['DomainTray.tsx', await readModule(TRAY)],
    ['this suite', await readFile(new URL(import.meta.url), 'utf8')],
  ];
  for (const [label, text] of files) {
    const lines = physicalLines(text);
    assert.ok(lines > 0 && lines <= 1000, `${label} has ${lines} lines`);
  }
});
