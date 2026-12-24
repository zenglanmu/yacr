// The mechanical left manager's active tab: chrome-local session state.
//
// The FeatureManager, PropertyManager, ConfigurationManager and appearance
// managers are one manager strip showing one body at a time. The selected
// manager is presentation state only: it is never stored, never sent over IPC
// and never written to the document. The design-tree feature edit needs to
// switch the strip to the PropertyManager from a tree-row double click, so the
// selection lives in this tiny external store instead of `DomainTray`'s local
// state. `useSyncExternalStore` reads the referentially stable snapshot.
//
// The snapshot shape and the function names are a shared contract: the
// selection breadcrumb lane reads `mechanicalManagerSnapshot` too, and the
// exported names must stay exactly as declared below.

/** The observable manager selection. */
export interface MechanicalManagerSnapshot {
  /** The active tray panel id (`mechanical.tree` by default). */
  readonly active: string;
}

const DEFAULT_MANAGER = 'mechanical.tree';

let snapshot: MechanicalManagerSnapshot = Object.freeze({ active: DEFAULT_MANAGER });
const LISTENERS = new Set<() => void>();

/** The current manager selection (stable until it changes). */
export function mechanicalManagerSnapshot(): MechanicalManagerSnapshot {
  return snapshot;
}

/** Subscribe to manager selection changes; returns the unsubscribe function. */
export function subscribeMechanicalManager(listener: () => void): () => void {
  LISTENERS.add(listener);
  return () => { LISTENERS.delete(listener); };
}

/**
 * Select one manager panel.
 *
 * An empty id is ignored: the strip always renders one manager. Selecting the
 * already-active manager is a no-op so subscribers are not woken needlessly.
 */
export function setMechanicalManager(id: string): void {
  const next = id.trim();
  if (next === '' || next === snapshot.active) return;
  snapshot = Object.freeze({ active: next });
  for (const listener of [...LISTENERS]) listener();
}
