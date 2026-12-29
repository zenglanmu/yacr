// Split out of `mechanical-taskpane-pin.test.ts` (piece 2) to keep both files within the 500-line gate.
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

test('the open drawer title bar carries the same pin control between title and close', async () => {
  const component = await readModule(COMPONENT);
  const openDrawerAt = component.indexOf('{!collapsed && openEntry !== null ? (');
  const drawerBodyAt = component.indexOf('<div className="sw-taskpane__drawer-body">');
  assert.ok(openDrawerAt > 0 && drawerBodyAt > openDrawerAt, 'the open-drawer branch exists');
  const drawerPinAt = component.indexOf('sw-taskpane__drawer-pin', openDrawerAt);
  assert.ok(
    drawerPinAt > openDrawerAt && drawerPinAt < drawerBodyAt,
    'the drawer pin lives in the open drawer head, so a closed or collapsed drawer renders none',
  );
  assert.equal(
    component.slice(0, openDrawerAt).includes('sw-taskpane__drawer-pin'),
    false,
    'the drawer pin never renders outside the open-drawer branch',
  );
  const headAt = component.indexOf('className="sw-taskpane__drawer-head"', openDrawerAt);
  const titleAt = component.indexOf('sw-taskpane__drawer-title', headAt);
  const closeAt = component.indexOf('sw-taskpane__drawer-close', drawerPinAt);
  assert.ok(headAt > openDrawerAt, 'the drawer title bar exists');
  assert.ok(titleAt > headAt, 'the title precedes the pin');
  assert.ok(drawerPinAt > titleAt, 'the pin follows the title');
  assert.ok(closeAt > drawerPinAt, 'the pin sits before the close button');

  const pinButton = component.slice(
    component.lastIndexOf('<button', drawerPinAt),
    component.indexOf('</button>', drawerPinAt),
  );
  for (const token of [
    'type="button"',
    "'sw-taskpane__drawer-pin'",
    "pinned ? 'is-active' : ''",
    "title={t(pinned ? 'mechanical.taskpane.unpin' : 'mechanical.taskpane.pin')}",
    "aria-label={t(pinned ? 'mechanical.taskpane.unpin' : 'mechanical.taskpane.pin')}",
    'aria-pressed={pinned}',
    'onClick={onTogglePinned}',
    '<Icon name="pin" size={14} />',
  ]) {
    assert.ok(pinButton.includes(token), `the drawer pin provides ${token}`);
  }
  // Closing the drawer or collapsing the pane never touches the pin store:
  // the drawer is simply gone and only the UI store transitions.
  setOpenContent('parameters');
  setPinned(false);
  setCollapsed(true);
  assert.deepEqual(taskPaneUiSnapshot(), { collapsed: true, openContent: null });
  assert.equal(taskPanePinSnapshot().pinned, false, 'closing/collapsing keeps the chosen pin state');
  setCollapsed(false);
  assert.equal(taskPanePinSnapshot().pinned, false, 'expanding again keeps the same pin state');
});

test('the rail and drawer pins share one store subscription and one toggle transition', async () => {
  const component = stripComments(await readModule(COMPONENT));
  assert.equal(
    (component.match(/useSyncExternalStore\(\s*subscribeTaskPanePin/g) ?? []).length,
    1,
    'one pin subscription serves both buttons',
  );
  assert.equal(
    (component.match(/from '\.\/taskpane-pin-store\.ts'/g) ?? []).length,
    1,
    'the component imports the pin store once',
  );
  assert.equal(
    (component.match(/const onTogglePinned = \(\) => togglePinned\(\);/g) ?? []).length,
    1,
    'one shared toggle callback',
  );
  assert.equal(
    (component.match(/onClick=\{onTogglePinned\}/g) ?? []).length,
    2,
    'the rail pin and the drawer pin both use the shared callback',
  );
  assert.equal(
    (component.match(/aria-pressed=\{pinned\}/g) ?? []).length,
    2,
    'both pins present the one pinned state',
  );
  assert.equal(
    (component.match(
      /title=\{t\(pinned \? 'mechanical\.taskpane\.unpin' : 'mechanical\.taskpane\.pin'\)\}/g,
    ) ?? []).length,
    2,
    'both pins reuse the existing pin/unpin labels',
  );
  assert.equal(component.includes('setPinned('), false, 'the drawer pin adds no second setter path');
  assert.equal(
    component.includes('useState'),
    true,
    'local state stays limited to the menu, dialog and drag presentation',
  );
  assert.equal(
    component.includes('TASK_PANE_PIN_STORAGE_KEY'),
    false,
    'the component never reads the pin storage key directly',
  );

  // Both buttons subscribe to the same published store: a single toggle
  // notifies both readers and a second set is a no-op.
  let railCalls = 0;
  let drawerCalls = 0;
  const unsubRail = subscribeTaskPanePin(() => { railCalls += 1; });
  const unsubDrawer = subscribeTaskPanePin(() => { drawerCalls += 1; });
  setOpenContent('view_palette');
  assert.equal(togglePinned(), true);
  assert.equal(taskPanePinSnapshot().pinned, false);
  assert.equal(railCalls, 1, 'the rail pin reader sees the toggle');
  assert.equal(drawerCalls, 1, 'the drawer pin reader sees the same toggle');
  assert.equal(setPinned(false), false, 'a repeated state publishes nothing to either pin');
  assert.equal(railCalls, 1);
  assert.equal(drawerCalls, 1);
  assert.equal(setPinned(true), true);
  assert.equal(railCalls, 2);
  assert.equal(drawerCalls, 2);
  assert.equal(taskPaneUiSnapshot().openContent, 'view_palette', 'toggling either pin never closes the drawer');
  unsubRail();
  unsubDrawer();
});

test('the drawer title-bar pin adds no command, IPC, storage key or new i18n', async () => {
  const component = stripComments(await readModule(COMPONENT));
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
    'writeSetting',
    'readSettings',
    'TASK_PANE_PIN_STORAGE_KEY',
  ]) {
    assert.equal(component.includes(banned), false, `the drawer pin must not add ${banned}`);
  }
  assert.equal(
    (component.match(/from '\.\/taskpane-pin-store\.ts'/g) ?? []).length,
    1,
    'no second pin store module is added',
  );
  for (const label of ['mechanical.taskpane.pin', 'mechanical.taskpane.unpin']) {
    assert.ok(component.includes(label), `the drawer pin reuses ${label}`);
  }
  assert.ok(component.includes("t('layers.close')"), 'the drawer close button keeps its shared label');
});
export { AUTO, COMPONENT, CSS, PIN_STORE, SCOPE, TASKPANE_KEYS, between, blockFor, en, fakeHost, fakeTarget, physicalLines, scopedRules, stripComments, zh };
