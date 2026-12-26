// Mechanical context toolbar preference (`Show on selection`).
//
// One persisted preference store is the single source for both context
// toolbars and the CommandManager Customize dialog's Context Toolbar section.
// It remembers the five booleans under one versioned localStorage key; the
// storage-level contract (hydration, reset, failures, restart) is covered in
// `context-toolbar-persist.test.ts`.
// The store is imported and executed here; the TSX wiring, the dialog wiring
// and the stylesheets are read as source text, like the existing toolbar and
// Customize contracts (there is no JSX loader in the Node test runner).
import test, { afterEach, beforeEach } from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { readCatalog, readModule } from './helpers.ts';
import {
  contextToolbarSnapshot,
  resetContextToolbar,
  setShowFlipAlignmentLockRotation,
  setShowInShortcutMenu,
  setShowOnSelection,
  setShowQuickConfigurations,
  setShowQuickMates,
  subscribeContextToolbar,
} from '../src/domains/mechanical/context-toolbar-store.ts';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');

const STORE = 'domains/mechanical/context-toolbar-store.ts';
const SELECTION_TOOLBAR = 'domains/mechanical/SelectionContextToolbar.tsx';
const BREADCRUMBS = 'domains/mechanical/SelectionBreadcrumbs.tsx';
const FEATURE_TOOLBAR = 'domains/mechanical/FeatureContextToolbar.tsx';
const TREE = 'domains/mechanical/MechanicalTree.tsx';
const DIALOG = 'domains/ui/CommandManagerCustomizeDialog.tsx';
const SELECTION_MODEL = 'domains/mechanical/selection-context-toolbar.ts';
const SELECTION_CSS = 'domains/mechanical/selection-breadcrumbs.css';
const QUICK_CONFIGURATIONS = 'domains/mechanical/SelectionQuickConfigurations.tsx';
const QUICK_CONFIGURATIONS_MODEL = 'domains/mechanical/selection-quick-configurations.ts';
const QUICK_CONFIGURATIONS_CSS = 'domains/mechanical/mechanical-selection-quick-configurations.css';
const QUICK_MATES = 'domains/mechanical/SelectionQuickMates.tsx';
const QUICK_MATES_MODEL = 'domains/mechanical/selection-quick-mates.ts';
const QUICK_MATES_CSS = 'domains/mechanical/mechanical-selection-quick-mates.css';
const FEATURE_CSS = 'domains/mechanical/mechanical-manager.css';
const DIALOG_CSS = 'domains/ui/commandmanager-customize.css';
const SYNC = 'domains/mechanical/ContextToolbarStorageSync.tsx';
const WORKSPACE = 'components/Workspace.tsx';
const GATE = 'domains/mechanical/selection-toolbar-gate.ts';
const SHELL_CHROME = 'shell/ShellChrome.tsx';
const CONTEXT_MENU = 'components/ContextMenu.tsx';

beforeEach(() => resetContextToolbar());
afterEach(() => resetContextToolbar());

function physicalLines(text) {
  return text.endsWith('\n') ? text.slice(0, -1).split('\n').length : text.split('\n').length;
}

function stripComments(source) {
  return source
    .replace(/\/\*[\s\S]*?\*\//g, '')
    .replace(/^\s*\/\/.*$/gm, '');
}

function selectorsOf(css) {
  return css
    .replace(/\/\*[\s\S]*?\*\//g, '')
    .split('}')
    .map(block => block.split('{')[0].trim())
    .filter(Boolean);
}

test('the store defaults to show, publishes immutable snapshots and stays silent on repeats', () => {
  const initial = contextToolbarSnapshot();
  assert.deepEqual(
    initial,
    { showOnSelection: true, showQuickConfigurations: true, showInShortcutMenu: true, showQuickMates: true, showFlipAlignmentLockRotation: true },
    'the default shows both context toolbars, the quick configurations and quick mates controls and the shortcut-menu toolbar',
  );
  assert.deepEqual(
    Object.keys(initial),
    ['showOnSelection', 'showQuickConfigurations', 'showInShortcutMenu', 'showQuickMates', 'showFlipAlignmentLockRotation'],
    'the snapshot is exactly five booleans',
  );
  assert.equal(Object.isFrozen(initial), true, 'the default snapshot is frozen');
  assert.equal(contextToolbarSnapshot(), initial, 'the snapshot reference is stable');

  let calls = 0;
  const unsubscribe = subscribeContextToolbar(() => { calls += 1; });

  setShowOnSelection(true);
  assert.equal(calls, 0, 'setting the current state publishes nothing');
  assert.equal(contextToolbarSnapshot(), initial, 'no-op keeps the same reference');

  setShowOnSelection(false);
  assert.equal(calls, 1, 'hiding publishes once');
  const hidden = contextToolbarSnapshot();
  assert.equal(hidden.showOnSelection, false, 'false hides both toolbars');
  assert.equal(hidden.showQuickConfigurations, true, 'hiding both toolbars preserves quick configurations');
  assert.equal(Object.isFrozen(hidden), true, 'a published snapshot is frozen');
  assert.notEqual(hidden, initial, 'a change publishes a new snapshot');
  assert.equal(initial.showOnSelection, true, 'the previous snapshot is unchanged');
  assert.equal(contextToolbarSnapshot(), hidden, 'the hidden reference is stable');

  setShowOnSelection(false);
  assert.equal(calls, 1, 'repeating false publishes nothing');

  setShowOnSelection(true);
  assert.equal(calls, 2, 'restoring publishes once');
  assert.equal(contextToolbarSnapshot().showOnSelection, true, 'true restores both toolbars');
  assert.equal(Object.isFrozen(contextToolbarSnapshot()), true);

  setShowQuickConfigurations(false);
  assert.equal(calls, 3, 'hiding quick configurations publishes once');
  const noQuick = contextToolbarSnapshot();
  assert.equal(noQuick.showOnSelection, true, 'hiding quick configurations preserves show on selection');
  assert.equal(noQuick.showQuickConfigurations, false, 'false hides the quick configurations control');
  assert.equal(Object.isFrozen(noQuick), true, 'a published snapshot is frozen');
  assert.notEqual(noQuick, initial, 'a change publishes a new snapshot');
  setShowQuickConfigurations(false);
  assert.equal(calls, 3, 'repeating false publishes nothing');
  setShowOnSelection(false);
  assert.equal(calls, 4, 'hiding the toolbars preserves the hidden quick configurations');
  assert.equal(contextToolbarSnapshot().showQuickConfigurations, false);
  setShowOnSelection(true);
  assert.equal(calls, 5, 'restoring the toolbars preserves the hidden quick configurations');
  assert.equal(contextToolbarSnapshot().showQuickConfigurations, false);
  setShowQuickConfigurations(true);
  assert.equal(calls, 6, 'restoring quick configurations publishes once');
  assert.equal(contextToolbarSnapshot().showQuickConfigurations, true);
  assert.equal(contextToolbarSnapshot().showOnSelection, true, 'the two preferences stay independent');

  setShowQuickMates(false);
  assert.equal(calls, 7, 'hiding quick mates publishes once');
  assert.equal(contextToolbarSnapshot().showQuickMates, false);
  assert.equal(contextToolbarSnapshot().showOnSelection, true, 'it is independent of show on selection');
  assert.equal(contextToolbarSnapshot().showQuickConfigurations, true, 'it is independent of quick configurations');
  assert.equal(contextToolbarSnapshot().showInShortcutMenu, true, 'it is independent of the shortcut-menu toolbar');
  setShowQuickMates(false);
  assert.equal(calls, 7, 'repeating the quick mates preference publishes nothing');
  setShowQuickMates(true);
  assert.equal(calls, 8, 'restoring the quick mates control publishes once');

  setShowFlipAlignmentLockRotation(false);
  assert.equal(calls, 9, 'hiding the quick-mate follow-ups publishes once');
  assert.equal(contextToolbarSnapshot().showFlipAlignmentLockRotation, false);
  assert.equal(contextToolbarSnapshot().showOnSelection, true, 'it is independent of show on selection');
  assert.equal(contextToolbarSnapshot().showQuickConfigurations, true, 'it is independent of quick configurations');
  assert.equal(contextToolbarSnapshot().showQuickMates, true, 'it is independent of the quick mates control');
  assert.equal(contextToolbarSnapshot().showInShortcutMenu, true, 'it is independent of the shortcut-menu toolbar');
  setShowFlipAlignmentLockRotation(false);
  assert.equal(calls, 9, 'repeating the follow-up preference publishes nothing');
  setShowFlipAlignmentLockRotation(true);
  assert.equal(calls, 10, 'restoring the follow-up buttons publishes once');

  setShowInShortcutMenu(false);
  assert.equal(calls, 11, 'hiding the shortcut-menu toolbar publishes once');
  assert.equal(contextToolbarSnapshot().showInShortcutMenu, false);
  assert.equal(contextToolbarSnapshot().showOnSelection, true, 'it is independent of show on selection');
  assert.equal(contextToolbarSnapshot().showQuickConfigurations, true, 'it is independent of quick configurations');
  setShowInShortcutMenu(false);
  assert.equal(calls, 11, 'repeating the shortcut-menu preference publishes nothing');
  setShowInShortcutMenu(true);
  assert.equal(calls, 12, 'restoring the shortcut-menu toolbar publishes once');

  unsubscribe();
  setShowOnSelection(false);
  assert.equal(calls, 12, 'an unsubscribed listener is never called');

  let resetCalls = 0;
  const second = subscribeContextToolbar(() => { resetCalls += 1; });
  resetContextToolbar();
  assert.equal(contextToolbarSnapshot().showOnSelection, true, 'reset returns to the default');
  assert.equal(contextToolbarSnapshot().showQuickConfigurations, true);
  assert.equal(contextToolbarSnapshot().showInShortcutMenu, true, 'reset restores the shortcut-menu preference');
  assert.equal(contextToolbarSnapshot().showQuickMates, true, 'reset restores the quick mates preference');
  assert.equal(contextToolbarSnapshot().showFlipAlignmentLockRotation, true, 'reset restores the follow-up preference');
  assert.equal(resetCalls, 1, 'reset from false publishes once');
  resetContextToolbar();
  assert.equal(resetCalls, 1, 'reset at the default publishes nothing');

  setShowQuickConfigurations(false);
  assert.equal(resetCalls, 2, 'hiding quick configurations publishes once');
  setShowOnSelection(false);
  assert.equal(resetCalls, 3, 'hiding the toolbars publishes once');
  setShowFlipAlignmentLockRotation(false);
  assert.equal(resetCalls, 4, 'hiding the follow-up buttons publishes once');
  resetContextToolbar();
  assert.equal(contextToolbarSnapshot().showOnSelection, true, 'reset restores show on selection');
  assert.equal(contextToolbarSnapshot().showQuickConfigurations, true, 'reset restores quick configurations');
  assert.equal(contextToolbarSnapshot().showFlipAlignmentLockRotation, true, 'reset restores the follow-up preference');
  assert.equal(resetCalls, 5, 'reset from the non-defaults publishes once');
  resetContextToolbar();
  assert.equal(resetCalls, 5, 'reset at the defaults publishes nothing');
  second();
});

test('the store touches only its single versioned storage key and no DOM, IPC, command or React', async () => {
  const store = stripComments(await readModule(STORE));
  for (const name of [
    'contextToolbarSnapshot',
    'subscribeContextToolbar',
    'setShowOnSelection',
    'setShowQuickConfigurations',
    'setShowQuickMates',
    'setShowFlipAlignmentLockRotation',
    'resetContextToolbar',
    'ContextToolbarSnapshot',
    'setShowInShortcutMenu',
  ]) {
    assert.ok(
      store.includes(`export function ${name}`) || store.includes(`export interface ${name}`),
      `exports ${name}`,
    );
  }
  for (const banned of [
    '@tauri-apps', 'sessionStorage', 'indexedDB', 'fetch(', 'XMLHttpRequest',
    'invoke(', 'queueCadCommand', 'runCommand', 'cad_command', "'cad_", 'createPortal',
    'React', 'useState', 'useEffect', 'useSyncExternalStore', 'document', 'window',
  ]) {
    assert.equal(store.includes(banned), false, `the store must not use ${banned}`);
  }
  assert.equal(
    store.split('localStorage').length - 1,
    1,
    'the store reads the host localStorage getter exactly once (inside a try/catch)',
  );
  assert.equal(
    store.split('yacr.mechanical.contextToolbar').length - 1,
    1,
    'the store names exactly one persisted key',
  );
  assert.equal(store.includes('CONTEXT_TOOLBAR_STORAGE_VERSION = 1'), true);
  for (const access of ['storage.getItem(', 'storage.setItem(', 'storage.removeItem(']) {
    assert.equal(store.split(access).length - 1, 1, `the store has one ${access.trim()} call site`);
  }
  assert.match(store, /showOnSelection:\s*boolean/);
  assert.match(store, /showQuickConfigurations:\s*boolean/);
  assert.match(store, /showInShortcutMenu:\s*boolean/);
  assert.match(store, /showQuickMates:\s*boolean/);
  assert.match(store, /showFlipAlignmentLockRotation:\s*boolean/);
  assert.equal(/\b(t|invoke)\s*\(/.test(store), false, 'the store does not translate or call out');
});

test('SelectionContextToolbar hides on showOnSelection=false while the breadcrumbs trail stays', async () => {
  const [toolbar, breadcrumbs] = await Promise.all([
    readModule(SELECTION_TOOLBAR),
    readModule(BREADCRUMBS),
  ]);

  assert.ok(toolbar.includes("import { useSyncExternalStore } from 'react';"));
  assert.ok(toolbar.includes("from './context-toolbar-store.ts';"));
  assert.ok(toolbar.includes('subscribeContextToolbar,'));
  assert.ok(toolbar.includes('contextToolbarSnapshot,'));
  assert.match(
    toolbar,
    /useSyncExternalStore\(\s*subscribeContextToolbar,\s*contextToolbarSnapshot,\s*contextToolbarSnapshot,?\s*\)/,
    'reads the session store with a stable default snapshot',
  );

  // Both gates are unconditional hooks followed by early returns: the
  // preference can hide the row but never the breadcrumbs gate itself.
  const hookAt = toolbar.indexOf('useSyncExternalStore(');
  const activeGate = toolbar.indexOf('if (!active) return null;');
  const preferenceGate = toolbar.indexOf('if (!showOnSelection) return null;');
  const shortcutGate = toolbar.indexOf('if (!showInShortcutMenu) return null;');
  assert.ok(hookAt > 0, 'the store hook is present');
  assert.ok(activeGate > hookAt, 'hooks run before the active gate');
  assert.ok(preferenceGate > activeGate, 'the preference gate follows the active gate');
  assert.ok(shortcutGate > activeGate, 'the shortcut-menu preference gate follows the active gate');
  assert.ok(toolbar.indexOf('useI18n()') < hookAt, 'hooks stay unconditional');
  assert.ok(toolbar.indexOf('useShell()') < hookAt, 'hooks stay unconditional');
  assert.equal(
    toolbar.split('return null;').length - 1,
    3,
    'only the active gate and the two surface preference gates return null',
  );
  assert.ok(toolbar.includes('role="toolbar"'));
  assert.ok(toolbar.includes('aria-label={t(\'mechanical.selection_toolbar.label\')}'));
  assert.ok(
    toolbar.includes("readonly surface?: 'breadcrumbs' | 'shortcut-menu';"),
    'the same toolbar exposes the two surface gates',
  );
  assert.ok(
    toolbar.includes("if (surface === 'shortcut-menu') {"),
    'the shortcut-menu surface honors showInShortcutMenu instead of showOnSelection',
  );

  // Breadcrumbs keep their own gate, trail and toolbar mount: hiding the
  // toolbar never hides the trail and never adds a second preference gate.
  assert.equal(breadcrumbs.includes('context-toolbar-store'), false, 'breadcrumbs do not read the preference');
  assert.equal(breadcrumbs.includes('showOnSelection'), false, 'breadcrumbs have no second preference gate');
  assert.ok(breadcrumbs.includes('data-selection-breadcrumbs=""'));
  assert.ok(breadcrumbs.includes('<ol className="sw-breadcrumbs__trail">'));
  assert.ok(breadcrumbs.includes('<SelectionContextToolbar active={active} />'));
  assert.ok(breadcrumbs.includes("aria-label={t('mechanical.breadcrumbs.label')}"));
  assert.ok(breadcrumbs.includes('if (!active || trail === null) return null;'));
  assert.ok(
    breadcrumbs.indexOf('<nav') < breadcrumbs.indexOf('<SelectionContextToolbar active={active} />'),
    'the toolbar still mounts inside the breadcrumbs nav',
  );
  // The real Quick Configurations control is mounted by the toolbar after the
  // seven model rows; the preference still gates the whole row unchanged.
  assert.ok(
    toolbar.includes(
      "import { SelectionQuickConfigurations } from './SelectionQuickConfigurations.tsx';",
    ),
  );
  assert.equal(toolbar.split('<SelectionQuickConfigurations').length - 1, 1);
  assert.ok(!toolbar.includes('PARAM_LIST_COMMAND'), 'the toolbar itself owns no host read');
});

test('FeatureContextToolbar combines the menu gate with showOnSelection and cleans up', async () => {
  const [toolbar, tree] = await Promise.all([
    readModule(FEATURE_TOOLBAR),
    readModule(TREE),
  ]);

  assert.ok(toolbar.includes('useSyncExternalStore'));
  assert.ok(toolbar.includes("from './context-toolbar-store.ts';"));
  assert.match(
    toolbar,
    /useSyncExternalStore\(\s*subscribeContextToolbar,\s*contextToolbarSnapshot,\s*contextToolbarSnapshot,?\s*\)/,
    'reads the session store with a stable default snapshot',
  );
  assert.ok(toolbar.includes('hidden: hiddenByMenu,'), 'the menu gate is renamed, not dropped');
  assert.ok(
    toolbar.includes('const hidden = hiddenByMenu || !showOnSelection;'),
    'menu/rollback state and the preference share one gate',
  );
  const hookAt = toolbar.indexOf('useSyncExternalStore(');
  const firstReturn = toolbar.indexOf('return null;');
  assert.ok(hookAt > 0 && firstReturn > hookAt, 'the store hook runs before any early return');

  // The shared gate drives measurement, listeners, placement and rendering, so
  // hiding via the preference removes the listeners and the portal just like
  // hiding via an open menu does.
  assert.ok(toolbar.includes('if (hidden) return undefined;'));
  assert.ok(toolbar.includes("window.addEventListener('resize', onViewportChange);"));
  assert.ok(toolbar.includes("window.addEventListener('scroll', onViewportChange, true);"));
  assert.ok(toolbar.includes("window.removeEventListener('resize', onViewportChange);"));
  assert.ok(toolbar.includes("window.removeEventListener('scroll', onViewportChange, true);"));
  assert.match(toolbar, /return \(\) => \{\s*window\.removeEventListener\('resize'/);
  assert.ok(toolbar.includes('if (hidden || anchor === null || typeof document === \'undefined\') return null;'));
  assert.ok(toolbar.includes('return createPortal('));
  assert.ok(toolbar.includes('data-feature-context-toolbar=""'));

  // Tree selection, right-click menu, More menu and the six real items remain.
  assert.ok(tree.includes('hidden={menu !== null || barMenu !== null || pendingDelete !== null}'));
  assert.ok(tree.includes('menu={buildFeatureMenu(menu.row)}'));
  assert.ok(tree.includes('onRun={item => { void runFeatureMenu(item); }}'));
  assert.ok(tree.includes('onMore={openFeatureMenuFromToolbar}'));
  assert.ok(tree.includes('{selectedFeatureRow !== null && selectedKey !== null ? ('));
  assert.ok(toolbar.includes('const items = featureToolbarItems(row);'));
  assert.ok(toolbar.includes('onMore(row, { x: rect.left, y: rect.bottom });'));
});

test('CommandManagerCustomizeDialog adds two real Context Toolbar checkboxes wired to the store', async () => {
  const source = await readModule(DIALOG);

  assert.ok(source.includes("from '../mechanical/context-toolbar-store.ts';"));
  assert.ok(source.includes('contextToolbarSnapshot,'));
  assert.ok(source.includes('subscribeContextToolbar,'));
  assert.ok(source.includes('setShowOnSelection,'));
  assert.ok(source.includes('setShowQuickConfigurations,'), 'the second Context Toolbar checkbox writes the store');
  assert.ok(source.includes('setShowQuickMates,'), 'the quick mates Context Toolbar checkbox writes the store');
  assert.ok(
    source.includes('setShowFlipAlignmentLockRotation,'),
    'the quick-mate follow-up Context Toolbar checkbox writes the store',
  );
  assert.ok(source.includes('setShowInShortcutMenu,'), 'the third Context Toolbar checkbox writes the store');
  assert.ok(source.includes('resetContextToolbar,'), 'the Toolbars reset reuses the store reset');
  assert.match(
    source,
    /const contextToolbar = useSyncExternalStore\(\s*subscribeContextToolbar,\s*contextToolbarSnapshot,\s*contextToolbarSnapshot,\s*\);/,
  );
  assert.ok(source.includes('aria-labelledby="cm-customize-context-toolbar-title"'));
  assert.ok(source.includes("t('mechanical.context_toolbar.section')"));
  assert.ok(source.includes('<h3 id="cm-customize-context-toolbar-title">{t(\'mechanical.context_toolbar.section\')}</h3>'));
  assert.ok(source.includes("t('mechanical.context_toolbar.show_on_selection')"));
  assert.ok(source.includes('checked={contextToolbar.showOnSelection}'));
  assert.ok(
    source.includes('onChange={event => setShowOnSelection(event.target.checked)}'),
    'the checkbox writes the checked value to the one store',
  );
  assert.ok(source.includes("t('mechanical.context_toolbar.show_quick_configurations')"));
  assert.ok(source.includes('checked={contextToolbar.showQuickConfigurations}'));
  assert.ok(
    source.includes('onChange={event => setShowQuickConfigurations(event.target.checked)}'),
    'the quick configurations checkbox writes the checked value to the same store',
  );
  assert.ok(source.includes("t('mechanical.context_toolbar.show_quick_mates')"));
  assert.ok(source.includes('checked={contextToolbar.showQuickMates}'));
  assert.ok(
    source.includes('onChange={event => setShowQuickMates(event.target.checked)}'),
    'the quick mates checkbox writes the checked value to the same store',
  );
  assert.ok(source.includes("t('mechanical.context_toolbar.show_flip_alignment_lock_rotation')"));
  assert.ok(source.includes('checked={contextToolbar.showFlipAlignmentLockRotation}'));
  assert.ok(
    source.includes('onChange={event => setShowFlipAlignmentLockRotation(event.target.checked)}'),
    'the quick-mate follow-up checkbox writes the checked value to the same store',
  );
  assert.ok(source.includes("t('mechanical.context_toolbar.show_in_shortcut_menu')"));
  assert.ok(source.includes('checked={contextToolbar.showInShortcutMenu}'));
  assert.ok(
    source.includes('onChange={event => setShowInShortcutMenu(event.target.checked)}'),
    'the shortcut-menu checkbox writes the checked value to the same store',
  );
  assert.match(
    source,
    /const toolbarsAtDefaults = contextToolbar\.showOnSelection\s*&& contextToolbar\.showQuickConfigurations\s*&& contextToolbar\.showQuickMates\s*&& contextToolbar\.showFlipAlignmentLockRotation\s*&& contextToolbar\.showInShortcutMenu\s*&& shell\.toolbarVisible\s*&& qatLocation\.location === 'menuBar';/,
    'Reset to Defaults is disabled only when all five Context Toolbar preferences and the QAT visibility/location are at their defaults',
  );
  assert.ok(
    source.includes('resetContextToolbar();'),
    'Reset to Defaults restores both real Context Toolbar preferences',
  );
  assert.ok(
    source.includes('onClick={resetToolbarsToDefaults}'),
    'the reset button is wired to the real handler, not a toast',
  );
  assert.equal(
    source.split("t('mechanical.context_toolbar.show_on_selection')").length - 1,
    1,
    'exactly one selection-context-toolbar option',
  );
  assert.equal(
    source.split("t('mechanical.context_toolbar.show_quick_configurations')").length - 1,
    1,
    'exactly one show-quick-configurations option',
  );
  assert.equal(
    source.split("t('mechanical.context_toolbar.show_quick_mates')").length - 1,
    1,
    'exactly one show-quick-mates option',
  );
  assert.equal(
    source.split("t('mechanical.context_toolbar.show_flip_alignment_lock_rotation')").length - 1,
    1,
    'exactly one show-flip-alignment-and-lock-rotation option',
  );
  assert.equal(
    source.split("t('mechanical.context_toolbar.show_in_shortcut_menu')").length - 1,
    1,
    'exactly one show-in-shortcut-menu option',
  );
  assert.equal(
    source.split('mechanical.context_toolbar.section').length - 1,
    1,
    'exactly one Context Toolbar section',
  );

  const commandManagerStart = source.indexOf("{activeTab === 'commandmanager' ? (");
  const commandsStart = source.indexOf("{activeTab === 'commands' ? (");
  const toolbarsStart = source.indexOf("{activeTab === 'toolbars' ? (");
  const contextSectionAt = source.indexOf('cm-customize-context-toolbar-title');
  assert.ok(commandManagerStart >= 0 && commandsStart > commandManagerStart, 'the CommandManager page stays');
  assert.ok(toolbarsStart > commandsStart, 'the Toolbars page follows Commands');
  assert.ok(contextSectionAt > toolbarsStart, 'the Context Toolbar section moved to the Toolbars page');
  assert.equal(
    source.slice(commandManagerStart, commandsStart).includes('contextToolbar'),
    false,
    'the CommandManager page no longer duplicates the context toolbar option',
  );
  assert.ok(source.includes("{ id: 'toolbars', labelKey: 'ribbon.customize_toolbars_tab' }"));
  assert.ok(source.includes('checked={shell.toolbarVisible}'), 'the Quick Access Toolbar checkbox mirrors the shell');
  assert.ok(source.includes('disabled={shell.viewerMode}'), 'viewer mode disables the Quick Access Toolbar checkbox');
  assert.ok(source.includes("t('draw.kind.toolbar')"), 'the Quick Access Toolbar label reuses the existing key');

  // Existing tabs, options, close, Escape, backdrop and focus behavior stay.
  assert.ok(source.includes('const realTabs = useMemo(() => orderedRibbonTabs(tabs, snapshot.order), [tabs, snapshot.order]);'));
  assert.ok(source.includes('checked={snapshot.largeButtonsWithText}'));
  assert.ok(source.includes('checked={snapshot.enabled}'));
  assert.ok(source.includes('onClick={() => { resetRibbonDisplayState(); resetCustomTabs(); }}'));
  assert.ok(source.includes('onPointerDown={event => { if (event.target === event.currentTarget) onClose(); }}'));
  assert.ok(source.includes("if (event.key !== 'Escape' || event.isComposing) return;"));
  assert.ok(source.includes("window.addEventListener('keydown', onKeyDown, true);"));
  assert.ok(source.includes("window.removeEventListener('keydown', onKeyDown, true);"));
  assert.ok(source.includes('previousFocus.current = document.activeElement;'));
  assert.ok(source.includes('onClick={onClose}'));
  assert.ok(source.includes("return createPortal("));
});

test('both catalogs carry exactly the context toolbar keys with the requested values', () => {
  assert.deepEqual(Object.keys(zh).sort(), Object.keys(en).sort(), 'both catalogs keep the same key set');
  assert.equal(zh['mechanical.context_toolbar.section'], '上下文工具栏');
  assert.equal(en['mechanical.context_toolbar.section'], 'Context Toolbar');
  assert.equal(zh['mechanical.context_toolbar.show_on_selection'], '在选择时显示上下文工具栏');
  assert.equal(en['mechanical.context_toolbar.show_on_selection'], 'Show context toolbar on selection');
  assert.equal(zh['mechanical.context_toolbar.show_quick_configurations'], '显示快速配置');
  assert.equal(en['mechanical.context_toolbar.show_quick_configurations'], 'Show quick configurations');
  assert.equal(zh['mechanical.context_toolbar.quick_mates'], '快速配合');
  assert.equal(en['mechanical.context_toolbar.quick_mates'], 'Quick Mates');
  assert.equal(zh['mechanical.context_toolbar.show_quick_mates'], '显示快速配合');
  assert.equal(en['mechanical.context_toolbar.show_quick_mates'], 'Show quick mates');
  assert.equal(zh['mechanical.context_toolbar.show_flip_alignment_lock_rotation'], '快速配合后显示翻转对齐和锁定旋转');
  assert.equal(en['mechanical.context_toolbar.show_flip_alignment_lock_rotation'], 'Show flip alignment and lock rotation after quick mates');
  assert.equal(zh['mechanical.context_toolbar.flip_alignment'], '翻转对齐');
  assert.equal(en['mechanical.context_toolbar.flip_alignment'], 'Flip Alignment');
  assert.equal(zh['mechanical.context_toolbar.lock_rotation'], '锁定旋转');
  assert.equal(en['mechanical.context_toolbar.lock_rotation'], 'Lock Rotation');
  assert.equal(zh['mechanical.context_toolbar.show_in_shortcut_menu'], '在快捷菜单中显示');
  assert.equal(en['mechanical.context_toolbar.show_in_shortcut_menu'], 'Show in shortcut menu');

  for (const catalog of [zh, en]) {
    assert.deepEqual(
      Object.keys(catalog).filter(name => name.startsWith('mechanical.context_toolbar.')).sort(),
      [
        'mechanical.context_toolbar.flip_alignment',
        'mechanical.context_toolbar.lock_rotation',
        'mechanical.context_toolbar.more',
        'mechanical.context_toolbar.quick_configurations',
        'mechanical.context_toolbar.quick_mates',
        'mechanical.context_toolbar.section',
        'mechanical.context_toolbar.show_flip_alignment_lock_rotation',
        'mechanical.context_toolbar.show_in_shortcut_menu',
        'mechanical.context_toolbar.show_on_selection',
        'mechanical.context_toolbar.show_quick_configurations',
        'mechanical.context_toolbar.show_quick_mates',
      ],
      'the quick configurations and quick mates options are the real entries; no other fabricated options were added',
    );
    for (const name of [
      'section',
      'show_in_shortcut_menu',
      'show_on_selection',
      'show_quick_configurations',
      'show_quick_mates',
      'show_flip_alignment_lock_rotation',
      'flip_alignment',
      'lock_rotation',
      'quick_configurations',
      'quick_mates',
    ]) {
      const value = catalog[`mechanical.context_toolbar.${name}`];
      assert.equal(typeof value, 'string');
      assert.ok(value.trim().length > 0);
    }
  }
});

test('SelectionQuickConfigurations honors showQuickConfigurations and keeps its hook order', async () => {
  const source = await readModule(QUICK_CONFIGURATIONS);
  assert.ok(source.includes("from './context-toolbar-store.ts';"));
  assert.match(
    source,
    /useSyncExternalStore\(\s*subscribeContextToolbar,\s*contextToolbarSnapshot,\s*contextToolbarSnapshot,?\s*\)/,
    'reads the shared session store with a stable default snapshot',
  );
  assert.ok(
    source.includes('const { showQuickConfigurations } = useSyncExternalStore('),
    'the control reads the quick configurations preference',
  );
  assert.ok(
    source.includes('if (!showQuickConfigurations) {'),
    'the data effect gates the host read while hidden',
  );
  assert.ok(source.includes('if (!showQuickConfigurations) return null;'), 'hidden means no button or menu');
  const gateAt = source.indexOf('if (!showQuickConfigurations) return null;');
  assert.ok(gateAt > source.indexOf('useEffect('), 'the data effect hook runs before the bailout');
  assert.ok(gateAt > source.lastIndexOf('useLayoutEffect('), 'the layout effect hook runs before the bailout');
  assert.ok(gateAt > source.lastIndexOf('useEffect('), 'every effect hook runs before the bailout');
  assert.ok(
    source.includes('}, [documentLabel, commandCount, showQuickConfigurations]);'),
    'the data effect re-reads when the preference is restored',
  );
});

test('SelectionQuickMates honors showQuickMates and keeps its hook order', async () => {
  const source = await readModule(QUICK_MATES);
  assert.ok(source.includes("from './context-toolbar-store.ts';"));
  assert.match(
    source,
    /useSyncExternalStore\(\s*subscribeContextToolbar,\s*contextToolbarSnapshot,\s*contextToolbarSnapshot,?\s*\)/,
    'reads the shared session store with a stable default snapshot',
  );
  assert.ok(
    source.includes('const { showQuickMates } = useSyncExternalStore('),
    'the control reads the quick mates preference',
  );
  assert.ok(
    source.includes('selectShowFlipAlignmentLockRotation'),
    'the control subscribes to the follow-up preference through the shared store',
  );
  assert.ok(
    source.includes('quickMateFollowUps(followUp.kind)'),
    'the follow-up buttons come from the shared quick-mate options model',
  );
  assert.ok(
    source.includes('if (!showQuickMates) {'),
    'the hidden branch closes any open menu',
  );
  assert.ok(source.includes('if (!showQuickMates) return null;'), 'hidden means no button or menu');
  const gateAt = source.indexOf('if (!showQuickMates) return null;');
  assert.ok(gateAt > source.indexOf('useEffect('), 'the menu-closing effect runs before the bailout');
  assert.ok(gateAt > source.lastIndexOf('useLayoutEffect('), 'the layout effect hook runs before the bailout');
  assert.ok(gateAt > source.lastIndexOf('useEffect('), 'every effect hook runs before the bailout');
});

test('the touched modules add no command, IPC or network path; only the store persists its key', async () => {
  const store = stripComments(await readModule(STORE));
  const selectionToolbar = stripComments(await readModule(SELECTION_TOOLBAR));
  const featureToolbar = stripComments(await readModule(FEATURE_TOOLBAR));
  const dialog = stripComments(await readModule(DIALOG));
  const selectionModel = stripComments(await readModule(SELECTION_MODEL));
  const quickConfigurations = stripComments(await readModule(QUICK_CONFIGURATIONS));
  const quickMates = stripComments(await readModule(QUICK_MATES));
  const quickMatesModel = stripComments(await readModule(QUICK_MATES_MODEL));
  const sync = stripComments(await readModule(SYNC));
  const workspace = stripComments(await readModule(WORKSPACE));
  const gate = stripComments(await readModule(GATE));
  const shellChrome = stripComments(await readModule(SHELL_CHROME));
  const contextMenu = stripComments(await readModule(CONTEXT_MENU));

  for (const [name, source] of [
    ['store', store],
    ['SelectionContextToolbar', selectionToolbar],
    ['FeatureContextToolbar', featureToolbar],
    ['CommandManagerCustomizeDialog', dialog],
    ['selection-context-toolbar', selectionModel],
    ['SelectionQuickConfigurations', quickConfigurations],
    ['SelectionQuickMates', quickMates],
    ['selection-quick-mates', quickMatesModel],
    ['ContextToolbarStorageSync', sync],
    ['Workspace', workspace],
    ['selection-toolbar-gate', gate],
    ['ShellChrome', shellChrome],
    ['ContextMenu', contextMenu],
  ]) {
    for (const banned of ['@tauri-apps', 'sessionStorage', 'indexedDB', 'fetch(', 'XMLHttpRequest', "'cad_"]) {
      assert.equal(source.includes(banned), false, `${name} must not add ${banned}`);
    }
    if (name !== 'store') assert.equal(source.includes('localStorage'), false, `${name} must not read storage`);
  }
  assert.equal(
    store.split('localStorage').length - 1,
    1,
    'the shared store is the only localStorage reader, and it reads only the host getter once',
  );
  assert.equal(store.includes('invoke('), false);
  assert.equal(store.includes('runCommand'), false);
  assert.equal(store.includes('queueCadCommand'), false);
  for (const banned of ['invoke(', 'queueCadCommand', 'runCommand', 'cad_command']) {
    assert.equal(featureToolbar.includes(banned), false, `must not add ${banned}`);
  }
  for (const banned of ['invoke(', 'queueCadCommand', 'cad_command']) {
    assert.equal(dialog.includes(banned), false, `must not add ${banned}`);
  }
  for (const banned of ['localStorage', 'sessionStorage', 'indexedDB', 'fetch(', 'invoke(', 'queueCadCommand', 'cad_command']) {
    assert.equal(sync.includes(banned), false, `ContextToolbarStorageSync must not add ${banned}`);
  }
  assert.equal(sync.includes('yacr.mechanical.contextToolbar'), false, 'the sync reuses the store key constant');
  assert.ok(
    sync.includes("window.addEventListener('storage', onStorage);"),
    'the sync owns the mounted-only storage listener',
  );
  assert.ok(
    sync.includes("window.removeEventListener('storage', onStorage)"),
    'the sync removes the storage listener on unmount',
  );
  assert.ok(
    workspace.includes('<ContextToolbarStorageSync />'),
    'Workspace mounts the always-present sync component',
  );
  assert.ok(
    dialog.includes('shell.runCommand(entry.command)'),
    'the Customize dialog dispatches only through the shared command funnel',
  );
  assert.equal(
    [...dialog.matchAll(/runCommand\(/g)].length,
    3,
    'the dialog dispatches the Commands Run, the Quick Access Toolbar toggle and Reset to Defaults',
  );
  assert.ok(
    dialog.includes("shell.runCommand(shell.toolbarVisible ? '-TOOLBAR HIDE' : 'TOOLBAR')"),
    'the Quick Access Toolbar toggle reuses the real TOOLBAR command pair',
  );
  assert.equal(
    /[A-Za-z0-9_]runCommand/.test(dialog),
    false,
    'no second runCommand helper is introduced',
  );
  // The selection toolbar's only dispatch is the pre-existing shared shell
  // branch; the row model names only the six existing commands.
  assert.deepEqual(
    [...selectionModel.matchAll(/command:\s*'([^']+)'/g)].map(match => match[1]).sort(),
    ['ERASE', 'HIDEOBJECTS', 'ISOLATEOBJECTS', 'MATERIALS', 'UNISOLATEOBJECTS', 'ZOOM OBJECT'],
  );
  assert.ok(selectionToolbar.includes('shell.runCommand(entry.command)'));
  assert.ok(selectionToolbar.includes('shell.runAction(entry.action)'));
  // Quick Configurations has exactly one host read — the existing sanctioned
  // `cad_param_list` through the shared invoke seam — and no storage, second
  // IPC channel or new command vocabulary.
  assert.ok(quickConfigurations.includes('invoke(PARAM_LIST_COMMAND)'));
  assert.equal(quickConfigurations.split('invoke(').length - 1, 1);
  assert.ok(quickConfigurations.includes('shell.runCommand(command)'));
  assert.ok(quickConfigurations.includes('shell.canCommand(item.command)'));
  // Quick Mates dispatches the five existing mate commands and the existing
  // mates panel action, with no host read, storage or new command vocabulary.
  assert.deepEqual(
    [...quickMatesModel.matchAll(/command:\s*'([^']+)'/g)].map(match => match[1]).sort(),
    ['MATE COINCIDENT', 'MATE CONCENTRIC', 'MATE PARALLEL', 'MATE SYMMETRIC', 'MATE TANGENT'],
  );
  assert.ok(quickMatesModel.includes('action: SHELL_ACTIONS.assemblyMates'));
  assert.equal(quickMates.includes('invoke('), false, 'quick mates performs no host read');
  assert.ok(quickMates.includes('shell.runCommand(entry.command)'));
  assert.ok(quickMates.includes('shell.runAction(entry.action)'));
  assert.ok(quickMates.includes('quickMateEntryEnabled(entry, shell)'));
  assert.ok(quickMatesModel.includes('shell.canCommand(entry.command)'), 'command rows use the shared canCommand admission');
  assert.ok(!selectionToolbar.includes('PARAM_LIST_COMMAND'));
});

test('the touched stylesheets stay mechanical-scoped and the files stay under 1000 lines', async () => {
  const selectionSelectors = selectorsOf(await readModule(SELECTION_CSS));
  assert.ok(selectionSelectors.length > 0);
  for (const selector of selectionSelectors) {
    for (const part of selector.split(',')) {
      assert.ok(part.trim().startsWith(':root[data-domain="mechanical"]'), `unscoped selector: ${part.trim()}`);
      assert.ok(part.includes('.sw-breadcrumbs'), `not a breadcrumb selector: ${part.trim()}`);
    }
  }
  const featureSelectors = selectorsOf(await readModule(FEATURE_CSS));
  assert.ok(featureSelectors.length > 0);
  for (const selector of featureSelectors) {
    for (const part of selector.split(',')) {
      assert.ok(part.trim().startsWith(':root[data-domain="mechanical"]'), `unscoped selector: ${part.trim()}`);
    }
  }
  const dialogCss = stripComments(await readModule(DIALOG_CSS));
  const dialogSelectors = [...dialogCss.matchAll(/([^{}]+)\{/g)]
    .map(match => match[1].trim())
    .filter(selector => selector.includes('.cm-customize'));
  assert.ok(dialogSelectors.length > 0);
  for (const selector of dialogSelectors) {
    assert.ok(selector.startsWith(':root[data-domain="mechanical"]'), `unscoped selector: ${selector}`);
  }
  assert.ok(dialogCss.includes(':root[data-domain="mechanical"] .cm-customize__section'));
  assert.ok(dialogCss.includes(':root[data-domain="mechanical"] .cm-customize__check'));

  const quickMatesSelectors = selectorsOf(await readModule(QUICK_MATES_CSS));
  assert.ok(quickMatesSelectors.length > 0);
  for (const selector of quickMatesSelectors) {
    for (const part of selector.split(',')) {
      assert.ok(part.trim().startsWith(':root[data-domain="mechanical"]'), `unscoped selector: ${part.trim()}`);
      assert.ok(part.includes('.sw-breadcrumbs'), `not a breadcrumb selector: ${part.trim()}`);
    }
  }

  const files = [
    ['context-toolbar-store.ts', await readModule(STORE)],
    ['SelectionContextToolbar.tsx', await readModule(SELECTION_TOOLBAR)],
    ['SelectionBreadcrumbs.tsx', await readModule(BREADCRUMBS)],
    ['FeatureContextToolbar.tsx', await readModule(FEATURE_TOOLBAR)],
    ['MechanicalTree.tsx', await readModule(TREE)],
    ['CommandManagerCustomizeDialog.tsx', await readModule(DIALOG)],
    ['ContextToolbarStorageSync.tsx', await readModule(SYNC)],
    ['Workspace.tsx', await readModule(WORKSPACE)],
    ['selection-context-toolbar.ts', await readModule(SELECTION_MODEL)],
    ['SelectionQuickConfigurations.tsx', await readModule(QUICK_CONFIGURATIONS)],
    ['selection-quick-configurations.ts', await readModule(QUICK_CONFIGURATIONS_MODEL)],
    ['mechanical-selection-quick-configurations.css', await readModule(QUICK_CONFIGURATIONS_CSS)],
    ['SelectionQuickMates.tsx', await readModule(QUICK_MATES)],
    ['selection-quick-mates.ts', await readModule(QUICK_MATES_MODEL)],
    ['mechanical-selection-quick-mates.css', await readModule(QUICK_MATES_CSS)],
    ['selection-breadcrumbs.css', await readModule(SELECTION_CSS)],
    ['mechanical-manager.css', await readModule(FEATURE_CSS)],
    ['commandmanager-customize.css', await readModule(DIALOG_CSS)],
    ['selection-toolbar-gate.ts', await readModule(GATE)],
    ['ShellChrome.tsx', await readModule(SHELL_CHROME)],
    ['ContextMenu.tsx', await readModule(CONTEXT_MENU)],
    ['this suite', await readFile(new URL(import.meta.url), 'utf8')],
  ];
  for (const [name, text] of files) {
    const lines = physicalLines(text);
    assert.ok(lines > 0 && lines <= 1000, `${name} has ${lines} lines`);
  }
});
