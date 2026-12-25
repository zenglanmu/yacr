// Mechanical Task Pane pin/unpin and unpinned auto-collapse.
//
// The pin store defaults to true (the existing behaviour: clicks on the drawing
// area never collapse the pane) and persists the choice under its one versioned
// localStorage key. The rail's real pin button toggles it with aria-pressed and
// the two new catalog labels; it stays available while the rail is collapsed.
// When the pane is visible, expanded and unpinned, a capture-phase pointerdown
// on the real `.workspace__canvas` (not interactive overlays or controls)
// collapses it through the existing `setCollapsed(true)` transition. The
// listener detaches after the first collapsing press, on unmount, and when the
// pane hides, collapses or is re-pinned. No command, IPC or second storage key
// is added. The store and classification helpers are imported and executed;
// React and the shipped JSX/CSS contracts are read as source.
import test, { afterEach, beforeEach } from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { readCatalog, readModule } from './helpers.ts';
import {
  TASK_PANE_PIN_STORAGE_KEY,
  TASK_PANE_PIN_STORAGE_VERSION,
  resetTaskPanePinState,
  setPinned,
  subscribeTaskPanePin,
  taskPanePinSnapshot,
  togglePinned,
} from '../src/domains/mechanical/taskpane-pin-store.ts';
import {
  TASK_PANE_AUTO_COLLAPSE_CANVAS_SELECTOR,
  TASK_PANE_AUTO_COLLAPSE_IGNORE_SELECTORS,
  attachTaskPaneAutoCollapse,
  shouldAttachTaskPaneAutoCollapse,
  shouldAutoCollapseTaskPane,
} from '../src/domains/mechanical/taskpane-autocollapse.ts';
import {
  resetTaskPaneUiState,
  setCollapsed,
  setOpenContent,
  taskPaneUiSnapshot,
  toggleCollapsed,
} from '../src/domains/mechanical/taskpane-ui-store.ts';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');

const PIN_STORE = 'domains/mechanical/taskpane-pin-store.ts';
const AUTO = 'domains/mechanical/taskpane-autocollapse.ts';
const COMPONENT = 'domains/mechanical/MechanicalTaskPane.tsx';
const CSS = 'domains/mechanical/mechanical-taskpane.css';
const SCOPE = ':root[data-domain="mechanical"]';
const TASKPANE_KEYS = [
  'mechanical.taskpane.collapse',
  'mechanical.taskpane.customize',
  'mechanical.taskpane.customize_tabs',
  'mechanical.taskpane.default',
  'mechanical.taskpane.expand',
  'mechanical.taskpane.label',
  'mechanical.taskpane.pin',
  'mechanical.taskpane.resize',
  'mechanical.taskpane.unpin',
];

beforeEach(() => {
  resetTaskPanePinState();
  resetTaskPaneUiState();
});
afterEach(() => {
  resetTaskPanePinState();
  resetTaskPaneUiState();
});

function physicalLines(text) {
  return text.endsWith('\n') ? text.slice(0, -1).split('\n').length : text.split('\n').length;
}

function stripComments(source) {
  return source
    .replace(/\/\*[\s\S]*?\*\//g, '')
    .replace(/(^|[^:])\/\/[^\n]*/g, '$1');
}

function between(source, start, end) {
  const from = source.indexOf(start);
  assert.ok(from >= 0, `missing ${start}`);
  const to = source.indexOf(end, from + start.length);
  assert.ok(to > from, `missing ${end} after ${start}`);
  return source.slice(from, to);
}

function scopedRules(css) {
  const clean = css.replace(/\/\*[\s\S]*?\*\//g, '');
  const out = [];
  for (const chunk of clean.split('}')) {
    const open = chunk.indexOf('{');
    if (open === -1) continue;
    const selector = chunk.slice(0, open).trim();
    if (selector === '') continue;
    out.push({ selector, body: chunk.slice(open + 1) });
  }
  return out;
}

function blockFor(css, selector) {
  const found = scopedRules(css).find(rule => rule.selector === selector);
  assert.ok(found, `missing rule: ${selector}`);
  return found.body;
}

// A fake element that answers `closest` for the exact selector markers it
// represents. The classifier loops over the individual selectors, so a click
// inside the canvas is marked with the canvas selector plus any overlay/control
// selector it sits under.
function fakeTarget(markers) {
  const set = new Set(markers);
  return {
    closest(selector) {
      return set.has(selector) ? this : null;
    },
  };
}

function fakeHost() {
  const listeners = new Set();
  const calls = [];
  return {
    calls,
    addEventListener(type, listener, capture) {
      calls.push(['add', type, capture]);
      listeners.add(listener);
    },
    removeEventListener(type, listener, capture) {
      calls.push(['remove', type, capture]);
      listeners.delete(listener);
    },
    dispatch(type, event) {
      for (const listener of [...listeners]) listener(event);
    },
    listenerCount() {
      return listeners.size;
    },
  };
}

test('the pin store defaults to pinned=true and publishes immutable snapshots', () => {
  assert.deepEqual(taskPanePinSnapshot(), { pinned: true });
  assert.equal(Object.isFrozen(taskPanePinSnapshot()), true);
  const before = taskPanePinSnapshot();
  assert.equal(taskPanePinSnapshot(), before, 'an unchanged store returns the same snapshot object');
  assert.equal(setPinned(true), false, 'setting the default is a no-op');
  assert.equal(taskPanePinSnapshot(), before);

  assert.equal(togglePinned(), true);
  assert.deepEqual(taskPanePinSnapshot(), { pinned: false });
  assert.notEqual(taskPanePinSnapshot(), before, 'a change publishes a fresh snapshot');
  assert.equal(before.pinned, true, 'the previous snapshot is not mutated');
  assert.equal(Object.isFrozen(taskPanePinSnapshot()), true);
  assert.equal(setPinned(false), false, 'a repeated value is a no-op');
  assert.equal(togglePinned(), true);
  assert.deepEqual(taskPanePinSnapshot(), { pinned: true });

  assert.equal(setPinned(false), true);
  assert.deepEqual(taskPanePinSnapshot(), { pinned: false });
  assert.equal(setPinned(true), true);
  assert.deepEqual(taskPanePinSnapshot(), { pinned: true });
});

test('the pin store notifies once per real change and reset restores the default', () => {
  let calls = 0;
  const unsubscribe = subscribeTaskPanePin(() => { calls += 1; });
  assert.equal(togglePinned(), true);
  assert.equal(calls, 1, 'one publication for a real change');
  assert.equal(togglePinned(), true);
  assert.equal(calls, 2);
  assert.equal(setPinned(true), false);
  assert.equal(calls, 2, 'a no-op publishes nothing');
  unsubscribe();
  assert.equal(setPinned(false), true);
  assert.equal(calls, 2, 'an unsubscribed listener is not called');
  assert.equal(taskPanePinSnapshot().pinned, false);

  let resetCalls = 0;
  const resetUnsubscribe = subscribeTaskPanePin(() => { resetCalls += 1; });
  resetTaskPanePinState();
  assert.equal(resetCalls, 1, 'reset notifies subscribers once');
  resetUnsubscribe();
  assert.deepEqual(taskPanePinSnapshot(), { pinned: true });
  assert.equal(Object.isFrozen(taskPanePinSnapshot()), true);
});

test('the pin store persists only its one versioned key: no other storage, DOM, IPC, command or React', async () => {
  const source = stripComments(await readModule(PIN_STORE));
  assert.equal(TASK_PANE_PIN_STORAGE_KEY, 'yacr.mechanical.taskPanePinned');
  assert.equal(TASK_PANE_PIN_STORAGE_VERSION, 1);
  assert.deepEqual(
    [...new Set([...source.matchAll(/['"](yacr\.[^'"]+)['"]/g)].map(match => match[1]))],
    ['yacr.mechanical.taskPanePinned'],
    'the store names exactly one storage key',
  );
  assert.ok(source.includes('localStorage'), 'the preference uses localStorage');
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
    "from 'react'",
    'writeSetting',
    'readSettings',
  ]) {
    assert.equal(source.includes(token), false, `pin store must not use ${token}`);
  }
  assert.doesNotMatch(
    source,
    /\b(?:getItem|setItem|removeItem)\(\s*['"]/,
    'every storage access goes through the one key constant',
  );
  assert.ok(source.includes('storage.getItem(TASK_PANE_PIN_STORAGE_KEY)'));
  assert.ok(source.includes('storage.setItem(TASK_PANE_PIN_STORAGE_KEY, JSON.stringify(payload))'));
  assert.ok(source.includes('storage.removeItem(TASK_PANE_PIN_STORAGE_KEY)'));
  assert.doesNotMatch(source, /\.clear\(|\.key\(/, 'the store never touches other storage entries');
  for (const name of [
    'taskPanePinSnapshot',
    'subscribeTaskPanePin',
    'setPinned',
    'togglePinned',
    'hydrateTaskPanePin',
    'resetTaskPanePinState',
  ]) {
    assert.ok(source.includes(`export function ${name}`), `pin store exports ${name}`);
  }
  assert.ok(source.includes('Object.freeze'), 'published snapshots are frozen');
  assert.doesNotMatch(source, /[\u3400-\u4dbf\u4e00-\u9fff]/, 'the pin store carries no raw copy');
});

test('the rail renders a real pin button beside the collapse toggle', async () => {
  const component = await readModule(COMPONENT);
  assert.ok(component.includes("from './taskpane-pin-store.ts'"));
  assert.ok(component.includes("from './taskpane-autocollapse.ts'"));
  assert.match(
    component,
    /import\s*\{[^}]*\bsubscribeTaskPanePin\b[^}]*\}\s*from '\.\/taskpane-pin-store\.ts';/,
  );
  assert.match(
    component,
    /const \{ pinned \} = useSyncExternalStore\(\s*subscribeTaskPanePin,\s*taskPanePinSnapshot,\s*taskPanePinSnapshot,?\s*\)/,
    'the pin store is subscribed through useSyncExternalStore',
  );
  const early = component.search(/if \(\s*renderedDomain/);
  const pinSubscribe = component.indexOf('subscribeTaskPanePin');
  assert.ok(pinSubscribe > 0 && pinSubscribe < early, 'the pin subscription happens before the gate');
  assert.ok(component.includes('const onTogglePinned = () => togglePinned();'));

  const toggleAt = component.indexOf('sw-taskpane__toggle');
  const pinAt = component.indexOf('sw-taskpane__pin');
  const entriesAt = component.indexOf('{!collapsed && (');
  assert.ok(toggleAt > 0, 'the collapse toggle exists');
  assert.ok(pinAt > toggleAt, 'the pin button follows the collapse toggle');
  assert.ok(
    pinAt < entriesAt,
    'the pin button sits outside the collapsed-gated entries block, so it stays usable while collapsed',
  );

  const buttonStart = component.lastIndexOf('<button', pinAt);
  const buttonEnd = component.indexOf('</button>', pinAt);
  assert.ok(buttonStart > 0 && buttonEnd > buttonStart, 'the pin button is a real button element');
  const pinButton = component.slice(buttonStart, buttonEnd);
  for (const token of [
    'type="button"',
    "'sw-taskpane__button'",
    "'sw-taskpane__pin'",
    "title={t(pinned ? 'mechanical.taskpane.unpin' : 'mechanical.taskpane.pin')}",
    "aria-label={t(pinned ? 'mechanical.taskpane.unpin' : 'mechanical.taskpane.pin')}",
    'aria-pressed={pinned}',
    'onClick={onTogglePinned}',
    '<Icon name="pin" size={18} />',
  ]) {
    assert.ok(pinButton.includes(token), `the pin button provides ${token}`);
  }
  for (const kept of [
    'aria-expanded={!collapsed}',
    'aria-pressed={pressed}',
    'const onToggleCollapsed = () => toggleCollapsed();',
    'sw-taskpane__toggle',
    '{!collapsed && (',
    '{!collapsed && openEntry !== null ? (',
    'sw-taskpane__drawer',
    "t('layers.close')",
    'onClick={() => setOpenContent(null)}',
    'onContextMenu={openCustomizeMenu}',
  ]) {
    assert.ok(component.includes(kept), `the Task Pane keeps ${kept}`);
  }
});

test('only a real drawing-area click collapses; overlays and controls are ignored', () => {
  const canvas = TASK_PANE_AUTO_COLLAPSE_CANVAS_SELECTOR;
  assert.equal(canvas, '.workspace__canvas');
  assert.equal(shouldAutoCollapseTaskPane(fakeTarget([canvas])), true, 'bare canvas background');
  assert.equal(
    shouldAutoCollapseTaskPane(fakeTarget(['.native-input', canvas])),
    true,
    'a press on the native input surface is a graphics-area press',
  );
  assert.equal(
    shouldAutoCollapseTaskPane(fakeTarget(['#cad-canvas', canvas])),
    true,
    'a press on the DOM canvas carrier is a graphics-area press',
  );
  const ignored = [
    '.sw-taskpane-dock',
    '.sw-headsup',
    '.sw-confirmation-corner',
    '[role="dialog"]',
    '.context-menu',
    '.navdock',
    '.sw-viewcube',
    '.viewcube',
    '.viewball-layer',
    '.palette-layer',
    '.sw-breadcrumbs',
    '.selection-cycle-list',
    'input',
    'select',
    'textarea',
    'option',
    '[contenteditable="true"]',
    'button',
    'a',
    '[role="button"]',
    '[role="menu"]',
    '[role="menuitem"]',
    '[role="listbox"]',
    '[role="combobox"]',
    '[role="checkbox"]',
    '[role="tooltip"]',
  ];
  for (const selector of ignored) {
    assert.ok(
      TASK_PANE_AUTO_COLLAPSE_IGNORE_SELECTORS.includes(selector),
      `the ignore list names ${selector}`,
    );
    assert.equal(
      shouldAutoCollapseTaskPane(fakeTarget([selector, canvas])),
      false,
      `clicking ${selector} does not collapse the pane`,
    );
  }
  assert.equal(shouldAutoCollapseTaskPane(fakeTarget([])), false, 'a target outside the canvas is ignored');
  assert.equal(
    shouldAutoCollapseTaskPane(fakeTarget(['.sw-taskpane-dock'])),
    false,
    'a press on the dock is outside the canvas',
  );
  assert.equal(shouldAutoCollapseTaskPane(null), false);
  assert.equal(shouldAutoCollapseTaskPane(undefined), false);
  assert.equal(shouldAutoCollapseTaskPane('canvas'), false);
  assert.equal(shouldAutoCollapseTaskPane({}), false);
  assert.equal(
    shouldAutoCollapseTaskPane({ closest() { throw new Error('bad selector'); } }),
    false,
    'a throwing closest lookup is ignored',
  );
});

test('the listener attaches only while visible, expanded and unpinned', () => {
  assert.equal(shouldAttachTaskPaneAutoCollapse(true, false, false), true);
  assert.equal(shouldAttachTaskPaneAutoCollapse(true, true, false), false, 'collapsed');
  assert.equal(shouldAttachTaskPaneAutoCollapse(true, false, true), false, 'pinned');
  assert.equal(shouldAttachTaskPaneAutoCollapse(false, false, false), false, 'hidden');
  assert.equal(shouldAttachTaskPaneAutoCollapse(true, true, true), false);
  assert.equal(shouldAttachTaskPaneAutoCollapse(false, true, true), false);
});

test('a capture-phase canvas pointerdown collapses once and detaches; cleanup covers unmount', () => {
  const host = fakeHost();
  let collapses = 0;
  const detach = attachTaskPaneAutoCollapse(host, () => { collapses += 1; });
  assert.deepEqual(host.calls, [['add', 'pointerdown', true]], 'capture-phase pointerdown listener');
  assert.equal(host.listenerCount(), 1);

  const canvas = fakeTarget(['.workspace__canvas']);
  const dock = fakeTarget(['.sw-taskpane-dock']);

  // A non-primary button (a context-menu press) never collapses.
  host.dispatch('pointerdown', { button: 2, target: canvas });
  assert.equal(collapses, 0);
  assert.equal(host.listenerCount(), 1);

  // An ignored overlay click leaves the listener attached.
  host.dispatch('pointerdown', {
    button: 0,
    target: fakeTarget(['.sw-headsup', '.workspace__canvas']),
  });
  assert.equal(collapses, 0);
  assert.equal(host.listenerCount(), 1);
  host.dispatch('pointerdown', {
    button: 0,
    target: fakeTarget(['[role="dialog"]', '.workspace__canvas']),
  });
  assert.equal(collapses, 0);
  assert.equal(host.listenerCount(), 1);

  // The real canvas press collapses once and removes the listener.
  host.dispatch('pointerdown', { button: 0, target: canvas });
  assert.equal(collapses, 1);
  assert.equal(host.listenerCount(), 0, 'the listener is removed after the collapsing press');
  host.dispatch('pointerdown', { button: 0, target: canvas });
  assert.equal(collapses, 1, 'repeated events after the collapse are no-ops');
  detach();
  assert.equal(collapses, 1);

  // A fresh attachment is removed by cleanup before any click (unmount/hide).
  const second = fakeHost();
  let secondCollapses = 0;
  const stop = attachTaskPaneAutoCollapse(second, () => { secondCollapses += 1; });
  assert.equal(second.listenerCount(), 1);
  stop();
  assert.equal(second.listenerCount(), 0);
  second.dispatch('pointerdown', { button: 0, target: canvas });
  assert.equal(secondCollapses, 0);

  // A dock press is never a canvas press and keeps the listener attached.
  const third = fakeHost();
  let thirdCollapses = 0;
  const stopThird = attachTaskPaneAutoCollapse(third, () => { thirdCollapses += 1; });
  third.dispatch('pointerdown', { button: 0, target: dock });
  assert.equal(thirdCollapses, 0);
  assert.equal(third.listenerCount(), 1);
  stopThird();
  assert.equal(third.listenerCount(), 0);
});

test('the component wires the helper through the visible/expanded/unpinned effect', async () => {
  const component = await readModule(COMPONENT);
  assert.match(
    component,
    /import\s*\{[^}]*\battachTaskPaneAutoCollapse\b[^}]*\bshouldAttachTaskPaneAutoCollapse\b[^}]*\}\s*from '\.\/taskpane-autocollapse\.ts';/,
  );
  const effect = between(
    component,
    'if (!shouldAttachTaskPaneAutoCollapse(visible, collapsed, pinned)) return;',
    '}, [visible, collapsed, pinned]);',
  );
  assert.ok(
    effect.includes('return attachTaskPaneAutoCollapse(window, () => setCollapsed(true));'),
    'the effect attaches the capture listener and collapses through the UI store',
  );
  const effectAt = component.indexOf('shouldAttachTaskPaneAutoCollapse(visible, collapsed, pinned)');
  const early = component.search(/if \(\s*renderedDomain/);
  assert.ok(effectAt > 0 && effectAt < early, 'the effect runs before the render gate');
  assert.equal(
    (component.match(/shouldAttachTaskPaneAutoCollapse\(visible, collapsed, pinned\)/g) ?? []).length,
    1,
    'one gated auto-collapse effect',
  );
  assert.equal(
    (component.match(/\[visible, collapsed, pinned\]/g) ?? []).length,
    1,
    'the effect re-runs when visibility, collapse or pin changes',
  );
  assert.equal(component.includes('window.addEventListener'), false, 'the helper owns the capture wiring');
  assert.equal(component.includes('setCollapsed(false)'), false, 'the component never expands the collapse flag directly');
  assert.equal(
    (component.match(/setCollapsed\(/g) ?? []).length,
    2,
    'only the canvas and new-document auto-collapse set the flag directly',
  );
  assert.ok(component.includes('const onToggleCollapsed = () => toggleCollapsed();'));
  assert.ok(component.includes('onClick={onToggleCollapsed}'), 'the rail toggle still expands the pane');

  const auto = await readModule(AUTO);
  assert.ok(auto.includes("host.addEventListener('pointerdown', onPointerDown, true)"), 'capture-phase attach');
  assert.ok(auto.includes("host.removeEventListener('pointerdown', onPointerDown, true)"), 'detach on cleanup');
});

test('pin state and the existing collapse transition compose; the rail toggle still expands', () => {
  assert.equal(taskPanePinSnapshot().pinned, true, 'pinned=true keeps the existing behaviour by default');
  assert.equal(taskPaneUiSnapshot().collapsed, false);
  assert.equal(shouldAttachTaskPaneAutoCollapse(true, taskPaneUiSnapshot().collapsed, taskPanePinSnapshot().pinned), false);

  setOpenContent('view_palette');
  assert.equal(setPinned(false), true);
  assert.equal(
    shouldAttachTaskPaneAutoCollapse(true, taskPaneUiSnapshot().collapsed, taskPanePinSnapshot().pinned),
    true,
    'unpinned and expanded enables the auto-collapse listener',
  );
  setCollapsed(true);
  assert.deepEqual(
    taskPaneUiSnapshot(),
    { collapsed: true, openContent: null },
    'the auto-collapse transition closes the drawer and collapses the rail',
  );
  assert.equal(
    shouldAttachTaskPaneAutoCollapse(true, taskPaneUiSnapshot().collapsed, taskPanePinSnapshot().pinned),
    false,
    'collapsing removes the listener eligibility',
  );
  toggleCollapsed();
  assert.deepEqual(taskPaneUiSnapshot(), { collapsed: false, openContent: null }, 'the rail toggle expands again');
  assert.equal(taskPanePinSnapshot().pinned, false, 'expanding keeps the pin state');
  assert.equal(togglePinned(), true);
  assert.equal(taskPanePinSnapshot().pinned, true, 're-pinning restores the default protection');
  assert.equal(
    shouldAttachTaskPaneAutoCollapse(true, taskPaneUiSnapshot().collapsed, taskPanePinSnapshot().pinned),
    false,
    'a pinned pane never attaches the auto-collapse listener',
  );
});

test('the pin path adds no command, IPC, storage or raw copy', async () => {
  const auto = stripComments(await readModule(AUTO));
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
    'writeSetting',
    'readSettings',
  ]) {
    assert.equal(auto.includes(token), false, `auto-collapse module must not use ${token}`);
  }
  assert.ok(auto.includes("addEventListener('pointerdown'"), 'the helper uses pointerdown');
  assert.ok(auto.includes('shouldAutoCollapseTaskPane'), 'the helper classifies the target');

  const component = await readModule(COMPONENT);
  for (const banned of [
    "'cad_command'",
    '"cad_command"',
    'invoke(',
    '@tauri-apps',
    'localStorage',
    'sessionStorage',
    'indexedDB',
    'queueCadCommand',
    'runCommand',
    'fetch(',
    'SHELL_ACTIONS.taskPane',
  ]) {
    assert.equal(component.includes(banned), false, `the pane must not add ${banned}`);
  }
  assert.doesNotMatch(component, /[\u3400-\u4dbf\u4e00-\u9fff]/, 'the component carries no raw copy');
});

test('the pin button styles stay in the mechanical scope and keep the 26px rail', async () => {
  const css = await readModule(CSS);
  for (const { selector } of scopedRules(css)) {
    for (const part of selector.split(',')) {
      assert.ok(part.trim().startsWith(SCOPE), `unscoped selector: ${part.trim()}`);
      assert.ok(part.includes('.sw-taskpane'), `not a Task Pane selector: ${part.trim()}`);
    }
  }
  const base = blockFor(css, `${SCOPE} .sw-taskpane__button.sw-taskpane__pin`);
  assert.ok(base.includes('color: var(--mech-icon);'));
  const pressed = blockFor(css, `${SCOPE} .sw-taskpane__button.sw-taskpane__pin[aria-pressed="true"]`);
  assert.ok(pressed.includes('background: var(--mech-pressed);'));
  assert.ok(pressed.includes('border-color: var(--mech-hover-edge);'));
  assert.ok(pressed.includes('color: var(--mech-ink);'));

  const rail = blockFor(css, `${SCOPE} .sw-taskpane`);
  assert.ok(rail.includes('flex: 0 0 26px;'), 'the rail stays 26px');
  assert.ok(rail.includes('width: 26px;'));
  const button = blockFor(css, `${SCOPE} .sw-taskpane__button`);
  assert.ok(button.includes('height: 24px;'), 'the pin uses the existing 24px button pitch');
  const clean = stripComments(css);
  assert.equal(clean.includes('position: absolute'), false);
  assert.equal(clean.includes('position: fixed'), false);
  assert.equal(clean.includes('z-index:'), false);
  assert.equal(clean.includes('addEventListener'), false);
});

test('both catalogs carry the pin and unpin labels with matching keys', () => {
  assert.deepEqual(Object.keys(zh).sort(), Object.keys(en).sort());
  assert.equal(zh['mechanical.taskpane.pin'], '固定任务窗格');
  assert.equal(en['mechanical.taskpane.pin'], 'Pin Task Pane');
  assert.equal(zh['mechanical.taskpane.unpin'], '取消固定任务窗格');
  assert.equal(en['mechanical.taskpane.unpin'], 'Unpin Task Pane');
  for (const value of [
    zh['mechanical.taskpane.pin'],
    en['mechanical.taskpane.pin'],
    zh['mechanical.taskpane.unpin'],
    en['mechanical.taskpane.unpin'],
  ]) {
    assert.doesNotMatch(value, /solidworks|sketchup|revit|autocad/i);
    assert.doesNotMatch(value, /未实现|pending|宿主|host|not implemented/i);
  }
  for (const catalog of [zh, en]) {
    assert.deepEqual(
      Object.keys(catalog).filter(key => key.startsWith('mechanical.taskpane.')).sort(),
      TASKPANE_KEYS,
      'the pin and unpin labels are the only new Task Pane keys in this round',
    );
  }
});

test('the new pin files and this suite stay within the file-size gate', async () => {
  const files = [
    [PIN_STORE, await readModule(PIN_STORE)],
    [AUTO, await readModule(AUTO)],
    [COMPONENT, await readModule(COMPONENT)],
    [CSS, await readModule(CSS)],
    ['test/mechanical-taskpane-pin.test.ts', await readFile(new URL(import.meta.url), 'utf8')],
  ];
  for (const [label, text] of files) {
    const lines = physicalLines(text);
    assert.ok(lines > 0 && lines <= 1000, `${label} has ${lines} lines`);
  }
});
