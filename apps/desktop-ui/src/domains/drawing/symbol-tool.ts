// The drawing Symbols panel's active tool filter.
//
// The Markup tab's seven symbol buttons and the drawing band's one Symbols
// button all open the same `drawing.symbols` tray panel. A button that names
// one tool (balloon, datum feature, geometric tolerance, surface finish, hole
// callout, stacked balloons, weld symbol) asks the panel to show only that tool's section; the
// general Symbols button clears the request so every section is shown. The
// value is presentation state only (session-local, never a document fact) and
// the panel reads it through `useSyncExternalStore`.
//
// A small external store (`subscribe` + an immutable snapshot), mirroring
// `domains/store.ts`, so the Node contract tests exercise every transition
// without a DOM.

/** The seven symbol tools the Symbols panel can show alone, in panel order. */
export const DRAWING_SYMBOL_TOOLS = [
  { tool: 'balloon', labelKey: 'draw.kind.balloon' },
  { tool: 'balloon_stack', labelKey: 'draw.kind.balloonstack' },
  { tool: 'datum_feature', labelKey: 'draw.kind.datumfeature' },
  { tool: 'geom_tol', labelKey: 'draw.kind.geomtol' },
  { tool: 'surface_finish', labelKey: 'draw.kind.surfacefinish' },
  { tool: 'hole_callout', labelKey: 'draw.kind.holecallout' },
  { tool: 'weld_symbol', labelKey: 'drawing.item.weld_symbol' },
] as const;

/** The seven symbol tools the Symbols panel can show alone. */
export type DrawingSymbolTool = (typeof DRAWING_SYMBOL_TOOLS)[number]['tool'];

/** The observable value; `null` means all seven tool sections are shown. */
export interface DrawingSymbolToolSnapshot {
  readonly tool: DrawingSymbolTool | null;
  /** Bumped on every request so a repeated press still re-opens the panel. */
  readonly revision: number;
}

const NONE: DrawingSymbolToolSnapshot = Object.freeze({ tool: null, revision: 0 });

let snapshot: DrawingSymbolToolSnapshot = NONE;
const LISTENERS = new Set<() => void>();

function publish(next: Partial<DrawingSymbolToolSnapshot>): void {
  snapshot = Object.freeze({ ...snapshot, ...next });
  for (const listener of [...LISTENERS]) listener();
}

/** The current store value (referentially stable until something changes). */
export function drawingSymbolToolSnapshot(): DrawingSymbolToolSnapshot {
  return snapshot;
}

/** Subscribe to store changes; returns the unsubscribe function. */
export function subscribeDrawingSymbolToolStore(listener: () => void): () => void {
  LISTENERS.add(listener);
  return () => { LISTENERS.delete(listener); };
}

/** Ask the Symbols panel to show one tool section only. */
export function requestDrawingSymbolTool(tool: DrawingSymbolTool): void {
  publish({ tool, revision: snapshot.revision + 1 });
}

/** The requested tool section, or `null` when the panel shows every section. */
export function currentDrawingSymbolTool(): DrawingSymbolTool | null {
  return snapshot.tool;
}

/** Show every tool section again (the general Symbols button). */
export function clearDrawingSymbolTool(): void {
  if (snapshot.tool === null) return;
  publish({ tool: null, revision: snapshot.revision + 1 });
}

/** Reset for tests. */
export function resetDrawingSymbolToolStore(): void {
  snapshot = NONE;
  for (const listener of [...LISTENERS]) listener();
}
