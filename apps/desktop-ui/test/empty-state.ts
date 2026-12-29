// Split out of `custom-tabs.test.ts` (piece 2) to keep both files within the 500-line gate.
import test, { afterEach, beforeEach } from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { readCatalog, readModule } from './helpers.ts';
import {
  CUSTOM_TAB_COMMANDS_MAX,
  CUSTOM_TAB_DRAG_MIME,
  CUSTOM_TAB_DEFAULT_NAME_KEY,
  CUSTOM_TAB_ITEM_ID_PREFIX,
  CUSTOM_TAB_LABEL_KEY,
  CUSTOM_TAB_NAME_INVALID_KEY,
  CUSTOM_TAB_NAME_MAX_LENGTH,
  CUSTOM_TAB_NAME_REQUIRED_KEY,
  CUSTOM_TAB_NAME_TOO_LONG_KEY,
  CUSTOM_TABS_MAX_COUNT,
  addCommandToBuiltInTab,
  addCommandToCustomTab,
  canMoveCustomTabCommand,
  createCustomTab,
  customTabCatalogEntry,
  customTabCommandItems,
  customTabNameErrorKey,
  customTabRibbonTab,
  customTabRibbonTabs,
  deleteCustomTab,
  emptyCustomTabs,
  isCustomTabCommandToken,
  isCustomTabId,
  moveCommandInCustomTab,
  removeCommandFromCustomTab,
  renameCustomTab,
} from '../src/domains/ui/custom-tabs.ts';
import {
  CUSTOM_TABS_STORAGE_KEY,
  CUSTOM_TABS_STORAGE_VERSION,
  customTabsSnapshot,
  hydrateCustomTabs,
  parseCustomTabsStorage,
  reloadCustomTabsForTests,
  resetCustomTabs,
  setCustomTabs,
  setCustomTabsStorageForTests,
  subscribeCustomTabs,
} from '../src/domains/ui/custom-tabs-store.ts';
import { ribbonTabVisibilityItems } from '../src/domains/ui/ribbon-tab-visibility.ts';
import { ribbonDisplaySnapshot } from '../src/domains/ui/ribbon-display-store.ts';
import { ribbonResetItem } from '../src/domains/ui/ribbon-tab-reset.ts';


const MODEL = 'domains/ui/custom-tabs.ts';
const STORE = 'domains/ui/custom-tabs-store.ts';
const BAND = 'domains/ui/DomainRibbonBand.tsx';
const DIALOG = 'domains/ui/CommandManagerCustomizeDialog.tsx';
const COMPONENT = 'domains/ui/AddedCommandsList.tsx';
const ADDED_DRAG = 'domains/ui/added-command-drag.ts';
const CHROME = 'domains/chrome.tsx';
const CSS = 'domains/ui/commandmanager-customize.css';

const CATALOG = Object.freeze([
  Object.freeze({ id: 'LINE', labelKey: 'test.line', icon: 'line', group: 'draw' }),
  Object.freeze({ id: 'CIRCLE', labelKey: 'test.circle', icon: 'circle', group: 'draw' }),
  Object.freeze({ id: 'MATE COINCIDENT', labelKey: 'test.mate', icon: 'align', group: 'modify' }),
]);

function fakeStorage(initial = {}) {
  const values = new Map(Object.entries(initial));
  const calls = [];
  return {
    values,
    calls,
    getItem(key) {
      calls.push(['get', key]);
      return values.has(key) ? values.get(key) : null;
    },
    setItem(key, value) {
      calls.push(['set', key]);
      values.set(key, value);
    },
    removeItem(key) {
      calls.push(['remove', key]);
      values.delete(key);
    },
  };
}

function physicalLines(text) {
  return text.endsWith('\n') ? text.slice(0, -1).split('\n').length : text.split('\n').length;
}

function between(source, start, end) {
  const from = source.indexOf(start);
  assert.ok(from >= 0, `missing ${start}`);
  const to = source.indexOf(end, from);
  assert.ok(to > from, `missing ${end} after ${start}`);
  return source.slice(from, to);
}

let storage = null;

beforeEach(() => {
  storage = fakeStorage();
  setCustomTabsStorageForTests(storage);
});

afterEach(() => {
  setCustomTabsStorageForTests(null);
});

test('the empty state is frozen and the name validator maps every refusal branch', () => {
  const empty = emptyCustomTabs();
  assert.deepEqual(empty.tabs, []);
  assert.equal(Object.isFrozen(empty), true);
  assert.equal(Object.isFrozen(empty.tabs), true);
  assert.equal(emptyCustomTabs(), empty, 'the empty state is a stable reference');
  assert.equal(customTabNameErrorKey('Sketch'), null);
  assert.equal(customTabNameErrorKey('A'.repeat(CUSTOM_TAB_NAME_MAX_LENGTH)), null);
  assert.equal(customTabNameErrorKey(''), CUSTOM_TAB_NAME_REQUIRED_KEY);
  assert.equal(customTabNameErrorKey('   '), CUSTOM_TAB_NAME_REQUIRED_KEY);
  assert.equal(customTabNameErrorKey(' Sketch'), CUSTOM_TAB_NAME_INVALID_KEY);
  assert.equal(customTabNameErrorKey('Sketch '), CUSTOM_TAB_NAME_INVALID_KEY);
  assert.equal(customTabNameErrorKey('Bad\tName'), CUSTOM_TAB_NAME_INVALID_KEY);
  assert.equal(customTabNameErrorKey('Bad\u0000'), CUSTOM_TAB_NAME_INVALID_KEY);
  assert.equal(customTabNameErrorKey('A'.repeat(CUSTOM_TAB_NAME_MAX_LENGTH + 1)), CUSTOM_TAB_NAME_TOO_LONG_KEY);
  assert.equal(isCustomTabId('custom-1'), true);
  assert.equal(isCustomTabId('custom-x'), false);
  assert.equal(isCustomTabId('mechanical.sketch'), false);
  assert.equal(isCustomTabCommandToken('LINE'), true);
  assert.equal(isCustomTabCommandToken('MATE COINCIDENT'), true);
  assert.equal(isCustomTabCommandToken(''), false);
  assert.equal(isCustomTabCommandToken(' LINE'), false);
  assert.equal(isCustomTabCommandToken('LINE\n'), false);
});

test('createCustomTab appends monotonic ids, enforces the cap and stays immutable', () => {
  const first = createCustomTab(emptyCustomTabs(), 'Sketch Tools');
  assert.ok(first);
  assert.equal(first.tabs.length, 1);
  assert.equal(first.tabs[0].id, 'custom-1');
  assert.equal(first.tabs[0].name, 'Sketch Tools');
  assert.deepEqual(first.tabs[0].commands, []);
  assert.equal(Object.isFrozen(first), true);
  assert.equal(Object.isFrozen(first.tabs), true);
  assert.equal(Object.isFrozen(first.tabs[0]), true);
  assert.equal(Object.isFrozen(first.tabs[0].commands), true);
  assert.deepEqual(emptyCustomTabs().tabs, [], 'the input state is untouched');

  const withGap = createCustomTab({
    tabs: [
      { id: 'custom-7', name: 'Seven', commands: [] },
      { id: 'custom-2', name: 'Two', commands: [] },
    ],
  }, 'Next');
  assert.ok(withGap);
  assert.equal(withGap.tabs[2].id, 'custom-8', 'the id is the smallest integer above every existing custom id');

  assert.equal(createCustomTab(emptyCustomTabs(), ''), null, 'an empty name is refused');
  assert.equal(createCustomTab(emptyCustomTabs(), ' bad'), null, 'leading whitespace is refused');
  assert.equal(createCustomTab(emptyCustomTabs(), 'A'.repeat(41)), null, 'an over-long name is refused');

  let state = emptyCustomTabs();
  for (let index = 0; index < CUSTOM_TABS_MAX_COUNT; index += 1) {
    const next = createCustomTab(state, `Tab ${index + 1}`);
    assert.ok(next, `tab ${index + 1} is created`);
    state = next;
  }
  assert.equal(state.tabs.length, CUSTOM_TABS_MAX_COUNT);
  assert.deepEqual(state.tabs.map(tab => tab.id), Array.from({ length: CUSTOM_TABS_MAX_COUNT }, (_, index) => `custom-${index + 1}`));
  assert.equal(createCustomTab(state, 'One too many'), null, 'the 8-tab cap is enforced');
});

test('rename and delete keep the input state and refuse unknown ids and invalid names', () => {
  const state = createCustomTab(emptyCustomTabs(), 'One');
  assert.ok(state);
  const renamed = renameCustomTab(state, 'custom-1', 'Renamed');
  assert.ok(renamed);
  assert.equal(renamed.tabs[0].name, 'Renamed');
  assert.equal(state.tabs[0].name, 'One', 'the previous state keeps its name');
  assert.equal(Object.isFrozen(renamed.tabs[0]), true);
  assert.equal(renameCustomTab(state, 'custom-99', 'X'), null);
  assert.equal(renameCustomTab(state, 'custom-1', ' '), null);
  assert.equal(renameCustomTab(state, 'custom-1', ' trailing'), null);

  const deleted = deleteCustomTab(state, 'custom-1');
  assert.ok(deleted);
  assert.deepEqual(deleted.tabs, []);
  assert.equal(state.tabs.length, 1, 'the previous state keeps its tab');
  assert.equal(deleteCustomTab(state, 'custom-99'), null);
});

test('add and remove commands dedupe, enforce the 32-command cap and keep unknown catalog tokens', () => {
  const created = createCustomTab(emptyCustomTabs(), 'Tools');
  assert.ok(created);
  let state = addCommandToCustomTab(created, 'custom-1', 'LINE');
  assert.ok(state);
  state = addCommandToCustomTab(state, 'custom-1', 'MATE COINCIDENT');
  assert.ok(state);
  assert.deepEqual(state.tabs[0].commands, ['LINE', 'MATE COINCIDENT']);
  assert.equal(Object.isFrozen(state.tabs[0].commands), true);
  assert.deepEqual(created.tabs[0].commands, [], 'the input state is untouched');

  assert.equal(addCommandToCustomTab(state, 'custom-1', 'LINE'), null, 'duplicates are refused');
  assert.equal(addCommandToCustomTab(state, 'custom-1', ''), null, 'an empty token is refused');
  assert.equal(addCommandToCustomTab(state, 'custom-1', ' LINE'), null, 'a leading-space token is refused');
  assert.equal(addCommandToCustomTab(state, 'custom-99', 'LINE'), null, 'an unknown tab is refused');

  const unknown = addCommandToCustomTab(state, 'custom-1', 'NOT_IN_CATALOG');
  assert.ok(unknown, 'an unknown catalog token is kept in the data and filtered at render time');
  assert.deepEqual(unknown.tabs[0].commands, ['LINE', 'MATE COINCIDENT', 'NOT_IN_CATALOG']);

  let full = created;
  for (let index = 0; index < CUSTOM_TAB_COMMANDS_MAX; index += 1) {
    const next = addCommandToCustomTab(full, 'custom-1', `TOKEN${index}`);
    assert.ok(next, `command ${index + 1} is added`);
    full = next;
  }
  assert.equal(full.tabs[0].commands.length, CUSTOM_TAB_COMMANDS_MAX);
  assert.equal(addCommandToCustomTab(full, 'custom-1', 'OVERFLOW'), null, 'the 32-command cap is enforced');

  const removed = removeCommandFromCustomTab(state, 'custom-1', 1);
  assert.ok(removed);
  assert.deepEqual(removed.tabs[0].commands, ['LINE']);
  assert.deepEqual(state.tabs[0].commands, ['LINE', 'MATE COINCIDENT'], 'the previous state keeps its commands');
  assert.equal(removeCommandFromCustomTab(state, 'custom-1', 5), null);
  assert.equal(removeCommandFromCustomTab(state, 'custom-1', -1), null);
  assert.equal(removeCommandFromCustomTab(state, 'custom-1', 0.5), null);
  assert.equal(removeCommandFromCustomTab(state, 'custom-99', 0), null);

  const emptied = removeCommandFromCustomTab(removed, 'custom-1', 0);
  assert.ok(emptied, 'the last command can be removed');
  assert.deepEqual(emptied.tabs[0].commands, []);
  assert.equal(emptied.tabs.length, 1, 'the tab survives removing its last command');
  assert.equal(emptied.tabs[0].id, 'custom-1');
  assert.equal(emptied.tabs[0].name, 'Tools');
  assert.equal(Object.isFrozen(emptied.tabs[0].commands), true);
  assert.deepEqual(removed.tabs[0].commands, ['LINE'], 'the previous state is untouched');
  assert.equal(removeCommandFromCustomTab(emptied, 'custom-1', 0), null, 'an empty tab refuses removal');
  assert.equal(removeCommandFromCustomTab(state, 'custom-1', 2), null, 'an out-of-range index for a missing token changes nothing');
  assert.deepEqual(state.tabs[0].commands, ['LINE', 'MATE COINCIDENT'], 'the input state is untouched after every refusal');
});

test('moveCommandInCustomTab reorders one tab immutably and refuses bad indices', () => {
  let state = createCustomTab(emptyCustomTabs(), 'Tools');
  assert.ok(state);
  state = addCommandToCustomTab(state, 'custom-1', 'LINE');
  state = addCommandToCustomTab(state, 'custom-1', 'CIRCLE');
  state = addCommandToCustomTab(state, 'custom-1', 'MATE COINCIDENT');
  assert.ok(state);
  const second = createCustomTab(state, 'Other');
  assert.ok(second);
  let withOther = addCommandToCustomTab(second, 'custom-2', 'LINE');
  withOther = addCommandToBuiltInTab(withOther, 'mechanical.sketch', 'CIRCLE');
  assert.ok(withOther);
  const base = withOther;
  const beforeSecond = base.tabs[1];
  const beforeAdditions = base.additions;
  assert.deepEqual(base.tabs[0].commands, ['LINE', 'CIRCLE', 'MATE COINCIDENT']);

  const up = moveCommandInCustomTab(base, 'custom-1', 1, 0);
  assert.ok(up);
  assert.deepEqual(up.tabs[0].commands, ['CIRCLE', 'LINE', 'MATE COINCIDENT'], 'moving up swaps into index 0');
  assert.deepEqual(base.tabs[0].commands, ['LINE', 'CIRCLE', 'MATE COINCIDENT'], 'the input state is untouched');
  assert.equal(Object.isFrozen(up), true);
  assert.equal(Object.isFrozen(up.tabs[0].commands), true);
  assert.deepEqual(up.tabs[1], beforeSecond, 'other custom tabs are untouched');
  assert.deepEqual(up.additions, beforeAdditions, 'built-in additions are untouched');
  assert.equal(up.tabs.length, base.tabs.length);
  assert.deepEqual(customTabCommandItems(up.tabs[0], CATALOG).map(item => item.command), [
    'CIRCLE',
    'LINE',
    'MATE COINCIDENT',
  ], 'the band renders the new command order');

  const down = moveCommandInCustomTab(base, 'custom-1', 0, 1);
  assert.ok(down);
  assert.deepEqual(down.tabs[0].commands, ['CIRCLE', 'LINE', 'MATE COINCIDENT'], 'moving down swaps into index 1');

  const lastUp = moveCommandInCustomTab(base, 'custom-1', 2, 0);
  assert.ok(lastUp);
  assert.deepEqual(lastUp.tabs[0].commands, ['MATE COINCIDENT', 'LINE', 'CIRCLE'], 'the last command can go to the first slot');
  const firstDown = moveCommandInCustomTab(base, 'custom-1', 0, 2);
  assert.ok(firstDown);
  assert.deepEqual(firstDown.tabs[0].commands, ['CIRCLE', 'MATE COINCIDENT', 'LINE'], 'the first command can go to the last slot');

  assert.equal(moveCommandInCustomTab(base, 'custom-1', 1, 1), null, 'from === to is refused');
  assert.equal(moveCommandInCustomTab(base, 'custom-1', 3, 0), null, 'an out-of-range source is refused');
  assert.equal(moveCommandInCustomTab(base, 'custom-1', 0, 3), null, 'an out-of-range destination is refused');
  assert.equal(moveCommandInCustomTab(base, 'custom-1', -1, 0), null, 'a negative source is refused');
  assert.equal(moveCommandInCustomTab(base, 'custom-1', 0, -1), null, 'a negative destination is refused');
  assert.equal(moveCommandInCustomTab(base, 'custom-1', 0.5, 1), null, 'a fractional source is refused');
  assert.equal(moveCommandInCustomTab(base, 'custom-1', 0, 1.5), null, 'a fractional destination is refused');
  assert.equal(moveCommandInCustomTab(base, 'custom-99', 0, 1), null, 'an unknown tab is refused');
  assert.deepEqual(base.tabs[0].commands, ['LINE', 'CIRCLE', 'MATE COINCIDENT'], 'refusals leave the input untouched');

  const withUnknown = addCommandToCustomTab(base, 'custom-1', 'NOT_IN_CATALOG');
  assert.ok(withUnknown);
  const unknownMoved = moveCommandInCustomTab(withUnknown, 'custom-1', 3, 0);
  assert.ok(unknownMoved, 'an unknown catalog token can still be reordered');
  assert.deepEqual(unknownMoved.tabs[0].commands, ['NOT_IN_CATALOG', 'LINE', 'CIRCLE', 'MATE COINCIDENT']);
  assert.equal(withUnknown.tabs[0].commands[3], 'NOT_IN_CATALOG', 'the input keeps the unknown token in place');
});

test('moveCommandInCustomTab keeps the first/last removal boundaries and refuses empty lists', () => {
  let state = createCustomTab(emptyCustomTabs(), 'Tools');
  state = addCommandToCustomTab(state, 'custom-1', 'LINE');
  state = addCommandToCustomTab(state, 'custom-1', 'CIRCLE');
  assert.ok(state);
  const moved = moveCommandInCustomTab(state, 'custom-1', 0, 1);
  assert.ok(moved);
  assert.deepEqual(moved.tabs[0].commands, ['CIRCLE', 'LINE']);
  const removeFirst = removeCommandFromCustomTab(moved, 'custom-1', 0);
  assert.ok(removeFirst);
  assert.deepEqual(removeFirst.tabs[0].commands, ['LINE'], 'the moved last command can be removed');
  const removeLast = removeCommandFromCustomTab(moved, 'custom-1', 1);
  assert.ok(removeLast);
  assert.deepEqual(removeLast.tabs[0].commands, ['CIRCLE'], 'the moved first command can be removed');
  const emptied = removeCommandFromCustomTab(removeFirst, 'custom-1', 0);
  assert.ok(emptied);
  assert.equal(moveCommandInCustomTab(emptied, 'custom-1', 0, 1), null, 'an empty command list has nothing to move');
  assert.equal(moveCommandInCustomTab(emptied, 'custom-1', 0, 0), null, 'an empty list refuses same-index moves');
});

test('canMoveCustomTabCommand disables the first Move Up and last Move Down', () => {
  let state = createCustomTab(emptyCustomTabs(), 'Tools');
  state = addCommandToCustomTab(state, 'custom-1', 'LINE');
  state = addCommandToCustomTab(state, 'custom-1', 'CIRCLE');
  state = addCommandToCustomTab(state, 'custom-1', 'MATE COINCIDENT');
  assert.ok(state);
  assert.equal(canMoveCustomTabCommand(state, 'custom-1', 0, 'up'), false, 'the first row cannot move up');
  assert.equal(canMoveCustomTabCommand(state, 'custom-1', 0, 'down'), true);
  assert.equal(canMoveCustomTabCommand(state, 'custom-1', 1, 'up'), true);
  assert.equal(canMoveCustomTabCommand(state, 'custom-1', 1, 'down'), true);
  assert.equal(canMoveCustomTabCommand(state, 'custom-1', 2, 'up'), true);
  assert.equal(canMoveCustomTabCommand(state, 'custom-1', 2, 'down'), false, 'the last row cannot move down');
  assert.equal(canMoveCustomTabCommand(state, 'custom-1', -1, 'up'), false);
  assert.equal(canMoveCustomTabCommand(state, 'custom-1', 3, 'down'), false);
  assert.equal(canMoveCustomTabCommand(state, 'custom-1', 0.5, 'up'), false);
  assert.equal(canMoveCustomTabCommand(state, 'custom-99', 0, 'up'), false);
  const single = addCommandToCustomTab(createCustomTab(emptyCustomTabs(), 'One'), 'custom-1', 'LINE');
  assert.ok(single);
  assert.equal(canMoveCustomTabCommand(single, 'custom-1', 0, 'up'), false);
  assert.equal(canMoveCustomTabCommand(single, 'custom-1', 0, 'down'), false);
  assert.equal(canMoveCustomTabCommand(emptyCustomTabs(), 'custom-1', 0, 'down'), false);
});

test('custom tabs render catalog commands as large buttons and skip unknown tokens', () => {
  const created = createCustomTab(emptyCustomTabs(), 'Pinned');
  assert.ok(created);
  let state = addCommandToCustomTab(created, 'custom-1', 'LINE');
  assert.ok(state);
  state = addCommandToCustomTab(state, 'custom-1', 'NOT_IN_CATALOG');
  assert.ok(state);
  state = addCommandToCustomTab(state, 'custom-1', 'CIRCLE');
  assert.ok(state);

  const tab = customTabRibbonTab(state.tabs[0], CATALOG);
  assert.equal(tab.id, 'custom-1');
  assert.equal(tab.label, 'Pinned');
  assert.equal(tab.labelKey, CUSTOM_TAB_LABEL_KEY);
  assert.equal(Object.isFrozen(tab), true);
  assert.equal(tab.panels.length, 1);
  assert.equal(tab.panels[0].items.length, 2, 'the unknown token is filtered out');
  assert.deepEqual(tab.panels[0].items.map(item => item.command), ['LINE', 'CIRCLE']);
  assert.equal(tab.panels[0].items.every(item => item.large === true), true, 'every pinned command is a large button with text');
  assert.equal(tab.panels[0].items.every(item => item.id.startsWith(CUSTOM_TAB_ITEM_ID_PREFIX)), true);
  assert.equal(tab.panels[0].items[0].labelKey, 'test.line');
  assert.equal(tab.panels[0].items[0].icon, 'line');
  assert.equal(customTabCommandItems(state.tabs[0], CATALOG).length, 2);

  const unknownOnly = customTabRibbonTab({ id: 'custom-2', name: 'Empty', commands: ['NOT_IN_CATALOG'] }, CATALOG);
  assert.deepEqual(unknownOnly.panels, [], 'no panel is rendered for a tab with no known command');

  const duplicates = customTabRibbonTab({ id: 'custom-3', name: 'Dup', commands: ['LINE', 'LINE', 'CIRCLE'] }, CATALOG);
  assert.deepEqual(duplicates.panels[0].items.map(item => item.command), ['LINE', 'CIRCLE'], 'repeated tokens render once');

  assert.equal(customTabCatalogEntry('LINE', CATALOG)?.icon, 'line');
  assert.equal(customTabCatalogEntry('NOT_IN_CATALOG', CATALOG), null);

  const second = createCustomTab(state, 'Second');
  assert.ok(second);
  const tabs = customTabRibbonTabs(second.tabs, CATALOG);
  assert.deepEqual(tabs.map(entry => entry.id), ['custom-1', 'custom-2']);
  assert.equal(Object.isFrozen(tabs), true);
});

test('custom tabs carry their literal name into the visibility menu rows', () => {
  const rows = ribbonTabVisibilityItems([
    { id: 'custom-1', labelKey: CUSTOM_TAB_LABEL_KEY, label: 'My Tools' },
    { id: 'mechanical.sketch', labelKey: 'mechanical.tab.sketch' },
  ], new Set());
  assert.equal(rows[0].key, CUSTOM_TAB_LABEL_KEY);
  assert.equal(rows[0].label, 'My Tools');
  assert.equal('label' in rows[1], false, 'built-in rows keep the catalog key only');
});

test('a custom tab alone enables the shared tab-layout reset row', () => {
  const display = ribbonDisplaySnapshot();
  assert.equal(ribbonResetItem(display).enabled, false, 'the default display state alone needs no reset');
  assert.equal(ribbonResetItem(display, true).enabled, true, 'a custom tab makes the reset meaningful');
});

test('the store hydrates to the empty frozen default and ignores absent storage', () => {
  const snapshot = customTabsSnapshot();
  assert.deepEqual(snapshot.tabs, []);
  assert.equal(Object.isFrozen(snapshot), true);
  assert.equal(Object.isFrozen(snapshot.tabs), true);
  assert.equal(customTabsSnapshot(), snapshot, 'an unchanged store returns the same snapshot object');
});

test('setCustomTabs publishes an immutable snapshot and writes the one versioned key', () => {
  const created = createCustomTab(emptyCustomTabs(), 'Tools');
  assert.ok(created);
  const withCommand = addCommandToCustomTab(created, 'custom-1', 'LINE');
  assert.ok(withCommand);
  storage.calls.length = 0;
  let calls = 0;
  const unsubscribe = subscribeCustomTabs(() => { calls += 1; });

  setCustomTabs(withCommand);
  assert.equal(calls, 1, 'a change publishes once');
  const published = customTabsSnapshot();
  assert.notEqual(published, withCommand, 'the store owns its copy');
  assert.equal(Object.isFrozen(published), true);
  assert.equal(Object.isFrozen(published.tabs[0].commands), true);
  assert.deepEqual(published.tabs, withCommand.tabs);
  assert.deepEqual(storage.calls, [['set', CUSTOM_TABS_STORAGE_KEY]], 'only the one key is written');
  assert.equal(storage.values.size, 1);
  const persisted = JSON.parse(storage.values.get(CUSTOM_TABS_STORAGE_KEY));
  assert.deepEqual(persisted, {
    version: CUSTOM_TABS_STORAGE_VERSION,
    tabs: [{ id: 'custom-1', name: 'Tools', commands: ['LINE'] }],
    additions: {},
  });

  storage.calls.length = 0;
  setCustomTabs(withCommand);
  assert.equal(calls, 1, 'repeating the current state publishes nothing');
  assert.deepEqual(storage.calls, [], 'repeating the current state writes nothing');

  const raw = { tabs: [{ id: 'custom-2', name: 'Raw', commands: ['CIRCLE'] }] };
  setCustomTabs(raw);
  assert.equal(calls, 2);
  raw.tabs[0].commands.push('LINE');
  raw.tabs[0].name = 'Mutated';
  assert.deepEqual(customTabsSnapshot().tabs, [{ id: 'custom-2', name: 'Raw', commands: ['CIRCLE'] }],
    'mutating the caller input does not reach the published state');
  unsubscribe();
});
export { ADDED_DRAG, BAND, CATALOG, CHROME, COMPONENT, CSS, DIALOG, MODEL, STORE, between, fakeStorage, physicalLines, storage };
