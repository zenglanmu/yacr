// The mechanical Task Pane's data and action model.
//
// A narrow icon bar on the graphics area's right edge lists twelve real entries
// that already exist in this build. It adds no command. Eleven entries carry a
// content panel hosted by the Task Pane's own drawer (the real Resources, File
// Explorer, View Palette, Materials, Custom Properties, Entity Info,
// Parameters Manager, File Info, Recent Files, Action Recorder and Diagnostics
// bodies) and never switch the left manager or reveal its tray; only the
// options entry forwards to the shared shell action that owns its dialog.
// Active state for a content entry is the session store's open-content id;
// action entries have no content and never report an active state.
//
// Pure data plus the session transitions, so the contract test can call the
// same actions without rendering React or touching a host.
import type { IconName } from '../../icons.tsx';
import { SHELL_ACTIONS } from '../../ribbon/actions.ts';

/** The eleven entries that open a real content panel in the Task Pane drawer. */
export type TaskPaneContentId =
  | 'resources'
  | 'file_explorer'
  | 'view_palette'
  | 'appearance'
  | 'custom_properties'
  | 'properties'
  | 'parameters'
  | 'fileinfo'
  | 'recent'
  | 'action_recorder'
  | 'diagnostics';

/** The one entry that forwards a shared shell action. */
export type TaskPaneActionId = 'options';

/** The twelve real Task Pane entries, in top-to-bottom order. */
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
    id: 'resources',
    kind: 'content',
    content: 'resources',
    labelKey: 'mechanical.taskpane.resources',
    icon: 'info',
  },
  {
    id: 'file_explorer',
    kind: 'content',
    content: 'file_explorer',
    labelKey: 'mechanical.taskpane.file_explorer',
    icon: 'open',
  },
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
    id: 'custom_properties',
    kind: 'content',
    content: 'custom_properties',
    labelKey: 'mechanical.taskpane.custom_properties',
    icon: 'properties',
  },
  {
    id: 'properties',
    kind: 'content',
    content: 'properties',
    labelKey: 'properties.panel',
    icon: 'properties',
  },
  {
    id: 'parameters',
    kind: 'content',
    content: 'parameters',
    labelKey: 'parameters.open',
    icon: 'properties',
  },
  {
    id: 'fileinfo',
    kind: 'content',
    content: 'fileinfo',
    labelKey: 'fileinfo.title',
    icon: 'info',
  },
  {
    id: 'recent',
    kind: 'content',
    content: 'recent',
    labelKey: 'mechanical.taskpane.recent',
    icon: 'open',
  },
  { id: 'options', kind: 'action', labelKey: 'file.options', icon: 'settings' },
  {
    id: 'action_recorder',
    kind: 'content',
    content: 'action_recorder',
    labelKey: 'recorder.title',
    icon: 'record',
  },
  {
    id: 'diagnostics',
    kind: 'content',
    content: 'diagnostics',
    labelKey: 'diagnostics.open',
    icon: 'diagnostics',
  },
]);

/** Look one entry up by id; every id in the union is in the table. */
export function taskPaneEntry(id: TaskPaneEntryId): TaskPaneEntry {
  const entry = MECHANICAL_TASKPANE_ENTRIES.find(candidate => candidate.id === id);
  if (entry === undefined) throw new Error(`unknown Task Pane entry: ${id}`);
  return entry;
}

/**
 * The real entries the reference Simplified Interface keeps in its Task Pane:
 * View Palette and Appearance(s). The full twelve-entry table above and its
 * default visibility and order stay unchanged.
 */
export const MECHANICAL_TASKPANE_SIMPLIFIED_IDS: readonly TaskPaneEntryId[] = Object.freeze([
  'view_palette',
  'appearance',
]);

/**
 * The reference Simplified Interface's two other tabs. This build has no real
 * content, command or IPC for either one, so they are modeled only as disabled
 * reference rows in Simplified Interface mode and never join the real entry
 * table, Customize dialog, persisted order/hidden state, default tab, click
 * path or content store.
 */
export type TaskPanePendingId = '3dexperience' | 'design_library';

/** One unavailable reference tab shown disabled in Simplified Interface mode. */
export interface TaskPanePendingEntry {
  readonly id: TaskPanePendingId;
  readonly labelKey: string;
  readonly icon: IconName;
  readonly pendingKey: string;
}

/** The two unavailable reference tabs, in the reference's top-to-bottom order. */
export const MECHANICAL_TASKPANE_SIMPLIFIED_PENDING: readonly TaskPanePendingEntry[] = Object.freeze([
  {
    id: '3dexperience',
    labelKey: 'mechanical.taskpane.pending.experience',
    icon: 'view',
    pendingKey: 'mechanical.taskpane.pending.unavailable',
  },
  {
    id: 'design_library',
    labelKey: 'mechanical.taskpane.pending.design_library',
    icon: 'open',
    pendingKey: 'mechanical.taskpane.pending.unavailable',
  },
]);

const NO_TASKPANE_PENDING: readonly TaskPanePendingEntry[] = Object.freeze([]);

/**
 * The unavailable reference tabs for one render: the fixed two while
 * Simplified Interface is on, none in the normal interface. They are derived
 * from the mode alone and never read or write the tab store.
 */
export function taskPanePendingEntries(simplified: boolean): readonly TaskPanePendingEntry[] {
  return simplified ? MECHANICAL_TASKPANE_SIMPLIFIED_PENDING : NO_TASKPANE_PENDING;
}

/** Whether a real Task Pane entry is shown in Simplified Interface mode. */
export function taskPaneEntryVisibleInSimplified(id: string): boolean {
  return MECHANICAL_TASKPANE_SIMPLIFIED_IDS.some(candidate => candidate === id);
}

/** Whether a content panel is shown in Simplified Interface mode. */
export function taskPaneContentVisibleInSimplified(content: TaskPaneContentId): boolean {
  const entry = MECHANICAL_TASKPANE_ENTRIES.find(
    candidate => candidate.kind === 'content' && candidate.content === content,
  );
  return entry !== undefined && entry.kind === 'content' && taskPaneEntryVisibleInSimplified(entry.id);
}

/**
 * The content panel allowed in the given mode: Simplified Interface keeps only
 * the real subset, while the default off mode returns the input unchanged.
 * This is a pure derivation; the caller owns any session-store transition.
 */
export function taskPaneContentInMode(
  content: TaskPaneContentId | null,
  simplified: boolean,
): TaskPaneContentId | null {
  if (!simplified || content === null) return content;
  return taskPaneContentVisibleInSimplified(content) ? content : null;
}

/**
 * The rail entry ids for one render: the persisted order with hidden entries
 * removed and, while Simplified Interface is on, restricted to the real
 * simplified subset. The order array and hidden set are never mutated.
 */
export function taskPaneVisibleEntryIds(
  orderIds: readonly TaskPaneEntryId[],
  hiddenIds: ReadonlySet<TaskPaneEntryId>,
  simplified: boolean,
): TaskPaneEntryId[] {
  return orderIds.filter(
    id => !hiddenIds.has(id) && (!simplified || taskPaneEntryVisibleInSimplified(id)),
  );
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

/** What one Task Pane entry click does to the session content state. */
export interface TaskPaneClickOutcome {
  readonly content: TaskPaneContentId | null;
  /** Whether the click forwards a shared shell action. */
  readonly run: boolean;
}

/**
 * Resolve one entry click without touching a host.
 *
 * A content entry toggles or switches the session drawer; an action entry keeps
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

/** The inputs that decide whether a default content should open right now. */
export interface TaskPaneDefaultOpenInput {
  /** The drawer content currently open in the session, or null for none. */
  readonly openContent: TaskPaneContentId | null;
  /** The visible default content from the tab store, or null for no default. */
  readonly defaultContent: TaskPaneContentId | null;
  /** Whether the icon rail is currently collapsed. */
  readonly collapsed: boolean;
  /** Whether this is the first visible render of the Task Pane mount. */
  readonly firstVisible: boolean;
  /** Whether the pane just transitioned from collapsed to expanded. */
  readonly expandedFromCollapsed: boolean;
}

/**
 * Resolve one one-shot default-tab opening, without touching a host.
 *
 * The default opens only when no drawer content is open, the preferred content
 * is a visible content entry, and the caller is at a real trigger: the first
 * visible render of a mount or an explicit collapsed→expanded transition. A
 * later render (for example after the user closes the drawer) resolves to
 * null, so the default never reopens on every render. A hidden, action or
 * cleared default arrives as null and never opens.
 */
export function taskPaneDefaultOpenContent(
  input: TaskPaneDefaultOpenInput,
): TaskPaneContentId | null {
  if (input.collapsed) return null;
  if (input.openContent !== null) return null;
  if (input.defaultContent === null) return null;
  if (!input.firstVisible && !input.expandedFromCollapsed) return null;
  return input.defaultContent;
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
 * panel alone for them. Only the options entry stays on its shared shell
 * action; action recorder and diagnostics are content entries in the drawer.
 */
export function runTaskPaneEntry(id: TaskPaneEntryId, shell: TaskPaneShell): void {
  switch (id) {
    case 'resources':
    case 'file_explorer':
    case 'view_palette':
    case 'appearance':
    case 'custom_properties':
    case 'properties':
    case 'parameters':
    case 'fileinfo':
    case 'recent':
    case 'action_recorder':
    case 'diagnostics':
      return;
    case 'options':
      shell.runAction(SHELL_ACTIONS.options);
      return;
  }
}
