// The drawing Model Views panel's active tool filter.
//
// The drawing band's five model-view buttons all open the same
// `drawing.model_views` tray panel. A button that names one command asks the
// panel to show only that tool's section; the panel is also reachable with no
// filter (every section shown). The value is presentation state only
// (session-local, never a document fact) and the panel reads it through
// `useSyncExternalStore`.
//
// A small external store (`subscribe` + an immutable snapshot), mirroring
// `domains/store.ts` and `domains/drawing/symbol-tool.ts`, so the Node
// contract tests exercise every transition without a DOM.

/** The five model-document view tools the panel can show alone, in order. */
export const MODEL_VIEW_TOOLS = [
  { tool: 'base', labelKey: 'draw.kind.viewbase', hintKey: 'draw.kind.viewbase.hint' },
  { tool: 'proj', labelKey: 'draw.kind.viewproj', hintKey: 'draw.kind.viewproj.hint' },
  { tool: 'update', labelKey: 'draw.kind.viewupdate', hintKey: 'draw.kind.viewupdate.hint' },
  { tool: 'detail', labelKey: 'draw.kind.viewdetail', hintKey: 'draw.kind.viewdetail.hint' },
  { tool: 'section', labelKey: 'draw.kind.viewsection', hintKey: 'draw.kind.viewsection.hint' },
] as const;

/** The five model-view tools the Model Views panel can show alone. */
export type ModelViewTool = (typeof MODEL_VIEW_TOOLS)[number]['tool'];

/** The observable value; `null` means every tool section is shown. */
export interface ModelViewToolSnapshot {
  readonly tool: ModelViewTool | null;
  /** Bumped on every request so a repeated press still re-opens the panel. */
  readonly revision: number;
}

const NONE: ModelViewToolSnapshot = Object.freeze({ tool: null, revision: 0 });

let snapshot: ModelViewToolSnapshot = NONE;
const LISTENERS = new Set<() => void>();

function publish(next: Partial<ModelViewToolSnapshot>): void {
  snapshot = Object.freeze({ ...snapshot, ...next });
  for (const listener of [...LISTENERS]) listener();
}

/** The current store value (referentially stable until something changes). */
export function modelViewToolSnapshot(): ModelViewToolSnapshot {
  return snapshot;
}

/** Subscribe to store changes; returns the unsubscribe function. */
export function subscribeModelViewToolStore(listener: () => void): () => void {
  LISTENERS.add(listener);
  return () => { LISTENERS.delete(listener); };
}

/** Ask the Model Views panel to show one tool section only. */
export function requestModelViewTool(tool: ModelViewTool): void {
  publish({ tool, revision: snapshot.revision + 1 });
}

/** The requested tool section, or `null` when the panel shows every section. */
export function currentModelViewTool(): ModelViewTool | null {
  return snapshot.tool;
}

/** Show every tool section again. */
export function clearModelViewTool(): void {
  if (snapshot.tool === null) return;
  publish({ tool: null, revision: snapshot.revision + 1 });
}

/** Reset for tests. */
export function resetModelViewToolStore(): void {
  snapshot = NONE;
  for (const listener of [...LISTENERS]) listener();
}
