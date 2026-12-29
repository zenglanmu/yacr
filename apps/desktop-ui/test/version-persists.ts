// Split out of `mechanical-manager-drag.test.ts` (piece 2) to keep both files within the 500-line gate.
import test, { afterEach, beforeEach } from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { readCatalog, readModule } from './helpers.ts';
import {
  MECHANICAL_MANAGER_TABS,
  orderedManagerTabs,
  visibleManagerTabsInOrder,
} from '../src/domains/mechanical/manager-tabs.ts';
import {
  MANAGER_PANE_TABS_STORAGE_KEY,
  MANAGER_PANE_TABS_STORAGE_VERSION,
  managerTabOrderSnapshot,
  managerTabsSnapshot,
  moveManagerTab,
  reloadManagerTabsForTests,
  resetManagerTabs,
  setManagerTabVisible,
  setManagerTabsStorageForTests,
  subscribeManagerTabs,
} from '../src/domains/mechanical/manager-tabs-store.ts';
import {
  mechanicalManagerSnapshot,
  setMechanicalManager,
} from '../src/domains/mechanical/manager-store.ts';


const DATA = 'domains/mechanical/manager-tabs.ts';
const STORE = 'domains/mechanical/manager-tabs-store.ts';
const TRAY = 'domains/ui/DomainTray.tsx';
const DIALOG = 'domains/mechanical/ManagerPaneTabsDialog.tsx';
const CSS = 'domains/mechanical/mechanical-manager-drag.css';
const BASE_CSS = 'domains/mechanical/mechanical-manager.css';
const SCOPE = ':root[data-domain="mechanical"]';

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

function visibleIds() {
  const snapshot = managerTabsSnapshot();
  return visibleManagerTabsInOrder(snapshot.hidden, snapshot.order).map(tab => tab.id);
}

function physicalLines(text) {
  return text.endsWith('\n') ? text.slice(0, -1).split('\n').length : text.split('\n').length;
}

test('version 2 persists hidden plus order and version 1 hidden-only hydrates with default order', () => {
  const storage = memoryStorage();
  setManagerTabsStorageForTests(storage);
  assert.deepEqual([...managerTabOrderSnapshot()], IDS);

  assert.equal(moveManagerTab('mechanical.display', 'mechanical.tree'), true);
  const payload = JSON.parse(storage.entries.get(MANAGER_PANE_TABS_STORAGE_KEY));
  assert.deepEqual(payload, {
    version: MANAGER_PANE_TABS_STORAGE_VERSION,
    hidden: [],
    order: ['mechanical.display', 'mechanical.tree', 'mechanical.properties', 'mechanical.configurations'],
  });
  assert.equal(storage.entries.size, 1, 'the order update writes only the one tab key');

  resetManagerTabs();
  const legacy = memoryStorage({
    [MANAGER_PANE_TABS_STORAGE_KEY]: JSON.stringify({
      version: 1,
      hidden: ['mechanical.properties', 'mechanical.display'],
    }),
  });
  setManagerTabsStorageForTests(legacy);
  assert.deepEqual([...managerTabOrderSnapshot()], IDS, 'version 1 keeps the default order');
  assert.deepEqual([...managerTabsSnapshot().hidden], [
    'mechanical.properties',
    'mechanical.display',
  ]);
  assert.equal(legacy.writes.length, 0, 'hydration never writes');

  resetManagerTabs();
  const v2HiddenOnly = memoryStorage({
    [MANAGER_PANE_TABS_STORAGE_KEY]: JSON.stringify({
      version: 2,
      hidden: ['mechanical.display'],
    }),
  });
  setManagerTabsStorageForTests(v2HiddenOnly);
  assert.deepEqual([...managerTabOrderSnapshot()], IDS, 'missing order defaults to strip order');
  assert.deepEqual([...managerTabsSnapshot().hidden], ['mechanical.display']);
  assert.deepEqual(visibleIds(), [
    'mechanical.tree',
    'mechanical.properties',
    'mechanical.configurations',
  ]);
});

test('stored order drops unknown and duplicate ids, completes missing primaries and keeps the hidden set', () => {
  const payload = {
    version: 2,
    hidden: ['mechanical.properties'],
    order: [
      'mechanical.display',
      'mechanical.display',
      'mechanical.mates',
      'mechanical.tree',
      7,
      null,
    ],
  };
  const storage = memoryStorage({
    [MANAGER_PANE_TABS_STORAGE_KEY]: JSON.stringify(payload),
  });
  setManagerTabsStorageForTests(storage);
  assert.deepEqual([...managerTabOrderSnapshot()], [
    'mechanical.display',
    'mechanical.tree',
    'mechanical.properties',
    'mechanical.configurations',
  ], 'valid ids keep their order and missing primaries are appended in registered order');
  assert.deepEqual([...managerTabsSnapshot().hidden], ['mechanical.properties']);
  assert.deepEqual(visibleIds(), [
    'mechanical.display',
    'mechanical.tree',
    'mechanical.configurations',
  ]);
  assert.equal(storage.writes.length, 0);

  // The hidden primary still occupies its slot; showing it restores that place.
  assert.equal(setManagerTabVisible('mechanical.properties', true), true);
  assert.deepEqual([...managerTabOrderSnapshot()], [
    'mechanical.display',
    'mechanical.tree',
    'mechanical.properties',
    'mechanical.configurations',
  ]);
  assert.deepEqual(visibleIds(), [
    'mechanical.display',
    'mechanical.tree',
    'mechanical.properties',
    'mechanical.configurations',
  ]);
});

test('bad, missing and unknown-only orders fall back or complete while visibility survives', () => {
  const badOrders = [
    'mechanical.tree',
    42,
    null,
    {},
    ['not-a-tab'],
    [1, null, false],
  ];
  for (const order of badOrders) {
    const storage = memoryStorage({
      [MANAGER_PANE_TABS_STORAGE_KEY]: JSON.stringify({
        version: 2,
        hidden: ['mechanical.properties'],
        order,
      }),
    });
    setManagerTabsStorageForTests(storage);
    assert.deepEqual(
      [...managerTabOrderSnapshot()],
      IDS,
      `bad order ${JSON.stringify(order)} falls back to the default`,
    );
    assert.deepEqual(
      [...managerTabsSnapshot().hidden],
      ['mechanical.properties'],
      'a repaired order never discards the hidden set',
    );
    assert.deepEqual(visibleIds(), [
      'mechanical.tree',
      'mechanical.configurations',
      'mechanical.display',
    ]);
    assert.equal(storage.writes.length, 0);
  }

  const missingOrder = memoryStorage({
    [MANAGER_PANE_TABS_STORAGE_KEY]: JSON.stringify({
      version: 2,
      hidden: ['mechanical.display'],
    }),
  });
  setManagerTabsStorageForTests(missingOrder);
  assert.deepEqual([...managerTabOrderSnapshot()], IDS);
  assert.deepEqual([...managerTabsSnapshot().hidden], ['mechanical.display']);

  const wrongVersion = memoryStorage({
    [MANAGER_PANE_TABS_STORAGE_KEY]: JSON.stringify({
      version: 3,
      hidden: ['mechanical.display'],
      order: [...IDS].reverse(),
    }),
  });
  setManagerTabsStorageForTests(wrongVersion);
  assert.deepEqual([...managerTabOrderSnapshot()], IDS);
  assert.equal(managerTabsSnapshot().hidden.size, 0, 'another version falls back wholly');
});

test('moveManagerTab moves before, before the next and to the end without touching hidden or active', () => {
  const storage = memoryStorage();
  setManagerTabsStorageForTests(storage);

  assert.equal(moveManagerTab('mechanical.tree', 'mechanical.tree'), false, 'a self drop is a no-op');
  assert.equal(moveManagerTab('mechanical.mates', 'mechanical.tree'), false, 'an unknown source is refused');
  assert.equal(moveManagerTab('mechanical.tree', 'mechanical.mates'), false, 'an unknown target is refused');
  assert.equal(moveManagerTab('mechanical.tree', 'mechanical.properties'), false, 'an unchanged move is refused');
  assert.equal(moveManagerTab('mechanical.display', null), false, 'an already-last tab is refused');
  assert.equal(storage.writes.length, 0, 'refused moves write nothing');
  assert.deepEqual([...managerTabOrderSnapshot()], IDS);

  setMechanicalManager('mechanical.properties');
  assert.equal(moveManagerTab('mechanical.display', 'mechanical.tree'), true);
  assert.deepEqual([...managerTabOrderSnapshot()], [
    'mechanical.display',
    'mechanical.tree',
    'mechanical.properties',
    'mechanical.configurations',
  ]);
  assert.equal(mechanicalManagerSnapshot().active, 'mechanical.properties', 'moving never switches the active manager');

  assert.equal(moveManagerTab('mechanical.tree', 'mechanical.configurations'), true);
  assert.deepEqual([...managerTabOrderSnapshot()], [
    'mechanical.display',
    'mechanical.properties',
    'mechanical.tree',
    'mechanical.configurations',
  ], 'a move before a later target inserts exactly there');

  assert.equal(moveManagerTab('mechanical.tree', null), true);
  assert.deepEqual([...managerTabOrderSnapshot()], [
    'mechanical.display',
    'mechanical.properties',
    'mechanical.configurations',
    'mechanical.tree',
  ], 'a null before-id moves the tab to the end');

  setMechanicalManager('mechanical.mates');
  assert.equal(moveManagerTab('mechanical.properties', 'mechanical.display'), true);
  assert.equal(mechanicalManagerSnapshot().active, 'mechanical.mates', 'a secondary active manager stays active');
  assert.equal(storage.writes.length, 4, 'each real change writes once');

  assert.equal(setManagerTabVisible('mechanical.properties', false), true);
  const hiddenBeforeMove = new Set(managerTabsSnapshot().hidden);
  assert.equal(moveManagerTab('mechanical.tree', 'mechanical.display'), true);
  assert.equal(managerTabOrderSnapshot().includes('mechanical.properties'), true, 'hidden primaries stay in the order');
  assert.deepEqual([...managerTabsSnapshot().hidden], [...hiddenBeforeMove], 'moving never changes visibility');
  assert.deepEqual([...managerTabOrderSnapshot()], [
    'mechanical.properties',
    'mechanical.tree',
    'mechanical.display',
    'mechanical.configurations',
  ]);
  assert.deepEqual(visibleIds(), [
    'mechanical.tree',
    'mechanical.display',
    'mechanical.configurations',
  ]);
});

test('hiding the active primary selects the first visible primary in the persisted order', () => {
  const storage = memoryStorage();
  setManagerTabsStorageForTests(storage);
  assert.equal(moveManagerTab('mechanical.display', 'mechanical.tree'), true);
  setMechanicalManager('mechanical.tree');
  assert.equal(setManagerTabVisible('mechanical.tree', false), true);
  assert.equal(
    mechanicalManagerSnapshot().active,
    'mechanical.display',
    'the first visible primary follows the current order, not registered order',
  );
  assert.deepEqual([...managerTabOrderSnapshot()], [
    'mechanical.display',
    'mechanical.tree',
    'mechanical.properties',
    'mechanical.configurations',
  ], 'hiding keeps the full order');

  setMechanicalManager('mechanical.mates');
  assert.equal(setManagerTabVisible('mechanical.properties', false), true);
  assert.equal(mechanicalManagerSnapshot().active, 'mechanical.mates', 'a secondary active is not preempted');

  assert.equal(setManagerTabVisible('mechanical.configurations', false), true);
  assert.equal(visibleIds().length, 1);
  assert.equal(setManagerTabVisible('mechanical.display', false), false, 'the last visible primary cannot be hidden');
});

test('the order and hidden set survive a restart and reset clears the one key', () => {
  const storage = memoryStorage();
  setManagerTabsStorageForTests(storage);
  assert.equal(moveManagerTab('mechanical.display', 'mechanical.tree'), true);
  assert.equal(setManagerTabVisible('mechanical.properties', false), true);
  const saved = storage.entries.get(MANAGER_PANE_TABS_STORAGE_KEY);
  assert.deepEqual(JSON.parse(saved), {
    version: 2,
    hidden: ['mechanical.properties'],
    order: [
      'mechanical.display',
      'mechanical.tree',
      'mechanical.properties',
      'mechanical.configurations',
    ],
  });

  const restarted = memoryStorage({ [MANAGER_PANE_TABS_STORAGE_KEY]: saved });
  setManagerTabsStorageForTests(restarted);
  assert.deepEqual([...managerTabOrderSnapshot()], [
    'mechanical.display',
    'mechanical.tree',
    'mechanical.properties',
    'mechanical.configurations',
  ]);
  assert.deepEqual([...managerTabsSnapshot().hidden], ['mechanical.properties']);
  assert.deepEqual(visibleIds(), [
    'mechanical.display',
    'mechanical.tree',
    'mechanical.configurations',
  ]);
  assert.equal(restarted.writes.length, 0);

  let calls = 0;
  const unsubscribe = subscribeManagerTabs(() => { calls += 1; });
  resetManagerTabs();
  assert.equal(calls, 1, 'resetting a changed order notifies once');
  assert.equal(restarted.entries.has(MANAGER_PANE_TABS_STORAGE_KEY), false, 'reset clears the stored key');
  assert.deepEqual(restarted.removes, [MANAGER_PANE_TABS_STORAGE_KEY]);
  assert.deepEqual([...managerTabOrderSnapshot()], IDS);
  assert.equal(managerTabsSnapshot().hidden.size, 0);
  resetManagerTabs();
  assert.equal(calls, 1, 'reset at the default publishes nothing');
  unsubscribe();

  // A reload after clearing stays at the default.
  reloadManagerTabsForTests();
  assert.deepEqual([...managerTabOrderSnapshot()], IDS);
  assert.equal(managerTabsSnapshot().hidden.size, 0);
});

test('a blocked or throwing storage still moves and resets in memory', () => {
  const throwing = {
    getItem() { throw new Error('private mode'); },
    setItem() { throw new Error('quota'); },
    removeItem() { throw new Error('refused'); },
  };
  setManagerTabsStorageForTests(throwing);
  assert.deepEqual([...managerTabOrderSnapshot()], IDS);
  assert.equal(moveManagerTab('mechanical.display', 'mechanical.tree'), true);
  assert.deepEqual([...managerTabOrderSnapshot()], [
    'mechanical.display',
    'mechanical.tree',
    'mechanical.properties',
    'mechanical.configurations',
  ]);
  assert.doesNotThrow(() => resetManagerTabs());
  assert.deepEqual([...managerTabOrderSnapshot()], IDS);
  assert.equal(moveManagerTab('mechanical.properties', 'mechanical.tree'), true);
  assert.equal(setManagerTabVisible('mechanical.display', false), true);
  assert.equal(managerTabsSnapshot().hidden.has('mechanical.display'), true);

  setManagerTabsStorageForTests(null);
  assert.equal(moveManagerTab('mechanical.tree', null), true, 'no storage still reorders in memory');
  assert.deepEqual([...managerTabOrderSnapshot()], [
    'mechanical.properties',
    'mechanical.configurations',
    'mechanical.display',
    'mechanical.tree',
  ]);
});
export { BASE_CSS, CSS, DATA, DIALOG, IDS, SCOPE, STORE, TRAY, memoryStorage, physicalLines, stripComments, visibleIds };
