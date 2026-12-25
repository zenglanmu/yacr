// The mechanical Task Pane: eleven real entries (ten content entries, one
// shell action), content toggling that never switches the left manager or
// tray, the real content bodies behind the drawer (including the reused
// Parameters Manager, File Info, File Explorer, Resources, Action Recorder and Diagnostics
// panels),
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

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');

const MODEL = 'domains/mechanical/taskpane.ts';
const STORE = 'domains/mechanical/taskpane-ui-store.ts';
const COMPONENT = 'domains/mechanical/MechanicalTaskPane.tsx';
const CSS = 'domains/mechanical/mechanical-taskpane.css';
const WORKSPACE = 'components/Workspace.tsx';
const SCOPE = ':root[data-domain="mechanical"]';

const CONTENT_IDS = [
  'view_palette', 'appearance', 'properties', 'parameters',
  'fileinfo', 'file_explorer', 'recent', 'resources', 'action_recorder', 'diagnostics',
];
const ACTION_IDS = ['options'];
beforeEach(() => resetTaskPaneUiState());
afterEach(() => resetTaskPaneUiState());
function physicalLines(text) {
  return text.endsWith('\n') ? text.slice(0, -1).split('\n').length : text.split('\n').length;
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

test('the bar lists the eleven real entries with their kinds and content ids', () => {
  assert.deepEqual(
    MECHANICAL_TASKPANE_ENTRIES.map(entry => [entry.id, entry.kind, entry.content, entry.labelKey]),
    [
      ['view_palette', 'content', 'view_palette', 'drawing.panel.view_palette'],
      ['appearance', 'content', 'appearance', 'mechanical.manager.appearance'],
      ['properties', 'content', 'properties', 'properties.panel'], ['parameters', 'content', 'parameters', 'parameters.open'],
      ['fileinfo', 'content', 'fileinfo', 'fileinfo.title'], ['file_explorer', 'content', 'file_explorer', 'mechanical.taskpane.file_explorer'], ['recent', 'content', 'recent', 'mechanical.taskpane.recent'],
      ['resources', 'content', 'resources', 'mechanical.taskpane.resources'],
      ['options', 'action', undefined, 'file.options'], ['action_recorder', 'content', 'action_recorder', 'recorder.title'],
      ['diagnostics', 'content', 'diagnostics', 'diagnostics.open'],
    ],
  );
  assert.deepEqual(MECHANICAL_TASKPANE_ENTRIES.map(entry => entry.icon), [
    'drawing', 'palette', 'properties', 'properties', 'info', 'open', 'open', 'info', 'settings', 'record', 'diagnostics',
  ]);
  assert.equal(new Set(MECHANICAL_TASKPANE_ENTRIES.map(entry => entry.id)).size, 11, 'ids are unique');
  for (const entry of MECHANICAL_TASKPANE_ENTRIES) {
    assert.equal(typeof zh[entry.labelKey], 'string', `zh-CN is missing ${entry.labelKey}`);
    assert.equal(typeof en[entry.labelKey], 'string', `en is missing ${entry.labelKey}`);
    assert.ok(zh[entry.labelKey].length > 0 && en[entry.labelKey].length > 0, `${entry.labelKey} is empty`);
  }
  assert.deepEqual(
    MECHANICAL_TASKPANE_ENTRIES.filter(entry => entry.kind === 'content').map(entry => entry.content),
    CONTENT_IDS,
  );
  assert.equal(
    MECHANICAL_TASKPANE_ENTRIES.filter(entry => entry.kind === 'content').length,
    10,
    'ten content entries',
  );
  assert.deepEqual(
    MECHANICAL_TASKPANE_ENTRIES.filter(entry => entry.kind === 'action').map(entry => entry.id),
    ACTION_IDS,
    'only options stays an action entry',
  );
  assert.equal(MECHANICAL_TASKPANE_ENTRIES[3].id, 'parameters', 'parameters stays the fourth entry');
  assert.equal(MECHANICAL_TASKPANE_ENTRIES[3].kind, 'content');
  assert.equal(MECHANICAL_TASKPANE_ENTRIES[4].id, 'fileinfo', 'file info stays the fifth entry');
  assert.equal(MECHANICAL_TASKPANE_ENTRIES[4].kind, 'content');
  assert.equal(MECHANICAL_TASKPANE_ENTRIES[5].id, 'file_explorer', 'file explorer stays the sixth entry');
  assert.equal(MECHANICAL_TASKPANE_ENTRIES[5].kind, 'content');
  assert.equal(MECHANICAL_TASKPANE_ENTRIES[6].id, 'recent', 'recent files stay the seventh entry');
  assert.equal(MECHANICAL_TASKPANE_ENTRIES[6].kind, 'content');
  assert.deepEqual(
    MECHANICAL_TASKPANE_ENTRIES.slice(7).map(entry => [entry.id, entry.kind, entry.content]),
    [
      ['resources', 'content', 'resources'],
      ['options', 'action', undefined],
      ['action_recorder', 'content', 'action_recorder'],
      ['diagnostics', 'content', 'diagnostics'],
    ],
    'the tail four entries keep their order and content mapping',
  );
  for (const entry of MECHANICAL_TASKPANE_ENTRIES) {
    assert.equal(taskPaneEntry(entry.id), entry, `${entry.id} resolves to its table row`);
  }
});
test('content entries toggle or switch the local open content and run nothing', () => {
  assert.equal(nextTaskPaneContent(null, 'view_palette'), 'view_palette');
  assert.equal(nextTaskPaneContent('view_palette', 'view_palette'), null, 'the same entry closes');
  assert.equal(nextTaskPaneContent('view_palette', 'appearance'), 'appearance', 'another entry switches');
  assert.equal(nextTaskPaneContent('appearance', 'properties'), 'properties');
  assert.equal(nextTaskPaneContent('properties', 'parameters'), 'parameters');
  assert.equal(nextTaskPaneContent('parameters', 'parameters'), null, 'parameters closes on a second click');
  assert.equal(nextTaskPaneContent('parameters', 'view_palette'), 'view_palette');
  assert.equal(nextTaskPaneContent('parameters', 'fileinfo'), 'fileinfo');
  assert.equal(nextTaskPaneContent('fileinfo', 'fileinfo'), null, 'file info closes on a second click');
  assert.equal(nextTaskPaneContent('fileinfo', 'properties'), 'properties');
  assert.deepEqual(taskPaneClick(null, 'view_palette'), { content: 'view_palette', run: false });
  assert.deepEqual(taskPaneClick('view_palette', 'view_palette'), { content: null, run: false });
  assert.deepEqual(taskPaneClick('view_palette', 'appearance'), { content: 'appearance', run: false });
  assert.deepEqual(taskPaneClick('properties', 'properties'), { content: null, run: false });
  assert.deepEqual(taskPaneClick('view_palette', 'parameters'), { content: 'parameters', run: false });
  assert.deepEqual(taskPaneClick('parameters', 'parameters'), { content: null, run: false });
  assert.deepEqual(taskPaneClick('parameters', 'properties'), { content: 'properties', run: false });
  assert.deepEqual(taskPaneClick(null, 'fileinfo'), { content: 'fileinfo', run: false });
  assert.deepEqual(taskPaneClick('fileinfo', 'fileinfo'), { content: null, run: false });
  assert.deepEqual(taskPaneClick('parameters', 'fileinfo'), { content: 'fileinfo', run: false });
  assert.deepEqual(taskPaneClick(null, 'action_recorder'), { content: 'action_recorder', run: false });
  assert.deepEqual(taskPaneClick('action_recorder', 'action_recorder'), { content: null, run: false });
  assert.deepEqual(taskPaneClick('fileinfo', 'action_recorder'), { content: 'action_recorder', run: false });
  assert.deepEqual(taskPaneClick('action_recorder', 'diagnostics'), { content: 'diagnostics', run: false });
  assert.deepEqual(taskPaneClick('diagnostics', 'diagnostics'), { content: null, run: false });
});

test('content entries leave the manager store, the tray and the shell alone', () => {
  const initial = mechanicalManagerSnapshot().active;
  setMechanicalManager('mechanical.configurations');
  resetDomainStore();
  setTrayHidden(true);
  assert.equal(trayHidden(), true, 'precondition: the tray is hidden');
  for (const id of CONTENT_IDS) {
    const actions = [];
    runTaskPaneEntry(id, { runAction: action => { actions.push(action); } });
    assert.deepEqual(actions, [], `${id} forwards no shell action`);
    assert.equal(
      mechanicalManagerSnapshot().active,
      'mechanical.configurations',
      `${id} leaves the left manager alone`,
    );
    assert.equal(trayHidden(), true, `${id} leaves the tray visibility alone`);
    assert.equal(focusedTrayPanel(), null, `${id} opens no named tray panel`);
    assert.equal(taskPaneClick('view_palette', id).run, false, `${id} runs no action`);
  }
  setMechanicalManager(initial);
  resetDomainStore();
});

test('action entries keep the open content and forward exactly one shared shell action', () => {
  for (const id of ACTION_IDS) {
    assert.deepEqual(
      taskPaneClick('appearance', id),
      { content: 'appearance', run: true },
      `${id} keeps the open content`,
    );
    assert.deepEqual(taskPaneClick(null, id), { content: null, run: true });
  }
});

test('file info opens in the drawer and never forwards the shared file-info shell action', () => {
  const initial = mechanicalManagerSnapshot().active;
  const actions = [];
  runTaskPaneEntry('fileinfo', { runAction: action => { actions.push(action); } });
  assert.deepEqual(actions, [], 'file info opens in the drawer instead of the shared shell action');
  assert.equal(SHELL_ACTIONS.fileinfo, 'fileinfo');
  assert.equal(mechanicalManagerSnapshot().active, initial, 'file info leaves the manager strip alone');
  const entry = taskPaneEntry('fileinfo');
  assert.equal(entry.kind, 'content');
  assert.equal(entry.content, 'fileinfo');
  assert.equal(entry.labelKey, 'fileinfo.title');
  assert.equal(entry.icon, 'info');
  assert.deepEqual(taskPaneClick(null, 'fileinfo'), { content: 'fileinfo', run: false });
  assert.deepEqual(taskPaneClick('fileinfo', 'fileinfo'), { content: null, run: false });
  assert.deepEqual(
    taskPaneClick('fileinfo', 'parameters'),
    { content: 'parameters', run: false },
    'another content entry switches away from file info',
  );
  assert.deepEqual(
    taskPaneClick('fileinfo', 'options'),
    { content: 'fileinfo', run: true },
    'an action entry keeps the file info drawer open',
  );
});

test('parameters is a content entry and never forwards the parameters shell action', () => {
  const entry = taskPaneEntry('parameters');
  assert.equal(entry.kind, 'content');
  assert.equal(entry.content, 'parameters');
  assert.equal(entry.labelKey, 'parameters.open');
  assert.equal(entry.icon, 'properties');
  const actions = [];
  runTaskPaneEntry('parameters', { runAction: action => { actions.push(action); } });
  assert.deepEqual(actions, [], 'parameters opens in the drawer instead of the shared shell action');
  assert.deepEqual(taskPaneClick(null, 'parameters'), { content: 'parameters', run: false });
  assert.deepEqual(taskPaneClick('parameters', 'parameters'), { content: null, run: false });
  assert.deepEqual(
    taskPaneClick('parameters', 'fileinfo'),
    { content: 'fileinfo', run: false },
    'the file info entry is a content entry and switches the drawer',
  );
  assert.deepEqual(
    taskPaneClick('parameters', 'options'),
    { content: 'parameters', run: true },
    'an action entry keeps the parameters drawer open',
  );
});

test('options forwards only the shared options shell action', () => {
  const initial = mechanicalManagerSnapshot().active;
  resetDomainStore();
  setTrayHidden(true);
  assert.equal(trayHidden(), true, 'precondition: the tray is hidden');
  const actions = [];
  runTaskPaneEntry('options', { runAction: action => { actions.push(action); } });
  assert.equal(mechanicalManagerSnapshot().active, initial, 'options leaves the manager strip alone');
  assert.equal(trayHidden(), true, 'options leaves the tray visibility alone');
  assert.equal(focusedTrayPanel(), null, 'options opens no named tray panel');
  assert.deepEqual(actions, [SHELL_ACTIONS.options]);
  assert.equal(SHELL_ACTIONS.options, 'options');
  setMechanicalManager(initial);
  resetDomainStore();
});

test('the action recorder and diagnostics are content entries and forward no shell action', () => {
  const initial = mechanicalManagerSnapshot().active;
  resetDomainStore();
  setTrayHidden(true);
  assert.equal(trayHidden(), true, 'precondition: the tray is hidden');
  const actions = [];
  for (const id of ['action_recorder', 'diagnostics']) {
    const entry = taskPaneEntry(id);
    assert.equal(entry.kind, 'content', `${id} opens in the drawer`);
    assert.equal(entry.content, id, `${id} maps to its own content id`);
    runTaskPaneEntry(id, { runAction: action => { actions.push(action); } });
    assert.equal(mechanicalManagerSnapshot().active, initial, `${id} leaves the manager strip alone`);
    assert.equal(trayHidden(), true, `${id} leaves the tray visibility alone`);
    assert.equal(focusedTrayPanel(), null, `${id} opens no named tray panel`);
    assert.deepEqual(taskPaneClick(null, id), { content: id, run: false }, `${id} toggles the drawer`);
    assert.deepEqual(taskPaneClick(id, id), { content: null, run: false }, `${id} closes on a second click`);
  }
  assert.deepEqual(actions, [], 'neither forwards its old shared shell action');
  assert.equal(SHELL_ACTIONS.actionRecorder, 'actionRecorder', 'the shared action token is unchanged');
  assert.equal(SHELL_ACTIONS.diagnostics, 'diagnostics', 'the shared action token is unchanged');
  setMechanicalManager(initial);
  resetDomainStore();
});

test('the model forwards shared shell actions and never touches the manager or IPC', async () => {
  const model = await readModule(MODEL);
  assert.ok(model.includes("import { SHELL_ACTIONS } from '../../ribbon/actions.ts';"));
  assert.equal(
    model.includes('SHELL_ACTIONS.parameters'),
    false,
    'parameters is a content entry and forwards no shell action',
  );
  assert.match(
    model,
    /case 'properties':\s*case 'parameters':\s*case 'fileinfo':\s*case 'file_explorer':\s*case 'recent':\s*case 'resources':\s*case 'action_recorder':\s*case 'diagnostics':\s*return;/,
    'the content branch includes parameters, file info, recent files, resources, action recorder and diagnostics',
  );
  assert.equal(
    model.includes('SHELL_ACTIONS.fileinfo'),
    false,
    'file info is a content entry and forwards no shell action',
  );
  assert.ok(model.includes('shell.runAction(SHELL_ACTIONS.options);'));
  assert.equal(model.includes('SHELL_ACTIONS.actionRecorder'), false, 'action recorder is a content entry');
  assert.equal(model.includes('SHELL_ACTIONS.diagnostics'), false, 'diagnostics is a content entry');
  for (const dropped of [
    'setMechanicalManager',
    'focusTrayPanel',
    'setTrayHidden',
    'manager-store.ts',
    "../store.ts'",
  ]) {
    assert.equal(model.includes(dropped), false, `content entries no longer use ${dropped}`);
  }
  for (const banned of [
    "'cad_command'",
    '"cad_command"',
    'invoke(',
    '@tauri-apps',
    'localStorage',
    'sessionStorage',
    'indexedDB',
    'runCommand',
    'fetch(',
    'addEventListener',
  ]) {
    assert.equal(model.includes(banned), false, `the model must not add ${banned}`);
  }
  for (const entry of MECHANICAL_TASKPANE_ENTRIES) {
    assert.equal('command' in entry, false, `${entry.id} carries no command`);
    assert.equal('action' in entry, false, `${entry.id} carries no raw action token`);
  }
  assert.doesNotMatch(model, /[\u3400-\u4dbf\u4e00-\u9fff]/, 'the model carries no raw copy');
});

test('the component opens real content bodies in a drawer and reads catalog labels', async () => {
  const component = await readModule(COMPONENT);
  assert.ok(component.includes("import { Icon } from '../../icons.tsx';"));
  assert.ok(component.includes("import './mechanical-taskpane.css';"));
  assert.ok(component.includes("import { ViewPaletteBody } from '../drawing/ViewPalette.tsx';"));
  assert.ok(component.includes("import { MaterialsBody } from '../concept/MaterialsPanel.tsx';"));
  assert.ok(component.includes("import { EntityInfoBody } from '../ui/tray-bodies.tsx';"));
  assert.ok(component.includes("import { ParamsPanel } from '../../components/ParamsPanel.tsx';"));
  assert.ok(component.includes("import { FileInfoPalette } from '../../components/FileInfoPalette.tsx';"));
  assert.ok(component.includes("import { RecentFilesBody } from './RecentFilesBody.tsx';"));
  assert.ok(component.includes("import { ActionRecorderPanel } from '../../components/ActionRecorderPanel.tsx';"));
  assert.ok(component.includes("import { DiagnosticsPalette } from '../../components/DiagnosticsPalette.tsx';"));
  assert.ok(component.includes('<ViewPaletteBody />'));
  assert.ok(component.includes('<MaterialsBody />'));
  assert.ok(component.includes('<EntityInfoBody />'));
  assert.ok(component.includes('<ParamsPanel />'));
  assert.ok(component.includes('<FileInfoPalette />'));
  assert.ok(component.includes('<RecentFilesBody />'));
  assert.ok(component.includes('<ActionRecorderPanel />'));
  assert.ok(component.includes('<DiagnosticsPalette />'));
  assert.match(
    component,
    /openContent === 'parameters' \? \(\s*<ParamsPanel \/>\s*\)/,
    'the parameters content opens the shipped ParamsPanel inside the drawer',
  );
  assert.match(
    component,
    /openContent === 'fileinfo' \? \(\s*<FileInfoPalette \/>\s*\)/,
    'the file info content opens the shipped FileInfoPalette inside the drawer',
  );
  assert.match(
    component,
    /openContent === 'recent' \? \(\s*<RecentFilesBody \/>\s*\)/,
    'the recent content opens the shipped RecentFilesBody inside the drawer',
  );
  assert.match(
    component,
    /openContent === 'action_recorder' \? \(\s*<ActionRecorderPanel \/>\s*\)/,
    'the action recorder content opens the shipped ActionRecorderPanel inside the drawer',
  );
  assert.match(
    component,
    /openContent === 'diagnostics' \? \(\s*<DiagnosticsPalette \/>\s*\)/,
    'the diagnostics content opens the shipped DiagnosticsPalette inside the drawer',
  );
  assert.equal(component.includes('variant="floating"'), false, 'the drawer keeps the window variant');
  assert.equal(
    component.includes('SHELL_ACTIONS.parameters'),
    false,
    'the parameters entry no longer forwards the shared shell action',
  );
  assert.equal(component.includes('runAction('), false, 'the drawer wrapper calls no shell action itself');
  assert.equal(component.includes('createParamsStore'), false, 'the wrapper adds no second params store');
  assert.equal(component.includes('closeParamsPanel'), false, 'the drawer owns closing, not the panel module');
  assert.equal(component.includes('openParamsPanel'), false, 'the drawer owns opening, not the panel module');
  assert.ok(component.includes('subscribeMechanicalManager'));
  assert.ok(component.includes('mechanicalManagerSnapshot'));
  assert.match(
    component,
    /useSyncExternalStore\(\s*subscribeMechanicalManager,\s*mechanicalManagerSnapshot,\s*mechanicalManagerSnapshot,?\s*\)/,
    'the shared manager store is still subscribed unconditionally',
  );
  // Labels come from existing catalog keys; no raw copy.
  assert.ok(component.includes("t('mechanical.taskpane.label')"));
  assert.ok(component.includes('title={t(entry.labelKey)}'));
  assert.ok(component.includes('aria-label={t(entry.labelKey)}'));
  assert.ok(component.includes('aria-orientation="vertical"'));
  assert.ok(component.includes('role="toolbar"'));
  // Active state follows the stored open content; action entries never are.
  assert.match(
    component,
    /entry\.kind === 'content'\s*\?\s*openContent === entry\.content\s*:\s*undefined/,
    'content entries are pressed by the session drawer state',
  );
  assert.ok(component.includes('is-active'));
  assert.ok(component.includes('aria-pressed={pressed}'));
  // A click resolves the content transition and forwards only real actions.
  assert.ok(component.includes('const outcome = taskPaneClick(openContent, entry.id);'));
  assert.ok(component.includes('setOpenContent(outcome.content);'));
  assert.ok(component.includes('if (outcome.run) runTaskPaneEntry(entry.id, shell);'));
  // Collapse and drawer state come from the chrome-local session store; only
  // the tab/title shortcut menu and Customize dialog overlay state is local,
  // and every hook is unconditional.
  assert.ok(component.includes("import { useSyncExternalStore } from 'react';"));
  assert.ok(
    component.includes('const [menuAnchor, setMenuAnchor] = useState')
      && component.includes('const [customizeOpen, setCustomizeOpen] = useState'),
    'only the menu/dialog overlay state is local component state',
  );
  assert.ok(component.includes('subscribeTaskPaneUi'));
  assert.ok(component.includes('taskPaneUiSnapshot'));
  assert.ok(component.includes('toggleCollapsed'));
  assert.ok(component.includes("from './taskpane-ui-store.ts'"));
  assert.match(
    component,
    /useSyncExternalStore\(\s*subscribeTaskPaneUi,\s*taskPaneUiSnapshot,\s*taskPaneUiSnapshot,?\s*\)/,
    'the Task Pane session store is subscribed through useSyncExternalStore',
  );
  assert.match(
    component,
    /const \{ collapsed, openContent \} = useSyncExternalStore\(\s*subscribeTaskPaneUi,/,
    'the component reads collapsed and openContent from the store snapshot',
  );
  assert.ok(component.includes("collapsed ? 'is-collapsed' : ''"));
  assert.ok(component.includes("t(collapsed ? 'mechanical.taskpane.expand' : 'mechanical.taskpane.collapse')"));
  assert.ok(component.includes('aria-expanded={!collapsed}'));
  assert.ok(component.includes("name={collapsed ? 'chevronRight' : 'chevronLeft'} size={18}"));
  assert.ok(component.includes('sw-taskpane__toggle'));
  assert.ok(component.includes('onClick={onToggleCollapsed}'));
  assert.ok(component.includes('const onToggleCollapsed = () => toggleCollapsed();'));
  assert.equal(
    component.includes('setCollapsed(false)'),
    false,
    'the component never expands the collapse flag directly; the store toggle expands the rail',
  );
  assert.equal(
    (component.match(/setCollapsed\(/g) ?? []).length,
    2,
    'only the unpinned canvas and new-document auto-collapse set the collapse flag directly',
  );
  assert.ok(
    component.includes('() => setCollapsed(true)'),
    'the auto-collapse closes the rail through the session store',
  );
  assert.ok(component.includes('{!collapsed && ('));
  assert.ok(component.includes('{!collapsed && openEntry !== null ? ('));
  assert.ok(component.includes('sw-taskpane__entries'));
  // Drawer: title from the entry label, a real close button, and a body scroller.
  assert.ok(component.includes('sw-taskpane__drawer'));
  assert.ok(component.includes("t('layers.close')"));
  assert.ok(component.includes('onClick={() => setOpenContent(null)}'));
  assert.ok(component.includes('sw-taskpane__drawer-head'));
  assert.ok(component.includes('sw-taskpane__drawer-title'));
  assert.ok(
    component.includes('<span className="sw-taskpane__drawer-title">{t(openEntry.labelKey)}</span>'),
    'the drawer title follows the open content entry label (fileinfo.title for file info)',
  );
  const drawerHeadAt = component.indexOf('sw-taskpane__drawer-head');
  const drawerPinAt = component.indexOf('sw-taskpane__drawer-pin', drawerHeadAt);
  const drawerCloseAt = component.indexOf('sw-taskpane__drawer-close', drawerHeadAt);
  assert.ok(
    drawerPinAt > drawerHeadAt && drawerCloseAt > drawerPinAt,
    'the drawer pin sits between the title and the close button',
  );
  assert.ok(component.includes('sw-taskpane__drawer-body'));
  assert.ok(component.includes('aria-label={t(openEntry.labelKey)}'));
  // Real dock order: the root is the flex dock box, the icon rail toolbar
  // comes first and the content drawer follows it in DOM order.
  const dockAt = component.indexOf("className={['sw-taskpane-dock'");
  const railAt = component.indexOf('className="sw-taskpane"');
  const drawerAt = component.indexOf('<aside');
  assert.ok(dockAt > 0, 'the dock root exists');
  assert.ok(railAt > dockAt, 'the rail is inside the dock');
  assert.ok(drawerAt > railAt, 'the content drawer follows the rail in DOM order');
  assert.match(
    component,
    /className="sw-taskpane"\s+role="toolbar"/,
    'the icon rail is the labelled vertical toolbar',
  );
  // Gating.
  const gate = component.slice(
    component.search(/if \(\s*renderedDomain/),
    component.indexOf('const openEntry ='),
  );
  assert.ok(gate.length > 0, 'the early-return gate exists');
  for (const token of [
    "renderedDomain(shell.status) !== 'mechanical'",
    'shell.mobile',
    'shell.viewerMode',
    '!shell.documentVisible',
  ]) {
    assert.ok(gate.includes(token), `the gate checks ${token}`);
  }
  // Every hook runs before the early return.
  const early = component.search(/if \(\s*renderedDomain/);
  const lastState = component.lastIndexOf('useState');
  assert.ok(lastState > 0 && lastState < early, 'every local-state hook runs before the gate');
  for (const hook of ['useSyncExternalStore(', 'subscribeTaskPaneUi', 'subscribeMechanicalManager']) {
    const at = component.indexOf(hook);
    assert.ok(at > 0 && early > at, `${hook} is unconditional and before the gate`);
  }
  // Real buttons with focus and a click path; no command/IPC/storage.
  assert.ok(component.includes('<button'));
  assert.match(
    component,
    /const railEntries = taskPaneVisibleEntryIds\(tabs\.orderIds, tabs\.hiddenIds, simplified\)\s*\.map\(id => taskPaneEntry\(id\)\);/,
    'the rail renders only the visible entries in the persisted order, filtered by the simplified subset',
  );
  assert.ok(component.includes('<Icon name={entry.icon} size={18} />'));
  assert.ok(component.includes('onClick={() => onEntryClick(entry)}'));
  for (const banned of [
    "'cad_command'",
    '"cad_command"',
    'invoke(',
    '@tauri-apps',
    'localStorage',
    'sessionStorage',
    'indexedDB',
    'runCommand',
    'fetch(',
    'autoFocus',
    'createParamsStore',
    'openParamsPanel',
    'closeParamsPanel',
    'paramList',
    'closeRecorderPanel',
    'openRecorderPanel',
    'useRecorderStore',
    'setDiagnosticsOpen',
    'volatileStatusStore',
    'cad_action_recorder',
  ]) {
    assert.equal(component.includes(banned), false, `the component must not add ${banned}`);
  }
  assert.doesNotMatch(component, /[\u3400-\u4dbf\u4e00-\u9fff]/, 'the component carries no raw copy');
});

test('Workspace mounts the task pane once as a right-hand dock after the drawing area', async () => {
  const workspace = await readModule(WORKSPACE);
  assert.ok(
    workspace.includes(
      "import { MechanicalTaskPane } from '../domains/mechanical/MechanicalTaskPane.tsx';",
    ),
  );
  const first = workspace.indexOf('<MechanicalTaskPane />');
  const last = workspace.lastIndexOf('<MechanicalTaskPane />');
  assert.ok(first > 0 && first === last, 'exactly one mount point');
  const canvas = workspace.indexOf('<div className="workspace__canvas">');
  const paletteLayer = workspace.indexOf('<div className="palette-layer">');
  assert.ok(canvas > 0 && canvas < first, 'the dock follows the drawing area');
  assert.ok(
    canvas < paletteLayer && paletteLayer < first,
    'the dock is outside the drawing area and its palette layer',
  );
  const quickProperties = workspace.indexOf('<QuickPropertiesWindow />');
  assert.ok(
    quickProperties > 0 && quickProperties < first,
    'the dock mounts after the drawing-area overlays',
  );
  assert.ok(
    workspace.slice(paletteLayer, first).includes('</div>'),
    'the drawing area closes before the dock mounts',
  );
  assert.ok(
    first < workspace.indexOf('<ConceptDockedTrays side="right" />'),
    'the dock precedes the right-hand concept trays',
  );
  assert.ok(
    first < workspace.indexOf('<DomainTray side="right" />'),
    'the dock precedes the right-hand domain tray',
  );
});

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
        'mechanical.taskpane.collapse', 'mechanical.taskpane.customize',
        'mechanical.taskpane.customize_tabs', 'mechanical.taskpane.default',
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
