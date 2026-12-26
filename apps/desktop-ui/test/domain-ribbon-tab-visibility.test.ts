// Right-click CommandManager tab visibility (the official Tabs list).
//
// SolidWorks 2026's CommandManager help describes right-clicking a tab and
// choosing Tabs to check or clear which tabs are shown. The pure rules are
// imported directly; the band's menu wiring is a source-level contract because
// the Node test runner has no JSX loader.
import test, { beforeEach } from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import { MECHANICAL_RIBBON_TABS } from '../src/domains/mechanical/ribbon.ts';
import {
  ribbonDisplaySnapshot,
  resetRibbonDisplayState,
  setHiddenIds,
  toggleLargeButtons,
} from '../src/domains/ui/ribbon-display-store.ts';
import {
  RIBBON_SHOW_ALL_TABS_ITEM_ID,
  RIBBON_SHOW_ALL_TABS_KEY,
  RIBBON_TAB_VISIBILITY_PENDING_KEY,
  RIBBON_TAB_VISIBILITY_PREFIX,
  ribbonShowAllTabsItem,
  ribbonTabIdFromVisibilityItemId,
  ribbonTabVisibilityItemId,
  ribbonTabVisibilityItems,
  toggleRibbonTabVisibility,
  visibleRibbonTabs,
} from '../src/domains/ui/ribbon-tab-visibility.ts';

const ids = MECHANICAL_RIBBON_TABS.map(tab => tab.id);

beforeEach(() => resetRibbonDisplayState());

function between(source: string, start: string, end: string): string {
  const from = source.indexOf(start);
  assert.ok(from >= 0, `missing ${start}`);
  const to = source.indexOf(end, from);
  assert.ok(to > from, `missing ${end} after ${start}`);
  return source.slice(from, to);
}

test('visibleRibbonTabs keeps registered order and ignores unknown hidden ids', () => {
  assert.deepEqual(
    visibleRibbonTabs(MECHANICAL_RIBBON_TABS, new Set()).map(tab => tab.id),
    ids,
    'no hidden ids means every real tab',
  );
  assert.deepEqual(
    visibleRibbonTabs(MECHANICAL_RIBBON_TABS, new Set(['mechanical.unknown'])).map(tab => tab.id),
    ids,
    'an unknown hidden id hides nothing',
  );
  const hidden = new Set([ids[2], ids[0]]);
  assert.deepEqual(
    visibleRibbonTabs(MECHANICAL_RIBBON_TABS, hidden).map(tab => tab.id),
    ids.filter(id => !hidden.has(id)),
    'the remaining tabs keep the real registered order',
  );
  assert.deepEqual([...hidden], [ids[2], ids[0]], 'the hidden set is not modified');
  assert.equal(
    visibleRibbonTabs(MECHANICAL_RIBBON_TABS, null).length,
    ids.length,
    'absent state means every tab is visible',
  );
});

test('toggleRibbonTabVisibility hides and shows with a fresh set', () => {
  const empty = new Set<string>();
  const hidden = toggleRibbonTabVisibility(MECHANICAL_RIBBON_TABS, empty, ids[1]);
  assert.ok(hidden, 'hiding one of many tabs succeeds');
  assert.notEqual(hidden, empty, 'a new set is returned');
  assert.deepEqual([...hidden], [ids[1]]);
  assert.deepEqual([...empty], [], 'the input set is unchanged after hiding');

  const shown = toggleRibbonTabVisibility(MECHANICAL_RIBBON_TABS, hidden, ids[1]);
  assert.ok(shown, 'showing a hidden tab succeeds');
  assert.notEqual(shown, hidden, 'a new set is returned');
  assert.deepEqual([...shown], []);
  assert.deepEqual([...hidden], [ids[1]], 'the input set is unchanged after showing');

  const unknown = toggleRibbonTabVisibility(MECHANICAL_RIBBON_TABS, hidden, 'mechanical.unknown');
  assert.ok(unknown, 'an unknown id returns a copy, not null');
  assert.notEqual(unknown, hidden, 'the copy is fresh');
  assert.deepEqual([...unknown], [ids[1]], 'an unknown id changes nothing');
  assert.deepEqual([...hidden], [ids[1]], 'the input set is unchanged after an unknown id');
});

test('the last visible tab cannot be hidden and can still be restored from hidden rows', () => {
  const onlyFirstVisible = new Set(ids.slice(1));
  const before = [...onlyFirstVisible];
  assert.equal(
    toggleRibbonTabVisibility(MECHANICAL_RIBBON_TABS, onlyFirstVisible, ids[0]),
    null,
    'hiding the only visible tab is refused',
  );
  assert.deepEqual([...onlyFirstVisible], before, 'the refusal does not modify the input');
  assert.equal(
    toggleRibbonTabVisibility([{ id: 'only' }], new Set(), 'only'),
    null,
    'a one-tab band never becomes empty',
  );

  const restored = toggleRibbonTabVisibility(MECHANICAL_RIBBON_TABS, onlyFirstVisible, ids[1]);
  assert.ok(restored, 'a hidden tab can always be shown again');
  assert.deepEqual(
    [...restored],
    ids.filter(id => id !== ids[0] && id !== ids[1]),
    'showing one hidden tab leaves the other hidden tabs hidden',
  );
});

test('ribbonTabVisibilityItems lists every real tab with checked visibility and honest disabled state', () => {
  const hidden = new Set([ids[1], 'mechanical.unknown']);
  const items = ribbonTabVisibilityItems(MECHANICAL_RIBBON_TABS, hidden);
  assert.equal(items.length, MECHANICAL_RIBBON_TABS.length, 'all real tabs are listed, hidden ones included');
  for (const [index, tab] of MECHANICAL_RIBBON_TABS.entries()) {
    const item = items[index];
    assert.equal(item.id, `${RIBBON_TAB_VISIBILITY_PREFIX}${tab.id}`, 'stable menu row id');
    assert.equal(item.id, ribbonTabVisibilityItemId(tab.id));
    assert.equal(ribbonTabIdFromVisibilityItemId(item.id), tab.id, 'the row id maps back to the tab');
    assert.equal(item.key, tab.labelKey, 'the row reuses the existing tab label key');
    assert.equal(item.command, null, 'a visibility row is not a command');
    assert.equal(item.checked, !hidden.has(tab.id), 'the check mark is visibility');
    assert.equal(item.enabled, true, 'every row is enabled while more than one tab is visible');
    assert.equal(item.pendingKey, undefined);
  }

  const onlyFirstVisible = new Set(ids.slice(1));
  const rows = ribbonTabVisibilityItems(MECHANICAL_RIBBON_TABS, onlyFirstVisible);
  assert.equal(rows[0].enabled, false, 'the last visible row cannot be cleared');
  assert.equal(rows[0].checked, true);
  assert.equal(rows[0].pendingKey, RIBBON_TAB_VISIBILITY_PENDING_KEY, 'the disabled row explains itself with the existing key');
  assert.equal(rows[1].enabled, true, 'a hidden row stays enabled so the tab can return');
  assert.equal(rows[1].checked, false);
  assert.equal(rows[1].pendingKey, undefined);

  assert.equal(ribbonTabIdFromVisibilityItemId('repeat.last'), null, 'non-visibility rows map to no tab');
  assert.equal(ribbonTabIdFromVisibilityItemId(RIBBON_TAB_VISIBILITY_PREFIX), null, 'an empty tab id is not a row');
});

test('the band right-clicks only below and reuses the shared ContextMenu for every real tab', async () => {
  const source = await readModule('domains/ui/DomainRibbonBand.tsx');
  assert.ok(source.includes("import { ContextMenu } from '../../components/ContextMenu.tsx';"));
  assert.ok(source.includes("from './ribbon-tab-visibility.ts';"));
  for (const name of [
    'ribbonTabIdFromVisibilityItemId',
    'ribbonTabVisibilityItems',
    'toggleRibbonTabVisibility',
    'visibleRibbonTabs',
  ]) {
    assert.ok(source.includes(name), `the band uses ${name}`);
  }
  assert.equal((source.match(/<ContextMenu/g) ?? []).length, 1, 'one shared overlay, no second menu');
  assert.equal(source.includes('role="menu"'), false, 'the band adds no second menu role');
  assert.equal((source.match(/onContextMenu=/g) ?? []).length, 1, 'one tab handler template');

  const handler = between(source, 'onContextMenu={event => {', '}}');
  assert.ok(handler.includes('if (!below) return;'), 'above placements leave the native context menu alone');
  assert.ok(handler.includes('event.preventDefault();'), 'the below placement owns the press');
  assert.ok(handler.includes('setOpenMenu(null);'), 'the variant popover closes');
  assert.ok(handler.includes('setTabMenu({ x: event.clientX, y: event.clientY, tabId: entry.id });'), 'the anchor is the viewport press and the menu remembers the right-clicked tab');
  assert.equal(handler.includes('setActiveId'), false, 'right-click opens the menu without changing the active tab');

  assert.equal(
    source.includes("const [hiddenIds, setHiddenIds] = useState<ReadonlySet<string>>(() => new Set<string>());"),
    false,
    'tab visibility is no longer component-local state',
  );
  assert.ok(source.includes("from './ribbon-display-store.ts';"), 'the band imports the shared ribbon display store');
  for (const name of ['ribbonDisplaySnapshot', 'setHiddenIds', 'subscribeRibbonDisplay']) {
    assert.ok(source.includes(name), `the band uses ${name}`);
  }
  assert.ok(
    source.includes('const ribbonDisplay = useSyncExternalStore(subscribeRibbonDisplay, ribbonDisplaySnapshot, ribbonDisplaySnapshot);'),
    'the band subscribes to the shared store with useSyncExternalStore',
  );
  assert.ok(
    source.includes('const hiddenIds = below ? ribbonDisplay.hiddenIds : EMPTY_HIDDEN;'),
    'only the below-placed CommandManager renders the stored hidden set',
  );
  assert.ok(source.includes("const [tabMenu, setTabMenu] = useState<{ readonly x: number; readonly y: number; readonly tabId: string } | null>(null);"));
  assert.ok(source.includes('ribbonTabVisibilityItems(realTabs, hiddenIds)'), 'the menu walks the ordered real tabs, not only visible ones');
  assert.ok(source.includes("id: 'ribbon-tab-visibility'"));
  assert.ok(
    source.includes("id: 'ribbon-button-display', items: [ribbonLargeButtonsItem(largeButtonsWithText)]"),
    'the same menu carries the large-buttons-with-text toggle in its button-display section',
  );
  assert.ok(
    source.indexOf("id: 'ribbon-tab-visibility'") < source.indexOf("id: 'ribbon-button-display'"),
    'the visibility section stays first and precedes the button-display section',
  );
  assert.ok(
    source.indexOf("id: 'ribbon-tab-visibility'") < source.indexOf("id: 'ribbon-tab-order'")
      && source.indexOf("id: 'ribbon-tab-order'") < source.indexOf("id: 'ribbon-button-display'"),
    'the order section sits between visibility and button display',
  );
  assert.ok(
    source.indexOf("id: 'ribbon-button-display'") < source.indexOf("id: 'ribbon-tab-reset'"),
    'the reset section follows button display',
  );
  assert.ok(
    source.includes('ribbonResetItem(ribbonDisplay, customTabs.tabs.length > 0 || builtInAdditionsTotal(customTabs) > 0)'),
    'the reset section carries the reset row built from the display snapshot',
  );
  const menu = between(source, 'menu={{', 'anchor={tabMenu}');
  assert.equal((menu.match(/\{ id: '/g) ?? []).length, 6, 'the menu has exactly six sections');
  assert.equal((menu.match(/\bitems: /g) ?? []).length, 6, 'each section carries its own item list');
  assert.ok(source.includes('{below && tabMenu ? ('), 'the shared menu is rendered only for the below placement');
  assert.ok(source.includes('anchor={tabMenu}'));
});

test('menu rows toggle session visibility, close, and fall back / cycle over visible tabs', async () => {
  const source = await readModule('domains/ui/DomainRibbonBand.tsx');
  const run = between(source, 'onRun={item => {', 'onDismiss=');
  assert.ok(run.includes('const id = ribbonTabIdFromVisibilityItemId(item.id);'));
  assert.ok(run.includes('const next = toggleRibbonTabVisibility(realTabs, hiddenIds, id);'));
  assert.ok(run.includes('if (next !== null) setHiddenIds(next);'));
  assert.ok(run.includes('setTabMenu(null);'));
  assert.ok(source.includes('onDismiss={() => setTabMenu(null)}'));

  // Only visible tabs are rendered, and the active tab falls back to the first
  // visible tab when the current one is hidden.
  assert.ok(source.includes('const visibleTabs = useMemo(() => {'));
  assert.ok(source.includes('const visible = visibleRibbonTabs(realTabs, hiddenIds);'));
  assert.ok(source.includes('visible.length > 0 ? visible : realTabs'));
  assert.ok(source.includes('{visibleTabs.map(entry => ('));
  assert.equal(source.includes('{tabs.map(entry => ('), false, 'hidden tabs are not rendered');
  assert.ok(source.includes('const active = visibleTabs.find(entry => entry.id === activeId) ?? visibleTabs[0];'));
  assert.ok(
    source.includes("if (!visibleTabs.some(entry => entry.id === activeId)) setActiveId(visibleTabs[0]?.id ?? '');"),
    'the active fallback effect tests visibility and falls back to the first visible tab',
  );

  // Ctrl+PageUp/PageDown cycles visible tabs and yields while the menu owns
  // the keyboard.
  assert.ok(source.includes("const currentId = visibleTabs.find(entry => entry.id === activeId)?.id ?? visibleTabs[0]?.id ?? '';"));
  assert.ok(source.includes('const nextId = nextRibbonTabId(visibleTabs, currentId, direction);'));
  assert.ok(source.includes('if (tabMenu !== null) return;'));
  assert.ok(source.includes('}, [below, commandManagerEnabled, visibleTabs, activeId, shell.popupOpen, tabMenu]);'));
});

test('tab visibility survives a band remount through the shared session store', () => {
  const hidden = toggleRibbonTabVisibility(MECHANICAL_RIBBON_TABS, ribbonDisplaySnapshot().hiddenIds, ids[2]);
  assert.ok(hidden);
  setHiddenIds(hidden);

  // A remounted band reads the store snapshot again (no component state to
  // lose), so the same tab stays hidden and the menu still lists every tab.
  const remounted = ribbonDisplaySnapshot();
  assert.deepEqual([...remounted.hiddenIds], [ids[2]]);
  assert.deepEqual(
    visibleRibbonTabs(MECHANICAL_RIBBON_TABS, remounted.hiddenIds).map(tab => tab.id),
    ids.filter(id => id !== ids[2]),
  );
  const rows = ribbonTabVisibilityItems(MECHANICAL_RIBBON_TABS, remounted.hiddenIds);
  assert.equal(rows.length, MECHANICAL_RIBBON_TABS.length);
  assert.equal(rows[2].checked, false, 'the hidden tab stays unchecked in the menu');
  assert.equal(rows[0].checked, true);

  const shown = toggleRibbonTabVisibility(MECHANICAL_RIBBON_TABS, ribbonDisplaySnapshot().hiddenIds, ids[2]);
  assert.ok(shown);
  setHiddenIds(shown);
  assert.equal(ribbonDisplaySnapshot().hiddenIds.size, 0, 'showing the tab again clears the stored hidden set');
});

test('ribbonShowAllTabsItem is a command-free recovery row enabled only while tabs are hidden', () => {
  const empty = ribbonShowAllTabsItem(new Set());
  assert.equal(empty.id, RIBBON_SHOW_ALL_TABS_ITEM_ID);
  assert.equal(empty.id, 'ribbon-show-all-tabs');
  assert.equal(empty.key, RIBBON_SHOW_ALL_TABS_KEY);
  assert.equal(empty.key, 'ribbon.show_all_tabs');
  assert.equal(empty.command, null, 'the recovery row is not a command');
  assert.equal(empty.enabled, false, 'nothing is hidden, so there is nothing to restore');
  assert.equal(empty.checked, false, 'an action row is never a checkable state');
  assert.equal(empty.pendingKey, undefined);

  const hidden = ribbonShowAllTabsItem(new Set([ids[1], ids[3]]));
  assert.equal(hidden.id, empty.id, 'stable row id across states');
  assert.equal(hidden.key, empty.key, 'stable catalog key across states');
  assert.equal(hidden.command, null);
  assert.equal(hidden.enabled, true, 'a hidden tab enables the recovery action');
  assert.equal(hidden.checked, false);
  assert.notEqual(hidden, empty, 'each menu build gets a fresh row');

  const unknownOnly = ribbonShowAllTabsItem(new Set(['mechanical.unknown']));
  assert.equal(unknownOnly.enabled, true, 'enabled follows the stored hidden set size');

  assert.equal(
    RIBBON_SHOW_ALL_TABS_ITEM_ID.startsWith(RIBBON_TAB_VISIBILITY_PREFIX),
    false,
    'the action id must not share the tab-row prefix',
  );
  assert.equal(
    ribbonTabIdFromVisibilityItemId(RIBBON_SHOW_ALL_TABS_ITEM_ID),
    null,
    'the recovery row is never parsed as a tab id',
  );
});

test('show all clears every hidden id through setHiddenIds and keeps the display mode', () => {
  let hidden = toggleRibbonTabVisibility(MECHANICAL_RIBBON_TABS, ribbonDisplaySnapshot().hiddenIds, ids[1]);
  assert.ok(hidden);
  setHiddenIds(hidden);
  hidden = toggleRibbonTabVisibility(MECHANICAL_RIBBON_TABS, ribbonDisplaySnapshot().hiddenIds, ids[3]);
  assert.ok(hidden);
  setHiddenIds(hidden);
  toggleLargeButtons();
  assert.equal(ribbonDisplaySnapshot().hiddenIds.size, 2);
  assert.equal(ribbonDisplaySnapshot().largeButtonsWithText, false);
  assert.equal(ribbonShowAllTabsItem(ribbonDisplaySnapshot().hiddenIds).enabled, true);

  const before = ribbonDisplaySnapshot();
  setHiddenIds(new Set<string>());
  const cleared = ribbonDisplaySnapshot();
  assert.notEqual(cleared, before, 'a fresh snapshot is published');
  assert.equal(cleared.hiddenIds.size, 0, 'show all clears the stored hidden set');
  assert.equal(before.hiddenIds.size, 2, 'the earlier snapshot keeps its own hidden set');
  assert.equal(cleared.largeButtonsWithText, false, 'clearing the tabs keeps the chosen display mode');
  assert.deepEqual(
    visibleRibbonTabs(MECHANICAL_RIBBON_TABS, cleared.hiddenIds).map(tab => tab.id),
    ids,
    'every real tab is visible again',
  );
  const rows = ribbonTabVisibilityItems(MECHANICAL_RIBBON_TABS, cleared.hiddenIds);
  assert.ok(rows.every(row => row.checked && row.enabled), 'every tab row is checked and enabled again');
  assert.equal(ribbonShowAllTabsItem(cleared.hiddenIds).enabled, false, 'the recovery row disables after clearing');
});

test('the context menu appends show all after the tab rows and clears store state on run', async () => {
  const source = await readModule('domains/ui/DomainRibbonBand.tsx');
  assert.ok(
    source.includes("items: [...ribbonTabVisibilityItems(realTabs, hiddenIds), ribbonShowAllTabsItem(hiddenIds)]"),
    'the show-all row follows every real tab row in the visibility section',
  );
  assert.ok(source.includes("id: 'ribbon-tab-visibility'"));
  assert.ok(source.includes("id: 'ribbon-button-display'"));
  assert.ok(
    source.indexOf("id: 'ribbon-tab-visibility'") < source.indexOf("id: 'ribbon-button-display'")
      && source.indexOf("id: 'ribbon-button-display'") < source.indexOf("id: 'ribbon-tab-reset'"),
    'visibility stays first, button display follows, and reset is last',
  );
  const menu = between(source, 'menu={{', 'anchor={tabMenu}');
  assert.equal((menu.match(/\{ id: '/g) ?? []).length, 6, 'still exactly six sections');
  assert.equal((menu.match(/\bitems: /g) ?? []).length, 6, 'each section still carries its own item list');

  const run = between(source, 'onRun={item => {', 'onDismiss=');
  assert.ok(run.includes('if (item.id === RIBBON_SHOW_ALL_TABS_ITEM_ID) {'), 'the action is matched by its stable id');
  const showAll = between(run, 'if (item.id === RIBBON_SHOW_ALL_TABS_ITEM_ID) {', 'return;');
  assert.ok(showAll.includes('setHiddenIds(new Set<string>());'), 'show all clears the shared store hidden set');
  assert.ok(showAll.includes('setTabMenu(null);'), 'show all closes the menu');
  assert.equal(showAll.includes('document.'), false, 'show all writes no DOM state');
  assert.equal(showAll.includes('localStorage'), false, 'show all writes no storage');
  assert.ok(
    run.indexOf('RIBBON_SHOW_ALL_TABS_ITEM_ID') < run.indexOf('const id = ribbonTabIdFromVisibilityItemId(item.id);'),
    'show all is handled before the tab-id parse',
  );
  assert.ok(run.includes('const next = toggleRibbonTabVisibility(realTabs, hiddenIds, id);'));
  assert.ok(run.includes('if (next !== null) setHiddenIds(next);'), 'the per-tab toggle path is unchanged');

  const visibility = await readModule('domains/ui/ribbon-tab-visibility.ts');
  assert.ok(
    visibility.includes('if (visibleRibbonTabs(tabs, next).length <= 1) return null;'),
    'the last-visible-tab guard is not relaxed',
  );
  assert.ok(
    source.includes('{below && tabMenu ? ('),
    'the menu with show all stays below-placement only',
  );
  assert.ok(source.includes("'domain-ribbon--compact-buttons'"), 'compact button mode is untouched');
  assert.ok(source.includes("const nextId = nextRibbonTabId(visibleTabs, currentId, direction);"), 'tab cycling is untouched');
});

test('tab visibility adds no command, IPC or storage; the menu references only catalog keys', async () => {
  const band = await readModule('domains/ui/DomainRibbonBand.tsx');
  const visibility = await readModule('domains/ui/ribbon-tab-visibility.ts');
  const order = await readModule('domains/ui/ribbon-tab-order.ts');
  const store = await readModule('domains/ui/ribbon-display-store.ts');
  const reset = await readModule('domains/ui/ribbon-tab-reset.ts');
  for (const [label, source] of [['band', band], ['visibility', visibility], ['order', order], ['store', store], ['reset', reset]]) {
    for (const token of ['invoke(', 'queueCadCommand', 'localStorage', 'sessionStorage', 'indexedDB', 'cad_', 'cad_command']) {
      assert.equal(source.includes(token), false, `${label} must not add ${token}`);
    }
  }
  assert.ok(visibility.includes('command: null'), 'menu rows carry no command');
  for (const key of [
    'ribbon.enable_commandmanager',
    'ribbon.pending.unavailable',
    'ribbon.reset_commandmanager',
    'ribbon.show_all_tabs',
    'ribbon.tabs_label',
    'ribbon.use_large_buttons_text',
    'ribbon.move_tab_left',
    'ribbon.move_tab_right',
  ]) {
    for (const locale of ['zh-CN', 'en']) {
      const catalog = await readCatalog(locale);
      assert.equal(typeof catalog[key], 'string', `${locale} is missing ${key}`);
      assert.ok(catalog[key].trim().length > 0, `${locale} ${key} is empty`);
    }
  }
  assert.equal((await readCatalog('zh-CN'))['ribbon.show_all_tabs'], '显示全部页签');
  assert.equal((await readCatalog('en'))['ribbon.show_all_tabs'], 'Show All Tabs');
  assert.equal((await readCatalog('zh-CN'))['ribbon.reset_commandmanager'], '恢复默认页签设置');
  assert.equal((await readCatalog('en'))['ribbon.reset_commandmanager'], 'Reset Tab Layout to Default');
  assert.equal((await readCatalog('zh-CN'))['ribbon.move_tab_left'], '向左移动页签');
  assert.equal((await readCatalog('zh-CN'))['ribbon.move_tab_right'], '向右移动页签');
  assert.equal((await readCatalog('en'))['ribbon.move_tab_left'], 'Move Tab Left');
  assert.equal((await readCatalog('en'))['ribbon.move_tab_right'], 'Move Tab Right');
  const keys = new Set<string>();
  for (const source of [band, visibility, order, reset]) {
    for (const match of source.matchAll(/'ribbon\.[a-zA-Z0-9_.]+'/g)) {
      keys.add(match[0].slice(1, -1));
    }
  }
  assert.deepEqual(
    [...keys].sort(),
    [
      'ribbon.enable_commandmanager',
      'ribbon.move_commandmanager',
      'ribbon.move_tab_left',
      'ribbon.move_tab_right',
      'ribbon.pending.unavailable',
      'ribbon.reset_commandmanager',
      'ribbon.show_all_tabs',
      'ribbon.tabs_label',
      'ribbon.use_large_buttons_text',
    ],
    'only existing catalog keys are referenced',
  );
});
