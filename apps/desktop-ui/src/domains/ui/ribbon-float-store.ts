// Mechanical CommandManager float/dock state: session presentation state.
//
// The official CommandManager supports docking and floating. This build
// implements the real visibility subset: the band can be **floating** over the
// viewport at one fixed default position or **docked** in its normal shell
// slot. It is not a document property, not a CAD command and never persisted,
// stored or sent over IPC. The store is consumed through
// `useSyncExternalStore`; closing the session restores the docked default.
//
// Publication is immutable: every change publishes a new frozen snapshot, and
// the previous snapshot keeps its value. No storage, DOM, IPC or React is
// referenced here, so the Node contract tests can import it directly.
//
// The official "Lock CommandManager and toolbars" option freezes the current
// dock/float state: while locked, toggle/set are no-ops. The lock itself can
// always be changed from the Toolbars page, including while the band floats.
//
// Deliberate boundary: there is no drag position, no multi-monitor placement
// and no remembered floating rectangle. Floating always uses the one CSS
// default rectangle; docking restores the original band slot. This is a
// partial official float/dock subset, not the full SolidWorks behaviour.

/** The published CommandManager float state. */
export interface RibbonFloatSnapshot {
  /** Whether the mechanical CommandManager band floats (default false = docked). */
  readonly floating: boolean;
  /** Whether the current dock/float state is locked (default false = editable). */
  readonly locked: boolean;
}

const DEFAULT_SNAPSHOT: RibbonFloatSnapshot = Object.freeze({ floating: false, locked: false });

let snapshot: RibbonFloatSnapshot = DEFAULT_SNAPSHOT;
const LISTENERS = new Set<() => void>();

function publish(next: RibbonFloatSnapshot): void {
  snapshot = Object.freeze(next);
  for (const listener of [...LISTENERS]) listener();
}

/** The current float state (referentially stable until something changes). */
export function ribbonFloatSnapshot(): RibbonFloatSnapshot {
  return snapshot;
}

/** Subscribe to float-state changes; returns the unsubscribe function. */
export function subscribeRibbonFloat(listener: () => void): () => void {
  LISTENERS.add(listener);
  return () => { LISTENERS.delete(listener); };
}

/**
 * Flip the CommandManager between the docked band and the floating rectangle.
 *
 * The state is chrome-local: no command, no document write and no host
 * payload. Docking restores the original in-flow band slot; floating uses the
 * single CSS default position.
 */
export function toggleRibbonFloat(): void {
  if (snapshot.locked) return;
  publish({ ...snapshot, floating: !snapshot.floating });
}

/**
 * Set the float state explicitly. Repeating the current state publishes
 * nothing, so callers can mirror a checkbox without redundant renders.
 */
export function setRibbonFloat(floating: boolean): void {
  if (snapshot.locked || snapshot.floating === floating) return;
  publish({ ...snapshot, floating });
}

/**
 * Set the "Lock CommandManager and toolbars" option explicitly. This is the
 * one operation that remains available while locked, so the Toolbars page can
 * always release the lock. Repeating the current state publishes nothing.
 */
export function setRibbonFloatLock(locked: boolean): void {
  if (snapshot.locked === locked) return;
  publish({ ...snapshot, locked });
}

/** Restore the session default (docked and unlocked). */
export function resetRibbonFloat(): void {
  if (snapshot === DEFAULT_SNAPSHOT) return;
  snapshot = DEFAULT_SNAPSHOT;
  for (const listener of [...LISTENERS]) listener();
}
