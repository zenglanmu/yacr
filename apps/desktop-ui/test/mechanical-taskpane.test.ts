// The mechanical Task Pane: eight real entries, their active state from the
// shared manager store (action entries are never active), the real
// store/shell actions (no command vocabulary), gating, the one Workspace mount,
// the session-local collapse toggle, the scoped stylesheet and the bilingual
// labels. The pure model is imported and executed; component/stylesheet
// contracts read the shipped source.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import {
  MECHANICAL_TASKPANE_ENTRIES,
  activeTaskPaneEntry,
  runTaskPaneEntry,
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

test('the bar lists the eight real entries with existing catalog labels', () => {
  assert.deepEqual(
    MECHANICAL_TASKPANE_ENTRIES.map(entry => [entry.id, entry.kind, entry.labelKey]),
    [
      ['view_palette', 'manager', 'drawing.panel.view_palette'],
      ['appearance', 'manager', 'mechanical.manager.appearance'],
      ['properties', 'manager', 'properties.panel'],
      ['parameters', 'action', 'parameters.open'],
      ['fileinfo', 'action', 'fileinfo.title'],
      ['options', 'action', 'file.options'],
      ['action_recorder', 'action', 'recorder.title'],
      ['diagnostics', 'action', 'diagnostics.open'],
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
});

test('active state is derived only from the manager store', () => {
  assert.equal(activeTaskPaneEntry('__drawing'), 'view_palette');
  assert.equal(activeTaskPaneEntry('mechanical.appearance'), 'appearance');
  assert.equal(activeTaskPaneEntry('mechanical.properties'), 'properties');
  assert.equal(activeTaskPaneEntry('mechanical.tree'), null);
  assert.equal(activeTaskPaneEntry('mechanical.configurations'), null);
  assert.equal(activeTaskPaneEntry('mechanical.mates'), null);
  assert.equal(activeTaskPaneEntry('mechanical.parameters'), null);
  assert.equal(activeTaskPaneEntry(''), null);
  // The action entries have no manager mapping, so they can never be active.
  const actionEntries = MECHANICAL_TASKPANE_ENTRIES.filter(entry => entry.kind === 'action');
  assert.deepEqual(
    actionEntries.map(entry => entry.id),
    ['parameters', 'fileinfo', 'options', 'action_recorder', 'diagnostics'],
  );
  for (const entry of actionEntries) {
    for (const manager of [
      '__drawing',
      'mechanical.appearance',
      'mechanical.properties',
      'mechanical.tree',
      entry.id,
    ]) {
      assert.notEqual(activeTaskPaneEntry(manager), entry.id, `${manager} never lights ${entry.id}`);
    }
  }
});

test('the view palette entry selects the drawing manager and focuses the palette', () => {
  const initial = mechanicalManagerSnapshot().active;
  resetDomainStore();
  let ran = false;
  runTaskPaneEntry('view_palette', { runAction: () => { ran = true; } });
  assert.equal(mechanicalManagerSnapshot().active, '__drawing');
  assert.equal(trayHidden(), false, 'the tray is revealed');
  assert.equal(focusedTrayPanel(), 'drawing.view_palette', 'the named palette is requested');
  assert.equal(ran, false, 'the view palette uses the store, not a shell action');
  setMechanicalManager(initial);
  resetDomainStore();
});

test('appearance and properties select their manager and reveal the tray', () => {
  const initial = mechanicalManagerSnapshot().active;
  for (const [id, manager] of [
    ['appearance', 'mechanical.appearance'],
    ['properties', 'mechanical.properties'],
  ]) {
    setMechanicalManager('mechanical.tree');
    resetDomainStore();
    setTrayHidden(true);
    assert.equal(trayHidden(), true, 'precondition: the tray is hidden');
    let ran = false;
    runTaskPaneEntry(id, { runAction: () => { ran = true; } });
    assert.equal(mechanicalManagerSnapshot().active, manager, `${id} selects its manager`);
    assert.equal(trayHidden(), false, `${id} reveals the tray`);
    assert.equal(focusedTrayPanel(), null, `${id} opens no named panel`);
    assert.equal(ran, false, `${id} uses the manager store, not a shell action`);
  }
  setMechanicalManager(initial);
  resetDomainStore();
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

test('the model uses the shared store transitions and no command or IPC surface', async () => {
  const model = await readModule(MODEL);
  assert.ok(model.includes("import { SHELL_ACTIONS } from '../../ribbon/actions.ts';"));
  assert.ok(model.includes("import { focusTrayPanel, setTrayHidden } from '../store.ts';"));
  assert.ok(model.includes("import { setMechanicalManager } from './manager-store.ts';"));
  assert.ok(model.includes('shell.runAction(SHELL_ACTIONS.parameters);'));
  assert.ok(model.includes('shell.runAction(SHELL_ACTIONS.fileinfo);'));
  assert.ok(model.includes('shell.runAction(SHELL_ACTIONS.options);'));
  assert.ok(model.includes('shell.runAction(SHELL_ACTIONS.actionRecorder);'));
  assert.ok(model.includes('shell.runAction(SHELL_ACTIONS.diagnostics);'));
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

test('the component reads catalog labels and the manager store behind the desktop gate', async () => {
  const component = await readModule(COMPONENT);
  assert.ok(component.includes("import { Icon } from '../../icons.tsx';"));
  assert.ok(component.includes("import './mechanical-taskpane.css';"));
  assert.ok(component.includes('subscribeMechanicalManager'));
  assert.ok(component.includes('mechanicalManagerSnapshot'));
  assert.match(
    component,
    /useSyncExternalStore\(\s*subscribeMechanicalManager,\s*mechanicalManagerSnapshot,\s*mechanicalManagerSnapshot,?\s*\)/,
    'the active manager is read from the shared store',
  );
  // Labels come from existing catalog keys; no raw copy.
  assert.ok(component.includes("t('mechanical.taskpane.label')"));
  assert.ok(component.includes('title={t(entry.labelKey)}'));
  assert.ok(component.includes('aria-label={t(entry.labelKey)}'));
  assert.ok(component.includes('aria-orientation="vertical"'));
  assert.ok(component.includes('role="toolbar"'));
  // Active state follows the manager-store selection; file info never is.
  assert.ok(component.includes('activeTaskPaneEntry(manager.active)'));
  assert.ok(component.includes("entry.kind === 'manager' ? active === entry.id : undefined"));
  assert.ok(component.includes('is-active'));
  assert.ok(component.includes('aria-pressed={pressed}'));
  // Session-local collapse: a real toggle button with shared catalog labels,
  // an expanded state and a collapsed class that hides the eight entries.
  assert.ok(component.includes("import { useState, useSyncExternalStore } from 'react';"));
  assert.ok(component.includes('const [collapsed, setCollapsed] = useState(false);'));
  assert.ok(component.includes("collapsed ? 'is-collapsed' : ''"));
  assert.ok(component.includes("t(collapsed ? 'mechanical.taskpane.expand' : 'mechanical.taskpane.collapse')"));
  assert.ok(component.includes('aria-expanded={!collapsed}'));
  assert.ok(component.includes("name={collapsed ? 'chevronRight' : 'chevronLeft'}"));
  assert.ok(component.includes('sw-taskpane__toggle'));
  assert.ok(component.includes('onClick={() => setCollapsed(open => !open)}'));
  assert.ok(component.includes('{!collapsed && ('));
  assert.ok(component.includes('sw-taskpane__entries'));
  // Gating.
  const gate = component.slice(
    component.search(/if \(\s*renderedDomain/),
    component.indexOf('const active ='),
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
  // The hook runs before the early return.
  const hook = component.indexOf('useSyncExternalStore(');
  const early = component.search(/if \(\s*renderedDomain/);
  assert.ok(hook > 0 && early > hook, 'the store hook is called unconditionally first');
  const stateHook = component.indexOf('useState(false)');
  assert.ok(stateHook > 0 && early > stateHook, 'the collapse state hook is unconditional too');
  // Real buttons with focus and a click path; no command/IPC/storage.
  assert.ok(component.includes('<button'));
  assert.ok(component.includes('{MECHANICAL_TASKPANE_ENTRIES.map(entry => {'));
  assert.ok(component.includes('<Icon name={entry.icon} size={20} />'));
  assert.ok(component.includes('onClick={() => runTaskPaneEntry(entry.id, shell)}'));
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

test('the stylesheet is mechanical-scoped, edge-positioned and pointer-safe', async () => {
  const css = await readModule(CSS);
  const clean = css.replace(/\/\*[\s\S]*?\*\//g, '');
  const parsed = scopedRules(css);
  assert.ok(parsed.length >= 5, `expected the full bar coverage, got ${parsed.length} rules`);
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

test('both catalogs carry the Task Pane labels and the two new collapse keys', async () => {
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
