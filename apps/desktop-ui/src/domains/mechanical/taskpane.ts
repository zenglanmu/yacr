// The mechanical Task Pane's data and action model.
//
// A narrow icon bar on the graphics area's right edge lists eight real entries
// that already exist in this build. It adds no command: the three manager
// entries switch the shared manager store and reveal the manager tray, and the
// parameters, file-info, options, action-recorder and diagnostics entries
// forward to the shared shell actions that own their palettes/dialogs. Active
// state is derived from the manager store only; action entries have no manager
// and therefore never report an active state.
//
// Pure data plus the store transitions, so the contract test can call the same
// actions without rendering React or touching a host.
import type { IconName } from '../../icons.tsx';
import { SHELL_ACTIONS } from '../../ribbon/actions.ts';
import { focusTrayPanel, setTrayHidden } from '../store.ts';
import { setMechanicalManager } from './manager-store.ts';

/** The eight real Task Pane entries, in top-to-bottom order. */
export type TaskPaneEntryId =
  | 'view_palette'
  | 'appearance'
  | 'properties'
  | 'parameters'
  | 'fileinfo'
  | 'options'
  | 'action_recorder'
  | 'diagnostics';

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
  { id: 'parameters', kind: 'action', labelKey: 'parameters.open', icon: 'properties' },
  { id: 'fileinfo', kind: 'action', labelKey: 'fileinfo.title', icon: 'info' },
  { id: 'options', kind: 'action', labelKey: 'file.options', icon: 'settings' },
  { id: 'action_recorder', kind: 'action', labelKey: 'recorder.title', icon: 'record' },
  { id: 'diagnostics', kind: 'action', labelKey: 'diagnostics.open', icon: 'diagnostics' },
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
 * manager and reveal the tray. Parameters, file info, options, action recorder
 * and diagnostics stay on their shared shell actions.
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
    case 'parameters':
      shell.runAction(SHELL_ACTIONS.parameters);
      return;
    case 'fileinfo':
      shell.runAction(SHELL_ACTIONS.fileinfo);
      return;
    case 'options':
      shell.runAction(SHELL_ACTIONS.options);
      return;
    case 'action_recorder':
      shell.runAction(SHELL_ACTIONS.actionRecorder);
      return;
    case 'diagnostics':
      shell.runAction(SHELL_ACTIONS.diagnostics);
      return;
  }
}
