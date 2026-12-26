// CommandManager custom tabs: pure model, versioned store and the band/dialog
// wiring. The pure helpers and the store run directly; the TSX wiring and the
// CSS are source-level contracts because the Node test runner has no JSX
// loader. No command, IPC or document path is added: custom tabs are chrome
// chrome-local data under the one `yacr.mechanical.customTabs` key.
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

test('parseCustomTabsStorage rejects bad JSON, versions, shapes and limits', () => {
  const good = JSON.stringify({ version: 1, tabs: [{ id: 'custom-1', name: 'Tools', commands: ['LINE'] }] });
  const parsed = parseCustomTabsStorage(good);
  assert.ok(parsed);
  assert.deepEqual(parsed.tabs, [{ id: 'custom-1', name: 'Tools', commands: ['LINE'] }]);
  assert.equal(Object.isFrozen(parsed), true);

  const tooManyCommands = {
    version: 1,
    tabs: [{
      id: 'custom-1',
      name: 'Tools',
      commands: Array.from({ length: CUSTOM_TAB_COMMANDS_MAX + 1 }, (_, index) => `TOKEN${index}`),
    }],
  };
  const tooManyTabs = {
    version: 1,
    tabs: Array.from({ length: CUSTOM_TABS_MAX_COUNT + 1 }, (_, index) => ({
      id: `custom-${index + 1}`,
      name: `Tab ${index + 1}`,
      commands: [],
    })),
  };
  const bad = [
    null,
    '',
    'not json',
    '[]',
    '{}',
    JSON.stringify({ version: 2, tabs: [] }),
    JSON.stringify({ tabs: [] }),
    JSON.stringify({ version: 1, tabs: 'nope' }),
    JSON.stringify({ version: 1, tabs: [{ id: 'custom-1', name: 'Tools', commands: 'LINE' }] }),
    JSON.stringify({ version: 1, tabs: [{ id: 'custom-1', name: 'Tools', commands: [1] }] }),
    JSON.stringify({ version: 1, tabs: [{ id: 'custom-x', name: 'Tools', commands: [] }] }),
    JSON.stringify({ version: 1, tabs: [{ id: 'custom-1', name: ' Tools', commands: [] }] }),
    JSON.stringify({
      version: 1,
      tabs: [
        { id: 'custom-1', name: 'Tools', commands: [] },
        { id: 'custom-1', name: 'Again', commands: [] },
      ],
    }),
    JSON.stringify(tooManyTabs),
    JSON.stringify(tooManyCommands),
    'x'.repeat(200000),
  ];
  for (const raw of bad) {
    assert.equal(parseCustomTabsStorage(raw), null, `rejected ${String(raw).slice(0, 48)}`);
  }

  const extra = parseCustomTabsStorage(JSON.stringify({
    version: 1,
    extra: true,
    tabs: [{ id: 'custom-1', name: 'Tools', commands: ['LINE', 'LINE'], ignored: 1 }],
  }));
  assert.ok(extra, 'extra unknown fields are ignored');
  assert.deepEqual(extra.tabs[0].commands, ['LINE'], 'duplicate commands collapse while hydrating');
});

test('hydrateCustomTabs reads a stored payload, never writes, and publishes changes', () => {
  const stored = fakeStorage({
    [CUSTOM_TABS_STORAGE_KEY]: JSON.stringify({
      version: 1,
      tabs: [{ id: 'custom-1', name: 'Stored', commands: ['LINE'] }],
    }),
  });
  const before = customTabsSnapshot();
  let calls = 0;
  const unsubscribe = subscribeCustomTabs(() => { calls += 1; });
  setCustomTabsStorageForTests(stored);
  assert.equal(calls, 1, 'a differing payload publishes once');
  assert.notEqual(customTabsSnapshot(), before);
  assert.equal(customTabsSnapshot().tabs[0].name, 'Stored');
  assert.deepEqual(stored.calls.map(([kind]) => kind), ['get'], 'hydration only reads');
  reloadCustomTabsForTests();
  assert.equal(customTabsSnapshot().tabs[0].name, 'Stored', 'reload re-reads the stored payload');
  unsubscribe();
});

test('bad stored payloads hydrate to the empty default without throwing', () => {
  for (const raw of ['{bad', '{"version":2,"tabs":[]}', '{"version":1,"tabs":[{"id":"nope"}]}']) {
    setCustomTabsStorageForTests(fakeStorage({ [CUSTOM_TABS_STORAGE_KEY]: raw }));
    assert.deepEqual(customTabsSnapshot().tabs, []);
    assert.equal(Object.isFrozen(customTabsSnapshot()), true);
  }
});

test('blocked or throwing storage leaves the session behaviour intact', () => {
  const throwing = {
    getItem() { throw new Error('blocked'); },
    setItem() { throw new Error('full'); },
    removeItem() { throw new Error('blocked'); },
  };
  setCustomTabsStorageForTests(throwing);
  assert.deepEqual(customTabsSnapshot().tabs, []);
  const created = createCustomTab(emptyCustomTabs(), 'Session');
  assert.ok(created);
  assert.doesNotThrow(() => setCustomTabs(created));
  assert.equal(customTabsSnapshot().tabs[0].name, 'Session');
  assert.doesNotThrow(() => resetCustomTabs());
  assert.deepEqual(customTabsSnapshot().tabs, []);
  assert.doesNotThrow(() => hydrateCustomTabs());
});

test('resetCustomTabs clears the snapshot and removes the one stored key', () => {
  const created = createCustomTab(emptyCustomTabs(), 'Tools');
  assert.ok(created);
  setCustomTabs(created);
  assert.equal(storage.values.has(CUSTOM_TABS_STORAGE_KEY), true);
  storage.calls.length = 0;
  let calls = 0;
  const unsubscribe = subscribeCustomTabs(() => { calls += 1; });
  resetCustomTabs();
  assert.equal(calls, 1, 'a real reset notifies once');
  assert.deepEqual(customTabsSnapshot().tabs, []);
  assert.equal(Object.isFrozen(customTabsSnapshot()), true);
  assert.deepEqual(storage.calls, [['remove', CUSTOM_TABS_STORAGE_KEY]]);
  assert.equal(storage.values.has(CUSTOM_TABS_STORAGE_KEY), false);
  resetCustomTabs();
  assert.equal(calls, 1, 'resetting an empty session notifies nobody');
  unsubscribe();
});

test('the store keeps one key, no IPC/command/DOM and no React', async () => {
  const source = await readModule(STORE);
  for (const token of [
    'invoke(',
    'queueCadCommand',
    'cad_',
    'cad_command',
    'fetch(',
    '@tauri-apps',
    'document.',
    'window.',
    "from 'react'",
    'sessionStorage',
    'indexedDB',
  ]) {
    assert.equal(source.includes(token), false, `store must not use ${token}`);
  }
  assert.ok(source.includes("export const CUSTOM_TABS_STORAGE_KEY = 'yacr.mechanical.customTabs';"));
  assert.ok(source.includes('localStorage'), 'the store is the one localStorage reader');
  for (const name of [
    'customTabsSnapshot',
    'subscribeCustomTabs',
    'setCustomTabs',
    'resetCustomTabs',
    'hydrateCustomTabs',
  ]) {
    assert.ok(source.includes(`export function ${name}`), `the store exports ${name}`);
  }
  assert.ok(source.includes('Object.freeze'), 'published snapshots are frozen');
});

test('the pure model names no storage, React, IPC, DOM or CJK', async () => {
  const source = await readModule(MODEL);
  for (const token of [
    'localStorage',
    'sessionStorage',
    'indexedDB',
    'invoke(',
    'queueCadCommand',
    'cad_command',
    'fetch(',
    '@tauri-apps',
    "from 'react'",
    'document.',
    'window.',
    'MECHANICAL_RIBBON_TABS',
  ]) {
    assert.equal(source.includes(token), false, `model must not use ${token}`);
  }
  assert.equal(/[\u3400-\u9fff\uf900-\ufaff]/.test(source), false, 'no hardcoded CJK');
});

test('the mechanical band subscribes to the store and appends custom tabs on the right only when asked', async () => {
  const source = await readModule(BAND);
  assert.ok(source.includes("from './custom-tabs-store.ts';"));
  assert.ok(source.includes("from './custom-tabs.ts';"));
  assert.ok(source.includes("from '../../commands/catalog.ts';"));
  assert.ok(source.includes('useSyncExternalStore(subscribeCustomTabs, customTabsSnapshot, customTabsSnapshot)'));
  assert.ok(source.includes('readonly showCustomTabs?: boolean;'));
  assert.ok(source.includes('showCustomTabs = false'));
  assert.ok(source.includes('const customTabStrip = below && showCustomTabs;'));
  assert.ok(source.includes('...withBuiltInAdditions(tabs, customTabs.additions, COMMAND_CATALOG),'),
    'built-in tabs receive their appended-command panels before custom tabs');
  assert.ok(source.includes('...customTabRibbonTabs(customTabs.tabs, COMMAND_CATALOG),'),
    'custom tabs are appended to the right of the registered tabs');
  assert.ok(
    source.indexOf('withBuiltInAdditions(tabs, customTabs.additions, COMMAND_CATALOG)') <
      source.indexOf('customTabRibbonTabs(customTabs.tabs, COMMAND_CATALOG)'),
    'built-in tabs (with additions) come first, custom tabs to the right',
  );
  assert.ok(source.includes('const realTabs = useMemo(() => orderedRibbonTabs(allTabs, tabOrder), [allTabs, tabOrder]);'));
  assert.ok(source.includes('orderedRibbonTabs(allTabs, tabOrder)'));
  assert.ok(source.includes('<CommandManagerCustomizeDialog tabs={allTabs}'));
  assert.ok(source.includes('ribbonTabVisibilityItems(realTabs, hiddenIds)'));
  assert.ok(source.includes('nextRibbonTabId(visibleTabs, currentId, direction)'));
  assert.ok(source.includes('{visibleTabs.map(entry => ('));
  assert.ok(source.includes('resetCustomTabs();'), 'the reset row also clears custom tabs');
  assert.ok(
    source.includes('ribbonResetItem(ribbonDisplay, customTabs.tabs.length > 0 || builtInAdditionsTotal(customTabs) > 0)'),
    'the reset row enables while custom tabs or built-in additions exist',
  );
  assert.equal(source.includes('MECHANICAL_RIBBON_TABS'), false, 'the band never hardcodes the static tab list');
  for (const token of ['localStorage', 'sessionStorage', 'indexedDB', 'invoke(', 'queueCadCommand', 'cad_command', 'fetch(', '@tauri-apps']) {
    assert.equal(source.includes(token), false, `band must not add ${token}`);
  }
});

test('only the ordinary mechanical CommandManager asks the band for custom tabs', async () => {
  const source = await readModule(CHROME);
  assert.ok(source.includes('showCustomTabs={mechanical && !simplified}'));
  assert.equal((source.match(/showCustomTabs=/g) ?? []).length, 1, 'one band call site');
  assert.equal((source.match(/tabsPosition=/g) ?? []).length, 1, 'one band call site');
});

test('the dialog creates, renames, deletes and fills custom tabs through the real helpers', async () => {
  const source = await readModule(DIALOG);
  assert.ok(source.includes("from './custom-tabs.ts';"));
  assert.ok(source.includes("from './custom-tabs-store.ts';"));
  assert.ok(source.includes('const customTabs = useSyncExternalStore('));
  assert.ok(source.includes("t('ribbon.customize_new_tab')"));
  assert.ok(source.includes('onClick={createCustomTabFromDialog}'));
  assert.ok(source.includes('const next = createCustomTab(customTabs, t(CUSTOM_TAB_DEFAULT_NAME_KEY));'));
  assert.ok(source.includes('disabled={customTabs.tabs.length >= CUSTOM_TABS_MAX_COUNT}'));
  assert.ok(source.includes("aria-label={t('ribbon.customize_tab_name')}"));
  assert.ok(source.includes('const errorKey = customTabNameErrorKey(draft);'));
  assert.ok(source.includes("t('ribbon.customize_rename_tab')"));
  assert.ok(source.includes('renameCustomTab(customTabs, tab.id, draft)'));
  assert.ok(source.includes("t('ribbon.customize_delete_tab')"));
  assert.ok(source.includes('deleteCustomTab(customTabs, tabId)'));
  assert.ok(source.includes('setCustomTabs(next)'));
  assert.ok(source.includes('data-custom-tab-id={tab.id}'));
  assert.ok(source.includes("t('ribbon.customize_custom_tabs_boundary')"));

  assert.ok(source.includes('draggable={canAdd}'));
  assert.ok(source.includes('onDragStart={event => startCommandDrag(event, entry, canAdd)}'));
  assert.ok(source.includes('event.dataTransfer.setData(CUSTOM_TAB_DRAG_MIME, token)'));
  assert.ok(source.includes('onDragOver={dragOverCustomTab}'));
  assert.ok(source.includes('onDrop={event => dropCommandOnCustomTab(event, tab.id)}'));
  assert.ok(source.includes('event.dataTransfer.getData(CUSTOM_TAB_DRAG_MIME)'));
  assert.ok(source.includes("t('ribbon.customize_add_to_tab')"));
  assert.ok(source.includes('onClick={() => addBrowserEntryToTargetTab(entry)}'));
  assert.ok(source.includes('addCommandToCustomTab(customTabs, tabId, token)'));
  assert.ok(source.includes("t('ribbon.customize_target_tab')"));
  assert.ok(source.includes('disabled={targetTabIds.length === 0}'));
  assert.ok(source.includes("t('ribbon.customize_no_custom_tab')"));
  assert.ok(source.includes('value={activeTargetTabId}'));
  assert.ok(source.includes('setTargetTabId(event.target.value);'));

  assert.ok(source.includes('onClick={() => { resetRibbonDisplayState(); resetCustomTabs(); }}'),
    'the tab-layout reset also clears custom tabs');
  assert.ok(
    source.includes('customTabs.tabs.length > 0 || builtInAdditionsTotal(customTabs) > 0'),
    'the dialog reset row also enables while built-in additions exist',
  );
  const resetBody = between(source, 'function resetToolbarsToDefaults(): void {', 'function onTabKeyDown');
  assert.ok(resetBody.includes('resetCustomTabs();'), 'Reset to Defaults also clears custom tabs');

  for (const token of ['invoke(', 'queueCadCommand', 'cad_command', 'fetch(', 'localStorage', 'sessionStorage', 'indexedDB', '@tauri-apps']) {
    assert.equal(source.includes(token), false, `dialog must not add ${token}`);
  }
  assert.equal([...source.matchAll(/runCommand\(/g)].length, 3, 'no new command dispatch sites');
});

test('the dialog lists and removes the active custom target commands like built-in additions', async () => {
  const source = await readModule(DIALOG);
  const component = await readModule(COMPONENT);
  assert.ok(source.includes('removeCommandFromCustomTab'));
  assert.ok(source.includes('function removeCustomCommandFromTab(tabId: string, token: string): void {'));
  assert.ok(source.includes('const index = tab.commands.indexOf(token);'));
  assert.ok(source.includes('const next = removeCommandFromCustomTab(customTabs, tabId, index);'));
  assert.ok(source.includes('if (next !== null) setCustomTabs(next);'));
  assert.ok(source.includes('if (index < 0) return;'), 'a token the tab no longer holds is refused');
  assert.ok(source.includes('activeCustomTargetTab !== null ? ('));
  assert.ok(source.includes('className="cm-customize__custom-additions"'));
  assert.ok(source.includes('activeCustomTargetTab.commands.length === 0'));
  assert.ok(source.includes('<AddedCommandsList'));
  assert.ok(source.includes('commands={activeCustomTargetTab.commands}'));
  assert.ok(source.includes('onMove={(from, to) => moveCustomTabCommand(activeCustomTargetTab.id, from, to)}'));
  assert.ok(source.includes('onRemove={token => removeCustomCommandFromTab(activeCustomTargetTab.id, token)}'));
  assert.ok(component.includes('commands.map((token, index) => {'));
  assert.ok(component.includes('const entry = customTabCatalogEntry(token, COMMAND_CATALOG);'));
  assert.ok(component.includes('data-added-command={token}'));
  assert.ok(component.includes('{entry === null ? <code>{token}</code> : addedLabel}'));
  assert.ok(component.includes("aria-label={`${t('ribbon.customize_remove_from_tab')} ${addedLabel}`}"));
  assert.ok(component.includes('onClick={() => onRemove(token)}'));
  assert.ok(source.includes("t('ribbon.customize_builtin_empty')"), 'the empty hint is reused');
  assert.ok(source.includes("t('ribbon.customize_builtin_commands')"), 'the list label is reused');
  const customSection = between(
    source,
    'className="cm-customize__custom-additions"',
    '<div className="cm-customize__search">',
  );
  assert.ok(customSection.includes('role="status"'), 'the empty hint is announced');
  assert.ok(customSection.includes('<AddedCommandsList'));
  assert.ok(component.includes('className="cm-customize__remove"'), 'each row carries a remove button');
  assert.equal(customSection.includes('runCommand'), false, 'removing a custom-tab command dispatches no CAD command');
  assert.equal(customSection.includes('setTargetTabId'), false, 'removing/reordering keeps the active target');
  // The built-in target branch keeps its own list and remove call.
  assert.ok(source.includes('className="cm-customize__builtin-additions"'));
  assert.ok(source.includes('activeBuiltInTargetTab !== null ? ('));
  assert.ok(source.includes('removeBuiltInCommandFromTab(activeBuiltInTargetTab.id, token)'));
  // Removing a command never resets the target picker: the tab stays selected.
  const handler = between(source, 'function removeCustomCommandFromTab', 'function addBrowserEntryToTargetTab');
  assert.equal(handler.includes('setTargetTabId'), false, 'the active target stays on the custom tab');
  assert.equal(handler.includes('removeCommandFromCustomTab(customTabs, tabId, token)'), false,
    'the model removes by index, not by token');
});

test('the new customize controls stay mechanical-scoped', async () => {
  const css = await readModule(CSS);
  const clean = css.replace(/\/\*[\s\S]*?\*\//g, '');
  const selectors = [...clean.matchAll(/([^{}]+)\{/g)]
    .map(match => match[1].trim())
    .filter(selector => selector.includes('.cm-customize'));
  assert.ok(selectors.length > 0);
  for (const selector of selectors) {
    assert.ok(selector.startsWith(':root[data-domain="mechanical"]'), `selector is mechanical-scoped: ${selector}`);
  }
  for (const selector of [
    '.cm-customize__custom-row',
    '.cm-customize__name-input',
    '.cm-customize__error',
    '.cm-customize__target',
    '.cm-customize__add',
    '.cm-customize__hint',
  ]) {
    assert.ok(clean.includes(selector), `the stylesheet styles ${selector}`);
  }
});

test('both catalogs carry the custom-tab keys with one shared key set', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  assert.deepEqual(Object.keys(zh).sort(), Object.keys(en).sort(), 'both catalogs keep the same key set');
  const keys = [
    'ribbon.custom_tab_label',
    'ribbon.custom_tabs_label',
    'ribbon.customize_new_tab',
    'ribbon.customize_rename_tab',
    'ribbon.customize_delete_tab',
    'ribbon.customize_add_to_tab',
    'ribbon.customize_target_tab',
    'ribbon.customize_no_custom_tab',
    'ribbon.customize_no_custom_tabs',
    'ribbon.customize_tab_name',
    'ribbon.customize_tab_name_required',
    'ribbon.customize_tab_name_invalid',
    'ribbon.customize_tab_name_too_long',
    'ribbon.custom_tab_default_name',
    'ribbon.customize_custom_tabs_boundary',
    'ribbon.customize_add_unavailable',
    'ribbon.customize_drag_hint',
    'ribbon.customize_move_up',
    'ribbon.customize_move_down',
  ];
  for (const key of keys) {
    assert.equal(typeof zh[key], 'string', `zh-CN has ${key}`);
    assert.equal(typeof en[key], 'string', `en has ${key}`);
    assert.ok(zh[key].trim().length > 0, `zh-CN ${key} is non-empty`);
    assert.ok(en[key].trim().length > 0, `en ${key} is non-empty`);
  }
  assert.equal(zh['ribbon.customize_new_tab'], '新建页签');
  assert.equal(en['ribbon.customize_new_tab'], 'New Tab');
  assert.equal(zh['ribbon.customize_rename_tab'], '重命名页签');
  assert.equal(en['ribbon.customize_rename_tab'], 'Rename Tab');
  assert.equal(zh['ribbon.customize_delete_tab'], '删除页签');
  assert.equal(en['ribbon.customize_delete_tab'], 'Delete Tab');
  assert.equal(zh['ribbon.customize_add_to_tab'], '添加到页签');
  assert.equal(en['ribbon.customize_add_to_tab'], 'Add to Tab');
  assert.equal(zh['ribbon.customize_target_tab'], '目标页签');
  assert.equal(en['ribbon.customize_target_tab'], 'Target tab');
  assert.equal(zh['ribbon.customize_no_custom_tab'], '没有可添加命令的页签。');
  assert.equal(en['ribbon.customize_no_custom_tab'], 'No tabs are available for commands.');
  assert.equal(zh['ribbon.customize_tab_name'], '页签名称');
  assert.equal(en['ribbon.customize_tab_name'], 'Tab name');
  assert.equal(zh['ribbon.custom_tab_default_name'], '新建页签');
  assert.equal(en['ribbon.custom_tab_default_name'], 'New Tab');
  assert.equal(zh['ribbon.customize_move_up'], '上移');
  assert.equal(en['ribbon.customize_move_up'], 'Move Up');
  assert.equal(zh['ribbon.customize_move_down'], '下移');
  assert.equal(en['ribbon.customize_move_down'], 'Move Down');
  assert.ok(zh['ribbon.customize_tab_name_invalid'].length > 0);
  assert.ok(en['ribbon.customize_tab_name_invalid'].length > 0);
  assert.equal(CUSTOM_TAB_DEFAULT_NAME_KEY, 'ribbon.custom_tab_default_name');
  assert.equal(CUSTOM_TAB_DRAG_MIME.startsWith('application/'), true);
});

test('the new modules, band, dialog, stylesheet and this suite stay within the file-size gate', async () => {
  const files = [
    ['custom-tabs.ts', await readModule(MODEL)],
    ['custom-tabs-store.ts', await readModule(STORE)],
    ['DomainRibbonBand.tsx', await readModule(BAND)],
    ['CommandManagerCustomizeDialog.tsx', await readModule(DIALOG)],
    ['AddedCommandsList.tsx', await readModule(COMPONENT)],
    ['added-command-drag.ts', await readModule(ADDED_DRAG)],
    ['commandmanager-customize.css', await readModule(CSS)],
    ['this suite', await readFile(new URL(import.meta.url), 'utf8')],
  ];
  for (const [label, text] of files) {
    const lines = physicalLines(text);
    assert.ok(lines > 0 && lines <= 1000, `${label} has ${lines} lines`);
  }
});
