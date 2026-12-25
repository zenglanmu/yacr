// Mechanical Task Pane Simplified Interface (round 40).
//
// The reference Simplified Interface shows four Task Pane tabs: 3DEXPERIENCE,
// Design Library, View Palette and Appearance(s). This build has no real
// content for 3DEXPERIENCE or Design Library, so it shows them as two disabled
// pending rows before the two real entries it ships (view_palette, appearance).
// They never join the twelve-entry model, its default visibility/order, the
// default tab, click/content, Customize or storage state: the pending rows and
// simplified subset are derived render filters that turn off cleanly. The pure
// helpers are imported and executed; the component, dialog and store contracts
// read the shipped source.
import test, { afterEach, beforeEach } from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { readCatalog, readModule } from './helpers.ts';
import {
  MECHANICAL_TASKPANE_ENTRIES,
  MECHANICAL_TASKPANE_SIMPLIFIED_IDS,
  MECHANICAL_TASKPANE_SIMPLIFIED_PENDING,
  taskPaneContentInMode,
  taskPaneContentVisibleInSimplified,
  taskPaneClick,
  taskPaneDefaultOpenContent,
  taskPaneEntry,
  taskPaneEntryVisibleInSimplified,
  taskPanePendingEntries,
  taskPaneVisibleEntryIds,
} from '../src/domains/mechanical/taskpane.ts';
import {
  moveTaskPaneTab,
  resetTaskPaneTabsState,
  setTaskPaneDefault,
  setTaskPaneTabVisible,
  subscribeTaskPaneTabs,
  taskPaneDefaultContent,
  taskPaneDefaultIdSnapshot,
  taskPaneTabOrderSnapshot,
  taskPaneTabsSnapshot,
} from '../src/domains/mechanical/taskpane-tabs-store.ts';
import {
  resetTaskPaneUiState,
  setOpenContent,
  taskPaneUiSnapshot,
} from '../src/domains/mechanical/taskpane-ui-store.ts';
import {
  resetSimplifiedInterfaceState,
  setSimplifiedInterface,
} from '../src/domains/mechanical/simplified-interface-store.ts';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');

const MODEL = 'domains/mechanical/taskpane.ts';
const COMPONENT = 'domains/mechanical/MechanicalTaskPane.tsx';
const DIALOG = 'domains/mechanical/TaskPaneTabsDialog.tsx';
const TABS_STORE = 'domains/mechanical/taskpane-tabs-store.ts';

const FULL_IDS = [
  'resources', 'file_explorer', 'view_palette', 'appearance', 'custom_properties',
  'properties', 'parameters', 'fileinfo', 'recent', 'options',
  'action_recorder', 'diagnostics',
];
const SIMPLIFIED_IDS = ['view_palette', 'appearance'];
const DISALLOWED_CONTENT_IDS = [
  'resources', 'file_explorer', 'custom_properties', 'properties', 'parameters',
  'fileinfo', 'recent', 'action_recorder', 'diagnostics',
];

beforeEach(() => {
  resetSimplifiedInterfaceState();
  resetTaskPaneUiState();
  resetTaskPaneTabsState();
});

afterEach(() => {
  resetSimplifiedInterfaceState();
  resetTaskPaneUiState();
  resetTaskPaneTabsState();
});

function physicalLines(text) {
  return text.endsWith('\n') ? text.slice(0, -1).split('\n').length : text.split('\n').length;
}

test('the simplified subset names only the two real entries and rejects unknown ids', () => {
  assert.deepEqual([...MECHANICAL_TASKPANE_SIMPLIFIED_IDS], SIMPLIFIED_IDS);
  assert.equal(MECHANICAL_TASKPANE_SIMPLIFIED_IDS.length, 2);
  assert.equal(Object.isFrozen(MECHANICAL_TASKPANE_SIMPLIFIED_IDS), true);
  assert.deepEqual(MECHANICAL_TASKPANE_ENTRIES.map(entry => entry.id), FULL_IDS, 'the twelve-entry table keeps the official reference order');
  assert.equal(MECHANICAL_TASKPANE_ENTRIES.length, 12);
  for (const id of SIMPLIFIED_IDS) {
    const entry = MECHANICAL_TASKPANE_ENTRIES.find(candidate => candidate.id === id);
    assert.ok(entry, `${id} is a real entry`);
    assert.equal(entry.kind, 'content', `${id} is a real content entry`);
    assert.equal(entry.content, id);
    assert.equal(taskPaneEntryVisibleInSimplified(id), true);
    assert.equal(taskPaneContentVisibleInSimplified(entry.content), true);
  }
  for (const id of FULL_IDS.filter(candidate => !SIMPLIFIED_IDS.includes(candidate))) {
    assert.equal(taskPaneEntryVisibleInSimplified(id), false, `${id} is hidden by the simplified subset`);
  }
  for (const id of DISALLOWED_CONTENT_IDS) {
    assert.equal(taskPaneContentVisibleInSimplified(id), false, `${id} content is hidden by the simplified subset`);
  }
  assert.equal(taskPaneEntryVisibleInSimplified('not_an_entry'), false, 'unknown ids are rejected');
  assert.equal(taskPaneEntryVisibleInSimplified('3dexperience'), false, 'the pending 3DEXPERIENCE row is not a real simplified entry');
  assert.equal(taskPaneEntryVisibleInSimplified('design_library'), false, 'the pending Design Library row is not a real simplified entry');
  assert.equal(
    MECHANICAL_TASKPANE_ENTRIES.some(entry => entry.id === '3dexperience' || entry.id === 'design_library'),
    false,
    'the official missing tabs are not added to the real entry table',
  );
  assert.equal(taskPaneContentInMode(null, true), null);
  assert.equal(taskPaneContentInMode(null, false), null);
  assert.equal(taskPaneContentInMode('view_palette', true), 'view_palette');
  assert.equal(taskPaneContentInMode('appearance', true), 'appearance');
  for (const id of DISALLOWED_CONTENT_IDS) {
    assert.equal(taskPaneContentInMode(id, true), null, `${id} is not allowed in simplified mode`);
    assert.equal(taskPaneContentInMode(id, false), id, `${id} is allowed off`);
  }
});

test('the simplified rail intersects hidden and keeps the persisted order, restoring all twelve off', () => {
  const order = Object.freeze([...FULL_IDS]);
  const noHidden = new Set();
  assert.deepEqual(taskPaneVisibleEntryIds(order, noHidden, false), FULL_IDS);
  assert.deepEqual(taskPaneVisibleEntryIds(order, noHidden, true), SIMPLIFIED_IDS);
  assert.deepEqual(taskPaneVisibleEntryIds(order, noHidden, false), FULL_IDS, 'off restores all twelve');
  assert.deepEqual([...order], FULL_IDS, 'the persisted order is never mutated');
  assert.equal(noHidden.size, 0, 'the hidden set is never mutated');

  const custom = Object.freeze([
    'diagnostics', 'options', 'appearance', 'view_palette', 'custom_properties',
    'properties', 'parameters', 'fileinfo', 'file_explorer', 'recent',
    'resources', 'action_recorder',
  ]);
  assert.deepEqual(
    taskPaneVisibleEntryIds(custom, noHidden, true),
    ['appearance', 'view_palette'],
    'simplified entries keep the persisted order',
  );
  assert.deepEqual(taskPaneVisibleEntryIds(custom, noHidden, false), [...custom]);

  const hiddenViewPalette = new Set(['view_palette']);
  assert.deepEqual(taskPaneVisibleEntryIds(order, hiddenViewPalette, true), ['appearance']);
  assert.deepEqual(
    taskPaneVisibleEntryIds(order, hiddenViewPalette, false),
    FULL_IDS.filter(id => id !== 'view_palette'),
    'off restores the remaining eleven after the hidden filter',
  );
  assert.deepEqual([...hiddenViewPalette], ['view_palette'], 'the hidden set is not mutated');

  const hiddenBoth = new Set(['view_palette', 'appearance']);
  assert.deepEqual(
    taskPaneVisibleEntryIds(order, hiddenBoth, true),
    [],
    'hidden state is layered on top of the simplified subset',
  );
  assert.deepEqual(
    taskPaneVisibleEntryIds(order, hiddenBoth, false),
    FULL_IDS.filter(id => id !== 'view_palette' && id !== 'appearance'),
  );
});

test('the simplified pending reference tabs are two rows before the two real entries', () => {
  assert.deepEqual(
    MECHANICAL_TASKPANE_SIMPLIFIED_PENDING.map(entry => [entry.id, entry.labelKey, entry.icon, entry.pendingKey]),
    [
      ['3dexperience', 'mechanical.taskpane.pending.experience', 'view', 'mechanical.taskpane.pending.unavailable'],
      ['design_library', 'mechanical.taskpane.pending.design_library', 'open', 'mechanical.taskpane.pending.unavailable'],
    ],
  );
  assert.equal(MECHANICAL_TASKPANE_SIMPLIFIED_PENDING.length, 2);
  assert.equal(Object.isFrozen(MECHANICAL_TASKPANE_SIMPLIFIED_PENDING), true);
  for (const entry of MECHANICAL_TASKPANE_SIMPLIFIED_PENDING) {
    assert.equal('content' in entry, false, `${entry.id} opens no content`);
    assert.equal('command' in entry, false, `${entry.id} carries no command`);
    assert.equal(zh[entry.pendingKey], '此内容在当前版本不可用');
    assert.equal(en[entry.pendingKey], 'This content is unavailable in this build');
  }
  assert.equal(zh['mechanical.taskpane.pending.experience'], '3DEXPERIENCE');
  assert.equal(en['mechanical.taskpane.pending.experience'], '3DEXPERIENCE');
  assert.equal(zh['mechanical.taskpane.pending.design_library'], '设计库');
  assert.equal(en['mechanical.taskpane.pending.design_library'], 'Design Library');
  assert.deepEqual(taskPanePendingEntries(false), [], 'the normal rail shows no pending rows');
  assert.deepEqual(taskPanePendingEntries(true), MECHANICAL_TASKPANE_SIMPLIFIED_PENDING);
  const order = Object.freeze([...FULL_IDS]);
  const simplifiedRail = [
    ...taskPanePendingEntries(true).map(entry => entry.id),
    ...taskPaneVisibleEntryIds(order, new Set(), true),
  ];
  assert.deepEqual(simplifiedRail, ['3dexperience', 'design_library', 'view_palette', 'appearance']);
  assert.deepEqual(
    [...taskPanePendingEntries(false).map(entry => entry.id), ...taskPaneVisibleEntryIds(order, new Set(), false)],
    FULL_IDS,
    'Simplified off restores exactly the twelve real entries',
  );
  assert.deepEqual(
    [...taskPanePendingEntries(true).map(entry => entry.id), ...taskPaneVisibleEntryIds(order, new Set(), false)],
    ['3dexperience', 'design_library', ...FULL_IDS],
    'the normal rail contains all twelve real entries and never the pending rows',
  );
});

test('the pending reference tabs never enter content, default, order, hidden or Customize state', () => {
  for (const id of ['3dexperience', 'design_library']) {
    assert.throws(() => taskPaneEntry(id), /unknown Task Pane entry/);
    assert.throws(() => taskPaneClick(null, id), /unknown Task Pane entry/);
    assert.equal(setTaskPaneTabVisible(id, false), false);
    assert.equal(moveTaskPaneTab(id, 'view_palette'), false);
    assert.equal(setTaskPaneDefault(id), false);
    assert.equal(taskPaneEntryVisibleInSimplified(id), false);
    assert.equal(taskPaneContentVisibleInSimplified(id), false);
  }
  assert.equal(taskPaneDefaultIdSnapshot(), null);
  assert.deepEqual([...taskPaneTabOrderSnapshot()], FULL_IDS);
  assert.equal(taskPaneTabsSnapshot().hiddenIds.size, 0);
  assert.deepEqual(taskPaneUiSnapshot(), { collapsed: false, openContent: null });
  setSimplifiedInterface(true);
  assert.deepEqual([...taskPaneTabOrderSnapshot()], FULL_IDS, 'the stored order stays the twelve real entries');
  assert.equal(taskPaneTabsSnapshot().hiddenIds.size, 0, 'pending rows never enter the hidden set');
  assert.equal(taskPaneDefaultIdSnapshot(), null, 'pending rows never become the default tab');
  assert.deepEqual(taskPaneUiSnapshot(), { collapsed: false, openContent: null }, 'pending rows open no content');
});

test('the pane renders the two pending reference tabs as real disabled buttons first', async () => {
  const component = await readModule(COMPONENT);
  assert.ok(component.includes('taskPanePendingEntries,'), 'the pane imports the pending helper');
  assert.ok(component.includes('const pendingEntries = taskPanePendingEntries(simplified);'));
  assert.ok(
    component.includes('const railEntries = taskPaneVisibleEntryIds(tabs.orderIds, tabs.hiddenIds, simplified)'),
    'the real rail keeps its existing derivation',
  );
  const pendingMapAt = component.indexOf('{pendingEntries.map(');
  const railMapAt = component.indexOf('{railEntries.map(');
  assert.ok(pendingMapAt > 0 && railMapAt > pendingMapAt, 'pending buttons render before the real entries');
  const pendingBlock = component.slice(pendingMapAt, railMapAt);
  for (const kept of [
    'type="button"',
    'className="sw-taskpane__button sw-taskpane__button--unavailable"',
    'disabled',
    'aria-disabled="true"',
    'title={t(pending.pendingKey)}',
    'aria-label={t(pending.pendingKey)}',
    '<Icon name={pending.icon} size={18} />',
  ]) {
    assert.ok(pendingBlock.includes(kept), `the pending button keeps ${kept}`);
  }
  for (const banned of [
    'onClick',
    'onContextMenu',
    'draggable',
    'onDragStart',
    'onDrop',
    'onDragEnd',
    'aria-pressed',
    'is-active',
  ]) {
    assert.equal(pendingBlock.includes(banned), false, `the pending button does not wire ${banned}`);
  }
  assert.equal(component.includes('setOpenContent(pending'), false, 'pending rows open no drawer');
});

test('the dialog and tab store never import or list the pending reference tabs', async () => {
  const dialog = await readModule(DIALOG);
  const tabsStore = await readModule(TABS_STORE);
  for (const source of [dialog, tabsStore]) {
    assert.equal(source.includes('MECHANICAL_TASKPANE_SIMPLIFIED_PENDING'), false);
    assert.equal(source.includes('taskPanePendingEntries'), false);
    assert.equal(source.includes('3dexperience'), false);
    assert.equal(source.includes('design_library'), false);
  }
});

test('the stylesheet marks the pending buttons disabled without changing the rail geometry', async () => {
  const css = await readModule('domains/mechanical/mechanical-taskpane.css');
  const disabled = ':root[data-domain="mechanical"] .sw-taskpane__button:disabled';
  assert.ok(css.includes(disabled), 'the disabled rail button rule exists');
  const rule = css.slice(css.indexOf(disabled), css.indexOf('}', css.indexOf(disabled)));
  assert.ok(rule.includes('cursor: default;'));
  assert.ok(rule.includes('opacity: 0.45;'));
  assert.ok(rule.includes('background: transparent;'));
});

test('toggling Simplified never rewrites hidden, order, default or open state stores', () => {
  assert.equal(setTaskPaneTabVisible('view_palette', false), true);
  assert.equal(moveTaskPaneTab('diagnostics', 'view_palette'), true);
  assert.equal(setTaskPaneDefault('parameters'), true);
  setOpenContent('parameters');

  const tabsBefore = taskPaneTabsSnapshot();
  const orderBefore = taskPaneTabOrderSnapshot();
  const defaultBefore = taskPaneDefaultIdSnapshot();
  const uiBefore = taskPaneUiSnapshot();
  let tabCalls = 0;
  const unsubscribe = subscribeTaskPaneTabs(() => { tabCalls += 1; });

  setSimplifiedInterface(true);
  assert.equal(taskPaneTabsSnapshot(), tabsBefore, 'the tabs store snapshot is untouched');
  assert.deepEqual([...taskPaneTabOrderSnapshot()], [...orderBefore]);
  assert.equal(taskPaneDefaultIdSnapshot(), defaultBefore);
  assert.equal(taskPaneDefaultContent(), 'parameters', 'the full-store default remains parameters');
  assert.equal(taskPaneUiSnapshot(), uiBefore, 'the simplified store alone does not close the drawer');
  assert.equal(tabCalls, 0, 'toggling Simplified publishes no tab-store change');
  assert.deepEqual(
    taskPaneVisibleEntryIds(orderBefore, tabsBefore.hiddenIds, true),
    ['appearance'],
    'the actual stored order/hidden state resolves to the simplified rail',
  );

  // The component closes a disallowed open drawer through the existing session
  // transition; the pure mode derivation is the condition it uses.
  assert.equal(taskPaneContentInMode(uiBefore.openContent, true), null);
  setOpenContent(taskPaneContentInMode(uiBefore.openContent, true));
  assert.deepEqual(taskPaneUiSnapshot(), { collapsed: false, openContent: null });
  assert.equal(taskPaneTabsSnapshot(), tabsBefore, 'closing the drawer does not alter tab preferences');
  assert.equal(taskPaneDefaultIdSnapshot(), 'parameters');

  setSimplifiedInterface(false);
  assert.equal(taskPaneTabsSnapshot(), tabsBefore, 'off leaves hidden/order/default untouched');
  assert.equal(taskPaneUiSnapshot().openContent, null, 'off does not reopen the drawer simplified closed');
  assert.equal(taskPaneDefaultContent(), 'parameters', 'off restores the full default for the next trigger');
  assert.deepEqual(
    taskPaneVisibleEntryIds(orderBefore, tabsBefore.hiddenIds, false),
    [
      'resources', 'file_explorer', 'diagnostics', 'appearance', 'custom_properties',
      'properties', 'parameters', 'fileinfo', 'recent', 'options', 'action_recorder',
    ],
    'off restores the eleven entries left by the hidden filter',
  );
  unsubscribe();
});

test('a disallowed default does not open in simplified mode, while allowed defaults still do', () => {
  const base = {
    openContent: null,
    collapsed: false,
    firstVisible: true,
    expandedFromCollapsed: false,
  };
  for (const id of DISALLOWED_CONTENT_IDS) {
    setTaskPaneDefault(id);
    assert.equal(taskPaneDefaultContent(), id, `precondition: ${id} is the full-store default`);
    const simplifiedDefault = taskPaneContentInMode(taskPaneDefaultContent(), true);
    assert.equal(simplifiedDefault, null, `${id} is filtered out as a simplified default`);
    assert.equal(
      taskPaneDefaultOpenContent({ ...base, defaultContent: simplifiedDefault }),
      null,
      `${id} default does not open in simplified mode`,
    );
    assert.equal(
      taskPaneDefaultOpenContent({ ...base, defaultContent: taskPaneContentInMode(taskPaneDefaultContent(), false) }),
      id,
      `${id} default still opens off`,
    );
  }
  for (const id of SIMPLIFIED_IDS) {
    setTaskPaneDefault(id);
    assert.equal(taskPaneDefaultContent(), id);
    const simplifiedDefault = taskPaneContentInMode(taskPaneDefaultContent(), true);
    assert.equal(simplifiedDefault, id, `${id} stays the default in simplified mode`);
    assert.equal(
      taskPaneDefaultOpenContent({ ...base, defaultContent: simplifiedDefault }),
      id,
      `${id} default opens in simplified mode`,
    );
    assert.equal(
      taskPaneDefaultOpenContent({ ...base, expandedFromCollapsed: true, defaultContent: simplifiedDefault }),
      id,
      `${id} default opens on expand in simplified mode`,
    );
  }
});

test('the pane subscribes to Simplified and wires the rail, close and default paths', async () => {
  const component = await readModule(COMPONENT);
  assert.match(
    component,
    /import \{[\s\S]*?\bsimplifiedInterfaceEnabled\b[\s\S]*?\bsubscribeSimplifiedInterface\b[\s\S]*?\} from '\.\/simplified-interface-store\.ts';/,
  );
  assert.ok(component.includes('const simplified = useSyncExternalStore('), 'the pane subscribes to the mode');
  assert.ok(component.includes('subscribeSimplifiedInterface,'));
  assert.ok(component.includes('simplifiedInterfaceEnabled,'));
  assert.equal(component.includes('simplifiedInterfaceSnapshot,'), false, 'the snapshot object is not used as a boolean');
  const hookAt = component.indexOf('const simplified = useSyncExternalStore(');
  const gateAt = component.search(/if \(\s*renderedDomain/);
  assert.ok(hookAt > 0 && gateAt > hookAt, 'the mode hook runs before the pane gate');
  assert.ok(
    component.includes('const railEntries = taskPaneVisibleEntryIds(tabs.orderIds, tabs.hiddenIds, simplified)'),
    'the rail layers the simplified subset on the persisted order and hidden set',
  );
  assert.ok(
    component.includes('&& (!simplified || taskPaneEntryVisibleInSimplified(entry.id))'),
    'an open entry outside the subset never renders its drawer',
  );
  assert.ok(
    component.includes('defaultContent: taskPaneContentInMode(taskPaneDefaultContent(), simplified),'),
    'the default opener sees the mode-filtered default',
  );
  assert.ok(component.includes('const allowed = taskPaneContentInMode(openContent, simplified);'));
  assert.ok(component.includes('if (allowed !== openContent) setOpenContent(allowed);'));
  assert.ok(component.includes('}, [simplified, openContent]);'), 'the close effect follows the mode and open content');
  assert.ok(
    component.includes('}, [visible, collapsed, openContent, tabs, simplified]);'),
    'the one-shot default effect also follows the mode',
  );
  for (const kept of [
    'aria-expanded={!collapsed}',
    'const outcome = taskPaneClick(openContent, entry.id);',
    'setOpenContent(outcome.content);',
    'setCustomizeOpen(true);',
    'moveTaskPaneTab(',
    'const onToggleCollapsed = () => toggleCollapsed();',
    'TASK_PANE_WIDTH_MIN',
    'togglePinned',
    'setTaskPaneFloating(',
    '<TaskPaneTabsDialog onClose={() => setCustomizeOpen(false)} />',
  ]) {
    assert.ok(component.includes(kept), `the Task Pane keeps ${kept}`);
  }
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
  ]) {
    assert.equal(component.includes(banned), false, `the component must not add ${banned}`);
  }
});

test('the Customize dialog keeps all twelve real entries and stays outside the simplified filter', async () => {
  const dialog = await readModule(DIALOG);
  assert.equal(
    dialog.includes('simplified-interface-store'),
    false,
    'Customize does not hide real rows under Simplified Interface',
  );
  assert.ok(dialog.includes('const orderedEntries = snapshot.orderIds.map(id => taskPaneEntry(id));'));
  assert.ok(dialog.includes('orderedEntries.map(entry => {'), 'the dialog lists the full stored order');
  assert.ok(dialog.includes('MECHANICAL_TASKPANE_ENTRIES.filter('), 'the last-visible guard still counts the full table');
  const tabsStore = await readModule(TABS_STORE);
  assert.equal(
    tabsStore.includes('simplified-interface-store'),
    false,
    'the tab preference store is not coupled to Simplified Interface',
  );
});

test('the changed modules reuse existing labels, add no raw copy and stay under the line ceiling', async () => {
  assert.deepEqual(Object.keys(zh).sort(), Object.keys(en).sort(), 'both catalogs keep the same key set');
  for (const labelKey of ['drawing.panel.view_palette', 'mechanical.manager.appearance']) {
    assert.equal(typeof zh[labelKey], 'string', `zh-CN keeps ${labelKey}`);
    assert.equal(typeof en[labelKey], 'string', `en keeps ${labelKey}`);
  }
  for (const path of [MODEL, COMPONENT, TABS_STORE]) {
    const text = await readModule(path);
    assert.equal(/[\u3400-\u9fff\uf900-\ufaff]/.test(text), false, `${path}: no hardcoded CJK`);
    assert.ok(physicalLines(text) <= 1000, `${path} is ${physicalLines(text)} lines`);
  }
  const suite = await readFile(new URL(import.meta.url), 'utf8');
  assert.ok(physicalLines(suite) <= 1000, `this suite has ${physicalLines(suite)} lines`);
});
