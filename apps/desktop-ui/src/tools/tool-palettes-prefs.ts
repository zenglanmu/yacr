// Host I/O for the Tool Palettes View Options preference.
//
// Pure model stays in `tools/tool-palettes.ts`; this module owns the two host
// channels and nothing else:
//
//   * `cad_settings` -> the root `toolPalettesView` field, parsed strictly. A
//     snapshot that omits the field is an older host (or a carrier without the
//     preference): the palette keeps its session default, the dialog's OK
//     tooltip says the choice applies to this session, and nothing is written.
//   * `cad_set_setting` with the key `toolPalettesView` and a JSON-text value.
//     `writeSetting` only acknowledges the queue, so a success is reported only
//     after a fresh `cad_settings` read-back shows the exact value; a durable
//     refusal rolls back on the host and either the host error or
//     `settings.not_visible` is returned. Nothing is written to browser storage
//     or the drawing.
import { readSettings, writeSetting } from '../options/options.ts';
import type { Invoke } from '../options/options-draft.ts';
import {
  TOOL_PALETTES_VIEW_SETTING_KEY,
  normalizeViewState,
  parseToolPalettesViewSetting,
  toolPalettesViewEquals,
  toolPalettesViewSettingPayload,
} from './tool-palettes.ts';
import type { ToolPalettesViewState } from './tool-palettes.ts';

/** How many `cad_settings` retries a read or a write confirmation may spend. */
export const TOOL_PALETTES_READ_ATTEMPTS = 12;

/** The delay between those retries, in milliseconds. */
export const TOOL_PALETTES_READ_RETRY_MS = 100;

const defaultSleep = (ms: number): Promise<void> =>
  new Promise<void>(resolve => { setTimeout(resolve, ms); });

/**
 * The host error text without the JavaScript `Error:` wrapper a thrown IPC
 * carries. The dialog shows the host's own reason, not `Error: <reason>`.
 */
export function toolPalettesHostErrorText(error: unknown): string {
  return String(error ?? '').replace(/^Error:\s*/, '');
}

/** Retry knobs shared by the read, the write confirmation and tests. */
export interface ToolPalettesRetryOptions {
  readonly attempts?: number;
  readonly delayMs?: number;
  readonly sleep?: (ms: number) => Promise<void>;
}

/** What one host snapshot says about the view preference. */
export type ToolPalettesViewSnapshotRead =
  | { readonly kind: 'available'; readonly view: ToolPalettesViewState }
  /** The field is absent: an older host or a carrier without the preference. */
  | { readonly kind: 'absent' }
  /** The field is present but not the strict three-field closed-token object. */
  | { readonly kind: 'invalid' };

/** Classify the `toolPalettesView` field of a `cad_settings` snapshot. */
export function readToolPalettesViewFromSnapshot(snapshot: unknown): ToolPalettesViewSnapshotRead {
  if (snapshot === null || typeof snapshot !== 'object' || Array.isArray(snapshot)) {
    return { kind: 'invalid' };
  }
  const record = snapshot as Record<string, unknown>;
  if (!Object.prototype.hasOwnProperty.call(record, TOOL_PALETTES_VIEW_SETTING_KEY)) {
    return { kind: 'absent' };
  }
  const view = parseToolPalettesViewSetting(record[TOOL_PALETTES_VIEW_SETTING_KEY]);
  return view === null ? { kind: 'invalid' } : { kind: 'available', view };
}

/** One read of the preference through the host. */
export type ToolPalettesViewPreferenceRead =
  | ToolPalettesViewSnapshotRead
  | { readonly kind: 'waiting' }
  | { readonly kind: 'failed'; readonly error: string };

/**
 * Read the host preference, retrying while the host answers `cad_waiting`.
 *
 * `attempts` defaults to 1 for a pure single read; the panel asks for a short
 * retry budget because the chrome can open before the first owner tick mirrors
 * `cad_settings`.
 */
export async function readToolPalettesViewPreference(
  invoke: Invoke,
  options: ToolPalettesRetryOptions = {},
): Promise<ToolPalettesViewPreferenceRead> {
  const attempts = Math.max(1, options.attempts ?? 1);
  const delayMs = options.delayMs ?? TOOL_PALETTES_READ_RETRY_MS;
  const sleep = options.sleep ?? defaultSleep;
  for (let round = 0; round < attempts; round += 1) {
    if (round > 0) await sleep(delayMs);
    const read = await readSettings(invoke);
    if (read.kind === 'ok') return readToolPalettesViewFromSnapshot(read.settings);
    if (read.kind === 'failed') {
      return { kind: 'failed', error: toolPalettesHostErrorText(read.error) };
    }
  }
  return { kind: 'waiting' };
}

/** What one OK commit did. */
export type ToolPalettesViewCommit =
  /** The host accepted the write and a read-back shows the exact value. */
  | { readonly kind: 'persisted'; readonly view: ToolPalettesViewState }
  /** The host does not report the preference; only the session mirror changed. */
  | { readonly kind: 'session'; readonly view: ToolPalettesViewState }
  /** Nothing is applied: the dialog stays open and shows this host reason. */
  | { readonly kind: 'failed'; readonly error: string };

/** Extra hooks for a write: where the host's latest `cad_status.error` lives. */
export interface ToolPalettesWriteOptions extends ToolPalettesRetryOptions {
  readonly hostError?: () => string | null | undefined;
}

/**
 * Write the preference and confirm it by read-back.
 *
 * A queue acknowledgement (`{accepted:true}`) is not success: the owner thread
 * validates and persists the value later, and a durable refusal rolls it back.
 * The loop re-reads until the strict value matches; if the budget is spent the
 * failure is the real host error when one is reported, else `settings.not_visible`.
 * The caller applies the store only for the returned `persisted` result.
 */
export async function writeToolPalettesViewPreference(
  invoke: Invoke,
  view: ToolPalettesViewState,
  options: ToolPalettesWriteOptions = {},
): Promise<ToolPalettesViewCommit> {
  const normalized = normalizeViewState(view);
  const written = await writeSetting(
    invoke,
    TOOL_PALETTES_VIEW_SETTING_KEY,
    toolPalettesViewSettingPayload(normalized),
  );
  if (written.kind !== 'accepted') return { kind: 'failed', error: written.code };
  const attempts = Math.max(1, options.attempts ?? TOOL_PALETTES_READ_ATTEMPTS);
  const delayMs = options.delayMs ?? TOOL_PALETTES_READ_RETRY_MS;
  const sleep = options.sleep ?? defaultSleep;
  let readError: string | null = null;
  for (let round = 0; round < attempts; round += 1) {
    if (round > 0) await sleep(delayMs);
    const read = await readSettings(invoke);
    if (read.kind === 'ok') {
      const current = readToolPalettesViewFromSnapshot(read.settings);
      if (current.kind === 'available') {
        if (toolPalettesViewEquals(current.view, normalized)) {
          return { kind: 'persisted', view: normalized };
        }
        continue;
      }
      // The host reported no field (or a malformed one): it cannot confirm the
      // write, so further retries would only repeat the same answer.
      break;
    }
    if (read.kind === 'failed') readError = toolPalettesHostErrorText(read.error);
  }
  const hostError = options.hostError?.();
  if (typeof hostError === 'string' && hostError.trim().length > 0) {
    return { kind: 'failed', error: hostError };
  }
  return { kind: 'failed', error: readError ?? 'settings.not_visible' };
}

/**
 * Handle one View Options OK: when the host reports the preference the value is
 * written and confirmed; when it does not (an older host), nothing is sent to
 * the host and the value applies to this session only — the dialog states that
 * boundary instead of pretending it was saved.
 */
export async function applyToolPalettesViewPreference(
  invoke: Invoke,
  view: ToolPalettesViewState,
  hostPersists: boolean,
  options: ToolPalettesWriteOptions = {},
): Promise<ToolPalettesViewCommit> {
  const normalized = normalizeViewState(view);
  if (!hostPersists) return { kind: 'session', view: normalized };
  return writeToolPalettesViewPreference(invoke, normalized, options);
}

/** The raw error string display used by the dialog (kept for the model tests). */
export function toolPalettesWriteErrorCode(error: string): string {
  const match = error.match(/settings\.[a-z_]+/);
  return match ? match[0] : error;
}
