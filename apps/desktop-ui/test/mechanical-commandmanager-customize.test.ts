// Customize CommandManager dialog (mechanical CommandManager tab shortcut menu).
//
// The dialog edits the same session display store the band and its shortcut
// menu use, and reads/writes the shared context-toolbar preference store and
// the shared QAT-location store; the dialog itself adds no document, command,
// storage or IPC path (only those stores own their versioned keys). Pure helpers
// and the store are imported directly; the TSX wiring is a source-level
// contract because the Node test runner has no JSX loader.
import test, { afterEach, beforeEach } from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { readCatalog, readModule } from './helpers.ts';
import { MECHANICAL_RIBBON_TABS } from '../src/domains/mechanical/ribbon.ts';
import {
  ribbonDisplaySnapshot,
  resetRibbonDisplayState,
  setCommandManagerEnabled,
  setHiddenIds,
  setTabOrder,
  subscribeRibbonDisplay,
  toggleCommandManager,
  toggleLargeButtons,
} from '../src/domains/ui/ribbon-display-store.ts';
import { moveRibbonTabOrder, orderedRibbonTabs } from '../src/domains/ui/ribbon-tab-order.ts';
import {
  RIBBON_CUSTOMIZE_ITEM_ID,
  RIBBON_CUSTOMIZE_KEY,
  ribbonCustomizeItem,
} from '../src/domains/ui/ribbon-tab-customize.ts';
import {
  RIBBON_TAB_VISIBILITY_PREFIX,
  ribbonTabIdFromVisibilityItemId,
  ribbonTabVisibilityItems,
  toggleRibbonTabVisibility,
} from '../src/domains/ui/ribbon-tab-visibility.ts';

const BAND = 'domains/ui/DomainRibbonBand.tsx';
const DIALOG = 'domains/ui/CommandManagerCustomizeDialog.tsx';
const CUSTOMIZE = 'domains/ui/ribbon-tab-customize.ts';
const STORE = 'domains/ui/ribbon-display-store.ts';
const CSS = 'domains/ui/commandmanager-customize.css';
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

function stripComments(css) {
  return css.replace(/\/\*[\s\S]*?\*\//g, '');
}

test('the Customize row is a command-free action with a stable id and catalog key', async () => {
  const row = ribbonCustomizeItem();
  assert.equal(row.id, 'ribbon-customize-commandmanager');
  assert.equal(row.id, RIBBON_CUSTOMIZE_ITEM_ID);
  assert.equal(row.key, 'ribbon.customize_commandmanager');
  assert.equal(row.key, RIBBON_CUSTOMIZE_KEY);
  assert.equal(row.command, null, 'the row is not a CAD command');
  assert.equal(row.enabled, true, 'the row is always enabled');
  assert.equal(row.checked, false, 'the row is an action, not a checkable state');
  assert.equal(row.id.startsWith(RIBBON_TAB_VISIBILITY_PREFIX), false, 'the row id is outside the tab-row prefix');
  assert.equal(ribbonTabIdFromVisibilityItemId(row.id), null, 'the row never parses as a tab id');
  assert.notEqual(ribbonCustomizeItem(), row, 'each menu build gets a fresh row');

  const source = await readModule(CUSTOMIZE);
  for (const name of ['RIBBON_CUSTOMIZE_ITEM_ID', 'RIBBON_CUSTOMIZE_KEY', 'ribbonCustomizeItem']) {
    assert.ok(source.includes(`export const ${name}`) || source.includes(`export function ${name}`), `exports ${name}`);
  }
  assert.ok(source.includes('command: null'), 'the helper carries no command');
  for (const token of ['invoke(', 'queueCadCommand', 'localStorage', 'sessionStorage', 'indexedDB', 'cad_command', 'fetch(', "from 'react'", '@tauri-apps']) {
    assert.equal(source.includes(token), false, `the helper must not use ${token}`);
  }
});

test('setCommandManagerEnabled toggles explicitly, keeps layout state and stays silent on repeats', () => {
  setHiddenIds(new Set([ids[1]]));
  setTabOrder([ids[2], ids[0]]);
  toggleLargeButtons();
  const before = ribbonDisplaySnapshot();
  assert.equal(before.enabled, true);

  let calls = 0;
  const unsubscribe = subscribeRibbonDisplay(() => { calls += 1; });

  setCommandManagerEnabled(false);
  assert.equal(calls, 1, 'disabling publishes once');
  const disabled = ribbonDisplaySnapshot();
  assert.equal(disabled.enabled, false, 'the CommandManager is hidden');
  assert.equal(before.enabled, true, 'the previous snapshot is unchanged');
  assert.equal(Object.isFrozen(disabled), true);
  assert.deepEqual([...disabled.hiddenIds], [ids[1]], 'hidden tabs survive disabling');
  assert.deepEqual(disabled.order, [ids[2], ids[0]], 'the saved order survives disabling');
  assert.equal(disabled.largeButtonsWithText, false, 'the large-button mode survives disabling');

  setCommandManagerEnabled(false);
  assert.equal(calls, 1, 'setting the same state publishes nothing');

  setCommandManagerEnabled(true);
  assert.equal(calls, 2, 'enabling publishes once');
  const enabled = ribbonDisplaySnapshot();
  assert.equal(enabled.enabled, true);
  assert.deepEqual([...enabled.hiddenIds], [ids[1]], 'hidden tabs survive re-enabling');
  assert.deepEqual(enabled.order, [ids[2], ids[0]], 'the saved order survives re-enabling');
  assert.equal(enabled.largeButtonsWithText, false, 'the large-button mode survives re-enabling');
  unsubscribe();
});

test('the dialog is a body portal with an accessible modal and real-tab rows', async () => {
  const source = await readModule(DIALOG);
  assert.ok(source.includes("import { createPortal } from 'react-dom';"), 'uses the shared portal pattern');
  assert.ok(source.includes('return createPortal('), 'renders through createPortal');
  assert.ok(source.includes('document.body,'), 'portals to document.body');
  assert.ok(source.includes('role="dialog"'), 'exposes the dialog role');
  assert.ok(source.includes('aria-modal="true"'), 'marks the modal');
  assert.ok(source.includes('aria-labelledby="cm-customize-title"'), 'labels the dialog');
  assert.ok(source.includes('data-testid="commandmanager-customize-dialog"'), 'stable test id');
  assert.ok(source.includes("from './ribbon-display-store.ts';"), 'reads the shared display store');
  assert.ok(source.includes("from './ribbon-tab-order.ts';"), 'reuses the shared order helpers');
  assert.ok(source.includes("from './ribbon-tab-visibility.ts';"), 'reuses the shared visibility helpers');
  assert.ok(source.includes("from './ribbon-tab-reset.ts';"), 'reuses the shared reset model');
  assert.equal(/[\u3400-\u9fff\uf900-\ufaff]/.test(source), false, 'no hardcoded CJK');
});

test('the dialog lists all real tabs in orderedRibbonTabs order with visibility and move actions', async () => {
  const source = await readModule(DIALOG);
  assert.ok(
    source.includes('const realTabs = useMemo(() => orderedRibbonTabs(tabs, snapshot.order), [tabs, snapshot.order]);'),
    'the dialog walks the ordered real tabs',
  );
  assert.ok(
    source.includes('() => ribbonTabVisibilityItems(realTabs, snapshot.hiddenIds),'),
    'the checklist follows the same last-visible guard as the Tabs menu',
  );
  assert.ok(source.includes('{realTabs.map((tab, index) => {'), 'one row per real tab, no fake rows');
  assert.equal(source.includes('MECHANICAL_RIBBON_TABS'), false, 'the dialog does not hardcode its own tab list');
  const row = between(source, '{realTabs.map((tab, index) => {', '})}');
  assert.ok(row.includes('const row = visibilityRows[index];'));
  assert.ok(row.includes('const label = tabLabel(t, tab);'), 'rows use the shared tab label resolver');
  assert.ok(row.includes('checked={row.checked}'), 'the checkbox mirrors visibility');
  assert.ok(row.includes('disabled={!row.enabled}'), 'the last visible tab is disabled');
  assert.ok(row.includes('const next = toggleRibbonTabVisibility(realTabs, snapshot.hiddenIds, tab.id);'));
  assert.ok(row.includes('if (next !== null) setHiddenIds(next);'), 'a successful toggle writes the session hidden set');

  assert.ok(row.includes('disabled={index === 0}'), 'the first tab cannot move up');
  assert.ok(row.includes('disabled={index === realTabs.length - 1}'), 'the last tab cannot move down');
  assert.ok(row.includes("moveRibbonTabOrder(realTabs, snapshot.order, tab.id, 'left')"));
  assert.ok(row.includes("moveRibbonTabOrder(realTabs, snapshot.order, tab.id, 'right')"));
  assert.ok(row.includes('if (next !== null) setTabOrder(next);'), 'a legal move writes the complete order');
  assert.ok(row.includes("t('layers.columns.move_up')") && row.includes("t('layers.columns.move_down')"), 'reuses existing move labels');
});

test('the dialog edits large buttons, enable and reset through the real store helpers', async () => {
  const source = await readModule(DIALOG);
  assert.ok(source.includes('checked={snapshot.largeButtonsWithText}'), 'large-buttons checkbox mirrors the store');
  assert.ok(source.includes('onChange={() => toggleLargeButtons()}'), 'large-buttons checkbox calls toggleLargeButtons');
  assert.ok(source.includes('checked={snapshot.enabled}'), 'enable checkbox mirrors the store');
  assert.ok(
    source.includes('onChange={event => setCommandManagerEnabled(event.target.checked)}'),
    'enable checkbox calls setCommandManagerEnabled with the checked value',
  );
  assert.ok(
    source.includes('const resetRow = ribbonResetItem(snapshot, customTabs.tabs.length > 0);'),
    'reset uses the shared reset model and also enables while custom tabs exist',
  );
  assert.ok(source.includes('disabled={!resetRow.enabled}'), 'reset is disabled at session defaults');
  assert.ok(
    source.includes('onClick={() => { resetRibbonDisplayState(); resetCustomTabs(); }}'),
    'reset clears both the display state and the custom tabs',
  );
  assert.ok(source.includes('{t(RIBBON_LARGE_BUTTONS_KEY)}') && source.includes('{t(RIBBON_ENABLE_COMMANDMANAGER_KEY)}'));
  assert.ok(source.includes('{t(resetRow.key)}'), 'reset reuses its catalog key');
  assert.ok(source.includes('t(RIBBON_CUSTOMIZE_KEY)'), 'title and menu share the new customize key');
});

test('the Toolbars tab moves the Context Toolbar section and adds the real Quick Access Toolbar checkbox', async () => {
  const source = await readModule(DIALOG);
  assert.ok(
    source.includes("{ id: 'toolbars', labelKey: 'ribbon.customize_toolbars_tab' }"),
    'the Toolbars tab follows CommandManager and Commands',
  );
  assert.ok(
    source.includes("useState<CustomizeTabId>('commandmanager')"),
    'the dialog still opens on CommandManager',
  );

  const commandManagerPage = between(
    source,
    "{activeTab === 'commandmanager' ? (",
    "{activeTab === 'commands' ? (",
  );
  assert.ok(commandManagerPage.includes('{realTabs.map((tab, index) => {'));
  assert.ok(commandManagerPage.includes('toggleLargeButtons()'));
  assert.ok(commandManagerPage.includes('setCommandManagerEnabled(event.target.checked)'));
  assert.equal(commandManagerPage.includes('contextToolbar'), false, 'no duplicated context toolbar option');
  assert.equal(commandManagerPage.includes('show_on_selection'), false);

  const toolbarsPage = between(
    source,
    "{activeTab === 'toolbars' ? (",
    '<footer className="cm-customize__footer">',
  );
  assert.ok(toolbarsPage.includes('id="cm-customize-view-panel-toolbars"'));
  assert.ok(toolbarsPage.includes('aria-labelledby="cm-customize-view-tab-toolbars"'));
  assert.ok(toolbarsPage.includes("t('mechanical.context_toolbar.section')"));
  assert.ok(toolbarsPage.includes('checked={contextToolbar.showOnSelection}'));
  assert.ok(toolbarsPage.includes('onChange={event => setShowOnSelection(event.target.checked)}'));
  assert.ok(toolbarsPage.includes("t('mechanical.context_toolbar.show_quick_configurations')"));
  assert.ok(toolbarsPage.includes('checked={contextToolbar.showQuickConfigurations}'));
  assert.ok(toolbarsPage.includes('onChange={event => setShowQuickConfigurations(event.target.checked)}'));
  assert.ok(source.includes('setShowQuickConfigurations,'), 'the dialog imports the real quick configurations setter');
  assert.ok(toolbarsPage.includes("t('mechanical.context_toolbar.show_quick_mates')"));
  assert.ok(toolbarsPage.includes('checked={contextToolbar.showQuickMates}'));
  assert.ok(toolbarsPage.includes('onChange={event => setShowQuickMates(event.target.checked)}'));
  assert.ok(source.includes('setShowQuickMates,'), 'the dialog imports the real quick mates setter');
  assert.ok(toolbarsPage.includes("t('mechanical.context_toolbar.show_flip_alignment_lock_rotation')"));
  assert.ok(toolbarsPage.includes('checked={contextToolbar.showFlipAlignmentLockRotation}'));
  assert.ok(toolbarsPage.includes('onChange={event => setShowFlipAlignmentLockRotation(event.target.checked)}'));
  assert.ok(source.includes('setShowFlipAlignmentLockRotation,'), 'the dialog imports the real quick-mate follow-up setter');
  assert.ok(toolbarsPage.includes("t('qat.label')"), 'the section reuses the existing Quick Access Toolbar label');
  assert.ok(toolbarsPage.includes('checked={shell.toolbarVisible}'));
  assert.ok(toolbarsPage.includes('disabled={shell.viewerMode}'));
  assert.ok(toolbarsPage.includes("aria-label={t('draw.kind.toolbar')}"));
  assert.ok(toolbarsPage.includes("<span>{t('draw.kind.toolbar')}</span>"));
  assert.ok(
    toolbarsPage.includes("shell.runCommand(shell.toolbarVisible ? '-TOOLBAR HIDE' : 'TOOLBAR')"),
    'the checkbox dispatches the same TOOLBAR / -TOOLBAR HIDE pair as the QAT menu',
  );
  assert.ok(toolbarsPage.includes('if (shell.viewerMode) return;'));
  assert.ok(toolbarsPage.includes('aria-labelledby="cm-customize-lock-title"'));
  assert.ok(toolbarsPage.includes('checked={ribbonFloat.locked}'));
  assert.ok(toolbarsPage.includes('onChange={event => setRibbonFloatLock(event.target.checked)}'));
  assert.ok(toolbarsPage.includes("t('ribbon.lock_commandmanager')"));
  assert.equal(
    [...toolbarsPage.matchAll(/runCommand\(/g)].length,
    1,
    'the Quick Access Toolbar checkbox is the only in-page dispatch; Reset to Defaults calls the shared handler',
  );
});

test('the Toolbars tab adds a real CommandManager lock checkbox and leaves the partial reset untouched', async () => {
  const source = await readModule(DIALOG);
  assert.ok(source.includes("from './ribbon-float-store.ts';"), 'the dialog reads the shared float store');
  assert.ok(source.includes('subscribeRibbonFloat'), 'the dialog subscribes to the float/lock snapshot');
  assert.ok(source.includes('ribbonFloatSnapshot'), 'the dialog uses the stable snapshot reader');
  assert.ok(source.includes('setRibbonFloatLock'), 'the dialog imports the real lock helper');

  const toolbarsPage = between(
    source,
    "{activeTab === 'toolbars' ? (",
    '<footer className="cm-customize__footer">',
  );
  const lockSection = between(
    toolbarsPage,
    'aria-labelledby="cm-customize-lock-title"',
    '</section>',
  );
  assert.ok(lockSection.includes('type="checkbox"'), 'the lock is a real checkbox');
  assert.ok(lockSection.includes('checked={ribbonFloat.locked}'), 'checked comes from the real store');
  assert.ok(
    lockSection.includes('onChange={event => setRibbonFloatLock(event.target.checked)}'),
    'onChange writes the real lock state',
  );
  assert.ok(lockSection.includes("t('ribbon.lock_commandmanager')"), 'the label uses the new lock key');
  assert.equal(lockSection.includes('disabled'), false, 'the lock checkbox is never falsely disabled');
  assert.equal(lockSection.includes('runCommand'), false, 'the lock dispatches no command');
  assert.equal(lockSection.includes('invoke('), false, 'the lock uses no IPC');
  assert.equal(lockSection.includes('localStorage'), false, 'the lock uses no storage');

  const resetBody = between(
    source,
    'function resetToolbarsToDefaults(): void {',
    'function onTabKeyDown',
  );
  assert.equal(resetBody.includes('setRibbonFloatLock'), false, 'Reset to Defaults does not touch the lock');
  assert.equal(resetBody.includes('resetRibbonFloat'), false, 'Reset to Defaults keeps its Context Toolbar + QAT scope');
});

test('the Toolbars tab adds a real partial Reset to Defaults wired to the three real settings', async () => {
  const source = await readModule(DIALOG);
  const toolbarsPage = between(
    source,
    "{activeTab === 'toolbars' ? (",
    '<footer className="cm-customize__footer">',
  );
  assert.ok(
    toolbarsPage.includes("t('ribbon.reset_toolbars_defaults')"),
    'the button reuses the new catalog key',
  );
  assert.ok(toolbarsPage.includes('icon="refresh"'), 'the button reuses the existing refresh icon');
  assert.ok(
    toolbarsPage.includes('disabled={shell.viewerMode || toolbarsAtDefaults}'),
    'viewer mode or already-default toolbars disable the reset',
  );
  assert.ok(
    toolbarsPage.includes('onClick={resetToolbarsToDefaults}'),
    'the button calls the real reset handler',
  );
  assert.ok(
    source.includes('const QAT_SHOW_COMMAND = \'TOOLBAR\';'),
    'the reset reuses the existing TOOLBAR command token',
  );
  assert.match(
    source,
    /const toolbarsAtDefaults = contextToolbar\.showOnSelection\s*&& contextToolbar\.showQuickConfigurations\s*&& contextToolbar\.showQuickMates\s*&& contextToolbar\.showFlipAlignmentLockRotation\s*&& contextToolbar\.showInShortcutMenu\s*&& shell\.toolbarVisible\s*&& qatLocation\.location === 'menuBar';/,
    'disabled is derived from both real context toolbar preferences and the QAT visibility/location state',
  );
  const resetBody = between(
    source,
    'function resetToolbarsToDefaults(): void {',
    'function onTabKeyDown',
  );
  assert.ok(resetBody.includes('if (shell.viewerMode) return;'), 'viewer mode refuses the reset');
  assert.ok(
    resetBody.includes('resetContextToolbar();'),
    'the Context Toolbar section returns to its real store default',
  );
  assert.ok(
    resetBody.includes('if (!shell.toolbarVisible) shell.runCommand(QAT_SHOW_COMMAND);'),
    'the QAT is shown only when it is actually hidden, through the shared command funnel',
  );
  assert.ok(
    resetBody.includes("if (qatLocation.location !== 'menuBar') setQatLocation('menuBar');"),
    'the QAT placement returns to the menu-bar default through the shared location store',
  );
  assert.equal(
    resetBody.includes('-TOOLBAR HIDE'),
    false,
    'the reset never hides an already visible Quick Access Toolbar',
  );
});

test('the dialog dismisses through its close button, Escape and the backdrop', async () => {
  const source = await readModule(DIALOG);
  assert.ok(source.includes('onPointerDown={event => { if (event.target === event.currentTarget) onClose(); }}'), 'backdrop closes on a direct press');
  assert.ok(source.includes("if (event.key !== 'Escape' || event.isComposing) return;"), 'Escape is handled outside IME composition');
  assert.ok(source.includes('window.addEventListener(\'keydown\', onKeyDown, true);'), 'Escape is captured while the dialog is open');
  assert.ok(source.includes('window.removeEventListener(\'keydown\', onKeyDown, true);'), 'the Escape listener is cleaned up');
  assert.ok(source.includes('event.preventDefault();') && source.includes('event.stopPropagation();'), 'Escape is owned by the dialog');
  assert.ok(source.includes('onClick={onClose}'), 'the close button dismisses the dialog');
  assert.ok(source.includes("label={t('layers.close')}"), 'the close icon reuses the existing close label');
  assert.ok(source.includes('previousFocus.current = document.activeElement;'), 'the dialog restores the previous focus');
});

test('the band adds a Customize section, opens the dialog, closes the menu and keeps the active tab', async () => {
  const source = await readModule(BAND);
  assert.ok(source.includes("from './ribbon-tab-customize.ts';"));
  assert.ok(source.includes("from './CommandManagerCustomizeDialog.tsx';"));
  assert.ok(
    source.includes("{ id: 'ribbon-customize', items: [ribbonCustomizeItem()] },"),
    'the menu carries the Customize row in its own section',
  );
  const commandManagerAt = source.indexOf("id: 'ribbon-commandmanager'");
  const customizeAt = source.indexOf("id: 'ribbon-customize'");
  const resetAt = source.indexOf("id: 'ribbon-tab-reset'");
  assert.ok(commandManagerAt >= 0 && customizeAt > commandManagerAt && resetAt > customizeAt, 'enable → customize → reset');

  const run = between(source, 'onRun={item => {', 'onDismiss=');
  const branch = between(run, 'if (item.id === RIBBON_CUSTOMIZE_ITEM_ID) {', 'return;');
  assert.ok(branch.includes('setCustomizeOpen(true);'), 'running the row opens the dialog');
  assert.ok(branch.includes('setTabMenu(null);'), 'running the row closes the shortcut menu');
  assert.equal(branch.includes('setActiveId'), false, 'opening the dialog does not change the active tab');
  assert.equal(branch.includes('queueCadCommand'), false, 'opening the dialog queues no CAD command');
  assert.ok(
    run.indexOf('RIBBON_CUSTOMIZE_ITEM_ID') < run.indexOf('const id = ribbonTabIdFromVisibilityItemId(item.id);'),
    'the Customize branch is handled before the visibility-id parse',
  );

  assert.ok(
    source.includes('<CommandManagerCustomizeDialog tabs={allTabs} onClose={() => setCustomizeOpen(false)} />'),
    'the band hands the real tabs, custom tabs included, to the dialog',
  );
  assert.ok(source.includes('{customizeDialog}'), 'the dialog renders alongside the band/menu');
  assert.ok(source.includes('if (!commandManagerEnabled) return customizeDialog;'), 'a disabled band keeps the dialog');
  assert.ok(
    source.indexOf('const customizeDialog') < source.indexOf('if (!commandManagerEnabled) return customizeDialog;'),
    'the dialog element is built before the disabled guard',
  );
  const offEffect = between(source, 'if (commandManagerEnabled) return;', '}, [commandManagerEnabled]);');
  assert.equal(offEffect.includes('setCustomizeOpen'), false, 'disabling closes transient menus but not the Customize dialog');
});

test('visibility, order, large buttons and reset still behave through the real helpers', () => {
  // Last-visible guard: hide every tab but one, then the remaining one refuses.
  let hidden = new Set();
  for (const id of ids.slice(1)) {
    hidden = toggleRibbonTabVisibility(MECHANICAL_RIBBON_TABS, hidden ?? new Set(), id);
    assert.ok(hidden, `hiding ${id} succeeds`);
    setHiddenIds(hidden);
  }
  assert.equal(ribbonDisplaySnapshot().hiddenIds.size, ids.length - 1);
  assert.equal(
    toggleRibbonTabVisibility(MECHANICAL_RIBBON_TABS, ribbonDisplaySnapshot().hiddenIds, ids[0]),
    null,
    'the last visible tab cannot be hidden',
  );
  const rows = ribbonTabVisibilityItems(MECHANICAL_RIBBON_TABS, ribbonDisplaySnapshot().hiddenIds);
  assert.equal(rows[0].enabled, false, 'the last visible checkbox is disabled');
  assert.equal(rows[0].checked, true);
  assert.equal(rows[1].enabled, true, 'a hidden row stays enabled so the tab can return');

  // Order boundaries and a complete saved order.
  assert.equal(moveRibbonTabOrder(MECHANICAL_RIBBON_TABS, [], ids[0], 'left'), null, 'the first tab cannot move left');
  assert.equal(moveRibbonTabOrder(MECHANICAL_RIBBON_TABS, [], ids[ids.length - 1], 'right'), null, 'the last tab cannot move right');
  const moved = moveRibbonTabOrder(MECHANICAL_RIBBON_TABS, [], ids[1], 'left');
  assert.ok(moved);
  setTabOrder(moved);
  assert.deepEqual(orderedRibbonTabs(MECHANICAL_RIBBON_TABS, ribbonDisplaySnapshot().order).map(tab => tab.id), moved);
  const movedFirst = moveRibbonTabOrder(MECHANICAL_RIBBON_TABS, ribbonDisplaySnapshot().order, ids[0], 'left');
  assert.ok(movedFirst);
  setTabOrder(movedFirst);
  assert.equal(moveRibbonTabOrder(MECHANICAL_RIBBON_TABS, ribbonDisplaySnapshot().order, ids[0], 'left'), null, 'the moved tab is now first');

  toggleLargeButtons();
  assert.equal(ribbonDisplaySnapshot().largeButtonsWithText, false);
  toggleCommandManager();
  assert.equal(ribbonDisplaySnapshot().enabled, false, 'the menu toggle still hides the band');
  resetRibbonDisplayState();
  const reset = ribbonDisplaySnapshot();
  assert.equal(reset.enabled, true, 'reset restores enable');
  assert.equal(reset.hiddenIds.size, 0, 'reset restores visibility');
  assert.deepEqual(reset.order, [], 'reset restores order');
  assert.equal(reset.largeButtonsWithText, true, 'reset restores large buttons');
});

test('the dialog adds no command, IPC, storage or network; catalogs carry the new key', async () => {
  const sources = [
    ['dialog', await readModule(DIALOG)],
    ['helper', await readModule(CUSTOMIZE)],
    ['band', await readModule(BAND)],
    ['store', await readModule(STORE)],
  ];
  for (const [label, source] of sources) {
    for (const token of ['invoke(', 'queueCadCommand', 'localStorage', 'sessionStorage', 'indexedDB', 'cad_command', 'fetch(', '@tauri-apps']) {
      assert.equal(source.includes(token), false, `${label} must not add ${token}`);
    }
  }
  const dialog = await readModule(DIALOG);
  for (const token of ['submitCommand', 'queueCadCommand', 'cad_']) {
    assert.equal(dialog.includes(token), false, `dialog must not add ${token}`);
  }
  assert.ok(
    dialog.includes('shell.runCommand(entry.command)'),
    'the Commands tab reuses the shared command funnel',
  );
  assert.ok(
    dialog.includes('shell.runAction(entry.action)'),
    'the Commands tab reuses the shared action funnel',
  );
  assert.equal(
    [...dialog.matchAll(/runCommand\(/g)].length,
    3,
    'the Commands Run, the Quick Access Toolbar toggle and Reset to Defaults are the only command call sites',
  );
  assert.ok(
    dialog.includes("shell.runCommand(shell.toolbarVisible ? '-TOOLBAR HIDE' : 'TOOLBAR')"),
    'the Toolbars tab reuses the real TOOLBAR command pair through the shell',
  );
  assert.equal(
    /[A-Za-z0-9_]runCommand/.test(dialog),
    false,
    'no second runCommand helper is introduced',
  );

  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  assert.equal(zh['ribbon.customize_commandmanager'], '自定义 CommandManager...');
  assert.equal(en['ribbon.customize_commandmanager'], 'Customize CommandManager...');
  assert.equal(zh['ribbon.reset_toolbars_defaults'], '恢复默认值');
  assert.equal(en['ribbon.reset_toolbars_defaults'], 'Reset to Defaults');
  assert.equal(zh['ribbon.lock_commandmanager'], '锁定 CommandManager 和工具栏');
  assert.equal(en['ribbon.lock_commandmanager'], 'Lock CommandManager and toolbars');
  assert.equal(RIBBON_CUSTOMIZE_KEY, 'ribbon.customize_commandmanager');
  assert.deepEqual(Object.keys(zh).sort(), Object.keys(en).sort(), 'both catalogs keep the same key set');
});

test('the customize stylesheet is mechanical-scoped with disabled, focus and scroll states', async () => {
  const css = await readModule(CSS);
  const clean = stripComments(css);
  const selectors = [];
  for (const match of clean.matchAll(/([^{}]+)\{/g)) selectors.push(match[1].trim());
  const customizeSelectors = selectors.filter(selector => selector.includes('.cm-customize'));
  assert.ok(customizeSelectors.length > 0, 'the stylesheet has customize rules');
  for (const selector of customizeSelectors) {
    assert.ok(
      selector.startsWith(':root[data-domain="mechanical"]'),
      `every customize selector is mechanical-scoped: ${selector}`,
    );
  }
  assert.ok(clean.includes(':root[data-domain="mechanical"] .cm-customize__backdrop'));
  assert.ok(clean.includes('position: fixed;'), 'the backdrop covers the viewport');
  assert.ok(clean.includes('overflow-y: auto;'), 'the tab list scrolls');
  assert.ok(clean.includes('max-height:'), 'tall lists stay within the viewport');
  assert.ok(clean.includes(':focus-visible'), 'keyboard focus is visible');
  assert.ok(clean.includes(':disabled'), 'disabled controls are styled');
  assert.ok(clean.includes('opacity:'), 'disabled controls look disabled');
  assert.ok(clean.includes('@media (max-width: 1024px)'), 'compact layout keeps the list usable');
  assert.equal(/--ribbon-[a-z0-9-]+\s*:/.test(clean), false, 'no shared ribbon token is redefined');
});

test('the customize module, dialog, stylesheet and this suite stay within the file-size gate', async () => {
  const files = [
    ['DomainRibbonBand.tsx', await readModule(BAND)],
    ['CommandManagerCustomizeDialog.tsx', await readModule(DIALOG)],
    ['ribbon-tab-customize.ts', await readModule(CUSTOMIZE)],
    ['ribbon-display-store.ts', await readModule(STORE)],
    ['commandmanager-customize.css', await readModule(CSS)],
    ['this suite', await readFile(new URL(import.meta.url), 'utf8')],
  ];
  for (const [label, text] of files) {
    const lines = physicalLines(text);
    assert.ok(lines > 0 && lines <= 1000, `${label} has ${lines} lines`);
  }
});
