// The mechanical menu bar's live checkable rows.
//
// The View > Workspace rows and the View > Display Grid row are toggles whose
// state is a real fact, never a local mirror:
//
//   * Show/Hide Task Pane reads `taskPaneUiSnapshot().collapsed` — the same
//     session store the Task Pane dock and the `SHELL_ACTIONS.taskPane` toggle
//     share. The row is checked while the rail is expanded (`collapsed` false).
//   * Show/Hide CommandManager reads `ribbonDisplaySnapshot().enabled` — the
//     same session store the CommandManager band and the
//     `SHELL_ACTIONS.commandManager` toggle share.
//   * Grid reads the host's `cad_status.gridEnabled` handed in by the menu bar
//     on each render — the same session switch the `GRID` command toggles. A
//     missing status, missing field or non-boolean value stays `undefined`
//     (plain menuitem), never a guessed check.
//   * Show/Hide Tray reads `trayHidden()` from the domain store — the same flag
//     the tray header and `SHELL_ACTIONS.domainTray` toggle. The row is checked
//     while the tray is visible (`trayHidden` false).
//   * Show/Hide View Toolbar reads `headsupVisibleSnapshot().visible` — the
//     same session store the floating heads-up toolbar and the
//     `SHELL_ACTIONS.headsupToolbar` toggle share. The row is checked while the
//     toolbar is shown.
//   * Simplified Interface reads `simplifiedInterfaceSnapshot().simplified` —
//     the same chrome-local store the heads-up toolbar and the
//     `SHELL_ACTIONS.simplifiedInterface` toggle share. The row is checked
//     while the abridged interface is on.
//
// Every other row returns `undefined`, so the shared renderer leaves it a plain
// `menuitem` instead of fabricating a checked state. The menu bar subscribes to
// the Task Pane, CommandManager, heads-up toolbar and domain stores through
// `useSyncExternalStore` and re-renders on every host status update, so an open
// menu re-renders with the current checked rows; this module itself only reads
// the published snapshots and the status value handed in. No storage, DOM, IPC
// or React is referenced here.
import type { RibbonItem } from '../../ribbon/ribbon-model.ts';
import { taskPaneUiSnapshot } from './taskpane-ui-store.ts';
import { headsupVisibleSnapshot } from './headsup-visible-store.ts';
import { simplifiedInterfaceSnapshot } from './simplified-interface-store.ts';
import { ribbonDisplaySnapshot } from '../ui/ribbon-display-store.ts';
import { trayHidden } from '../store.ts';

/** The slice of host status the mechanical View menu's grid row reads. */
export interface MechanicalMenuStatus {
  readonly gridEnabled?: unknown;
}

/**
 * The checked state of one mechanical menu row, or `undefined` for every row
 * that is not a real toggle.
 *
 * Task Pane, CommandManager, heads-up toolbar and tray are chrome-local
 * stores; Grid is the host status the caller passes in. Known false stays a
 * real unchecked box; a missing or non-boolean `gridEnabled` stays `undefined`.
 */
export function mechanicalMenuChecked(
  item: RibbonItem,
  status?: MechanicalMenuStatus | null,
): boolean | undefined {
  if (item.id === 'mechanical.menu.task_pane') return !taskPaneUiSnapshot().collapsed;
  if (item.id === 'mechanical.menu.command_manager') return ribbonDisplaySnapshot().enabled;
  if (item.id === 'mechanical.menu.grid') {
    const on = status?.gridEnabled;
    return typeof on === 'boolean' ? on : undefined;
  }
  if (item.id === 'mechanical.menu.tray') return !trayHidden();
  if (item.id === 'mechanical.menu.headsup_toolbar') return headsupVisibleSnapshot().visible;
  if (item.id === 'mechanical.menu.simplified_interface') return simplifiedInterfaceSnapshot().simplified;
  return undefined;
}
