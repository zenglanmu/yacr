// The mechanical menu bar's real checkmarks (rounds 23, 26, 29 and 30).
//
// The View > Workspace Show/Hide Task Pane, Show/Hide CommandManager,
// Show/Hide Tray, Show/Hide View Toolbar and Simplified Interface rows, plus the
// View > Display Grid row, are toggles whose checked state is a real fact, not a
// local mirror: Task Pane and CommandManager read
// chrome-local session stores, the heads-up toolbar reads its one persisted
// chrome-local preference, the tray reads the domain store, and Grid reads the
// host `gridEnabled` status handed in by the menu
// bar. This suite locks the resolver's honesty (known false stays
// unchecked, an unknown fact and every other row stay `undefined`), the store
// change visibility through the published snapshots, the mechanical-only
// menubar wiring/subscription with the live status (other profiles keep the
// no-op), the unchanged concept resolver, the shared renderer's
// role/aria-checked path, the absence of new menu/resolver commands, IPC or
// storage references, and the
// file-size ceiling.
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
import {
  HEADSUP_VISIBLE_STORAGE_KEY,
  headsupVisibleSnapshot,
  hydrateHeadsUpVisible,
  resetHeadsUpVisibleState,
  setHeadsUpVisible,
  subscribeHeadsUpVisible,
  toggleHeadsUpVisible,
} from '../src/domains/mechanical/headsup-visible-store.ts';
import {
  resetDomainStore,
  subscribeDomainStore,
  setTrayHidden,
  toggleTray,
  trayHidden,
} from '../src/domains/store.ts';
import { SHELL_ACTIONS } from '../src/ribbon/actions.ts';

const MENU_STATE = 'domains/mechanical/menu-state.ts';
const DOMAIN_MENU = 'domains/ui/DomainMenuBar.tsx';
const TASK_PANE_ID = 'mechanical.menu.task_pane';
const COMMAND_MANAGER_ID = 'mechanical.menu.command_manager';
const GRID_ID = 'mechanical.menu.grid';
const TRAY_ID = 'mechanical.menu.tray';
const HEADSUP_ID = 'mechanical.menu.headsup_toolbar';

beforeEach(() => {
  resetTaskPaneUiState();
  resetRibbonDisplayState();
  resetDomainStore();
  resetHeadsUpVisibleState();
});

afterEach(() => {
  resetTaskPaneUiState();
  resetRibbonDisplayState();
  resetDomainStore();
  resetHeadsUpVisibleState();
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

function memoryStorage(initial = {}) {
  const entries = new Map(Object.entries(initial));
  const writes = [];
  return {
    entries,
    writes,
    getItem(key) {
      return entries.has(key) ? entries.get(key) : null;
    },
    setItem(key, value) {
      writes.push({ key, value });
      entries.set(key, value);
    },
    removeItem(key) {
      entries.delete(key);
    },
  };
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

test('the Grid row reads the host gridEnabled status and stays unknown without it', () => {
  const item = row(GRID_ID);
  assert.equal(item.command, 'GRID', 'the row keeps the existing GRID command');
  assert.equal(item.action, undefined, 'the row is a command, not a shell action');
  assert.equal(item.pendingKey, undefined);

  assert.equal(mechanicalMenuChecked(item), undefined, 'a missing status is unknown, not unchecked');
  assert.equal(mechanicalMenuChecked(item, null), undefined, 'a null status is unknown');
  assert.equal(mechanicalMenuChecked(item, {}), undefined, 'a status without gridEnabled is unknown');
  assert.equal(
    mechanicalMenuChecked(item, { gridEnabled: 'yes' }),
    undefined,
    'a non-boolean gridEnabled is never guessed',
  );
  assert.equal(mechanicalMenuChecked(item, { gridEnabled: true }), true, 'an enabled grid checks the row');
  assert.equal(
    mechanicalMenuChecked(item, { gridEnabled: false }),
    false,
    'a disabled grid is a real unchecked box, not unknown',
  );
});

test('the Tray row is checked while the domain tray is visible', () => {
  const item = row(TRAY_ID);
  assert.equal(item.action, SHELL_ACTIONS.domainTray, 'the row keeps the existing domainTray action');
  assert.equal(item.command, undefined, 'the tray row adds no CAD command');
  assert.equal(item.pendingKey, undefined);
  assert.equal(trayHidden(), false);
  assert.equal(mechanicalMenuChecked(item), true, 'a visible tray is a checked row');

  setTrayHidden(true);
  assert.equal(trayHidden(), true);
  assert.equal(mechanicalMenuChecked(item), false, 'a hidden tray is a real unchecked box');

  setTrayHidden(false);
  assert.equal(mechanicalMenuChecked(item), true);

  let calls = 0;
  const unsubscribe = subscribeDomainStore(() => { calls += 1; });
  toggleTray();
  assert.equal(calls, 1, 'the domainTray toggle publishes one notification');
  assert.equal(mechanicalMenuChecked(item), false, 'the tray toggle flips the check');
  toggleTray();
  assert.equal(mechanicalMenuChecked(item), true);
  assert.equal(calls, 2);
  unsubscribe();

  assert.equal(
    mechanicalMenuChecked(item, { gridEnabled: false }),
    true,
    'the tray row ignores the host grid status',
  );
});

test('the View Toolbar row is checked while the heads-up toolbar is visible', () => {
  const item = row(HEADSUP_ID);
  assert.equal(item.labelKey, 'mechanical.headsup.label', 'the row reuses the existing toolbar label');
  assert.equal(item.icon, 'view');
  assert.equal(item.action, SHELL_ACTIONS.headsupToolbar, 'the row keeps the headsupToolbar shell action');
  assert.equal(item.command, undefined, 'the toolbar row adds no CAD command');
  assert.equal(item.pendingKey, undefined);
  assert.equal(mechanicalMenuChecked(item), true, 'a visible toolbar is a checked row');

  setHeadsUpVisible(false);
  assert.equal(mechanicalMenuChecked(item), false, 'a hidden toolbar is a real unchecked box');
  assert.equal(headsupVisibleSnapshot().visible, false);

  setHeadsUpVisible(true);
  assert.equal(mechanicalMenuChecked(item), true, 'showing the toolbar checks the row again');

  toggleHeadsUpVisible();
  assert.equal(mechanicalMenuChecked(item), false, 'the menu switch toggle flips the check');
  toggleHeadsUpVisible();
  assert.equal(mechanicalMenuChecked(item), true);

  assert.equal(
    mechanicalMenuChecked(item, { gridEnabled: false }),
    true,
    'the toolbar row ignores the host grid status',
  );

  let calls = 0;
  const unsubscribe = subscribeHeadsUpVisible(() => { calls += 1; });
  toggleHeadsUpVisible();
  assert.equal(calls, 1, 'the headsupToolbar toggle publishes one notification');
  toggleHeadsUpVisible();
  assert.equal(calls, 2);
  unsubscribe();

  // The other mechanical View stores stay independent of the toolbar flag.
  setCollapsed(true);
  toggleHeadsUpVisible();
  assert.equal(mechanicalMenuChecked(item), false);
  assert.equal(mechanicalMenuChecked(row(TASK_PANE_ID)), false);
  setCollapsed(false);
  toggleHeadsUpVisible();
  assert.equal(mechanicalMenuChecked(item), true);
  assert.equal(mechanicalMenuChecked(row(TASK_PANE_ID)), true);
});

test('the View Toolbar checkmark follows the hydrated persisted preference', () => {
  const item = row(HEADSUP_ID);
  const storage = memoryStorage({
    [HEADSUP_VISIBLE_STORAGE_KEY]: JSON.stringify({ version: 1, visible: false }),
  });
  const previous = Object.getOwnPropertyDescriptor(globalThis, 'localStorage');
  Object.defineProperty(globalThis, 'localStorage', {
    configurable: true,
    writable: true,
    value: storage,
  });
  try {
    hydrateHeadsUpVisible();
    assert.equal(headsupVisibleSnapshot().visible, false, 'the stored hidden preference is hydrated');
    assert.equal(mechanicalMenuChecked(item), false, 'a hydrated hidden toolbar is unchecked');
    setHeadsUpVisible(true);
    assert.equal(mechanicalMenuChecked(item), true, 'showing the toolbar checks the row');
    assert.deepEqual(
      JSON.parse(storage.entries.get(HEADSUP_VISIBLE_STORAGE_KEY)),
      { version: 1, visible: true },
      'the real transition persists the new choice',
    );
    assert.deepEqual(storage.writes.map(entry => entry.key), [HEADSUP_VISIBLE_STORAGE_KEY]);
  } finally {
    if (previous === undefined) delete globalThis.localStorage;
    else Object.defineProperty(globalThis, 'localStorage', previous);
  }
});

test('every other mechanical menu row stays a plain menuitem', () => {
  const otherRows = [
    row('mechanical.menu.window_tray'),
    row('mechanical.menu.vscurrent'),
    row('mechanical.menu.clean'),
    row('mechanical.menu.toolbar'),
  ];
  for (const item of otherRows) {
    assert.equal(mechanicalMenuChecked(item), undefined, `${item.id} is not a store-backed toggle`);
    assert.equal(mechanicalMenuChecked(item, { gridEnabled: true }), undefined, `${item.id} stays plain with a status`);
  }
  // Another resolver's ids and near-miss ids never borrow these states.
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
  assert.equal(
    mechanicalMenuChecked({ id: 'mechanical.menu.grid.extra', labelKey: 'x', icon: 'grid' }, { gridEnabled: true }),
    undefined,
  );
  assert.equal(
    mechanicalMenuChecked({ id: 'mechanical.menu.tray.extra', labelKey: 'x', icon: 'menu' }),
    undefined,
  );
  assert.equal(
    mechanicalMenuChecked({ id: 'mechanical.menu.headsup_toolbar.extra', labelKey: 'x', icon: 'view' }),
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
  assert.match(
    source,
    /import \{[\s\S]*?\bsubscribeHeadsUpVisible\b[\s\S]*?\bheadsupVisibleSnapshot\b[\s\S]*?\} from '\.\.\/mechanical\/headsup-visible-store\.ts';/,
  );
  assert.ok(
    source.includes("menuChecked={domain === 'mechanical' ? mechanicalChecked : conceptChecked}"),
    'the one shared renderer receives the mechanical resolver only for mechanical',
  );
  assert.match(
    source,
    /const mechanicalChecked = domain === 'mechanical'\s*\?\s*\(item: RibbonItem\) => mechanicalMenuChecked\(item, shell\.status\)\s*:\s*undefined;/,
    'the mechanical resolver receives the live host status',
  );
  assert.ok(
    source.includes('mechanicalMenuChecked(item, shell.status)'),
    'the mechanical resolver closes over shell.status on every render',
  );
  assert.ok(
    source.includes('useSyncExternalStore(subscribeDomainStore, domainStoreSnapshot, domainStoreSnapshot)'),
    'the tray check re-renders through the existing domain store subscription',
  );
  assert.ok(source.includes('mechanical ? subscribeTaskPaneUi : NO_MECHANICAL_SUBSCRIBE'));
  assert.ok(source.includes('mechanical ? taskPaneUiSnapshot : NO_MECHANICAL_SNAPSHOT'));
  assert.ok(source.includes('mechanical ? subscribeRibbonDisplay : NO_MECHANICAL_SUBSCRIBE'));
  assert.ok(source.includes('mechanical ? ribbonDisplaySnapshot : NO_MECHANICAL_SNAPSHOT'));
  assert.ok(source.includes('mechanical ? subscribeHeadsUpVisible : NO_MECHANICAL_SUBSCRIBE'));
  assert.ok(source.includes('mechanical ? headsupVisibleSnapshot : NO_MECHANICAL_SNAPSHOT'));
  assert.ok(source.includes('mechanical ? subscribeSimplifiedInterface : NO_MECHANICAL_SUBSCRIBE'));
  assert.ok(source.includes('mechanical ? simplifiedInterfaceSnapshot : NO_MECHANICAL_SNAPSHOT'));
  assert.ok(source.includes('const NO_MECHANICAL_SUBSCRIBE = () => () => undefined;'));
  assert.ok(source.includes('const NO_MECHANICAL_SNAPSHOT = () => null;'));
  assert.equal(
    (source.match(/useSyncExternalStore\(/g) ?? []).length,
    7,
    'all four mechanical subscriptions are unconditional hooks alongside the existing live-store hooks',
  );

  // Hooks run before the early return: every subscription stays unconditional.
  const earlyReturn = source.indexOf('if (!layout.menu || layout.menu.length === 0) return null;');
  assert.ok(earlyReturn > 0, 'the early return is still present');
  for (const marker of [
    'mechanical ? subscribeTaskPaneUi',
    'mechanical ? subscribeRibbonDisplay',
    'mechanical ? subscribeHeadsUpVisible',
    'mechanical ? subscribeSimplifiedInterface',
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

test('the resolver and the rows add no command, IPC, storage or React import', async () => {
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
  assert.ok(code.includes('headsupVisibleSnapshot()'));
  assert.ok(code.includes('simplifiedInterfaceSnapshot()'));
  assert.ok(code.includes('trayHidden()'));
  assert.ok(code.includes("item.id === 'mechanical.menu.task_pane'"));
  assert.ok(code.includes("item.id === 'mechanical.menu.command_manager'"));
  assert.ok(code.includes("item.id === 'mechanical.menu.grid'"));
  assert.ok(code.includes("item.id === 'mechanical.menu.tray'"));
  assert.ok(code.includes("item.id === 'mechanical.menu.headsup_toolbar'"));
  assert.ok(code.includes("item.id === 'mechanical.menu.simplified_interface'"));
  assert.ok(code.includes('status?.gridEnabled'));
  assert.ok(code.includes('return undefined;'), 'other rows stay undefined');

  const pane = row(TASK_PANE_ID);
  const commandManager = row(COMMAND_MANAGER_ID);
  assert.equal(pane.action, SHELL_ACTIONS.taskPane);
  assert.equal(pane.command, undefined, 'the Task Pane row stays a chrome action');
  assert.equal(pane.pendingKey, undefined);
  assert.equal(commandManager.action, SHELL_ACTIONS.commandManager);
  assert.equal(commandManager.command, undefined, 'the CommandManager row stays a chrome action');
  assert.equal(commandManager.pendingKey, undefined);

  const grid = row(GRID_ID);
  assert.equal(grid.command, 'GRID', 'the Grid row keeps its command');
  assert.equal(grid.action, undefined);
  assert.equal(grid.pendingKey, undefined);
  const tray = row(TRAY_ID);
  assert.equal(tray.action, SHELL_ACTIONS.domainTray);
  assert.equal(tray.command, undefined, 'the Tray row stays a chrome action');
  assert.equal(tray.pendingKey, undefined);
  const headsup = row(HEADSUP_ID);
  assert.equal(headsup.action, SHELL_ACTIONS.headsupToolbar);
  assert.equal(headsup.command, undefined, 'the heads-up toolbar row stays a chrome action');
  assert.equal(headsup.pendingKey, undefined);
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
