// The mechanical Task Pane: eight real entries (three content entries, five
// shell actions), local content toggling that never switches the left manager
// or tray, the real content bodies behind the drawer, gating, the one Workspace
// mount, the session-local collapse toggle and close button, the scoped
// stylesheet and the bilingual labels. The pure model is imported and executed;
// component/stylesheet contracts read the shipped source.
import test from 'node:test';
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
import { readCatalog, readModule } from './helpers.ts';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');

const MODEL = 'domains/mechanical/taskpane.ts';
const COMPONENT = 'domains/mechanical/MechanicalTaskPane.tsx';
const CSS = 'domains/mechanical/mechanical-taskpane.css';
const WORKSPACE = 'components/Workspace.tsx';
const SCOPE = ':root[data-domain="mechanical"]';

const CONTENT_IDS = ['view_palette', 'appearance', 'properties'];
const ACTION_IDS = ['parameters', 'fileinfo', 'options', 'action_recorder', 'diagnostics'];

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

test('the bar lists the eight real entries with their kinds and content ids', () => {
  assert.deepEqual(
    MECHANICAL_TASKPANE_ENTRIES.map(entry => [entry.id, entry.kind, entry.content, entry.labelKey]),
    [
      ['view_palette', 'content', 'view_palette', 'drawing.panel.view_palette'],
      ['appearance', 'content', 'appearance', 'mechanical.manager.appearance'],
      ['properties', 'content', 'properties', 'properties.panel'],
      ['parameters', 'action', undefined, 'parameters.open'],
      ['fileinfo', 'action', undefined, 'fileinfo.title'],
      ['options', 'action', undefined, 'file.options'],
      ['action_recorder', 'action', undefined, 'recorder.title'],
      ['diagnostics', 'action', undefined, 'diagnostics.open'],
    ],
  );
  assert.deepEqual(
    MECHANICAL_TASKPANE_ENTRIES.map(entry => entry.icon),
    ['drawing', 'palette', 'properties', 'properties', 'info', 'settings', 'record', 'diagnostics'],
  );
  assert.equal(new Set(MECHANICAL_TASKPANE_ENTRIES.map(entry => entry.id)).size, 8, 'ids are unique');
  for (const entry of MECHANICAL_TASKPANE_ENTRIES) {
    assert.equal(typeof zh[entry.labelKey], 'string', `zh-CN is missing ${entry.labelKey}`);
    assert.equal(typeof en[entry.labelKey], 'string', `en is missing ${entry.labelKey}`);
    assert.ok(zh[entry.labelKey].length > 0 && en[entry.labelKey].length > 0, `${entry.labelKey} is empty`);
  }
  assert.deepEqual(
    MECHANICAL_TASKPANE_ENTRIES.filter(entry => entry.kind === 'content').map(entry => entry.content),
    CONTENT_IDS,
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
  assert.deepEqual(taskPaneClick(null, 'view_palette'), { content: 'view_palette', run: false });
  assert.deepEqual(taskPaneClick('view_palette', 'view_palette'), { content: null, run: false });
  assert.deepEqual(taskPaneClick('view_palette', 'appearance'), { content: 'appearance', run: false });
  assert.deepEqual(taskPaneClick('properties', 'properties'), { content: null, run: false });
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

test('file info forwards only the shared file-info shell action', () => {
  const initial = mechanicalManagerSnapshot().active;
  const actions = [];
  runTaskPaneEntry('fileinfo', { runAction: action => { actions.push(action); } });
  assert.deepEqual(actions, [SHELL_ACTIONS.fileinfo]);
  assert.equal(SHELL_ACTIONS.fileinfo, 'fileinfo');
  assert.equal(mechanicalManagerSnapshot().active, initial, 'file info leaves the manager strip alone');
});

test('parameters and options forward only their shared shell actions', () => {
  const initial = mechanicalManagerSnapshot().active;
  resetDomainStore();
  setTrayHidden(true);
  assert.equal(trayHidden(), true, 'precondition: the tray is hidden');
  const actions = [];
  for (const [id, expected] of [
    ['parameters', SHELL_ACTIONS.parameters],
    ['options', SHELL_ACTIONS.options],
  ]) {
    runTaskPaneEntry(id, { runAction: action => { actions.push(action); } });
    assert.equal(mechanicalManagerSnapshot().active, initial, `${id} leaves the manager strip alone`);
    assert.equal(trayHidden(), true, `${id} leaves the tray visibility alone`);
    assert.equal(focusedTrayPanel(), null, `${id} opens no named tray panel`);
    assert.equal(actions.at(-1), expected, `${id} forwards its shared shell action`);
  }
  assert.deepEqual(actions, [SHELL_ACTIONS.parameters, SHELL_ACTIONS.options]);
  assert.equal(SHELL_ACTIONS.parameters, 'parameters');
  assert.equal(SHELL_ACTIONS.options, 'options');
  setMechanicalManager(initial);
  resetDomainStore();
});

test('the action recorder and diagnostics forward only their shared shell actions', () => {
  const initial = mechanicalManagerSnapshot().active;
  resetDomainStore();
  setTrayHidden(true);
  assert.equal(trayHidden(), true, 'precondition: the tray is hidden');
  const actions = [];
  for (const [id, expected] of [
    ['action_recorder', SHELL_ACTIONS.actionRecorder],
    ['diagnostics', SHELL_ACTIONS.diagnostics],
  ]) {
    runTaskPaneEntry(id, { runAction: action => { actions.push(action); } });
    assert.equal(mechanicalManagerSnapshot().active, initial, `${id} leaves the manager strip alone`);
    assert.equal(trayHidden(), true, `${id} leaves the tray visibility alone`);
    assert.equal(focusedTrayPanel(), null, `${id} opens no named tray panel`);
    assert.equal(actions.at(-1), expected, `${id} forwards its shared shell action`);
  }
  assert.deepEqual(actions, [SHELL_ACTIONS.actionRecorder, SHELL_ACTIONS.diagnostics]);
  assert.equal(SHELL_ACTIONS.actionRecorder, 'actionRecorder');
  assert.equal(SHELL_ACTIONS.diagnostics, 'diagnostics');
  setMechanicalManager(initial);
  resetDomainStore();
});

test('the model forwards shared shell actions and never touches the manager or IPC', async () => {
  const model = await readModule(MODEL);
  assert.ok(model.includes("import { SHELL_ACTIONS } from '../../ribbon/actions.ts';"));
  assert.ok(model.includes('shell.runAction(SHELL_ACTIONS.parameters);'));
  assert.ok(model.includes('shell.runAction(SHELL_ACTIONS.fileinfo);'));
  assert.ok(model.includes('shell.runAction(SHELL_ACTIONS.options);'));
  assert.ok(model.includes('shell.runAction(SHELL_ACTIONS.actionRecorder);'));
  assert.ok(model.includes('shell.runAction(SHELL_ACTIONS.diagnostics);'));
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
  assert.ok(component.includes('<ViewPaletteBody />'));
  assert.ok(component.includes('<MaterialsBody />'));
  assert.ok(component.includes('<EntityInfoBody />'));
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
  // Active state follows the local open content; action entries never are.
  assert.match(
    component,
    /entry\.kind === 'content'\s*\?\s*openContent === entry\.content\s*:\s*undefined/,
    'content entries are pressed by the local drawer state',
  );
  assert.ok(component.includes('is-active'));
  assert.ok(component.includes('aria-pressed={pressed}'));
  // A click resolves the local content transition and forwards only real actions.
  assert.ok(component.includes('const outcome = taskPaneClick(openContent, entry.id);'));
  assert.ok(component.includes('setOpenContent(outcome.content);'));
  assert.ok(component.includes('if (outcome.run) runTaskPaneEntry(entry.id, shell);'));
  // Session-local collapse and drawer states: both hooks are unconditional.
  assert.ok(component.includes("import { useState, useSyncExternalStore } from 'react';"));
  assert.ok(component.includes('const [collapsed, setCollapsed] = useState(false);'));
  assert.ok(component.includes('const [openContent, setOpenContent] = useState<TaskPaneContentId | null>(null);'));
  assert.ok(component.includes("collapsed ? 'is-collapsed' : ''"));
  assert.ok(component.includes("t(collapsed ? 'mechanical.taskpane.expand' : 'mechanical.taskpane.collapse')"));
  assert.ok(component.includes('aria-expanded={!collapsed}'));
  assert.ok(component.includes("name={collapsed ? 'chevronRight' : 'chevronLeft'}"));
  assert.ok(component.includes('sw-taskpane__toggle'));
  assert.ok(component.includes('onClick={onToggleCollapsed}'));
  assert.ok(component.includes('if (!collapsed) setOpenContent(null);'));
  assert.ok(component.includes('{!collapsed && ('));
  assert.ok(component.includes('{!collapsed && openEntry !== null ? ('));
  assert.ok(component.includes('sw-taskpane__entries'));
  // Drawer: title from the entry label, a real close button, and a body scroller.
  assert.ok(component.includes('sw-taskpane__drawer'));
  assert.ok(component.includes("t('layers.close')"));
  assert.ok(component.includes('onClick={() => setOpenContent(null)}'));
  assert.ok(component.includes('sw-taskpane__drawer-head'));
  assert.ok(component.includes('sw-taskpane__drawer-title'));
  assert.ok(component.includes('sw-taskpane__drawer-body'));
  assert.ok(component.includes('aria-label={t(openEntry.labelKey)}'));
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
  for (const hook of [
    'useSyncExternalStore(',
    'useState(false)',
    'useState<TaskPaneContentId | null>(null)',
  ]) {
    const at = component.indexOf(hook);
    assert.ok(at > 0 && early > at, `${hook} is unconditional and before the gate`);
  }
  // Real buttons with focus and a click path; no command/IPC/storage.
  assert.ok(component.includes('<button'));
  assert.ok(component.includes('{MECHANICAL_TASKPANE_ENTRIES.map(entry => {'));
  assert.ok(component.includes('<Icon name={entry.icon} size={20} />'));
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
  ]) {
    assert.equal(component.includes(banned), false, `the component must not add ${banned}`);
  }
  assert.doesNotMatch(component, /[\u3400-\u4dbf\u4e00-\u9fff]/, 'the component carries no raw copy');
});

test('Workspace mounts the task pane once inside the drawing area below palettes', async () => {
  const workspace = await readModule(WORKSPACE);
  assert.ok(
    workspace.includes(
      "import { MechanicalTaskPane } from '../domains/mechanical/MechanicalTaskPane.tsx';",
    ),
  );
  const first = workspace.indexOf('<MechanicalTaskPane />');
  const last = workspace.lastIndexOf('<MechanicalTaskPane />');
  assert.ok(first > 0 && first === last, 'exactly one mount point');
  assert.ok(workspace.indexOf('<div className="workspace__canvas">') < first);
  assert.ok(first < workspace.indexOf('<div className="palette-layer">'));
});

test('the stylesheet is mechanical-scoped, edge-positioned, pointer-safe and layers the drawer', async () => {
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
  const root = parsed.find(rule => rule.selector === `${SCOPE} .sw-taskpane`);
  assert.ok(root, 'the bar root rule exists');
  assert.ok(root.body.includes('position: absolute;'));
  assert.ok(root.body.includes('top: 56px;'));
  assert.ok(root.body.includes('right: 0;'));
  assert.ok(root.body.includes('z-index: 7;'));
  assert.ok(root.body.includes('width: 34px;'), 'the bar matches the reference 34px icon strip');
  assert.ok(!root.body.includes('width: 30px;'), 'the old 30px width is gone');
  assert.ok(root.body.includes('gap: 2px;'), 'the tab pitch stays near the reference band');
  assert.ok(root.body.includes('flex-direction: column;'));
  assert.ok(root.body.includes('max-height: calc(100% - 56px);'));
  assert.ok(root.body.includes('overflow: hidden;'));
  assert.ok(root.body.includes('pointer-events: none;'), 'the bar itself lets input through');
  const button = parsed.find(rule => rule.selector === `${SCOPE} .sw-taskpane__button`);
  assert.ok(button, 'the button rule exists');
  assert.ok(button.body.includes('pointer-events: auto;'), 'only the buttons take input');
  assert.ok(button.body.includes('height: 28px;'));
  assert.ok(clean.includes(':focus-visible'));
  assert.ok(clean.includes('outline: 1px solid var(--focus);'));
  const active = parsed.find(rule => rule.selector === `${SCOPE} .sw-taskpane__button.is-active`);
  assert.ok(active, 'the active state is styled');
  const collapsed = parsed.find(rule => rule.selector === `${SCOPE} .sw-taskpane.is-collapsed`);
  assert.ok(collapsed, 'the collapsed bar rule exists');
  assert.ok(collapsed.body.includes('width: 24px;'), 'the collapsed bar leaves only the toggle');
  const entries = parsed.find(rule => rule.selector === `${SCOPE} .sw-taskpane__entries`);
  assert.ok(entries, 'the entries wrapper rule exists');
  assert.ok(entries.body.includes('display: flex;'));
  assert.ok(entries.body.includes('flex-direction: column;'));
  assert.ok(entries.body.includes('gap: 2px;'));
  // The drawer sits left of the strip, below the heads-up row, above the cube
  // layer (6) and below the palette layer (10), and scrolls only its body.
  const drawer = parsed.find(rule => rule.selector === `${SCOPE} .sw-taskpane__drawer`);
  assert.ok(drawer, 'the drawer rule exists');
  assert.ok(drawer.body.includes('position: absolute;'));
  assert.ok(drawer.body.includes('top: 56px;'));
  assert.ok(drawer.body.includes('right: 34px;'), 'the drawer clears the 34px icon strip');
  assert.ok(drawer.body.includes('z-index: 8;'), 'above the ViewCube layer and below the palette layer');
  assert.ok(drawer.body.includes('width: 260px;'));
  assert.ok(drawer.body.includes('max-height: calc(100% - 112px);'));
  assert.ok(drawer.body.includes('pointer-events: auto;'), 'the drawer itself takes input');
  assert.ok(drawer.body.includes('overflow: hidden;'));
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
  // Overlay-only: the partition keeps its layout and the shared geometry is untouched.
  assert.ok(!clean.includes('.native-input'), 'the native input layout is untouched');
  assert.ok(!clean.includes('position: fixed'), 'the drawer stays inside the drawing area');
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
  assert.ok(!clean.includes('--navrail-w'), 'the overlay never takes the navigation column');
});

test('both catalogs carry the Task Pane labels, the collapse keys and the shared close key', async () => {
  assert.deepEqual(Object.keys(zh).sort(), Object.keys(en).sort());
  assert.equal(zh['mechanical.taskpane.label'], '任务窗格');
  assert.equal(en['mechanical.taskpane.label'], 'Task pane');
  assert.equal(zh['mechanical.taskpane.collapse'], '折叠任务窗格');
  assert.equal(en['mechanical.taskpane.collapse'], 'Collapse task pane');
  assert.equal(zh['mechanical.taskpane.expand'], '展开任务窗格');
  assert.equal(en['mechanical.taskpane.expand'], 'Expand task pane');
  for (const catalog of [zh, en]) {
    assert.deepEqual(
      Object.keys(catalog).filter(key => key.startsWith('mechanical.taskpane.')).sort(),
      [
        'mechanical.taskpane.collapse',
        'mechanical.taskpane.expand',
        'mechanical.taskpane.label',
      ],
      'the Task Pane adds only the shared aria label and the collapse toggle labels',
    );
  }
  for (const key of [
    'drawing.panel.view_palette',
    'mechanical.manager.appearance',
    'properties.panel',
    'parameters.open',
    'fileinfo.title',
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
});

test('the new files stay within the code-file size gate', async () => {
  const files = [
    [MODEL, await readModule(MODEL)],
    [COMPONENT, await readModule(COMPONENT)],
    [CSS, await readModule(CSS)],
    ['test/mechanical-taskpane.test.ts', await readFile(new URL(import.meta.url), 'utf8')],
  ];
  for (const [name, source] of files) {
    const lines = physicalLines(source);
    assert.ok(lines > 0 && lines <= 1000, `${name} is ${lines} lines`);
  }
});
