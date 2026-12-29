// Split out of `mechanical-display-manager.test.ts` (piece 2) to keep both files within the 500-line gate.
import test, { afterEach } from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import { MECHANICAL_TRAY } from '../src/domains/mechanical/tray.ts';
import { MECHANICAL_MANAGER_TABS } from '../src/domains/mechanical/manager-tabs.ts';
import {
  DISPLAY_MANAGER_DEFAULT_TAB,
  DISPLAY_MANAGER_TABS,
  nextDisplayManagerTab,
} from '../src/domains/mechanical/display-manager.ts';
import {
  DISPLAY_MANAGER_PAGE_STORAGE_KEY,
  DISPLAY_MANAGER_PAGE_STORAGE_VERSION,
  displayManagerTabSnapshot,
  hydrateDisplayManagerTab,
  parseDisplayManagerTabStorage,
  reloadDisplayManagerTabForTests,
  resetDisplayManagerTab,
  setDisplayManagerTab,
  setDisplayManagerTabStorageForTests,
  subscribeDisplayManagerTab,
} from '../src/domains/mechanical/display-manager-store.ts';
import {
  MECHANICAL_MANAGER_STORAGE_KEY,
  mechanicalManagerSnapshot,
  resetMechanicalManager,
  setMechanicalManager,
  setMechanicalManagerStorageForTests,
} from '../src/domains/mechanical/manager-store.ts';
import { MECHANICAL_TASKPANE_ENTRIES } from '../src/domains/mechanical/taskpane.ts';
import {
  registerDomainUi,
  registerPluginUi,
  resetDomainUi,
  uiLayoutFor,
} from '../src/domains/ui/registry.ts';
import {
  commandAllowedInDomain,
  commandOwnerDomains,
} from '../src/commands/command-domains.ts';


const COMPONENT = 'domains/mechanical/MechanicalDisplayManager.tsx';
const CAMERAS_COMPONENT = 'domains/mechanical/DisplayCamerasBody.tsx';
const DECALS_COMPONENT = 'domains/mechanical/DisplayDecalsBody.tsx';
const LIGHTS_COMPONENT = 'domains/mechanical/DisplayLightsBody.tsx';
const MODEL = 'domains/mechanical/display-manager.ts';
const STORE = 'domains/mechanical/display-manager-store.ts';
const CSS = 'domains/mechanical/mechanical-display.css';
const TRAY = 'domains/mechanical/tray.ts';
const SLOTS = 'domains/ui/slots.ts';
const TRAY_BODY = 'domains/ui/tray-body.tsx';
const DOMAIN_TRAY = 'domains/ui/DomainTray.tsx';
const TASKPANE = 'domains/mechanical/taskpane.ts';
const TASKPANE_VIEW = 'domains/mechanical/MechanicalTaskPane.tsx';

afterEach(() => {
  setDisplayManagerTabStorageForTests(null);
  resetDisplayManagerTab();
  setDisplayManagerTabStorageForTests(undefined);
  resetDisplayManagerTab();
  setMechanicalManagerStorageForTests(null);
  resetMechanicalManager();
  setMechanicalManagerStorageForTests(undefined);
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

function physicalLines(text) {
  return text.endsWith('\n') ? text.slice(0, -1).split('\n').length : text.split('\n').length;
}

function withoutComments(source) {
  return source
    .replace(/\/\*[\s\S]*?\*\//g, '')
    .replace(/(^|[^:])\/\/[^\n]*/g, '$1');
}

test('the DisplayManager registers one left-strip manager with seven ordered pages', () => {
  assert.equal(DISPLAY_MANAGER_DEFAULT_TAB, 'appearance');
  assert.deepEqual(
    DISPLAY_MANAGER_TABS.map(tab => [tab.id, tab.labelKey]),
    [
      ['appearance', 'mechanical.manager.appearance'],
      ['decals', 'mechanical.manager.decals'],
      ['lights', 'mechanical.manager.lights'],
      ['cameras', 'mechanical.manager.cameras'],
      ['scenes', 'concept.panel.scenes'],
      ['shadows', 'concept.panel.shadows'],
      ['fog', 'concept.panel.fog'],
    ],
    'Decals follows Appearances; Lights follows Decals and precedes Cameras; the remaining pages reuse their existing labels',
  );
});

test('the tab strip keyboard model wraps and ignores unrelated keys', () => {
  assert.equal(nextDisplayManagerTab('appearance', 'ArrowRight'), 'decals');
  assert.equal(nextDisplayManagerTab('decals', 'ArrowRight'), 'lights');
  assert.equal(nextDisplayManagerTab('lights', 'ArrowRight'), 'cameras');
  assert.equal(nextDisplayManagerTab('cameras', 'ArrowRight'), 'scenes');
  assert.equal(nextDisplayManagerTab('scenes', 'ArrowRight'), 'shadows');
  assert.equal(nextDisplayManagerTab('shadows', 'ArrowRight'), 'fog');
  assert.equal(nextDisplayManagerTab('fog', 'ArrowRight'), 'appearance');
  assert.equal(nextDisplayManagerTab('appearance', 'ArrowLeft'), 'fog');
  assert.equal(nextDisplayManagerTab('fog', 'ArrowLeft'), 'shadows');
  assert.equal(nextDisplayManagerTab('shadows', 'ArrowLeft'), 'scenes');
  assert.equal(nextDisplayManagerTab('scenes', 'ArrowLeft'), 'cameras');
  assert.equal(nextDisplayManagerTab('cameras', 'ArrowLeft'), 'lights');
  assert.equal(nextDisplayManagerTab('lights', 'ArrowLeft'), 'decals');
  assert.equal(nextDisplayManagerTab('decals', 'ArrowLeft'), 'appearance');
  assert.equal(nextDisplayManagerTab('fog', 'Home'), 'appearance');
  assert.equal(nextDisplayManagerTab('appearance', 'End'), 'fog');
  assert.equal(nextDisplayManagerTab('cameras', 'End'), 'fog');
  for (const key of ['Enter', ' ', 'Tab', 'a', 'Escape']) {
    assert.equal(nextDisplayManagerTab('appearance', key), null, `${key} leaves the selection alone`);
  }
});

test('the page selection is a session store that defaults to Appearances and survives remounts', () => {
  resetDisplayManagerTab();
  const initial = displayManagerTabSnapshot();
  assert.deepEqual(initial, { tab: 'appearance' });
  assert.equal(initial.tab, DISPLAY_MANAGER_DEFAULT_TAB);
  assert.equal(Object.isFrozen(initial), true);

  let calls = 0;
  const unsubscribe = subscribeDisplayManagerTab(() => { calls += 1; });
  setDisplayManagerTab('scenes');
  assert.equal(calls, 1, 'a real page change notifies once');
  const scenes = displayManagerTabSnapshot();
  assert.equal(scenes.tab, 'scenes');
  assert.notEqual(scenes, initial, 'a fresh snapshot is published');
  assert.equal(initial.tab, 'appearance', 'the previous snapshot is not mutated');
  assert.equal(Object.isFrozen(scenes), true);

  setDisplayManagerTab('scenes');
  assert.equal(calls, 1, 'selecting the same page does not notify');

  setDisplayManagerTab('shadows');
  assert.equal(calls, 2);
  assert.equal(displayManagerTabSnapshot().tab, 'shadows');
  setDisplayManagerTab('fog');
  assert.equal(calls, 3);
  assert.equal(displayManagerTabSnapshot().tab, 'fog');
  setDisplayManagerTab('shadows');
  assert.equal(calls, 4);

  // A remounted DisplayManager reads the same store instead of reseeding local
  // state, so the page chosen before unmounting is still selected.
  assert.equal(displayManagerTabSnapshot().tab, 'shadows');

  setDisplayManagerTab('appearance');
  assert.equal(calls, 5);
  setDisplayManagerTab('not-a-page');
  assert.equal(displayManagerTabSnapshot().tab, 'appearance', 'unknown page ids are ignored');
  assert.equal(calls, 5);

  unsubscribe();
  setDisplayManagerTab('scenes');
  assert.equal(calls, 5, 'unsubscribe stops notifications');

  resetDisplayManagerTab();
  assert.equal(displayManagerTabSnapshot().tab, 'appearance');
  resetDisplayManagerTab();
  assert.equal(calls, 5, 'reset on the default is a no-op');
});

test('the store owns exactly one localStorage key and no DOM, IPC, command or React path', async () => {
  const store = withoutComments(await readModule(STORE));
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
  assert.equal(store.includes('localStorage'), true, 'the page preference is persisted');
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
  assert.deepEqual(keyLiterals, [DISPLAY_MANAGER_PAGE_STORAGE_KEY], 'the store names one yacr.* key');
  assert.equal(DISPLAY_MANAGER_PAGE_STORAGE_KEY, 'yacr.mechanical.displayPage');
  assert.equal(DISPLAY_MANAGER_PAGE_STORAGE_VERSION, 1);
  assert.ok(store.includes('storage.getItem(DISPLAY_MANAGER_PAGE_STORAGE_KEY)'), 'reads go through the single key');
  assert.ok(store.includes('storage.setItem(DISPLAY_MANAGER_PAGE_STORAGE_KEY'), 'writes go through the single key');
  assert.ok(store.includes('storage.removeItem(DISPLAY_MANAGER_PAGE_STORAGE_KEY)'), 'reset clears the same key');
  for (const bannedStorageCall of ['storage.clear(', 'storage.key(', 'Storage.key']) {
    assert.equal(store.includes(bannedStorageCall), false, `the store must not call ${bannedStorageCall}`);
  }
  assert.doesNotMatch(store, /[\u4e00-\u9fff]/, 'the store carries no hard-coded Chinese copy');
});

test('the page store defaults to Appearances and hydrates all seven declared tabs', () => {
  setDisplayManagerTabStorageForTests(null);
  resetDisplayManagerTab();
  assert.deepEqual(displayManagerTabSnapshot(), { tab: 'appearance' });
  assert.equal(Object.isFrozen(displayManagerTabSnapshot()), true);

  for (const entry of DISPLAY_MANAGER_TABS) {
    const raw = JSON.stringify({ version: DISPLAY_MANAGER_PAGE_STORAGE_VERSION, tab: entry.id });
    const storage = memoryStorage({ [DISPLAY_MANAGER_PAGE_STORAGE_KEY]: raw });
    setDisplayManagerTabStorageForTests(storage);
    const hydrated = displayManagerTabSnapshot();
    assert.equal(hydrated.tab, entry.id, `${entry.id} hydrates from the versioned key`);
    assert.equal(Object.isFrozen(hydrated), true);
    assert.equal(hydrated, displayManagerTabSnapshot(), 'the hydrated snapshot stays referentially stable');
    assert.equal(storage.writes.length, 0, 'hydration never writes');
    assert.equal(storage.removes.length, 0, 'hydration never removes');
  }
});

test('unreadable, wrong-version, wrong-shape or unknown stored pages fall back to Appearances', () => {
  const unusable = [
    '',
    'not json {',
    'null',
    '[]',
    '"scenes"',
    '{"version":2,"tab":"scenes"}',
    '{"version":0,"tab":"scenes"}',
    '{"version":1}',
    '{"version":1,"tab":""}',
    '{"version":1,"tab":"  "}',
    '{"version":1,"tab":7}',
    '{"version":1,"tab":"not-a-page"}',
    '{"version":1,"tab":["scenes"]}',
    JSON.stringify({ version: 1, tab: 'scene' }),
    'x'.repeat(5000),
  ];
  for (const raw of unusable) {
    const storage = memoryStorage({ [DISPLAY_MANAGER_PAGE_STORAGE_KEY]: raw });
    setDisplayManagerTabStorageForTests(storage);
    assert.equal(
      displayManagerTabSnapshot().tab,
      'appearance',
      `payload ${JSON.stringify(raw.slice(0, 40))} falls back to the default`,
    );
    assert.equal(storage.writes.length, 0, 'invalid hydration never writes');
    assert.equal(storage.removes.length, 0, 'invalid hydration never removes');
  }

  const missing = memoryStorage();
  setDisplayManagerTabStorageForTests(missing);
  assert.equal(displayManagerTabSnapshot().tab, 'appearance', 'a missing key hydrates to the default');
  assert.equal(missing.writes.length, 0);
  assert.equal(missing.removes.length, 0);

  assert.equal(parseDisplayManagerTabStorage(''), null);
  assert.equal(parseDisplayManagerTabStorage('not json {'), null);
  assert.equal(parseDisplayManagerTabStorage(JSON.stringify({ version: 2, tab: 'scenes' })), null);
  assert.equal(parseDisplayManagerTabStorage(JSON.stringify({ version: 1, tab: 'not-a-page' })), null);
  assert.equal(parseDisplayManagerTabStorage(JSON.stringify({ version: 1, tab: 7 })), null);
  for (const entry of DISPLAY_MANAGER_TABS) {
    assert.equal(
      parseDisplayManagerTabStorage(JSON.stringify({ version: 1, tab: entry.id })),
      entry.id,
    );
  }
});

test('setDisplayManagerTab writes the single versioned key only on a real change', () => {
  const storage = memoryStorage();
  setDisplayManagerTabStorageForTests(storage);
  assert.equal(displayManagerTabSnapshot().tab, 'appearance');
  assert.equal(storage.writes.length, 0);

  let calls = 0;
  const unsubscribe = subscribeDisplayManagerTab(() => { calls += 1; });
  setDisplayManagerTab('scenes');
  assert.equal(calls, 1);
  assert.equal(storage.writes.length, 1);
  assert.equal(storage.writes[0].key, DISPLAY_MANAGER_PAGE_STORAGE_KEY);
  const first = JSON.parse(storage.writes[0].value);
  assert.deepEqual(Object.keys(first).sort(), ['tab', 'version']);
  assert.equal(first.version, 1);
  assert.equal(first.tab, 'scenes');
  assert.equal(storage.writes[0].value.includes('active'), false, 'the active manager has its own entry');

  setDisplayManagerTab('scenes');
  assert.equal(calls, 1, 'repeating the selected page does not notify');
  assert.equal(storage.writes.length, 1, 'repeating the selected page does not write');
  setDisplayManagerTab('not-a-page');
  assert.equal(calls, 1, 'unknown pages are ignored');
  assert.equal(storage.writes.length, 1);
  assert.equal(displayManagerTabSnapshot().tab, 'scenes');

  for (const entry of DISPLAY_MANAGER_TABS) {
    if (entry.id === displayManagerTabSnapshot().tab) continue;
    setDisplayManagerTab(entry.id);
    assert.equal(JSON.parse(storage.entries.get(DISPLAY_MANAGER_PAGE_STORAGE_KEY)).tab, entry.id);
  }
  assert.deepEqual([...storage.entries.keys()], [DISPLAY_MANAGER_PAGE_STORAGE_KEY], 'only the one key exists');
  assert.equal(storage.removes.length, 0);
  unsubscribe();
});

test('a fresh launch hydrates the stored page and hiding or re-hydrating never clears it', () => {
  const storage = memoryStorage();
  setDisplayManagerTabStorageForTests(storage);
  setDisplayManagerTab('fog');
  assert.equal(storage.writes.length, 1);
  assert.equal(storage.entries.has(DISPLAY_MANAGER_PAGE_STORAGE_KEY), true);

  reloadDisplayManagerTabForTests();
  assert.equal(displayManagerTabSnapshot().tab, 'fog', 'a restart reopens the same page');
  assert.equal(storage.writes.length, 1, 'reloading never writes');
  assert.equal(storage.removes.length, 0);

  hydrateDisplayManagerTab();
  assert.equal(displayManagerTabSnapshot().tab, 'fog', 'hydration keeps the stored page');
  assert.equal(storage.writes.length, 1);
  assert.equal(storage.removes.length, 0, 'hydration never clears the persisted page');
});

test('reset removes the stored key and returns to Appearances', () => {
  const storage = memoryStorage({
    [DISPLAY_MANAGER_PAGE_STORAGE_KEY]: JSON.stringify({ version: 1, tab: 'shadows' }),
  });
  setDisplayManagerTabStorageForTests(storage);
  assert.equal(displayManagerTabSnapshot().tab, 'shadows');

  let calls = 0;
  const unsubscribe = subscribeDisplayManagerTab(() => { calls += 1; });
  resetDisplayManagerTab();
  assert.equal(calls, 1, 'reset publishes the change');
  assert.equal(displayManagerTabSnapshot().tab, 'appearance');
  assert.equal(storage.entries.has(DISPLAY_MANAGER_PAGE_STORAGE_KEY), false, 'reset removes the key');
  assert.deepEqual(storage.removes, [DISPLAY_MANAGER_PAGE_STORAGE_KEY]);
  assert.equal(storage.writes.length, 0, 'reset never writes the default back');

  resetDisplayManagerTab();
  assert.equal(calls, 1, 'reset at the default publishes nothing');
  assert.deepEqual(
    storage.removes,
    [DISPLAY_MANAGER_PAGE_STORAGE_KEY, DISPLAY_MANAGER_PAGE_STORAGE_KEY],
    'reset clears the key even when already at the default',
  );
  reloadDisplayManagerTabForTests();
  assert.equal(displayManagerTabSnapshot().tab, 'appearance', 'a restart after reset stays at the default');
  unsubscribe();

  const stale = memoryStorage({
    [DISPLAY_MANAGER_PAGE_STORAGE_KEY]: '{"version":0,"tab":"scenes"}',
  });
  setDisplayManagerTabStorageForTests(stale);
  assert.equal(displayManagerTabSnapshot().tab, 'appearance');
  let staleCalls = 0;
  const stop = subscribeDisplayManagerTab(() => { staleCalls += 1; });
  resetDisplayManagerTab();
  assert.equal(staleCalls, 0, 'nothing changed in memory, so no listener is notified');
  assert.equal(stale.entries.has(DISPLAY_MANAGER_PAGE_STORAGE_KEY), false, 'a stale entry is still cleared');
  stop();
});

test('a blocked or throwing storage never breaks the page store', () => {
  const throwing = {
    getItem() { throw new Error('private mode'); },
    setItem() { throw new Error('quota'); },
    removeItem() { throw new Error('refused'); },
  };
  setDisplayManagerTabStorageForTests(throwing);
  assert.equal(
    displayManagerTabSnapshot().tab,
    'appearance',
    'a throwing getItem hydrates to the default',
  );
  let calls = 0;
  const unsubscribe = subscribeDisplayManagerTab(() => { calls += 1; });
  assert.doesNotThrow(() => setDisplayManagerTab('scenes'));
  assert.equal(displayManagerTabSnapshot().tab, 'scenes', 'state still changes in memory');
  assert.equal(calls, 1);
  assert.doesNotThrow(() => resetDisplayManagerTab());
  assert.equal(displayManagerTabSnapshot().tab, 'appearance');
  unsubscribe();

  setDisplayManagerTabStorageForTests(null);
  assert.doesNotThrow(() => setDisplayManagerTab('fog'));
  assert.equal(displayManagerTabSnapshot().tab, 'fog', 'no storage still works in memory');
  resetDisplayManagerTab();
  assert.equal(displayManagerTabSnapshot().tab, 'appearance');

  const original = Object.getOwnPropertyDescriptor(globalThis, 'localStorage');
  try {
    Object.defineProperty(globalThis, 'localStorage', {
      configurable: true,
      get() { throw new Error('blocked'); },
    });
    setDisplayManagerTabStorageForTests(undefined);
    assert.equal(
      displayManagerTabSnapshot().tab,
      'appearance',
      'a throwing localStorage getter hydrates to the default',
    );
    assert.doesNotThrow(() => setDisplayManagerTab('shadows'));
    assert.equal(displayManagerTabSnapshot().tab, 'shadows');
  } finally {
    if (original === undefined) delete globalThis.localStorage;
    else Object.defineProperty(globalThis, 'localStorage', original);
    setDisplayManagerTabStorageForTests(null);
  }
});

test('the display page entry and the active manager entry never overwrite each other', () => {
  const storage = memoryStorage();
  setDisplayManagerTabStorageForTests(storage);
  setMechanicalManagerStorageForTests(storage);
  resetDisplayManagerTab();
  resetMechanicalManager();

  setDisplayManagerTab('scenes');
  assert.deepEqual([...storage.entries.keys()], [DISPLAY_MANAGER_PAGE_STORAGE_KEY]);
  setMechanicalManager('mechanical.display');
  assert.deepEqual(
    [...storage.entries.keys()].sort(),
    [DISPLAY_MANAGER_PAGE_STORAGE_KEY, MECHANICAL_MANAGER_STORAGE_KEY].sort(),
  );
  const page = JSON.parse(storage.entries.get(DISPLAY_MANAGER_PAGE_STORAGE_KEY));
  const manager = JSON.parse(storage.entries.get(MECHANICAL_MANAGER_STORAGE_KEY));
  assert.deepEqual(page, { version: 1, tab: 'scenes' });
  assert.deepEqual(manager, { version: 1, active: 'mechanical.display' });
  assert.equal(
    storage.entries.get(DISPLAY_MANAGER_PAGE_STORAGE_KEY).includes('mechanical.display'),
    false,
    'the page entry never stores the active manager',
  );
  assert.equal(
    storage.entries.get(MECHANICAL_MANAGER_STORAGE_KEY).includes('scenes'),
    false,
    'the active-manager entry never stores the page',
  );

  resetDisplayManagerTab();
  assert.equal(storage.entries.has(DISPLAY_MANAGER_PAGE_STORAGE_KEY), false);
  assert.equal(mechanicalManagerSnapshot().active, 'mechanical.display', 'resetting the page keeps the manager');
  assert.equal(
    JSON.parse(storage.entries.get(MECHANICAL_MANAGER_STORAGE_KEY)).active,
    'mechanical.display',
  );

  setDisplayManagerTab('fog');
  resetMechanicalManager();
  assert.equal(storage.entries.has(MECHANICAL_MANAGER_STORAGE_KEY), false);
  assert.equal(displayManagerTabSnapshot().tab, 'fog', 'resetting the manager keeps the page');
  assert.equal(
    JSON.parse(storage.entries.get(DISPLAY_MANAGER_PAGE_STORAGE_KEY)).tab,
    'fog',
  );
  assert.equal(mechanicalManagerSnapshot().active, 'mechanical.tree');
});
export { CAMERAS_COMPONENT, COMPONENT, CSS, DECALS_COMPONENT, DOMAIN_TRAY, LIGHTS_COMPONENT, MODEL, SLOTS, STORE, TASKPANE, TASKPANE_VIEW, TRAY, TRAY_BODY, memoryStorage, physicalLines, withoutComments };
