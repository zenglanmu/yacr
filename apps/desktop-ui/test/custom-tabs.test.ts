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
import { ADDED_DRAG, BAND, CATALOG, CHROME, COMPONENT, CSS, DIALOG, MODEL, STORE, between, fakeStorage, physicalLines, storage } from "./empty-state.ts";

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
