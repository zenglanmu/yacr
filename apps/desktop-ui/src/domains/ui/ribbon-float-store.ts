// Mechanical CommandManager float/dock state: one versioned localStorage
// preference.
//
// The official CommandManager supports docking, floating and moving the
// floating band inside the viewport. This build implements the real subset:
// the band can be **floating** over the viewport at a drag-selected position
// or **docked** in its normal shell slot, and that preference is remembered
// across restarts under one versioned key `yacr.mechanical.ribbonFloat`
// holding
// `{ "version": 1, "floating": <boolean>, "locked": <boolean>,
//    "position": { "x": <number>, "y": <number> } }`.
// The position is a presentation value (the component clamps drag positions to
// the viewport); it is not a document property, not a CAD command and never
// sent over IPC. No other storage key is read or written.
//
// The module hydrates that key safely at load: absent or blocked storage
// (private mode), malformed JSON, a mismatched version, a non-object, a wrong
// field type, a non-finite coordinate or a missing required field all fall
// back to the default docked snapshot
// `{ floating: false, locked: false, position: { x: 24, y: 120 } }`. Unknown
// fields are ignored. Hydration never writes back and never clamps: the
// component clamps against the viewport and band size before writing a drag
// position. Every storage access is wrapped, so a blocked or full store leaves
// the in-memory session behaviour intact and never throws.
//
// Publication is immutable: every change publishes a new frozen snapshot, and
// the previous snapshot keeps its value. A repeated state (or an ordinary
// write while locked) is a no-op that neither writes nor notifies anybody. The
// lock itself can always be changed from the Toolbars page, including while
// the band floats. The one locked position write is the viewport-clamp write
// (`setRibbonFloatClampedPosition`): a restored floating rectangle that lands
// outside the current viewport must be pulled back so it stays reachable, and
// that write keeps both flags unchanged.
//
// Deliberate boundary: there is no multi-monitor placement and no remembered
// floating rectangle size. Docking restores the original band slot while
// keeping the persisted position for a later float; this is a partial official
// float/dock subset, not the full SolidWorks behaviour. No DOM, IPC, command or
// React is referenced here; the only host surface touched is `localStorage`.

/** The single browser-storage key for the CommandManager float preference. */
export const RIBBON_FLOAT_STORAGE_KEY = 'yacr.mechanical.ribbonFloat';

/** The persisted schema version written by this module. */
export const RIBBON_FLOAT_STORAGE_VERSION = 1;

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
  /** Persisted floating rectangle origin (default 24, 120). */
  readonly position: RibbonFloatPosition;
}

/** The `Storage` surface this module needs. */
export interface RibbonFloatStorage {
  getItem(key: string): string | null;
  setItem(key: string, value: string): void;
  removeItem(key: string): void;
}

/** `undefined` = use the host storage; `null` = disabled; object = injected. */
let storageOverride: RibbonFloatStorage | null | undefined;

/** Refuse absurdly large payloads instead of parsing them. */
const MAX_RAW_LENGTH = 4096;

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

/**
 * The page's `localStorage`, or `null` when it is absent or blocked.
 *
 * Reading the property itself can throw in some privacy modes, so the read is
 * inside the `try` rather than only the method calls.
 */
function activeStorage(): RibbonFloatStorage | null {
  if (storageOverride !== undefined) return storageOverride;
  try {
    const storage = (globalThis as { readonly localStorage?: RibbonFloatStorage }).localStorage;
    return storage ?? null;
  } catch {
    return null;
  }
}

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === 'object' && value !== null && !Array.isArray(value);
}

/**
 * Parse a raw stored payload into a real float snapshot.
 *
 * Returns `null` when the payload is absent, unreadable, another version, of
 * the wrong shape, carries a wrong field type or is missing a required field
 * (the store then keeps the default). Extra unknown fields are ignored. The
 * coordinates are accepted as any finite number: hydration never clamps, the
 * component clamps on drag. Hydration never writes back.
 */
export function parseRibbonFloatStorage(raw: unknown): RibbonFloatSnapshot | null {
  if (typeof raw !== 'string' || raw.length === 0 || raw.length > MAX_RAW_LENGTH) return null;
  let parsed: unknown;
  try {
    parsed = JSON.parse(raw);
  } catch {
    return null;
  }
  if (!isRecord(parsed)) return null;
  if (parsed.version !== RIBBON_FLOAT_STORAGE_VERSION) return null;
  const floating = parsed.floating;
  const locked = parsed.locked;
  if (typeof floating !== 'boolean') return null;
  if (typeof locked !== 'boolean') return null;
  const position = parsed.position;
  if (!isRecord(position)) return null;
  const x = position.x;
  const y = position.y;
  if (typeof x !== 'number' || !Number.isFinite(x)) return null;
  if (typeof y !== 'number' || !Number.isFinite(y)) return null;
  return Object.freeze({
    floating,
    locked,
    position: Object.freeze({ x, y }),
  });
}

function readPersisted(storage: RibbonFloatStorage | null): RibbonFloatSnapshot | null {
  if (storage === null) return null;
  try {
    return parseRibbonFloatStorage(storage.getItem(RIBBON_FLOAT_STORAGE_KEY));
  } catch {
    return null;
  }
}

function serializeFloat(next: RibbonFloatSnapshot): string {
  return JSON.stringify({
    version: RIBBON_FLOAT_STORAGE_VERSION,
    floating: next.floating,
    locked: next.locked,
    position: { x: next.position.x, y: next.position.y },
  });
}

function persistFloat(next: RibbonFloatSnapshot): void {
  const storage = activeStorage();
  if (storage === null) return;
  try {
    storage.setItem(RIBBON_FLOAT_STORAGE_KEY, serializeFloat(next));
  } catch {
    // Blocked or full storage: the in-memory session behaviour still applies.
  }
}

function clearPersistedFloat(): void {
  const storage = activeStorage();
  if (storage === null) return;
  try {
    storage.removeItem(RIBBON_FLOAT_STORAGE_KEY);
  } catch {
    // Same as persist: a blocked store is not an error the user must see.
  }
}

function sameState(a: RibbonFloatSnapshot, b: RibbonFloatSnapshot): boolean {
  return (
    a.floating === b.floating
    && a.locked === b.locked
    && a.position.x === b.position.x
    && a.position.y === b.position.y
  );
}

function commit(next: RibbonFloatSnapshot): void {
  persistFloat(next);
  publish(next);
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
 * Load the persisted float state into the published snapshot.
 *
 * Called once at module load; exported as the test seam for simulating a
 * restart with a stored preference. Absent, unreadable or invalid values fall
 * back to the default without writing or removing storage. Hydration publishes
 * only when the state actually changes.
 */
export function hydrateRibbonFloat(): void {
  const persisted = readPersisted(activeStorage());
  const next = persisted ?? DEFAULT_SNAPSHOT;
  if (sameState(next, snapshot)) return;
  publish(next);
}

/**
 * Flip the CommandManager between the docked band and the floating rectangle.
 *
 * The state is chrome-local: no command, no document write and no host
 * payload. Docking restores the original in-flow band slot; floating uses the
 * current position. A real change writes the single versioned key.
 */
export function toggleRibbonFloat(): void {
  if (snapshot.locked) return;
  commit({ ...snapshot, floating: !snapshot.floating });
}

/**
 * Set the float state explicitly. Repeating the current state publishes
 * nothing and writes nothing, so callers can mirror a checkbox without
 * redundant renders or storage traffic.
 */
export function setRibbonFloat(floating: boolean): void {
  if (snapshot.locked || snapshot.floating === floating) return;
  commit({ ...snapshot, floating });
}

/**
 * Set the "Lock CommandManager and toolbars" option explicitly. This is the
 * one operation that remains available while locked, so the Toolbars page can
 * always release the lock. Repeating the current state publishes nothing and
 * writes nothing.
 */
export function setRibbonFloatLock(locked: boolean): void {
  if (snapshot.locked === locked) return;
  commit({ ...snapshot, locked });
}

/**
 * Set the floating position. Non-finite coordinates are ignored, a repeated
 * position publishes nothing and writes nothing, and the lock freezes position
 * writes just like toggle/set. The store deliberately does not clamp: the
 * component clamps against the viewport and band size before calling this.
 */
export function setRibbonFloatPosition(x: number, y: number): void {
  if (snapshot.locked) return;
  if (!Number.isFinite(x) || !Number.isFinite(y)) return;
  if (snapshot.position.x === x && snapshot.position.y === y) return;
  commit({ ...snapshot, position: Object.freeze({ x, y }) });
}

/**
 * Set the viewport-clamped floating position, including while locked.
 *
 * A restored floating CommandManager can carry a position outside the current
 * viewport. The component measures the band and calls this once with the
 * clamped origin, even when the user locked the band, so it cannot stay
 * unreachable. This write is only valid while floating and never changes the
 * `floating` or `locked` flags. Non-finite coordinates and a repeated position
 * publish and write nothing.
 */
export function setRibbonFloatClampedPosition(x: number, y: number): void {
  if (!snapshot.floating) return;
  if (!Number.isFinite(x) || !Number.isFinite(y)) return;
  if (snapshot.position.x === x && snapshot.position.y === y) return;
  commit({ ...snapshot, position: Object.freeze({ x, y }) });
}

/**
 * Restore the default (docked, unlocked, default position) and remove the
 * stored entry. Clearing happens even when the session is already at the
 * default (stale entries are removed); listeners are notified only when the
 * state changed, and the default is never written back.
 */
export function resetRibbonFloat(): void {
  clearPersistedFloat();
  if (snapshot === DEFAULT_SNAPSHOT) return;
  snapshot = DEFAULT_SNAPSHOT;
  for (const listener of [...LISTENERS]) listener();
}

/**
 * Test hook: point the store at an injected storage and forget the cached
 * snapshot. `undefined` returns to the page's own storage; `null` disables
 * persistence for the session.
 */
export function setRibbonFloatStorageForTests(
  storage: RibbonFloatStorage | null | undefined,
): void {
  storageOverride = storage;
  snapshot = DEFAULT_SNAPSHOT;
  hydrateRibbonFloat();
}

/** Test hook: re-read the active storage as a fresh launch would. */
export function reloadRibbonFloatForTests(): void {
  snapshot = DEFAULT_SNAPSHOT;
  hydrateRibbonFloat();
}

hydrateRibbonFloat();
