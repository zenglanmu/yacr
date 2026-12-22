// Session-level coordination for dragging a tray panel between tray windows.
//
// HTML5 drag data crosses components through `dataTransfer`, but a drag that
// ends outside Default Tray must not also float the panel. The custom-tray drop
// zone marks the drop handled here, and Default Tray's drag-end consumes that
// mark before deciding whether the release point was outside its own tray.
// A named-tray window also records which tray the drag started in, so a drop
// on a panel of that same tray is an in-tray reorder while a drop on another
// tray's body still appends to that tray.
let activePanelId: string | null = null;
let activeSourceTrayId: string | null = null;
let dropHandled = false;

/** Start one panel-title drag, optionally naming the tray it started in. */
export function beginConceptTrayPanelDrag(panelId: string, sourceTrayId?: string): void {
  if (typeof panelId !== 'string' || panelId.trim() === '') return;
  activePanelId = panelId;
  activeSourceTrayId = typeof sourceTrayId === 'string' && sourceTrayId.trim() !== ''
    ? sourceTrayId
    : null;
  dropHandled = false;
}

/** The panel id currently being dragged, or `null`. */
export function activeConceptTrayPanelDrag(): string | null {
  return activePanelId;
}

/** The named tray the active drag started in, or `null` when not recorded. */
export function activeConceptTrayPanelDragSource(): string | null {
  return activeSourceTrayId;
}

/** Mark that another tray accepted the drag. */
export function markConceptTrayPanelDropHandled(): void {
  if (activePanelId !== null) dropHandled = true;
}

/** Consume and reset the "another tray accepted the drag" mark. */
export function consumeConceptTrayPanelDropHandled(): boolean {
  const value = dropHandled;
  dropHandled = false;
  return value;
}

/** Clear the active drag at drag end. */
export function endConceptTrayPanelDrag(): void {
  activePanelId = null;
  activeSourceTrayId = null;
  dropHandled = false;
}

/** The dragged panel id from the drag payload, falling back to the active drag. */
export function conceptTrayDraggedPanel(event: {
  readonly dataTransfer?: { getData?: (format: string) => string } | null;
}): string | null {
  let fromData = '';
  try {
    fromData = event.dataTransfer?.getData?.('text/plain') ?? '';
  } catch {
    fromData = '';
  }
  if (typeof fromData === 'string' && fromData.trim() !== '') return fromData;
  return activePanelId;
}
