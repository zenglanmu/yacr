// State for the concept profile's Manage Trays window.
//
// `panel-actions.ts` maps the Window > Manage Trays action token to
// `openManageTraysDialog`; `ManageTraysDialog` subscribes and renders the
// window itself. Plain module state (no React) so a menu row, the tray header
// menu and a store test can drive the same transition without a DOM.
//
// The panel rows are derived from `CONCEPT_TRAY` and the chrome-local store in
// `tray-layout.ts`: the checkbox list follows the session panel order and never
// keeps its own copy, so a toggle here, from a panel header or by a cross-tray
// drop are all the same state. The selected tray id, the New Tray name input
// flag and the open flag are all session-only too.
import { CONCEPT_TRAY } from './tray.ts';
import {
  CONCEPT_DEFAULT_TRAY_ID,
  conceptTrayForPanel,
  conceptTrayMenuRows,
  deleteConceptTray,
  listConceptTrays,
  subscribeConceptTrayLayout,
} from './tray-layout.ts';

const LISTENERS = new Set<() => void>();
const SELECTION_LISTENERS = new Set<() => void>();
const NEW_INPUT_LISTENERS = new Set<() => void>();
const DELETE_CONFIRM_LISTENERS = new Set<() => void>();
let windowOpen = false;
let selectedTrayId = CONCEPT_DEFAULT_TRAY_ID;
let newInputOpen = false;
let pendingDeleteTrayId: string | null = null;

function publishOpen(next: boolean): void {
  if (windowOpen === next) return;
  windowOpen = next;
  for (const listener of [...LISTENERS]) listener();
}

function publishSelection(next: string): void {
  if (selectedTrayId === next) return;
  selectedTrayId = next;
  for (const listener of [...SELECTION_LISTENERS]) listener();
}

function publishNewInput(next: boolean): void {
  if (newInputOpen === next) return;
  newInputOpen = next;
  for (const listener of [...NEW_INPUT_LISTENERS]) listener();
}

function publishDeleteConfirm(next: string | null): void {
  if (pendingDeleteTrayId === next) return;
  pendingDeleteTrayId = next;
  for (const listener of [...DELETE_CONFIRM_LISTENERS]) listener();
}

// Another window (or a layout reset) can remove a tray while its confirmation
// step is open; drop the step as soon as that happens so the id cannot be
// reused by a later tray.
subscribeConceptTrayLayout(() => {
  if (pendingDeleteTrayId !== null
    && !listConceptTrays().some(tray => tray.id === pendingDeleteTrayId)) {
    publishDeleteConfirm(null);
  }
  // A tray deleted elsewhere (or a layout reset) must not leave a stale
  // selection behind that a later tray could reuse by id.
  if (selectedTrayId !== CONCEPT_DEFAULT_TRAY_ID
    && !listConceptTrays().some(tray => tray.id === selectedTrayId)) {
    publishSelection(CONCEPT_DEFAULT_TRAY_ID);
  }
});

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
  if (windowOpen) return;
  publishDeleteConfirm(null);
  publishOpen(true);
}

/** Close the Manage Trays window; already closed is a no-op. */
export function closeManageTraysDialog(): void {
  publishOpen(false);
  publishNewInput(false);
  publishDeleteConfirm(null);
}

/** The selected tray id, falling back to Default Tray if the tray went away. */
export function manageTraysSelectedTrayId(): string {
  if (selectedTrayId === CONCEPT_DEFAULT_TRAY_ID) return selectedTrayId;
  const exists = listConceptTrays().some(tray => tray.id === selectedTrayId);
  return exists ? selectedTrayId : CONCEPT_DEFAULT_TRAY_ID;
}

/** Subscribe to selection changes; returns the unsubscribe function. */
export function subscribeManageTraysSelection(listener: () => void): () => void {
  SELECTION_LISTENERS.add(listener);
  return () => { SELECTION_LISTENERS.delete(listener); };
}

/** Select Default Tray or an existing named tray; unknown ids are refused. */
export function selectManageTraysTray(id: string): boolean {
  if (typeof id !== 'string') return false;
  if (id !== CONCEPT_DEFAULT_TRAY_ID && !listConceptTrays().some(tray => tray.id === id)) {
    return false;
  }
  if (selectedTrayId === id) return false;
  publishSelection(id);
  publishDeleteConfirm(null);
  return true;
}

/** Whether the inline New Tray name form is open. */
export function manageTraysNewInputOpen(): boolean {
  return newInputOpen;
}

/** Subscribe to the inline New Tray form flag; returns the unsubscribe function. */
export function subscribeManageTraysNewInput(listener: () => void): () => void {
  NEW_INPUT_LISTENERS.add(listener);
  return () => { NEW_INPUT_LISTENERS.delete(listener); };
}

/** Open the inline New Tray name form; already open is a no-op. */
export function openManageTraysNewInput(): void {
  publishDeleteConfirm(null);
  publishNewInput(true);
}

/** Close the inline New Tray name form; already closed is a no-op. */
export function closeManageTraysNewInput(): void {
  publishNewInput(false);
}

/**
 * Window > New Tray: open Manage Trays and focus its inline New Tray form.
 * The name is confirmed there, so no unnamed tray is created behind the user.
 */
export function openManageTraysDialogForNewTray(): void {
  openManageTraysDialog();
  openManageTraysNewInput();
}

/**
 * The custom tray awaiting delete confirmation, or null when there is none,
 * when it is no longer the selected tray or when the tray went away (another
 * window removed it, or the layout was reset).
 */
export function manageTraysDeleteConfirmTrayId(): string | null {
  if (pendingDeleteTrayId === null) return null;
  if (pendingDeleteTrayId === CONCEPT_DEFAULT_TRAY_ID) return null;
  if (pendingDeleteTrayId !== manageTraysSelectedTrayId()) return null;
  const exists = listConceptTrays().some(tray => tray.id === pendingDeleteTrayId);
  return exists ? pendingDeleteTrayId : null;
}

/** Subscribe to the delete confirmation target; returns the unsubscribe function. */
export function subscribeManageTraysDeleteConfirm(listener: () => void): () => void {
  DELETE_CONFIRM_LISTENERS.add(listener);
  return () => { DELETE_CONFIRM_LISTENERS.delete(listener); };
}

/**
 * Ask to delete the selected custom tray. This only opens the confirmation
 * step; the tray is untouched until `confirmManageTraysDelete`. Default Tray,
 * unknown ids and a tray that is not the current selection are refused.
 */
export function requestManageTraysDelete(id: string): boolean {
  if (typeof id !== 'string' || id === CONCEPT_DEFAULT_TRAY_ID) return false;
  if (id !== manageTraysSelectedTrayId()) return false;
  if (!listConceptTrays().some(tray => tray.id === id)) return false;
  if (pendingDeleteTrayId === id) return false;
  publishDeleteConfirm(id);
  return true;
}

/** Cancel the delete confirmation without touching the tray or the selection. */
export function cancelManageTraysDelete(): void {
  publishDeleteConfirm(null);
}

/**
 * Delete the tray the confirmation step is for. The existing
 * `deleteConceptTray` call is the only place a tray is removed: its panels
 * return to Default Tray, the selection goes back to Default Tray, and a
 * refusal (the tray went away in the meantime) clears the confirmation and
 * reports `false` without changing the selection.
 */
export function confirmManageTraysDelete(): boolean {
  const id = manageTraysDeleteConfirmTrayId();
  if (id === null) {
    publishDeleteConfirm(null);
    return false;
  }
  if (!deleteConceptTray(id)) {
    publishDeleteConfirm(null);
    return false;
  }
  publishDeleteConfirm(null);
  selectManageTraysTray(CONCEPT_DEFAULT_TRAY_ID);
  return true;
}

/** One row of the panel checklist for the selected tray. */
export interface ManageTraysPanelRow {
  readonly id: string;
  readonly titleKey: string;
  /** A plugin panel's literal title, when it carries one. */
  readonly title?: string;
  /** Whether the panel is currently a member of the requested tray. */
  readonly visible: boolean;
  /** Whether the panel is open as a floating window right now. */
  readonly floating: boolean;
}

/**
 * The panel rows in the current session order. `visible` is membership in the
 * requested tray (`Default Tray` by default): a panel owned by another tray or
 * hidden is unchecked here. A floating panel still belongs to Default Tray.
 */
export function manageTraysPanelRows(
  trayId: string = CONCEPT_DEFAULT_TRAY_ID,
): ManageTraysPanelRow[] {
  return conceptTrayMenuRows(CONCEPT_TRAY).map(row => ({
    id: row.id,
    titleKey: row.titleKey,
    ...(row.title === undefined ? {} : { title: row.title }),
    visible: conceptTrayForPanel(row.id) === trayId,
    floating: row.floating,
  }));
}
