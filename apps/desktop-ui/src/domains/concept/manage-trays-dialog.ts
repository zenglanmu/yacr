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
  listConceptTrays,
} from './tray-layout.ts';

const LISTENERS = new Set<() => void>();
const SELECTION_LISTENERS = new Set<() => void>();
const NEW_INPUT_LISTENERS = new Set<() => void>();
let windowOpen = false;
let selectedTrayId = CONCEPT_DEFAULT_TRAY_ID;
let newInputOpen = false;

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
  publishOpen(true);
}

/** Close the Manage Trays window; already closed is a no-op. */
export function closeManageTraysDialog(): void {
  publishOpen(false);
  publishNewInput(false);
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
