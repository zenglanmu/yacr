// Mechanical Manager Pane tab drag reorder and persisted order (round 35).
//
// The four real primary manager tabs store a hidden set and a full primary
// order in the one versioned `yacr.mechanical.managerPaneTabs` preference; the
// strip renders the visible primaries in that order and drops drive the shared
// `moveManagerTab` transition. The store is executed with an injected storage;
// the TSX wiring is a source-level contract because the Node runner has no JSX
// loader. No DOM, command, IPC or real browser storage is touched.
import test, { afterEach, beforeEach } from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { readCatalog, readModule } from './helpers.ts';
import {
  MECHANICAL_MANAGER_TABS,
  orderedManagerTabs,
  visibleManagerTabsInOrder,
} from '../src/domains/mechanical/manager-tabs.ts';
import {
  MANAGER_PANE_TABS_STORAGE_KEY,
  MANAGER_PANE_TABS_STORAGE_VERSION,
  managerTabOrderSnapshot,
  managerTabsSnapshot,
  moveManagerTab,
  reloadManagerTabsForTests,
  resetManagerTabs,
  setManagerTabVisible,
  setManagerTabsStorageForTests,
  subscribeManagerTabs,
} from '../src/domains/mechanical/manager-tabs-store.ts';
import {
  mechanicalManagerSnapshot,
  setMechanicalManager,
} from '../src/domains/mechanical/manager-store.ts';
import { BASE_CSS, CSS, DATA, DIALOG, IDS, SCOPE, STORE, TRAY, memoryStorage, physicalLines, stripComments, visibleIds } from "./version-persists.ts";

test('the tray renders visible primaries in the store order and wires HTML5 drag reorder', async () => {
  const component = await readModule(TRAY);
  const code = stripComments(component);
  assert.match(component, /import\s*\{[\s\S]*?\bmoveManagerTab\b[\s\S]*?\}\s*from '\.\.\/mechanical\/manager-tabs-store\.ts';/);
  assert.match(component, /import\s*\{[\s\S]*?\bisPrimaryManagerTab\b[\s\S]*?\}\s*from '\.\.\/mechanical\/manager-tabs\.ts';/);
  assert.ok(component.includes("import '../mechanical/mechanical-manager-drag.css';"));
  assert.match(
    code,
    /const managerTabOrder = useSyncExternalStore\(\s*subscribeManagerTabs,\s*\(\) => managerTabsSnapshot\(\)\.order,\s*\(\) => managerTabsSnapshot\(\)\.order,\s*\);/,
    'the tray subscribes to the persisted order snapshot',
  );
  assert.match(code, /const primaryManagers = visibleManagerTabs\(hiddenManagerTabs\)\.map\(tab => \(\{/);
  assert.match(code, /primaryManagers\.sort\(\(first, second\) => \(/);
  assert.match(code, /managerOrderIndex\.get\(first\.id\)/);
  assert.match(code, /const managerEntries = \[\.\.\.primaryManagers, \.\.\.secondaryManagers\];/);
  const sortAt = code.indexOf('primaryManagers.sort(');
  const entriesAt = code.indexOf('const managerEntries =');
  assert.ok(sortAt > 0 && sortAt < entriesAt, 'the strip order is applied before the active fallback entry list');

  const buttonAt = code.indexOf('primaryManagers.map(entry => (');
  const primaryBlock = code.slice(
    buttonAt,
    code.indexOf('{activeSecondary ? (', buttonAt),
  );
  for (const token of [
    'draggable',
    'data-manager-id={entry.id}',
    'onDragStart={event => {',
    'onDragOver={event => {',
    'onDragLeave={event => {',
    'onDrop={event => {',
    'onDragEnd={() => {',
    "event.dataTransfer.effectAllowed = 'move';",
    "event.dataTransfer.setData('text/plain', entry.id);",
    "event.dataTransfer.dropEffect = 'move';",
    "event.dataTransfer.getData('text/plain')",
    "const sourceId = transferred !== '' ? transferred : managerDraggingId;",
    'sourceId !== null',
    'sourceId !== entry.id',
    'isPrimaryManagerTab(sourceId)',
    'if (managerDraggingId === null || managerDraggingId === entry.id) return;',
    'moveManagerTab(',
    'managerDropBeforeId(entry.id, isBeforeManagerMidpoint(event))',
    'is-drop-before',
    'is-drop-after',
    'is-dragging',
    'managerSuppressClickUntil',
    'isBeforeManagerMidpoint',
  ]) {
    assert.ok(primaryBlock.includes(token), `the primary tab button wires drag reorder: ${token}`);
  }
  assert.ok(
    code.includes('managerTabOrder[index + 1] ?? null'),
    'a lower-half drop resolves to the next stored primary or the end',
  );
  assert.equal((code.match(/\bdraggable\b/g) ?? []).length, 1, 'only the primary manager tabs are drag sources');
  assert.equal((code.match(/onContextMenu=/g) ?? []).length, 1, 'right-click still opens only the tab Customize menu');
  assert.match(
    code,
    /const isBeforeManagerMidpoint = \(event: React\.DragEvent<HTMLButtonElement>\): boolean => \{\s*const rect = event\.currentTarget\.getBoundingClientRect\(\);\s*return event\.clientY < rect\.top \+ rect\.height \/ 2;\s*\};/,
    'the drop half follows the target button midpoint',
  );
  assert.equal(
    code.split('clearManagerDrag();').length - 1,
    2,
    'drop and drag end both clear the drag state',
  );
  assert.match(code, /setManagerDraggingId\(null\);\s*setManagerDropTarget\(null\);/);
  assert.match(code, /managerSuppressClickUntil\.current = Number\.POSITIVE_INFINITY;/);
  assert.match(code, /managerSuppressClickUntil\.current = Date\.now\(\) \+ 150;/);
  assert.match(
    code,
    /onClick=\{\(\) => \{\s*if \(Date\.now\(\) < managerSuppressClickUntil\.current\) return;\s*setMechanicalManager\(entry\.id\);\s*\}\}/,
    'a click that trails a drag never activates the tab',
  );
  const dragBlock = primaryBlock.slice(primaryBlock.indexOf('onDragStart={event => {'));
  assert.equal(
    dragBlock.includes('setMechanicalManager'),
    false,
    'drag events themselves never switch the active manager',
  );

  for (const kept of [
    'aria-selected={entry.id === activeId}',
    'className="sw-tray__tab sw-tray__tab--secondary is-active"',
    'role="menuitemradio"',
    '<section className="sw-tray__instructor"',
    'className="sw-tray__splitter"',
    'activeSecondary ? (',
    'const activeId = managerEntries.some(entry => entry.id === manager) || layout.tray.some(panel => panel.id === manager) ? manager : primaryManagers[0]?.id;',
    'ManagerPaneTabsDialog',
  ]) {
    assert.ok(component.includes(kept), `the tray keeps ${kept}`);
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
    'MANAGER_PANE_TABS_STORAGE_KEY',
    'yacr.mechanical.managerPaneTabs',
  ]) {
    assert.equal(code.includes(banned), false, `the tray adds no ${banned}`);
  }
  assert.doesNotMatch(component, /[\u3400-\u4dbf\u4e00-\u9fff]/, 'the tray carries no raw copy');
});

test('the manager tab dialog lists rows in the persisted order and wires drag reorder through moveManagerTab', async () => {
  const dialog = await readModule(DIALOG);
  const code = stripComments(dialog);
  assert.match(
    code,
    /import\s*\{[\s\S]*?\bmoveManagerTab\b[\s\S]*?\}\s*from '\.\/manager-tabs-store\.ts';/,
    'the dialog drives reorder through the shared store transition',
  );
  assert.match(
    code,
    /import\s*\{[\s\S]*?\bisPrimaryManagerTab\b[\s\S]*?\}\s*from '\.\/manager-tabs\.ts';/,
    'the dialog validates dragged ids against the real primary managers',
  );
  assert.ok(dialog.includes("import './mechanical-manager-pane-tabs.css';"));
  assert.match(
    code,
    /const orderedTabs = snapshot\.order\.flatMap\(id => \{\s*const tab = MECHANICAL_MANAGER_TABS\.find\(candidate => candidate\.id === id\);\s*return tab === undefined \? \[\] : \[tab\];\s*\}\);/,
    'the dialog derives its rows from the persisted order',
  );
  assert.ok(dialog.includes('{orderedTabs.map(tab => {'), 'the ordered rows are rendered');
  for (const kept of [
    'const visible = !snapshot.hidden.has(tab.id);',
    'const lastVisible = visible && visibleCount <= 1;',
    'checked={visible}',
    'disabled={lastVisible}',
    'onChange={() => { toggleManagerTab(tab.id); }}',
    'htmlFor={checkboxId}',
    'const checkboxId = `sw-manager-tab-${tab.id}`;',
  ]) {
    assert.ok(dialog.includes(kept), `the dialog keeps ${kept}`);
  }
  assert.match(code, /const rowClass = \[/, 'each row gets drag state classes');
  assert.ok(code.includes("'sw-manager-tabs__row'"));
  assert.match(code, /draggingId === tab\.id \? 'is-dragging' : ''/);
  assert.match(code, /dropTarget\?\.id === tab\.id/);
  const rowAt = code.indexOf('{orderedTabs.map(tab => {');
  const rowBlock = code.slice(rowAt, code.indexOf('</li>', rowAt));
  for (const token of [
    'className={rowClass}',
    'data-manager-id={tab.id}',
    'draggable',
    'onClick={event => {',
    'onDragStart={event => {',
    'onDragOver={event => {',
    'onDragLeave={event => {',
    'onDrop={event => {',
    'onDragEnd={() => {',
    "event.dataTransfer.effectAllowed = 'move';",
    "event.dataTransfer.setData('text/plain', tab.id);",
    "event.dataTransfer.dropEffect = 'move';",
    "event.dataTransfer.getData('text/plain')",
    "const sourceId = transferred !== '' ? transferred : draggingId;",
    'sourceId !== null',
    'sourceId !== tab.id',
    'isPrimaryManagerTab(sourceId)',
    'if (draggingId === null || draggingId === tab.id) return;',
    'moveManagerTab(',
    'dropBeforeId(tab.id, isBeforeMidpoint(event))',
    'is-drop-before',
    'is-drop-after',
    'is-dragging',
    'suppressClickUntil',
    'isBeforeMidpoint',
  ]) {
    assert.ok(rowBlock.includes(token), `the manager dialog row wires drag reorder: ${token}`);
  }
  assert.ok(
    code.includes('snapshot.order[index + 1] ?? null'),
    'a lower-half drop resolves to the next stored primary or the end',
  );
  assert.equal(
    (code.match(/\bdraggable\b/g) ?? []).length,
    1,
    'only the manager rows are drag sources',
  );
  assert.match(
    code,
    /const isBeforeMidpoint = \(event: DragEvent<HTMLLIElement>\): boolean => \{\s*const rect = event\.currentTarget\.getBoundingClientRect\(\);\s*return event\.clientY < rect\.top \+ rect\.height \/ 2;\s*\};/,
    'the drop half follows the row midpoint',
  );
  assert.equal(
    code.split('clearDrag();').length - 1,
    2,
    'drop and drag end both clear the drag state',
  );
  assert.match(code, /setDraggingId\(null\);\s*setDropTarget\(null\);/);
  assert.match(code, /setDraggingId\(tab\.id\);/);
  assert.match(code, /suppressClickUntil\.current = Number\.POSITIVE_INFINITY;/);
  assert.match(code, /suppressClickUntil\.current = Date\.now\(\) \+ 150;/);
  assert.match(
    code,
    /onClick=\{event => \{\s*if \(Date\.now\(\) < suppressClickUntil\.current\) \{\s*event\.preventDefault\(\);\s*event\.stopPropagation\(\);\s*\}\s*\}\}/,
    'a click that trails a drag never toggles a row checkbox',
  );
  const dragBlock = rowBlock.slice(rowBlock.indexOf('onDragStart={event => {'));
  assert.equal(
    dragBlock.includes('setMechanicalManager'),
    false,
    'dialog drag events never switch the active manager',
  );
});

test('dialog drop positions use the shared order and keep hidden slots and active intact', () => {
  const storage = memoryStorage();
  setManagerTabsStorageForTests(storage);
  setMechanicalManager('mechanical.display');
  assert.equal(setManagerTabVisible('mechanical.properties', false), true);
  assert.deepEqual([...managerTabOrderSnapshot()], IDS, 'hiding keeps the full stored order');

  assert.equal(moveManagerTab('mechanical.display', 'mechanical.tree'), true);
  assert.deepEqual([...managerTabOrderSnapshot()], [
    'mechanical.display',
    'mechanical.tree',
    'mechanical.properties',
    'mechanical.configurations',
  ], 'an upper-half drop moves the source before the target');
  assert.equal(mechanicalManagerSnapshot().active, 'mechanical.display', 'dragging never switches the active manager');
  assert.deepEqual([...managerTabsSnapshot().hidden], ['mechanical.properties'], 'the hidden primary keeps its slot');
  assert.deepEqual(visibleIds(), [
    'mechanical.display',
    'mechanical.tree',
    'mechanical.configurations',
  ], 'the visible order follows the full stored order');

  assert.equal(moveManagerTab('mechanical.tree', 'mechanical.configurations'), true);
  assert.deepEqual([...managerTabOrderSnapshot()], [
    'mechanical.display',
    'mechanical.properties',
    'mechanical.tree',
    'mechanical.configurations',
  ], 'a lower-half drop moves before the next row in the full order');

  assert.equal(moveManagerTab('mechanical.tree', null), true);
  assert.deepEqual([...managerTabOrderSnapshot()], [
    'mechanical.display',
    'mechanical.properties',
    'mechanical.configurations',
    'mechanical.tree',
  ], 'a lower-half drop on the last row moves to the end');
  assert.equal(mechanicalManagerSnapshot().active, 'mechanical.display', 'every drop leaves the active manager alone');

  const writesBeforeRefusals = storage.writes.length;
  assert.equal(moveManagerTab('mechanical.mates', 'mechanical.display'), false, 'an unknown source is refused');
  assert.equal(moveManagerTab('mechanical.tree', 'mechanical.mates'), false, 'an unknown target is refused');
  assert.equal(moveManagerTab('mechanical.tree', 'mechanical.tree'), false, 'a self drop is refused');
  assert.equal(moveManagerTab('mechanical.tree', null), false, 'an unchanged drop is refused');
  assert.equal(storage.writes.length, writesBeforeRefusals, 'refused dialog drops write nothing');

  const payload = JSON.parse(storage.entries.get(MANAGER_PANE_TABS_STORAGE_KEY));
  assert.equal(payload.version, MANAGER_PANE_TABS_STORAGE_VERSION);
  assert.deepEqual(payload.hidden, ['mechanical.properties']);
  assert.deepEqual(payload.order, [
    'mechanical.display',
    'mechanical.properties',
    'mechanical.configurations',
    'mechanical.tree',
  ], 'the v2 payload stores the reordered full primary order');
  assert.equal('active' in payload, false, 'the active manager is never persisted');
});

test('the drag stylesheet is mechanical-scoped and adds only drag decoration', async () => {
  const css = await readModule(CSS);
  const clean = css.replace(/\/\*[\s\S]*?\*\//g, '');
  const selectors = [];
  for (const chunk of clean.split('}')) {
    const open = chunk.indexOf('{');
    if (open === -1) continue;
    const selector = chunk.slice(0, open).trim();
    if (selector !== '') selectors.push(selector);
  }
  assert.ok(selectors.length >= 6, `expected the full drag coverage, got ${selectors.length}`);
  for (const selector of selectors) {
    for (const part of selector.split(',')) {
      assert.ok(part.trim().startsWith(SCOPE), `unscoped selector: ${part.trim()}`);
      assert.ok(
        part.includes('.sw-tray__tabs') && part.includes('.sw-tray__tab'),
        `not a Manager Pane tab selector: ${part.trim()}`,
      );
    }
  }
  for (const token of [
    'cursor: grab;',
    'cursor: grabbing;',
    'opacity: .55;',
    '.sw-tray__tab.is-dragging',
    '.sw-tray__tab.is-drop-before::before',
    '.sw-tray__tab.is-drop-after::before',
    'background: var(--focus);',
    'pointer-events: none;',
    'position: relative;',
  ]) {
    assert.ok(clean.includes(token), `the drag stylesheet provides ${token}`);
  }
  for (const banned of [
    '@import',
    'url(',
    'data:',
    '@media',
    '@keyframes',
    'position: fixed',
    'SolidWorks',
    'SOLIDWORKS',
  ]) {
    assert.equal(clean.includes(banned), false, `the drag stylesheet must not add ${banned}`);
  }
  const base = await readModule(BASE_CSS);
  assert.ok(base.includes('width: 28px;'), 'the accepted 28px manager tab geometry is unchanged');
  assert.ok(base.includes('gap: 0;'), 'the accepted tab strip gap is unchanged');
});

test('the manager keys keep the order feature labels plus the round 97 Cameras, round 102 Lights and round 115 Decals tabs', async () => {
  const [zh, en] = await Promise.all([readCatalog('zh-CN'), readCatalog('en')]);
  assert.deepEqual(Object.keys(zh).sort(), Object.keys(en).sort());
  const managerKeys = [
    'mechanical.manager.appearance',
    'mechanical.manager.cameras',
    'mechanical.manager.configuration',
    'mechanical.manager.customize',
    'mechanical.manager.customize_tabs',
    'mechanical.manager.decals',
    'mechanical.manager.decals.empty',
    'mechanical.manager.display',
    'mechanical.manager.feature',
    'mechanical.manager.instructor',
    'mechanical.manager.lights',
    'mechanical.manager.more',
    'mechanical.manager.property',
  ];
  for (const catalog of [zh, en]) {
    assert.deepEqual(
      Object.keys(catalog).filter(key => key.startsWith('mechanical.manager.')).sort(),
      managerKeys,
      'tab drag reuses existing labels; the only later manager keys are the Cameras, Lights and Decals tabs',
    );
  }
});

test('the drag feature owns only the one storage key and the data helpers stay pure', async () => {
  const store = stripComments(await readModule(STORE));
  assert.equal(MANAGER_PANE_TABS_STORAGE_KEY, 'yacr.mechanical.managerPaneTabs');
  assert.equal(MANAGER_PANE_TABS_STORAGE_VERSION, 2);
  const keyLiterals = [...store.matchAll(/'(yacr\.[^']+)'/g)].map(match => match[1]);
  assert.deepEqual(keyLiterals, [MANAGER_PANE_TABS_STORAGE_KEY], 'the store names one yacr.* key');
  assert.equal(
    (store.match(/\.localStorage/g) ?? []).length,
    1,
    'the only host surface is one localStorage lookup',
  );
  for (const banned of [
    'invoke(',
    '@tauri-apps',
    'sessionStorage',
    'indexedDB',
    'fetch(',
    "'cad_command'",
    '"cad_command"',
    "from 'react'",
    'document.',
    'window.',
    'storage.clear(',
    'storage.key(',
  ]) {
    assert.equal(store.includes(banned), false, `the store must not add ${banned}`);
  }

  const data = stripComments(await readModule(DATA));
  for (const banned of [
    'invoke(',
    '@tauri-apps',
    'localStorage',
    'sessionStorage',
    'indexedDB',
    'cad_command',
    "from 'react'",
    'fetch(',
  ]) {
    assert.equal(data.includes(banned), false, `the data helpers must not use ${banned}`);
  }
  assert.deepEqual(orderedManagerTabs(null).map(tab => tab.id), IDS);
  assert.deepEqual(
    orderedManagerTabs(['mechanical.display', 'mechanical.mates', 'mechanical.display'])
      .map(tab => tab.id),
    ['mechanical.display', ...IDS.filter(id => id !== 'mechanical.display')],
    'the pure helper filters unknown/duplicate ids and completes missing primaries',
  );
  assert.deepEqual(
    visibleManagerTabsInOrder(
      new Set(['mechanical.properties']),
      ['mechanical.display', 'mechanical.tree', 'mechanical.properties', 'mechanical.configurations'],
    ).map(tab => tab.id),
    ['mechanical.display', 'mechanical.tree', 'mechanical.configurations'],
  );
  assert.deepEqual(
    MECHANICAL_MANAGER_TABS.map(tab => tab.id),
    IDS,
    'the four real primary managers keep their data contract',
  );
});

test('the touched manager drag files stay within the code-file ceiling', async () => {
  const files = [
    ['manager-tabs.ts', await readModule(DATA)],
    ['manager-tabs-store.ts', await readModule(STORE)],
    ['DomainTray.tsx', await readModule(TRAY)],
    ['ManagerPaneTabsDialog.tsx', await readModule(DIALOG)],
    ['mechanical-manager-drag.css', await readModule(CSS)],
    ['this suite', await readFile(new URL(import.meta.url), 'utf8')],
  ];
  for (const [label, text] of files) {
    const lines = physicalLines(text);
    assert.ok(lines > 0 && lines <= 1000, `${label} has ${lines} lines`);
  }
});
