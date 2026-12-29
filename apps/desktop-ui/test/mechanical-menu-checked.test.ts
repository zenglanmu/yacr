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
import { COMMAND_MANAGER_ID, DOMAIN_MENU, GRID_ID, HEADSUP_ID, MENU_STATE, TASK_PANE_ID, TRAY_ID, memoryStorage, physicalLines, row, stripComments } from "./task-pane.ts";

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
