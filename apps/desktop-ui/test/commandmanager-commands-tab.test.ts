// CommandManager Customize dialog: the Commands tab and its pure browser.
//
// The browser is pure data over the same RibbonTab[] the dialog receives; the
// TSX wiring is a source-level contract because the Node test runner has no
// JSX loader. Run reuses the shared shell (`runCommand` behind `canCommand`,
// `runAction` for chrome-local actions) and closes the dialog. No command,
// IPC, storage or network path is added; the shared context-toolbar store owns
// its own versioned persistence key.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { readCatalog, readModule } from './helpers.ts';
import { MECHANICAL_RIBBON_TABS } from '../src/domains/mechanical/ribbon.ts';
import {
  filterRibbonCommandEntries,
  ribbonCommandEntries,
  ribbonCommandEntryEnabled,
  ribbonCommandEntryMatches,
} from '../src/domains/ui/ribbon-command-browser.ts';

const HELPER = 'domains/ui/ribbon-command-browser.ts';
const DIALOG = 'domains/ui/CommandManagerCustomizeDialog.tsx';
const CSS = 'domains/ui/commandmanager-customize.css';

const localize = key => ({
  'mech.cmd.line': '划线',
  'mech.cmd.circle': '圆',
  'mech.act.layer': '图层面板',
  'mech.tab.a': '草图',
  'mech.tab.b': '标注',
}[key] ?? key);

function between(source, start, end) {
  const from = source.indexOf(start);
  assert.ok(from >= 0, `missing ${start}`);
  const to = source.indexOf(end, from);
  assert.ok(to > from, `missing ${end} after ${start}`);
  return source.slice(from, to);
}

function fixtureTabs() {
  return [
    {
      id: 'tab-a',
      labelKey: 'mech.tab.a',
      panels: [
        {
          id: 'panel-a1',
          titleKey: 'mech.panel.a1',
          items: [
            {
              id: 'pending-command',
              labelKey: 'mech.pending',
              icon: 'line',
              pendingKey: 'mech.pending.tooltip',
              command: 'SHOULD_NOT_APPEAR',
            },
            { id: 'no-token', labelKey: 'mech.none', icon: 'line' },
            { id: 'standard-view', labelKey: 'mech.view', icon: 'view', standardView: 'TOP' },
            { id: 'line', labelKey: 'mech.cmd.line', icon: 'line', command: 'LINE' },
            { id: 'layer-action', labelKey: 'mech.act.layer', icon: 'layers', action: 'layerPalette' },
            {
              id: 'split',
              labelKey: 'mech.split',
              icon: 'export',
              action: 'exportMenu',
              variants: [
                { id: 'variant-x', labelKey: 'mech.variant', icon: 'export', command: 'EXPORT DXF' },
                { id: 'variant-pending', labelKey: 'mech.variant.p', icon: 'export', pendingKey: 'mech.pending.tooltip' },
              ],
            },
          ],
          subgroups: [
            {
              id: 'sub',
              titleKey: 'mech.sub',
              items: [
                { id: 'circle', labelKey: 'mech.cmd.circle', icon: 'circle', command: 'CIRCLE' },
                { id: 'line-again', labelKey: 'mech.line.again', icon: 'line', command: 'LINE' },
              ],
            },
          ],
        },
      ],
    },
    {
      id: 'tab-b',
      labelKey: 'mech.tab.b',
      panels: [
        {
          id: 'panel-b1',
          titleKey: 'mech.panel.b1',
          items: [
            { id: 'line-later', labelKey: 'mech.line.later', icon: 'line', command: 'LINE' },
            { id: 'layer-later', labelKey: 'mech.layer.later', icon: 'layers', action: 'layerPalette' },
            { id: 'zoom', labelKey: 'mech.zoom', icon: 'zoom', command: '  zoom in ' },
            { id: 'plugin-row', labelKey: 'plugin.synthetic', label: 'Plugin Rows', icon: 'star', command: 'PLUGIN_CMD' },
          ],
        },
      ],
    },
  ];
}

test('the browser collects real command/action rows from tabs, subgroups and variants in order', () => {
  const entries = ribbonCommandEntries(fixtureTabs());
  const projected = entries.map(entry => ({
    kind: entry.kind,
    value: entry.kind === 'command' ? entry.command : entry.action,
    id: entry.id,
    category: entry.category,
  }));
  assert.deepEqual(projected, [
    { kind: 'command', value: 'LINE', id: 'line', category: 'mech.tab.a' },
    { kind: 'action', value: 'layerPalette', id: 'layer-action', category: 'mech.tab.a' },
    { kind: 'action', value: 'exportMenu', id: 'split', category: 'mech.tab.a' },
    { kind: 'command', value: 'EXPORT DXF', id: 'variant-x', category: 'mech.tab.a' },
    { kind: 'command', value: 'CIRCLE', id: 'circle', category: 'mech.tab.a' },
    { kind: 'command', value: 'ZOOM IN', id: 'zoom', category: 'mech.tab.b' },
    { kind: 'command', value: 'PLUGIN_CMD', id: 'plugin-row', category: 'mech.tab.b' },
  ]);
  assert.equal(entries.some(entry => entry.id === 'pending-command'), false, 'pending rows never appear');
  assert.equal(entries.some(entry => entry.id === 'variant-pending'), false, 'pending variants never appear');
  assert.equal(entries.some(entry => entry.id === 'no-token'), false, 'rows without a dispatch token never appear');
  assert.equal(entries.some(entry => entry.id === 'standard-view'), false, 'standard views are not command/action rows');
  const line = entries.find(entry => entry.kind === 'command' && entry.command === 'LINE');
  assert.equal(line.id, 'line', 'the first occurrence wins the dedup');
  assert.equal(line.labelKey, 'mech.cmd.line');
  assert.equal(line.category, 'mech.tab.a');
  const plugin = entries.find(entry => entry.id === 'plugin-row');
  assert.equal(plugin.label, 'Plugin Rows', 'a literal plugin label is preserved');
  assert.equal(Object.isFrozen(entries), true, 'the entry list is frozen');
  assert.equal(Object.isFrozen(line), true, 'entries are frozen');
  assert.deepEqual(ribbonCommandEntries([]), [], 'no tabs yields no rows');
});

test('search matches id, labelKey, token, literal label and the localized label', () => {
  const entries = ribbonCommandEntries(fixtureTabs());
  const ids = (rows) => rows.map(entry => entry.id);
  assert.deepEqual(ids(filterRibbonCommandEntries(entries, '', localize)), ids(entries), 'empty query keeps every row');
  assert.equal(filterRibbonCommandEntries(entries, '   ', localize), entries, 'blank query returns the same list');
  assert.deepEqual(ids(filterRibbonCommandEntries(entries, 'LINE', localize)), ['line']);
  assert.deepEqual(ids(filterRibbonCommandEntries(entries, 'circle', localize)), ['circle']);
  assert.deepEqual(ids(filterRibbonCommandEntries(entries, 'mech.act.layer', localize)), ['layer-action']);
  assert.deepEqual(ids(filterRibbonCommandEntries(entries, 'layer-action', localize)), ['layer-action']);
  assert.deepEqual(ids(filterRibbonCommandEntries(entries, ' 划线 ', localize)), ['line'], 'localized label matches');
  assert.deepEqual(ids(filterRibbonCommandEntries(entries, 'Plugin', localize)), ['plugin-row'], 'literal label matches');
  assert.deepEqual(ids(filterRibbonCommandEntries(entries, '__no_such__', localize)), []);
  assert.equal(
    ribbonCommandEntryMatches(entries[0], 'mech.tab', localize),
    false,
    'search fields are id, labelKey, token and labels, not the source tab',
  );
});

test('the mechanical tabs produce a real, deduplicated command browser including LINE', () => {
  const entries = ribbonCommandEntries(MECHANICAL_RIBBON_TABS);
  assert.ok(entries.length > 40, `the mechanical tabs contribute ${entries.length} rows`);
  const seen = new Set();
  const tabKeys = new Set(MECHANICAL_RIBBON_TABS.map(tab => tab.labelKey));
  for (const entry of entries) {
    assert.ok(entry.kind === 'command' || entry.kind === 'action');
    const value = entry.kind === 'command' ? entry.command : entry.action;
    assert.ok(typeof value === 'string' && value.length > 0);
    const key = `${entry.kind}:${value}`;
    assert.equal(seen.has(key), false, `duplicate ${key}`);
    seen.add(key);
    assert.ok(tabKeys.has(entry.category), `${entry.id} names a real source tab`);
    assert.ok(typeof entry.icon === 'string' && entry.icon.length > 0);
    assert.ok(typeof entry.labelKey === 'string' && entry.labelKey.length > 0);
  }
  assert.equal(
    entries.filter(entry => entry.kind === 'command' && entry.command === 'LINE').length,
    1,
    'LINE appears once even when the same command is offered in several panels',
  );
  assert.ok(entries.some(entry => entry.kind === 'command' && entry.command === 'LINE'));
});

test('command rows use canCommand; action rows stay enabled', () => {
  const entries = ribbonCommandEntries(fixtureTabs());
  const command = entries.find(entry => entry.kind === 'command' && entry.command === 'LINE');
  const action = entries.find(entry => entry.kind === 'action' && entry.action === 'layerPalette');
  assert.equal(ribbonCommandEntryEnabled(command, () => false), false);
  assert.equal(ribbonCommandEntryEnabled(command, () => true), true);
  assert.equal(ribbonCommandEntryEnabled(action, () => false), true, 'chrome-local actions stay enabled');
});

test('the browser helper adds no command, IPC, storage, network, React or CJK', async () => {
  const source = await readModule(HELPER);
  for (const token of [
    'invoke(',
    'queueCadCommand',
    'cad_command',
    'fetch(',
    'XMLHttpRequest',
    'localStorage',
    'sessionStorage',
    'indexedDB',
    '@tauri-apps',
    "from 'react'",
    'MECHANICAL_RIBBON_TABS',
  ]) {
    assert.equal(source.includes(token), false, `helper must not use ${token}`);
  }
  assert.equal(/[\u3400-\u9fff\uf900-\ufaff]/.test(source), false, 'no hardcoded CJK');
  assert.equal(/command:\s*'[^']+'/.test(source), false, 'no hardcoded command token');
  assert.equal(/action:\s*'[^']+'/.test(source), false, 'no hardcoded action token');
});

test('the dialog adds a CommandManager/Commands tablist with the default page unchanged', async () => {
  const source = await readModule(DIALOG);
  assert.ok(source.includes("const [activeTab, setActiveTab] = useState<CustomizeTabId>('commandmanager');"));
  assert.ok(source.includes("{ id: 'commandmanager', labelKey: 'ribbon.customize_commandmanager_tab' }"));
  assert.ok(source.includes("{ id: 'commands', labelKey: 'ribbon.customize_commands_tab' }"));
  assert.ok(source.includes("{ id: 'toolbars', labelKey: 'ribbon.customize_toolbars_tab' }"));
  assert.ok(
    source.indexOf("labelKey: 'ribbon.customize_commandmanager_tab'") <
      source.indexOf("labelKey: 'ribbon.customize_commands_tab'") &&
      source.indexOf("labelKey: 'ribbon.customize_commands_tab'") <
        source.indexOf("labelKey: 'ribbon.customize_toolbars_tab'"),
    'the tab order is CommandManager → Commands → Toolbars',
  );
  assert.ok(source.includes('role="tablist"'));
  assert.ok(source.includes('role="tab"'));
  assert.ok(source.includes('aria-selected={selected}'));
  assert.ok(source.includes('aria-controls={`cm-customize-view-panel-${tab.id}`}'));
  assert.ok(source.includes('role="tabpanel"'));
  assert.ok(source.includes('aria-labelledby="cm-customize-view-tab-commandmanager"'));
  assert.ok(source.includes('aria-labelledby="cm-customize-view-tab-commands"'));
  assert.ok(source.includes('aria-labelledby="cm-customize-view-tab-toolbars"'));
  assert.ok(source.includes("if (event.key === 'ArrowRight')"));
  assert.ok(source.includes("if (event.key === 'ArrowLeft')"));
  assert.ok(source.includes("else if (event.key === 'Home')"));
  assert.ok(source.includes("else if (event.key === 'End')"));
  assert.ok(source.includes('aria-label={t(\'ribbon.tabs_label\')}'));
  assert.ok(source.includes("{activeTab === 'commandmanager' ? ("));
  // The existing Customize page keeps every section and store call.
  for (const marker of [
    'const realTabs = useMemo(() => orderedRibbonTabs(tabs, snapshot.order), [tabs, snapshot.order]);',
    '() => ribbonTabVisibilityItems(realTabs, snapshot.hiddenIds),',
    'const resetRow = ribbonResetItem(snapshot, customTabs.tabs.length > 0);',
    'toggleLargeButtons()',
    'setCommandManagerEnabled(event.target.checked)',
    'setHiddenIds(next)',
    'setTabOrder(next)',
    'setShowOnSelection(event.target.checked)',
    '<h3 id="cm-customize-context-toolbar-title">{t(\'mechanical.context_toolbar.section\')}</h3>',
  ]) {
    assert.ok(source.includes(marker), `the existing page keeps ${marker}`);
  }
  assert.equal(source.includes('MECHANICAL_RIBBON_TABS'), false, 'no hardcoded tab list');
  assert.equal(source.includes('MECHANICAL_SIMPLIFIED_RIBBON_TABS'), false, 'no simplified branch');
  assert.equal(/[\u3400-\u9fff\uf900-\ufaff]/.test(source), false, 'no hardcoded CJK');
});

test('the Toolbars page owns the Context Toolbar and Quick Access Toolbar settings', async () => {
  const source = await readModule(DIALOG);
  const commandManagerPage = between(
    source,
    "{activeTab === 'commandmanager' ? (",
    "{activeTab === 'commands' ? (",
  );
  assert.equal(commandManagerPage.includes('contextToolbar'), false, 'the Context Toolbar section left the CommandManager page');
  assert.equal(commandManagerPage.includes('show_on_selection'), false);
  for (const marker of [
    'toggleRibbonTabVisibility(realTabs, snapshot.hiddenIds, tab.id)',
    'moveRibbonTabOrder(realTabs, snapshot.order, tab.id,',
    'toggleLargeButtons()',
    'setCommandManagerEnabled(event.target.checked)',
  ]) {
    assert.ok(commandManagerPage.includes(marker), `the CommandManager page keeps ${marker}`);
  }
  const commandsPage = between(
    source,
    "{activeTab === 'commands' ? (",
    "{activeTab === 'toolbars' ? (",
  );
  assert.ok(commandsPage.includes('onClick={() => runEntry(entry)}'), 'the Commands page still runs rows');

  const toolbarsPage = between(
    source,
    "{activeTab === 'toolbars' ? (",
    '<footer className="cm-customize__footer">',
  );
  assert.ok(toolbarsPage.includes('id="cm-customize-view-panel-toolbars"'));
  assert.ok(toolbarsPage.includes('role="tabpanel"'));
  assert.ok(toolbarsPage.includes('aria-labelledby="cm-customize-view-tab-toolbars"'));
  for (const marker of [
    'aria-labelledby="cm-customize-context-toolbar-title"',
    "t('mechanical.context_toolbar.section')",
    'checked={contextToolbar.showOnSelection}',
    'onChange={event => setShowOnSelection(event.target.checked)}',
    "t('mechanical.context_toolbar.show_on_selection')",
    'checked={contextToolbar.showQuickConfigurations}',
    'onChange={event => setShowQuickConfigurations(event.target.checked)}',
    "t('mechanical.context_toolbar.show_quick_configurations')",
    'checked={contextToolbar.showQuickMates}',
    'onChange={event => setShowQuickMates(event.target.checked)}',
    "t('mechanical.context_toolbar.show_quick_mates')",
    'checked={contextToolbar.showFlipAlignmentLockRotation}',
    'onChange={event => setShowFlipAlignmentLockRotation(event.target.checked)}',
    "t('mechanical.context_toolbar.show_flip_alignment_lock_rotation')",
    "t('qat.label')",
    'checked={shell.toolbarVisible}',
    'disabled={shell.viewerMode}',
    "aria-label={t('draw.kind.toolbar')}",
    "<span>{t('draw.kind.toolbar')}</span>",
    "shell.runCommand(shell.toolbarVisible ? '-TOOLBAR HIDE' : 'TOOLBAR')",
    'if (shell.viewerMode) return;',
    "t('ribbon.reset_toolbars_defaults')",
    'disabled={shell.viewerMode || toolbarsAtDefaults}',
    'onClick={resetToolbarsToDefaults}',
    'aria-labelledby="cm-customize-lock-title"',
    'checked={ribbonFloat.locked}',
    'onChange={event => setRibbonFloatLock(event.target.checked)}',
    "t('ribbon.lock_commandmanager')",
  ]) {
    assert.ok(toolbarsPage.includes(marker), `the Toolbars page carries ${marker}`);
  }
  for (const marker of [
    'const QAT_SHOW_COMMAND = \'TOOLBAR\';',
    'resetContextToolbar();',
    'if (!shell.toolbarVisible) shell.runCommand(QAT_SHOW_COMMAND);',
  ]) {
    assert.ok(source.includes(marker), `the reset wiring keeps ${marker}`);
  }
  assert.match(
    source,
    /const toolbarsAtDefaults = contextToolbar\.showOnSelection\s*&& contextToolbar\.showQuickConfigurations\s*&& contextToolbar\.showQuickMates\s*&& contextToolbar\.showFlipAlignmentLockRotation\s*&& contextToolbar\.showInShortcutMenu\s*&& shell\.toolbarVisible\s*&& qatLocation\.location === 'menuBar';/,
    'Reset to Defaults is disabled only when both Context Toolbar preferences and the QAT visibility/location are at their defaults',
  );
  assert.equal(
    [...toolbarsPage.matchAll(/runCommand\(/g)].length,
    1,
    'the Quick Access Toolbar checkbox is the only in-page dispatch; Reset to Defaults calls the shared handler',
  );
  assert.equal(toolbarsPage.includes('localStorage'), false);
  assert.equal(toolbarsPage.includes('invoke('), false);
});

test('the Toolbars page lock checkbox is real, writes only the float store and is never falsely disabled', async () => {
  const source = await readModule(DIALOG);
  assert.ok(source.includes("from './ribbon-float-store.ts';"), 'the dialog reads the shared float store');
  assert.ok(source.includes('subscribeRibbonFloat'), 'the dialog subscribes to float/lock changes');
  assert.ok(
    source.includes('const ribbonFloat = useSyncExternalStore('),
    'the dialog mirrors the float snapshot like the other session stores',
  );
  assert.ok(source.includes('ribbonFloatSnapshot'), 'the dialog uses the stable snapshot reader');
  assert.ok(source.includes('setRibbonFloatLock'), 'the checkbox calls the real lock helper');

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
  assert.ok(lockSection.includes('checked={ribbonFloat.locked}'), 'the checkbox mirrors the real lock state');
  assert.ok(
    lockSection.includes('onChange={event => setRibbonFloatLock(event.target.checked)}'),
    'the checkbox writes the real lock state',
  );
  assert.ok(lockSection.includes("t('ribbon.lock_commandmanager')"), 'the checkbox uses the new catalog key');
  assert.equal(lockSection.includes('disabled'), false, 'the lock checkbox has no false disabled state');
  assert.equal(lockSection.includes('runCommand'), false, 'locking dispatches no CAD command');
  assert.equal(lockSection.includes('localStorage'), false, 'locking uses no storage');
  assert.equal(lockSection.includes('invoke('), false, 'locking uses no IPC');

  const resetBody = between(source, 'function resetToolbarsToDefaults(): void {', 'function onTabKeyDown');
  assert.equal(resetBody.includes('setRibbonFloatLock'), false, 'Reset to Defaults keeps its Context Toolbar + QAT scope');
  assert.equal(resetBody.includes('resetRibbonFloat'), false, 'Reset to Defaults does not reset the CommandManager lock');
});

test('the Commands page searches the real rows and renders icon, label, token and Run', async () => {
  const source = await readModule(DIALOG);
  for (const marker of [
    'const commandEntries = useMemo(() => ribbonCommandEntries(tabs), [tabs]);',
    'filterRibbonCommandEntries(commandEntries, query, t)',
    "t('ribbon.command_search')",
    "t('ribbon.command_search_placeholder')",
    'type="search"',
    'value={query}',
    'onChange={event => setQuery(event.target.value)}',
    '{visibleCommands.length === 0 ? (',
    'role="status"',
    "t('ribbon.command_empty')",
    '{visibleCommands.map(entry => {',
    'const label = itemLabel(t, entry);',
    'const token = entry.kind === \'command\' ? entry.command : entry.action;',
    "const enabled = ribbonCommandEntryEnabled(entry, shell.canCommand);",
    '<Icon name={entry.icon} size={15} />',
    '{label}',
    '{token}',
    'data-command-token={token}',
    'disabled={!enabled}',
    "t('ribbon.command_run')",
    'onClick={() => runEntry(entry)}',
  ]) {
    assert.ok(source.includes(marker), `the Commands page carries ${marker}`);
  }
  assert.equal(source.includes("runCommand('"), false, 'no hard-coded command token');
  assert.equal(source.includes("runAction('"), false, 'no hard-coded action token');
});

test('Run goes through the shared shell, closes the dialog and adds no IPC/storage path', async () => {
  const source = await readModule(DIALOG);
  const start = source.indexOf('function runEntry');
  const end = source.indexOf('function onTabKeyDown');
  assert.ok(start > 0 && end > start, 'the run handler exists');
  const runBody = source.slice(start, end);
  const guardAt = runBody.indexOf('if (!ribbonCommandEntryEnabled(entry, shell.canCommand)) return;');
  const commandAt = runBody.indexOf("entry.kind === 'command'");
  const runCommandAt = runBody.indexOf('shell.runCommand(entry.command)');
  const runActionAt = runBody.indexOf('shell.runAction(entry.action)');
  const closeAt = runBody.indexOf('onClose();');
  assert.ok(guardAt >= 0, 'the shared admission gates commands');
  assert.ok(commandAt > guardAt && runCommandAt > commandAt, 'commands use the shared command funnel');
  assert.ok(runActionAt > runCommandAt, 'actions use the shared action funnel');
  assert.ok(closeAt > runActionAt, 'the dialog closes after dispatch');
  assert.equal(
    [...source.matchAll(/runCommand\(/g)].length,
    3,
    'the Commands Run, the Quick Access Toolbar toggle and Reset to Defaults are the only command call sites',
  );
  assert.ok(
    source.includes("shell.runCommand(shell.toolbarVisible ? '-TOOLBAR HIDE' : 'TOOLBAR')"),
    'the Quick Access Toolbar toggle reuses the real TOOLBAR pair',
  );
  assert.equal(/[A-Za-z0-9_]runCommand/.test(source), false, 'no second runCommand helper');
  assert.ok(source.includes('const shell = useShell();'));

  for (const token of [
    'invoke(',
    'queueCadCommand',
    'submitCommand',
    'cad_command',
    'fetch(',
    'XMLHttpRequest',
    'localStorage',
    'sessionStorage',
    'indexedDB',
    '@tauri-apps',
  ]) {
    assert.equal(source.includes(token), false, `dialog must not add ${token}`);
  }
});

test('Escape, backdrop, close button and focus restoration still behave the same', async () => {
  const source = await readModule(DIALOG);
  for (const marker of [
    'previousFocus.current = document.activeElement;',
    'dialogRef.current?.focus?.({ preventScroll: true });',
    'previous instanceof HTMLElement && previous.isConnected',
    "if (event.key !== 'Escape' || event.isComposing) return;",
    'window.addEventListener(\'keydown\', onKeyDown, true);',
    'window.removeEventListener(\'keydown\', onKeyDown, true);',
    'event.preventDefault();',
    'event.stopPropagation();',
    'onPointerDown={event => { if (event.target === event.currentTarget) onClose(); }}',
    'onClick={onClose}',
    "role=\"dialog\"",
    'aria-modal="true"',
    'aria-labelledby="cm-customize-title"',
    'return createPortal(',
    'document.body,',
  ]) {
    assert.ok(source.includes(marker), `the dialog keeps ${marker}`);
  }
});

test('the new catalog keys exist in both catalogs with the requested values', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  assert.deepEqual(Object.keys(zh).sort(), Object.keys(en).sort(), 'both catalogs keep the same key set');
  assert.equal(zh['ribbon.customize_commandmanager_tab'], 'CommandManager');
  assert.equal(en['ribbon.customize_commandmanager_tab'], 'CommandManager');
  assert.equal(zh['ribbon.customize_commands_tab'], '命令');
  assert.equal(en['ribbon.customize_commands_tab'], 'Commands');
  assert.equal(zh['ribbon.customize_toolbars_tab'], '工具栏');
  assert.equal(en['ribbon.customize_toolbars_tab'], 'Toolbars');
  assert.equal(zh['ribbon.command_search'], '搜索命令');
  assert.equal(en['ribbon.command_search'], 'Search commands');
  assert.equal(zh['ribbon.command_search_placeholder'], '搜索命令或操作');
  assert.equal(en['ribbon.command_search_placeholder'], 'Search commands or actions');
  assert.equal(zh['ribbon.command_run'], '运行');
  assert.equal(en['ribbon.command_run'], 'Run');
  assert.equal(zh['ribbon.command_empty'], '没有匹配的命令。');
  assert.equal(en['ribbon.command_empty'], 'No commands match your search.');
  assert.equal(zh['ribbon.customize_commandmanager'], '自定义 CommandManager...', 'the existing title key is unchanged');
  assert.equal(en['ribbon.customize_commandmanager'], 'Customize CommandManager...');
  assert.equal(zh['ribbon.reset_toolbars_defaults'], '恢复默认值');
  assert.equal(en['ribbon.reset_toolbars_defaults'], 'Reset to Defaults');
  assert.equal(zh['ribbon.lock_commandmanager'], '锁定 CommandManager 和工具栏');
  assert.equal(en['ribbon.lock_commandmanager'], 'Lock CommandManager and toolbars');
});

test('the customize stylesheet stays mechanical-scoped with tabs, scroll, focus and disabled states', async () => {
  const css = await readModule(CSS);
  const clean = css.replace(/\/\*[\s\S]*?\*\//g, '');
  const selectors = [];
  for (const match of clean.matchAll(/([^{}]+)\{/g)) selectors.push(match[1].trim());
  const customizeSelectors = selectors.filter(selector => selector.includes('.cm-customize'));
  assert.ok(customizeSelectors.length > 0);
  for (const selector of customizeSelectors) {
    assert.ok(
      selector.startsWith(':root[data-domain="mechanical"]'),
      `every customize selector is mechanical-scoped: ${selector}`,
    );
  }
  for (const selector of [
    '.cm-customize__tabs',
    '.cm-customize__tab',
    '.cm-customize__tab:focus-visible',
    '.cm-customize__tab.is-selected',
    '.cm-customize__page',
    '.cm-customize__search',
    '.cm-customize__empty',
    '.cm-customize__commands-list',
    '.cm-customize__command',
    '.cm-customize__command-token',
    '.cm-customize__run:disabled',
  ]) {
    assert.ok(clean.includes(selector), `the stylesheet styles ${selector}`);
  }
  assert.ok(clean.includes(':focus-visible'), 'keyboard focus is visible');
  assert.ok(clean.includes(':disabled'), 'disabled controls are styled');
  assert.ok(clean.includes('overflow-y: auto;'), 'the command list scrolls');
  assert.ok(clean.includes('max-height:'), 'tall lists stay within the viewport');
  assert.ok(clean.includes('@media (max-width: 1024px)'), 'compact layout keeps the list usable');
  assert.equal(/--ribbon-[a-z0-9-]+\s*:/.test(clean), false, 'no shared ribbon token is redefined');
});

test('the helper, dialog, stylesheet and this suite stay within the file-size gate', async () => {
  const files = [
    ['ribbon-command-browser.ts', await readModule(HELPER)],
    ['CommandManagerCustomizeDialog.tsx', await readModule(DIALOG)],
    ['commandmanager-customize.css', await readModule(CSS)],
    ['this suite', await readFile(new URL(import.meta.url), 'utf8')],
  ];
  for (const [label, text] of files) {
    const lines = text.endsWith('\n') ? text.slice(0, -1).split('\n').length : text.split('\n').length;
    assert.ok(lines > 0 && lines <= 1000, `${label} has ${lines} lines`);
  }
});
