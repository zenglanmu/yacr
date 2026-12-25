// Mechanical Task Pane automatic collapse on a graphics-area click.
//
// The official Task Pane collapses when the user clicks the drawing area while
// it is unpinned. This module owns the two small, testable pieces of that
// behaviour: the pure click-target classification and the listener attachment
// that uses `pointerdown` in the capture phase. It adds no storage, IPC,
// command or React reference; the component decides when the listener is live
// (`visible && !collapsed && !pinned`) and supplies the collapse transition.
//
// Only a real `.workspace__canvas` click collapses. A target inside an
// interactive overlay or control is ignored so pressing the view toolbar, the
// confirmation corner, a dialog, a context menu, the domain switcher, the
// ViewCube, a palette, or an input/dropdown leaves the pane open. The listener
// removes itself after the first collapsing press and on cleanup, so repeated
// events, unmount and hidden gates never leave it attached.
//
// The same unpinned rule covers opening a new document: the official Task Pane
// collapses when a new document opens while it is unpinned. The component
// compares the previous `cad_status.documentLabel` with the current one and
// calls the pure classifier below; a first observation, a missing label on
// either side, a pinned, hidden or already collapsed pane never collapses.

/** One selector that marks a region which must not collapse the Task Pane. */
export const TASK_PANE_AUTO_COLLAPSE_IGNORE_SELECTORS: readonly string[] = Object.freeze([
  '.sw-taskpane-dock',
  '.sw-headsup',
  '.sw-confirmation-corner',
  '[role="dialog"]',
  '.context-menu',
  '.navdock',
  '.sw-viewcube',
  '.viewcube',
  '.viewball-layer',
  '.palette-layer',
  '.sw-breadcrumbs',
  '.selection-cycle-list',
  '.ucs-icon',
  'input',
  'select',
  'textarea',
  'option',
  '[contenteditable="true"]',
  'button',
  'a',
  '[role="button"]',
  '[role="menu"]',
  '[role="menuitem"]',
  '[role="listbox"]',
  '[role="combobox"]',
  '[role="checkbox"]',
  '[role="tooltip"]',
]);

/** The drawing-area root that a collapsing click must be inside. */
export const TASK_PANE_AUTO_COLLAPSE_CANVAS_SELECTOR = '.workspace__canvas';

/** The minimum element shape used to classify a pointerdown target. */
export interface TaskPaneEventTargetLike {
  closest(selector: string): unknown;
}

/**
 * Whether a pointerdown target is a real graphics-area click that should
 * collapse an unpinned, expanded Task Pane.
 */
export function shouldAutoCollapseTaskPane(target: unknown): boolean {
  if (typeof target !== 'object' || target === null) return false;
  const candidate = target as { readonly closest?: unknown };
  if (typeof candidate.closest !== 'function') return false;
  const element = target as TaskPaneEventTargetLike;
  try {
    for (const selector of TASK_PANE_AUTO_COLLAPSE_IGNORE_SELECTORS) {
      if (element.closest(selector) !== null) return false;
    }
    return element.closest(TASK_PANE_AUTO_COLLAPSE_CANVAS_SELECTOR) !== null;
  } catch {
    return false;
  }
}

/** The event-host surface the listener needs; `window` satisfies it. */
export interface TaskPaneAutoCollapseHost {
  addEventListener(
    type: 'pointerdown',
    listener: (event: Event) => void,
    capture: boolean,
  ): void;
  removeEventListener(
    type: 'pointerdown',
    listener: (event: Event) => void,
    capture: boolean,
  ): void;
}

/**
 * Whether the automatic-collapse listener should be attached right now: the
 * pane must be visible, expanded and unpinned.
 */
export function shouldAttachTaskPaneAutoCollapse(
  visible: boolean,
  collapsed: boolean,
  pinned: boolean,
): boolean {
  return visible && !collapsed && !pinned;
}

/**
 * Attach the capture-phase pointerdown listener that collapses the Task Pane
 * on a real drawing-area press. Returns the cleanup that removes it.
 *
 * A non-primary button (for example a right-click context menu) never
 * collapses. The first collapsing press detaches the listener immediately;
 * the returned cleanup is idempotent and covers unmount, hiding and dependency
 * changes.
 */
export function attachTaskPaneAutoCollapse(
  host: TaskPaneAutoCollapseHost,
  collapse: () => void,
): () => void {
  let active = true;
  const onPointerDown = (event: Event): void => {
    if (!active) return;
    const pointer = event as { readonly button?: unknown; readonly target?: unknown };
    if (typeof pointer.button === 'number' && pointer.button !== 0) return;
    if (!shouldAutoCollapseTaskPane(pointer.target)) return;
    active = false;
    host.removeEventListener('pointerdown', onPointerDown, true);
    collapse();
  };
  host.addEventListener('pointerdown', onPointerDown, true);
  return () => {
    active = false;
    host.removeEventListener('pointerdown', onPointerDown, true);
  };
}

function isDocumentLabel(value: unknown): value is string {
  return typeof value === 'string' && value.length > 0;
}

/**
 * Whether a `cad_status.documentLabel` change is opening a new document that
 * should collapse an unpinned, expanded, visible Task Pane.
 *
 * A first observation (no previous label), a missing label on either side, a
 * pinned pane, an already collapsed pane and a hidden pane never trigger.
 */
export function shouldAutoCollapseTaskPaneForDocument(
  previousDocumentLabel: unknown,
  documentLabel: unknown,
  visible: boolean,
  collapsed: boolean,
  pinned: boolean,
): boolean {
  if (!visible || collapsed || pinned) return false;
  if (!isDocumentLabel(previousDocumentLabel) || !isDocumentLabel(documentLabel)) return false;
  return previousDocumentLabel !== documentLabel;
}
