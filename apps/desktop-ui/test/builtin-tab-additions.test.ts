// Built-in CommandManager tab additions: pure model, versioned store and the
// band/dialog wiring. SolidWorks lets the Customize > Commands page add
// commands to any CommandManager tab, built-in tabs included. This build keeps
// those additions as chrome-local presentation data under the existing
// `yacr.mechanical.customTabs` key (an additive `additions` field, version 1)
// and renders them as one extra panel on the built-in tab; its static rows are
// never edited. The pure helpers and the store run directly; TSX wiring is a
// source-level contract because the Node test runner has no JSX loader.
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

test('setCustomTabs persists additions under the same versioned key and reset clears them', () => {
  let state = addCommandToBuiltInTab(emptyCustomTabs(), 'mechanical.sketch', 'LINE');
  state = addCommandToBuiltInTab(state, 'mechanical.assembly', 'CIRCLE');
  assert.ok(state);
  storage.calls.length = 0;
  let calls = 0;
  const unsubscribe = subscribeCustomTabs(() => { calls += 1; });

  setCustomTabs(state);
  assert.equal(calls, 1, 'a change publishes once');
  assert.deepEqual(storage.calls, [['set', CUSTOM_TABS_STORAGE_KEY]], 'only the one key is written');
  assert.equal(storage.values.size, 1);
  const persisted = JSON.parse(storage.values.get(CUSTOM_TABS_STORAGE_KEY));
  assert.deepEqual(persisted, {
    version: CUSTOM_TABS_STORAGE_VERSION,
    tabs: [],
    additions: { 'mechanical.sketch': ['LINE'], 'mechanical.assembly': ['CIRCLE'] },
  });
  const published = customTabsSnapshot();
  assert.notEqual(published, state, 'the store owns its copy');
  assert.equal(Object.isFrozen(published.additions), true);
  assert.equal(Object.isFrozen(published.additions['mechanical.sketch']), true);

  storage.calls.length = 0;
  setCustomTabs(state);
  assert.equal(calls, 1, 'repeating the current state publishes nothing');
  assert.deepEqual(storage.calls, [], 'repeating the current state writes nothing');

  const raw = { tabs: [], additions: { 'mechanical.sketch': ['LINE'] } };
  setCustomTabs(raw);
  raw.additions['mechanical.sketch'].push('CIRCLE');
  assert.deepEqual(customTabsSnapshot().additions, { 'mechanical.sketch': ['LINE'] },
    'mutating the caller input does not reach the published state');

  storage.calls.length = 0;
  resetCustomTabs();
  assert.equal(calls, 3, 'a real reset notifies once');
  assert.deepEqual(customTabsSnapshot().additions, {}, 'reset clears built-in additions');
  assert.deepEqual(customTabsSnapshot().tabs, []);
  assert.deepEqual(storage.calls, [['remove', CUSTOM_TABS_STORAGE_KEY]]);
  unsubscribe();
});

test('hydrate reads stored additions and reloads them like a fresh launch', () => {
  const stored = fakeStorage({
    [CUSTOM_TABS_STORAGE_KEY]: JSON.stringify({
      version: 1,
      tabs: [],
      additions: { 'mechanical.sketch': ['LINE'] },
    }),
  });
  setCustomTabsStorageForTests(stored);
  assert.deepEqual(customTabsSnapshot().additions, { 'mechanical.sketch': ['LINE'] });
  assert.deepEqual(stored.calls.map(([kind]) => kind), ['get'], 'hydration only reads');
  reloadCustomTabsForTests();
  assert.deepEqual(customTabsSnapshot().additions, { 'mechanical.sketch': ['LINE'] }, 'reload re-reads the stored payload');

  for (const raw of [
    JSON.stringify({ version: 1, tabs: [], additions: 'nope' }),
    JSON.stringify({ version: 1, tabs: [], additions: { 'custom-1': ['LINE'] } }),
    JSON.stringify({ version: 1, tabs: [], additions: { 'mechanical.sketch': [1] } }),
  ]) {
    setCustomTabsStorageForTests(fakeStorage({ [CUSTOM_TABS_STORAGE_KEY]: raw }));
    assert.deepEqual(customTabsSnapshot().additions, {}, 'bad additions hydrate to the empty default');
  }
});

test('the band applies built-in additions before custom tabs and the reset row counts them', async () => {
  const source = await readModule(BAND);
  assert.ok(source.includes("from './custom-tabs.ts';"));
  assert.ok(source.includes('import { builtInAdditionsTotal, customTabRibbonTabs, withBuiltInAdditions } from'));
  assert.ok(source.includes('builtInAdditionsTotal'));
  assert.ok(source.includes('...withBuiltInAdditions(tabs, customTabs.additions, COMMAND_CATALOG),'));
  assert.ok(source.includes('...customTabRibbonTabs(customTabs.tabs, COMMAND_CATALOG),'));
  assert.ok(
    source.indexOf('withBuiltInAdditions(tabs, customTabs.additions, COMMAND_CATALOG)') <
      source.indexOf('customTabRibbonTabs(customTabs.tabs, COMMAND_CATALOG)'),
    'built-in tabs with additions come first, custom tabs on the right',
  );
  assert.ok(source.includes('const customTabStrip = below && showCustomTabs;'));
  assert.ok(source.includes('customTabStrip'), 'additions only apply to the custom-tab strip');
  assert.ok(source.includes('? ['));
  assert.ok(source.includes('customTabs.tabs.length > 0 || builtInAdditionsTotal(customTabs) > 0'),
    'the reset row enables while only built-in additions exist');
  assert.ok(source.includes('customTabs.additions'), 'the band subscribes to additions');
  for (const token of ['localStorage', 'sessionStorage', 'indexedDB', 'invoke(', 'queueCadCommand', 'cad_command', 'fetch(', '@tauri-apps']) {
    assert.equal(source.includes(token), false, `band must not add ${token}`);
  }
  assert.equal(source.includes('MECHANICAL_RIBBON_TABS'), false, 'the band never hardcodes the static tab list');
});

test('the dialog targets built-in tabs, drops onto them and lists/reorders/removes their appended commands', async () => {
  const source = await readModule(DIALOG);
  const component = await readModule(COMPONENT);
  assert.ok(source.includes("from './custom-tabs.ts';"));
  assert.ok(source.includes("import { AddedCommandsList } from './AddedCommandsList.tsx';"),
    'the dialog renders both added-command lists through the shared component');
  for (const name of [
    'addCommandToBuiltInTab',
    'removeCommandFromBuiltInTab',
    'moveBuiltInCommandInTab',
    'builtInAdditionsFor',
    'builtInAdditionsTotal',
    'isCustomTabId',
    'BUILT_IN_TAB_COMMANDS_MAX',
  ]) {
    assert.ok(source.includes(name), `the dialog imports ${name}`);
  }
  assert.ok(source.includes('const builtInTargetTabs = useMemo('));
  assert.ok(source.includes('tabs.filter(tab => !isCustomTabId(tab.id))'));
  assert.ok(source.includes('const targetTabIds = useMemo('));
  assert.ok(source.includes(": customTabs.tabs[0]?.id ?? builtInTargetTabs[0]?.id ?? '';"),
    'the target defaults to the first custom tab, else the first built-in tab');
  assert.ok(source.includes('disabled={targetTabIds.length === 0}'));
  assert.ok(source.includes('<optgroup label={t(\'ribbon.customize_builtin_tabs\')}>'));
  assert.ok(source.includes('{tabLabel(t, tab)}</option>'));
  assert.ok(source.includes('data-builtin-tab-id={tab.id}'));
  assert.ok(source.includes('onDrop={event => dropCommandOnCustomTab(event, tab.id)}'));
  assert.ok(source.includes('addCommandToBuiltInTab(customTabs, tabId, token)'));
  assert.ok(source.includes('removeCommandFromBuiltInTab(customTabs, tabId, token)'));
  assert.ok(component.includes('data-added-command={token}'));
  assert.ok(component.includes("t('ribbon.customize_remove_from_tab')"));
  assert.ok(source.includes("t('ribbon.customize_builtin_panel')"));
  assert.ok(source.includes("t('ribbon.customize_builtin_tabs')"));
  assert.ok(source.includes("t('ribbon.customize_builtin_commands')"));
  assert.ok(source.includes("t('ribbon.customize_builtin_empty')"));
  assert.ok(source.includes('activeTargetCommands.has(token)'));
  assert.ok(source.includes("'ribbon.customize_add_duplicate'"));
  assert.ok(source.includes("'ribbon.customize_add_full'"));
  assert.ok(source.includes('const canAdd = addable'));
  assert.ok(source.includes('draggable={canAdd}'));
  assert.ok(source.includes('disabled={!canAdd}'));
  assert.ok(source.includes("setAddErrorKey('ribbon.customize_add_unavailable')"));
  assert.ok(source.includes("role=\"alert\">{t(addErrorKey)}"));
  assert.ok(source.includes('customTabs.tabs.length > 0 || builtInAdditionsTotal(customTabs) > 0,'));
  assert.ok(source.includes('removeBuiltInCommandFromTab(activeBuiltInTargetTab.id, token)'));
  assert.ok(source.includes('activeCustomTargetTab !== null ? ('),
    'a custom target renders its own added-command list beside the built-in section');
  assert.ok(source.includes('removeCommandFromCustomTab(customTabs, tabId, index)'));
  assert.ok(source.includes('onRemove={token => removeCustomCommandFromTab(activeCustomTargetTab.id, token)}'));
  assert.ok(source.includes('cm-customize__custom-additions'));
  assert.ok(source.includes('moveCommandInCustomTab'));
  assert.ok(source.includes('function moveCustomTabCommand(tabId: string, from: number, to: number): void {'));
  assert.ok(source.includes('const next = moveCommandInCustomTab(customTabs, tabId, from, to);'));
  assert.ok(source.includes('function moveBuiltInTabCommand(tabId: string, from: number, to: number): void {'));
  assert.ok(source.includes('const next = moveBuiltInCommandInTab(customTabs, tabId, from, to);'));
  const customSection = between(
    source,
    'className="cm-customize__custom-additions"',
    '<div className="cm-customize__search">',
  );
  assert.ok(customSection.includes('<AddedCommandsList'));
  assert.ok(customSection.includes('commands={activeCustomTargetTab.commands}'));
  assert.ok(customSection.includes('onMove={(from, to) => moveCustomTabCommand(activeCustomTargetTab.id, from, to)}'));
  assert.ok(customSection.includes('onRemove={token => removeCustomCommandFromTab(activeCustomTargetTab.id, token)}'));
  assert.ok(customSection.includes('role="status"'), 'the empty hint is announced');
  assert.equal(customSection.includes('setTargetTabId'), false, 'reordering/removing keeps the active target');
  assert.ok(component.includes("aria-label={`${t('ribbon.customize_move_up')} ${addedLabel}`}"));
  assert.ok(component.includes("aria-label={`${t('ribbon.customize_move_down')} ${addedLabel}`}"));
  assert.ok(component.includes('disabled={index === 0}'), 'the first row cannot move up');
  assert.ok(component.includes('disabled={index === commands.length - 1}'),
    'the last row cannot move down');
  assert.ok(component.includes('onClick={() => onMove(index, index - 1)}'));
  assert.ok(component.includes('onClick={() => onMove(index, index + 1)}'));
  assert.ok(component.includes('cm-customize__move cm-customize__reorder'),
    'the custom row reuses the move button style plus the compact reorder class');
  assert.ok(component.includes('className="cm-customize__remove"'));
  assert.ok(component.includes('onClick={() => onRemove(token)}'), 'the shared row keeps its remove button');
  const reorderHandler = between(source, 'function moveCustomTabCommand', 'function addBrowserEntryToTargetTab');
  assert.ok(reorderHandler.includes('moveCommandInCustomTab(customTabs, tabId, from, to)'));
  assert.ok(reorderHandler.includes('if (next === null) return;'));
  assert.ok(reorderHandler.includes('setCustomTabs(next);'));
  assert.equal(reorderHandler.includes('setTargetTabId'), false, 'reordering keeps the active target');
  const builtinSection = between(
    source,
    'className="cm-customize__builtin-additions"',
    'className="cm-customize__custom-additions"',
  );
  assert.ok(builtinSection.includes('<AddedCommandsList'));
  assert.ok(builtinSection.includes('commands={activeTargetAdditions}'));
  assert.ok(builtinSection.includes('onMove={(from, to) => moveBuiltInTabCommand(activeBuiltInTargetTab.id, from, to)}'));
  assert.ok(builtinSection.includes('onRemove={token => removeBuiltInCommandFromTab(activeBuiltInTargetTab.id, token)}'),
    'each appended row keeps its remove button');
  assert.ok(builtinSection.includes('role="status"'), 'the empty hint is announced');
  assert.equal(builtinSection.includes('setTargetTabId'), false, 'reordering/removing keeps the active target');
  const builtinReorderHandler = between(source, 'function moveBuiltInTabCommand', 'function addBrowserEntryToTargetTab');
  assert.ok(builtinReorderHandler.includes('moveBuiltInCommandInTab(customTabs, tabId, from, to)'));
  assert.ok(builtinReorderHandler.includes('if (next === null) return;'));
  assert.ok(builtinReorderHandler.includes('setCustomTabs(next);'));
  assert.ok(builtinReorderHandler.includes('setAddErrorKey(null);'));
  assert.equal(builtinReorderHandler.includes('setTargetTabId'), false, 'reordering keeps the active target');
  for (const token of ['invoke(', 'queueCadCommand', 'cad_command', 'fetch(', 'localStorage', 'sessionStorage', 'indexedDB', '@tauri-apps']) {
    assert.equal(source.includes(token), false, `dialog must not add ${token}`);
  }
  assert.equal([...source.matchAll(/runCommand\(/g)].length, 3, 'no new command dispatch sites');
  assert.equal(source.includes("runCommand('"), false, 'no hard-coded command token');
});

test('the new model/store add no IPC, command, React or CJK', async () => {
  const model = await readModule(MODEL);
  for (const token of [
    'localStorage', 'sessionStorage', 'indexedDB', 'invoke(', 'queueCadCommand', 'cad_command',
    'fetch(', '@tauri-apps', "from 'react'", 'document.', 'window.', 'MECHANICAL_RIBBON_TABS',
  ]) {
    assert.equal(model.includes(token), false, `model must not use ${token}`);
  }
  assert.equal(/[\u3400-\u9fff\uf900-\ufaff]/.test(model), false, 'no hardcoded CJK');

  const store = await readModule(STORE);
  for (const token of [
    'invoke(', 'queueCadCommand', 'cad_', 'fetch(', '@tauri-apps', 'document.', 'window.',
    "from 'react'", 'sessionStorage', 'indexedDB',
  ]) {
    assert.equal(store.includes(token), false, `store must not use ${token}`);
  }
  assert.ok(store.includes("export const CUSTOM_TABS_STORAGE_KEY = 'yacr.mechanical.customTabs';"));
  assert.ok(store.includes("export const CUSTOM_TABS_STORAGE_VERSION = 1;"));
});

test('both catalogs carry the built-in addition keys and keep one shared key set', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  assert.deepEqual(Object.keys(zh).sort(), Object.keys(en).sort(), 'both catalogs keep the same key set');
  const keys = [
    'ribbon.customize_builtin_panel',
    'ribbon.customize_remove_from_tab',
    'ribbon.customize_add_duplicate',
    'ribbon.customize_add_full',
    'ribbon.customize_builtin_tabs',
    'ribbon.customize_builtin_commands',
    'ribbon.customize_builtin_empty',
    'ribbon.customize_move_up',
    'ribbon.customize_move_down',
  ];
  for (const key of keys) {
    assert.equal(typeof zh[key], 'string', `zh-CN has ${key}`);
    assert.equal(typeof en[key], 'string', `en has ${key}`);
    assert.ok(zh[key].trim().length > 0, `zh-CN ${key} is non-empty`);
    assert.ok(en[key].trim().length > 0, `en ${key} is non-empty`);
  }
  assert.equal(zh['ribbon.customize_builtin_panel'], '自定义命令');
  assert.equal(en['ribbon.customize_builtin_panel'], 'Custom Commands');
  assert.equal(zh['ribbon.customize_remove_from_tab'], '移除');
  assert.equal(en['ribbon.customize_remove_from_tab'], 'Remove');
  assert.equal(zh['ribbon.customize_builtin_tabs'], '内置页签');
  assert.equal(en['ribbon.customize_builtin_tabs'], 'Built-in Tabs');
  assert.equal(zh['ribbon.customize_no_custom_tab'], '没有可添加命令的页签。');
  assert.equal(en['ribbon.customize_no_custom_tab'], 'No tabs are available for commands.');
  assert.equal(zh['ribbon.customize_move_up'], '上移');
  assert.equal(en['ribbon.customize_move_up'], 'Move Up');
  assert.equal(zh['ribbon.customize_move_down'], '下移');
  assert.equal(en['ribbon.customize_move_down'], 'Move Down');
  assert.equal(BUILT_IN_ADDITIONS_PANEL_TITLE_KEY, 'ribbon.customize_builtin_panel');
});

test('the stylesheet styles the built-in target/addition rows and stays mechanical-scoped', async () => {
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
    '.cm-customize__builtin-targets',
    '.cm-customize__builtin-target',
    '.cm-customize__builtin-additions',
    '.cm-customize__custom-additions',
    '.cm-customize__added-row',
    '.cm-customize__remove',
    '.cm-customize__reorder',
  ]) {
    assert.ok(clean.includes(selector), `the stylesheet styles ${selector}`);
  }
});

test('the touched modules, band, dialog, stylesheet and this suite stay within the file-size gate', async () => {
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
