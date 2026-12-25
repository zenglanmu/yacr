// Active mechanical manager persistence (round 33): the left manager strip
// remembers its selected manager in one versioned localStorage entry so a
// restart reopens the same manager, while hidden primary tabs still fall back
// to the first visible primary in DomainTray. Pure store tests import the
// modules directly and inject an in-memory storage fake; TSX wiring is checked
// as source because the Node test runner has no JSX loader. No DOM or host is
// touched.
import test, { afterEach, beforeEach } from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { readModule } from './helpers.ts';
import { MECHANICAL_MANAGER_TABS } from '../src/domains/mechanical/manager-tabs.ts';
import {
  MECHANICAL_MANAGER_STORAGE_KEY,
  MECHANICAL_MANAGER_STORAGE_VERSION,
  mechanicalManagerSnapshot,
  parseManagerActiveStorage,
  reloadMechanicalManagerForTests,
  resetMechanicalManager,
  setMechanicalManager,
  setMechanicalManagerStorageForTests,
  subscribeMechanicalManager,
} from '../src/domains/mechanical/manager-store.ts';
import {
  resetManagerTabs,
  setManagerTabVisible,
  setManagerTabsStorageForTests,
} from '../src/domains/mechanical/manager-tabs-store.ts';

const STORE = 'domains/mechanical/manager-store.ts';
const TABS_STORE = 'domains/mechanical/manager-tabs-store.ts';
const TRAY = 'domains/ui/DomainTray.tsx';
const PANE_TABS_KEY = 'yacr.mechanical.managerPaneTabs';

const PRIMARY_IDS = MECHANICAL_MANAGER_TABS.map(tab => tab.id);
const REAL_IDS = [...PRIMARY_IDS, 'mechanical.mates', '__drawing'];

beforeEach(() => {
  setMechanicalManagerStorageForTests(null);
  resetMechanicalManager();
  setManagerTabsStorageForTests(null);
  resetManagerTabs();
  setMechanicalManager('mechanical.tree');
});

afterEach(() => {
  setMechanicalManagerStorageForTests(null);
  resetMechanicalManager();
  setMechanicalManagerStorageForTests(undefined);
  setManagerTabsStorageForTests(null);
  resetManagerTabs();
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

function physicalLines(text) {
  return text.endsWith('\n') ? text.slice(0, -1).split('\n').length : text.split('\n').length;
}

test('the active manager defaults to the design tree and hydrates every real manager id', () => {
  resetMechanicalManager();
  const initial = mechanicalManagerSnapshot();
  assert.equal(initial.active, 'mechanical.tree');
  assert.equal(Object.isFrozen(initial), true);
  assert.equal(initial, mechanicalManagerSnapshot(), 'the snapshot stays referentially stable');

  for (const id of REAL_IDS) {
    const storage = memoryStorage({
      [MECHANICAL_MANAGER_STORAGE_KEY]: JSON.stringify({
        version: MECHANICAL_MANAGER_STORAGE_VERSION,
        active: id,
      }),
    });
    setMechanicalManagerStorageForTests(storage);
    assert.equal(mechanicalManagerSnapshot().active, id, `${id} hydrates`);
    assert.equal(Object.isFrozen(mechanicalManagerSnapshot()), true);
    assert.equal(storage.writes.length, 0, 'hydration never writes');
    assert.equal(storage.removes.length, 0, 'hydration never removes');
  }
});

test('setMechanicalManager writes the single versioned key only on a real change', () => {
  const storage = memoryStorage();
  setMechanicalManagerStorageForTests(storage);
  assert.equal(mechanicalManagerSnapshot().active, 'mechanical.tree');
  assert.equal(storage.writes.length, 0);

  let calls = 0;
  const unsubscribe = subscribeMechanicalManager(() => { calls += 1; });
  setMechanicalManager('mechanical.properties');
  assert.equal(mechanicalManagerSnapshot().active, 'mechanical.properties');
  assert.equal(calls, 1);
  assert.equal(storage.writes.length, 1);
  assert.equal(storage.writes[0].key, MECHANICAL_MANAGER_STORAGE_KEY);
  const first = JSON.parse(storage.writes[0].value);
  assert.deepEqual(Object.keys(first).sort(), ['active', 'version']);
  assert.equal(first.version, 1);
  assert.equal(first.active, 'mechanical.properties');
  assert.equal(storage.writes[0].value.includes('hidden'), false, 'the visibility store owns hidden ids');

  setMechanicalManager('mechanical.properties');
  assert.equal(calls, 1, 'repeating the active manager does not notify');
  assert.equal(storage.writes.length, 1, 'repeating the active manager does not write');
  setMechanicalManager('   ');
  assert.equal(calls, 1);
  assert.equal(storage.writes.length, 1);
  assert.equal(mechanicalManagerSnapshot().active, 'mechanical.properties', 'empty ids are ignored');

  setMechanicalManager(' mechanical.display ');
  assert.equal(mechanicalManagerSnapshot().active, 'mechanical.display');
  assert.equal(calls, 2);
  assert.equal(storage.writes.length, 2);
  assert.equal(JSON.parse(storage.writes[1].value).active, 'mechanical.display');

  for (const id of ['mechanical.configurations', 'mechanical.mates', '__drawing']) {
    setMechanicalManager(id);
    assert.equal(JSON.parse(storage.entries.get(MECHANICAL_MANAGER_STORAGE_KEY)).active, id);
  }
  assert.deepEqual([...storage.entries.keys()], [MECHANICAL_MANAGER_STORAGE_KEY], 'only the one key exists');
  assert.equal(storage.removes.length, 0);
  unsubscribe();
});

test('a fresh launch hydrates the stored active manager after a restart', () => {
  const storage = memoryStorage();
  setMechanicalManagerStorageForTests(storage);
  setMechanicalManager('mechanical.configurations');
  assert.equal(storage.writes.length, 1);
  assert.equal(storage.entries.has(MECHANICAL_MANAGER_STORAGE_KEY), true);

  reloadMechanicalManagerForTests();
  assert.equal(mechanicalManagerSnapshot().active, 'mechanical.configurations');
  assert.equal(storage.writes.length, 1, 'reloading never writes');
  assert.equal(storage.removes.length, 0);
});

test('unreadable, wrong-version, empty or unknown stored payloads fall back to the design tree', () => {
  const unusable = [
    '',
    'not json {',
    'null',
    '[]',
    '"mechanical.properties"',
    '{"version":2,"active":"mechanical.properties"}',
    '{"version":0,"active":"mechanical.properties"}',
    '{"version":1}',
    '{"version":1,"active":""}',
    '{"version":1,"active":"  "}',
    '{"version":1,"active":7}',
    '{"version":1,"active":"not-a-manager"}',
    '{"version":1,"active":"mechanical.appearance"}',
    JSON.stringify({ version: 1, active: 'mechanical.instructor' }),
    'x'.repeat(5000),
  ];
  for (const raw of unusable) {
    const storage = memoryStorage({ [MECHANICAL_MANAGER_STORAGE_KEY]: raw });
    setMechanicalManagerStorageForTests(storage);
    const snapshot = mechanicalManagerSnapshot();
    assert.equal(
      snapshot.active,
      'mechanical.tree',
      `payload ${JSON.stringify(raw.slice(0, 40))} falls back to the default`,
    );
    assert.equal(storage.writes.length, 0);
    assert.equal(storage.removes.length, 0);
  }

  const empty = memoryStorage();
  setMechanicalManagerStorageForTests(empty);
  assert.equal(mechanicalManagerSnapshot().active, 'mechanical.tree', 'a missing key hydrates to the default');
  assert.equal(empty.writes.length, 0);

  assert.equal(parseManagerActiveStorage(''), null);
  assert.equal(parseManagerActiveStorage('not json {'), null);
  assert.equal(
    parseManagerActiveStorage(JSON.stringify({ version: 2, active: 'mechanical.properties' })),
    null,
  );
  assert.equal(
    parseManagerActiveStorage(JSON.stringify({ version: 1, active: 'not-a-manager' })),
    null,
  );
  assert.equal(
    parseManagerActiveStorage(JSON.stringify({ version: 1, active: 'mechanical.mates' })),
    'mechanical.mates',
  );
  assert.equal(
    parseManagerActiveStorage(JSON.stringify({ version: 1, active: '__drawing' })),
    '__drawing',
  );
});

test('a blocked or throwing storage never breaks the active manager store', () => {
  const throwing = {
    getItem() { throw new Error('private mode'); },
    setItem() { throw new Error('quota'); },
    removeItem() { throw new Error('refused'); },
  };
  setMechanicalManagerStorageForTests(throwing);
  assert.equal(
    mechanicalManagerSnapshot().active,
    'mechanical.tree',
    'a throwing getItem hydrates to the default',
  );
  let calls = 0;
  const unsubscribe = subscribeMechanicalManager(() => { calls += 1; });
  assert.doesNotThrow(() => setMechanicalManager('mechanical.display'));
  assert.equal(mechanicalManagerSnapshot().active, 'mechanical.display', 'state still changes in memory');
  assert.equal(calls, 1);
  assert.doesNotThrow(() => resetMechanicalManager());
  assert.equal(mechanicalManagerSnapshot().active, 'mechanical.tree');
  unsubscribe();

  setMechanicalManagerStorageForTests(null);
  assert.doesNotThrow(() => setMechanicalManager('mechanical.properties'));
  assert.equal(mechanicalManagerSnapshot().active, 'mechanical.properties', 'no storage still works in memory');
  resetMechanicalManager();
  assert.equal(mechanicalManagerSnapshot().active, 'mechanical.tree');

  const original = Object.getOwnPropertyDescriptor(globalThis, 'localStorage');
  try {
    Object.defineProperty(globalThis, 'localStorage', {
      configurable: true,
      get() { throw new Error('blocked'); },
    });
    setMechanicalManagerStorageForTests(undefined);
    assert.equal(
      mechanicalManagerSnapshot().active,
      'mechanical.tree',
      'a throwing localStorage getter hydrates to the default',
    );
    assert.doesNotThrow(() => setMechanicalManager('mechanical.mates'));
    assert.equal(mechanicalManagerSnapshot().active, 'mechanical.mates');
  } finally {
    if (original === undefined) delete globalThis.localStorage;
    else Object.defineProperty(globalThis, 'localStorage', original);
    setMechanicalManagerStorageForTests(null);
  }
});

test('hiding the active primary manager persists the first visible primary', () => {
  const managerStorage = memoryStorage();
  const tabsStorage = memoryStorage();
  setMechanicalManagerStorageForTests(managerStorage);
  setManagerTabsStorageForTests(tabsStorage);
  resetManagerTabs();

  setMechanicalManager('mechanical.properties');
  assert.equal(managerStorage.writes.length, 1);
  assert.equal(
    JSON.parse(managerStorage.entries.get(MECHANICAL_MANAGER_STORAGE_KEY)).active,
    'mechanical.properties',
  );
  assert.equal(setManagerTabVisible('mechanical.properties', false), true);
  assert.equal(mechanicalManagerSnapshot().active, 'mechanical.tree', 'the first visible primary is selected');
  assert.equal(managerStorage.writes.length, 2, 'the fallback selection is persisted');
  assert.equal(
    JSON.parse(managerStorage.entries.get(MECHANICAL_MANAGER_STORAGE_KEY)).active,
    'mechanical.tree',
  );
  const tabsPayload = JSON.parse(tabsStorage.entries.get(PANE_TABS_KEY));
  assert.deepEqual(tabsPayload.hidden, ['mechanical.properties']);
  assert.equal('active' in tabsPayload, false, 'the visibility entry never holds the active id');

  setMechanicalManager('mechanical.configurations');
  const before = managerStorage.writes.length;
  assert.equal(setManagerTabVisible('mechanical.display', false), true);
  assert.equal(mechanicalManagerSnapshot().active, 'mechanical.configurations');
  assert.equal(managerStorage.writes.length, before, 'hiding an inactive tab does not rewrite the active entry');

  reloadMechanicalManagerForTests();
  assert.equal(mechanicalManagerSnapshot().active, 'mechanical.configurations', 'a restart keeps the active manager');
});

test('reset removes the stored key and returns to the design tree', () => {
  const storage = memoryStorage({
    [MECHANICAL_MANAGER_STORAGE_KEY]: JSON.stringify({
      version: 1,
      active: 'mechanical.properties',
    }),
  });
  setMechanicalManagerStorageForTests(storage);
  assert.equal(mechanicalManagerSnapshot().active, 'mechanical.properties');
  let calls = 0;
  const unsubscribe = subscribeMechanicalManager(() => { calls += 1; });
  resetMechanicalManager();
  assert.equal(calls, 1, 'reset publishes the change');
  assert.equal(mechanicalManagerSnapshot().active, 'mechanical.tree');
  assert.equal(Object.isFrozen(mechanicalManagerSnapshot()), true);
  assert.equal(storage.entries.has(MECHANICAL_MANAGER_STORAGE_KEY), false, 'reset removes the key');
  assert.deepEqual(storage.removes, [MECHANICAL_MANAGER_STORAGE_KEY]);
  assert.equal(storage.writes.length, 0, 'reset never writes the default back');

  resetMechanicalManager();
  assert.equal(calls, 1, 'reset at the default publishes nothing');
  assert.deepEqual(
    storage.removes,
    [MECHANICAL_MANAGER_STORAGE_KEY, MECHANICAL_MANAGER_STORAGE_KEY],
    'reset clears the key even when already at the default',
  );
  reloadMechanicalManagerForTests();
  assert.equal(mechanicalManagerSnapshot().active, 'mechanical.tree', 'a restart after reset stays at the default');
  unsubscribe();

  const stale = memoryStorage({
    [MECHANICAL_MANAGER_STORAGE_KEY]: '{"version":0,"active":"mechanical.properties"}',
  });
  setMechanicalManagerStorageForTests(stale);
  assert.equal(mechanicalManagerSnapshot().active, 'mechanical.tree');
  let staleCalls = 0;
  const stop = subscribeMechanicalManager(() => { staleCalls += 1; });
  resetMechanicalManager();
  assert.equal(staleCalls, 0, 'nothing changed in memory, so no listener is notified');
  assert.equal(stale.entries.has(MECHANICAL_MANAGER_STORAGE_KEY), false, 'a stale entry is still cleared');
  stop();
});

test('the active store owns exactly one localStorage key and no IPC, command or React path', async () => {
  const store = stripComments(await readModule(STORE));
  for (const banned of [
    'invoke(',
    '@tauri-apps',
    'sessionStorage',
    'indexedDB',
    'fetch(',
    "'cad_command'",
    '"cad_command"',
    "from 'react'",
    'document.',
    'window.',
    '.css',
    'useSyncExternalStore',
  ]) {
    assert.equal(store.includes(banned), false, `the store must not add ${banned}`);
  }
  const imports = [...store.matchAll(/^import .*$/gm)].map(match => match[0]);
  assert.deepEqual(
    imports,
    ["import { MECHANICAL_MANAGER_TABS } from './manager-tabs.ts';"],
    'the only import is the pure manager-tabs data',
  );
  assert.equal(MECHANICAL_MANAGER_STORAGE_KEY, 'yacr.mechanical.managerActive');
  assert.equal(MECHANICAL_MANAGER_STORAGE_VERSION, 1);
  assert.equal(
    (store.match(/\.localStorage/g) ?? []).length,
    1,
    'the only host surface is one localStorage lookup',
  );
  assert.doesNotMatch(
    store,
    /\blocalStorage\.(getItem|setItem|removeItem)\(/,
    'the store goes through the resolved handle',
  );
  const keyLiterals = [...store.matchAll(/'(yacr\.[^']+)'/g)].map(match => match[1]);
  assert.deepEqual(keyLiterals, [MECHANICAL_MANAGER_STORAGE_KEY], 'the store names one yacr.* key');
  assert.ok(store.includes('storage.getItem(MECHANICAL_MANAGER_STORAGE_KEY)'), 'reads go through the single key');
  assert.ok(store.includes('storage.setItem(MECHANICAL_MANAGER_STORAGE_KEY'), 'writes go through the single key');
  assert.ok(store.includes('storage.removeItem(MECHANICAL_MANAGER_STORAGE_KEY)'), 'reset clears the same key');
  for (const bannedStorageCall of ['storage.clear(', 'storage.key(', 'Storage.key']) {
    assert.equal(store.includes(bannedStorageCall), false, `the store must not call ${bannedStorageCall}`);
  }
  assert.doesNotMatch(store, /[\u4e00-\u9fff]/, 'the store carries no hard-coded Chinese copy');
  assert.match(store, /export interface MechanicalManagerSnapshot \{/);
  assert.ok(store.includes('readonly active: string;'), 'the snapshot shape is unchanged');
  for (const exported of [
    'mechanicalManagerSnapshot',
    'subscribeMechanicalManager',
    'setMechanicalManager',
    'resetMechanicalManager',
  ]) {
    assert.match(store, new RegExp(`export function ${exported}\\(`), `${exported} stays exported`);
  }
  assert.match(
    store,
    /if \(next === '' \|\| next === snapshot\.active\) return;/,
    'empty and repeated selections are no-ops',
  );
  const setBody = store.slice(
    store.indexOf('export function setMechanicalManager('),
    store.indexOf('export function resetMechanicalManager('),
  );
  assert.ok(setBody.length > 0, 'the setter body is present');
  assert.match(
    setBody,
    /snapshot = Object\.freeze\(\{ active: next \}\);\s*persistActive\(next\);\s*for \(const listener of \[\.\.\.LISTENERS\]\) listener\(\);/,
    'a real change publishes, persists and then notifies',
  );
  assert.equal(
    (setBody.match(/\bpersistActive\(/g) ?? []).length,
    1,
    'the setter has exactly one persist call after the no-op guards',
  );
  const persistHelper = store.slice(
    store.indexOf('function persistActive('),
    store.indexOf('function clearPersisted('),
  );
  assert.ok(persistHelper.length > 0, 'the persist helper is present');
  assert.match(
    persistHelper,
    /storage\.setItem\(MECHANICAL_MANAGER_STORAGE_KEY, serializeActive\(active\)\);/,
    'the persist helper writes the single versioned key',
  );
});

test('the tray and visibility store keep the shared manager-store contract', async () => {
  const tray = await readModule(TRAY);
  assert.match(
    tray,
    /import\s*\{\s*mechanicalManagerSnapshot,\s*setMechanicalManager,\s*subscribeMechanicalManager,\s*\}\s*from '\.\.\/mechanical\/manager-store\.ts';/,
    'the tray imports the same snapshot/setter/subscription contract',
  );
  assert.doesNotMatch(
    tray,
    /localStorage|sessionStorage|indexedDB|yacr\.mechanical\.managerActive/,
    'the tray chrome never touches storage directly',
  );
  assert.match(tray, /if \(entry\.id === '__drawing'\) return drawingPanels\.length > 0;/, 'the drawing secondary stays');
  assert.match(
    tray,
    /const activeId = managerEntries\.some\(entry => entry\.id === manager\) \|\| layout\.tray\.some\(panel => panel\.id === manager\) \? manager : primaryManagers\[0\]\?\.id;/,
    'a hidden active or an unknown id still falls back to the first visible primary; a named tray panel stays selectable',
  );
  assert.match(tray, /setMechanicalManager\(entry\.id\)/, 'tab clicks still go through the shared setter');

  const tabsStore = stripComments(await readModule(TABS_STORE));
  assert.match(
    tabsStore,
    /import\s*\{\s*mechanicalManagerSnapshot,\s*setMechanicalManager,\s*\}\s*from '\.\/manager-store\.ts';/,
    'the visibility store keeps its manager-store import contract',
  );
  assert.match(tabsStore, /mechanicalManagerSnapshot\(\)\.active === id/, 'hiding reads the active manager');
  assert.match(tabsStore, /setMechanicalManager\(next\.id\)/, 'hiding the active primary switches through the shared setter');
  assert.doesNotMatch(tabsStore, /yacr\.mechanical\.managerActive/, 'the visibility store never touches the active entry');
});

test('a mechanical tray focus request selects the named panel and consumes it', async () => {
  const tray = stripComments(await readModule(TRAY));
  assert.match(
    tray,
    /if \(domain !== 'mechanical' \|\| side !== 'left' \|\| focusedPanel === null\) return;/,
    'only the mechanical left tray handles the focus request',
  );
  assert.match(
    tray,
    /const panel = layout\.tray\?\.find\(entry => entry\.id === focusedPanel\);/,
    'the request must name a registered tray panel',
  );
  assert.match(
    tray,
    /if \(focusedPanel\.startsWith\('drawing\.'\)\) \{\s*if \(manager !== '__drawing'\) setMechanicalManager\('__drawing'\);\s*return;\s*\}/,
    'a drawing panel switches to the shared Drawing tab and lets its section consume the request',
  );
  assert.match(
    tray,
    /if \(manager !== focusedPanel\) setMechanicalManager\(focusedPanel\);\s*clearFocusedTrayPanel\(\);/,
    'every other mechanical panel becomes the active manager and its request is consumed',
  );
});

test('the active store adds no i18n key and no stylesheet', async () => {
  const store = stripComments(await readModule(STORE));
  assert.equal(store.includes('.css'), false, 'no stylesheet is imported');
  assert.doesNotMatch(store, /\bt\('/, 'no i18n lookup is referenced');
  assert.doesNotMatch(store, /[\u3400-\u9fff\uf900-\ufaff]/, 'no hard-coded copy is added');
});

test('the touched manager files stay under the code-file ceiling', async () => {
  const files = [
    ['manager-store.ts', await readModule(STORE)],
    ['manager-tabs-store.ts', await readModule(TABS_STORE)],
    ['DomainTray.tsx', await readModule(TRAY)],
    ['this suite', await readFile(new URL(import.meta.url), 'utf8')],
  ];
  for (const [label, text] of files) {
    const lines = physicalLines(text);
    assert.ok(lines > 0 && lines <= 1000, `${label} has ${lines} lines`);
  }
});
