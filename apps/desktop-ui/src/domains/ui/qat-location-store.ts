// Quick Access Toolbar location: one versioned localStorage preference.
//
// The official Quick Access Tools option places the same toolbar either in the
// menu/title row (`menuBar`, the default and the pre-existing behaviour) or on
// the left side of the mechanical CommandManager (`commandManager`). This is
// presentation state: not a document property, not a command and never sent
// over IPC. It is remembered across restarts in one versioned `localStorage`
// entry (`yacr.mechanical.qatLocation`, JSON
// `{version:1,location:'menuBar'|'commandManager'}`), mirroring the other
// mechanical preferences (Task Pane pin, CommandManager float, Context
// Toolbar, ...). No other key or browser storage is touched.
//
// The module hydrates that key safely at load: absent or blocked storage, bad
// JSON, another version, a non-object payload and a missing or unknown-typed
// location all fall back to the default (`menuBar`) without writing or
// removing storage; unknown extra fields are ignored. A real move writes the
// single versioned entry; a repeated or invalid value is a no-op that writes
// nothing. `resetQatLocation` restores the default and removes the key even
// when the in-memory state is already at the default (a stale entry is
// cleaned), notifying subscribers only on a real change. Every storage access
// (the property read, getItem, setItem and removeItem) is wrapped, so a
// blocked or full store leaves the in-memory behaviour intact.
//
// Publication is immutable: every change publishes a new frozen snapshot, and
// the default snapshot is frozen too. No storage-DOM-IPC-command-React binding
// is referenced beyond `globalThis.localStorage`; the module owns no React
// hook, no DOM node and no window listener.

/** The single storage key owned by the Quick Access Toolbar location. */
export const QAT_LOCATION_STORAGE_KEY = 'yacr.mechanical.qatLocation';

/** Bump when the stored shape changes; other versions fall back to the default. */
export const QAT_LOCATION_STORAGE_VERSION = 1;

/** Refuse absurdly large payloads instead of parsing them. */
const MAX_RAW_LENGTH = 4096;

/** The two official placements of the Quick Access Toolbar. */
export type QatLocation = 'menuBar' | 'commandManager';

/** A storage slice (a real `Storage` fits; tests inject fakes). */
export interface QatLocationStorage {
  getItem(key: string): string | null;
  setItem(key: string, value: string): void;
  removeItem(key: string): void;
}

/** `undefined` = use the host storage; `null` = disabled; object = injected. */
let storageOverride: QatLocationStorage | null | undefined;

/** The published Quick Access Toolbar location state. */
export interface QatLocationSnapshot {
  /** Where the one QAT strip is shown (default `'menuBar'`). */
  readonly location: QatLocation;
}

const DEFAULT_SNAPSHOT: QatLocationSnapshot = Object.freeze({ location: 'menuBar' });

let snapshot: QatLocationSnapshot = DEFAULT_SNAPSHOT;
const LISTENERS = new Set<() => void>();

/** The page's `localStorage`, or `null` when it is absent or blocked. */
function activeStorage(): QatLocationStorage | null {
  if (storageOverride !== undefined) return storageOverride;
  try {
    const holder = globalThis as unknown as {
      readonly [name: string]: QatLocationStorage | undefined;
    };
    const storage = holder.localStorage;
    return storage ?? null;
  } catch {
    // Private modes may throw on property access: no persisted state.
    return null;
  }
}

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === 'object' && value !== null && !Array.isArray(value);
}

function isQatLocation(value: unknown): value is QatLocation {
  return value === 'menuBar' || value === 'commandManager';
}

/**
 * Parse a raw stored payload into a real location snapshot.
 *
 * Returns `null` when the payload is absent, unreadable, another version, not
 * an object, or the location is missing or not one of the two real placements
 * (the store then keeps the default and never writes back). Unknown extra
 * fields are ignored.
 */
export function parseQatLocationStorage(raw: unknown): QatLocationSnapshot | null {
  if (typeof raw !== 'string' || raw.length === 0 || raw.length > MAX_RAW_LENGTH) return null;
  let parsed: unknown;
  try {
    parsed = JSON.parse(raw);
  } catch {
    return null;
  }
  if (!isRecord(parsed)) return null;
  if (parsed.version !== QAT_LOCATION_STORAGE_VERSION) return null;
  const location = parsed.location;
  if (!isQatLocation(location)) return null;
  return Object.freeze({ location });
}

function readStored(storage: QatLocationStorage | null): QatLocationSnapshot | null {
  if (storage === null) return null;
  try {
    return parseQatLocationStorage(storage.getItem(QAT_LOCATION_STORAGE_KEY));
  } catch {
    return null;
  }
}

/** Serialize only the version and the real placement. */
function serialize(state: QatLocationSnapshot): string {
  return JSON.stringify({
    version: QAT_LOCATION_STORAGE_VERSION,
    location: state.location,
  });
}

function persist(state: QatLocationSnapshot): void {
  const storage = activeStorage();
  if (storage === null) return;
  try {
    storage.setItem(QAT_LOCATION_STORAGE_KEY, serialize(state));
  } catch {
    // Quota/private mode: keep the in-memory state, skip persistence.
  }
}

function clearPersisted(): void {
  const storage = activeStorage();
  if (storage === null) return;
  try {
    storage.removeItem(QAT_LOCATION_STORAGE_KEY);
  } catch {
    // A refused clear leaves the entry; the session keeps its default state.
  }
}

/**
 * Load the persisted location into the published snapshot.
 *
 * Called once at module load; exported as the test seam for simulating a
 * restart with a stored preference. An absent or invalid value falls back to
 * the default without writing or removing storage. Notification happens only
 * when the in-memory state really changes.
 */
export function hydrateQatLocation(): void {
  const stored = readStored(activeStorage());
  const next = stored === null ? DEFAULT_SNAPSHOT : stored;
  if (next.location === snapshot.location) return;
  publish(next);
}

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
 * The location is a persisted presentation choice like the CommandManager
 * display preferences: repeating the current state or passing an unknown
 * placement is a no-op that publishes and writes nothing. A real move writes
 * the single versioned key; a blocked or full storage keeps the in-memory
 * change. No command or host payload is involved.
 */
export function setQatLocation(location: QatLocation): void {
  if (!isQatLocation(location)) return;
  if (snapshot.location === location) return;
  const next: QatLocationSnapshot = { location };
  persist(next);
  publish(next);
}

/**
 * Restore the default (`menuBar`) and remove the stored entry.
 *
 * Cleaning happens even when the in-memory state is already at the default
 * (stale entries are removed); listeners are notified only when the location
 * actually changed.
 */
export function resetQatLocation(): void {
  clearPersisted();
  if (snapshot.location === DEFAULT_SNAPSHOT.location) return;
  snapshot = DEFAULT_SNAPSHOT;
  for (const listener of [...LISTENERS]) listener();
}

/**
 * Test hook: point the store at an injected storage and forget the cached
 * snapshot. `undefined` returns to the page's own storage; `null` disables
 * persistence for the session.
 */
export function setQatLocationStorageForTests(
  storage: QatLocationStorage | null | undefined,
): void {
  storageOverride = storage;
  snapshot = DEFAULT_SNAPSHOT;
  hydrateQatLocation();
}

/** Test hook: re-read the active storage as a fresh launch would. */
export function reloadQatLocationForTests(): void {
  snapshot = DEFAULT_SNAPSHOT;
  hydrateQatLocation();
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

hydrateQatLocation();
