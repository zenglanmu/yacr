// Mechanical CommandManager float/dock state: session presentation state.
//
// The official CommandManager supports docking, floating and moving the
// floating band inside the viewport. This build implements the real session
// subset: the band can be **floating** over the viewport at a drag-selected
// position or **docked** in its normal shell slot. The position is a session
// presentation value (the component clamps drag positions to the viewport); it
// is not a document property, not a CAD command and never persisted, stored or
// sent over IPC. The store is consumed through `useSyncExternalStore`; closing
// the session restores the docked default at the default position.
//
// Publication is immutable: every change publishes a new frozen snapshot, and
// the previous snapshot keeps its value. No storage, DOM, IPC or React is
// referenced here, so the Node contract tests can import it directly.
//
// The official "Lock CommandManager and toolbars" option freezes the current
// dock/float state and position: while locked, toggle/set/position writes are
// no-ops. The lock itself can always be changed from the Toolbars page,
// including while the band floats.
//
// Deliberate boundary: the drag position is session-only, there is no
// multi-monitor placement and no remembered floating rectangle. Docking
// restores the original band slot while keeping the session position for a
// later float; this is a partial official float/dock subset, not the full
// SolidWorks behaviour.

/** Viewport-relative origin of the floating CommandManager rectangle. */
export interface RibbonFloatPosition {
  /** Viewport-relative CSS px of the floating band's left edge. */
  readonly x: number;
  /** Viewport-relative CSS px of the floating band's top edge. */
  readonly y: number;
}

/** The published CommandManager float state. */
export interface RibbonFloatSnapshot {
  /** Whether the mechanical CommandManager band floats (default false = docked). */
  readonly floating: boolean;
  /** Whether the current dock/float state is locked (default false = editable). */
  readonly locked: boolean;
  /** Session-only floating rectangle origin (default 24, 120). */
  readonly position: RibbonFloatPosition;
}

const DEFAULT_POSITION: RibbonFloatPosition = Object.freeze({ x: 24, y: 120 });
const DEFAULT_SNAPSHOT: RibbonFloatSnapshot = Object.freeze({
  floating: false,
  locked: false,
  position: DEFAULT_POSITION,
});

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
 * current session position.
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

/**
 * Set the session-only floating position. Non-finite coordinates are ignored,
 * a repeated position publishes nothing, and the lock freezes position writes
 * just like toggle/set. The store deliberately does not clamp: the component
 * clamps against the viewport and band size before calling this.
 */
export function setRibbonFloatPosition(x: number, y: number): void {
  if (snapshot.locked) return;
  if (!Number.isFinite(x) || !Number.isFinite(y)) return;
  if (snapshot.position.x === x && snapshot.position.y === y) return;
  publish({ ...snapshot, position: Object.freeze({ x, y }) });
}

/** Restore the session default (docked, unlocked, default position). */
export function resetRibbonFloat(): void {
  if (snapshot === DEFAULT_SNAPSHOT) return;
  snapshot = DEFAULT_SNAPSHOT;
  for (const listener of [...LISTENERS]) listener();
}
