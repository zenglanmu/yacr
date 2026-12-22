// Open/closed flag for the concept profile's Manage Trays window.
//
// `panel-actions.ts` maps the Window > Manage Trays action token to
// `openManageTraysDialog`; `ManageTraysDialog` subscribes and renders the
// window itself. Plain module state (no React) so a menu row, the tray header
// menu and a store test can drive the same transition without a DOM.
//
// The panel rows are derived from the one real tray (`CONCEPT_TRAY`) and the
// existing chrome-local store in `tray-layout.ts`: the checkbox list follows
// the session panel order and never keeps its own copy, so a toggle here and a
// toggle from a panel header are the same state. A floating panel still counts
// as visible, and unchecking it closes its floating window.
import { CONCEPT_TRAY } from './tray.ts';
import { conceptTrayMenuRows } from './tray-layout.ts';

const LISTENERS = new Set<() => void>();
let windowOpen = false;

function publish(next: boolean): void {
  if (windowOpen === next) return;
  windowOpen = next;
  for (const listener of [...LISTENERS]) listener();
}

/** Whether the Manage Trays window is currently shown. */
export function manageTraysDialogOpen(): boolean {
  return windowOpen;
}

/** Subscribe to open/close changes; returns the unsubscribe function. */
export function subscribeManageTraysDialog(listener: () => void): () => void {
  LISTENERS.add(listener);
  return () => { LISTENERS.delete(listener); };
}

/** Open the Manage Trays window; already open is a no-op. */
export function openManageTraysDialog(): void {
  publish(true);
}

/** Close the Manage Trays window; already closed is a no-op. */
export function closeManageTraysDialog(): void {
  publish(false);
}

/** One row of the Dialogs list: a real panel and its current tray visibility. */
export interface ManageTraysPanelRow {
  readonly id: string;
  readonly titleKey: string;
  /** A plugin panel's literal title, when it carries one. */
  readonly title?: string;
  /** A floating panel still counts as visible (its window is open). */
  readonly visible: boolean;
  /** Whether the panel is open as a floating window right now. */
  readonly floating: boolean;
}

/**
 * The Dialogs list rows in the current session order, with each panel's live
 * visibility/floating state from `tray-layout.ts`.
 */
export function manageTraysPanelRows(): ManageTraysPanelRow[] {
  return conceptTrayMenuRows(CONCEPT_TRAY);
}
