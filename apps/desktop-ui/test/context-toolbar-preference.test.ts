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
import { BREADCRUMBS, CONTEXT_MENU, DIALOG, DIALOG_CSS, FEATURE_CSS, FEATURE_TOOLBAR, GATE, QUICK_CONFIGURATIONS, QUICK_CONFIGURATIONS_CSS, QUICK_CONFIGURATIONS_MODEL, QUICK_MATES, QUICK_MATES_CSS, QUICK_MATES_MODEL, SELECTION_CSS, SELECTION_MODEL, SELECTION_TOOLBAR, SHELL_CHROME, STORE, SYNC, TREE, WORKSPACE, en, physicalLines, selectorsOf, stripComments, zh } from "./store-defaults-show.ts";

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
