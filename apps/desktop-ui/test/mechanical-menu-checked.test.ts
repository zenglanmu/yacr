// The mechanical menu bar's real checkmarks (round 23).
//
// The View > Display Show/Hide Task Pane and Show/Hide CommandManager rows are
// toggles whose checked state is a live chrome-local store fact, not a local
// mirror. This suite locks the resolver's honesty for the two real ids (known
// false stays unchecked, every other row stays `undefined`), the store change
// visibility through the published snapshots, the mechanical-only menubar
// wiring/subscription (other profiles keep the no-op), the unchanged concept
// resolver, the shared renderer's role/aria-checked path, the absence of new
// commands/IPC/storage, and the file-size ceiling.
import test, { afterEach, beforeEach } from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { readModule } from './helpers.ts';
import { MECHANICAL_MENU } from '../src/domains/mechanical/menu.ts';
import { mechanicalMenuChecked } from '../src/domains/mechanical/menu-state.ts';
import {
  resetTaskPaneUiState,
  setCollapsed,
  subscribeTaskPaneUi,
  taskPaneUiSnapshot,
  toggleCollapsed,
} from '../src/domains/mechanical/taskpane-ui-store.ts';
import {
  resetRibbonDisplayState,
  ribbonDisplaySnapshot,
  setCommandManagerEnabled,
  subscribeRibbonDisplay,
  toggleCommandManager,
} from '../src/domains/ui/ribbon-display-store.ts';
import { SHELL_ACTIONS } from '../src/ribbon/actions.ts';

const MENU_STATE = 'domains/mechanical/menu-state.ts';
const DOMAIN_MENU = 'domains/ui/DomainMenuBar.tsx';
const TASK_PANE_ID = 'mechanical.menu.task_pane';
const COMMAND_MANAGER_ID = 'mechanical.menu.command_manager';

beforeEach(() => {
  resetTaskPaneUiState();
  resetRibbonDisplayState();
});

afterEach(() => {
  resetTaskPaneUiState();
  resetRibbonDisplayState();
});

function row(id) {
  for (const tab of MECHANICAL_MENU) {
    for (const panel of tab.panels) {
      const found = panel.items.find(item => item.id === id);
      if (found) return found;
    }
  }
  assert.fail(`missing mechanical menu row ${id}`);
}

function physicalLines(text) {
  return text.endsWith('\n') ? text.slice(0, -1).split('\n').length : text.split('\n').length;
}

// Comments may explain which real actions the rows toggle; only shipped code
// references are what the no-command/no-IPC/no-storage constraint covers.
function stripComments(text) {
  return text
    .replace(/\/\*[\s\S]*?\*\//g, '')
    .replace(/\/\/.*$/gm, '');
}

test('the Task Pane row is checked while the pane is expanded', () => {
  const item = row(TASK_PANE_ID);
  assert.equal(mechanicalMenuChecked(item), true, 'expanded rail is a checked row');

  setCollapsed(true);
  assert.equal(mechanicalMenuChecked(item), false, 'a collapsed pane is a real unchecked box');
  assert.equal(taskPaneUiSnapshot().collapsed, true);

  setCollapsed(false);
  assert.equal(mechanicalMenuChecked(item), true, 'expanding the rail checks the row again');

  toggleCollapsed();
  assert.equal(mechanicalMenuChecked(item), false, 'the menu switch toggle flips the check');
  toggleCollapsed();
  assert.equal(mechanicalMenuChecked(item), true);
});

test('the CommandManager row is checked while the band is enabled', () => {
  const item = row(COMMAND_MANAGER_ID);
  assert.equal(mechanicalMenuChecked(item), true, 'an enabled band is a checked row');

  setCommandManagerEnabled(false);
  assert.equal(mechanicalMenuChecked(item), false, 'a disabled band is a real unchecked box');
  assert.equal(ribbonDisplaySnapshot().enabled, false);

  setCommandManagerEnabled(true);
  assert.equal(mechanicalMenuChecked(item), true);

  toggleCommandManager();
  assert.equal(mechanicalMenuChecked(item), false, 'the menu switch toggle flips the check');
  toggleCommandManager();
  assert.equal(mechanicalMenuChecked(item), true);
});

test('every other mechanical menu row stays a plain menuitem', () => {
  const otherRows = [
    row('mechanical.menu.grid'),
    row('mechanical.menu.tray'),
    row('mechanical.menu.vscurrent'),
    row('mechanical.menu.clean'),
  ];
  for (const item of otherRows) {
    assert.equal(mechanicalMenuChecked(item), undefined, `${item.id} is not a store-backed toggle`);
  }
  // Another resolver's ids and near-miss ids never borrow these two states.
  assert.equal(
    mechanicalMenuChecked({ id: 'GRID', labelKey: 'overlay.grid', icon: 'grid', command: 'GRID' }),
    undefined,
  );
  assert.equal(
    mechanicalMenuChecked({ id: 'mechanical.menu.task_pane.extra', labelKey: 'x', icon: 'menu' }),
    undefined,
  );
  assert.equal(
    mechanicalMenuChecked({ id: 'mechanical.menu.command_manager.extra', labelKey: 'x', icon: 'menu' }),
    undefined,
  );
});

test('store changes publish fresh snapshots the resolver reads on the next call', () => {
  const pane = row(TASK_PANE_ID);
  const commandManager = row(COMMAND_MANAGER_ID);
  let paneCalls = 0;
  let commandManagerCalls = 0;
  const offPane = subscribeTaskPaneUi(() => { paneCalls += 1; });
  const offCommandManager = subscribeRibbonDisplay(() => { commandManagerCalls += 1; });

  const paneBefore = taskPaneUiSnapshot();
  const commandManagerBefore = ribbonDisplaySnapshot();
  assert.equal(taskPaneUiSnapshot(), paneBefore, 'an unchanged Task Pane store keeps its snapshot');
  assert.equal(ribbonDisplaySnapshot(), commandManagerBefore, 'an unchanged CommandManager store keeps its snapshot');

  toggleCollapsed();
  assert.equal(paneCalls, 1, 'the Task Pane toggle publishes one notification');
  assert.notEqual(taskPaneUiSnapshot(), paneBefore, 'the Task Pane snapshot is a fresh immutable object');
  assert.equal(mechanicalMenuChecked(pane), false, 'the resolver sees the new Task Pane snapshot');
  assert.equal(commandManagerCalls, 0, 'the CommandManager store is untouched');
  assert.equal(mechanicalMenuChecked(commandManager), true);

  toggleCommandManager();
  assert.equal(commandManagerCalls, 1, 'the CommandManager toggle publishes one notification');
  assert.notEqual(ribbonDisplaySnapshot(), commandManagerBefore, 'the CommandManager snapshot is fresh');
  assert.equal(mechanicalMenuChecked(commandManager), false, 'the resolver sees the new CommandManager snapshot');

  offPane();
  offCommandManager();
  toggleCollapsed();
  toggleCommandManager();
  assert.equal(paneCalls, 1, 'unsubscribed Task Pane listener stays silent');
  assert.equal(commandManagerCalls, 1, 'unsubscribed CommandManager listener stays silent');
  assert.equal(mechanicalMenuChecked(pane), true);
  assert.equal(mechanicalMenuChecked(commandManager), true);
});

test('DomainMenuBar wires the mechanical resolver and subscribes only for mechanical', async () => {
  const source = await readModule(DOMAIN_MENU);
  assert.match(source, /import \{ mechanicalMenuChecked \} from '\.\.\/mechanical\/menu-state\.ts';/);
  assert.match(
    source,
    /import \{[\s\S]*?subscribeTaskPaneUi[\s\S]*?taskPaneUiSnapshot[\s\S]*?\} from '\.\.\/mechanical\/taskpane-ui-store\.ts';/,
  );
  assert.match(
    source,
    /import \{[\s\S]*?ribbonDisplaySnapshot[\s\S]*?subscribeRibbonDisplay[\s\S]*?\} from '\.\/ribbon-display-store\.ts';/,
  );
  assert.ok(
    source.includes("menuChecked={domain === 'mechanical' ? mechanicalMenuChecked : conceptChecked}"),
    'the one shared renderer receives the mechanical resolver only for mechanical',
  );
  assert.ok(source.includes('mechanical ? subscribeTaskPaneUi : NO_MECHANICAL_SUBSCRIBE'));
  assert.ok(source.includes('mechanical ? taskPaneUiSnapshot : NO_MECHANICAL_SNAPSHOT'));
  assert.ok(source.includes('mechanical ? subscribeRibbonDisplay : NO_MECHANICAL_SUBSCRIBE'));
  assert.ok(source.includes('mechanical ? ribbonDisplaySnapshot : NO_MECHANICAL_SNAPSHOT'));
  assert.ok(source.includes('const NO_MECHANICAL_SUBSCRIBE = () => () => undefined;'));
  assert.ok(source.includes('const NO_MECHANICAL_SNAPSHOT = () => null;'));
  assert.equal(
    (source.match(/useSyncExternalStore\(/g) ?? []).length,
    5,
    'both mechanical subscriptions are unconditional hooks alongside the existing live-store hooks',
  );

  // Hooks run before the early return: every subscription stays unconditional.
  const earlyReturn = source.indexOf('if (!layout.menu || layout.menu.length === 0) return null;');
  assert.ok(earlyReturn > 0, 'the early return is still present');
  for (const marker of [
    'mechanical ? subscribeTaskPaneUi',
    'mechanical ? subscribeRibbonDisplay',
    "domain === 'concept' ? subscribeConceptShortcuts",
  ]) {
    const at = source.indexOf(marker);
    assert.ok(at > 0 && at < earlyReturn, `${marker} runs before the early return`);
  }

  // The concept resolver and its other per-domain props are unchanged.
  assert.match(
    source,
    /const conceptChecked = domain === 'concept'\s*\?\s*\(item: RibbonItem\) => conceptMenuChecked\(item, shell\.status\)\s*:\s*undefined;/,
  );
  assert.ok(source.includes("menuShortcut={domain === 'concept' ? conceptMenuShortcut(overrides) : undefined}"));
  assert.ok(source.includes("menuLabel={domain === 'concept' ? conceptTrayMenuLabel(t) : undefined}"));
  assert.ok(source.includes("const mechanical = domain === 'mechanical';"));
  assert.doesNotMatch(source, /useState|useReducer/, 'checked state is never a local mirror');
  assert.doesNotMatch(source, /invoke\(|cad_command|@tauri-apps/);
  assert.doesNotMatch(source, /localStorage|sessionStorage|indexedDB/);
});

test('the shared renderer reads the mechanical resolver into role and aria-checked', async () => {
  const bar = await readModule('components/RibbonMenuBar.tsx');
  assert.ok(bar.includes('readonly menuChecked?: (item: RibbonItem) => boolean | undefined;'));
  assert.ok(bar.includes('levelViews(shell, tabs, state.tab, state.path, menuChecked, menuShortcut, menuLabel)'));
  assert.ok(bar.includes('tabViews(shell, ribbonMenuEntriesFor(tab, shell.palettesAvailable), 0, menuChecked, menuShortcut, menuLabel)'));
  assert.ok(bar.includes('itemView(shell, row, depth + 1, position, false, menuChecked, menuShortcut, menuLabel)'));

  const views = await readModule('components/ribbon-menu-views.ts');
  assert.ok(views.includes('const checked = menuChecked?.(row.item);'));
  assert.ok(views.includes('...(checked === undefined ? {} : { checked }),'));

  const surface = await readModule('components/RibbonMenuSurface.tsx');
  assert.ok(surface.includes("role={view.checked === undefined ? 'menuitem' : 'menuitemcheckbox'}"));
  assert.ok(surface.includes('aria-checked={view.checked === undefined ? undefined : view.checked}'));
});

test('the resolver and the two rows add no command, IPC, storage or React import', async () => {
  const helper = await readModule(MENU_STATE);
  const code = stripComments(helper);
  for (const token of [
    'invoke(',
    'queueCadCommand',
    'cad_command',
    'cad_set_',
    'localStorage',
    'sessionStorage',
    'indexedDB',
    'fetch(',
    '@tauri-apps',
    "from 'react'",
    "from 'react-dom'",
    'useState',
    'useReducer',
    'SHELL_ACTIONS',
    'dispatch',
  ]) {
    assert.equal(code.includes(token), false, `menu-state code must not reference ${token}`);
  }
  assert.ok(code.includes('taskPaneUiSnapshot()'));
  assert.ok(code.includes('ribbonDisplaySnapshot()'));
  assert.ok(code.includes("item.id === 'mechanical.menu.task_pane'"));
  assert.ok(code.includes("item.id === 'mechanical.menu.command_manager'"));
  assert.ok(code.includes('return undefined;'), 'other rows stay undefined');

  const pane = row(TASK_PANE_ID);
  const commandManager = row(COMMAND_MANAGER_ID);
  assert.equal(pane.action, SHELL_ACTIONS.taskPane);
  assert.equal(pane.command, undefined, 'the Task Pane row stays a chrome action');
  assert.equal(pane.pendingKey, undefined);
  assert.equal(commandManager.action, SHELL_ACTIONS.commandManager);
  assert.equal(commandManager.command, undefined, 'the CommandManager row stays a chrome action');
  assert.equal(commandManager.pendingKey, undefined);
});

test('the changed modules and this suite stay within the file-size gate', async () => {
  const files = [
    ['mechanical/menu-state.ts', await readModule(MENU_STATE)],
    ['domains/ui/DomainMenuBar.tsx', await readModule(DOMAIN_MENU)],
    ['this suite', await readFile(new URL(import.meta.url), 'utf8')],
  ];
  for (const [label, text] of files) {
    const lines = physicalLines(text);
    assert.ok(lines > 0 && lines <= 1000, `${label} has ${lines} lines`);
  }
});
