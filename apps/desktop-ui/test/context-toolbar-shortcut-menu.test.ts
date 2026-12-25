// Mechanical Context Toolbar option "Show in shortcut menu".
//
// The persisted preference and the dialog wiring are executed/checked in
// `context-toolbar-persist.test.ts` and `context-toolbar-preference.test.ts`.
// This suite covers the new surface: the shared CAD shortcut menu accepts an
// optional leading header, `ShellChrome` passes the same Selection Context
// Toolbar only when the preference is on and the real selection gate passes,
// and the shared menu's default no-leading DOM/ARIA/keyboard model stays intact.
// No new command, IPC channel, storage key or window listener is introduced.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { readCatalog, readCss, readModule } from './helpers.ts';

const STORE = 'domains/mechanical/context-toolbar-store.ts';
const SELECTION_TOOLBAR = 'domains/mechanical/SelectionContextToolbar.tsx';
const BREADCRUMBS = 'domains/mechanical/SelectionBreadcrumbs.tsx';
const GATE = 'domains/mechanical/selection-toolbar-gate.ts';
const SHELL_CHROME = 'shell/ShellChrome.tsx';
const CONTEXT_MENU = 'components/ContextMenu.tsx';
const QUICK_CONFIGURATIONS = 'domains/mechanical/SelectionQuickConfigurations.tsx';
const QUICK_MATES = 'domains/mechanical/SelectionQuickMates.tsx';
const DIALOG = 'domains/ui/CommandManagerCustomizeDialog.tsx';

function physicalLines(text) {
  return text.endsWith('\n') ? text.slice(0, -1).split('\n').length : text.split('\n').length;
}

function stripComments(source) {
  return source
    .replace(/\/\*[\s\S]*?\*\//g, '')
    .replace(/^\s*\/\/.*$/gm, '');
}

test('ShellChrome passes the shared SelectionContextToolbar as the shortcut-menu leading header only under the real gate', async () => {
  const [shellChrome, gate, toolbar, breadcrumbs] = await Promise.all([
    readModule(SHELL_CHROME),
    readModule(GATE),
    readModule(SELECTION_TOOLBAR),
    readModule(BREADCRUMBS),
  ]);
  const cleanShell = stripComments(shellChrome);

  assert.ok(
    cleanShell.includes("import { SelectionContextToolbar } from '../domains/mechanical/SelectionContextToolbar.tsx';"),
    'ShellChrome reuses the one selection toolbar component',
  );
  assert.ok(cleanShell.includes("from '../domains/mechanical/context-toolbar-store.ts';"));
  assert.ok(cleanShell.includes('contextToolbarSnapshot,'));
  assert.ok(cleanShell.includes('subscribeContextToolbar,'));
  assert.ok(cleanShell.includes("from '../domains/mechanical/selection-toolbar-gate.ts';"));
  assert.ok(
    cleanShell.includes(
      "import { selectionContextToolbarActive } from '../domains/mechanical/selection-toolbar-gate.ts';",
    ),
  );
  assert.match(
    cleanShell,
    /const contextToolbar = useSyncExternalStore\(\s*subscribeContextToolbar,\s*contextToolbarSnapshot,\s*contextToolbarSnapshot,?\s*\);/,
    'the shell subscribes to the shared preference store',
  );
  assert.ok(
    cleanShell.includes('const shortcutToolbarActive = contextToolbar.showInShortcutMenu')
      && cleanShell.includes('&& selectionContextToolbarActive(shell, manager.active);'),
    'the header requires both the new preference and the same live selection gate',
  );
  assert.ok(cleanShell.includes('leading={shortcutToolbarActive ? ('));
  assert.ok(cleanShell.includes('<SelectionContextToolbar active surface="shortcut-menu" />'));
  assert.ok(cleanShell.includes(') : undefined}'), 'no preference or no selection passes no header at all');
  assert.equal(
    (cleanShell.match(/<SelectionContextToolbar/g) ?? []).length,
    1,
    'one shortcut-menu mount, never a second copy of the commands',
  );
  const contextMenuAt = cleanShell.indexOf('<ContextMenu');
  const leadingAt = cleanShell.indexOf('leading={shortcutToolbarActive');
  const onRunAt = cleanShell.indexOf('onRun={item => {');
  assert.ok(contextMenuAt >= 0 && leadingAt > contextMenuAt && onRunAt > leadingAt, 'the header is passed to the one ContextMenu');
  assert.ok(cleanShell.includes("setContextMenu(null);"), 'menu dismissal still goes through the existing setter');
  assert.ok(cleanShell.includes('shell.runCommand(item.command)'), 'menu items still dispatch through the one funnel');

  // The gate is the breadcrumb toolbar gate moved into one shared pure helper.
  for (const token of [
    "renderedDomain(shell.status) === 'mechanical'",
    '!shell.mobile',
    '!shell.viewerMode',
    'shell.documentVisible',
    'documentLabel !== null',
    'selectionCount(selection) === 1',
    "const PROPERTIES_MANAGER = 'mechanical.properties';",
    'managerActive !== PROPERTIES_MANAGER',
    '!isAnnotationDimensionSelection(selection)',
  ]) {
    assert.ok(gate.includes(token), `the shared gate keeps ${token}`);
  }
  assert.ok(
    breadcrumbs.includes('selectionContextToolbarActive(shell, manager.active)'),
    'the breadcrumb toolbar uses the same shared gate',
  );
  assert.ok(toolbar.includes("readonly surface?: 'breadcrumbs' | 'shortcut-menu';"));
  assert.ok(toolbar.includes("if (surface === 'shortcut-menu') {"));
  assert.ok(toolbar.includes('if (!showInShortcutMenu) return null;'));
  assert.ok(toolbar.includes('if (!showOnSelection) return null;'));
  assert.ok(breadcrumbs.includes('<SelectionContextToolbar active={active} />'), 'the breadcrumb surface default stays unchanged');

  for (const banned of [
    'window.addEventListener', 'document.addEventListener', 'localStorage', 'sessionStorage',
    'indexedDB', 'fetch(', 'XMLHttpRequest', 'invoke(', 'queueCadCommand', "'cad_",
  ]) {
    assert.equal(cleanShell.includes(banned), false, `ShellChrome adds no ${banned}`);
  }
});

test('ContextMenu leading renders before the sections and leaves the no-header menu, ARIA and keyboard model unchanged', async () => {
  const menu = await readModule(CONTEXT_MENU);
  const cleanMenu = stripComments(menu);

  assert.ok(menu.includes('readonly leading?: React.ReactNode;'));
  assert.ok(menu.includes('{ menu, anchor, leading, onRun, onDismiss }'));
  assert.ok(menu.includes('{leading !== undefined && leading !== null ? ('));
  assert.ok(menu.includes('className="context-menu__leading"'));
  assert.ok(menu.includes('data-context-menu-leading=""'));
  assert.ok(menu.includes('{leading}'));
  const leadingAt = cleanMenu.indexOf('data-context-menu-leading');
  const sectionsAt = cleanMenu.indexOf('sections.map((section');
  assert.ok(leadingAt > 0 && sectionsAt > leadingAt, 'the header renders before every existing section');
  assert.ok(
    cleanMenu.indexOf('sections.length > 0 ? <div className="context-menu__separator" role="separator" />') > leadingAt,
    'a header is separated from the first section without disturbing section separators',
  );

  // Existing menu semantics are untouched.
  assert.match(cleanMenu, /role="menu"/);
  assert.match(cleanMenu, /aria-activedescendant=\{activeId\}/);
  assert.match(cleanMenu, /const activeId = items\[activeIndex\]\?\.id \? `\$\{ITEM_ID_PREFIX\}\$\{items\[activeIndex\]\.id\}` : undefined;/);
  assert.match(cleanMenu, /id=\{`\$\{ITEM_ID_PREFIX\}\$\{item\.id\}`\}/);
  assert.match(cleanMenu, /const indexById = useMemo\(/);
  assert.match(cleanMenu, /key === 'Escape'/);
  assert.match(cleanMenu, /key === 'ArrowDown' \|\| key === 'ArrowUp'/);
  assert.match(cleanMenu, /key === 'Enter' \|\| key === ' ' \|\| key === 'Spacebar'/);
  assert.match(cleanMenu, /onDismiss\(\{ restoreFocus: true \}\)/);
  assert.match(cleanMenu, /addEventListener\('keydown', onKeyDown, true\)/);

  // Header buttons are not menu items; Enter/Space on a focused header button
  // is left to the button, and a header popup portal is not treated as "outside".
  assert.ok(
    menu.includes("target.closest('[data-context-menu-leading]') !== null"),
    'the keyboard guard is scoped to the leading header',
  );
  assert.ok(
    menu.includes("target.closest('[data-context-menu-child]') !== null"),
    'a popup opened by the header keeps the menu alive',
  );
  assert.equal((cleanMenu.match(/addEventListener\(/g) ?? []).length, 5, 'the shared menu adds no listener');
  assert.equal((cleanMenu.match(/removeEventListener\(/g) ?? []).length, 5, 'every existing listener is still removed');
  assert.equal(cleanMenu.includes("'storage'"), false, 'no storage listener is added');
  assert.equal(cleanMenu.includes('localStorage'), false);

  const quick = await readModule(QUICK_CONFIGURATIONS);
  assert.ok(quick.includes('data-selection-quick-configurations-menu=""'));
  assert.ok(quick.includes('data-context-menu-child=""'), 'the Quick Configurations portal is marked as a child popup');
  const quickMates = await readModule(QUICK_MATES);
  assert.ok(quickMates.includes('data-selection-quick-mates-menu=""'));
  assert.ok(quickMates.includes('data-context-menu-child=""'), 'the Quick Mates portal is marked as a child popup');
});

test('the shortcut-menu header styling stays inside the existing context-menu surface', async () => {
  const css = await readCss();
  const rule = css.match(/\.context-menu__leading\s*\{[^}]*\}/);
  assert.ok(rule, 'the .context-menu__leading rule exists');
  assert.match(rule[0], /display:\s*flex/);
  assert.match(rule[0], /align-items:\s*center/);
  assert.match(rule[0], /justify-content:\s*center/);
  assert.equal(rule[0].includes('position: fixed'), false, 'the header does not introduce another overlay');
  assert.equal(rule[0].includes('z-index'), false, 'the header stays inside the menu layer');
  const cleanCss = css.replace(/\/\*[\s\S]*?\*\//g, '');
  assert.ok(cleanCss.includes('.context-menu__leading'));
  assert.doesNotMatch(rule[0], /@keyframes|url\(|data:image|@import/);
});

test('the Toolbars checkbox writes the new preference and Reset restores it', async () => {
  const source = stripComments(await readModule(DIALOG));
  assert.ok(source.includes('setShowInShortcutMenu,'));
  assert.ok(source.includes('setShowQuickMates,'));
  assert.ok(source.includes('checked={contextToolbar.showInShortcutMenu}'));
  assert.ok(source.includes('onChange={event => setShowInShortcutMenu(event.target.checked)}'));
  assert.ok(source.includes('checked={contextToolbar.showQuickMates}'));
  assert.ok(source.includes('onChange={event => setShowQuickMates(event.target.checked)}'));
  assert.ok(source.includes("t('mechanical.context_toolbar.show_quick_mates')"));
  assert.ok(source.includes("t('mechanical.context_toolbar.show_in_shortcut_menu')"));
  assert.ok(source.includes('setShowFlipAlignmentLockRotation,'));
  assert.ok(source.includes('checked={contextToolbar.showFlipAlignmentLockRotation}'));
  assert.ok(source.includes('onChange={event => setShowFlipAlignmentLockRotation(event.target.checked)}'));
  assert.ok(source.includes("t('mechanical.context_toolbar.show_flip_alignment_lock_rotation')"));
  assert.match(
    source,
    /const toolbarsAtDefaults = contextToolbar\.showOnSelection\s*&& contextToolbar\.showQuickConfigurations\s*&& contextToolbar\.showQuickMates\s*&& contextToolbar\.showFlipAlignmentLockRotation\s*&& contextToolbar\.showInShortcutMenu\s*&& shell\.toolbarVisible\s*&& qatLocation\.location === 'menuBar';/,
  );
  assert.ok(source.includes('resetContextToolbar();'), 'Reset still calls the one store reset that restores all five');
});

test('both catalogs carry the new label with the requested copy', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  assert.deepEqual(Object.keys(zh).sort(), Object.keys(en).sort());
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
    );
  }
});

test('the touched code files stay within the 1000-line gate', async () => {
  const files = [
    ['context-toolbar-store.ts', await readModule(STORE)],
    ['SelectionContextToolbar.tsx', await readModule(SELECTION_TOOLBAR)],
    ['SelectionBreadcrumbs.tsx', await readModule(BREADCRUMBS)],
    ['selection-toolbar-gate.ts', await readModule(GATE)],
    ['ShellChrome.tsx', await readModule(SHELL_CHROME)],
    ['ContextMenu.tsx', await readModule(CONTEXT_MENU)],
    ['SelectionQuickConfigurations.tsx', await readModule(QUICK_CONFIGURATIONS)],
    ['SelectionQuickMates.tsx', await readModule(QUICK_MATES)],
    ['CommandManagerCustomizeDialog.tsx', await readModule(DIALOG)],
    ['this suite', await readFile(new URL(import.meta.url), 'utf8')],
  ];
  for (const [name, text] of files) {
    const lines = physicalLines(text);
    assert.ok(lines > 0 && lines <= 1000, `${name} has ${lines} lines`);
  }
});
