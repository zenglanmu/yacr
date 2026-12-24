// CommandManager display preferences as chrome-local session state.
//
// The mechanical CommandManager's right-click Tabs list and "Use Large Buttons
// with Text" toggle write this store; a remounted mechanical CommandManager
// reads it back through `useSyncExternalStore`. Nothing is persisted to browser
// storage and no document, command or IPC path is involved.
import test, { afterEach, beforeEach } from 'node:test';
import assert from 'node:assert/strict';
import { readModule } from './helpers.ts';
import { MECHANICAL_RIBBON_TABS } from '../src/domains/mechanical/ribbon.ts';
import {
  ribbonDisplaySnapshot,
  resetRibbonDisplayState,
  setHiddenIds,
  setTabOrder,
  subscribeRibbonDisplay,
  toggleCommandManager,
  toggleLargeButtons,
} from '../src/domains/ui/ribbon-display-store.ts';
import {
  ribbonLargeButtonsItem,
  ribbonShowAllTabsItem,
  ribbonTabVisibilityItemId,
  ribbonTabVisibilityItems,
  toggleRibbonTabVisibility,
  visibleRibbonTabs,
} from '../src/domains/ui/ribbon-tab-visibility.ts';

const STORE = 'domains/ui/ribbon-display-store.ts';
const ids = MECHANICAL_RIBBON_TABS.map(tab => tab.id);

beforeEach(() => resetRibbonDisplayState());
afterEach(() => resetRibbonDisplayState());

test('the default session snapshot hides no tab and keeps large buttons with text', () => {
  const snapshot = ribbonDisplaySnapshot();
  assert.equal(snapshot.enabled, true, 'the CommandManager band is enabled on a fresh session');
  assert.ok(snapshot.hiddenIds instanceof Set);
  assert.equal(snapshot.hiddenIds.size, 0, 'no tab is hidden on a fresh session');
  assert.deepEqual(snapshot.order, [], 'the default order is empty (registration order)');
  assert.equal(Object.isFrozen(snapshot.order), true, 'the published order is frozen');
  assert.equal(snapshot.largeButtonsWithText, true, 'large buttons with text is the default mode');
  assert.equal(Object.isFrozen(snapshot), true, 'the published snapshot is frozen');
  assert.equal(ribbonDisplaySnapshot(), snapshot, 'an unchanged store returns the same snapshot object');
  assert.deepEqual(
    visibleRibbonTabs(MECHANICAL_RIBBON_TABS, snapshot.hiddenIds).map(tab => tab.id),
    ids,
    'every registered tab is visible by default',
  );
  assert.equal(ribbonLargeButtonsItem(snapshot.largeButtonsWithText).checked, true);
});

test('subscribers hear immutable publications and stay silent after unsubscribe', () => {
  const before = ribbonDisplaySnapshot();
  let calls = 0;
  let seen = null;
  const unsubscribe = subscribeRibbonDisplay(() => {
    calls += 1;
    seen = ribbonDisplaySnapshot();
  });

  setHiddenIds(new Set([ids[1]]));
  assert.equal(calls, 1);
  assert.ok(seen);
  assert.equal(seen.hiddenIds.has(ids[1]), true);
  assert.equal(before.hiddenIds.size, 0, 'the previous snapshot is not mutated');
  assert.notEqual(ribbonDisplaySnapshot(), before, 'a fresh snapshot is published');
  assert.equal(Object.isFrozen(ribbonDisplaySnapshot()), true);

  toggleLargeButtons();
  assert.equal(calls, 2);
  assert.equal(seen.largeButtonsWithText, false);
  assert.equal(before.largeButtonsWithText, true, 'the previous large-button mode is preserved');

  unsubscribe();
  setHiddenIds(new Set());
  toggleLargeButtons();
  assert.equal(calls, 2, 'an unsubscribed listener is not called');
  assert.equal(ribbonDisplaySnapshot().hiddenIds.size, 0, 'state still changes after unsubscribe');
  assert.equal(ribbonDisplaySnapshot().largeButtonsWithText, true);
});

test('toggleCommandManager flips the band switch immutably and carries the layout choices', () => {
  const before = ribbonDisplaySnapshot();
  let calls = 0;
  let seen = null;
  const unsubscribe = subscribeRibbonDisplay(() => {
    calls += 1;
    seen = ribbonDisplaySnapshot();
  });

  toggleCommandManager();
  assert.equal(calls, 1, 'disabling notifies subscribers once');
  assert.equal(seen.enabled, false);
  assert.equal(before.enabled, true, 'the previous snapshot keeps enabled');
  assert.notEqual(ribbonDisplaySnapshot(), before, 'a fresh snapshot is published');
  assert.equal(Object.isFrozen(ribbonDisplaySnapshot()), true);

  setHiddenIds(new Set([ids[1]]));
  setTabOrder([ids[2], ids[1], ids[0]]);
  toggleLargeButtons();
  const disabled = ribbonDisplaySnapshot();
  assert.equal(disabled.enabled, false, 'layout changes while disabled keep the band hidden');

  toggleCommandManager();
  assert.equal(calls, 5, 'enabling notifies subscribers once');
  const enabled = ribbonDisplaySnapshot();
  assert.equal(enabled.enabled, true);
  assert.deepEqual([...enabled.hiddenIds], [ids[1]], 'hidden tabs survive the round-trip');
  assert.deepEqual(enabled.order, [ids[2], ids[1], ids[0]], 'the saved order survives the round-trip');
  assert.equal(enabled.largeButtonsWithText, false, 'compact mode survives the round-trip');
  assert.equal(disabled.enabled, false, 'the earlier disabled snapshot is not mutated');
  unsubscribe();
});

test('setHiddenIds owns a fresh set and copies its input', () => {
  const input = new Set([ids[0]]);
  setHiddenIds(input);
  const first = ribbonDisplaySnapshot();
  assert.notEqual(first.hiddenIds, input, 'the store owns its set');
  assert.deepEqual([...first.hiddenIds], [ids[0]]);

  input.add(ids[1]);
  assert.deepEqual([...ribbonDisplaySnapshot().hiddenIds], [ids[0]], 'mutating the argument does not reach the store');
  assert.equal(first.hiddenIds.has(ids[1]), false);

  setHiddenIds(new Set([ids[2]]));
  const second = ribbonDisplaySnapshot();
  assert.notEqual(second, first, 'a change publishes a new snapshot');
  assert.deepEqual([...second.hiddenIds], [ids[2]]);
  assert.deepEqual([...first.hiddenIds], [ids[0]], 'an older snapshot keeps its own hidden set');
});

test('the visibility helper round-trips through the store', () => {
  const hide = toggleRibbonTabVisibility(MECHANICAL_RIBBON_TABS, ribbonDisplaySnapshot().hiddenIds, ids[1]);
  assert.ok(hide);
  setHiddenIds(hide);
  assert.deepEqual(
    visibleRibbonTabs(MECHANICAL_RIBBON_TABS, ribbonDisplaySnapshot().hiddenIds).map(tab => tab.id),
    ids.filter(id => id !== ids[1]),
  );
  const rows = ribbonTabVisibilityItems(MECHANICAL_RIBBON_TABS, ribbonDisplaySnapshot().hiddenIds);
  const hiddenRow = rows.find(row => row.id === ribbonTabVisibilityItemId(ids[1]));
  assert.equal(hiddenRow?.checked, false, 'the menu reflects the stored hidden set');
  assert.equal(rows.find(row => row.id === ribbonTabVisibilityItemId(ids[0]))?.checked, true);

  const show = toggleRibbonTabVisibility(MECHANICAL_RIBBON_TABS, ribbonDisplaySnapshot().hiddenIds, ids[1]);
  assert.ok(show);
  setHiddenIds(show);
  assert.equal(ribbonDisplaySnapshot().hiddenIds.size, 0);
  assert.deepEqual(
    visibleRibbonTabs(MECHANICAL_RIBBON_TABS, ribbonDisplaySnapshot().hiddenIds).map(tab => tab.id),
    ids,
  );
});

test('toggleLargeButtons flips the mode and carries the hidden set over', () => {
  setHiddenIds(new Set([ids[1]]));
  const before = ribbonDisplaySnapshot();
  toggleLargeButtons();
  const after = ribbonDisplaySnapshot();
  assert.equal(after.largeButtonsWithText, false);
  assert.equal(before.largeButtonsWithText, true);
  assert.equal(after.hiddenIds, before.hiddenIds, 'the hidden set is carried over unchanged');
  assert.notEqual(after, before, 'a change publishes a new snapshot');
  assert.equal(ribbonLargeButtonsItem(after.largeButtonsWithText).checked, false);
  toggleLargeButtons();
  assert.equal(ribbonDisplaySnapshot().largeButtonsWithText, true);
  assert.equal(ribbonDisplaySnapshot().hiddenIds.has(ids[1]), true, 'the hidden tab stays hidden');
});

test('show all clears hidden tabs through the store and keeps the button display mode', () => {
  setHiddenIds(new Set([ids[0], ids[2]]));
  toggleLargeButtons();
  let calls = 0;
  const unsubscribe = subscribeRibbonDisplay(() => { calls += 1; });
  assert.equal(ribbonDisplaySnapshot().hiddenIds.size, 2);
  assert.equal(ribbonDisplaySnapshot().largeButtonsWithText, false);
  assert.equal(ribbonShowAllTabsItem(ribbonDisplaySnapshot().hiddenIds).enabled, true);

  // This is the exact call the band's show-all branch makes.
  setHiddenIds(new Set<string>());
  unsubscribe();
  assert.equal(calls, 1, 'clearing publishes once and notifies subscribers');
  const after = ribbonDisplaySnapshot();
  assert.equal(after.hiddenIds.size, 0, 'every hidden id is cleared');
  assert.equal(after.largeButtonsWithText, false, 'show all leaves the button display mode alone');
  assert.deepEqual(
    visibleRibbonTabs(MECHANICAL_RIBBON_TABS, after.hiddenIds).map(tab => tab.id),
    ids,
    'every real tab is visible again',
  );
  assert.equal(ribbonShowAllTabsItem(after.hiddenIds).enabled, false, 'the recovery row disables after clearing');
});

test('resetRibbonDisplayState restores the defaults and notifies once', () => {
  setHiddenIds(new Set([ids[0]]));
  setTabOrder([ids[2], ids[1], ids[0]]);
  toggleLargeButtons();
  toggleCommandManager();
  let calls = 0;
  const unsubscribe = subscribeRibbonDisplay(() => { calls += 1; });
  resetRibbonDisplayState();
  unsubscribe();
  assert.equal(calls, 1, 'reset notifies subscribers once');
  const reset = ribbonDisplaySnapshot();
  assert.equal(reset.enabled, true, 'reset enables the CommandManager again');
  assert.equal(reset.hiddenIds.size, 0);
  assert.deepEqual(reset.order, [], 'reset returns to the registration order');
  assert.equal(reset.largeButtonsWithText, true);
  assert.equal(Object.isFrozen(reset), true);
});

test('the store is session-only: no storage, DOM, IPC or command', async () => {
  const source = await readModule(STORE);
  for (const token of [
    'invoke(',
    'queueCadCommand',
    'localStorage',
    'sessionStorage',
    'indexedDB',
    'cad_',
    'cad_command',
    'window.',
    'document.',
    '@tauri-apps',
    'fetch(',
    "from 'react'",
  ]) {
    assert.equal(source.includes(token), false, `ribbon display store must not use ${token}`);
  }
  for (const name of [
    'ribbonDisplaySnapshot',
    'subscribeRibbonDisplay',
    'setHiddenIds',
    'setTabOrder',
    'toggleCommandManager',
    'toggleLargeButtons',
    'resetRibbonDisplayState',
  ]) {
    assert.ok(source.includes(`export function ${name}`), `the store exports ${name}`);
  }
  assert.ok(source.includes('Object.freeze'), 'published snapshots are frozen');
});
