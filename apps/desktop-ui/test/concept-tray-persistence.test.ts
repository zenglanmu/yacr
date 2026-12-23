// Chrome-local persistence for the concept tray workspace layout.
//
// These suites run in plain Node without a DOM: storage is injected with a
// structural fake (`setConceptTrayStorageForTests`), and the pure
// serialize/parse helpers are exercised directly on hostile payloads.
import test, { afterEach, beforeEach } from 'node:test';
import assert from 'node:assert/strict';
import { CONCEPT_TRAY } from '../src/domains/concept/tray.ts';
import {
  conceptTrayForPanel,
  conceptTrayLayoutSnapshot,
  conceptTrayPanelIds,
  conceptTrayStack,
  createConceptTray,
  deleteConceptTray,
  dockConceptTrayPanel,
  floatingConceptTrayPanelIds,
  floatingConceptTrayPanelPosition,
  flushConceptTrayLayoutPersistence,
  floatConceptTrayPanel,
  hideConceptTrayPanel,
  isConceptTrayPanelFloating,
  isConceptTrayPanelVisible,
  listConceptTrays,
  makeConceptTrayFromPanel,
  moveConceptCustomTrayPanel,
  moveConceptTrayPanel,
  raiseConceptTray,
  raiseConceptTrayFloatingPanel,
  reloadConceptTrayLayoutFromStorage,
  renameConceptTray,
  reorderConceptCustomTrayPanel,
  reorderConceptTrayPanel,
  resetConceptTrayPanels,
  setConceptTrayFloatingPanelPosition,
  setConceptTrayPanel,
  setConceptTrayPanelVisible,
  setConceptTrayPosition,
  setConceptTrayVisible,
  subscribeConceptTrayLayout,
  visibleConceptTrayPanels,
} from '../src/domains/concept/tray-layout.ts';
import {
  CONCEPT_TRAY_LAYOUT_STORAGE_KEY,
  CONCEPT_TRAY_LAYOUT_STORAGE_VERSION,
  parseConceptTrayStorage,
  resetConceptTrayStorageForTests,
  serializeConceptTrayStorage,
  setConceptTrayStorageForTests,
} from '../src/domains/concept/tray-storage.ts';

const KEY = CONCEPT_TRAY_LAYOUT_STORAGE_KEY;
const IDS = CONCEPT_TRAY.map(panel => panel.id);

function defaultLayout() {
  return {
    hidden: [],
    order: [...IDS],
    floating: [],
    positions: {},
    trays: [],
    trayStack: [],
    defaultDock: 'right',
    defaultPosition: null,
  };
}

function sampleLayout() {
  return {
    hidden: [IDS[1]],
    order: [IDS[2], IDS[0], IDS[1], ...IDS.slice(3)],
    floating: [IDS[0]],
    positions: { [IDS[0]]: { x: 10, y: 20 } },
    trays: [{
      id: 'tray-1',
      name: 'Detail',
      panelIds: [IDS[2]],
      position: { x: 3, y: 4 },
      visible: false,
      dock: null,
    }],
    trayStack: ['tray-1'],
    defaultDock: 'floating',
    defaultPosition: { x: 30, y: 40 },
  };
}

function createStorage(initial = {}) {
  const data = new Map(Object.entries(initial));
  const calls = { get: [], set: [], remove: [] };
  return {
    data,
    calls,
    getItem(key) {
      calls.get.push(key);
      return data.has(key) ? data.get(key) : null;
    },
    setItem(key, value) {
      calls.set.push([key, value]);
      data.set(key, String(value));
    },
    removeItem(key) {
      calls.remove.push(key);
      data.delete(key);
    },
  };
}

function withMemoryStorage(raw = null) {
  const storage = createStorage(raw === null ? {} : { [KEY]: raw });
  setConceptTrayStorageForTests(storage);
  reloadConceptTrayLayoutFromStorage();
  return storage;
}

function cleanup() {
  resetConceptTrayStorageForTests();
  resetConceptTrayPanels();
}

beforeEach(cleanup);
afterEach(cleanup);

test('serialize/parse roundtrips the workspace fields with a version', () => {
  const layout = sampleLayout();
  const raw = serializeConceptTrayStorage(layout);
  const payload = JSON.parse(raw);
  assert.equal(payload.version, CONCEPT_TRAY_LAYOUT_STORAGE_VERSION);
  assert.equal(payload.version, 1);
  assert.deepEqual(Object.keys(payload).sort(), [
    'defaultDock', 'defaultPosition', 'floating', 'hidden', 'order', 'positions',
    'trayStack', 'trays', 'version',
  ]);
  const restored = parseConceptTrayStorage(raw, IDS, defaultLayout());
  assert.deepEqual(restored, layout);
  assert.deepEqual(
    parseConceptTrayStorage(raw, CONCEPT_TRAY, defaultLayout()),
    layout,
    'panel objects and bare ids are both accepted',
  );
  assert.ok(Object.isFrozen(restored));
  assert.ok(Object.isFrozen(restored.hidden));
  assert.ok(Object.isFrozen(restored.positions));
  assert.ok(Object.isFrozen(restored.trays[0]));
  assert.ok(Object.isFrozen(restored.trays[0].panelIds));
});

test('unreadable, oversized and other-version payloads fall back to defaults', () => {
  const defaults = defaultLayout();
  for (const raw of [
    undefined,
    null,
    42,
    {},
    '',
    '   ',
    'not json',
    '[]',
    'null',
    '{"version":0}',
    '{"version":2,"order":[]}',
    '{"order":[]}',
    'x'.repeat(300_000),
  ]) {
    assert.deepEqual(parseConceptTrayStorage(raw, IDS, defaults), defaults);
  }
  assert.deepEqual(
    parseConceptTrayStorage('{"version":1}', IDS, defaults),
    defaults,
    'a valid version with no fields resolves to the default layout',
  );
  assert.deepEqual(parseConceptTrayStorage('{}', [], defaults), defaults);
});

test('parse cleans unknown, duplicate and removed panel ids and appends new panels', () => {
  const raw = JSON.stringify({
    version: 1,
    hidden: [IDS[1], IDS[1], 'concept.unknown', 7],
    order: [IDS[2], IDS[2], 'concept.removed', IDS[0]],
    floating: [IDS[0], IDS[0], 'concept.unknown'],
    positions: {
      [IDS[0]]: { x: 4, y: 5 },
      'concept.unknown': { x: 1, y: 2 },
      [IDS[1]]: { x: 9, y: 9 },
    },
    trays: [],
    trayStack: [],
  });
  const restored = parseConceptTrayStorage(raw, IDS, defaultLayout());
  assert.deepEqual(
    [...restored.order],
    [IDS[2], IDS[0], IDS[1], ...IDS.slice(3)],
    'stored prefix followed by every missing panel in default order',
  );
  assert.deepEqual([...restored.hidden], [IDS[1]]);
  assert.deepEqual([...restored.floating], [IDS[0]]);
  assert.deepEqual(restored.positions, { [IDS[0]]: { x: 4, y: 5 } });

  const subset = IDS.slice(0, 4);
  const older = JSON.stringify({
    version: 1,
    order: [IDS[5], IDS[2], IDS[0], IDS[0]],
    hidden: [IDS[5], IDS[1]],
    floating: [],
    positions: {},
    trays: [{
      id: 'tray-1',
      name: 'A',
      panelIds: [IDS[3], IDS[5], IDS[3]],
      position: null,
      visible: true,
    }],
    trayStack: ['tray-1'],
  });
  const trimmed = parseConceptTrayStorage(older, subset, defaultLayout());
  assert.deepEqual([...trimmed.order], [IDS[2], IDS[0], IDS[1], IDS[3]]);
  assert.deepEqual([...trimmed.hidden], [IDS[1]]);
  assert.deepEqual([...trimmed.trays[0].panelIds], [IDS[3]]);
});

test('custom trays with invalid ids, names, duplicates or overlaps are repaired', () => {
  const raw = JSON.stringify({
    version: 1,
    order: IDS,
    hidden: [IDS[0]],
    floating: [IDS[1], IDS[2], IDS[0], IDS[3]],
    positions: {},
    trays: [
      { id: '../bad', name: 'Bad', panelIds: [IDS[1]], position: null, visible: true },
      {
        id: 'tray-1',
        name: ' Detail ',
        panelIds: [IDS[1], IDS[1], 'concept.unknown'],
        position: { x: -5, y: 7 },
        visible: false,
      },
      { id: 'tray-1', name: 'Another', panelIds: [IDS[2]], position: null, visible: true },
      { id: 'tray-2', name: 'detail', panelIds: [IDS[2]], position: null, visible: true },
      { id: 'default', name: 'Reserved', panelIds: [IDS[2]], position: null, visible: true },
      { id: 'tray-4', name: '   ', panelIds: [IDS[2]], position: null, visible: true },
      { id: 'tray-6', name: 'Bad\u0000Name', panelIds: [IDS[2]], position: null, visible: true },
      { id: 'tray-7', name: 'No List', panelIds: 'nope', position: null, visible: true },
      { id: 'tray-3', name: 'Second', panelIds: [IDS[2], IDS[1]], position: null, visible: true },
      { id: 'tray-5', name: 'Third', panelIds: [IDS[0]], position: { x: 1, y: 2 }, visible: true },
      { id: 'tray-8', name: 'Bad Visible', panelIds: [], position: null, visible: 'yes' },
    ],
    trayStack: ['tray-3', 'tray-unknown', 'tray-1', 'tray-3'],
  });
  const restored = parseConceptTrayStorage(raw, IDS, defaultLayout());
  assert.deepEqual(
    restored.trays.map(tray => tray.id),
    ['tray-1', 'tray-6', 'tray-3', 'tray-5', 'tray-8'],
  );
  const first = restored.trays[0];
  assert.equal(first.name, 'Detail');
  assert.deepEqual([...first.panelIds], [IDS[1]]);
  assert.deepEqual(first.position, { x: 0, y: 7 });
  assert.equal(first.visible, false);
  assert.equal(restored.trays[1].name, 'BadName', 'control characters are stripped from a name');
  assert.deepEqual([...restored.trays[1].panelIds], [IDS[2]]);

  const second = restored.trays[2];
  assert.deepEqual([...second.panelIds], [], 'a panel already owned stays with the first tray');
  const third = restored.trays[3];
  assert.deepEqual([...third.panelIds], [], 'a hidden panel is never owned by a custom tray');
  const fourth = restored.trays[4];
  assert.equal(fourth.visible, true, 'a non-boolean visible falls back to shown');
  assert.deepEqual([...restored.floating], [IDS[3]], 'owned, hidden and duplicate floaters drop');
  assert.deepEqual(
    [...restored.trayStack],
    ['tray-3', 'tray-1', 'tray-6', 'tray-5', 'tray-8'],
  );
  assert.equal(restored.trays[3].name, 'Third');

  const longName = 'n'.repeat(100);
  const longRaw = JSON.stringify({
    version: 1,
    order: IDS,
    hidden: [],
    floating: [],
    positions: {},
    trays: [{ id: 'tray-1', name: longName, panelIds: [], position: null, visible: true }],
    trayStack: ['tray-1'],
  });
  const longRestored = parseConceptTrayStorage(longRaw, IDS, defaultLayout());
  assert.equal(longRestored.trays[0].name.length, 64);
});

test('floating windows keep only valid positions for visible floating panels', () => {
  const raw = JSON.stringify({
    version: 1,
    order: IDS,
    hidden: [IDS[0]],
    floating: [IDS[0], IDS[1], IDS[2], 'concept.unknown'],
    positions: {
      [IDS[0]]: { x: 1, y: 2 },
      [IDS[1]]: { x: '1', y: 2 },
      [IDS[2]]: { x: 3, y: 4 },
      [IDS[3]]: { x: 5, y: 6 },
    },
    trays: [],
    trayStack: [],
  });
  const restored = parseConceptTrayStorage(raw, IDS, defaultLayout());
  assert.deepEqual([...restored.floating], [IDS[1], IDS[2]]);
  assert.deepEqual(restored.positions, { [IDS[2]]: { x: 3, y: 4 } });

  const rawNegative = JSON.stringify({
    version: 1,
    order: IDS,
    hidden: [],
    floating: [IDS[0], IDS[1], IDS[2], 'concept.unknown'],
    positions: {
      [IDS[0]]: { x: -4, y: 5 },
      [IDS[1]]: { x: '1', y: 2 },
      [IDS[2]]: { x: 3, y: 4 },
    },
    trays: [],
    trayStack: [],
  });
  const clamped = parseConceptTrayStorage(rawNegative, IDS, defaultLayout());
  assert.deepEqual([...clamped.floating], [IDS[0], IDS[1], IDS[2]]);
  assert.deepEqual(clamped.positions, {
    [IDS[0]]: { x: 0, y: 5 },
    [IDS[2]]: { x: 3, y: 4 },
  });
});

test('prototype-polluting keys in storage are ignored', () => {
  const positionsJson = `{"__proto__":{"x":9,"y":9},"constructor":{"x":9,"y":9},"${IDS[0]}":{"x":5,"y":6}}`;
  const raw = `{"version":1,"order":${JSON.stringify(IDS)},"hidden":[],"floating":${JSON.stringify([IDS[0]])},"positions":${positionsJson},"trays":[{"id":"__proto__","name":"Bad","panelIds":${JSON.stringify([IDS[1]])},"position":null,"visible":true},{"id":"constructor","name":"Worse","panelIds":${JSON.stringify([IDS[2]])},"position":null,"visible":true}],"trayStack":[]}`;
  const restored = parseConceptTrayStorage(raw, IDS, defaultLayout());
  assert.deepEqual(Object.keys(restored.positions), [IDS[0]]);
  assert.deepEqual(restored.positions, { [IDS[0]]: { x: 5, y: 6 } });
  assert.deepEqual([...restored.trays], []);
  assert.equal({}.x, undefined);
  assert.equal(Object.getPrototypeOf({}), Object.prototype);
});

test('reload restores persisted state and notifies subscribers', () => {
  const layout = sampleLayout();
  const storage = createStorage({ [KEY]: serializeConceptTrayStorage(layout) });
  setConceptTrayStorageForTests(storage);
  let calls = 0;
  const off = subscribeConceptTrayLayout(() => { calls += 1; });
  reloadConceptTrayLayoutFromStorage();
  assert.equal(calls, 1);

  const restored = conceptTrayLayoutSnapshot();
  assert.deepEqual([...restored.hidden], [IDS[1]]);
  assert.deepEqual([...conceptTrayPanelIds()], layout.order);
  assert.equal(isConceptTrayPanelVisible(IDS[1]), false);
  assert.equal(isConceptTrayPanelFloating(IDS[0]), true);
  assert.deepEqual(floatingConceptTrayPanelPosition(IDS[0]), { x: 10, y: 20 });
  assert.deepEqual([...floatingConceptTrayPanelIds()], [IDS[0]]);
  assert.equal(listConceptTrays().length, 1);
  assert.equal(listConceptTrays()[0].name, 'Detail');
  assert.equal(conceptTrayForPanel(IDS[2]), 'tray-1');
  assert.equal(conceptTrayForPanel(IDS[1]), null);
  assert.equal(conceptTrayForPanel(IDS[3]), 'default');
  assert.deepEqual(conceptTrayStack(), ['tray-1']);
  const visible = visibleConceptTrayPanels(CONCEPT_TRAY).map(panel => panel.id);
  assert.equal(visible.includes(IDS[0]), false);
  assert.equal(visible.includes(IDS[1]), false);
  assert.equal(visible.includes(IDS[2]), false);
  assert.equal(visible.includes(IDS[3]), true);

  off();
  reloadConceptTrayLayoutFromStorage();
  assert.equal(calls, 1, 'unsubscribed listeners are not notified');
});

test('every workspace change writes the latest snapshot immediately', () => {
  const storage = withMemoryStorage();
  let trayId = null;
  let secondId = null;
  const steps = [
    () => hideConceptTrayPanel(IDS[0]),
    () => setConceptTrayPanelVisible(IDS[0], true),
    () => reorderConceptTrayPanel(IDS[0], IDS[3], 'after'),
    () => moveConceptTrayPanel(IDS[0], -1),
    () => floatConceptTrayPanel(IDS[1], { x: 20, y: 30 }),
    () => floatConceptTrayPanel(IDS[2], { x: 40, y: 50 }),
    () => raiseConceptTrayFloatingPanel(IDS[1]),
    () => dockConceptTrayPanel(IDS[2]),
    () => { trayId = createConceptTray('Detail'); },
    () => renameConceptTray(trayId, 'Details'),
    () => setConceptTrayPanel(trayId, IDS[3], true),
    () => setConceptTrayVisible(trayId, false),
    () => { secondId = createConceptTray('Second'); },
    () => raiseConceptTray(trayId),
    () => deleteConceptTray(secondId),
    () => makeConceptTrayFromPanel(IDS[1]),
  ];
  for (const step of steps) {
    const before = storage.calls.set.length;
    step();
    assert.equal(storage.calls.set.length, before + 1, 'one immediate write per change');
    assert.equal(storage.data.get(KEY), serializeConceptTrayStorage(conceptTrayLayoutSnapshot()));
  }
});

test('reordering panels inside a named tray persists immediately and reloads in order', () => {
  const storage = withMemoryStorage();
  const trayId = createConceptTray('Detail');
  assert.equal(setConceptTrayPanel(trayId, IDS[3], true), true);
  assert.equal(setConceptTrayPanel(trayId, IDS[4], true), true);
  assert.equal(setConceptTrayPanel(trayId, IDS[5], true), true);

  const beforeReorder = storage.calls.set.length;
  assert.equal(reorderConceptCustomTrayPanel(trayId, IDS[5], IDS[3], 'before'), true);
  assert.equal(storage.calls.set.length, beforeReorder + 1);
  assert.equal(storage.data.get(KEY), serializeConceptTrayStorage(conceptTrayLayoutSnapshot()));
  assert.deepEqual([...listConceptTrays()[0].panelIds], [IDS[5], IDS[3], IDS[4]]);

  const beforeMove = storage.calls.set.length;
  assert.equal(moveConceptCustomTrayPanel(trayId, IDS[5], 1), true);
  assert.equal(storage.calls.set.length, beforeMove + 1);
  assert.deepEqual([...listConceptTrays()[0].panelIds], [IDS[3], IDS[5], IDS[4]]);

  const restored = parseConceptTrayStorage(storage.data.get(KEY), IDS, defaultLayout());
  assert.deepEqual([...restored.trays[0].panelIds], [IDS[3], IDS[5], IDS[4]]);
  assert.equal(restored.trays[0].name, 'Detail');

  // No-op reorder/move writes nothing and keeps the persisted order.
  const writes = storage.calls.set.length;
  assert.equal(reorderConceptCustomTrayPanel(trayId, IDS[5], IDS[3], 'after'), false);
  assert.equal(moveConceptCustomTrayPanel(trayId, IDS[3], -1), false);
  assert.equal(storage.calls.set.length, writes);
});

test('reset clears the stored entry and returns to defaults', () => {
  const storage = withMemoryStorage();
  hideConceptTrayPanel(IDS[0]);
  floatConceptTrayPanel(IDS[1], { x: 1, y: 2 });
  createConceptTray('Detail');
  assert.ok(storage.data.has(KEY));

  resetConceptTrayPanels();
  assert.equal(storage.data.has(KEY), false);
  assert.deepEqual(storage.calls.remove, [KEY]);
  assert.deepEqual([...conceptTrayLayoutSnapshot().hidden], []);
  assert.deepEqual([...conceptTrayLayoutSnapshot().order], IDS);
  assert.equal(listConceptTrays().length, 0);

  storage.data.set(KEY, serializeConceptTrayStorage(defaultLayout()));
  resetConceptTrayPanels();
  assert.equal(storage.data.has(KEY), false, 'resetting an already-default layout still clears the key');
});

test('reset cancels a waiting position save', () => {
  const storage = withMemoryStorage();
  floatConceptTrayPanel(IDS[0], { x: 1, y: 2 });
  assert.equal(setConceptTrayFloatingPanelPosition(IDS[0], { x: 5, y: 6 }), true);
  resetConceptTrayPanels();
  flushConceptTrayLayoutPersistence();
  assert.equal(storage.data.has(KEY), false);
  assert.deepEqual([...conceptTrayLayoutSnapshot().floating], []);
});

test('position drags are coalesced and flushed later', () => {
  const storage = withMemoryStorage();
  floatConceptTrayPanel(IDS[0], { x: 1, y: 2 });
  const afterFloat = storage.calls.set.length;
  assert.equal(setConceptTrayFloatingPanelPosition(IDS[0], { x: 5, y: 6 }), true);
  assert.equal(setConceptTrayFloatingPanelPosition(IDS[0], { x: 7, y: 8 }), true);
  assert.equal(storage.calls.set.length, afterFloat, 'pointer moves do not write each time');
  assert.equal(JSON.parse(storage.data.get(KEY)).positions[IDS[0]].x, 1);
  flushConceptTrayLayoutPersistence();
  assert.equal(storage.calls.set.length, afterFloat + 1);
  assert.equal(storage.data.get(KEY), serializeConceptTrayStorage(conceptTrayLayoutSnapshot()));
  assert.deepEqual(floatingConceptTrayPanelPosition(IDS[0]), { x: 7, y: 8 });

  const trayId = createConceptTray('Detail');
  const afterCreate = storage.calls.set.length;
  assert.equal(setConceptTrayPosition(trayId, { x: 11, y: 12 }), true);
  assert.equal(setConceptTrayPosition(trayId, { x: 13, y: 14 }), true);
  assert.equal(storage.calls.set.length, afterCreate);
  flushConceptTrayLayoutPersistence();
  assert.equal(storage.calls.set.length, afterCreate + 1);
  assert.deepEqual(listConceptTrays()[0].position, { x: 13, y: 14 });

  assert.equal(setConceptTrayFloatingPanelPosition(IDS[0], { x: 9, y: 9 }), true);
  assert.equal(storage.calls.set.length, afterCreate + 1);
  hideConceptTrayPanel(IDS[0]);
  assert.equal(storage.calls.set.length, afterCreate + 2);
  assert.equal(storage.data.get(KEY), serializeConceptTrayStorage(conceptTrayLayoutSnapshot()));
  flushConceptTrayLayoutPersistence();
  assert.equal(storage.calls.set.length, afterCreate + 2, 'the waiting save was folded into the immediate write');
});

test('a paused position drag saves on its own after the delay', async () => {
  const storage = withMemoryStorage();
  floatConceptTrayPanel(IDS[0], { x: 1, y: 2 });
  const before = storage.calls.set.length;
  assert.equal(setConceptTrayFloatingPanelPosition(IDS[0], { x: 2, y: 3 }), true);
  for (let attempt = 0; attempt < 60 && storage.calls.set.length === before; attempt += 1) {
    await new Promise(resolve => setTimeout(resolve, 25));
  }
  assert.equal(storage.calls.set.length, before + 1);
  assert.equal(JSON.parse(storage.data.get(KEY)).positions[IDS[0]].y, 3);
  assert.deepEqual(conceptTrayLayoutSnapshot().positions[IDS[0]], { x: 2, y: 3 });
});

test('throwing or unavailable storage never breaks the in-memory store', () => {
  const failing = {
    getItem() { throw new Error('blocked'); },
    setItem() { throw new Error('quota'); },
    removeItem() { throw new Error('blocked'); },
  };
  setConceptTrayStorageForTests(failing);
  assert.doesNotThrow(() => reloadConceptTrayLayoutFromStorage());
  assert.deepEqual([...conceptTrayLayoutSnapshot().hidden], []);

  assert.doesNotThrow(() => hideConceptTrayPanel(IDS[0]));
  assert.equal(isConceptTrayPanelVisible(IDS[0]), false);
  assert.doesNotThrow(() => floatConceptTrayPanel(IDS[1], { x: 1, y: 2 }));
  assert.doesNotThrow(() => setConceptTrayFloatingPanelPosition(IDS[1], { x: 2, y: 3 }));
  assert.doesNotThrow(() => flushConceptTrayLayoutPersistence());
  assert.deepEqual(floatingConceptTrayPanelPosition(IDS[1]), { x: 2, y: 3 });
  assert.doesNotThrow(() => resetConceptTrayPanels());
  assert.equal(isConceptTrayPanelVisible(IDS[0]), true);

  setConceptTrayStorageForTests(null);
  assert.doesNotThrow(() => reloadConceptTrayLayoutFromStorage());
  assert.doesNotThrow(() => reorderConceptTrayPanel(IDS[1], IDS[0]));
  assert.equal(conceptTrayPanelIds()[0], IDS[1]);
});
