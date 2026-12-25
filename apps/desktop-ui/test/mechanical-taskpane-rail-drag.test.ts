// Mechanical Task Pane rail drag reorder: the visible rail entries are HTML5
// drag sources and drop targets wired to the existing `moveTaskPaneTab`
// transition, drops above/below a target resolve to the same before-id rule as
// the Customize dialog, same/unknown/unchanged drops are no-ops, a trailing
// click is suppressed, hidden entries are not rendered and keep their stored
// slots, and the shared version-3 preference is the only persisted state. The
// component and stylesheet contracts read the shipped source; the store is
// imported and executed with an injected global localStorage.
import test, { afterEach, beforeEach } from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { readCatalog, readModule } from './helpers.ts';
import {
  hydrateTaskPaneTabs,
  moveTaskPaneTab,
  resetTaskPaneTabsState,
  setTaskPaneTabVisible,
  TASK_PANE_TABS_STORAGE_KEY,
  TASK_PANE_TABS_STORAGE_VERSION,
  taskPaneTabOrderSnapshot,
  taskPaneTabsSnapshot,
} from '../src/domains/mechanical/taskpane-tabs-store.ts';
import { resetTaskPaneUiState } from '../src/domains/mechanical/taskpane-ui-store.ts';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');

const COMPONENT = 'domains/mechanical/MechanicalTaskPane.tsx';
const CSS = 'domains/mechanical/mechanical-taskpane-raildrag.css';
const RAIL_CSS = 'domains/mechanical/mechanical-taskpane.css';
const DIALOG = 'domains/mechanical/TaskPaneTabsDialog.tsx';
const SCOPE = ':root[data-domain="mechanical"]';

const ENTRY_IDS = [
  'resources', 'file_explorer', 'view_palette', 'appearance', 'custom_properties',
  'properties', 'parameters', 'fileinfo', 'recent', 'options',
  'action_recorder', 'diagnostics',
];

beforeEach(() => {
  resetTaskPaneUiState();
  resetTaskPaneTabsState();
});
afterEach(() => {
  resetTaskPaneUiState();
  resetTaskPaneTabsState();
});

function physicalLines(text) {
  return text.endsWith('\n') ? text.slice(0, -1).split('\n').length : text.split('\n').length;
}

function stripComments(source) {
  return source
    .replace(/\/\*[\s\S]*?\*\//g, '')
    .replace(/(^|[^:])\/\/[^\n]*/g, '$1');
}

function memoryStorage(initial = {}) {
  const entries = new Map(Object.entries(initial));
  const storage = {
    entries,
    writes: 0,
    removes: 0,
    getItem: key => (entries.has(key) ? entries.get(key) : null),
    setItem: (key, value) => {
      storage.writes += 1;
      entries.set(key, String(value));
    },
    removeItem: key => {
      storage.removes += 1;
      entries.delete(key);
    },
  };
  return storage;
}

function replaceLocalStorage(descriptor) {
  const previous = Object.getOwnPropertyDescriptor(globalThis, 'localStorage');
  Object.defineProperty(globalThis, 'localStorage', { configurable: true, ...descriptor });
  return () => {
    if (previous === undefined) delete globalThis.localStorage;
    else Object.defineProperty(globalThis, 'localStorage', previous);
  };
}

function withLocalStorage(storage, body) {
  const restore = replaceLocalStorage({ writable: true, value: storage });
  try {
    return body();
  } finally {
    restore();
  }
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

function visibleRailIds() {
  const snapshot = taskPaneTabsSnapshot();
  return snapshot.orderIds.filter(id => !snapshot.hiddenIds.has(id));
}

test('the visible rail buttons are HTML5 drag sources wired to moveTaskPaneTab', async () => {
  const component = await readModule(COMPONENT);
  const code = stripComments(component);
  assert.ok(component.includes("import { useEffect, useRef, useState } from 'react';"));
  assert.ok(component.includes("import type { DragEvent, MouseEvent } from 'react';"));
  assert.ok(component.includes('TaskPaneEntryId'));
  assert.ok(code.includes('moveTaskPaneTab,'));
  assert.ok(code.includes("from './taskpane-tabs-store.ts';"));
  assert.ok(component.includes("import './mechanical-taskpane.css';"));
  assert.ok(component.includes("import './mechanical-taskpane-raildrag.css';"));
  assert.ok(
    component.indexOf("import './mechanical-taskpane.css';")
      < component.indexOf("import './mechanical-taskpane-raildrag.css';"),
    'the drag decoration loads after the accepted rail geometry',
  );
  for (const token of [
    'draggable',
    'data-entry-id={entry.id}',
    'onDragStart={event => {',
    'onDragOver={event => {',
    'onDragLeave={event => {',
    'onDrop={event => {',
    'onDragEnd={() => {',
    "event.dataTransfer.effectAllowed = 'move';",
    "event.dataTransfer.setData('text/plain', entry.id);",
    "event.dataTransfer.dropEffect = 'move';",
    "event.dataTransfer.getData('text/plain')",
    "const sourceId = transferred !== '' ? transferred : draggingId;",
    'sourceId !== null',
    'sourceId !== entry.id',
    'isTaskPaneEntryId(sourceId)',
    'if (draggingId === null || draggingId === entry.id) return;',
    'moveTaskPaneTab(',
    'is-drop-before',
    'is-drop-after',
    'is-dragging',
    'suppressClickUntil',
    'dropBeforeId(entry.id, isBeforeMidpoint(event))',
    'tabs.orderIds[index + 1] ?? null',
    'onClick={() => onEntryClick(entry)}',
  ]) {
    assert.ok(code.includes(token), `the rail wires drag reorder: ${token}`);
  }
  const entriesAt = code.indexOf('sw-taskpane__entries');
  const buttonAt = code.indexOf('data-entry-id={entry.id}', entriesAt);
  const draggableAt = code.indexOf('draggable', buttonAt);
  const toggleBlock = code.slice(code.indexOf('sw-taskpane__toggle'), entriesAt);
  assert.ok(entriesAt > 0, 'the entries wrapper exists');
  assert.ok(buttonAt > entriesAt, 'only entry buttons carry the drag entry id');
  assert.ok(draggableAt > buttonAt, 'the entry button is draggable');
  assert.equal(toggleBlock.includes('draggable'), false, 'the collapse toggle is not a drag source');
  assert.ok(
    code.indexOf('{!collapsed && (') < draggableAt,
    'the draggable buttons stay inside the expanded-only entries branch',
  );
  assert.ok(
    code.includes('if (Date.now() < suppressClickUntil.current) return;'),
    'a click that trails a drag is suppressed before opening content',
  );
  assert.ok(
    code.includes('suppressClickUntil.current = Number.POSITIVE_INFINITY;'),
    'dragging suppresses clicks until drag end',
  );
  assert.ok(
    code.includes('suppressClickUntil.current = Date.now() + 150;'),
    'drag end suppresses a trailing click briefly',
  );
  assert.equal(code.split('clearDrag();').length - 1, 2, 'drop and drag end both clear the drag state');
  assert.match(
    code,
    /setDraggingId\(null\);\s*setDropTarget\(null\);/,
    'the drag state has a clear transition',
  );
  assert.ok(code.includes('setDraggingId(entry.id);'));
  assert.ok(code.includes('setDropTarget(current => ('));
  assert.ok(
    code.includes('related instanceof Node && event.currentTarget.contains(related)'),
    'dragleave ignores moves inside the same button',
  );
  assert.match(
    code,
    /if \(visible\) return;[\s\S]*setDraggingId\(null\);[\s\S]*setDropTarget\(null\);/,
    'a hidden dock clears any pending drag state',
  );
  assert.match(
    code,
    /const railEntries = taskPaneVisibleEntryIds\(tabs\.orderIds, tabs\.hiddenIds, simplified\)\s*\.map\(id => taskPaneEntry\(id\)\);/,
    'the rail still renders only visible entries in the persisted order, filtered by the simplified subset',
  );
  assert.match(
    code,
    /const isBeforeMidpoint = \(event: DragEvent<HTMLButtonElement>\): boolean => \{\s*const rect = event\.currentTarget\.getBoundingClientRect\(\);\s*return event\.clientY < rect\.top \+ rect\.height \/ 2;/,
    'the drop half follows the target button midpoint',
  );
  for (const kept of [
    'aria-expanded={!collapsed}',
    'aria-pressed={pressed}',
    'const onToggleCollapsed = () => toggleCollapsed();',
    'const outcome = taskPaneClick(openContent, entry.id);',
    'sw-taskpane__drawer',
  ]) {
    assert.ok(component.includes(kept), `the Task Pane keeps ${kept}`);
  }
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
    'TASK_PANE_TABS_STORAGE_KEY',
  ]) {
    assert.equal(code.includes(banned), false, `the pane must not add ${banned}`);
  }
  assert.doesNotMatch(component, /[\u3400-\u4dbf\u4e00-\u9fff]/, 'the component carries no raw copy');
});

test('rail drops above, below and on the last entry use the real store transition', () => {
  assert.equal(
    moveTaskPaneTab('diagnostics', 'view_palette'),
    true,
    'an upper-half drop moves the dragged entry before the target',
  );
  assert.deepEqual([...taskPaneTabOrderSnapshot()], [
    'resources', 'file_explorer', 'diagnostics', 'view_palette', 'appearance', 'custom_properties',
    'properties', 'parameters', 'fileinfo', 'recent', 'options', 'action_recorder',
  ]);

  resetTaskPaneTabsState();
  assert.equal(
    moveTaskPaneTab('view_palette', 'properties'),
    true,
    'a lower-half drop moves the dragged entry before the target next entry',
  );
  assert.deepEqual([...taskPaneTabOrderSnapshot()], [
    'resources', 'file_explorer', 'appearance', 'custom_properties', 'view_palette', 'properties',
    'parameters', 'fileinfo', 'recent', 'options', 'action_recorder', 'diagnostics',
  ]);

  resetTaskPaneTabsState();
  assert.equal(
    moveTaskPaneTab('view_palette', null),
    true,
    'a lower-half drop on the last entry moves the dragged entry to the end',
  );
  assert.deepEqual([...taskPaneTabOrderSnapshot()], [
    'resources', 'file_explorer', 'appearance', 'custom_properties', 'properties', 'parameters',
    'fileinfo', 'recent', 'options', 'action_recorder', 'diagnostics', 'view_palette',
  ]);
});

test('same, unknown, unchanged and already-last rail drops are no-ops that write nothing', () => {
  const storage = memoryStorage();
  withLocalStorage(storage, () => {
    assert.equal(moveTaskPaneTab('view_palette', 'view_palette'), false, 'a self drop is a no-op');
    assert.equal(moveTaskPaneTab('not_an_entry', 'view_palette'), false, 'an unknown source is a no-op');
    assert.equal(moveTaskPaneTab('view_palette', 'not_an_entry'), false, 'an unknown target is a no-op');
    assert.equal(moveTaskPaneTab('view_palette', 'appearance'), false, 'an unchanged move is a no-op');
    assert.equal(moveTaskPaneTab('appearance', 'appearance'), false, 'a drop below the preceding target resolves to the source itself');
    assert.equal(moveTaskPaneTab('diagnostics', null), false, 'the last entry is already at the end');
    assert.equal(storage.writes, 0, 'no refused move writes the preference');
    assert.equal(storage.entries.size, 0);
    assert.deepEqual([...taskPaneTabOrderSnapshot()], ENTRY_IDS);
  });
});

test('hidden rail entries stay filtered while the full version-3 order moves and survives a restart', () => {
  const storage = memoryStorage();
  withLocalStorage(storage, () => {
    assert.equal(setTaskPaneTabVisible('properties', false), true);
    assert.equal(setTaskPaneTabVisible('options', false), true);
    assert.deepEqual(visibleRailIds(), [
      'resources', 'file_explorer', 'view_palette', 'appearance', 'custom_properties', 'parameters', 'fileinfo', 'recent', 'action_recorder', 'diagnostics',
    ]);

    assert.equal(moveTaskPaneTab('diagnostics', 'view_palette'), true);
    const order = [
      'resources', 'file_explorer', 'diagnostics', 'view_palette', 'appearance', 'custom_properties',
      'properties', 'parameters', 'fileinfo', 'recent', 'options', 'action_recorder',
    ];
    assert.deepEqual([...taskPaneTabOrderSnapshot()], order, 'hidden entries keep their stored slots');
    assert.deepEqual(visibleRailIds(), [
      'resources', 'file_explorer', 'diagnostics', 'view_palette', 'appearance', 'custom_properties', 'parameters', 'fileinfo', 'recent', 'action_recorder',
    ]);
    assert.deepEqual(
      [...taskPaneTabsSnapshot().hiddenIds].sort(),
      ['options', 'properties'],
      'reordering changes neither visibility nor the last-visible rule',
    );
    assert.deepEqual(JSON.parse(storage.entries.get(TASK_PANE_TABS_STORAGE_KEY)), {
      version: TASK_PANE_TABS_STORAGE_VERSION,
      hidden: ['properties', 'options'],
      order,
      defaultId: null,
    });
    assert.equal(storage.entries.size, 1, 'the only stored key is the existing tab preference');
    assert.equal(storage.writes, 3, 'two visibility changes and one move each write once');

    const persisted = storage.entries.get(TASK_PANE_TABS_STORAGE_KEY);
    resetTaskPaneTabsState();
    assert.equal(storage.entries.has(TASK_PANE_TABS_STORAGE_KEY), false);
    storage.entries.set(TASK_PANE_TABS_STORAGE_KEY, persisted);
    hydrateTaskPaneTabs();
    assert.deepEqual([...taskPaneTabOrderSnapshot()], order);
    assert.deepEqual([...taskPaneTabsSnapshot().hiddenIds].sort(), ['options', 'properties']);
    assert.deepEqual(visibleRailIds(), [
      'resources', 'file_explorer', 'diagnostics', 'view_palette', 'appearance', 'custom_properties', 'parameters', 'fileinfo', 'recent', 'action_recorder',
    ]);
  });
});

test('the rail drag stylesheet is mechanical-scoped and leaves the accepted geometry alone', async () => {
  const css = await readModule(CSS);
  const clean = css.replace(/\/\*[\s\S]*?\*\//g, '');
  const parsed = scopedRules(css);
  assert.ok(parsed.length >= 6, `expected the full rail drag coverage, got ${parsed.length} rules`);
  for (const { selector } of parsed) {
    for (const part of selector.split(',')) {
      assert.ok(part.trim().startsWith(SCOPE), `unscoped selector: ${part.trim()}`);
      assert.ok(
        part.includes('.sw-taskpane__entries') && part.includes('.sw-taskpane__button'),
        `not a Task Pane rail entry selector: ${part.trim()}`,
      );
    }
  }
  for (const token of [
    'cursor: grab;',
    'cursor: grabbing;',
    'opacity: .55;',
    '.sw-taskpane__button.is-dragging',
    '.sw-taskpane__button.is-drop-before::before',
    '.sw-taskpane__button.is-drop-after::before',
    'background: var(--focus);',
    'pointer-events: none;',
    'position: relative;',
  ]) {
    assert.ok(clean.includes(token), `the rail drag stylesheet provides ${token}`);
  }
  for (const banned of [
    '26px',
    '350px',
    '52px',
    '.sw-taskpane-dock',
    '.sw-taskpane__drawer',
    '@import',
    'url(',
    'data:',
    '@media',
    '@keyframes',
    'z-index',
    'position: fixed',
    'SolidWorks',
    'SOLIDWORKS',
  ]) {
    assert.equal(clean.includes(banned), false, `the rail drag stylesheet must not add ${banned}`);
  }
  const rail = await readModule(RAIL_CSS);
  assert.ok(rail.includes('flex: 0 0 26px;'), 'the accepted 26px rail is unchanged');
  assert.ok(rail.includes('width: 26px;'));
  assert.ok(rail.includes('flex: 0 0 350px;'), 'the accepted 350px drawer is unchanged');
  assert.ok(rail.includes('width: 350px;'));
  assert.ok(rail.includes('padding-top: 52px;'), 'the top inset is unchanged');
  const dialog = await readModule(DIALOG);
  assert.ok(dialog.includes('moveTaskPaneTab('), 'the existing dialog drag stays on the same store transition');
});

test('the rail drag adds no new Task Pane i18n keys and keeps the catalogs aligned', () => {
  assert.deepEqual(Object.keys(zh).sort(), Object.keys(en).sort());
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
      'rail drag reuses existing labels; the resize key belongs to the separator round',
    );
  }
});

test('the changed rail drag files stay within the code-file size gate', async () => {
  const files = [
    [COMPONENT, await readModule(COMPONENT)],
    [CSS, await readModule(CSS)],
    ['test/mechanical-taskpane-rail-drag.test.ts', await readFile(new URL(import.meta.url), 'utf8')],
  ];
  for (const [label, text] of files) {
    const lines = physicalLines(text);
    assert.ok(lines > 0 && lines <= 1000, `${label} has ${lines} lines`);
  }
});
