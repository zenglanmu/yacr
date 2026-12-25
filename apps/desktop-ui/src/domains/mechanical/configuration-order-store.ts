// The ConfigurationManager tree-order preference: chrome-local persisted UI state.
//
// Which Tree Order mode (numeric, literal, manual or history) the
// ConfigurationManager shows and, for manual mode, the configured name order are
// presentation state only. They are never sent over IPC, never written to the
// document and never carry a command. One versioned `localStorage` entry
// (`yacr.mechanical.configurationOrder`, JSON
// `{version:1,mode:'...',manual:['...']}`) remembers the choice, matching the
// other mechanical manager preferences. No other key is read or written.
//
// Hydration is safe at load: absent or blocked storage, bad JSON, another
// version, a non-string or unknown mode, a non-array manual list or a list with
// a non-string entry all fall back to the default `history` mode with an empty
// manual list without writing storage. Duplicate manual names are removed
// keeping their first occurrence. Every storage access is wrapped, so a denied
// read or a full/blocked write keeps the in-memory session state and never
// throws. Publication is immutable: every change publishes a new frozen
// snapshot with a frozen copied manual list. No DOM, React, IPC or command is
// referenced here; the only host surface touched is `localStorage`.

import {
  CONFIGURATION_ORDER_DEFAULT_MODE,
  isConfigurationOrderMode,
} from './configuration-order.ts';
import type { ConfigurationOrderMode } from './configuration-order.ts';

/** The single storage key owned by the ConfigurationManager order preference. */
export const CONFIGURATION_ORDER_STORAGE_KEY = 'yacr.mechanical.configurationOrder';

/** Bump when the stored shape changes; other versions default to history. */
export const CONFIGURATION_ORDER_STORAGE_VERSION = 1;

/** Refuse absurdly large payloads instead of parsing them. */
const MAX_RAW_LENGTH = 65536;

/** Refuse unbounded manual lists or names. */
const MAX_MANUAL_ENTRIES = 4096;
const MAX_NAME_LENGTH = 1024;

/** A storage slice (a real `Storage` fits; tests inject fakes). */
export interface ConfigurationOrderStorage {
  getItem(key: string): string | null;
  setItem(key: string, value: string): void;
  removeItem(key: string): void;
}

/** `undefined` = use the host storage; `null` = disabled; object = injected. */
let storageOverride: ConfigurationOrderStorage | null | undefined;

/** The published ConfigurationManager order state. */
export interface ConfigurationOrderSnapshot {
  /** The active Tree Order mode (`history` by default). */
  readonly mode: ConfigurationOrderMode;
  /** The stored manual name order; empty outside a manual preference. */
  readonly manual: readonly string[];
}

const EMPTY_MANUAL: readonly string[] = Object.freeze([]);

const DEFAULT_SNAPSHOT: ConfigurationOrderSnapshot = Object.freeze({
  mode: CONFIGURATION_ORDER_DEFAULT_MODE,
  manual: EMPTY_MANUAL,
});

let snapshot: ConfigurationOrderSnapshot = DEFAULT_SNAPSHOT;
const LISTENERS = new Set<() => void>();

/** The preference's `localStorage`, or `null` when it is absent or blocked. */
function activeStorage(): ConfigurationOrderStorage | null {
  if (storageOverride !== undefined) return storageOverride;
  try {
    const storage = (globalThis as { readonly localStorage?: ConfigurationOrderStorage }).localStorage;
    return storage ?? null;
  } catch {
    // Private modes may throw on property access: no persisted state.
    return null;
  }
}

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === 'object' && value !== null && !Array.isArray(value);
}

/** The validated shape read from one stored payload. */
export interface PersistedConfigurationOrder {
  readonly mode: ConfigurationOrderMode;
  readonly manual: readonly string[];
}

/**
 * Parse a raw stored payload into the real preference.
 *
 * Returns `null` when the payload is absent, unreadable, another version, of
 * the wrong shape or names an unknown mode (the store then keeps the default
 * `history` mode with an empty manual list). Hydration never writes back.
 */
export function parseConfigurationOrderStorage(raw: unknown): PersistedConfigurationOrder | null {
  if (typeof raw !== 'string' || raw.length === 0 || raw.length > MAX_RAW_LENGTH) return null;
  let parsed: unknown;
  try {
    parsed = JSON.parse(raw);
  } catch {
    return null;
  }
  if (!isRecord(parsed)) return null;
  if (parsed.version !== CONFIGURATION_ORDER_STORAGE_VERSION) return null;
  const storedMode = parsed.mode;
  if (!isConfigurationOrderMode(storedMode)) return null;
  const storedManual = parsed.manual;
  if (!Array.isArray(storedManual)) return null;
  if (storedManual.length > MAX_MANUAL_ENTRIES) return null;
  const names: string[] = [];
  const seen = new Set<string>();
  for (const entry of storedManual) {
    if (typeof entry !== 'string' || entry.length === 0 || entry.length > MAX_NAME_LENGTH) {
      return null;
    }
    if (!seen.has(entry)) {
      seen.add(entry);
      names.push(entry);
    }
  }
  return Object.freeze({ mode: storedMode, manual: Object.freeze(names) });
}

function readStoredOrder(storage: ConfigurationOrderStorage | null): PersistedConfigurationOrder | null {
  if (storage === null) return null;
  try {
    return parseConfigurationOrderStorage(storage.getItem(CONFIGURATION_ORDER_STORAGE_KEY));
  } catch {
    return null;
  }
}

function sameNames(left: readonly string[], right: readonly string[]): boolean {
  if (left.length !== right.length) return false;
  for (let index = 0; index < left.length; index += 1) {
    if (left[index] !== right[index]) return false;
  }
  return true;
}

/** Copy and normalize a caller-supplied manual list (non-empty strings, first wins). */
function normalizeManualOrder(names: readonly string[]): string[] {
  const result: string[] = [];
  const seen = new Set<string>();
  for (const name of names) {
    if (typeof name !== 'string' || name.length === 0 || name.length > MAX_NAME_LENGTH) continue;
    if (seen.has(name)) continue;
    seen.add(name);
    result.push(name);
  }
  return result;
}

/** Serialize only the version, the mode and the manual name list. */
function serializeOrder(mode: ConfigurationOrderMode, manual: readonly string[]): string {
  return JSON.stringify({
    version: CONFIGURATION_ORDER_STORAGE_VERSION,
    mode,
    manual: [...manual],
  });
}

function persistOrder(mode: ConfigurationOrderMode, manual: readonly string[]): void {
  const storage = activeStorage();
  if (storage === null) return;
  try {
    storage.setItem(CONFIGURATION_ORDER_STORAGE_KEY, serializeOrder(mode, manual));
  } catch {
    // Quota/private mode: keep the in-memory state, skip persistence.
  }
}

function clearPersisted(): void {
  const storage = activeStorage();
  if (storage === null) return;
  try {
    storage.removeItem(CONFIGURATION_ORDER_STORAGE_KEY);
  } catch {
    // A refused clear leaves the entry; the session keeps its default state.
  }
}

function publish(mode: ConfigurationOrderMode, manual: readonly string[]): void {
  const frozenManual = Object.isFrozen(manual) ? manual : Object.freeze([...manual]);
  snapshot = Object.freeze({ mode, manual: frozenManual });
  for (const listener of [...LISTENERS]) listener();
}

/**
 * Load the persisted preference into the published snapshot.
 *
 * Called once at module load; exported as the test seam for simulating a
 * restart with a stored preference. An absent or invalid value falls back to
 * the default `history` mode with no manual list without writing or removing
 * storage. No listener is notified (hydration is not a user change).
 */
export function hydrateConfigurationOrder(): void {
  const stored = readStoredOrder(activeStorage());
  const mode = stored === null ? DEFAULT_SNAPSHOT.mode : stored.mode;
  const manual = stored === null ? EMPTY_MANUAL : stored.manual;
  if (mode === snapshot.mode && sameNames(manual, snapshot.manual)) return;
  snapshot = Object.freeze({ mode, manual });
}

/** The current preference (referentially stable until something changes). */
export function configurationOrderSnapshot(): ConfigurationOrderSnapshot {
  return snapshot;
}

/** Subscribe to preference changes; returns the unsubscribe function. */
export function subscribeConfigurationOrder(listener: () => void): () => void {
  LISTENERS.add(listener);
  return () => { LISTENERS.delete(listener); };
}

/**
 * Select one Tree Order mode.
 *
 * An unknown mode id is ignored. Selecting the already-active mode is a no-op
 * so subscribers are not woken needlessly and storage is not written again. A
 * real change writes the single versioned entry and then notifies subscribers;
 * a blocked or full storage keeps the in-memory change.
 */
export function setConfigurationOrderMode(mode: ConfigurationOrderMode): void {
  if (!isConfigurationOrderMode(mode)) return;
  if (mode === snapshot.mode) return;
  persistOrder(mode, snapshot.manual);
  publish(mode, snapshot.manual);
}

/**
 * Replace the manual name order.
 *
 * Empty and duplicate names are dropped (the first occurrence wins). A list
 * equal to the current one is a no-op; otherwise the single versioned entry is
 * written and subscribers are notified.
 */
export function setConfigurationManualOrder(names: readonly string[]): void {
  const manual = normalizeManualOrder(names);
  if (sameNames(manual, snapshot.manual)) return;
  const frozenManual = Object.freeze(manual);
  persistOrder(snapshot.mode, frozenManual);
  publish(snapshot.mode, frozenManual);
}

/**
 * Restore the default mode and empty manual list and remove the stored entry.
 *
 * Clearing happens even when the session is already at the default (stale
 * entries are removed); listeners are notified only when the state changed.
 */
export function resetConfigurationOrder(): void {
  clearPersisted();
  if (snapshot.mode === DEFAULT_SNAPSHOT.mode && snapshot.manual.length === 0) return;
  snapshot = DEFAULT_SNAPSHOT;
  for (const listener of [...LISTENERS]) listener();
}

/**
 * Test hook: point the store at an injected storage and forget the cached
 * snapshot. `undefined` returns to the host storage; `null` disables
 * persistence for the session.
 */
export function setConfigurationOrderStorageForTests(
  storage: ConfigurationOrderStorage | null | undefined,
): void {
  storageOverride = storage;
  snapshot = DEFAULT_SNAPSHOT;
  hydrateConfigurationOrder();
}

/** Test hook: re-read the active storage as a fresh launch would (no notification). */
export function reloadConfigurationOrderForTests(): void {
  snapshot = DEFAULT_SNAPSHOT;
  hydrateConfigurationOrder();
}

hydrateConfigurationOrder();
