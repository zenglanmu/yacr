// Split out of `mechanical-taskpane-float.test.ts` (piece 3) to keep both files within the 500-line gate.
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


test('absent, throwing or getter-throwing storage falls back safely and keeps in-memory behaviour', () => {
  withLocalStorage(undefined, () => {
    assert.doesNotThrow(() => hydrateTaskPaneFloat());
    assert.deepEqual(taskPaneFloatSnapshot(), { floating: false, x: 0, y: 0 });
    assert.equal(setTaskPaneFloating(true), true);
    assert.equal(taskPaneFloatSnapshot().floating, true, 'the in-memory session still changes');
    assert.equal(setTaskPaneFloatPosition(40, 50), true);
    assert.deepEqual(taskPaneFloatSnapshot(), { floating: true, x: 40, y: 50 });
    assert.doesNotThrow(() => resetTaskPaneFloatState());
    assert.deepEqual(taskPaneFloatSnapshot(), { floating: false, x: 0, y: 0 });
  });

  const throwing = {
    getItem() { throw new Error('denied'); },
    setItem() { throw new Error('denied'); },
    removeItem() { throw new Error('denied'); },
  };
  withLocalStorage(throwing, () => {
    assert.doesNotThrow(() => hydrateTaskPaneFloat());
    assert.deepEqual(taskPaneFloatSnapshot(), { floating: false, x: 0, y: 0 });
    assert.equal(setTaskPaneFloating(true), true);
    assert.equal(taskPaneFloatSnapshot().floating, true, 'the in-memory session still changes');
    assert.equal(setTaskPaneFloatPosition(40, 50), true);
    assert.equal(taskPaneFloatSnapshot().x, 40);
    assert.doesNotThrow(() => resetTaskPaneFloatState());
    assert.deepEqual(taskPaneFloatSnapshot(), { floating: false, x: 0, y: 0 });
  });

  const restore = replaceLocalStorage({
    get() { throw new Error('SecurityError'); },
  });
  try {
    assert.doesNotThrow(() => hydrateTaskPaneFloat());
    assert.deepEqual(taskPaneFloatSnapshot(), { floating: false, x: 0, y: 0 });
    assert.equal(setTaskPaneFloating(true), true);
    assert.equal(taskPaneFloatSnapshot().floating, true);
    assert.doesNotThrow(() => resetTaskPaneFloatState());
    assert.equal(taskPaneFloatSnapshot().floating, false);
  } finally {
    restore();
  }
});

test('a restored floating position clamps into the viewport and a viewport change writes the clamp back', () => {
  const storage = hydrateWith(JSON.stringify({ version: 1, floating: true, x: 5000, y: 5000 }));
  assert.equal(storage.writes, 0, 'hydrating a restored position writes nothing');
  withLocalStorage(storage, () => {
    hydrateTaskPaneFloat();
    assert.deepEqual(taskPaneFloatSnapshot(), { floating: true, x: 5000, y: 5000 });
    const restored = clampTaskPaneFloatPosition(
      taskPaneFloatSnapshot(),
      { width: 1024, height: 768 },
      381,
      400,
    );
    assert.deepEqual(restored, { x: 635, y: 360 }, 'the restored position keeps the 8px edge and title row');
    assert.equal(setTaskPaneFloatPosition(restored.x, restored.y), true);
    assert.deepEqual(JSON.parse(storage.entries.get(TASK_PANE_FLOAT_STORAGE_KEY)), {
      version: 1,
      floating: true,
      x: 635,
      y: 360,
    });

    const resized = clampTaskPaneFloatPosition(
      taskPaneFloatSnapshot(),
      { width: 600, height: 400 },
      381,
      400,
    );
    assert.deepEqual(resized, { x: 211, y: 8 }, 'a smaller viewport clamps the restored window again');
    assert.equal(setTaskPaneFloatPosition(resized.x, resized.y), true);
    assert.deepEqual(JSON.parse(storage.entries.get(TASK_PANE_FLOAT_STORAGE_KEY)), {
      version: 1,
      floating: true,
      x: 211,
      y: 8,
    });

    const unchanged = clampTaskPaneFloatPosition(
      taskPaneFloatSnapshot(),
      { width: 600, height: 400 },
      381,
      400,
    );
    assert.deepEqual(unchanged, { x: 211, y: 8 });
    assert.equal(setTaskPaneFloatPosition(unchanged.x, unchanged.y), false, 'a valid restore writes nothing');
  });
});

test('the float store persists one versioned key and has no DOM, IPC, command or React', async () => {
  const source = stripComments(await readModule(STORE));
  for (const token of [
    'invoke(',
    'queueCadCommand',
    'sessionStorage',
    'indexedDB',
    'cad_',
    'cad_command',
    'window.',
    'document.',
    '@tauri-apps',
    'fetch(',
    'XMLHttpRequest',
    "from 'react'",
    "from 'react-dom'",
    'SHELL_ACTIONS',
    'writeSetting',
    'readSettings',
  ]) {
    assert.equal(source.includes(token), false, `the float store must not use ${token}`);
  }
  assert.deepEqual(
    source.match(/['"]yacr\.[^'"]*['"]/g) ?? [],
    [`'yacr.mechanical.taskPaneFloat'`],
    'the float store references exactly its one storage key',
  );
  assert.ok(source.includes('localStorage'), 'the float store hydrates its preference from localStorage');
  assert.ok(source.includes('Object.freeze'), 'published snapshots are frozen');
  for (const name of [
    'hydrateTaskPaneFloat',
    'taskPaneFloatSnapshot',
    'subscribeTaskPaneFloat',
    'setTaskPaneFloating',
    'toggleTaskPaneFloating',
    'dockTaskPane',
    'setTaskPaneFloatPosition',
    'resetTaskPaneFloatState',
  ]) {
    assert.ok(source.includes(`export function ${name}`), `the float store exports ${name}`);
  }
  assert.doesNotMatch(source, /[\u3400-\u4dbf\u4e00-\u9fff]/, 'the store carries no raw copy');
});

test('the pure drag geometry module has no DOM, storage, IPC, command or React', async () => {
  const source = stripComments(await readModule(FLOAT));
  assert.doesNotMatch(source, /\b(invoke|fetch|navigator|globalThis)\b/);
  assert.doesNotMatch(source, /\b(window|document|localStorage|sessionStorage|indexedDB)\s*[.[]/);
  assert.doesNotMatch(source, /'cad_[a-z_]+'|@tauri-apps/);
  assert.ok(!source.includes('XMLHttpRequest'));
  assert.ok(!source.includes("from 'react'"));
  for (const name of [
    'taskPaneDragExceeded',
    'clampTaskPaneFloatPosition',
    'dragTaskPaneFloatPosition',
  ]) {
    assert.ok(source.includes(`export function ${name}`), `the float geometry exports ${name}`);
  }
});

test('the pane subscribes to the float store and renders the floating class and inline position', async () => {
  const component = await readModule(COMPONENT);
  assert.ok(component.includes("from './taskpane-float-store.ts'"));
  assert.ok(component.includes("from './taskpane-float.ts'"));
  assert.match(
    component,
    /useSyncExternalStore\(\s*subscribeTaskPaneFloat,\s*taskPaneFloatSnapshot,\s*taskPaneFloatSnapshot,?\s*\)/,
    'the float store is subscribed through useSyncExternalStore',
  );
  assert.ok(
    component.includes('const { floating, x: floatX, y: floatY } = useSyncExternalStore('),
    'the component reads floating and the position from the store snapshot',
  );
  const early = component.search(/if \(\s*renderedDomain/);
  const storeAt = component.indexOf('subscribeTaskPaneFloat');
  assert.ok(storeAt > 0 && storeAt < early, 'the float subscription happens before the gate');
  assert.ok(component.includes('const dockRef = useRef<HTMLDivElement | null>(null);'));
  assert.ok(component.indexOf('const dockRef = useRef<') < early, 'the dock ref is declared before the gate');
  assert.ok(component.includes('const floatDrag = useRef<TaskPaneFloatDrag | null>(null);'));
  assert.ok(component.indexOf('const floatDrag = useRef<') < early, 'the drag ref is declared before the gate');

  assert.ok(
    component.includes(
      "className={['sw-taskpane-dock', collapsed ? 'is-collapsed' : '', floating ? 'is-floating' : ''].filter(Boolean).join(' ')}",
    ),
    'the dock root adds is-floating only while floating',
  );
  assert.ok(
    component.includes('style={floating ? { left: `${floatX}px`, top: `${floatY}px` } : undefined}'),
    'the floating dock root applies left/top inline and leaves docked rendering unstyled',
  );
  assert.ok(
    component.includes('style={{ flex: `0 0 ${taskPaneWidth}px`, width: `${taskPaneWidth}px` }}'),
    'the drawer keeps its existing width style inside the floating dock',
  );
  assert.ok(component.includes('ref={dockRef}'));
  assert.ok(component.includes('sw-taskpane__drawer'), 'the drawer stays in the floating dock');
  assert.ok(component.includes('sw-taskpane__resize'), 'the width separator stays in the floating dock');
  assert.ok(component.includes('sw-taskpane__drawer-body'), 'the body stays the drawer scroller');
});

test('the title bar starts a pointer-capture float drag with the 5px threshold and a docked origin', async () => {
  const component = await readModule(COMPONENT);
  const head = between(component, 'className="sw-taskpane__drawer-head"', '<span className="sw-taskpane__drawer-title">');
  for (const token of [
    'onPointerDown={startTaskPaneFloatDrag}',
    'onPointerMove={moveTaskPaneFloatDrag}',
    'onPointerUp={endTaskPaneFloatDrag}',
    'onPointerCancel={endTaskPaneFloatDrag}',
    'onLostPointerCapture={clearTaskPaneFloatDrag}',
    'onDoubleClick={toggleTaskPaneFloat}',
    'onContextMenu={openCustomizeMenu}',
  ]) {
    assert.ok(head.includes(token), `the drawer title bar provides ${token}`);
  }
  const start = between(component, 'const startTaskPaneFloatDrag', 'const moveTaskPaneFloatDrag');
  for (const token of [
    'if (event.button !== 0) return;',
    "target instanceof Element && target.closest('button') !== null",
    'const dockRect = dock.getBoundingClientRect();',
    'const headRect = event.currentTarget.getBoundingClientRect();',
    'originX: dockRect.left,',
    'originY: headRect.top,',
    'startX: event.clientX,',
    'startY: event.clientY,',
    'moved: floating,',
    'event.currentTarget.setPointerCapture(event.pointerId);',
    'event.preventDefault();',
  ]) {
    assert.ok(start.includes(token), `the drag start provides ${token}`);
  }
  const move = between(component, 'const moveTaskPaneFloatDrag', 'const endTaskPaneFloatDrag');
  for (const token of [
    'drag.pointerId !== event.pointerId',
    '!taskPaneDragExceeded(drag.startX, drag.startY, event.clientX, event.clientY)',
    'dragTaskPaneFloatPosition(',
    '{ width: window.innerWidth, height: window.innerHeight }',
    'setTaskPaneFloatPosition(next.x, next.y);',
    'if (!floating) setTaskPaneFloating(true);',
    'event.preventDefault()',
  ]) {
    assert.ok(move.includes(token), `the drag move provides ${token}`);
  }
  const end = between(component, 'const endTaskPaneFloatDrag', 'const toggleTaskPaneFloat');
  for (const token of [
    'drag.pointerId !== event.pointerId',
    'clearTaskPaneFloatDrag();',
    'event.currentTarget.hasPointerCapture(event.pointerId)',
    'event.currentTarget.releasePointerCapture(event.pointerId);',
  ]) {
    assert.ok(end.includes(token), `the drag end provides ${token}`);
  }
  const dock = between(component, 'const onDockTaskPane', 'const startTaskPaneFloatDrag');
  assert.ok(dock.includes('const onDockTaskPane = () => dockTaskPane();'));
  assert.equal(
    (component.match(/window\.addEventListener/g) ?? []).length,
    1,
    'the only window listener is the viewport resize clamp',
  );
  assert.ok(component.includes("window.addEventListener('resize', clampFloatingTaskPane);"));
  assert.doesNotMatch(
    component,
    /window\.addEventListener\(\s*['"](?:pointer|mouse)/,
    'the drag stays on the captured title bar',
  );
});

test('the pane clamps a hydrated floating position on view and re-clamps on resize without per-render writes', async () => {
  const component = await readModule(COMPONENT);
  const helper = between(component, 'const clampFloatingTaskPane', 'useEffect(() => {');
  for (const token of [
    'const dock = dockRef.current;',
    'dock.getBoundingClientRect()',
    'TASK_PANE_FLOAT_WIDTH_DEFAULT',
    'Math.max(dockRect.width, TASK_PANE_FLOAT_WIDTH_DEFAULT)',
    'const current = taskPaneFloatSnapshot();',
    'clampTaskPaneFloatPosition(',
    '{ width: window.innerWidth, height: window.innerHeight }',
    'setTaskPaneFloatPosition(next.x, next.y);',
  ]) {
    assert.ok(helper.includes(token), `the floating clamp provides ${token}`);
  }
  const effect = between(
    component,
    'if (!visible || !floating) return;',
    '}, [visible, floating]);',
  );
  for (const token of [
    'clampFloatingTaskPane();',
    "window.addEventListener('resize', clampFloatingTaskPane);",
    "window.removeEventListener('resize', clampFloatingTaskPane);",
  ]) {
    assert.ok(effect.includes(token), `the viewport clamp effect provides ${token}`);
  }
  assert.equal(
    (component.match(/\[visible, floating\]/g) ?? []).length,
    1,
    'the clamp effect depends only on visibility and the floating flag, not on the position',
  );
  const early = component.search(/if \(\s*renderedDomain/);
  assert.ok(
    component.indexOf('const clampFloatingTaskPane') > 0
      && component.indexOf('const clampFloatingTaskPane') < early,
    'the clamp helper is declared before the render gate',
  );
  assert.ok(
    component.indexOf("window.addEventListener('resize', clampFloatingTaskPane);") < early,
    'the resize clamp listener is wired before the render gate',
  );
});

test('the floating title bar renders the dock button and double-click toggles back to the dock', async () => {
  const component = await readModule(COMPONENT);
  assert.ok(component.includes('const toggleTaskPaneFloat = (event: MouseEvent<HTMLDivElement>) => {'));
  const toggle = between(component, 'const toggleTaskPaneFloat', 'return (');
  for (const token of [
    "target instanceof Element && target.closest('button') !== null",
    'if (Date.now() < suppressFloatClickUntil.current) return;',
    'if (floating) {',
    'dockTaskPane();',
    'clampTaskPaneFloatPosition(',
    '{ width: window.innerWidth, height: window.innerHeight }',
    'setTaskPaneFloatPosition(next.x, next.y);',
    'setTaskPaneFloating(true);',
  ]) {
    assert.ok(toggle.includes(token), `double-click provides ${token}`);
  }

  const dockButton = between(
    component,
    '{floating ? (',
    ') : null}',
  );
  for (const token of [
    "className=\"sw-taskpane__drawer-dock\"",
    "title={t('mechanical.taskpane.dock')}",
    "aria-label={t('mechanical.taskpane.dock')}",
    'onClick={onDockTaskPane}',
    '<Icon name="dock" size={14} />',
  ]) {
    assert.ok(dockButton.includes(token), `the floating title-bar dock button provides ${token}`);
  }
  assert.ok(component.includes('const onDockTaskPane = () => dockTaskPane();'));
  assert.equal(
    (component.match(/mechanical\.taskpane\.dock/g) ?? []).length,
    2,
    'title and aria-label both use the new dock key',
  );
});

test('hiding, switching domains or unmounting clears the drag and returns to the default dock', async () => {
  const component = await readModule(COMPONENT);
  assert.ok(component.includes('const clearTaskPaneFloatDrag = () => {\n    floatDrag.current = null;\n  };'));
  assert.ok(component.includes(
    'suppressFloatClickUntil.current = 0;\n    clearTaskPaneFloatDrag();\n    dockTaskPane();\n  }, [visible]);',
  ));
  assert.ok(component.includes(
    'useEffect(() => () => {\n    suppressFloatClickUntil.current = 0;\n    clearTaskPaneFloatDrag();\n    dockTaskPane();\n  }, []);',
  ));
  const visibleEffect = between(component, 'useEffect(() => {', 'useEffect(() => () => {');
  for (const token of [
    'if (visible) return;',
    'suppressFloatClickUntil.current = 0;',
    'clearTaskPaneFloatDrag();',
    'dockTaskPane();',
  ]) {
    assert.ok(visibleEffect.includes(token), `the hidden/domain-switch effect provides ${token}`);
  }
  setOpenContent('view_palette');
  setTaskPaneFloating(true);
  assert.equal(taskPaneFloatSnapshot().floating, true);
  dockTaskPane();
  assert.deepEqual(taskPaneFloatSnapshot(), { floating: false, x: 0, y: 0 });
});

test('an initially hidden mount keeps the hydrated float preference for the first real view', async () => {
  const component = await readModule(COMPONENT);
  assert.ok(component.includes('const paneWasVisible = useRef(false);'));
  assert.ok(component.includes('if (visible) paneWasVisible.current = true;'));
  const visibleEffect = between(component, 'useEffect(() => {', 'useEffect(() => () => {');
  const guardAt = visibleEffect.indexOf('if (!paneWasVisible.current) return;');
  const dockAt = visibleEffect.indexOf('dockTaskPane();');
  assert.ok(guardAt > 0, 'the hidden-pane cleanup checks whether the pane was ever visible');
  assert.ok(dockAt > guardAt, 'the initial hidden mount returns before docking away the hydrated preference');
});

test('the float path adds no new command, IPC or storage access to the component', async () => {
  const component = stripComments(await readModule(COMPONENT));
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
    'TASK_PANE_FLOAT_STORAGE_KEY',
  ]) {
    assert.equal(component.includes(banned), false, `the float path must not add ${banned}`);
  }
  for (const kept of [
    'sw-taskpane-dock',
    'sw-taskpane__drawer',
    'sw-taskpane__drawer-head',
    'sw-taskpane__drawer-pin',
    'sw-taskpane__drawer-close',
    'sw-taskpane__drawer-body',
    'sw-taskpane__entries',
    'sw-taskpane__resize',
    'aria-expanded={!collapsed}',
    'aria-pressed={pressed}',
    'onClick={() => setOpenContent(null)}',
    "t('mechanical.taskpane.resize')",
    "t('mechanical.taskpane.label')",
  ]) {
    assert.ok(component.includes(kept), `the floating Task Pane keeps ${kept}`);
  }
  assert.doesNotMatch(component, /[\u3400-\u4dbf\u4e00-\u9fff]/, 'the component carries no raw copy');
});
