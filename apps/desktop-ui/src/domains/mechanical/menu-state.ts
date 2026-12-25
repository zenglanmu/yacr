// The mechanical menu bar's live checkable rows.
//
// Two View > Display rows are toggles whose state is a real chrome-local fact,
// never a local mirror:
//
//   * Show/Hide Task Pane reads `taskPaneUiSnapshot().collapsed` — the same
//     session store the Task Pane dock and the `SHELL_ACTIONS.taskPane` toggle
//     share. The row is checked while the rail is expanded (`collapsed` false).
//   * Show/Hide CommandManager reads `ribbonDisplaySnapshot().enabled` — the
//     same session store the CommandManager band and the
//     `SHELL_ACTIONS.commandManager` toggle share.
//
// Every other row returns `undefined`, so the shared renderer leaves it a plain
// `menuitem` instead of fabricating a checked state. The menu bar subscribes to
// both stores through `useSyncExternalStore`, so an open menu re-renders with
// the current checked rows; this module itself only reads the published
// snapshots. No storage, DOM, IPC or React is referenced here.
import type { RibbonItem } from '../../ribbon/ribbon-model.ts';
import { taskPaneUiSnapshot } from './taskpane-ui-store.ts';
import { ribbonDisplaySnapshot } from '../ui/ribbon-display-store.ts';

/**
 * The checked state of one mechanical menu row, or `undefined` for every row
 * that is not a real store-backed toggle.
 *
 * The Task Pane row is checked while the pane is expanded (not collapsed); the
 * CommandManager row is checked while the band is enabled. Both stores publish
 * immutable snapshots, so a reader sees the latest state on every call.
 */
export function mechanicalMenuChecked(item: RibbonItem): boolean | undefined {
  if (item.id === 'mechanical.menu.task_pane') return !taskPaneUiSnapshot().collapsed;
  if (item.id === 'mechanical.menu.command_manager') return ribbonDisplaySnapshot().enabled;
  return undefined;
}
