// Options dialog model (pure data + validation, no JSX and no React).
//
// The dialog is a *staged* editor: the host's `cad_settings` snapshot is the
// baseline, every control edits a local draft, and only Apply/OK send the
// difference. This file is the public entry point and owns the two IPCs with
// their boot state. The rest of the contract lives beside it:
//
//   * `options-tables.ts` — the tab/field table (the authoritative list of
//     controls; a tab with no field is dropped instead of rendered empty) and the
//     error codes;
//   * `options-draft.ts` — the lookups, `validateField` / `validateDraft` (a
//     client-side mirror of the host's closed key table, which still rejects) and
//     `dirtyFields` / `applyPayload`, the diff. The payload carries the **write**
//     key, which is not always the read field: the wire field is
//     `crosshairPercent` while `cad_set_setting` expects `crosshairSize`.
//
// Nothing here invents a value. A field the host does not report stays `null`
// (rendered as "not reported"), is never dirty and is never written.

import type { Translator } from '../i18n.ts';
import { OPTIONS_KEYS, SETTINGS_ERROR } from './options-tables.ts';
import type { Invoke, SettingWrite, SettingsSnapshot } from './options-draft.ts';
import {
  fieldById, normalizeValue, optionsErrorView, settingErrorCode,
} from './options-draft.ts';

export type { OptionField } from './unit-fields.ts';
export { MSAA_MODES, MSAA_FIELDS } from './msaa-fields.ts';
export { ORBIT_POLE_MODES, ORBIT_POLE_FIELDS } from './orbit-fields.ts';
export { GPU_FIELDS, fieldVisible } from './gpu-fields.ts';
export { UNIT_TOKENS, UNIT_FIELDS } from './unit-fields.ts';

export type { OptionTab } from './options-tables.ts';
export {
  ACIS_VERSIONS, DXF_VERSIONS, LOCALE_CHOICES, OPTIONS_FIELDS, OPTIONS_KEYS, OPTIONS_TAB_ALIASES,
  OPTIONS_TABS, PLOT_FORMATS, SETTINGS_ERROR, THEME_CHOICES, WGPU_BACKENDS,
} from './options-tables.ts';

export type { OptionsDraft, SettingWrite, SettingsSnapshot } from './options-draft.ts';
export {
  applyPayload, dirtyFields, dirtyTabs, draftFromSettings, fieldById, fieldsForTab, languageChanged,
  normalizeValue, optionsErrorView, optionsTabs, parseIntegerText, parseRealText,
  resolveOptionsTabId, settingErrorCode, tabById, validateDraft, validateField,
} from './options-draft.ts';

/** The value the info line shows when the host reports no name (never a fake one). */
export const OPTIONS_UNSET_VALUE = '\u2014';

/** The IPC that reads the effective `cad_settings` snapshot. */
export const SETTINGS_READ_COMMAND = 'cad_settings';

/** The IPC that admits one typed setting write. */
export const SETTINGS_WRITE_COMMAND = 'cad_set_setting';

/**
 * The host's explicit "no session yet" answer to `cad_settings`.
 *
 * It is a loading state, not a failure: the owner thread mirrors the snapshot
 * after the first tick, so the dialog retries instead of showing an error.
 */
export const SETTINGS_WAITING = 'cad_waiting';

/** The host's answer to one `cad_settings` read. */
export type SettingsRead =
  | { kind: 'ok'; settings: SettingsSnapshot }
  | { kind: 'waiting' }
  | { kind: 'failed'; error: string };

/**
 * Read the effective settings snapshot.
 *
 * `cad_waiting` is the one "not ready yet" answer and is reported as its own
 * state; every other throw is a real failure with its text preserved.
 */
export async function readSettings(invoke: Invoke): Promise<SettingsRead> {
  try {
    const wire = await invoke(SETTINGS_READ_COMMAND);
    if (!wire || typeof wire !== 'object' || Array.isArray(wire)) {
      return { kind: 'failed', error: 'SETTINGS_INVALID_PAYLOAD' };
    }
    return { kind: 'ok', settings: wire as SettingsSnapshot };
  } catch (error) {
    const text = String(error ?? '');
    if (text.includes(SETTINGS_WAITING)) return { kind: 'waiting' };
    return { kind: 'failed', error: text };
  }
}

/** The fate of one `cad_set_setting` call. */
export type SettingWriteResult =
  | { kind: 'accepted' }
  | { kind: 'failed'; code: string };

/**
 * Admit one typed setting write.
 *
 * `{accepted:true}` means queued, not completed; the caller re-reads the
 * snapshot. A refusal is the stable code, so it can be mapped to catalog copy
 * and attached to the field that produced it.
 */
export async function writeSetting(
  invoke: Invoke,
  key: string,
  value: string | boolean | number | string[],
): Promise<SettingWriteResult> {
  try {
    const response = await invoke(SETTINGS_WRITE_COMMAND, { key, value });
    const accepted = Boolean(response) && typeof response === 'object'
      && (response as { accepted?: unknown }).accepted === true;
    if (!accepted) return { kind: 'failed', code: SETTINGS_ERROR.invalidValue };
    return { kind: 'accepted' };
  } catch (error) {
    return { kind: 'failed', code: settingErrorCode(error) };
  }
}

/** The fate of a whole staged payload. */
export type SettingsWriteAllResult =
  | { kind: 'accepted' }
  | { kind: 'failed'; field: string; key: string; code: string };

/** Write the payload in order, stopping at the first refusal. */
export async function writeAll(
  invoke: Invoke,
  entries: readonly SettingWrite[],
): Promise<SettingsWriteAllResult> {
  for (const entry of entries) {
    const result = await writeSetting(invoke, entry.key, entry.value);
    if (result.kind !== 'accepted') {
      return { kind: 'failed', field: entry.field, key: entry.key, code: result.code };
    }
  }
  return { kind: 'accepted' };
}

/** Whether one written entry is visible in a fresh snapshot. */
export function entryVisible(
  settings: SettingsSnapshot | null | undefined,
  entry: SettingWrite,
): boolean {
  const field = fieldById(entry.field);
  if (!field) return true;
  // The language control has no `cad_settings` field; it is never in a payload,
  // so an entry naming it can only read as "not visible".
  if (!('wire' in field)) return normalizeValue(field.id, undefined) === entry.value;
  return normalizeValue(field.id, settings?.[field.wire]) === entry.value;
}

/** The sleep the retry loop uses; injectable so a test never waits. */
export type Sleep = (ms: number) => Promise<void>;

const defaultSleep: Sleep = ms => new Promise(resolve => { setTimeout(resolve, ms); });

/** How hard [`settleSettings`] retries before reporting a stale snapshot. */
export interface SettleOptions {
  readonly attempts?: number;
  readonly delayMs?: number;
  readonly sleep?: Sleep;
}

/** The host's settled answer: the read-back snapshot, or why there is none. */
export type SettingsSettleResult =
  | { kind: 'ok'; settings: SettingsSnapshot }
  | { kind: 'failed'; error: string }
  | { kind: 'stale'; settings: SettingsSnapshot | null };

/**
 * Wait for the queue to drain and return the snapshot the host really has.
 *
 * Writes are admitted onto the owner thread's queue, so an immediate re-read can
 * still be the previous tick's snapshot. Polling compares the normalised values
 * (never a raw string), so canonicalisation cannot look like a lost write. When
 * the budget is spent the result is `stale` with the last snapshot — never a
 * claimed success.
 */
export async function settleSettings(
  invoke: Invoke,
  entries: readonly SettingWrite[] | null | undefined,
  { attempts = 12, delayMs = 100, sleep = defaultSleep }: SettleOptions = {},
): Promise<SettingsSettleResult> {
  const pending = Array.isArray(entries) ? entries : [];
  const rounds = Math.max(1, attempts);
  let last: SettingsSnapshot | null = null;
  for (let round = 0; round < rounds; round += 1) {
    if (round > 0) await sleep(delayMs);
    const read = await readSettings(invoke);
    if (read.kind === 'failed') return { kind: 'failed', error: read.error };
    if (read.kind === 'waiting') continue;
    last = read.settings;
    if (pending.every(entry => entryVisible(read.settings, entry))) {
      return { kind: 'ok', settings: read.settings };
    }
  }
  return { kind: 'stale', settings: last };
}

/**
 * The notice a failed apply shows.
 *
 * A write the owner thread refused for a durable reason (no preference path, a
 * read-only file, a busy engine) is rolled back by the host, so the re-read stays
 * at the old value and [`settleSettings`] reports `stale` — the stable reason
 * lives in `cad_status.error`, not in the snapshot. `readError` is the text of a
 * failed `cad_settings` read, or `null` when the read itself succeeded.
 *
 * The host's refusal wins when it exists (mapped through the same
 * `options.error.<code>` catalog lookup as a write refusal); an invisible write
 * with no host error keeps `options.error.not_visible`. Nothing here ever claims
 * the change was applied.
 */
export function applyFailureView(
  hostError: string | null | undefined,
  readError: string | null | undefined,
  t: Translator,
): { code: string; text: string } {
  if (typeof readError === 'string' && readError.length > 0) {
    return { code: readError, text: t(OPTIONS_KEYS.errorLoad) };
  }
  if (typeof hostError === 'string' && hostError.trim().length > 0) {
    return optionsErrorView(settingErrorCode(hostError), t);
  }
  return {
    code: OPTIONS_KEYS.errorNotVisible,
    text: t(OPTIONS_KEYS.errorNotVisible),
  };
}

/**
 * Whether typed command text is the local `OPTIONS` selector.
 *
 * The Rust router has no such command: the chrome opens the dialog directly and
 * never forwards the text, so nothing is admitted or refused on the host side.
 */
export function isOptionsCommand(text: unknown): boolean {
  return String(text ?? '').trim().toUpperCase() === 'OPTIONS';
}

/**
 * The Options page a shell entry asked for, handed to the next dialog mount.
 *
 * `cad_open_popup` carries no payload for Options (`popupView` drops injected
 * fields on purpose), so a deep link cannot travel on the wire. One module-level
 * slot is enough: the only writer is the same chrome that immediately opens the
 * dialog, and the dialog consumes it exactly once. A plain Options open writes
 * `null` first, so a stale request can never hijack it.
 */
let pendingOptionsTab: string | null = null;

/** Ask the next OptionsDialog mount to start on `id`; `null` clears the request. */
export function requestOptionsTab(id: string | null): void {
  pendingOptionsTab = typeof id === 'string' && id.length > 0 ? id : null;
}

/**
 * Read and clear the pending page. `null` means "no request", and the dialog
 * falls back to its first tab; an id this build does not know also falls back,
 * so a newer entry can never render an empty panel.
 */
export function takeOptionsTab(): string | null {
  const id = pendingOptionsTab;
  pendingOptionsTab = null;
  return id;
}

/** Test seam: forget any pending request (never called by the app). */
export function resetOptionsTabForTests(): void {
  pendingOptionsTab = null;
}
