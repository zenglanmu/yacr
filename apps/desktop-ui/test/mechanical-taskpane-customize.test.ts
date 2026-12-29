// Mechanical Task Pane tab customization: the hidden set, order and default id
// persisted under one versioned localStorage key (with safe hydrate and
// fallbacks), the last-visible guard, hiding the open content closes the
// drawer, hiding the default content clears the default, the shared ContextMenu
// "Customize…" row on a tab/title right-click, the Customize Task Pane Tabs
// dialog (all twelve real entries, checkbox = visible, last visible disabled,
// content-only default toggle), the mechanical-scoped dialog stylesheet, the
// bilingual labels and the unchanged rail/drawer geometry. The store is
// imported and executed with an injected global localStorage;
// component/dialog/stylesheet contracts read the shipped source.
import test, { afterEach, beforeEach } from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { readCatalog, readModule } from './helpers.ts';
import { MECHANICAL_TASKPANE_ENTRIES } from '../src/domains/mechanical/taskpane.ts';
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
  taskPaneTabVisible,
  taskPaneTabsSnapshot,
  toggleTaskPaneTabVisible,
} from '../src/domains/mechanical/taskpane-tabs-store.ts';
import {
  resetTaskPaneUiState,
  setOpenContent,
  taskPaneUiSnapshot,
  toggleCollapsed,
} from '../src/domains/mechanical/taskpane-ui-store.ts';
import { COMPONENT, CSS, CUSTOM_ORDER, DIALOG, ENTRY_IDS, RAIL_CSS, SCOPE, STORE, en, memoryStorage, physicalLines, replaceLocalStorage, scopedRules, stripComments, withLocalStorage, zh } from "./twelve-real.ts";

test('both catalogs carry the two new customize labels and the same Task Pane key set', async () => {
  assert.deepEqual(Object.keys(zh).sort(), Object.keys(en).sort());
  assert.equal(zh['mechanical.taskpane.customize'], '自定义…');
  assert.equal(en['mechanical.taskpane.customize'], 'Customize…');
  assert.equal(zh['mechanical.taskpane.customize_tabs'], '自定义任务窗格选项卡');
  assert.equal(en['mechanical.taskpane.customize_tabs'], 'Customize Task Pane Tabs');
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
        'mechanical.taskpane.expand', 'mechanical.taskpane.file_explorer', 'mechanical.taskpane.file_explorer_prompt',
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
  for (const entry of MECHANICAL_TASKPANE_ENTRIES) {
    assert.equal(typeof zh[entry.labelKey], 'string', `zh-CN is missing ${entry.labelKey}`);
    assert.equal(typeof en[entry.labelKey], 'string', `en is missing ${entry.labelKey}`);
  }
  assert.equal(typeof zh['layers.close'], 'string');
  assert.equal(typeof en['layers.close'], 'string');
});

test('the changed modules and this suite stay within the file-size gate', async () => {
  const files = [
    [STORE, await readModule(STORE)],
    [COMPONENT, await readModule(COMPONENT)],
    [DIALOG, await readModule(DIALOG)],
    [CSS, await readModule(CSS)],
    ['test/mechanical-taskpane-customize.test.ts', await readFile(new URL(import.meta.url), 'utf8')],
  ];
  for (const [label, text] of files) {
    const lines = physicalLines(text);
    assert.ok(lines > 0 && lines <= 1000, `${label} has ${lines} lines`);
  }
});
