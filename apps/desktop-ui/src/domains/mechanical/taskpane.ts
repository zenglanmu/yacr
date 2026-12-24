// The mechanical Task Pane's data and action model.
//
// A narrow icon bar on the graphics area's right edge lists four real entries
// that already exist in this build. It adds no command: the three manager
// entries switch the shared manager store and reveal the manager tray, and the
// file-info entry forwards to the shared shell action that owns its palette.
// Active state is derived from the manager store only; the file-info entry has
// no manager and therefore never reports an active state.
//
// Pure data plus the store transitions, so the contract test can call the same
// actions without rendering React or touching a host.
import type { IconName } from '../../icons.tsx';
import { SHELL_ACTIONS } from '../../ribbon/actions.ts';
import { focusTrayPanel, setTrayHidden } from '../store.ts';
import { setMechanicalManager } from './manager-store.ts';

/** The four real Task Pane entries, in top-to-bottom order. */
export type TaskPaneEntryId = 'view_palette' | 'appearance' | 'properties' | 'fileinfo';

/** Whether an entry selects a manager panel or forwards a shell action. */
export type TaskPaneEntryKind = 'manager' | 'action';

export interface TaskPaneEntry {
  readonly id: TaskPaneEntryId;
  readonly kind: TaskPaneEntryKind;
  readonly labelKey: string;
  readonly icon: IconName;
}

export const MECHANICAL_TASKPANE_ENTRIES: readonly TaskPaneEntry[] = Object.freeze([
  { id: 'view_palette', kind: 'manager', labelKey: 'drawing.panel.view_palette', icon: 'drawing' },
  { id: 'appearance', kind: 'manager', labelKey: 'mechanical.manager.appearance', icon: 'palette' },
  { id: 'properties', kind: 'manager', labelKey: 'properties.panel', icon: 'properties' },
  { id: 'fileinfo', kind: 'action', labelKey: 'fileinfo.title', icon: 'info' },
]);

/** The manager panel whose activity lights one entry. */
export function activeTaskPaneEntry(manager: string): TaskPaneEntryId | null {
  switch (manager) {
    case '__drawing':
      return 'view_palette';
    case 'mechanical.appearance':
      return 'appearance';
    case 'mechanical.properties':
      return 'properties';
    default:
      return null;
  }
}

/** The host shell capability the file-info entry uses. */
export interface TaskPaneShell {
  readonly runAction: (action: string) => void;
}

/**
 * Run one real entry.
 *
 * The view palette switches the manager strip to its drawing tab and asks the
 * tray to show and open the palette; appearance and properties only switch the
 * manager and reveal the tray. File info stays on the shared shell action.
 */
export function runTaskPaneEntry(id: TaskPaneEntryId, shell: TaskPaneShell): void {
  switch (id) {
    case 'view_palette':
      setMechanicalManager('__drawing');
      focusTrayPanel('drawing.view_palette');
      return;
    case 'appearance':
      setMechanicalManager('mechanical.appearance');
      setTrayHidden(false);
      return;
    case 'properties':
      setMechanicalManager('mechanical.properties');
      setTrayHidden(false);
      return;
    case 'fileinfo':
      shell.runAction(SHELL_ACTIONS.fileinfo);
      return;
  }
}
