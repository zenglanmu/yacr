// CommandManager tab order (the right-click Move Tab Left/Right rows).
//
// The order is session presentation state owned by `ribbon-display-store`. The
// pure rules are imported directly; the band's menu wiring is a source-level
// contract because the Node test runner has no JSX loader. No command, IPC or
// storage is involved.
import test, { afterEach, beforeEach } from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { readCatalog, readModule } from './helpers.ts';
import { MECHANICAL_RIBBON_TABS } from '../src/domains/mechanical/ribbon.ts';
import { nextRibbonTabId } from '../src/domains/ui/ribbon-tab-cycle.ts';
import {
  ribbonDisplaySnapshot,
  resetRibbonDisplayState,
  setHiddenIds,
  setTabOrder,
  subscribeRibbonDisplay,
  toggleLargeButtons,
} from '../src/domains/ui/ribbon-display-store.ts';
import {
  RIBBON_TAB_ORDER_LEFT_ITEM_ID,
  RIBBON_TAB_ORDER_LEFT_KEY,
  RIBBON_TAB_ORDER_RIGHT_ITEM_ID,
  RIBBON_TAB_ORDER_RIGHT_KEY,
  moveRibbonTabOrder,
  orderedRibbonTabs,
  ribbonTabOrderDirection,
  ribbonTabOrderItems,
} from '../src/domains/ui/ribbon-tab-order.ts';
import { visibleRibbonTabs } from '../src/domains/ui/ribbon-tab-visibility.ts';

const BAND = 'domains/ui/DomainRibbonBand.tsx';
const ORDER = 'domains/ui/ribbon-tab-order.ts';
const STORE = 'domains/ui/ribbon-display-store.ts';
const ids = MECHANICAL_RIBBON_TABS.map(tab => tab.id);

beforeEach(() => resetRibbonDisplayState());
afterEach(() => resetRibbonDisplayState());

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

test('orderedRibbonTabs returns registration order for an empty or absent order', () => {
  assert.ok(ids.length > 2, 'the mechanical CommandManager has a multi-tab strip');
  for (const order of [[], null, undefined]) {
    assert.deepEqual(
      orderedRibbonTabs(MECHANICAL_RIBBON_TABS, order).map(tab => tab.id),
      ids,
      `order ${JSON.stringify(order)} keeps the registered order`,
    );
  }
  assert.equal(
    orderedRibbonTabs(MECHANICAL_RIBBON_TABS, []),
    MECHANICAL_RIBBON_TABS,
    'an empty order returns the input unchanged',
  );
});

test('orderedRibbonTabs follows known ids, ignores unknown/duplicate ids and appends unlisted tabs', () => {
  const input = ['mechanical.unknown', ids[2], ids[0], ids[2], 'mechanical.other'];
  const ordered = orderedRibbonTabs(MECHANICAL_RIBBON_TABS, input);
  const expected = [ids[2], ids[0], ...ids.filter(id => id !== ids[2] && id !== ids[0])];
  assert.deepEqual(ordered.map(tab => tab.id), expected, 'known order first, remaining real tabs appended in registration order');
  assert.equal(ordered.length, ids.length, 'every real tab appears exactly once');
  assert.deepEqual(input, ['mechanical.unknown', ids[2], ids[0], ids[2], 'mechanical.other'], 'the input order is not modified');
  assert.deepEqual(MECHANICAL_RIBBON_TABS.map(tab => tab.id), ids, 'the input tabs are not modified');

  assert.deepEqual(
    orderedRibbonTabs(MECHANICAL_RIBBON_TABS, [ids[ids.length - 1], ...ids.slice(0, -1)]).map(tab => tab.id),
    [ids[ids.length - 1], ...ids.slice(0, -1)],
    'a complete order is honoured exactly',
  );
  assert.deepEqual(
    orderedRibbonTabs(MECHANICAL_RIBBON_TABS, ['mechanical.unknown', 'second.unknown']).map(tab => tab.id),
    ids,
    'an order with only unknown ids falls back to registration order',
  );
});

test('moveRibbonTabOrder moves one place and returns the complete real id order', () => {
  const rightFirst = moveRibbonTabOrder(MECHANICAL_RIBBON_TABS, [], ids[0], 'right');
  assert.ok(rightFirst);
  assert.deepEqual(rightFirst, [ids[1], ids[0], ...ids.slice(2)], 'moving right swaps with the next tab');
  assert.equal(rightFirst.length, ids.length, 'the complete real order is returned');

  const leftSecond = moveRibbonTabOrder(MECHANICAL_RIBBON_TABS, [], ids[1], 'left');
  assert.ok(leftSecond);
  assert.deepEqual(leftSecond, [ids[1], ids[0], ...ids.slice(2)]);

  const rightMiddle = moveRibbonTabOrder(MECHANICAL_RIBBON_TABS, [], ids[2], 'right');
  assert.ok(rightMiddle);
  assert.deepEqual(rightMiddle, [ids[0], ids[1], ids[3], ids[2], ...ids.slice(4)]);

  // A partial saved order is resolved first; the result still lists every real
  // tab so the store never keeps a half order.
  const partial = [ids[3], ids[1]];
  const partialBefore = [...partial];
  const moved = moveRibbonTabOrder(MECHANICAL_RIBBON_TABS, partial, ids[3], 'right');
  assert.ok(moved);
  assert.deepEqual(moved, [ids[1], ids[3], ...ids.filter(id => id !== ids[3] && id !== ids[1])]);
  assert.deepEqual(partial, partialBefore, 'the saved order input is not modified');
  assert.deepEqual(MECHANICAL_RIBBON_TABS.map(tab => tab.id), ids, 'the real tabs are not modified');

  const firstMove = moveRibbonTabOrder(MECHANICAL_RIBBON_TABS, [], ids[2], 'left');
  const secondMove = moveRibbonTabOrder(MECHANICAL_RIBBON_TABS, [], ids[2], 'left');
  assert.deepEqual(firstMove, secondMove);
  assert.notEqual(firstMove, secondMove, 'each move returns a fresh array');
});

test('moveRibbonTabOrder refuses unknown ids and moves past either end', () => {
  assert.equal(moveRibbonTabOrder(MECHANICAL_RIBBON_TABS, [], ids[0], 'left'), null, 'the first tab cannot move left');
  assert.equal(moveRibbonTabOrder(MECHANICAL_RIBBON_TABS, [], ids[ids.length - 1], 'right'), null, 'the last tab cannot move right');
  assert.ok(moveRibbonTabOrder(MECHANICAL_RIBBON_TABS, [], ids[1], 'left'), 'a non-first tab can move left');
  assert.ok(moveRibbonTabOrder(MECHANICAL_RIBBON_TABS, [], ids[ids.length - 1], 'left'), 'the last tab can move left');
  assert.ok(moveRibbonTabOrder(MECHANICAL_RIBBON_TABS, [], ids[ids.length - 2], 'right'), 'a non-last tab can move right');
  assert.equal(moveRibbonTabOrder(MECHANICAL_RIBBON_TABS, [], 'mechanical.unknown', 'left'), null);
  assert.equal(moveRibbonTabOrder(MECHANICAL_RIBBON_TABS, [], 'mechanical.unknown', 'right'), null);
  assert.equal(moveRibbonTabOrder([{ id: 'only' }], [], 'only', 'left'), null, 'a one-tab strip cannot move');
  assert.equal(moveRibbonTabOrder([{ id: 'only' }], [], 'only', 'right'), null);
  assert.equal(moveRibbonTabOrder([], [], 'only', 'left'), null, 'an empty strip has nothing to move');
});

test('ribbonTabOrderItems enables only the legal moves for the right-clicked tab', () => {
  const first = ribbonTabOrderItems(MECHANICAL_RIBBON_TABS, [], ids[0]);
  assert.equal(first.length, 2, 'one row per direction');
  assert.equal(first[0].id, RIBBON_TAB_ORDER_LEFT_ITEM_ID);
  assert.equal(first[0].id, 'ribbon-tab-order-left');
  assert.equal(first[0].key, RIBBON_TAB_ORDER_LEFT_KEY);
  assert.equal(first[0].key, 'ribbon.move_tab_left');
  assert.equal(first[0].command, null, 'the move row is not a command');
  assert.equal(first[0].enabled, false, 'the first tab cannot move left');
  assert.equal(first[1].id, RIBBON_TAB_ORDER_RIGHT_ITEM_ID);
  assert.equal(first[1].id, 'ribbon-tab-order-right');
  assert.equal(first[1].key, RIBBON_TAB_ORDER_RIGHT_KEY);
  assert.equal(first[1].key, 'ribbon.move_tab_right');
  assert.equal(first[1].command, null);
  assert.equal(first[1].enabled, true, 'the first tab can move right');
  assert.equal('checked' in first[0], false, 'move rows are actions, not checkable states');

  const last = ribbonTabOrderItems(MECHANICAL_RIBBON_TABS, [], ids[ids.length - 1]);
  assert.equal(last[0].enabled, true, 'the last tab can move left');
  assert.equal(last[1].enabled, false, 'the last tab cannot move right');

  const middle = ribbonTabOrderItems(MECHANICAL_RIBBON_TABS, [], ids[2]);
  assert.ok(middle.every(row => row.enabled), 'a middle tab can move both ways');

  const unknown = ribbonTabOrderItems(MECHANICAL_RIBBON_TABS, [], 'mechanical.unknown');
  assert.ok(unknown.every(row => !row.enabled), 'an unknown tab cannot move');

  assert.equal(ribbonTabOrderDirection(RIBBON_TAB_ORDER_LEFT_ITEM_ID), 'left');
  assert.equal(ribbonTabOrderDirection(RIBBON_TAB_ORDER_RIGHT_ITEM_ID), 'right');
  assert.equal(ribbonTabOrderDirection('ribbon-large-buttons'), null);
  assert.equal(ribbonTabOrderDirection('repeat.last'), null);
});

test('the store keeps the order, copies/freezes it and preserves hidden/compact state', () => {
  const input = [ids[2], ids[0]];
  setTabOrder(input);
  const first = ribbonDisplaySnapshot();
  assert.deepEqual(first.order, [ids[2], ids[0]]);
  assert.equal(Object.isFrozen(first), true);
  assert.equal(Object.isFrozen(first.order), true, 'the published order is frozen');
  assert.notEqual(first.order, input, 'the store owns its order');
  input.push(ids[1]);
  assert.deepEqual(ribbonDisplaySnapshot().order, [ids[2], ids[0]], 'mutating the argument does not reach the store');

  setHiddenIds(new Set([ids[1]]));
  toggleLargeButtons();
  const before = ribbonDisplaySnapshot();
  assert.equal(before.hiddenIds.has(ids[1]), true);
  assert.equal(before.largeButtonsWithText, false);

  let calls = 0;
  const unsubscribe = subscribeRibbonDisplay(() => { calls += 1; });
  const next = [ids[1], ids[0], ...ids.slice(2)];
  setTabOrder(next);
  unsubscribe();
  assert.equal(calls, 1, 'setTabOrder notifies subscribers once');
  const after = ribbonDisplaySnapshot();
  assert.deepEqual(after.order, next);
  assert.equal(before.order[0], ids[2], 'the previous snapshot keeps its order');
  assert.equal(after.hiddenIds.has(ids[1]), true, 'moving a tab keeps the hidden set');
  assert.equal(after.largeButtonsWithText, false, 'moving a tab keeps the compact button mode');
  assert.notEqual(after, before, 'a change publishes a new snapshot');

  setHiddenIds(new Set());
  toggleLargeButtons();
  assert.deepEqual(ribbonDisplaySnapshot().order, next, 'visibility and display changes keep the order');
  assert.equal(ribbonDisplaySnapshot().largeButtonsWithText, true);

  resetRibbonDisplayState();
  assert.deepEqual(ribbonDisplaySnapshot().order, [], 'reset returns to the registration order');
  assert.equal(Object.isFrozen(ribbonDisplaySnapshot().order), true);
});

test('the band builds one ordered real-tab list and uses it for every tab surface', async () => {
  const source = await readModule(BAND);
  assert.ok(source.includes("from './ribbon-tab-order.ts';"), 'the band imports the order helpers');
  assert.ok(source.includes('const tabOrder = below ? ribbonDisplay.order : EMPTY_ORDER;'), 'the stored order applies to the below CommandManager only');
  assert.ok(
    source.includes('const realTabs = useMemo(() => orderedRibbonTabs(allTabs, tabOrder), [allTabs, tabOrder]);'),
    'the ordered real tabs are the one tab source',
  );
  assert.ok(source.includes('const visible = visibleRibbonTabs(realTabs, hiddenIds);'), 'visibility filters the ordered tabs');
  assert.ok(source.includes('return visible.length > 0 ? visible : realTabs;'), 'the all-hidden fallback keeps the ordered tabs');
  assert.ok(source.includes('const contextual = realTabs.find(entry => entry.contextual);'), 'the contextual tab search uses the ordered list');
  assert.ok(source.includes('{visibleTabs.map(entry => ('), 'the strip renders the ordered visible tabs');
  assert.equal(source.includes('{tabs.map(entry => ('), false, 'the strip never renders the un-ordered registration list');
  assert.ok(source.includes('ribbonTabVisibilityItems(realTabs, hiddenIds)'), 'the Tabs rows follow the ordered list');
  assert.ok(source.includes('toggleRibbonTabVisibility(realTabs, hiddenIds, id);'), 'the visibility toggle resolves the ordered list');
  assert.ok(source.includes('const nextId = nextRibbonTabId(visibleTabs, currentId, direction);'), 'Ctrl+Page cycles the ordered visible tabs');
  assert.ok(source.includes("const active = visibleTabs.find(entry => entry.id === activeId) ?? visibleTabs[0];"), 'the existing active fallback is kept');
});

test('the context menu keeps visibility, order, button-display, commandmanager and reset sections in that order', async () => {
  const source = await readModule(BAND);
  const visibilityAt = source.indexOf("id: 'ribbon-tab-visibility'");
  const orderAt = source.indexOf("id: 'ribbon-tab-order'");
  const displayAt = source.indexOf("id: 'ribbon-button-display'");
  const commandManagerAt = source.indexOf("id: 'ribbon-commandmanager'");
  const resetAt = source.indexOf("id: 'ribbon-tab-reset'");
  assert.ok(visibilityAt >= 0 && orderAt >= 0 && displayAt >= 0 && commandManagerAt >= 0 && resetAt >= 0, 'all existing sections exist');
  assert.ok(commandManagerAt > displayAt, 'the CommandManager switch follows button display');
  assert.ok(visibilityAt < orderAt && orderAt < displayAt && displayAt < commandManagerAt && commandManagerAt < resetAt, 'visibility → order → button display → commandmanager → reset');
  assert.ok(
    source.includes("{ id: 'ribbon-tab-order', items: ribbonTabOrderItems(realTabs, tabOrder, tabMenu.tabId) }"),
    'the order section is built from the right-clicked tab and the ordered list',
  );
  assert.ok(
    source.includes('ribbonResetItem(ribbonDisplay, customTabs.tabs.length > 0 || builtInAdditionsTotal(customTabs) > 0)'),
    'the reset section is built from the whole display snapshot and follows button display',
  );
  const menu = between(source, 'menu={{', 'anchor={tabMenu}');
  assert.equal((menu.match(/\{ id: '/g) ?? []).length, 6, 'exactly six sections');
  assert.equal((menu.match(/\bitems: /g) ?? []).length, 6, 'each section carries its own item list');
  assert.ok(source.includes('{below && tabMenu ? ('), 'the order rows are below-placement only');
  assert.ok(source.includes('setTabMenu({ x: event.clientX, y: event.clientY, tabId: entry.id });'), 'right-click remembers the tab id');
  assert.equal((source.match(/onContextMenu=/g) ?? []).length, 1, 'still one tab handler template');
});

test('running a move row writes the complete order, closes the menu and touches nothing else', async () => {
  const source = await readModule(BAND);
  const run = between(source, 'onRun={item => {', 'onDismiss=');
  const branch = between(run, 'const moveDirection = ribbonTabOrderDirection(item.id);', 'if (item.id === RIBBON_LARGE_BUTTONS_ITEM_ID) {');
  assert.ok(branch.includes('moveRibbonTabOrder(realTabs, tabOrder, tabMenu.tabId, moveDirection)'), 'the clicked tab moves within the ordered list');
  assert.ok(branch.includes('if (next !== null) setTabOrder(next);'), 'a legal move is written to the shared store');
  assert.ok(branch.includes('setTabMenu(null);'), 'the menu closes after the move');
  assert.ok(branch.includes('return;'), 'the move does not fall through to the visibility branch');
  assert.equal(branch.includes('setHiddenIds'), false, 'moving a tab never changes the hidden set');
  assert.equal(branch.includes('toggleLargeButtons'), false, 'moving a tab never changes the button display mode');
  assert.equal(branch.includes('setActiveId'), false, 'moving a tab keeps the active tab');
  assert.equal(branch.includes('document.'), false, 'moving a tab writes no DOM state');
  assert.equal(branch.includes('localStorage'), false, 'moving a tab writes no storage');
  assert.ok(
    run.indexOf('const moveDirection = ribbonTabOrderDirection(item.id);') < run.indexOf('const id = ribbonTabIdFromVisibilityItemId(item.id);'),
    'move rows are handled before the visibility-id parse',
  );
  assert.ok(run.includes('toggleLargeButtons();'), 'the large-button branch is still present');
  assert.ok(run.includes('if (item.id === RIBBON_SHOW_ALL_TABS_ITEM_ID) {'), 'the show-all branch is still present');
});

test('a moved order keeps the active tab, hidden tabs and Ctrl+Page cycling consistent', () => {
  const moved = moveRibbonTabOrder(MECHANICAL_RIBBON_TABS, [], ids[1], 'left');
  assert.ok(moved);
  const ordered = orderedRibbonTabs(MECHANICAL_RIBBON_TABS, moved);
  assert.deepEqual(ordered.map(tab => tab.id), [ids[1], ids[0], ...ids.slice(2)]);
  assert.ok(ordered.some(tab => tab.id === ids[1]), 'the active tab is still in the strip');

  const hidden = new Set([ids[0]]);
  const visible = visibleRibbonTabs(ordered, hidden);
  assert.deepEqual(visible.map(tab => tab.id), [ids[1], ...ids.slice(2)], 'hiding keeps the moved order');
  assert.equal(nextRibbonTabId(visible, ids[1], 'next'), ids[2], 'Ctrl+Page Down follows the moved order');
  assert.equal(nextRibbonTabId(visible, ids[1], 'prev'), ids[ids.length - 1], 'Ctrl+Page Up wraps the moved order');
  assert.equal(nextRibbonTabId(ordered, ids[0], 'next'), ids[2], 'the moved tab’s neighbour changed');

  // A remounted band reads the same session store, so the order is retained.
  setTabOrder(moved);
  const remounted = ribbonDisplaySnapshot();
  assert.deepEqual(orderedRibbonTabs(MECHANICAL_RIBBON_TABS, remounted.order).map(tab => tab.id), [ids[1], ids[0], ...ids.slice(2)]);
});

test('tab order adds no command, IPC or storage; move labels exist in both catalogs', async () => {
  const band = await readModule(BAND);
  const order = await readModule(ORDER);
  const store = await readModule(STORE);
  for (const [label, source] of [['band', band], ['order', order], ['store', store]]) {
    for (const token of ['invoke(', 'queueCadCommand', 'localStorage', 'sessionStorage', 'indexedDB', 'cad_', 'cad_command', 'fetch(']) {
      assert.equal(source.includes(token), false, `${label} must not add ${token}`);
    }
  }
  assert.ok(order.includes('command: null'), 'move rows carry no command');
  assert.equal(/from 'react'|@tauri-apps/.test(order), false, 'the order helper is framework-free');
  for (const name of ['orderedRibbonTabs', 'moveRibbonTabOrder', 'ribbonTabOrderItems', 'ribbonTabOrderDirection']) {
    assert.ok(order.includes(`export function ${name}`), `the order module exports ${name}`);
  }
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  assert.equal(zh['ribbon.move_tab_left'], '向左移动页签');
  assert.equal(zh['ribbon.move_tab_right'], '向右移动页签');
  assert.equal(en['ribbon.move_tab_left'], 'Move Tab Left');
  assert.equal(en['ribbon.move_tab_right'], 'Move Tab Right');
});

test('the order module, store, band and this suite stay within the file-size gate', async () => {
  const files = [
    ['DomainRibbonBand.tsx', await readModule(BAND)],
    ['ribbon-tab-order.ts', await readModule(ORDER)],
    ['ribbon-display-store.ts', await readModule(STORE)],
    ['this suite', await readFile(new URL(import.meta.url), 'utf8')],
  ];
  for (const [label, text] of files) {
    const lines = physicalLines(text);
    assert.ok(lines > 0 && lines <= 1000, `${label} has ${lines} lines`);
  }
});
