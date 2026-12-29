// The mechanical Task Pane: twelve real entries (eleven content entries, one
// shell action), content toggling that never switches the left manager or
// tray, the real content bodies behind the drawer (including the reused
// Resources, File Explorer, Custom Properties, Parameters Manager, File Info,
// Action Recorder and Diagnostics panels),
// gating, the one Workspace mount as
// a right-hand flex dock, the chrome-local session store that keeps the
// collapse toggle, open content and close state across remounts, the scoped
// stylesheet (350px content drawer to the right of the 26px rail, a 52px top
// chrome inset, no absolute overlay) and the bilingual labels. The pure
// model/store are imported and executed; component/stylesheet contracts read
// the shipped source.
import test, { afterEach, beforeEach } from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import {
  MECHANICAL_TASKPANE_ENTRIES,
  nextTaskPaneContent,
  runTaskPaneEntry,
  taskPaneClick,
  taskPaneEntry,
} from '../src/domains/mechanical/taskpane.ts';
import {
  mechanicalManagerSnapshot,
  setMechanicalManager,
} from '../src/domains/mechanical/manager-store.ts';
import {
  focusedTrayPanel,
  resetDomainStore,
  setTrayHidden,
  trayHidden,
} from '../src/domains/store.ts';
import { SHELL_ACTIONS } from '../src/ribbon/actions.ts';
import {
  resetTaskPaneUiState,
  setCollapsed,
  setOpenContent,
  subscribeTaskPaneUi,
  taskPaneUiSnapshot,
  toggleCollapsed,
} from '../src/domains/mechanical/taskpane-ui-store.ts';
import { readCatalog, readModule } from './helpers.ts';
import { ACTION_IDS, COMPONENT, CONTENT_IDS, CSS, MODEL, SCOPE, STORE, WORKSPACE, en, physicalLines, scopedRules, zh } from "./bar-lists.ts";

test('the stylesheet is mechanical-scoped, a real flex dock and leaves the drawing area untouched', async () => {
  const css = await readModule(CSS);
  const clean = css.replace(/\/\*[\s\S]*?\*\//g, '');
  const parsed = scopedRules(css);
  assert.ok(parsed.length >= 12, `expected the full bar/drawer coverage, got ${parsed.length} rules`);
  for (const { selector } of parsed) {
    for (const part of selector.split(',')) {
      assert.ok(
        part.trim().startsWith(SCOPE),
        `unscoped selector: ${part.trim()}`,
      );
      assert.ok(part.includes('.sw-taskpane'), `not a task pane selector: ${part.trim()}`);
    }
  }
  const dock = parsed.find(rule => rule.selector === `${SCOPE} .sw-taskpane-dock`);
  assert.ok(dock, 'the dock root rule exists');
  for (const declaration of [
    'flex: 0 0 auto;',
    'display: flex;',
    'flex-direction: row;',
    'align-items: stretch;',
    'min-height: 0;',
    'height: 100%;',
    'padding-top: 52px;',
    'background: var(--mech-band);',
  ]) {
    assert.ok(dock.body.includes(declaration), `the dock is an in-flow flex dock (${declaration})`);
  }
  assert.ok(
    dock.body.includes('padding-top: 52px;'),
    'the 52px top inset clears the 50px top-right domain-switcher chip',
  );
  assert.equal(
    dock.body.includes('padding-right:'),
    false,
    'the dock no longer reserves a right-hand navigation strip',
  );
  assert.equal(
    dock.body.includes('--navrail-w'),
    false,
    'the dock no longer reserves the shared navigation rail width',
  );
  assert.ok(!dock.body.includes('position:'), 'the dock is in flow, not positioned');
  assert.ok(!dock.body.includes('z-index:'), 'the dock carries no stacking level');
  assert.ok(!dock.body.includes('pointer-events: none'), 'the dock is ordinary hit-testable DOM');
  const rail = parsed.find(rule => rule.selector === `${SCOPE} .sw-taskpane`);
  assert.ok(rail, 'the icon rail rule exists');
  assert.ok(rail.body.includes('flex: 0 0 26px;'), 'the rail is the reference 26px strip');
  assert.ok(rail.body.includes('width: 26px;'));
  assert.ok(!rail.body.includes('flex: 0 0 30px;'), 'the old 30px rail width is gone');
  assert.ok(!rail.body.includes('width: 30px;'), 'the old 30px rail width is gone');
  assert.ok(!rail.body.includes('width: 34px;'), 'the old 34px overlay strip is gone');
  assert.ok(rail.body.includes('flex-direction: column;'));
  assert.ok(rail.body.includes('gap: 2px;'), 'the tab pitch stays near the reference band');
  assert.ok(rail.body.includes('overflow-y: auto;'), 'the rail scrolls its entries');
  assert.ok(rail.body.includes('border-right: 1px solid var(--mech-rule);'));
  assert.ok(!rail.body.includes('position: absolute;'), 'the rail is no longer an overlay');
  assert.ok(!rail.body.includes('z-index:'), 'the rail carries no stacking level');
  assert.ok(!rail.body.includes('pointer-events: none;'), 'the rail itself takes input');
  const collapsed = parsed.find(
    rule => rule.selector === `${SCOPE} .sw-taskpane-dock.is-collapsed .sw-taskpane`,
  );
  assert.ok(collapsed, 'the collapsed rail rule exists');
  assert.ok(collapsed.body.includes('flex-basis: 24px;'), 'the collapsed dock leaves only the toggle');
  assert.ok(collapsed.body.includes('width: 24px;'));
  const button = parsed.find(rule => rule.selector === `${SCOPE} .sw-taskpane__button`);
  assert.ok(button, 'the button rule exists');
  assert.ok(button.body.includes('width: 100%;'));
  assert.ok(button.body.includes('height: 24px;'), 'the rail buttons shrink to the 24px reference pitch');
  assert.ok(!button.body.includes('height: 28px;'), 'the old 28px button height is gone');
  assert.ok(!button.body.includes('pointer-events: none;'), 'the buttons stay clickable');
  assert.ok(clean.includes(':focus-visible'));
  assert.ok(clean.includes('outline: 1px solid var(--focus);'));
  const active = parsed.find(rule => rule.selector === `${SCOPE} .sw-taskpane__button.is-active`);
  assert.ok(active, 'the active state is styled');
  const entries = parsed.find(rule => rule.selector === `${SCOPE} .sw-taskpane__entries`);
  assert.ok(entries, 'the entries wrapper rule exists');
  assert.ok(entries.body.includes('display: flex;'));
  assert.ok(entries.body.includes('flex-direction: column;'));
  assert.ok(entries.body.includes('gap: 2px;'));
  // The drawer is a real flex column to the right of the rail; it takes layout
  // width instead of overlaying the drawing area, and scrolls only its body.
  const drawer = parsed.find(rule => rule.selector === `${SCOPE} .sw-taskpane__drawer`);
  assert.ok(drawer, 'the drawer rule exists');
  assert.ok(drawer.body.includes('flex: 0 0 350px;'), 'the drawer takes 350px of layout width');
  assert.ok(drawer.body.includes('width: 350px;'), 'the drawer matches the measured 350px content panel');
  assert.ok(drawer.body.includes('min-width: 0;'));
  assert.ok(drawer.body.includes('min-height: 0;'));
  assert.ok(drawer.body.includes('display: flex;'));
  assert.ok(drawer.body.includes('flex-direction: column;'));
  assert.ok(!drawer.body.includes('width: 260px;'), 'the old 260px width is gone');
  assert.ok(drawer.body.includes('max-width: calc(100vw - 60px);'), 'a narrow window still fits the drawer');
  assert.ok(drawer.body.includes('overflow: hidden;'));
  assert.ok(!drawer.body.includes('position: absolute;'), 'the drawer is no longer an overlay');
  assert.ok(!drawer.body.includes('right: 34px;'), 'the old overlay offset is gone');
  assert.ok(!drawer.body.includes('top: 56px;'), 'the old overlay top offset is gone');
  assert.ok(!drawer.body.includes('max-height: calc(100% - 112px);'), 'the old overlay cap is gone');
  assert.ok(!drawer.body.includes('z-index: 8;'), 'the drawer carries no stacking level');
  assert.ok(!drawer.body.includes('pointer-events: auto;'), 'the drawer is ordinary in-flow DOM');
  const drawerHead = parsed.find(rule => rule.selector === `${SCOPE} .sw-taskpane__drawer-head`);
  assert.ok(drawerHead, 'the drawer header rule exists');
  assert.ok(drawerHead.body.includes('display: flex;'));
  assert.ok(drawerHead.body.includes('background: var(--mech-strip);'));
  assert.ok(drawerHead.body.includes('border-bottom: 1px solid var(--mech-divider);'));
  const drawerTitle = parsed.find(rule => rule.selector === `${SCOPE} .sw-taskpane__drawer-title`);
  assert.ok(drawerTitle, 'the drawer title rule exists');
  assert.ok(drawerTitle.body.includes('text-overflow: ellipsis;'));
  const drawerClose = parsed.find(rule => rule.selector === `${SCOPE} .sw-taskpane__drawer-close`);
  assert.ok(drawerClose, 'the close button rule exists');
  assert.ok(drawerClose.body.includes('width: 22px;'));
  assert.ok(drawerClose.body.includes('height: 22px;'));
  assert.ok(
    parsed.find(rule => rule.selector === `${SCOPE} .sw-taskpane__drawer-close:focus-visible`),
    'the close button has a focus ring',
  );
  const drawerBody = parsed.find(rule => rule.selector === `${SCOPE} .sw-taskpane__drawer-body`);
  assert.ok(drawerBody, 'the drawer body rule exists');
  assert.ok(drawerBody.body.includes('overflow-y: auto;'), 'the body is the scroller');
  assert.ok(drawerBody.body.includes('overscroll-behavior: contain;'));
  assert.ok(drawerBody.body.includes('background: var(--mech-band);'));
  const trayCompat = parsed.find(
    rule => rule.selector === `${SCOPE} .sw-taskpane__drawer-body .sw-taskpane__drawer-panel`,
  );
  assert.ok(trayCompat, 'the reused Materials tray wrapper is neutralised');
  assert.ok(trayCompat.body.includes('width: auto;'));
  assert.ok(trayCompat.body.includes('padding-right: 0;'));
  assert.ok(trayCompat.body.includes('border-left: 0;'));
  const trayBodyCompat = parsed.find(
    rule => rule.selector === `${SCOPE} .sw-taskpane__drawer-body .concept-tray__body`,
  );
  assert.ok(trayBodyCompat, 'the reused tray body padding is reset');
  assert.ok(trayBodyCompat.body.includes('padding: 0;'));
  // The reused Parameters Manager and File Info panels lose their own headers
  // and nested scroll/padding inside the drawer; the drawer's own title bar and
  // close button stay, and the rules never reach a palette outside the drawer.
  const drawerPalette = parsed.find(
    rule => rule.selector === `${SCOPE} .sw-taskpane__drawer .palette`,
  );
  assert.ok(drawerPalette, 'the reused palette container is adapted inside the drawer');
  assert.ok(drawerPalette.body.includes('width: auto;'));
  assert.ok(drawerPalette.body.includes('border: 0;'));
  assert.ok(drawerPalette.body.includes('background: transparent;'));
  const drawerFileInfo = parsed.find(
    rule => rule.selector === `${SCOPE} .sw-taskpane__drawer .fileinfo`,
  );
  assert.ok(drawerFileInfo, 'the reused file info palette is adapted inside the drawer');
  assert.ok(drawerFileInfo.body.includes('width: auto;'));
  assert.ok(drawerFileInfo.body.includes('border: 0;'));
  assert.ok(drawerFileInfo.body.includes('background: transparent;'));
  const drawerParams = parsed.find(
    rule => rule.selector === `${SCOPE} .sw-taskpane__drawer .params`,
  );
  assert.ok(drawerParams, 'the reused params body is adapted inside the drawer');
  assert.ok(drawerParams.body.includes('width: auto;'));
  assert.ok(drawerParams.body.includes('border: 0;'));
  assert.ok(drawerParams.body.includes('background: transparent;'));
  const drawerPaletteHead = parsed.find(
    rule => rule.selector === `${SCOPE} .sw-taskpane__drawer .palette__head`,
  );
  assert.ok(drawerPaletteHead, 'the reused palette header is hidden inside the drawer');
  assert.ok(drawerPaletteHead.body.includes('display: none;'));
  const drawerFileInfoClose = parsed.find(
    rule => rule.selector === `${SCOPE} .sw-taskpane__drawer .fileinfo__close`,
  );
  assert.ok(drawerFileInfoClose, 'the reused file info close button is hidden inside the drawer');
  assert.ok(drawerFileInfoClose.body.includes('display: none;'));
  const drawerPaletteBody = parsed.find(
    rule => rule.selector === `${SCOPE} .sw-taskpane__drawer .palette__body`,
  );
  assert.ok(drawerPaletteBody, 'the reused palette body defers scrolling to the drawer');
  assert.ok(drawerPaletteBody.body.includes('padding: 0;'));
  assert.ok(drawerPaletteBody.body.includes('overflow: visible;'));
  for (const panel of ['recorder', 'diagnostics']) {
    const rule = parsed.find(candidate => candidate.selector === `${SCOPE} .sw-taskpane__drawer .${panel}`);
    assert.ok(rule, `the reused ${panel} panel is adapted inside the drawer`);
    for (const declaration of ['width: auto;', 'padding: 0;', 'border: 0;', 'background: transparent;', 'overflow: visible;']) {
      assert.ok(rule.body.includes(declaration), `the drawer ${panel} sets ${declaration}`);
    }
  }
  const drawerDiagnosticsClose = parsed.find(
    rule => rule.selector === `${SCOPE} .sw-taskpane__drawer .diagnostics__close`,
  );
  assert.ok(drawerDiagnosticsClose, 'the reused diagnostics close button is hidden inside the drawer');
  assert.ok(drawerDiagnosticsClose.body.includes('display: none;'));
  for (const selector of [
    `${SCOPE} .sw-taskpane__drawer .palette`,
    `${SCOPE} .sw-taskpane__drawer .fileinfo`,
    `${SCOPE} .sw-taskpane__drawer .params`,
    `${SCOPE} .sw-taskpane__drawer .recorder`,
    `${SCOPE} .sw-taskpane__drawer .diagnostics`,
    `${SCOPE} .sw-taskpane__drawer .diagnostics__close`,
    `${SCOPE} .sw-taskpane__drawer .palette__head`,
    `${SCOPE} .sw-taskpane__drawer .fileinfo__close`,
    `${SCOPE} .sw-taskpane__drawer .palette__body`,
  ]) {
    assert.ok(selector.includes('.sw-taskpane__drawer'), `${selector} stays drawer-scoped`);
  }
  // In-flow dock; only the explicit floating dock rule is fixed-positioned.
  assert.ok(!clean.includes('.native-input'), 'the native input layout is untouched');
  assert.ok(!clean.includes('.palette-layer'), 'the shared palette layer is untouched');
  assert.ok(!clean.includes('position: absolute'), 'nothing in the task pane uses absolute positioning');
  const floatingSelector = `${SCOPE} .sw-taskpane-dock.is-floating`;
  const floatingRule = parsed.find(rule => rule.selector === floatingSelector);
  assert.ok(floatingRule?.body.includes('position: fixed;') === true, 'the floating dock is fixed-positioned');
  assert.ok(floatingRule?.body.includes('z-index:') === true, 'the floating dock carries a stacking level');
  for (const rule of parsed) {
    if (rule.selector === floatingSelector) continue;
    assert.ok(
      !rule.body.includes('position: fixed') && !rule.body.includes('z-index:'),
      `only the floating dock is positioned: ${rule.selector}`,
    );
  }
  // Self-contained: no brand, external asset, working note or shared geometry.
  assert.doesNotMatch(
    clean,
    /SolidWorks|SOLIDWORKS|Dassault|3DS|help\.solidworks\.com|url\(|data:image|@import|未实现|尚未实现|not implemented|\bpending\b|\bADR\b|\bcontract\b|\bstub\b|\bTODO\b|\bplaceholder\b|2026|2027/i,
  );
  assert.doesNotMatch(
    clean,
    /https?:|@media|@font-face|@keyframes|\b(cad_|runCommand|dispatchEvent|addEventListener|onclick)\b/,
  );
  assert.ok(!clean.includes('--ribbon-h'), 'shared ribbon geometry stays with the shell');
});

test('the Task Pane session store defaults to expanded with no content', () => {
  const snapshot = taskPaneUiSnapshot();
  assert.deepEqual(snapshot, { collapsed: false, openContent: null });
  assert.equal(Object.isFrozen(snapshot), true, 'the published snapshot is frozen');
  assert.equal(taskPaneUiSnapshot(), snapshot, 'an unchanged store returns the same snapshot object');
});

test('the Task Pane store publishes content changes immutably and only notifies subscribers', () => {
  const before = taskPaneUiSnapshot();
  let calls = 0;
  let seen = null;
  const unsubscribe = subscribeTaskPaneUi(() => {
    calls += 1;
    seen = taskPaneUiSnapshot();
  });
  setOpenContent('fileinfo');
  assert.equal(calls, 1);
  assert.deepEqual(seen, { collapsed: false, openContent: 'fileinfo' });
  assert.equal(before.openContent, null, 'the previous snapshot is not mutated');
  assert.notEqual(seen, before, 'a change publishes a fresh snapshot');
  assert.equal(Object.isFrozen(seen), true);
  setOpenContent('fileinfo');
  assert.equal(calls, 1, 'setting the same content publishes nothing');
  unsubscribe();
  setOpenContent('appearance');
  assert.equal(calls, 1, 'an unsubscribed listener is not called');
  assert.equal(taskPaneUiSnapshot().openContent, 'appearance', 'state still changes after unsubscribe');
});

test('collapsing clears the open content and expanding restores the rail', () => {
  setOpenContent('parameters');
  toggleCollapsed();
  assert.deepEqual(taskPaneUiSnapshot(), { collapsed: true, openContent: null });
  toggleCollapsed();
  assert.deepEqual(
    taskPaneUiSnapshot(),
    { collapsed: false, openContent: null },
    'expanding shows the rail with the drawer still closed',
  );
  setOpenContent('view_palette');
  setCollapsed(true);
  assert.deepEqual(taskPaneUiSnapshot(), { collapsed: true, openContent: null }, 'collapsing closes the drawer');
  setCollapsed(false);
  assert.deepEqual(taskPaneUiSnapshot(), { collapsed: false, openContent: null });
  setCollapsed(false);
  assert.deepEqual(taskPaneUiSnapshot(), { collapsed: false, openContent: null });
});

test('the Task Pane store keeps its session state across a remount and resets for tests', () => {
  setOpenContent('properties');
  const first = subscribeTaskPaneUi(() => {});
  first();
  // A remounted dock subscribes again and reads the same session state.
  const remounted = subscribeTaskPaneUi(() => {});
  assert.deepEqual(taskPaneUiSnapshot(), { collapsed: false, openContent: 'properties' });
  remounted();
  setCollapsed(true);
  assert.equal(taskPaneUiSnapshot().collapsed, true);
  let calls = 0;
  const resetListener = subscribeTaskPaneUi(() => { calls += 1; });
  resetTaskPaneUiState();
  resetListener();
  assert.equal(calls, 1, 'reset notifies subscribers once');
  assert.deepEqual(taskPaneUiSnapshot(), { collapsed: false, openContent: null });
  assert.equal(Object.isFrozen(taskPaneUiSnapshot()), true);
});

test('the Task Pane store is session-only: no storage, DOM, IPC, command or React', async () => {
  const source = await readModule(STORE);
  for (const token of [
    'invoke(',
    'queueCadCommand',
    'localStorage',
    'sessionStorage',
    'indexedDB',
    'cad_',
    'cad_command',
    'window.',
    'document.',
    '@tauri-apps',
    'fetch(',
    "from 'react'",
  ]) {
    assert.equal(source.includes(token), false, `task pane UI store must not use ${token}`);
  }
  for (const name of [
    'taskPaneUiSnapshot',
    'subscribeTaskPaneUi',
    'setCollapsed',
    'toggleCollapsed',
    'setOpenContent',
    'resetTaskPaneUiState',
  ]) {
    assert.ok(source.includes(`export function ${name}`), `the store exports ${name}`);
  }
  assert.ok(source.includes('Object.freeze'), 'published snapshots are frozen');
});

test('both catalogs carry the Task Pane labels, the collapse keys and the shared close key', async () => {
  assert.deepEqual(Object.keys(zh).sort(), Object.keys(en).sort());
  assert.equal(zh['mechanical.taskpane.label'], '任务窗格');
  assert.equal(en['mechanical.taskpane.label'], 'Task pane');
  assert.equal(zh['mechanical.taskpane.collapse'], '折叠任务窗格');
  assert.equal(en['mechanical.taskpane.collapse'], 'Collapse task pane');
  assert.equal(zh['mechanical.taskpane.expand'], '展开任务窗格');
  assert.equal(en['mechanical.taskpane.expand'], 'Expand task pane');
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
        'mechanical.taskpane.collapse', 'mechanical.taskpane.custom_properties',
        'mechanical.taskpane.customize', 'mechanical.taskpane.customize_tabs',
        'mechanical.taskpane.default',
        'mechanical.taskpane.dock', 'mechanical.taskpane.expand', 'mechanical.taskpane.file_explorer', 'mechanical.taskpane.file_explorer_prompt',
        'mechanical.taskpane.label', 'mechanical.taskpane.pending.design_library',
        'mechanical.taskpane.pending.experience', 'mechanical.taskpane.pending.unavailable',
        'mechanical.taskpane.pin', 'mechanical.taskpane.recent', 'mechanical.taskpane.recent_clear_filters',
        'mechanical.taskpane.recent_clear_search', 'mechanical.taskpane.recent_pinned_empty', 'mechanical.taskpane.recent_pinned_only',
        'mechanical.taskpane.recent_refresh', 'mechanical.taskpane.resize', 'mechanical.taskpane.resources', 'mechanical.taskpane.unpin',
      ],
      'the Task Pane adds the shared aria label, the collapse toggle, the customize/default and resize labels',
    );
  }
  for (const key of [
    'drawing.panel.view_palette',
    'mechanical.manager.appearance',
    'properties.panel',
    'parameters.open',
    'fileinfo.title',
    'fileinfo.close',
    'file.options',
    'recorder.title',
    'diagnostics.open',
    'layers.close',
  ]) {
    assert.equal(typeof zh[key], 'string', `zh-CN is missing ${key}`);
    assert.equal(typeof en[key], 'string', `en is missing ${key}`);
  }
  assert.equal(zh['parameters.open'], '参数管理器');
  assert.equal(en['parameters.open'], 'Parameters Manager');
  assert.equal(zh['file.options'], '选项');
  assert.equal(en['file.options'], 'Options');
  assert.equal(zh['recorder.title'], '动作录制器');
  assert.equal(en['recorder.title'], 'Action Recorder');
  assert.equal(zh['diagnostics.open'], '诊断');
  assert.equal(en['diagnostics.open'], 'Diagnostics');
  assert.equal(zh['layers.close'], '关闭');
  assert.equal(en['layers.close'], 'Close');
  assert.equal(zh['fileinfo.title'], '文件信息');
  assert.equal(en['fileinfo.title'], 'File info');
  assert.equal(zh['fileinfo.close'], '关闭');
  assert.equal(en['fileinfo.close'], 'Close');
  for (const key of [
    'parameters.title',
    'parameters.close',
    'parameters.apply',
    'parameters.create',
    'parameters.empty',
    'parameters.loading',
    'parameters.read_failed',
    'parameters.write_failed',
    'parameters.no_document',
  ]) {
    assert.equal(typeof zh[key], 'string', `zh-CN is missing the reused ${key}`);
    assert.equal(typeof en[key], 'string', `en is missing the reused ${key}`);
  }
});

test('the new files stay within the code-file size gate', async () => {
  const files = [
    [MODEL, await readModule(MODEL)],
    [STORE, await readModule(STORE)],
    [COMPONENT, await readModule(COMPONENT)],
    [CSS, await readModule(CSS)],
    ['test/mechanical-taskpane.test.ts', await readFile(new URL(import.meta.url), 'utf8')],
  ];
  for (const [name, source] of files) {
    const lines = physicalLines(source);
    assert.ok(lines > 0 && lines <= 1000, `${name} is ${lines} lines`);
  }
});
