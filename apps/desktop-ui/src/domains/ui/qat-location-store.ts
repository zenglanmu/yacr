// Quick Access Toolbar location: chrome-local session state.
//
// The official Quick Access Tools option places the same toolbar either in the
// menu/title row (`menuBar`, the default and the pre-existing behaviour) or on
// the left side of the mechanical CommandManager (`commandManager`). This is
// presentation state: not a document property, not a command, never persisted
// to browser storage and never sent over IPC. Closing the app drops the state
// and the default returns. No storage, DOM, IPC, React or command is
// referenced here.

/** The two official placements of the Quick Access Toolbar. */
export type QatLocation = 'menuBar' | 'commandManager';

/** The published Quick Access Toolbar location state. */
export interface QatLocationSnapshot {
  /** Where the one QAT strip is shown (default `'menuBar'`). */
  readonly location: QatLocation;
}

const DEFAULT_SNAPSHOT: QatLocationSnapshot = Object.freeze({ location: 'menuBar' });

let snapshot: QatLocationSnapshot = DEFAULT_SNAPSHOT;
const LISTENERS = new Set<() => void>();

function publish(next: QatLocationSnapshot): void {
  snapshot = Object.freeze(next);
  for (const listener of [...LISTENERS]) listener();
}

/** The current location state (referentially stable until something changes). */
export function qatLocationSnapshot(): QatLocationSnapshot {
  return snapshot;
}

/** Subscribe to location changes; returns the unsubscribe function. */
export function subscribeQatLocation(listener: () => void): () => void {
  LISTENERS.add(listener);
  return () => { LISTENERS.delete(listener); };
}

/**
 * Move the Quick Access Toolbar to one of the two real placements.
 *
 * The location is a session choice like the CommandManager display preferences:
 * repeating the current state publishes nothing, and no command or host payload
 * is involved.
 */
export function setQatLocation(location: QatLocation): void {
  if (snapshot.location === location) return;
  publish({ location });
}

/** Restore the session default (`menuBar`); the Customize reset calls this. */
export function resetQatLocation(): void {
  snapshot = DEFAULT_SNAPSHOT;
  for (const listener of [...LISTENERS]) listener();
}

/** The facts that decide whether the mechanical CommandManager hosts the QAT. */
export interface QatPlacementContext {
  readonly location: QatLocation;
  /** True only for the below-placed mechanical CommandManager band. */
  readonly mechanical: boolean;
  /** The explicit ribbon region flag; a hidden ribbon has no CommandManager. */
  readonly ribbonVisible: boolean;
  /** The band's Enable CommandManager switch (`ribbon-display-store`). */
  readonly commandManagerEnabled: boolean;
  /** The read-only viewer has no CommandManager and keeps the title toolbar. */
  readonly viewer: boolean;
}

/**
 * Whether the QAT renders inside the mechanical CommandManager band.
 *
 * Only the below-placed mechanical CommandManager owns a host for the
 * `commandManager` choice. Every other profile (drafting ribbon, BIM
 * domain-ribbon, concept menu), a disabled CommandManager and the read-only
 * viewer have no band to host it, so the title row keeps the toolbar as the
 * fallback and the QAT is never unreachable.
 */
export function qatShownInCommandManager(context: QatPlacementContext): boolean {
  return context.location === 'commandManager'
    && context.mechanical
    && context.ribbonVisible
    && context.commandManagerEnabled
    && !context.viewer;
}

/** Whether the QAT renders in the title/menu row; the complement of the band host. */
export function qatShownInTitleBar(context: QatPlacementContext): boolean {
  return !qatShownInCommandManager(context);
}
