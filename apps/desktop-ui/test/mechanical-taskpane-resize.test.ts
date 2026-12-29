// Mechanical Task Pane drawer resize: the pure width arithmetic (default 350,
// min 240, max 620, 16px step; right-docked so dragging the separator left
// widens the drawer), the one versioned localStorage width preference
// (`yacr.mechanical.taskPaneWidth` v1 with safe hydrate/fallbacks and a
// repeated-write no-op), the real ARIA separator on the drawer's undocked edge
// (pointer capture, ArrowLeft/ArrowRight/Home/End), the inline drawer width,
// the collapsed/no-drawer behaviour, the mechanical-scoped separator stylesheet
// and the single new bilingual label. The pure modules/store are imported and
// executed; the component and stylesheet contracts read the shipped source.
import test, { afterEach, beforeEach } from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { readCatalog, readModule } from './helpers.ts';
import {
  TASK_PANE_WIDTH_DEFAULT,
  TASK_PANE_WIDTH_MAX,
  TASK_PANE_WIDTH_MIN,
  TASK_PANE_WIDTH_STEP,
  clampTaskPaneWidth,
  resizeTaskPaneWidth,
  stepTaskPaneWidth,
} from '../src/domains/mechanical/taskpane-resize.ts';
import {
  TASK_PANE_WIDTH_STORAGE_KEY,
  TASK_PANE_WIDTH_STORAGE_VERSION,
  hydrateTaskPaneWidth,
  resetTaskPaneWidthState,
  setTaskPaneWidth,
  subscribeTaskPaneWidth,
  taskPaneWidthSnapshot,
  taskPaneWidthValue,
} from '../src/domains/mechanical/taskpane-width-store.ts';
import {
  resetTaskPaneUiState,
  setOpenContent,
  taskPaneUiSnapshot,
  toggleCollapsed,
} from '../src/domains/mechanical/taskpane-ui-store.ts';
import { COMPONENT, CSS, RESIZE, SCOPE, STORE, between, blockFor, en, hydrateWith, memoryStorage, physicalLines, replaceLocalStorage, scopedRules, stripComments, withLocalStorage, zh } from "./width-constants.ts";

test('the pane renders a real separator only with an open drawer, wired to pointer capture and keys', async () => {
  const component = await readModule(COMPONENT);
  assert.ok(component.includes("from './taskpane-resize.ts'"));
  assert.ok(component.includes("from './taskpane-width-store.ts'"));
  assert.match(
    component,
    /useSyncExternalStore\(\s*subscribeTaskPaneWidth,\s*taskPaneWidthSnapshot,\s*taskPaneWidthSnapshot,?\s*\)/,
    'the width store is subscribed through useSyncExternalStore',
  );
  assert.ok(
    component.includes('const { width: taskPaneWidth } = useSyncExternalStore('),
    'the component reads the width from the store snapshot',
  );
  // Every hook runs before the early return.
  const early = component.search(/if \(\s*renderedDomain/);
  const storeAt = component.indexOf('subscribeTaskPaneWidth');
  assert.ok(storeAt > 0 && storeAt < early, 'the width subscription happens before the gate');
  const refAt = component.indexOf('const resizeDrag = useRef<');
  assert.ok(refAt > 0 && refAt < early, 'the drag ref is declared before the gate');

  // Exactly one separator, between the rail and the drawer.
  assert.equal(component.split('role="separator"').length - 1, 1);
  const sepAt = component.indexOf('role="separator"');
  const branchAt = component.indexOf('{!collapsed && openEntry !== null ? (');
  const drawerAt = component.indexOf('<aside');
  assert.ok(branchAt > 0 && branchAt < sepAt, 'the separator sits in the open-drawer branch');
  assert.ok(sepAt < drawerAt, 'the separator precedes the drawer in DOM order');
  const beforeBranch = component.slice(0, branchAt);
  assert.equal(beforeBranch.includes('sw-taskpane__resize'), false, 'no separator in the rail or collapsed branch');

  const branch = between(component, '{!collapsed && openEntry !== null ? (', '<aside');
  for (const token of [
    'role="separator"',
    'aria-orientation="vertical"',
    "aria-label={t('mechanical.taskpane.resize')}",
    'aria-valuemin={TASK_PANE_WIDTH_MIN}',
    'aria-valuemax={TASK_PANE_WIDTH_MAX}',
    'aria-valuenow={taskPaneWidth}',
    'tabIndex={0}',
    'className="sw-taskpane__resize"',
    'onPointerDown={startTaskPaneResize}',
    'onPointerMove={moveTaskPaneResize}',
    'onPointerUp={endTaskPaneResize}',
    'onPointerCancel={endTaskPaneResize}',
    'onLostPointerCapture={() => { resizeDrag.current = null; }}',
    'onKeyDown={keyTaskPaneResize}',
  ]) {
    assert.ok(branch.includes(token), `the separator provides ${token}`);
  }
  assert.ok(
    component.includes('style={{ flex: `0 0 ${taskPaneWidth}px`, width: `${taskPaneWidth}px` }}'),
    'the drawer applies the stored width inline on its flex basis and width',
  );
  assert.ok(component.includes('const resizeDrag = useRef<{ pointerId: number; startX: number; startWidth: number } | null>(null);'));

  // Pointer: left button capture on down, (reversed) delta resize on move,
  // release on up/cancel and clear on lost capture.
  const down = between(component, 'const startTaskPaneResize', 'const moveTaskPaneResize');
  assert.ok(down.includes('event.button !== 0'));
  assert.ok(down.includes('event.preventDefault();'));
  assert.ok(down.includes('event.currentTarget.focus({ preventScroll: true })'));
  assert.ok(down.includes('event.currentTarget.setPointerCapture(event.pointerId)'));
  assert.ok(down.includes('startX: event.clientX'));
  assert.ok(down.includes('startWidth: taskPaneWidth'));
  const move = between(component, 'const moveTaskPaneResize', 'const keyTaskPaneResize');
  assert.ok(move.includes('drag.pointerId !== event.pointerId'));
  assert.ok(move.includes('resizeTaskPaneWidth(drag.startWidth, drag.startX, event.clientX)'));
  assert.ok(move.includes('setTaskPaneWidth(resizeTaskPaneWidth('));
  const end = between(component, 'const endTaskPaneResize', 'const startTaskPaneResize');
  assert.ok(end.includes('drag.pointerId !== event.pointerId'));
  assert.ok(end.includes('hasPointerCapture(event.pointerId)'));
  assert.ok(end.includes('releasePointerCapture(event.pointerId)'));

  // Keyboard: left widens, right narrows, Home/End hit the bounds, 16px step.
  const key = between(component, 'const keyTaskPaneResize', 'const onDockTaskPane');
  assert.ok(key.includes("'ArrowLeft'"));
  assert.ok(key.includes('stepTaskPaneWidth(taskPaneWidth, TASK_PANE_WIDTH_STEP)'));
  assert.ok(key.includes("'ArrowRight'"));
  assert.ok(key.includes('stepTaskPaneWidth(taskPaneWidth, -TASK_PANE_WIDTH_STEP)'));
  assert.ok(key.includes("'Home'"));
  assert.ok(key.includes('clampTaskPaneWidth(TASK_PANE_WIDTH_MIN)'));
  assert.ok(key.includes("'End'"));
  assert.ok(key.includes('clampTaskPaneWidth(TASK_PANE_WIDTH_MAX)'));
  assert.equal(
    (key.slice(key.indexOf('const keyTaskPaneResize')).match(/event\.preventDefault\(\)/g) ?? []).length,
    4,
    'only the four handled keys prevent default',
  );
});

test('the separator follows the drawer: collapsing or closing clears the open content it depends on', () => {
  assert.equal(taskPaneUiSnapshot().openContent, null);
  setOpenContent('view_palette');
  assert.equal(taskPaneUiSnapshot().openContent, 'view_palette');
  toggleCollapsed();
  assert.equal(taskPaneUiSnapshot().openContent, null, 'collapsing closes the drawer and hides the separator');
  toggleCollapsed();
  assert.equal(taskPaneUiSnapshot().openContent, null, 'expanding shows the rail with the drawer closed');
  setOpenContent('parameters');
  setOpenContent(null);
  assert.equal(taskPaneUiSnapshot().openContent, null, 'closing the drawer hides the separator');
});

test('the drag uses pointer capture, not window-level listeners or host conversion', async () => {
  const source = await readModule(COMPONENT);
  assert.deepEqual(
    source.match(/window\.addEventListener\([^)]*\)/g) ?? [],
    ["window.addEventListener('resize', clampFloatingTaskPane)"],
    'the only window listener is the floating viewport clamp; the helper owns the capture pointer wiring',
  );
  assert.doesNotMatch(
    source,
    /addEventListener\(\s*['"](?:pointerdown|pointermove|pointerup|pointercancel|mousedown|mouseup|click|contextmenu)/,
    'pointer and click capture wiring stays in the auto-collapse helper',
  );
  assert.doesNotMatch(
    source,
    /(window|document)\.addEventListener\(['"](pointermove|pointerup|pointercancel)['"]/,
  );
  assert.doesNotMatch(source, /clientToLocal|devicePixelRatio/);
});

test('the pane resize path adds no command, IPC or storage access of its own', async () => {
  const component = await readModule(COMPONENT);
  const code = stripComments(component);
  for (const banned of [
    "'cad_command'",
    'invoke(',
    '@tauri-apps',
    'localStorage',
    'sessionStorage',
    'indexedDB',
    'queueCadCommand',
    'runCommand',
    'fetch(',
    'TASK_PANE_WIDTH_STORAGE_KEY',
  ]) {
    assert.equal(code.includes(banned), false, `the pane must not add ${banned}`);
  }
  for (const kept of [
    'aria-expanded={!collapsed}',
    'aria-pressed={pressed}',
    'const onToggleCollapsed = () => toggleCollapsed();',
    "t(collapsed ? 'mechanical.taskpane.expand' : 'mechanical.taskpane.collapse')",
    'const outcome = taskPaneClick(openContent, entry.id);',
    'setOpenContent(outcome.content);',
    'sw-taskpane__drawer',
    "t('layers.close')",
    'onClick={() => setOpenContent(null)}',
    'onContextMenu={openCustomizeMenu}',
    '{!collapsed && openEntry !== null ? (',
  ]) {
    assert.ok(component.includes(kept), `the Task Pane keeps ${kept}`);
  }
  assert.doesNotMatch(component, /[\u3400-\u4dbf\u4e00-\u9fff]/, 'the component carries no raw copy');
});

test('the separator stylesheet is mechanical-scoped, grabbable, focus-visible and adds no second layout', async () => {
  const css = await readModule(CSS);
  const rules = scopedRules(css);
  for (const { selector } of rules) {
    for (const part of selector.split(',')) {
      assert.ok(part.trim().startsWith(SCOPE), `unscoped selector: ${part.trim()}`);
      assert.ok(part.includes('.sw-taskpane'), `not a Task Pane selector: ${part.trim()}`);
    }
  }
  const separator = blockFor(css, `${SCOPE} .sw-taskpane__resize`);
  for (const declaration of [
    'flex: 0 0 5px;',
    'width: 5px;',
    'align-self: stretch;',
    'cursor: col-resize;',
    'touch-action: none;',
    'user-select: none;',
    'pointer-events: auto;',
    'background: transparent;',
  ]) {
    assert.ok(separator.includes(declaration), `the separator sets ${declaration}`);
  }
  const line = blockFor(css, `${SCOPE} .sw-taskpane__resize::before`);
  assert.ok(line.includes('width: 1px;'), 'the separator paints a thin rule');
  assert.ok(line.includes('background: var(--mech-rule);'));
  assert.ok(css.includes(`${SCOPE} .sw-taskpane__resize:hover`), 'hover is styled');
  assert.ok(css.includes(`${SCOPE} .sw-taskpane__resize:hover::before`), 'hover highlights the rule');
  const focus = blockFor(css, `${SCOPE} .sw-taskpane__resize:focus-visible`);
  assert.ok(focus.includes('outline: 1px solid var(--focus);'), 'the separator has a visible focus ring');
  assert.ok(
    css.includes(`${SCOPE} .sw-taskpane__resize:focus-visible::before`),
    'focus highlights the rule',
  );
  assert.ok(css.includes('background: var(--accent);'), 'hover/focus use the shared accent');

  // No overlay or second layout, and the accepted geometry stays the default.
  const clean = stripComments(css);
  assert.equal(clean.includes('position: absolute'), false);
  const floatingSelector = `${SCOPE} .sw-taskpane-dock.is-floating`;
  const floatingRule = rules.find(rule => rule.selector === floatingSelector);
  assert.ok(floatingRule, 'the floating dock rule exists');
  assert.ok(floatingRule.body.includes('position: fixed;'));
  assert.ok(floatingRule.body.includes('z-index:'));
  for (const rule of rules) {
    if (rule.selector === floatingSelector) continue;
    assert.equal(rule.body.includes('position: fixed'), false, `only the floating dock is fixed: ${rule.selector}`);
    assert.equal(rule.body.includes('z-index:'), false, `only the floating dock sets z-index: ${rule.selector}`);
  }
  const rail = blockFor(css, `${SCOPE} .sw-taskpane`);
  assert.ok(rail.includes('flex: 0 0 26px;'), 'the rail stays 26px');
  assert.ok(rail.includes('width: 26px;'));
  const drawer = blockFor(css, `${SCOPE} .sw-taskpane__drawer`);
  assert.ok(drawer.includes('flex: 0 0 350px;'), 'the drawer default stays 350px');
  assert.ok(drawer.includes('width: 350px;'));
  assert.ok(drawer.includes('max-width: calc(100vw - 60px);'));
  assert.ok(css.includes('padding-top: 52px;'), 'the top inset is unchanged');
});

test('both catalogs carry the resize label with matching keys and neutral copy', () => {
  assert.deepEqual(Object.keys(zh).sort(), Object.keys(en).sort());
  const key = 'mechanical.taskpane.resize';
  assert.equal(zh[key], '调整任务窗格大小');
  assert.equal(en[key], 'Resize Task Pane');
  for (const value of [zh[key], en[key]]) {
    assert.doesNotMatch(value, /solidworks|sketchup|revit|autocad/i);
    assert.doesNotMatch(value, /未实现|pending|宿主|host|not implemented/i);
  }
  for (const catalog of [zh, en]) {
    assert.deepEqual(
      Object.keys(catalog).filter(candidate => candidate.startsWith('mechanical.taskpane.')).sort(),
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
      'the resize label is the only new Task Pane key in this round',
    );
  }
});

test('the new resize modules, component, stylesheet and this suite stay within the file-size gate', async () => {
  const files = [
    [RESIZE, await readModule(RESIZE)],
    [STORE, await readModule(STORE)],
    [COMPONENT, await readModule(COMPONENT)],
    [CSS, await readModule(CSS)],
    ['test/mechanical-taskpane-resize.test.ts', await readFile(new URL(import.meta.url), 'utf8')],
  ];
  for (const [label, text] of files) {
    const lines = physicalLines(text);
    assert.ok(lines > 0 && lines <= 1000, `${label} has ${lines} lines`);
  }
});
