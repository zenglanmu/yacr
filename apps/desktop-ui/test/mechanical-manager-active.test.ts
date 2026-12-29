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
import { PANE_TABS_KEY, PRIMARY_IDS, REAL_IDS, STORE, TABS_STORE, TRAY, memoryStorage, physicalLines, stripComments } from "./defaults-design.ts";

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
