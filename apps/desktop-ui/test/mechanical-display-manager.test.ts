// The mechanical DisplayManager contracts (round 24, extended in round 42,
// display-page persistence in round 45, Cameras in round 97, Lights in round
// 102, Decals in round 115): one left-strip manager with Appearances, Decals,
// Lights, Cameras, Scenes, Shadows and Fog pages that reuse the shipped
// MaterialsBody, ScenesBody, DisplayBody and the real Lights and saved-view
// Cameras bodies, plus the explicit empty Decals body. These tests import the pure tab
// model and the page store (with injected storage fakes) and read the shipped
// source and catalogs; they do not render React or touch a host.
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

test('the store hydrates at module load and keeps its snapshot API names', async () => {
  const store = withoutComments(await readModule(STORE));
  assert.match(store, /^hydrateDisplayManagerTab\(\);$/m, 'the module hydrates the stored page at load');
  assert.ok(
    store.lastIndexOf('hydrateDisplayManagerTab();') > store.indexOf('export function reloadDisplayManagerTabForTests('),
    'the module load hydrate is the closing statement',
  );
  assert.match(store, /export function hydrateDisplayManagerTab\(\): void/);
  assert.match(store, /export interface DisplayManagerTabSnapshot \{/);
  assert.ok(store.includes('readonly tab: DisplayManagerTab;'), 'the snapshot shape is unchanged');
  for (const exported of [
    'displayManagerTabSnapshot',
    'subscribeDisplayManagerTab',
    'setDisplayManagerTab',
    'resetDisplayManagerTab',
  ]) {
    assert.match(store, new RegExp(`export function ${exported}\\(`), `${exported} stays exported`);
  }
  const setBody = store.slice(
    store.indexOf('export function setDisplayManagerTab('),
    store.indexOf('export function resetDisplayManagerTab('),
  );
  assert.ok(setBody.length > 0, 'the setter body is present');
  assert.match(
    setBody,
    /if \(!DISPLAY_MANAGER_TABS\.some\(entry => entry\.id === tab\)\) return;\s*if \(tab === snapshot\.tab\) return;\s*persistTab\(tab\);\s*publish\(\{ tab \}\);/,
    'a real change persists, publishes and then notifies',
  );
  assert.equal(
    (setBody.match(/\bpersistTab\(/g) ?? []).length,
    1,
    'the setter has exactly one persist call after the no-op guards',
  );
});

test('the mechanical tray replaces the raw appearance panel with the DisplayManager', () => {
  const panel = MECHANICAL_TRAY.find(entry => entry.id === 'mechanical.display');
  assert.ok(panel, 'mechanical.display is in the mechanical tray');
  assert.equal(panel.titleKey, 'mechanical.manager.display');
  assert.equal(panel.kind, 'mechanicalDisplay');
  assert.equal(
    MECHANICAL_TRAY.some(entry => entry.id === 'mechanical.appearance'),
    false,
    'the old appearance manager id is gone',
  );
  assert.equal(
    MECHANICAL_TRAY.some(entry => entry.kind === 'materials'),
    false,
    'the raw materials panel is no longer a standalone mechanical tray entry',
  );
  const ids = MECHANICAL_TRAY.map(entry => entry.id);
  assert.equal(ids[ids.indexOf('mechanical.display') + 1], 'mechanical.instructor',
    'the DisplayManager keeps the appearance slot before Instructor');
});

test('the manager strip, slot union and tray dispatcher route mechanicalDisplay', async () => {
  const [tray, slots, body, domainTray] = await Promise.all([
    readModule(TRAY),
    readModule(SLOTS),
    readModule(TRAY_BODY),
    readModule(DOMAIN_TRAY),
  ]);

  assert.match(tray, /\{ id: 'mechanical\.display', titleKey: 'mechanical\.manager\.display', kind: 'mechanicalDisplay' \}/);
  assert.match(slots, /\| 'mechanicalDisplay'/);
  assert.match(body, /import \{ MechanicalDisplayManager \} from '\.\.\/mechanical\/MechanicalDisplayManager\.tsx';/);
  assert.match(body, /case 'mechanicalDisplay': return <MechanicalDisplayManager \/>;/);
  const displayTab = MECHANICAL_MANAGER_TABS.find(tab => tab.id === 'mechanical.display');
  assert.ok(displayTab, 'the DisplayManager is one of the real primary manager tabs');
  assert.equal(displayTab.labelKey, 'mechanical.manager.display');
  assert.equal(displayTab.icon, 'palette');
  assert.match(
    domainTray,
    /visibleManagerTabs\(hiddenManagerTabs\)/,
    'the strip renders the primary managers from the shared tab data',
  );
  assert.doesNotMatch(domainTray, /id: 'mechanical\.appearance'/, 'the old manager tab id is gone');
  assert.equal(
    MECHANICAL_MANAGER_TABS.some(tab => tab.id === 'mechanical.appearance'),
    false,
    'the old appearance manager id is gone from the tab data too',
  );
  assert.match(domainTray, /const activeId = managerEntries\.some\(entry => entry\.id === manager\) \|\| layout\.tray\.some\(panel => panel\.id === manager\) \? manager : primaryManagers\[0\]\?\.id;/);
});

test('the UI registry accepts the mechanicalDisplay tray kind and still rejects unknown kinds', () => {
  resetDomainUi();
  try {
    registerDomainUi('mechanical', { tray: MECHANICAL_TRAY });
    const panel = uiLayoutFor('mechanical').tray?.find(entry => entry.id === 'mechanical.display');
    assert.ok(panel, 'the registered mechanical tray keeps the DisplayManager');
    assert.equal(panel.kind, 'mechanicalDisplay');
    assert.throws(
      () => registerPluginUi({
        id: 'test.unknown-display-kind',
        domain: 'mechanical',
        tray: [{ id: 'test.bad', titleKey: 'mechanical.manager.display', kind: 'not-a-kind' }],
      }),
      /domain\.ui: patch test\.unknown-display-kind/,
      'the allowlist stays strict for unknown kinds',
    );
  } finally {
    resetDomainUi();
  }
});

test('the DisplayManager reads the session store and reuses every shipped body', async () => {
  const component = await readModule(COMPONENT);

  assert.match(component, /import \{ MaterialsBody \} from '\.\.\/concept\/MaterialsPanel\.tsx';/);
  assert.match(component, /import \{ ScenesBody \} from '\.\.\/concept\/ConceptScenesPanel\.tsx';/);
  assert.match(component, /import \{ DisplayBody \} from '\.\.\/ui\/tray-display-bodies\.tsx';/);
  assert.match(component, /import \{ DisplayCamerasBody \} from '\.\/DisplayCamerasBody\.tsx';/);
  assert.match(component, /import \{ DisplayDecalsBody \} from '\.\/DisplayDecalsBody\.tsx';/);
  assert.match(component, /import \{ DisplayLightsBody \} from '\.\/DisplayLightsBody\.tsx';/);
  assert.match(
    component,
    /import\s+(?:[A-Za-z_$][\w$]*\s*,\s*)?\{[^}]*\buseSyncExternalStore\b[^}]*\}\s*from 'react';/,
  );
  assert.match(component, /import\s*\{[^}]*\bdisplayManagerTabSnapshot\b[^}]*\}\s*from '\.\/display-manager-store\.ts';/);
  assert.match(component, /import\s*\{[^}]*\bsetDisplayManagerTab\b[^}]*\}\s*from '\.\/display-manager-store\.ts';/);
  assert.match(component, /import\s*\{[^}]*\bsubscribeDisplayManagerTab\b[^}]*\}\s*from '\.\/display-manager-store\.ts';/);
  assert.match(component, /useSyncExternalStore\(\s*subscribeDisplayManagerTab,/);
  assert.match(component, /displayManagerTabSnapshot\(\)\.tab/);
  assert.match(component, /setDisplayManagerTab\(next\)/);
  assert.match(component, /onClick=\{\(\) => setDisplayManagerTab\(entry\.id\)\}/);
  assert.match(component, /nextDisplayManagerTab\(tab, event\.key\)/, 'keyboard navigation uses the pure model');
  assert.match(component, /event\.preventDefault\(\);/, 'arrow/Home/End keys keep their strip semantics');
  assert.match(component, /tabRefs\.current\[next\]\?\.focus\(\);/, 'keyboard navigation moves focus to the new tab');
  assert.equal(
    component.includes('resetDisplayManagerTab'),
    false,
    'mount, unmount, hiding the manager or switching domain never clears the persisted page',
  );
  assert.equal(component.includes('useState'), false, 'the DisplayManager has no local tab state to reset on remount');
  assert.match(component, /role="tablist"/);
  assert.match(component, /role="tab"/);
  assert.match(component, /role="tabpanel"/);
  assert.match(component, /aria-selected=\{tab === entry\.id\}/);
  assert.match(component, /aria-controls=\{`sw-display-manager-panel-\$\{entry\.id\}`\}/);
  assert.match(component, /aria-labelledby=\{`sw-display-manager-tab-\$\{tab\}`\}/);
  assert.match(component, /tabIndex=\{tab === entry\.id \? 0 : -1\}/);
  assert.match(component, /tab === 'appearance' \? \(/);
  assert.match(component, /tab === 'lights' \? \([\s\S]*?<div className="concept-tray--default sw-display-manager__lights">\s*<div className="concept-tray__body">\s*<DisplayLightsBody \/>\s*<\/div>\s*<\/div>/);
  assert.match(component, /tab === 'decals' \? \(\s*<DisplayDecalsBody \/>/);
  assert.match(component, /tab === 'cameras' \? \(\s*<DisplayCamerasBody \/>/);
  assert.match(component, /tab === 'scenes' \? \(/);
  assert.match(component, /<MaterialsBody \/>/);
  assert.match(component, /<DisplayLightsBody \/>/);
  assert.match(component, /<DisplayDecalsBody \/>/);
  assert.match(component, /<DisplayCamerasBody \/>/);
  assert.match(component, /<ScenesBody \/>/);
  assert.match(component, /<DisplayBody part="shadows" \/>/);
  assert.match(component, /<DisplayBody part="fog" \/>/);
  assert.match(
    component,
    /<div className="concept-tray--default sw-display-manager__display">\s*<div className="concept-tray__body">\s*\{tab === 'shadows' \? <DisplayBody part="shadows" \/> : <DisplayBody part="fog" \/>\}\s*<\/div>\s*<\/div>/,
    'Shadows/Fog keep the concept tray style ancestors without changing global CSS',
  );
  assert.equal(
    component.includes('export function DisplayBody'),
    false,
    'Shadows/Fog are the shipped DisplayBody, not a copied implementation',
  );
  assert.doesNotMatch(component, /invoke\(|cad_command|runCommand\(|submitCommand\(/,
    'the DisplayManager adds no command or IPC call');
  assert.doesNotMatch(component, /localStorage|sessionStorage|indexedDB|fetch\(/,
    'the page selection is never stored or fetched');
  assert.doesNotMatch(component, /runAction\(|dispatchMessage|window\./,
    'the DisplayManager only switches local pages');
  assert.doesNotMatch(component, /[\u4e00-\u9fff]/, 'the component carries no hard-coded Chinese copy');
});

test('the page model adds no command, IPC or persistence', async () => {
  const model = await readModule(MODEL);
  assert.doesNotMatch(model, /invoke\(|cad_[a-z_]+|localStorage|sessionStorage|indexedDB|fetch\(|runCommand/);
  assert.doesNotMatch(model, /[\u4e00-\u9fff]/, 'the model carries no hard-coded Chinese copy');
});

test('the Task Pane appearance entry and its Materials body stay unchanged', async () => {
  const entry = MECHANICAL_TASKPANE_ENTRIES.find(candidate => candidate.id === 'appearance');
  assert.ok(entry, 'the Task Pane still has its appearance entry');
  assert.equal(entry.kind, 'content');
  assert.equal(entry.content, 'appearance');
  assert.equal(entry.labelKey, 'mechanical.manager.appearance');
  const [taskpane, view] = await Promise.all([
    readModule(TASKPANE),
    readModule(TASKPANE_VIEW),
  ]);
  assert.match(taskpane, /labelKey: 'mechanical\.manager\.appearance'/);
  assert.match(view, /openContent === 'appearance' \?/);
  assert.match(view, /<MaterialsBody \/>/);
});

test('SCENE, SHADOWS and FOG are admitted in both concept and mechanical and refused elsewhere', () => {
  assert.deepEqual(commandOwnerDomains('SCENE'), ['concept', 'mechanical']);
  assert.equal(commandAllowedInDomain('SCENE', 'concept'), true);
  assert.equal(commandAllowedInDomain('SCENE', 'mechanical'), true);
  assert.equal(commandAllowedInDomain('SCENE', 'cad2d'), false);
  assert.equal(commandAllowedInDomain('SCENE', 'bim'), false);
  assert.deepEqual(commandOwnerDomains('scene rename demo'), ['concept', 'mechanical']);
  for (const command of ['SHADOWS', 'FOG']) {
    assert.deepEqual(commandOwnerDomains(command), ['concept', 'mechanical'], command);
    assert.equal(commandAllowedInDomain(command, 'concept'), true, command);
    assert.equal(commandAllowedInDomain(command, 'mechanical'), true, command);
    assert.equal(commandAllowedInDomain(command, 'cad2d'), false, `${command} must not run in cad2d`);
    assert.equal(commandAllowedInDomain(command, 'bim'), false, `${command} must not run in bim`);
  }
  assert.deepEqual(commandOwnerDomains('shadows sun 90 45'), ['concept', 'mechanical']);
  assert.deepEqual(commandOwnerDomains('fog range 100 1000'), ['concept', 'mechanical']);
});

test('both catalogs carry the DisplayManager label and the reused page labels', async () => {
  const [zh, en] = await Promise.all([readCatalog('zh-CN'), readCatalog('en')]);

  assert.deepEqual(Object.keys(zh).sort(), Object.keys(en).sort());
  assert.equal(zh['mechanical.manager.display'], '显示管理器');
  assert.equal(en['mechanical.manager.display'], 'DisplayManager');
  for (const key of [
    'mechanical.manager.appearance',
    'mechanical.manager.decals',
    'mechanical.manager.decals.empty',
    'mechanical.manager.lights',
    'mechanical.manager.cameras',
    'concept.panel.scenes',
    'concept.panel.shadows',
    'concept.panel.fog',
  ]) {
    assert.equal(typeof zh[key], 'string', `zh-CN is missing ${key}`);
    assert.equal(typeof en[key], 'string', `en is missing ${key}`);
  }
  assert.equal(zh['mechanical.manager.cameras'], '相机');
  assert.equal(en['mechanical.manager.cameras'], 'Cameras');
  assert.equal(zh['mechanical.manager.decals'], '贴花');
  assert.equal(en['mechanical.manager.decals'], 'Decals');
  assert.equal(zh['mechanical.manager.decals.empty'], '尚未提供贴花列表。');
  assert.equal(en['mechanical.manager.decals.empty'], 'The decal list is not available yet.');
  assert.equal(zh['mechanical.manager.lights'], '灯光');
  assert.equal(en['mechanical.manager.lights'], 'Lights');
  for (const value of [zh['mechanical.manager.display'], en['mechanical.manager.display']]) {
    assert.ok(value.length > 0);
    assert.doesNotMatch(value, /solidworks|sketchup|revit|autocad/i);
    assert.doesNotMatch(value, /未实现|pending|宿主|host|not implemented/i);
  }
});

test('the DisplayManager stylesheet stays mechanical-scoped and self-contained', async () => {
  const css = await readModule(CSS);
  const stripped = css.replace(/\/\*[\s\S]*?\*\//g, '');
  const selectors = stripped
    .split('}')
    .map(block => block.split('{')[0].trim())
    .filter(Boolean);

  assert.ok(selectors.length > 0, 'the stylesheet has rules');
  for (const selector of selectors) {
    for (const part of selector.split(',')) {
      assert.ok(
        part.trim().startsWith(':root[data-domain="mechanical"]'),
        `${part.trim()} is not scoped to the mechanical domain`,
      );
    }
  }
  for (const token of [
    '.sw-display-manager',
    '.sw-display-manager__tabs',
    '.sw-display-manager__tab',
    '.sw-display-manager__tab[aria-selected="true"]',
    '.sw-display-manager__tab:focus-visible',
    '.sw-display-manager__panel',
    '.sw-display-manager__appearance',
    '.sw-display-manager__display',
    '.sw-display-manager__lights',
    '.sw-display-manager__cameras',
    '.display-decals',
    '.display-decals__empty',
    '.sw-cameras__save',
    '.sw-cameras__list',
    '.sw-cameras__row',
    '.sw-cameras__confirm',
    '.sw-cameras__empty',
    '.concept-tray__body',
    '.concept-scenespanel',
    '.concept-materialsPanel',
    '.concept-displaypanels',
  ]) {
    assert.ok(stripped.includes(token), `${token} is styled`);
  }
  assert.doesNotMatch(css, /solidworks|sketchup|revit|autocad|https?:\/\/|@import|url\(/i);
  assert.doesNotMatch(css, /未实现|pending|宿主|host/i);
});

test('the DisplayManager files stay under the code-file ceiling', async () => {
  const files = [
    ['MechanicalDisplayManager.tsx', await readModule(COMPONENT)],
    ['DisplayCamerasBody.tsx', await readModule(CAMERAS_COMPONENT)],
    ['DisplayDecalsBody.tsx', await readModule(DECALS_COMPONENT)],
    ['DisplayLightsBody.tsx', await readModule(LIGHTS_COMPONENT)],
    ['display-manager.ts', await readModule(MODEL)],
    ['display-manager-store.ts', await readModule(STORE)],
    ['mechanical-display.css', await readModule(CSS)],
    ['domains/mechanical/tray.ts', await readModule(TRAY)],
    ['domains/ui/DomainTray.tsx', await readModule(DOMAIN_TRAY)],
    ['domains/ui/tray-body.tsx', await readModule(TRAY_BODY)],
  ];
  for (const [name, text] of files) {
    const lines = physicalLines(text);
    assert.ok(lines > 0 && lines <= 1000, `${name} is ${lines} lines`);
  }
});
