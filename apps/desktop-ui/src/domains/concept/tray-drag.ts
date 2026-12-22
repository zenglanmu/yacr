// Session-level coordination for dragging a tray panel between tray windows.
//
// HTML5 drag data crosses components through `dataTransfer`, but a drag that
// ends outside Default Tray must not also float the panel. The custom-tray drop
// zone marks the drop handled here, and Default Tray's drag-end consumes that
// mark before deciding whether the release point was outside its own tray.
let activePanelId: string | null = null;
let dropHandled = false;

/** Start one panel-title drag. */
export function beginConceptTrayPanelDrag(panelId: string): void {
  if (typeof panelId !== 'string' || panelId.trim() === '') return;
  activePanelId = panelId;
  dropHandled = false;
}

/** The panel id currently being dragged, or `null`. */
export function activeConceptTrayPanelDrag(): string | null {
  return activePanelId;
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
