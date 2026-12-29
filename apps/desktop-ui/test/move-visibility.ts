// Split out of `mechanical-taskpane-customize.test.ts` (piece 3) to keep both files within the 500-line gate.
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


test('move and visibility changes persist version 2 with the full order and a restart restores both', () => {
  const storage = memoryStorage();
  withLocalStorage(storage, () => {
    assert.equal(moveTaskPaneTab('diagnostics', 'view_palette'), true);
    const order = [
      'resources', 'file_explorer', 'diagnostics', 'view_palette', 'appearance', 'custom_properties',
      'properties', 'parameters', 'fileinfo', 'recent', 'options', 'action_recorder',
    ];
    assert.deepEqual(JSON.parse(storage.entries.get(TASK_PANE_TABS_STORAGE_KEY)), {
      version: 3, hidden: [], order, defaultId: null,
    });
    assert.equal(storage.writes, 1);

    assert.equal(setTaskPaneTabVisible('diagnostics', false), true);
    assert.deepEqual(JSON.parse(storage.entries.get(TASK_PANE_TABS_STORAGE_KEY)), {
      version: 3, hidden: ['diagnostics'], order, defaultId: null,
    });
    assert.equal(storage.writes, 2);

    assert.equal(moveTaskPaneTab('diagnostics', null), true, 'a hidden tab can move');
    const movedOrder = [...ENTRY_IDS];
    assert.deepEqual(JSON.parse(storage.entries.get(TASK_PANE_TABS_STORAGE_KEY)), {
      version: 3, hidden: ['diagnostics'], order: movedOrder, defaultId: null,
    });
    assert.equal(storage.writes, 3);
    assert.equal(moveTaskPaneTab('diagnostics', null), false, 'the end move is now a no-op');
    assert.equal(storage.writes, 3, 'a no-op move writes nothing');
    assert.equal(taskPaneTabVisible('diagnostics'), false, 'moving never reveals a hidden tab');

    assert.equal(setTaskPaneTabVisible('diagnostics', true), true);
    const persisted = storage.entries.get(TASK_PANE_TABS_STORAGE_KEY);
    assert.deepEqual(JSON.parse(persisted), {
      version: 3, hidden: [], order: movedOrder, defaultId: null,
    });

    resetTaskPaneTabsState();
    assert.equal(storage.entries.has(TASK_PANE_TABS_STORAGE_KEY), false);
    assert.deepEqual([...taskPaneTabOrderSnapshot()], ENTRY_IDS);
    storage.entries.set(TASK_PANE_TABS_STORAGE_KEY, persisted);
    hydrateTaskPaneTabs();
    assert.deepEqual([...taskPaneTabOrderSnapshot()], movedOrder);
    assert.deepEqual([...taskPaneTabsSnapshot().hiddenIds], []);
  });
});

test('version 1 hidden-only payloads keep the default order; invalid version 2 orders fall back without losing hidden ids', () => {
  const legacy = memoryStorage({
    [TASK_PANE_TABS_STORAGE_KEY]: JSON.stringify({ version: 1, hidden: ['parameters'] }),
  });
  withLocalStorage(legacy, () => {
    hydrateTaskPaneTabs();
    assert.deepEqual([...taskPaneTabsSnapshot().hiddenIds], ['parameters']);
    assert.deepEqual([...taskPaneTabOrderSnapshot()], ENTRY_IDS);
  });

  for (const order of [
    null,
    'view_palette',
    [],
    CUSTOM_ORDER.slice(0, 9),
    [...CUSTOM_ORDER.slice(0, 9), 'not_an_entry'],
    [...CUSTOM_ORDER.slice(0, 9), CUSTOM_ORDER[0]],
    [...CUSTOM_ORDER, 'view_palette'],
  ]) {
    const bad = memoryStorage({
      [TASK_PANE_TABS_STORAGE_KEY]: JSON.stringify({ version: 2, hidden: ['view_palette'], order }),
    });
    withLocalStorage(bad, () => {
      assert.doesNotThrow(() => hydrateTaskPaneTabs(), JSON.stringify(order));
      assert.deepEqual([...taskPaneTabsSnapshot().hiddenIds], ['view_palette'], `hidden kept for ${JSON.stringify(order)}`);
      assert.deepEqual([...taskPaneTabOrderSnapshot()], ENTRY_IDS, `order falls back for ${JSON.stringify(order)}`);
    });
  }

  const missingOrder = memoryStorage({
    [TASK_PANE_TABS_STORAGE_KEY]: JSON.stringify({ version: 2, hidden: ['diagnostics'] }),
  });
  withLocalStorage(missingOrder, () => {
    hydrateTaskPaneTabs();
    assert.deepEqual([...taskPaneTabsSnapshot().hiddenIds], ['diagnostics']);
    assert.deepEqual([...taskPaneTabOrderSnapshot()], ENTRY_IDS, 'a missing order gets the default order');
  });

  const valid = memoryStorage({
    [TASK_PANE_TABS_STORAGE_KEY]: JSON.stringify({ version: 2, hidden: ['parameters'], order: CUSTOM_ORDER }),
  });
  withLocalStorage(valid, () => {
    hydrateTaskPaneTabs();
    assert.deepEqual([...taskPaneTabsSnapshot().hiddenIds], ['parameters']);
    assert.deepEqual([...taskPaneTabOrderSnapshot()], CUSTOM_ORDER);
  });
});

test('bad JSON, stale versions, wrong shapes and blocked storage fall back to all visible without throwing', () => {
  const storage = memoryStorage({
    [TASK_PANE_TABS_STORAGE_KEY]: JSON.stringify({ version: 1, hidden: ['diagnostics'] }),
  });
  withLocalStorage(storage, () => {
    hydrateTaskPaneTabs();
    assert.deepEqual([...taskPaneTabsSnapshot().hiddenIds], ['diagnostics']);

    for (const raw of [
      '',
      '{',
      'null',
      '[]',
      'true',
      '"diagnostics"',
      '{}',
      JSON.stringify({ version: 1 }),
      JSON.stringify({ version: 1, hidden: 'diagnostics' }),
      JSON.stringify({ version: 1, hidden: [1, null, false, {}] }),
      JSON.stringify({ version: 2, hidden: 'diagnostics' }),
      JSON.stringify({ version: 2, hidden: [1, null, false, {}] }),
      JSON.stringify({ version: 4, hidden: ['diagnostics'] }),
      JSON.stringify({ hidden: ['diagnostics'] }),
    ]) {
      storage.entries.set(TASK_PANE_TABS_STORAGE_KEY, raw);
      assert.doesNotThrow(() => hydrateTaskPaneTabs(), raw);
      assert.deepEqual([...taskPaneTabsSnapshot().hiddenIds], [], raw);
      for (const entry of MECHANICAL_TASKPANE_ENTRIES) {
        assert.equal(taskPaneTabVisible(entry.id), true, `${raw}: ${entry.id} visible`);
      }
    }
  });

  withLocalStorage(undefined, () => {
    assert.doesNotThrow(() => hydrateTaskPaneTabs());
    assert.deepEqual([...taskPaneTabsSnapshot().hiddenIds], []);
    assert.equal(setTaskPaneTabVisible('diagnostics', false), true, 'in-memory works without storage');
    assert.doesNotThrow(() => resetTaskPaneTabsState());
    assert.equal(taskPaneTabVisible('diagnostics'), true);
  });

  const throwing = {
    getItem() { throw new Error('denied'); },
    setItem() { throw new Error('denied'); },
    removeItem() { throw new Error('denied'); },
  };
  withLocalStorage(throwing, () => {
    assert.doesNotThrow(() => hydrateTaskPaneTabs());
    assert.deepEqual([...taskPaneTabsSnapshot().hiddenIds], []);
    assert.equal(setTaskPaneTabVisible('view_palette', false), true);
    assert.equal(taskPaneTabVisible('view_palette'), false, 'the session state still changes');
    assert.doesNotThrow(() => resetTaskPaneTabsState());
    assert.equal(taskPaneTabVisible('view_palette'), true);
  });

  const restore = replaceLocalStorage({
    get() { throw new Error('SecurityError'); },
  });
  try {
    assert.doesNotThrow(() => hydrateTaskPaneTabs());
    assert.deepEqual([...taskPaneTabsSnapshot().hiddenIds], []);
    assert.equal(setTaskPaneTabVisible('appearance', false), true);
    assert.equal(taskPaneTabVisible('appearance'), false);
    assert.doesNotThrow(() => resetTaskPaneTabsState());
    assert.equal(taskPaneTabVisible('appearance'), true);
  } finally {
    restore();
  }
});

test('a persisted value that hides every entry falls back to all visible', () => {
  const all = MECHANICAL_TASKPANE_ENTRIES.map(entry => entry.id);
  const storage = memoryStorage({
    [TASK_PANE_TABS_STORAGE_KEY]: JSON.stringify({ version: 1, hidden: all }),
  });
  withLocalStorage(storage, () => {
    assert.doesNotThrow(() => hydrateTaskPaneTabs());
    assert.deepEqual([...taskPaneTabsSnapshot().hiddenIds], []);
    assert.equal(all.filter(taskPaneTabVisible).length, all.length, 'every real entry is visible');
  });

  const withUnknown = memoryStorage({
    [TASK_PANE_TABS_STORAGE_KEY]: JSON.stringify({ version: 1, hidden: [...all, 'not_an_entry'] }),
  });
  withLocalStorage(withUnknown, () => {
    hydrateTaskPaneTabs();
    assert.deepEqual([...taskPaneTabsSnapshot().hiddenIds], []);
    assert.equal(all.filter(taskPaneTabVisible).length, all.length);
  });

  const withOrder = memoryStorage({
    [TASK_PANE_TABS_STORAGE_KEY]: JSON.stringify({
      version: 2,
      hidden: all,
      order: CUSTOM_ORDER,
    }),
  });
  withLocalStorage(withOrder, () => {
    hydrateTaskPaneTabs();
    assert.deepEqual([...taskPaneTabsSnapshot().hiddenIds], []);
    assert.equal(all.filter(taskPaneTabVisible).length, all.length, 'all-hidden still falls back to all visible');
    assert.deepEqual([...taskPaneTabOrderSnapshot()], CUSTOM_ORDER, 'a valid order survives the all-hidden fallback');
  });
});

test('reset clears the one key, restores all entries and the last-visible refusal writes nothing', () => {
  const storage = memoryStorage();
  withLocalStorage(storage, () => {
    const all = MECHANICAL_TASKPANE_ENTRIES.map(entry => entry.id);
    for (const id of all.slice(0, -1)) {
      assert.equal(setTaskPaneTabVisible(id, false), true, `${id} hides`);
    }
    assert.equal(all.filter(taskPaneTabVisible).length, 1);
    const persisted = storage.entries.get(TASK_PANE_TABS_STORAGE_KEY);
    const writes = storage.writes;
    assert.equal(setTaskPaneTabVisible(all[all.length - 1], false), false, 'the last visible entry stays');
    assert.equal(storage.writes, writes, 'the refusal writes nothing');
    assert.equal(storage.entries.get(TASK_PANE_TABS_STORAGE_KEY), persisted);
    assert.equal(all.filter(taskPaneTabVisible).length, 1);

    resetTaskPaneTabsState();
    assert.equal(storage.entries.has(TASK_PANE_TABS_STORAGE_KEY), false, 'reset removes the preference key');
    assert.deepEqual([...taskPaneTabsSnapshot().hiddenIds], []);
    assert.deepEqual([...taskPaneTabOrderSnapshot()], ENTRY_IDS, 'reset restores the default order');
    assert.equal(all.filter(taskPaneTabVisible).length, all.length);
  });
});

test('only hidden ids are persisted; open content and collapsed stay session-only', () => {
  const storage = memoryStorage();
  withLocalStorage(storage, () => {
    setOpenContent('parameters');
    toggleCollapsed();
    assert.equal(taskPaneUiSnapshot().collapsed, true);
    assert.equal(storage.entries.size, 0, 'session presentation writes no storage');

    setTaskPaneTabVisible('diagnostics', false);
    const persisted = JSON.parse(storage.entries.get(TASK_PANE_TABS_STORAGE_KEY));
    assert.deepEqual(persisted, {
      version: 3, hidden: ['diagnostics'], order: ENTRY_IDS, defaultId: null,
    });
    assert.deepEqual(Object.keys(persisted).sort(), ['defaultId', 'hidden', 'order', 'version']);

    setOpenContent('fileinfo');
    toggleCollapsed();
    assert.equal(taskPaneUiSnapshot().collapsed, false);
    assert.deepEqual(JSON.parse(storage.entries.get(TASK_PANE_TABS_STORAGE_KEY)), {
      version: 3,
      hidden: ['diagnostics'],
      order: ENTRY_IDS,
      defaultId: null,
    });
    assert.equal(storage.writes, 1, 'only the tab visibility change wrote the key');
  });
});

test('the pane renders only visible entries and offers Customize from tabs and the drawer title', async () => {
  const component = await readModule(COMPONENT);
  assert.ok(component.includes("import { ContextMenu } from '../../components/ContextMenu.tsx';"));
  assert.ok(component.includes("import { TaskPaneTabsDialog } from './TaskPaneTabsDialog.tsx';"));
  assert.ok(component.includes("from './taskpane-tabs-store.ts'"));
  assert.ok(component.includes('subscribeTaskPaneTabs'));
  assert.match(
    component,
    /useSyncExternalStore\(\s*subscribeTaskPaneTabs,\s*taskPaneTabsSnapshot,\s*taskPaneTabsSnapshot,?\s*\)/,
    'the rail subscribes to the tab visibility store so edits re-render it',
  );
  assert.match(
    component,
    /const railEntries = taskPaneVisibleEntryIds\(tabs\.orderIds, tabs\.hiddenIds, simplified\)\s*\.map\(id => taskPaneEntry\(id\)\);/,
    'the rail maps only the visible entries in the persisted order, filtered by the simplified subset',
  );
  assert.equal(
    (component.match(/onContextMenu=\{openCustomizeMenu\}/g) ?? []).length,
    2,
    'both tab buttons and the drawer title/head open the shared menu',
  );
  assert.ok(component.includes("key: 'mechanical.taskpane.customize'"));
  assert.ok(component.includes("icon: 'settings'"));
  assert.ok(component.includes('command: null'));
  assert.ok(component.includes('event.preventDefault();'));
  assert.ok(component.includes('setMenuAnchor({ x: event.clientX, y: event.clientY });'));
  assert.ok(component.includes('menu={CUSTOMIZE_MENU}'));
  assert.ok(component.includes('anchor={menuAnchor}'));
  assert.match(component, /setMenuAnchor\(null\);\s*setCustomizeOpen\(true\);/, 'running the row opens the dialog');
  assert.ok(component.includes('setCustomizeOpen(false);'), 'opening the menu closes the dialog');
  assert.ok(component.includes('onDismiss={() => setMenuAnchor(null)}'));
  assert.ok(component.includes('createPortal('));
  assert.ok(component.includes('document.body'));
  assert.ok(component.includes('<TaskPaneTabsDialog onClose={() => setCustomizeOpen(false)} />'));

  // The accepted rail/drawer/collapse/toggle behaviours stay in the same
  // component and are not replaced by the customization overlay.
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
    'fetch(',
  ]) {
    assert.equal(component.includes(banned), false, `the pane must not add ${banned}`);
  }
  assert.doesNotMatch(component, /[\u3400-\u4dbf\u4e00-\u9fff]/, 'the component carries no raw copy');
});

test('the Customize dialog lists all twelve real entries with checked = visible and guards the last one', async () => {
  const dialog = await readModule(DIALOG);
  assert.ok(dialog.includes("import { createPortal } from 'react-dom';"));
  assert.ok(dialog.includes("import { useI18n } from '../../context.ts';"));
  assert.ok(dialog.includes("import { IconButton } from '../../components/primitives.tsx';"));
  assert.ok(
    dialog.includes('const orderedEntries = snapshot.orderIds.map(id => taskPaneEntry(id));'),
    'the dialog lists the real entry table in the persisted order',
  );
  assert.ok(dialog.includes('{orderedEntries.map(entry => {'), 'the dialog renders the ordered rows');
  assert.ok(
    MECHANICAL_TASKPANE_ENTRIES.some(entry => entry.id === 'options' && entry.kind === 'action'),
    'the options action is one of the real entries listed',
  );
  assert.ok(dialog.includes('role="dialog"'));
  assert.ok(dialog.includes('aria-modal="true"'));
  assert.ok(dialog.includes('aria-labelledby="taskpane-customize-title"'));
  assert.ok(dialog.includes("t('mechanical.taskpane.customize_tabs')"));
  assert.ok(dialog.includes("label={t('layers.close')}"), 'the close button uses the shared close label');
  assert.ok(dialog.includes('type="checkbox"'));
  assert.ok(dialog.includes('checked={checked}'));
  assert.ok(dialog.includes('disabled={disabled}'));
  assert.match(dialog, /const checked = !snapshot\.hiddenIds\.has\(entry\.id\);/);
  assert.match(
    dialog,
    /const disabled = checked && visibleCount <= 1;/,
    'the last visible entry checkbox is disabled',
  );
  assert.ok(dialog.includes('setTaskPaneTabVisible(entry.id, event.target.checked)'));
  assert.ok(dialog.includes('t(entry.labelKey)'), 'labels reuse each real entry label key');
  assert.ok(dialog.includes("event.key !== 'Escape'"));
  assert.ok(dialog.includes('event.preventDefault();'));
  assert.ok(dialog.includes('event.stopPropagation();'));
  assert.ok(dialog.includes("window.addEventListener('keydown', onKeyDown, true);"));
  assert.ok(dialog.includes('event.target === event.currentTarget'), 'the backdrop closes on its own press');
  assert.ok(dialog.includes('dialogRef.current?.focus?.({ preventScroll: true });'), 'focus moves into the dialog');
  assert.ok(dialog.includes('previous.focus({ preventScroll: true })'), 'focus returns to the opener');
  assert.ok(dialog.includes('createPortal('));
  assert.ok(dialog.includes('document.body'));
  assert.ok(dialog.includes('subscribeTaskPaneTabs'));
  assert.ok(dialog.includes('useSyncExternalStore'));
  assert.ok(dialog.includes("import './mechanical-taskpane-customize.css';"));
  assert.ok(dialog.includes('setTaskPaneDefault('), 'the default toggle uses the one store transition');
  assert.ok(dialog.includes('const defaultId = snapshot.defaultId;'));
  assert.ok(dialog.includes('aria-pressed={defaultId === entry.id}'));
  assert.ok(dialog.includes("t('mechanical.taskpane.default')"));
  assert.ok(dialog.includes("t('options.pending.unavailable')"));
  assert.ok(dialog.includes("disabled={!isContent}"));
  assert.ok(dialog.includes('setTaskPaneDefault(isDefault ? null : entry.id)'));
  assert.ok(dialog.includes("draggable={false}"));
  assert.ok(dialog.includes('onDragStart={event => {'));
  assert.ok(dialog.includes('event.stopPropagation();'));
  for (const token of [
    'draggable',
    'onDragStart',
    'onDragOver',
    'onDragLeave',
    'onDrop',
    'onDragEnd',
    'event.dataTransfer.effectAllowed = \'move\';',
    'event.dataTransfer.setData(\'text/plain\', entry.id);',
    'event.dataTransfer.dropEffect = \'move\';',
    'event.dataTransfer.getData(\'text/plain\')',
    'moveTaskPaneTab(',
    'is-drop-before',
    'is-drop-after',
    'is-dragging',
    'suppressClickUntil',
    'onClick={event => {',
  ]) {
    assert.ok(dialog.includes(token), `the dialog wires drag reorder: ${token}`);
  }
  for (const banned of [
    "'cad_command'",
    'invoke(',
    '@tauri-apps',
    'localStorage',
    'sessionStorage',
    'indexedDB',
    'queueCadCommand',
    'fetch(',
  ]) {
    assert.equal(dialog.includes(banned), false, `the dialog must not add ${banned}`);
  }
});

test('the dialog stylesheet is mechanical-scoped and leaves the accepted rail/drawer geometry alone', async () => {
  const css = await readModule(CSS);
  const clean = css.replace(/\/\*[\s\S]*?\*\//g, '');
  const parsed = scopedRules(css);
  assert.ok(parsed.length >= 6, `expected the full dialog coverage, got ${parsed.length} rules`);
  for (const { selector } of parsed) {
    for (const part of selector.split(',')) {
      assert.ok(part.trim().startsWith(SCOPE), `unscoped selector: ${part.trim()}`);
      assert.ok(
        part.includes('.sw-taskpane-customize'),
        `not a task pane customize selector: ${part.trim()}`,
      );
    }
  }
  const backdrop = parsed.find(rule => rule.selector === `${SCOPE} .sw-taskpane-customize__backdrop`);
  assert.ok(backdrop, 'the backdrop rule exists');
  assert.ok(backdrop.body.includes('position: fixed;'));
  assert.ok(backdrop.body.includes('inset: 0;'));
  assert.ok(backdrop.body.includes('z-index: 60;'));
  const dialog = parsed.find(rule => rule.selector === `${SCOPE} .sw-taskpane-customize`);
  assert.ok(dialog, 'the dialog card rule exists');
  assert.ok(dialog.body.includes('display: flex;'));
  assert.ok(dialog.body.includes('flex-direction: column;'));
  assert.ok(dialog.body.includes('background: var(--chrome-2);'));
  assert.ok(dialog.body.includes('overflow: hidden;'));
  assert.ok(clean.includes(':focus-visible'), 'focus rings are styled');
  assert.ok(clean.includes('outline: 1px solid var(--focus);'));
  assert.ok(clean.includes('input:disabled'), 'the disabled last-visible checkbox is styled');
  assert.ok(clean.includes('cursor: not-allowed;'));
  assert.ok(clean.includes('cursor: grab;'), 'the draggable rows show a grab cursor');
  assert.ok(clean.includes('cursor: grabbing;'), 'a dragged row shows the grabbing cursor');
  assert.ok(clean.includes('.sw-taskpane-customize__row.is-dragging'), 'the dragged row is styled');
  assert.ok(clean.includes('.sw-taskpane-customize__row.is-drop-before::before'), 'the before-drop indicator exists');
  assert.ok(clean.includes('.sw-taskpane-customize__row.is-drop-after::before'), 'the after-drop indicator exists');
  assert.ok(clean.includes('.sw-taskpane-customize__default'), 'the default toggle is styled');
  assert.ok(clean.includes('.sw-taskpane-customize__default[aria-pressed="true"]'), 'the pressed default is marked');
  assert.ok(clean.includes('.sw-taskpane-customize__default:disabled'), 'the disabled action default is styled');
  assert.equal(clean.includes('.sw-taskpane__drawer'), false, 'the dialog CSS does not touch the drawer geometry');
  assert.equal(clean.includes('.sw-taskpane__button'), false, 'the dialog CSS does not touch the rail buttons');
  assert.equal(clean.includes('.sw-taskpane-dock'), false, 'the dialog CSS does not touch the dock');
  assert.equal(clean.includes('.sw-taskpane__entries'), false, 'the dialog CSS does not touch the entries wrapper');
  assert.equal(clean.includes('@import'), false, 'the stylesheet is self-contained');
  assert.equal(clean.includes('url('), false, 'the stylesheet loads no external asset');

  const rail = await readModule(RAIL_CSS);
  assert.ok(rail.includes('flex: 0 0 26px;'), 'the accepted 26px rail is unchanged');
  assert.ok(rail.includes('width: 26px;'));
  assert.ok(rail.includes('flex: 0 0 350px;'), 'the accepted 350px drawer is unchanged');
  assert.ok(rail.includes('width: 350px;'));
  assert.ok(rail.includes('padding-top: 52px;'), 'the top inset is unchanged');
});
