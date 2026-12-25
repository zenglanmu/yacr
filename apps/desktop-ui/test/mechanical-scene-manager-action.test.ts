// The mechanical heads-up Scenes entry's shell action (`sceneManager`).
//
// The Scenes row is chrome-local: `runAction` selects the left DisplayManager,
// makes the left tray visible and selects the Scenes page in three session
// stores. It sends no CAD command, no IPC and writes no storage. The stores are
// real module-level stores, so the action works before the DisplayManager has
// mounted and survives its remount.
import test, { afterEach, beforeEach } from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { readModule } from './helpers.ts';
import { SHELL_ACTIONS, PALETTE_ACTIONS } from '../src/ribbon/actions.ts';
import { COMMAND_CATALOG } from '../src/commands/catalog.ts';
import {
  mechanicalManagerSnapshot,
  setMechanicalManager,
  subscribeMechanicalManager,
} from '../src/domains/mechanical/manager-store.ts';
import {
  resetDomainStore,
  setTrayHidden,
  subscribeDomainStore,
  trayHidden,
} from '../src/domains/store.ts';
import {
  displayManagerTabSnapshot,
  resetDisplayManagerTab,
  setDisplayManagerTab,
  subscribeDisplayManagerTab,
} from '../src/domains/mechanical/display-manager-store.ts';

const ACTIONS = 'ribbon/actions.ts';
const SHELL_VALUE = 'shell/shell-value.ts';
const MANAGER_STORE = 'domains/mechanical/manager-store.ts';
const DISPLAY_STORE = 'domains/mechanical/display-manager-store.ts';
const DOMAIN_STORE = 'domains/store.ts';

function between(source, start, end) {
  const from = source.indexOf(start);
  assert.ok(from >= 0, `missing ${start}`);
  const to = source.indexOf(end, from);
  assert.ok(to > from, `missing ${end} after ${start}`);
  return source.slice(from, to);
}

function physicalLines(text) {
  return text.endsWith('\n') ? text.slice(0, -1).split('\n').length : text.split('\n').length;
}

function resetSceneStores() {
  resetDomainStore();
  resetDisplayManagerTab();
  setMechanicalManager('mechanical.tree');
}

beforeEach(() => resetSceneStores());
afterEach(() => resetSceneStores());

test('SHELL_ACTIONS gains the sceneManager token and no CAD command is added', async () => {
  assert.equal(SHELL_ACTIONS.sceneManager, 'sceneManager');
  const actions = await readModule(ACTIONS);
  assert.ok(actions.includes("sceneManager: 'sceneManager'"));
  assert.equal(PALETTE_ACTIONS.includes(SHELL_ACTIONS.sceneManager), false, 'not a palette toggle');
  assert.equal(
    COMMAND_CATALOG.some(command => command.id === 'sceneManager' || command.id === 'SCENEMANAGER'),
    false,
    'the action is chrome-local, not a router command',
  );
  assert.equal(
    Object.values(SHELL_ACTIONS).filter(value => value === 'sceneManager').length,
    1,
    'the token has one declaration',
  );
});

test('the three state changes are real, idempotent store effects', () => {
  // Start from a different manager and a hidden tray, like a session that was
  // showing the FeatureManager. The stores are module-level, so this works
  // before any DisplayManager component has mounted.
  setMechanicalManager('mechanical.tree');
  setTrayHidden(true);
  setDisplayManagerTab('appearance');
  assert.equal(trayHidden(), true);

  // The action's three calls, in their documented order.
  setMechanicalManager('mechanical.display');
  setTrayHidden(false);
  setDisplayManagerTab('scenes');
  assert.equal(mechanicalManagerSnapshot().active, 'mechanical.display');
  assert.equal(trayHidden(), false);
  assert.equal(displayManagerTabSnapshot().tab, 'scenes');

  let managerCalls = 0;
  let trayCalls = 0;
  let tabCalls = 0;
  const unsubscribeManager = subscribeMechanicalManager(() => { managerCalls += 1; });
  const unsubscribeTray = subscribeDomainStore(() => { trayCalls += 1; });
  const unsubscribeTab = subscribeDisplayManagerTab(() => { tabCalls += 1; });
  // Repeating the action changes nothing and wakes no subscriber.
  setMechanicalManager('mechanical.display');
  setTrayHidden(false);
  setDisplayManagerTab('scenes');
  assert.deepEqual([managerCalls, trayCalls, tabCalls], [0, 0, 0], 'the action is idempotent');
  unsubscribeManager();
  unsubscribeTray();
  unsubscribeTab();
});

test('runAction routes sceneManager to the manager, tray and DisplayManager tab', async () => {
  const shell = await readModule(SHELL_VALUE);
  assert.match(
    shell,
    /import\s*\{\s*setMechanicalManager\s*\}\s*from '\.\.\/domains\/mechanical\/manager-store\.ts';/,
  );
  assert.match(
    shell,
    /import\s*\{\s*setTrayHidden\s*\}\s*from '\.\.\/domains\/store\.ts';/,
  );
  assert.match(
    shell,
    /import\s*\{\s*setDisplayManagerTab\s*\}\s*from '\.\.\/domains\/mechanical\/display-manager-store\.ts';/,
  );

  const run = between(shell, 'runAction: action => {', '// Suspend the CAD pointer lane');
  const start = run.indexOf("else if (action === 'sceneManager') {");
  assert.ok(start >= 0, 'runAction has the sceneManager branch');
  const end = run.indexOf('}', start);
  assert.ok(end > start);
  const branch = run.slice(start, end);

  const managerAt = branch.indexOf("setMechanicalManager('mechanical.display');");
  const trayAt = branch.indexOf('setTrayHidden(false);');
  const tabAt = branch.indexOf("setDisplayManagerTab('scenes');");
  assert.ok(managerAt >= 0, 'selects the DisplayManager panel');
  assert.ok(trayAt >= 0, 'shows the left tray');
  assert.ok(tabAt >= 0, 'selects the Scenes page');
  assert.ok(managerAt < trayAt, 'manager selection comes before the tray reveal');
  assert.ok(trayAt < tabAt, 'tray reveal comes before the page selection');

  for (const banned of [
    'submitCommand',
    'runCommand',
    'queueCadCommand',
    'invoke(',
    'cad_command',
    'localStorage',
    'sessionStorage',
    'indexedDB',
    'fetch(',
  ]) {
    assert.equal(branch.includes(banned), false, `the sceneManager branch must not add ${banned}`);
  }
  assert.equal(run.includes("else if (action === 'sceneManager')"), true);
});

test('the scene action stores add no command, IPC or new storage surface', async () => {
  for (const path of [MANAGER_STORE, DISPLAY_STORE, DOMAIN_STORE]) {
    const source = await readModule(path);
    const banned = [
      'invoke(',
      '@tauri-apps',
      'sessionStorage',
      'indexedDB',
      'fetch(',
      "'cad_command'",
      '"cad_command"',
      "from 'react'",
    ];
    // The manager store owns the documented active-manager entry and the
    // DisplayManager store owns its documented display-page entry; the other
    // store and every non-localStorage surface stay untouched.
    if (path !== MANAGER_STORE && path !== DISPLAY_STORE) banned.push('localStorage');
    for (const token of banned) {
      assert.equal(source.includes(token), false, `${path} must not add ${token}`);
    }
    assert.equal(/[\u3400-\u9fff\uf900-\ufaff]/.test(source), false, `${path}: no hardcoded CJK`);
  }
  const displayStore = await readModule(DISPLAY_STORE);
  const displayKeys = [...displayStore.matchAll(/'(yacr\.[^']+)'/g)].map(match => match[1]);
  assert.deepEqual(
    displayKeys,
    ['yacr.mechanical.displayPage'],
    'the DisplayManager store owns only its own display-page entry',
  );
  assert.equal(
    displayStore.includes('managerActive'),
    false,
    'the DisplayManager page store never touches the active-manager entry',
  );
});

test('the changed modules and this suite stay within the file-size gate', async () => {
  const files = [
    ['ribbon/actions.ts', await readModule(ACTIONS)],
    ['shell/shell-value.ts', await readModule(SHELL_VALUE)],
    ['mechanical/manager-store.ts', await readModule(MANAGER_STORE)],
    ['mechanical/display-manager-store.ts', await readModule(DISPLAY_STORE)],
    ['domains/store.ts', await readModule(DOMAIN_STORE)],
    ['this suite', await readFile(new URL(import.meta.url), 'utf8')],
  ];
  for (const [label, text] of files) {
    const lines = physicalLines(text);
    assert.ok(lines > 0 && lines <= 1000, `${label} has ${lines} lines`);
  }
});
