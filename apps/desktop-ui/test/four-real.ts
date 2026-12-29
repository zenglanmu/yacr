// Split out of `mechanical-manager-pane-tabs.test.ts` (piece 2) to keep both files within the 500-line gate.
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
export { CSS, DATA, DIALOG, IDS, STORE, TRAY, memoryStorage, physicalLines, stripComments, stripCssComments };
