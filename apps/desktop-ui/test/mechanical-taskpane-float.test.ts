// Mechanical Task Pane floating mode: the session float store (default docked
// at 0,0, set/toggle/dock/position/reset, immutable snapshots, no storage),
// the pure drag threshold and viewport clamp (threshold 5px, pointer delta
// anchored at the dock/title origin, viewport edges and title-row visibility),
// and the component/stylesheet contracts: title-bar pointer capture drag
// (threshold before detaching), floating title-bar move, dock button with the
// new `mechanical.taskpane.dock` label, double-click toggle, inline left/top +
// `is-floating` class on the dock root, docked default geometry preserved,
// hidden/unmount reset, no new command/IPC/storage, scoped CSS and bilingual
// catalogs. The pure modules/store are imported and executed; component and
// stylesheet contracts read the shipped source.
import test, { afterEach, beforeEach } from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { readCatalog, readModule } from './helpers.ts';
import {
  TASK_PANE_DRAG_THRESHOLD,
  TASK_PANE_FLOAT_EDGE,
  TASK_PANE_FLOAT_MIN_VISIBLE,
  TASK_PANE_FLOAT_WIDTH_DEFAULT,
  clampTaskPaneFloatPosition,
  dragTaskPaneFloatPosition,
  taskPaneDragExceeded,
} from '../src/domains/mechanical/taskpane-float.ts';
import {
  TASK_PANE_FLOAT_STORAGE_KEY,
  TASK_PANE_FLOAT_STORAGE_VERSION,
  dockTaskPane,
  hydrateTaskPaneFloat,
  resetTaskPaneFloatState,
  setTaskPaneFloatPosition,
  setTaskPaneFloating,
  subscribeTaskPaneFloat,
  taskPaneFloatSnapshot,
  toggleTaskPaneFloating,
} from '../src/domains/mechanical/taskpane-float-store.ts';
import {
  resetTaskPaneUiState,
  setOpenContent,
} from '../src/domains/mechanical/taskpane-ui-store.ts';
import { COMPONENT, CSS, FLOAT, FLOATING_SELECTOR, SCOPE, STORE, between, blockFor, en, hydrateWith, memoryStorage, physicalLines, replaceLocalStorage, scopedRules, stripComments, withLocalStorage, zh } from "./constants-describe.ts";

test('the floating stylesheet is mechanical-scoped, fixed and preserves the docked geometry', async () => {
  const css = await readModule(CSS);
  const rules = scopedRules(css);
  for (const { selector } of rules) {
    for (const part of selector.split(',')) {
      assert.ok(part.trim().startsWith(SCOPE), `unscoped selector: ${part.trim()}`);
      assert.ok(part.includes('.sw-taskpane'), `not a Task Pane selector: ${part.trim()}`);
    }
  }
  const floating = blockFor(css, FLOATING_SELECTOR);
  for (const declaration of [
    'position: fixed;',
    'z-index: 30;',
    'height: auto;',
    'max-height: calc(100vh - 16px);',
    'max-width: calc(100vw - 16px);',
    'padding-top: 0;',
    'border-radius: 4px;',
    'box-shadow: 0 8px 24px rgba(0, 0, 0, 0.25);',
    'overflow: hidden;',
  ]) {
    assert.ok(floating.includes(declaration), `the floating dock sets ${declaration}`);
  }
  for (const rule of rules) {
    if (rule.selector === FLOATING_SELECTOR) continue;
    assert.equal(rule.body.includes('position: fixed'), false, `only floating is fixed: ${rule.selector}`);
    assert.equal(rule.body.includes('z-index:'), false, `only floating sets z-index: ${rule.selector}`);
  }
  assert.equal(stripComments(css).includes('position: absolute'), false, 'no absolute overlay is introduced');

  const rail = blockFor(css, `${SCOPE} .sw-taskpane`);
  assert.ok(rail.includes('flex: 0 0 26px;'), 'the docked rail stays 26px');
  assert.ok(rail.includes('width: 26px;'));
  assert.ok(rail.includes('overflow-y: auto;'));
  const drawer = blockFor(css, `${SCOPE} .sw-taskpane__drawer`);
  assert.ok(drawer.includes('flex: 0 0 350px;'), 'the docked drawer default stays 350px');
  assert.ok(drawer.includes('width: 350px;'));
  assert.ok(drawer.includes('max-width: calc(100vw - 60px);'));
  const dockBlock = blockFor(css, `${SCOPE} .sw-taskpane-dock`);
  assert.ok(dockBlock.includes('height: 100%;'));
  assert.ok(dockBlock.includes('padding-top: 52px;'), 'the docked 52px top inset stays');
  assert.ok(!dockBlock.includes('position:'), 'the docked dock stays in flow');
  assert.ok(!dockBlock.includes('z-index:'), 'the docked dock carries no stacking level');
  const head = blockFor(css, `${SCOPE} .sw-taskpane__drawer-head`);
  assert.ok(head.includes('cursor: grab;'), 'the title bar shows a draggable cursor');
  assert.ok(head.includes('user-select: none;'), 'a title-bar drag never selects text');
  assert.ok(head.includes('touch-action: none;'));
  const floatingRail = blockFor(css, `${SCOPE} .sw-taskpane-dock.is-floating .sw-taskpane`);
  assert.ok(floatingRail.includes('overflow-y: auto;'), 'the floating rail scrolls internally');
  assert.ok(floatingRail.includes('max-height: calc(100vh - 18px);'));
  const floatingDrawer = blockFor(css, `${SCOPE} .sw-taskpane-dock.is-floating .sw-taskpane__drawer`);
  assert.ok(floatingDrawer.includes('min-height: 0;'));
  assert.ok(floatingDrawer.includes('max-height: calc(100vh - 18px);'));
  const dockButton = blockFor(css, `${SCOPE} .sw-taskpane__drawer-dock`);
  assert.ok(dockButton.includes('width: 22px;'));
  assert.ok(dockButton.includes('height: 22px;'));
  assert.ok(dockButton.includes('cursor: pointer;'));
  assert.ok(css.includes(`${SCOPE} .sw-taskpane__drawer-dock:focus-visible`), 'the dock button has a focus ring');
  assert.ok(css.includes(`${SCOPE} .sw-taskpane__drawer-dock:hover`), 'the dock button has hover feedback');
});

test('both catalogs carry the dock label with matching keys and no other new Task Pane key', () => {
  assert.deepEqual(Object.keys(zh).sort(), Object.keys(en).sort());
  assert.equal(zh['mechanical.taskpane.dock'], '停靠任务窗格');
  assert.equal(en['mechanical.taskpane.dock'], 'Dock Task Pane');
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
        'mechanical.taskpane.file_explorer',
        'mechanical.taskpane.file_explorer_prompt',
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
      'the dock label is the only new Task Pane key in this round',
    );
  }
  for (const value of [zh['mechanical.taskpane.dock'], en['mechanical.taskpane.dock']]) {
    assert.doesNotMatch(value, /solidworks|sketchup|revit|autocad/i);
    assert.doesNotMatch(value, /未实现|pending|not implemented/i);
  }
});

test('the new float files, component, stylesheet and this suite stay within the file-size gate', async () => {
  const files = [
    [FLOAT, await readModule(FLOAT)],
    [STORE, await readModule(STORE)],
    [COMPONENT, await readModule(COMPONENT)],
    [CSS, await readModule(CSS)],
    ['icons.tsx', await readModule('icons.tsx')],
    ['test/mechanical-taskpane-float.test.ts', await readFile(new URL(import.meta.url), 'utf8')],
  ];
  for (const [label, text] of files) {
    const lines = physicalLines(text);
    assert.ok(lines > 0 && lines <= 1000, `${label} has ${lines} lines`);
  }
});
