// Split out of `builtin-tab-additions.test.ts` (piece 2) to keep both files within the 500-line gate.
import test, { afterEach, beforeEach } from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { readCatalog, readModule } from './helpers.ts';
import {
  BUILT_IN_ADDITIONS_PANEL_SUFFIX,
  BUILT_IN_ADDITIONS_PANEL_TITLE_KEY,
  BUILT_IN_ADDITION_ITEM_ID_PREFIX,
  BUILT_IN_TAB_COMMANDS_MAX,
  addCommandToBuiltInTab,
  addCommandToCustomTab,
  builtInAdditionsFor,
  builtInAdditionsTotal,
  canMoveBuiltInCommand,
  createCustomTab,
  emptyCustomTabs,
  moveBuiltInCommandInTab,
  removeCommandFromBuiltInTab,
  withBuiltInAdditions,
} from '../src/domains/ui/custom-tabs.ts';
import {
  CUSTOM_TABS_STORAGE_KEY,
  CUSTOM_TABS_STORAGE_VERSION,
  customTabsSnapshot,
  parseCustomTabsStorage,
  reloadCustomTabsForTests,
  resetCustomTabs,
  setCustomTabs,
  setCustomTabsStorageForTests,
  subscribeCustomTabs,
} from '../src/domains/ui/custom-tabs-store.ts';


const MODEL = 'domains/ui/custom-tabs.ts';
const STORE = 'domains/ui/custom-tabs-store.ts';
const BAND = 'domains/ui/DomainRibbonBand.tsx';
const DIALOG = 'domains/ui/CommandManagerCustomizeDialog.tsx';
const COMPONENT = 'domains/ui/AddedCommandsList.tsx';
const ADDED_DRAG = 'domains/ui/added-command-drag.ts';
const CSS = 'domains/ui/commandmanager-customize.css';

const CATALOG = Object.freeze([
  Object.freeze({ id: 'LINE', labelKey: 'test.line', icon: 'line', group: 'draw' }),
  Object.freeze({ id: 'CIRCLE', labelKey: 'test.circle', icon: 'circle', group: 'draw' }),
  Object.freeze({ id: 'ARC', labelKey: 'test.arc', icon: 'arc', group: 'draw' }),
  Object.freeze({ id: 'MATE', labelKey: 'test.mate', icon: 'align', group: 'modify' }),
]);

function builtInTabs() {
  return [
    {
      id: 'mechanical.sketch',
      labelKey: 'test.tab.sketch',
      icon: 'sketch',
      panels: [
        {
          id: 'sketch.draw',
          titleKey: 'test.panel.draw',
          items: [
            { id: 'line', labelKey: 'test.line', icon: 'line', command: 'LINE' },
            {
              id: 'split',
              labelKey: 'test.split',
              icon: 'arc',
              action: 'splitMenu',
              variants: [
                { id: 'arc-variant', labelKey: 'test.arc', icon: 'arc', command: 'ARC' },
                { id: 'pending-variant', labelKey: 'test.pending', icon: 'arc', pendingKey: 'test.pending' },
              ],
            },
          ],
          subgroups: [
            {
              id: 'sketch.sub',
              titleKey: 'test.sub',
              items: [{ id: 'circle', labelKey: 'test.circle', icon: 'circle', command: 'CIRCLE' }],
            },
          ],
        },
      ],
    },
    {
      id: 'mechanical.assembly',
      labelKey: 'test.tab.assembly',
      contextual: false,
      panels: [
        {
          id: 'assembly.panel',
          titleKey: 'test.panel.assembly',
          items: [{ id: 'mate', labelKey: 'test.mate', icon: 'align', command: 'MATE' }],
        },
      ],
    },
  ];
}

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

test('addCommandToBuiltInTab appends, refuses duplicates/custom ids/invalid tokens and stays immutable', () => {
  const empty = emptyCustomTabs();
  assert.deepEqual(empty.additions, {});
  assert.equal(Object.isFrozen(empty.additions), true);
  assert.equal(builtInAdditionsFor(empty, 'mechanical.sketch').length, 0);
  assert.equal(builtInAdditionsTotal(empty), 0);

  const added = addCommandToBuiltInTab(empty, 'mechanical.sketch', 'LINE');
  assert.ok(added);
  assert.deepEqual(builtInAdditionsFor(added, 'mechanical.sketch'), ['LINE']);
  assert.deepEqual(builtInAdditionsFor(empty, 'mechanical.sketch'), [], 'the input state is untouched');
  assert.equal(builtInAdditionsTotal(added), 1);
  assert.equal(Object.isFrozen(added), true);
  assert.equal(Object.isFrozen(added.additions), true);
  assert.equal(Object.isFrozen(added.additions['mechanical.sketch']), true);
  assert.equal(addCommandToBuiltInTab(added, 'mechanical.sketch', 'LINE'), null, 'duplicates are refused');

  assert.equal(addCommandToBuiltInTab(empty, 'custom-1', 'LINE'), null, 'custom tab ids are refused');
  assert.equal(addCommandToBuiltInTab(empty, '', 'LINE'), null, 'an empty tab id is refused');
  assert.equal(addCommandToBuiltInTab(empty, 'mechanical.sketch', ''), null, 'an empty token is refused');
  assert.equal(addCommandToBuiltInTab(empty, 'mechanical.sketch', ' LINE'), null, 'a leading-space token is refused');

  const unknown = addCommandToBuiltInTab(empty, 'mechanical.sketch', 'NOT_IN_CATALOG');
  assert.ok(unknown, 'an unknown catalog token is kept in the data and filtered at render time');
  assert.deepEqual(builtInAdditionsFor(unknown, 'mechanical.sketch'), ['NOT_IN_CATALOG']);

  let full = empty;
  for (let index = 0; index < BUILT_IN_TAB_COMMANDS_MAX; index += 1) {
    const next = addCommandToBuiltInTab(full, 'mechanical.sketch', `TOKEN${index}`);
    assert.ok(next, `command ${index + 1} is added`);
    full = next;
  }
  assert.equal(builtInAdditionsFor(full, 'mechanical.sketch').length, BUILT_IN_TAB_COMMANDS_MAX);
  assert.equal(addCommandToBuiltInTab(full, 'mechanical.sketch', 'OVERFLOW'), null, 'the 16-command cap is enforced');
  assert.ok(
    addCommandToBuiltInTab(full, 'mechanical.assembly', 'LINE'),
    'the cap is per built-in tab',
  );

  const created = createCustomTab(empty, 'Tools');
  assert.ok(created);
  const withCustom = addCommandToBuiltInTab(created, 'mechanical.sketch', 'LINE');
  assert.ok(withCustom);
  assert.deepEqual(withCustom.tabs, created.tabs, 'custom tabs are carried over unchanged');
  assert.equal(builtInAdditionsTotal(withCustom), 1);
});

test('removeCommandFromBuiltInTab removes one token, drops an emptied key and leaves other tabs alone', () => {
  let state = addCommandToBuiltInTab(emptyCustomTabs(), 'mechanical.sketch', 'LINE');
  state = addCommandToBuiltInTab(state, 'mechanical.sketch', 'CIRCLE');
  state = addCommandToBuiltInTab(state, 'mechanical.assembly', 'MATE');
  assert.ok(state);
  assert.equal(builtInAdditionsTotal(state), 3);

  const removed = removeCommandFromBuiltInTab(state, 'mechanical.sketch', 'LINE');
  assert.ok(removed);
  assert.deepEqual(builtInAdditionsFor(removed, 'mechanical.sketch'), ['CIRCLE']);
  assert.deepEqual(builtInAdditionsFor(removed, 'mechanical.assembly'), ['MATE']);
  assert.deepEqual(builtInAdditionsFor(state, 'mechanical.sketch'), ['LINE', 'CIRCLE'], 'the input state is untouched');
  assert.equal(Object.isFrozen(removed), true);
  assert.equal(Object.isFrozen(removed.additions), true);

  const last = removeCommandFromBuiltInTab(removed, 'mechanical.sketch', 'CIRCLE');
  assert.ok(last);
  assert.equal('mechanical.sketch' in last.additions, false, 'an emptied tab key is deleted');
  assert.deepEqual(builtInAdditionsFor(last, 'mechanical.assembly'), ['MATE']);
  assert.equal(builtInAdditionsTotal(last), 1);

  assert.equal(removeCommandFromBuiltInTab(state, 'mechanical.sketch', 'MATE'), null, 'a missing token is refused');
  assert.equal(removeCommandFromBuiltInTab(state, 'mechanical.nope', 'LINE'), null, 'an unknown tab is refused');
  assert.equal(removeCommandFromBuiltInTab(emptyCustomTabs(), 'mechanical.sketch', 'LINE'), null);
});

test('moveBuiltInCommandInTab reorders one built-in tab immutably and refuses bad indices', () => {
  let state = createCustomTab(emptyCustomTabs(), 'Tools');
  state = addCommandToCustomTab(state, 'custom-1', 'LINE');
  state = addCommandToBuiltInTab(state, 'mechanical.sketch', 'LINE');
  state = addCommandToBuiltInTab(state, 'mechanical.sketch', 'CIRCLE');
  state = addCommandToBuiltInTab(state, 'mechanical.sketch', 'ARC');
  state = addCommandToBuiltInTab(state, 'mechanical.assembly', 'MATE');
  state = addCommandToBuiltInTab(state, 'mechanical.sketch', 'NOT_IN_CATALOG');
  assert.ok(state);
  const beforeTabs = state.tabs;
  const beforeAssembly = state.additions['mechanical.assembly'];
  assert.deepEqual(
    builtInAdditionsFor(state, 'mechanical.sketch'),
    ['LINE', 'CIRCLE', 'ARC', 'NOT_IN_CATALOG'],
  );

  const up = moveBuiltInCommandInTab(state, 'mechanical.sketch', 1, 0);
  assert.ok(up);
  assert.deepEqual(
    builtInAdditionsFor(up, 'mechanical.sketch'),
    ['CIRCLE', 'LINE', 'ARC', 'NOT_IN_CATALOG'],
    'moving up swaps into index 0',
  );
  assert.deepEqual(
    builtInAdditionsFor(state, 'mechanical.sketch'),
    ['LINE', 'CIRCLE', 'ARC', 'NOT_IN_CATALOG'],
    'the input state is untouched',
  );
  assert.equal(Object.isFrozen(up), true);
  assert.equal(Object.isFrozen(up.additions), true);
  assert.equal(Object.isFrozen(up.additions['mechanical.sketch']), true);
  assert.deepEqual(up.tabs, beforeTabs, 'custom tabs and their commands are untouched');
  assert.deepEqual(up.additions['mechanical.assembly'], beforeAssembly, 'other built-in tabs are untouched');
  assert.equal(builtInAdditionsTotal(up), 5, 'the total count is unchanged');

  const down = moveBuiltInCommandInTab(state, 'mechanical.sketch', 0, 1);
  assert.ok(down);
  assert.deepEqual(
    builtInAdditionsFor(down, 'mechanical.sketch'),
    ['CIRCLE', 'LINE', 'ARC', 'NOT_IN_CATALOG'],
    'moving down swaps into index 1',
  );

  const lastUp = moveBuiltInCommandInTab(state, 'mechanical.sketch', 2, 0);
  assert.ok(lastUp);
  assert.deepEqual(
    builtInAdditionsFor(lastUp, 'mechanical.sketch'),
    ['ARC', 'LINE', 'CIRCLE', 'NOT_IN_CATALOG'],
    'an appended command can jump to the first slot',
  );
  const firstDown = moveBuiltInCommandInTab(state, 'mechanical.sketch', 0, 2);
  assert.ok(firstDown);
  assert.deepEqual(
    builtInAdditionsFor(firstDown, 'mechanical.sketch'),
    ['CIRCLE', 'ARC', 'LINE', 'NOT_IN_CATALOG'],
    'the first appended command can jump to the last slot',
  );

  const unknownMoved = moveBuiltInCommandInTab(state, 'mechanical.sketch', 3, 0);
  assert.ok(unknownMoved, 'an unknown catalog token can still be reordered');
  assert.deepEqual(
    builtInAdditionsFor(unknownMoved, 'mechanical.sketch'),
    ['NOT_IN_CATALOG', 'LINE', 'CIRCLE', 'ARC'],
  );

  assert.equal(moveBuiltInCommandInTab(state, 'mechanical.sketch', 1, 1), null, 'from === to is refused');
  assert.equal(moveBuiltInCommandInTab(state, 'mechanical.sketch', 4, 0), null, 'an out-of-range source is refused');
  assert.equal(moveBuiltInCommandInTab(state, 'mechanical.sketch', 0, 4), null, 'an out-of-range destination is refused');
  assert.equal(moveBuiltInCommandInTab(state, 'mechanical.sketch', -1, 0), null, 'a negative source is refused');
  assert.equal(moveBuiltInCommandInTab(state, 'mechanical.sketch', 0, -1), null, 'a negative destination is refused');
  assert.equal(moveBuiltInCommandInTab(state, 'mechanical.sketch', 0.5, 1), null, 'a fractional source is refused');
  assert.equal(moveBuiltInCommandInTab(state, 'mechanical.sketch', 0, 1.5), null, 'a fractional destination is refused');
  assert.equal(moveBuiltInCommandInTab(state, 'mechanical.unknown', 0, 1), null, 'a tab with no additions is refused');
  assert.equal(moveBuiltInCommandInTab(state, 'custom-1', 0, 1), null, 'a custom tab id is refused');
  assert.equal(moveBuiltInCommandInTab(state, '', 0, 1), null, 'an empty tab id is refused');
  assert.equal(moveBuiltInCommandInTab(emptyCustomTabs(), 'mechanical.sketch', 0, 1), null,
    'an empty state has no additions');
  assert.deepEqual(
    builtInAdditionsFor(state, 'mechanical.sketch'),
    ['LINE', 'CIRCLE', 'ARC', 'NOT_IN_CATALOG'],
    'refusals leave the input untouched',
  );
});

test('canMoveBuiltInCommand disables the first Move Up and last Move Down', () => {
  let state = addCommandToBuiltInTab(emptyCustomTabs(), 'mechanical.sketch', 'LINE');
  state = addCommandToBuiltInTab(state, 'mechanical.sketch', 'CIRCLE');
  state = addCommandToBuiltInTab(state, 'mechanical.sketch', 'ARC');
  assert.ok(state);
  assert.equal(canMoveBuiltInCommand(state, 'mechanical.sketch', 0, 'up'), false, 'the first row cannot move up');
  assert.equal(canMoveBuiltInCommand(state, 'mechanical.sketch', 0, 'down'), true);
  assert.equal(canMoveBuiltInCommand(state, 'mechanical.sketch', 1, 'up'), true);
  assert.equal(canMoveBuiltInCommand(state, 'mechanical.sketch', 1, 'down'), true);
  assert.equal(canMoveBuiltInCommand(state, 'mechanical.sketch', 2, 'up'), true);
  assert.equal(canMoveBuiltInCommand(state, 'mechanical.sketch', 2, 'down'), false, 'the last row cannot move down');
  assert.equal(canMoveBuiltInCommand(state, 'mechanical.sketch', -1, 'up'), false);
  assert.equal(canMoveBuiltInCommand(state, 'mechanical.sketch', 3, 'down'), false);
  assert.equal(canMoveBuiltInCommand(state, 'mechanical.sketch', 0.5, 'up'), false);
  assert.equal(canMoveBuiltInCommand(state, 'mechanical.unknown', 0, 'up'), false);
  assert.equal(canMoveBuiltInCommand(state, 'custom-1', 0, 'down'), false);
  assert.equal(canMoveBuiltInCommand(emptyCustomTabs(), 'mechanical.sketch', 0, 'down'), false);
  const single = addCommandToBuiltInTab(emptyCustomTabs(), 'mechanical.sketch', 'LINE');
  assert.ok(single);
  assert.equal(canMoveBuiltInCommand(single, 'mechanical.sketch', 0, 'up'), false);
  assert.equal(canMoveBuiltInCommand(single, 'mechanical.sketch', 0, 'down'), false);
});

test('withBuiltInAdditions appends one extra panel, keeps the tab id and filters unknown/duplicate/static tokens', () => {
  const tabs = builtInTabs();
  const originalSketch = tabs[0];
  const originalAssembly = tabs[1];
  const additions = {
    'mechanical.sketch': ['MATE', 'LINE', 'ARC', 'CIRCLE', 'NOT_IN_CATALOG', 'MATE'],
    'mechanical.assembly': ['LINE', 'MATE'],
    'custom-9': ['LINE'],
    'mechanical.unknown': ['LINE'],
  };
  const requested = Object.freeze({ ...additions, 'mechanical.sketch': Object.freeze([...additions['mechanical.sketch']]) });
  const result = withBuiltInAdditions(tabs, requested, CATALOG);
  assert.equal(Object.isFrozen(result), true);
  assert.equal(result.length, 2, 'unknown and custom ids add no tabs');
  assert.equal(result[0].id, originalSketch.id, 'the built-in tab id is unchanged');
  assert.equal(result[0].labelKey, originalSketch.labelKey);
  assert.equal(result[0].icon, originalSketch.icon);
  assert.equal(result[0].panels.length, originalSketch.panels.length + 1, 'exactly one extra panel is appended');
  assert.deepEqual(result[0].panels.slice(0, -1), originalSketch.panels, 'the static panels come first and stay intact');
  assert.equal(originalSketch.panels.length, 1, 'the input tab is not mutated');
  const panel = result[0].panels[result[0].panels.length - 1];
  assert.equal(panel.id, `mechanical.sketch${BUILT_IN_ADDITIONS_PANEL_SUFFIX}`);
  assert.equal(panel.titleKey, BUILT_IN_ADDITIONS_PANEL_TITLE_KEY);
  assert.equal(Object.isFrozen(result[0]), true);
  assert.equal(Object.isFrozen(panel), true);
  assert.equal(Object.isFrozen(panel.items), true);
  assert.equal(Object.isFrozen(panel.items[0]), true);
  assert.deepEqual(
    panel.items.map(item => item.command),
    ['MATE'],
    'LINE/ARC/CIRCLE are already static rows, NOT_IN_CATALOG is filtered, MATE appears once',
  );
  assert.equal(panel.items[0].large, true, 'appended commands render as large buttons with text');
  assert.equal(panel.items[0].id, `${BUILT_IN_ADDITION_ITEM_ID_PREFIX}mechanical.sketch.MATE`);
  assert.equal(panel.items[0].labelKey, 'test.mate');
  assert.equal(panel.items[0].icon, 'align');

  const second = result[1];
  assert.equal(second.id, originalAssembly.id);
  assert.equal(second.contextual, originalAssembly.contextual);
  assert.equal(second.panels.length, 2, 'the second built-in tab gets its own appended panel');
  assert.deepEqual(
    second.panels[1].items.map(item => item.command ?? item.action),
    ['LINE'],
    'MATE is already a static row of the assembly tab and LINE is appended',
  );
  assert.equal(second.panels[0], originalAssembly.panels[0], 'untouched static panel keeps its identity');
  assert.equal(tabs.length, 2);
});

test('withBuiltInAdditions renders nothing when no appended token survives and ignores absent additions', () => {
  const tabs = builtInTabs();
  const unknownOnly = withBuiltInAdditions(tabs, { 'mechanical.sketch': ['NOT_IN_CATALOG'] }, CATALOG);
  assert.equal(unknownOnly[0], tabs[0], 'no empty panel is produced');

  const staticOnly = withBuiltInAdditions(tabs, { 'mechanical.assembly': ['MATE'] }, CATALOG);
  assert.equal(staticOnly[1], tabs[1], 'a statically present command adds no duplicate panel');

  const absent = withBuiltInAdditions(tabs, {}, CATALOG);
  assert.deepEqual(absent, tabs);
  assert.equal(absent[0], tabs[0]);
  assert.equal(absent[1], tabs[1]);

  const customTabs = [{ id: 'custom-1', labelKey: 'test.custom', panels: [] }];
  const untouched = withBuiltInAdditions(customTabs, { 'custom-1': ['LINE'] }, CATALOG);
  assert.equal(untouched[0], customTabs[0], 'custom tab ids never receive a built-in panel');
});

test('withBuiltInAdditions follows the moved additions order for the rendered panel', () => {
  const blankTab = {
    id: 'mechanical.blank',
    labelKey: 'test.tab.blank',
    panels: [],
  };
  let state = emptyCustomTabs();
  for (const token of ['LINE', 'CIRCLE', 'ARC']) {
    const next = addCommandToBuiltInTab(state, 'mechanical.blank', token);
    assert.ok(next);
    state = next;
  }
  const reordered = moveBuiltInCommandInTab(state, 'mechanical.blank', 2, 0);
  assert.ok(reordered);
  assert.deepEqual(builtInAdditionsFor(reordered, 'mechanical.blank'), ['ARC', 'LINE', 'CIRCLE']);
  const rendered = withBuiltInAdditions([blankTab], reordered.additions, CATALOG);
  assert.equal(rendered[0].panels.length, 1);
  assert.deepEqual(
    rendered[0].panels[0].items.map(item => item.command),
    ['ARC', 'LINE', 'CIRCLE'],
    'the appended panel renders in additions order',
  );
  const original = withBuiltInAdditions([blankTab], state.additions, CATALOG);
  assert.deepEqual(
    original[0].panels[0].items.map(item => item.command),
    ['LINE', 'CIRCLE', 'ARC'],
    'the previous state still renders the old order',
  );
  const down = moveBuiltInCommandInTab(reordered, 'mechanical.blank', 0, 2);
  assert.ok(down);
  const renderedDown = withBuiltInAdditions([blankTab], down.additions, CATALOG);
  assert.deepEqual(
    renderedDown[0].panels[0].items.map(item => item.command),
    ['LINE', 'CIRCLE', 'ARC'],
    'moving the first appended command to the end renders it last',
  );
});

test('the store hydrates optional additions, keeps old payloads compatible and rejects bad field types', () => {
  const legacy = parseCustomTabsStorage(JSON.stringify({ version: 1, tabs: [] }));
  assert.ok(legacy, 'a payload without additions is still valid');
  assert.deepEqual(legacy.additions, {});
  assert.equal(Object.isFrozen(legacy.additions), true);

  const stored = parseCustomTabsStorage(JSON.stringify({
    version: 1,
    tabs: [],
    additions: { 'mechanical.sketch': ['LINE', 'LINE', 'CIRCLE'] },
  }));
  assert.ok(stored);
  assert.deepEqual(stored.additions, { 'mechanical.sketch': ['LINE', 'CIRCLE'] }, 'duplicates collapse while hydrating');
  assert.equal(Object.isFrozen(stored.additions['mechanical.sketch']), true);

  const badAdditions = [
    'nope',
    [],
    { 'custom-1': ['LINE'] },
    { '': ['LINE'] },
    { 'mechanical.sketch': 'LINE' },
    { 'mechanical.sketch': [1] },
    { 'mechanical.sketch': [' LINE'] },
    { 'mechanical.sketch': Array.from({ length: BUILT_IN_TAB_COMMANDS_MAX + 1 }, (_, index) => `TOKEN${index}`) },
  ];
  for (const additions of badAdditions) {
    assert.equal(
      parseCustomTabsStorage(JSON.stringify({ version: 1, tabs: [], additions })),
      null,
      `rejected additions ${JSON.stringify(additions).slice(0, 64)}`,
    );
  }
});
export { ADDED_DRAG, BAND, CATALOG, COMPONENT, CSS, DIALOG, MODEL, STORE, between, builtInTabs, fakeStorage, physicalLines, storage };
