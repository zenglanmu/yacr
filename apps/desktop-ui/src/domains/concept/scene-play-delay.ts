// Local playback interval shared by the Scenes panel's Play Animation control
// and Model Info > Animation's Scene Delay field.
//
// This is an application-owned preference for this browser profile only: the
// single `localStorage` entry `yacr.concept.scenePlayDelay` remembers how long
// the panel waits between two scene restores. It is not part of the document,
// not a host setting and never crosses the command boundary. Both mounted
// controls subscribe to the same in-memory value below, so an edit in one is
// visible in the other without a reload.
//
// The stored payload is untrusted input. Only the current version with a valid
// millisecond value in the allowed range and step is accepted; anything else
// falls back to the 1.5 second default. A bad stored value is never written
// back, and an unavailable or throwing storage is a silent no-op.
//
// The allowed values are 0.5–5 seconds in 0.5 second steps, stored as integer
// milliseconds so no floating point value reaches the timer.

/** The one storage key holding the local play interval. */
export const SCENE_PLAY_DELAY_STORAGE_KEY = 'yacr.concept.scenePlayDelay';

/** Bump when the stored shape changes incompatibly. */
export const SCENE_PLAY_DELAY_STORAGE_VERSION = 1;

/** The default wait between two scene restores: 1.5 seconds. */
export const DEFAULT_SCENE_PLAY_DELAY_MS = 1500;

/** The shortest allowed wait: 0.5 seconds. */
export const MIN_SCENE_PLAY_DELAY_MS = 500;

/** The longest allowed wait: 5 seconds. */
export const MAX_SCENE_PLAY_DELAY_MS = 5000;

/** The input and storage step: 0.5 seconds. */
export const SCENE_PLAY_DELAY_STEP_MS = 500;

/** Refuse absurdly large stored payloads instead of parsing them. */
const MAX_RAW_LENGTH = 256;

/** A storage slice (a real `Storage` fits; tests inject fakes). */
export interface ScenePlayDelayStorage {
  getItem(key: string): string | null;
  setItem(key: string, value: string): void;
  removeItem?(key: string): void;
}

/** `undefined` = use the host storage; `null` = disabled; object = injected. */
let injectedStorage: ScenePlayDelayStorage | null | undefined;

/** Test hook: replace the storage with a fake (or `null` to disable it). */
export function setScenePlayDelayStorageForTests(storage: ScenePlayDelayStorage | null): void {
  injectedStorage = storage;
  cachedDelayMs = null;
}

/** Test hook: go back to resolving the host `localStorage`. */
export function resetScenePlayDelayStorageForTests(): void {
  injectedStorage = undefined;
  cachedDelayMs = null;
}

function resolveStorage(): ScenePlayDelayStorage | null {
  if (injectedStorage !== undefined) return injectedStorage;
  try {
    if (typeof localStorage === 'undefined') return null;
    return localStorage;
  } catch {
    // A host that blocks storage access simply has no persisted preference.
    return null;
  }
}

/** Whether a value is a real integer millisecond delay in range and on step. */
export function isValidScenePlayDelayMs(value: unknown): value is number {
  return typeof value === 'number'
    && Number.isFinite(value)
    && Number.isInteger(value)
    && value >= MIN_SCENE_PLAY_DELAY_MS
    && value <= MAX_SCENE_PLAY_DELAY_MS
    && (value - MIN_SCENE_PLAY_DELAY_MS) % SCENE_PLAY_DELAY_STEP_MS === 0;
}

/**
 * Snap any finite number to the nearest allowed delay; non-finite input is the
 * default. This is for repairing a caller's value, never for stored input.
 */
export function clampScenePlayDelayMs(value: number): number {
  if (!Number.isFinite(value)) return DEFAULT_SCENE_PLAY_DELAY_MS;
  const clamped = Math.min(MAX_SCENE_PLAY_DELAY_MS, Math.max(MIN_SCENE_PLAY_DELAY_MS, value));
  const steps = Math.round(
    (clamped - MIN_SCENE_PLAY_DELAY_MS) / SCENE_PLAY_DELAY_STEP_MS,
  );
  const snapped = MIN_SCENE_PLAY_DELAY_MS + steps * SCENE_PLAY_DELAY_STEP_MS;
  return Math.min(MAX_SCENE_PLAY_DELAY_MS, Math.max(MIN_SCENE_PLAY_DELAY_MS, snapped));
}

/** The timeout to arm for the next playback frame; invalid input uses default. */
export function scenePlayDelayTimeoutMs(delayMs: unknown): number {
  return isValidScenePlayDelayMs(delayMs) ? delayMs : DEFAULT_SCENE_PLAY_DELAY_MS;
}

/** Milliseconds to whole seconds, for display and tests. */
export function scenePlayDelaySeconds(ms: number): number {
  return ms / 1000;
}

/** Seconds to integer milliseconds, rounded to the nearest millisecond. */
export function scenePlayDelayMsFromSeconds(seconds: number): number {
  return Math.round(seconds * 1000);
}

/** The input text for a delay: `1.5`, `0.5`, `2`; invalid input shows default. */
export function formatScenePlayDelaySeconds(ms: number): string {
  const valid = isValidScenePlayDelayMs(ms) ? ms : DEFAULT_SCENE_PLAY_DELAY_MS;
  return String(valid / 1000);
}

/** Why a typed interval was refused before anything was stored. */
export type ScenePlayDelayProblem = 'empty' | 'number' | 'range' | 'step';

/** One typed interval parse: a real millisecond delay or a neutral reason. */
export type ScenePlayDelayParse =
  | { readonly ok: true; readonly delayMs: number }
  | { readonly ok: false; readonly problem: ScenePlayDelayProblem };

const INPUT_NUMBER = /^(?:\d+(?:\.\d+)?|\.\d+)$/;

/**
 * Parse the editable seconds field.
 *
 * Empty, non-numeric, out-of-range and off-step drafts are refused with their
 * own reason; nothing is clamped or guessed. A valid draft becomes an integer
 * millisecond delay the timer can use directly.
 */
export function parseScenePlayDelayInput(raw: string): ScenePlayDelayParse {
  const text = raw.trim();
  if (text === '') return { ok: false, problem: 'empty' };
  if (!INPUT_NUMBER.test(text)) return { ok: false, problem: 'number' };
  const seconds = Number(text);
  const delayMs = scenePlayDelayMsFromSeconds(seconds);
  if (!Number.isFinite(delayMs)) return { ok: false, problem: 'number' };
  if (delayMs < MIN_SCENE_PLAY_DELAY_MS || delayMs > MAX_SCENE_PLAY_DELAY_MS) {
    return { ok: false, problem: 'range' };
  }
  if (!isValidScenePlayDelayMs(delayMs)) return { ok: false, problem: 'step' };
  return { ok: true, delayMs };
}

/** Serialize a valid millisecond delay into the versioned payload. */
export function serializeScenePlayDelayMs(delayMs: number): string {
  return JSON.stringify({
    version: SCENE_PLAY_DELAY_STORAGE_VERSION,
    delayMs,
  });
}

/**
 * Parse a stored payload back into a real millisecond delay.
 *
 * Anything unreadable, oversized, of another version, or carrying a value not
 * in range/on step is the default 1.5 seconds. Extra fields are ignored.
 */
export function parseStoredScenePlayDelayMs(raw: unknown): number {
  if (typeof raw !== 'string' || raw.length === 0 || raw.length > MAX_RAW_LENGTH) {
    return DEFAULT_SCENE_PLAY_DELAY_MS;
  }
  let parsed: unknown;
  try {
    parsed = JSON.parse(raw);
  } catch {
    return DEFAULT_SCENE_PLAY_DELAY_MS;
  }
  if (typeof parsed !== 'object' || parsed === null || Array.isArray(parsed)) {
    return DEFAULT_SCENE_PLAY_DELAY_MS;
  }
  const record = parsed as Record<string, unknown>;
  if (record.version !== SCENE_PLAY_DELAY_STORAGE_VERSION) {
    return DEFAULT_SCENE_PLAY_DELAY_MS;
  }
  const delayMs = record.delayMs;
  return isValidScenePlayDelayMs(delayMs) ? delayMs : DEFAULT_SCENE_PLAY_DELAY_MS;
}

/** Read and validate the persisted delay (never throws; missing storage = default). */
export function readStoredScenePlayDelayMs(
  storage: ScenePlayDelayStorage | null = resolveStorage(),
): number {
  if (storage === null) return DEFAULT_SCENE_PLAY_DELAY_MS;
  try {
    return parseStoredScenePlayDelayMs(storage.getItem(SCENE_PLAY_DELAY_STORAGE_KEY));
  } catch {
    return DEFAULT_SCENE_PLAY_DELAY_MS;
  }
}

/**
 * Persist one valid delay; `false` when the value is invalid or storage is
 * unavailable or refused the write. An invalid value is never written back.
 */
export function writeStoredScenePlayDelayMs(
  delayMs: unknown,
  storage: ScenePlayDelayStorage | null = resolveStorage(),
): boolean {
  if (!isValidScenePlayDelayMs(delayMs) || storage === null) return false;
  try {
    storage.setItem(
      SCENE_PLAY_DELAY_STORAGE_KEY,
      serializeScenePlayDelayMs(delayMs),
    );
    return true;
  } catch {
    return false;
  }
}

/** Listeners of the shared in-memory delay (one per mounted control). */
type ScenePlayDelayListener = () => void;

const scenePlayDelayListeners = new Set<ScenePlayDelayListener>();

/**
 * The last valid delay handed to or read for the shared store. `null` means
 * the first read has not happened yet; it is filled lazily from storage.
 */
let cachedDelayMs: number | null = null;

function currentScenePlayDelayMs(): number {
  if (cachedDelayMs === null) {
    cachedDelayMs = readStoredScenePlayDelayMs(resolveStorage());
  }
  return cachedDelayMs;
}

function notifyScenePlayDelay(): void {
  for (const listener of [...scenePlayDelayListeners]) listener();
}

/** The current valid local delay shared by every mounted control. */
export function getScenePlayDelayMs(): number {
  return currentScenePlayDelayMs();
}

/**
 * Subscribe to changes of the shared local delay; every mounted control uses
 * this so an edit in one surface reaches the other immediately.
 */
export function subscribeScenePlayDelay(listener: ScenePlayDelayListener): () => void {
  scenePlayDelayListeners.add(listener);
  return () => {
    scenePlayDelayListeners.delete(listener);
  };
}

/**
 * Apply one valid local delay: update the shared value, notify every
 * subscriber and then persist it through the versioned storage helper.
 *
 * Invalid input changes nothing, notifies nobody and writes nothing. A storage
 * failure leaves the in-memory value in effect and is a silent no-op for the
 * persisted copy, matching a direct `writeStoredScenePlayDelayMs` call.
 */
export function setScenePlayDelayMs(delayMs: unknown): boolean {
  if (!isValidScenePlayDelayMs(delayMs)) return false;
  const previous = currentScenePlayDelayMs();
  cachedDelayMs = delayMs;
  if (previous !== delayMs) notifyScenePlayDelay();
  writeStoredScenePlayDelayMs(delayMs);
  return true;
}

/** Test hook: forget the cached value and every subscriber. */
export function resetScenePlayDelayStoreForTests(): void {
  cachedDelayMs = null;
  scenePlayDelayListeners.clear();
}
