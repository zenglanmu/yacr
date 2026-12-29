// Split out of `context-toolbar-preference.test.ts` (piece 2) to keep both files within the 500-line gate.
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
export { BREADCRUMBS, CONTEXT_MENU, DIALOG, DIALOG_CSS, FEATURE_CSS, FEATURE_TOOLBAR, GATE, QUICK_CONFIGURATIONS, QUICK_CONFIGURATIONS_CSS, QUICK_CONFIGURATIONS_MODEL, QUICK_MATES, QUICK_MATES_CSS, QUICK_MATES_MODEL, SELECTION_CSS, SELECTION_MODEL, SELECTION_TOOLBAR, SHELL_CHROME, STORE, SYNC, TREE, WORKSPACE, en, physicalLines, selectorsOf, stripComments, zh };
