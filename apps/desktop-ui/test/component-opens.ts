// Split out of `mechanical-taskpane.test.ts` (piece 3) to keep both files within the 500-line gate.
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

import { ACTION_IDS, COMPONENT, CONTENT_IDS, CSS, MODEL, SCOPE, STORE, WORKSPACE, en, physicalLines, scopedRules, zh } from "./bar-lists.ts";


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
