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
import { IDS, KEY, cleanup, createStorage, defaultLayout, sampleLayout, withMemoryStorage } from "./serialize-parse.ts";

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
