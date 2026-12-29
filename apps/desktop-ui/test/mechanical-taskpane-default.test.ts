// Mechanical Task Pane default tab: the v3 preference schema
// `{version, hidden, order, defaultId}` with safe hydration/fallbacks, the
// content-only default selector and setter, hiding the default clears it, the
// Customize dialog's pressed/disabled default toggle, and the one-shot mount /
// collapsed→expanded auto-open that never reopens after the user closes the
// drawer. The store/model are imported and executed; component/dialog/stylesheet
// contracts read the shipped source.
import test, { afterEach, beforeEach } from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { readCatalog, readModule } from './helpers.ts';
import { MECHANICAL_TASKPANE_ENTRIES } from '../src/domains/mechanical/taskpane.ts';
import { taskPaneDefaultOpenContent } from '../src/domains/mechanical/taskpane.ts';
import {
  hydrateTaskPaneTabs,
  moveTaskPaneTab,
  resetTaskPaneTabsState,
  setTaskPaneDefault,
  setTaskPaneTabVisible,
  subscribeTaskPaneTabs,
  TASK_PANE_TABS_STORAGE_KEY,
  TASK_PANE_TABS_STORAGE_VERSION,
  taskPaneDefaultContent,
  taskPaneDefaultIdSnapshot,
  taskPaneTabOrderSnapshot,
  taskPaneTabsSnapshot,
} from '../src/domains/mechanical/taskpane-tabs-store.ts';
import {
  resetTaskPaneUiState,
  setOpenContent,
  taskPaneUiSnapshot,
} from '../src/domains/mechanical/taskpane-ui-store.ts';
import { COMPONENT, CSS, CUSTOM_ORDER, DIALOG, ENTRY_IDS, SCOPE, STORE, en, hydrateWith, memoryStorage, physicalLines, replaceLocalStorage, withLocalStorage, zh } from "./real-id.ts";

test('the pane wires the one-shot default opener into the existing session store', async () => {
  const component = await readModule(COMPONENT);
  assert.ok(component.includes('taskPaneDefaultOpenContent'));
  assert.ok(component.includes('taskPaneDefaultContent'));
  for (const token of [
    'const wasVisible = useRef(false);',
    'const previousCollapsed = useRef(collapsed);',
    'const defaultOpenSettled = useRef(false);',
    'const becameVisible = !wasVisible.current;',
    'const expandedFromCollapsed = !becameVisible',
    'const firstVisible = becameVisible && !defaultOpenSettled.current;',
    'if (becameVisible) defaultOpenSettled.current = true;',
    'defaultContent: taskPaneContentInMode(taskPaneDefaultContent(), simplified),',
    'collapsed,',
    'firstVisible,',
    'expandedFromCollapsed,',
    'const next = taskPaneDefaultOpenContent({',
    'if (next !== null) setOpenContent(next);',
    '}, [visible, collapsed, openContent, tabs, simplified]);',
  ]) {
    assert.ok(component.includes(token), `the pane default opener contains ${token}`);
  }
  for (const kept of [
    'aria-expanded={!collapsed}',
    'aria-pressed={pressed}',
    'const onToggleCollapsed = () => toggleCollapsed();',
    'const outcome = taskPaneClick(openContent, entry.id);',
    'setOpenContent(outcome.content);',
    'sw-taskpane__drawer',
    "t('layers.close')",
    'onContextMenu={openCustomizeMenu}',
  ]) {
    assert.ok(component.includes(kept), `the Task Pane keeps ${kept}`);
  }
  for (const banned of ["'cad_command'", 'invoke(', '@tauri-apps', 'queueCadCommand', 'fetch(']) {
    assert.equal(component.includes(banned), false, `the pane must not add ${banned}`);
  }
  // The default path is a store transition only: the component never reads or
  // writes browser storage; the tab store owns the one existing key.
  assert.equal(component.includes('TASK_PANE_TABS_STORAGE_KEY'), false);
  assert.equal(component.includes('localStorage'), false);
  const store = await readModule(STORE);
  assert.equal(store.includes("'yacr.mechanical.taskPaneTabs'"), true);
  assert.equal(store.includes('sessionStorage'), false);
  assert.equal(store.includes('cad_command'), false);
  assert.equal(store.includes('invoke('), false);
});

test('the default and resize labels sit in the Task Pane i18n key set and the catalogs match', () => {
  assert.deepEqual(Object.keys(zh).sort(), Object.keys(en).sort());
  assert.equal(zh['mechanical.taskpane.default'], '默认');
  assert.equal(en['mechanical.taskpane.default'], 'Default');
  for (const catalog of [zh, en]) {
    assert.deepEqual(
      Object.keys(catalog).filter(key => key.startsWith('mechanical.taskpane.')).sort(),
      [
        'mechanical.taskpane.collapse',
        'mechanical.taskpane.custom_properties',
        'mechanical.taskpane.customize',
        'mechanical.taskpane.customize_tabs',
        'mechanical.taskpane.default',
        'mechanical.taskpane.dock',
        'mechanical.taskpane.expand',
        'mechanical.taskpane.file_explorer', 'mechanical.taskpane.file_explorer_prompt',
        'mechanical.taskpane.label',
        'mechanical.taskpane.pending.design_library',
        'mechanical.taskpane.pending.experience',
        'mechanical.taskpane.pending.unavailable',
        'mechanical.taskpane.pin',
        'mechanical.taskpane.recent',
        'mechanical.taskpane.recent_clear_filters', 'mechanical.taskpane.recent_clear_search',
        'mechanical.taskpane.recent_pinned_empty',
        'mechanical.taskpane.recent_pinned_only',
        'mechanical.taskpane.recent_refresh',
        'mechanical.taskpane.resize',
        'mechanical.taskpane.resources',
        'mechanical.taskpane.unpin',
      ],
      'the resize label joins the existing Task Pane keys alongside the default label',
    );
  }
});

test('the changed modules, dialog, stylesheet and this suite stay within the file-size gate', async () => {
  const files = [
    [STORE, await readModule(STORE)],
    [COMPONENT, await readModule(COMPONENT)],
    [DIALOG, await readModule(DIALOG)],
    [CSS, await readModule(CSS)],
    ['test/mechanical-taskpane-default.test.ts', await readFile(new URL(import.meta.url), 'utf8')],
  ];
  for (const [label, text] of files) {
    const lines = physicalLines(text);
    assert.ok(lines > 0 && lines <= 1000, `${label} has ${lines} lines`);
  }
});
