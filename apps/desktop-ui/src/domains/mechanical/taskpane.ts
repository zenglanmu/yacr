// The mechanical Task Pane's data and action model.
//
// A narrow icon bar on the graphics area's right edge lists eight real entries
// that already exist in this build. It adds no command. Three entries carry a
// content panel hosted by the Task Pane's own drawer (the real View Palette,
// Materials and Entity Info bodies) and never switch the left manager or reveal
// its tray; the parameters, file-info, options, action-recorder and diagnostics
// entries forward to the shared shell actions that own their palettes/dialogs.
// Active state for a content entry is the Task Pane's local open-content id;
// action entries have no content and never report an active state.
//
// Pure data plus the session transitions, so the contract test can call the
// same actions without rendering React or touching a host.
import type { IconName } from '../../icons.tsx';
import { SHELL_ACTIONS } from '../../ribbon/actions.ts';

/** The three entries that open a real content panel in the Task Pane drawer. */
export type TaskPaneContentId = 'view_palette' | 'appearance' | 'properties';

/** The five entries that forward a shared shell action. */
export type TaskPaneActionId =
  | 'parameters'
  | 'fileinfo'
  | 'options'
  | 'action_recorder'
  | 'diagnostics';

/** The eight real Task Pane entries, in top-to-bottom order. */
export type TaskPaneEntryId = TaskPaneContentId | TaskPaneActionId;

/** Whether an entry opens a content panel or forwards a shell action. */
export type TaskPaneEntryKind = 'content' | 'action';

interface TaskPaneEntryBase {
  readonly id: TaskPaneEntryId;
  readonly labelKey: string;
  readonly icon: IconName;
}

/** A content entry names the session content id it toggles. */
export interface TaskPaneContentEntry extends TaskPaneEntryBase {
  readonly id: TaskPaneContentId;
  readonly kind: 'content';
  readonly content: TaskPaneContentId;
}

/** An action entry forwards one shared shell action and owns no content. */
export interface TaskPaneActionEntry extends TaskPaneEntryBase {
  readonly id: TaskPaneActionId;
  readonly kind: 'action';
}

export type TaskPaneEntry = TaskPaneContentEntry | TaskPaneActionEntry;

export const MECHANICAL_TASKPANE_ENTRIES: readonly TaskPaneEntry[] = Object.freeze([
  {
    id: 'view_palette',
    kind: 'content',
    content: 'view_palette',
    labelKey: 'drawing.panel.view_palette',
    icon: 'drawing',
  },
  {
    id: 'appearance',
    kind: 'content',
    content: 'appearance',
    labelKey: 'mechanical.manager.appearance',
    icon: 'palette',
  },
  {
    id: 'properties',
    kind: 'content',
    content: 'properties',
    labelKey: 'properties.panel',
    icon: 'properties',
  },
  { id: 'parameters', kind: 'action', labelKey: 'parameters.open', icon: 'properties' },
  { id: 'fileinfo', kind: 'action', labelKey: 'fileinfo.title', icon: 'info' },
  { id: 'options', kind: 'action', labelKey: 'file.options', icon: 'settings' },
  { id: 'action_recorder', kind: 'action', labelKey: 'recorder.title', icon: 'record' },
  { id: 'diagnostics', kind: 'action', labelKey: 'diagnostics.open', icon: 'diagnostics' },
]);

/** Look one entry up by id; every id in the union is in the table. */
export function taskPaneEntry(id: TaskPaneEntryId): TaskPaneEntry {
  const entry = MECHANICAL_TASKPANE_ENTRIES.find(candidate => candidate.id === id);
  if (entry === undefined) throw new Error(`unknown Task Pane entry: ${id}`);
  return entry;
}

/**
 * Toggle a content panel: clicking the open entry closes it, clicking another
 * entry switches to that entry. Never persistent, never a manager switch.
 */
export function nextTaskPaneContent(
  current: TaskPaneContentId | null,
  content: TaskPaneContentId,
): TaskPaneContentId | null {
  return current === content ? null : content;
}

/** What one Task Pane entry click does to the local content state. */
export interface TaskPaneClickOutcome {
  readonly content: TaskPaneContentId | null;
  /** Whether the click forwards a shared shell action. */
  readonly run: boolean;
}

/**
 * Resolve one entry click without touching a host.
 *
 * A content entry toggles or switches the local drawer; an action entry keeps
 * whatever content panel is open and forwards its shared shell action.
 */
export function taskPaneClick(
  current: TaskPaneContentId | null,
  id: TaskPaneEntryId,
): TaskPaneClickOutcome {
  const entry = taskPaneEntry(id);
  if (entry.kind === 'content') {
    return { content: nextTaskPaneContent(current, entry.content), run: false };
  }
  return { content: current, run: true };
}

/** The host shell capability the action entries use. */
export interface TaskPaneShell {
  readonly runAction: (action: string) => void;
}

/**
 * Run one real entry's side effect.
 *
 * Content entries are owned by the Task Pane's own drawer, so this function
 * leaves the shared manager store, the tray visibility and the focused tray
 * panel alone for them. The five action entries stay on their shared shell
 * actions: parameters, file info, options, action recorder and diagnostics.
 */
export function runTaskPaneEntry(id: TaskPaneEntryId, shell: TaskPaneShell): void {
  switch (id) {
    case 'view_palette':
    case 'appearance':
    case 'properties':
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
