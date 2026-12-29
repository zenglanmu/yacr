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
import { ADDED_DRAG, BAND, CATALOG, COMPONENT, CSS, DIALOG, MODEL, STORE, between, builtInTabs, fakeStorage, physicalLines, storage } from "./command-appends.ts";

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
