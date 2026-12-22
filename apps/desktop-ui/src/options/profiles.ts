// Options > Profiles model: the strict view parser, action JSON builders, the
// right-hand action enablement table and the write/read-back flow.
//
// The host owns the profiles preference (root `profiles`) and the restricted
// settings snapshots; the UI only sees the current name and the entry
// summaries. A missing or malformed view is `null` — never a fabricated profile
// name — and every real action writes one JSON-text action through
// `cad_set_setting`, then waits for a re-read that confirms the expected view.
// Export/Import are not implemented: they are never built and never called.

import type { Translator } from '../i18n.ts';
import { PENDING_UNAVAILABLE_KEY } from './options-pending.ts';
import type { Invoke, SettingsSnapshot } from './options-draft.ts';
import { readSettings, writeSetting } from './options.ts';

/** The one settings key (and root preference leaf) of the profiles model. */
export const PROFILES_SETTING_KEY = 'profiles';
export const PROFILES_MAX_ENTRIES = 32;
export const PROFILE_NAME_MAX_CHARS = 64;
export const PROFILE_DESCRIPTION_MAX_CHARS = 256;

/** Stable refusal codes mapped to catalog copy by `profilesErrorText`. */
export const PROFILES_ERROR = Object.freeze({
  invalidAction: 'profiles.invalid_action',
  notFound: 'profiles.not_found',
  duplicateName: 'profiles.duplicate_name',
  nameInvalid: 'profiles.name_invalid',
  descriptionInvalid: 'profiles.description_invalid',
  cannotDeleteCurrent: 'profiles.cannot_delete_current',
  lastProfile: 'profiles.last_profile',
  invalidSettings: 'profiles.invalid_settings',
  notVisible: 'profiles.not_visible',
});

/** One profile summary from `cad_settings.profiles`. */
export interface ProfileSummary {
  readonly name: string;
  readonly description: string;
}

/** The strict view projection: current profile name and entry summaries. */
export interface ProfilesView {
  readonly current: string;
  readonly entries: readonly ProfileSummary[];
}

const CONTROL_CHARS = /[\u0000-\u001f\u007f-\u009f]/;

/**
 * Trim and validate one profile name. `null` means invalid: empty, over 64
 * characters, or carrying a control character.
 */
export function normalizeProfileName(raw: unknown): string | null {
  if (typeof raw !== 'string') return null;
  const trimmed = raw.trim();
  if (trimmed.length === 0) return null;
  if ([...trimmed].length > PROFILE_NAME_MAX_CHARS) return null;
  if (CONTROL_CHARS.test(trimmed)) return null;
  return trimmed;
}

/** Validate a name input; returns the stable refusal code or `null`. */
export function validateProfileName(raw: unknown): string | null {
  return normalizeProfileName(raw) === null ? PROFILES_ERROR.nameInvalid : null;
}

/** Validate a description input; returns the stable refusal code or `null`. */
export function validateProfileDescription(raw: unknown): string | null {
  if (typeof raw !== 'string') return PROFILES_ERROR.descriptionInvalid;
  return [...raw].length > PROFILE_DESCRIPTION_MAX_CHARS
    ? PROFILES_ERROR.descriptionInvalid
    : null;
}

/**
 * Parse one `profiles` view strictly.
 *
 * The exact shape is `{ current, entries: [{ name, description }] }` with
 * 1..=32 unique names (case-insensitive), canonical trimmed names, a bounded
 * description and a `current` that names one entry. Anything else is `null`.
 */
export function parseProfilesView(value: unknown): ProfilesView | null {
  if (!value || typeof value !== 'object' || Array.isArray(value)) return null;
  const record = value as Record<string, unknown>;
  if (Object.keys(record).some(key => key !== 'current' && key !== 'entries')) return null;
  const current = record.current;
  if (typeof current !== 'string' || normalizeProfileName(current) !== current) return null;
  const rawEntries = record.entries;
  if (!Array.isArray(rawEntries) || rawEntries.length === 0 || rawEntries.length > PROFILES_MAX_ENTRIES) {
    return null;
  }
  const entries: ProfileSummary[] = [];
  const seen = new Set<string>();
  for (const item of rawEntries) {
    if (!item || typeof item !== 'object' || Array.isArray(item)) return null;
    const entry = item as Record<string, unknown>;
    if (Object.keys(entry).some(key => key !== 'name' && key !== 'description')) return null;
    const name = entry.name;
    const description = entry.description;
    if (typeof name !== 'string' || normalizeProfileName(name) !== name) return null;
    if (typeof description !== 'string' || validateProfileDescription(description) !== null) return null;
    const folded = name.toLowerCase();
    if (seen.has(folded)) return null;
    seen.add(folded);
    entries.push(Object.freeze({ name, description }));
  }
  if (!entries.some(entry => entry.name === current)) return null;
  return Object.freeze({ current, entries: Object.freeze(entries) });
}

/** Read the profiles view from a `cad_settings` snapshot (strict, `null` when absent). */
export function profilesViewFromSettings(
  settings: SettingsSnapshot | null | undefined,
): ProfilesView | null {
  return parseProfilesView(settings?.[PROFILES_SETTING_KEY]);
}

/** Whether two names are the same profile (the host's uniqueness is case-insensitive). */
export function sameProfileName(left: string, right: string): boolean {
  return left.toLowerCase() === right.toLowerCase();
}

/** One real host action payload. Export/Import are deliberately absent. */
export type ProfilesAction =
  | { readonly action: 'setCurrent'; readonly name: string }
  | { readonly action: 'add'; readonly name: string; readonly description: string }
  | { readonly action: 'rename'; readonly name: string; readonly newName: string; readonly description: string }
  | { readonly action: 'delete'; readonly name: string }
  | { readonly action: 'reset'; readonly name: string };

export type ProfilesActionId =
  | 'set_current'
  | 'add_to_list'
  | 'rename'
  | 'delete'
  | 'export'
  | 'import'
  | 'reset';

/** One right-hand action button, in the official order. */
export interface ProfilesActionDescriptor {
  readonly id: ProfilesActionId;
  readonly labelKey: string;
}

export const PROFILES_ACTIONS: readonly ProfilesActionDescriptor[] = Object.freeze([
  Object.freeze({ id: 'set_current', labelKey: 'options.profiles.action.set_current' }),
  Object.freeze({ id: 'add_to_list', labelKey: 'options.profiles.action.add_to_list' }),
  Object.freeze({ id: 'rename', labelKey: 'options.profiles.action.rename' }),
  Object.freeze({ id: 'delete', labelKey: 'options.profiles.action.delete' }),
  Object.freeze({ id: 'export', labelKey: 'options.profiles.action.export' }),
  Object.freeze({ id: 'import', labelKey: 'options.profiles.action.import' }),
  Object.freeze({ id: 'reset', labelKey: 'options.profiles.action.reset' }),
]);

export function setCurrentAction(name: string): ProfilesAction {
  return { action: 'setCurrent', name };
}

export function addProfileAction(name: string, description: string): ProfilesAction {
  return { action: 'add', name, description };
}

export function renameProfileAction(name: string, newName: string, description: string): ProfilesAction {
  return { action: 'rename', name, newName, description };
}

export function deleteProfileAction(name: string): ProfilesAction {
  return { action: 'delete', name };
}

export function resetProfileAction(name: string): ProfilesAction {
  return { action: 'reset', name };
}

/** The exact JSON text sent to `cad_set_setting` for one action. */
export function profilesActionPayload(action: ProfilesAction): string {
  return JSON.stringify(action);
}

/** Enabled state of the five real actions (Export/Import are always disabled). */
export interface ProfilesActionState {
  readonly setCurrent: boolean;
  readonly add: boolean;
  readonly rename: boolean;
  readonly delete: boolean;
  readonly reset: boolean;
}

export function profilesActionState(
  view: ProfilesView | null,
  selectedName: string | null,
  dirty: boolean,
  busy: boolean,
): ProfilesActionState {
  const selected = view !== null && selectedName !== null
    ? view.entries.find(entry => entry.name === selectedName) ?? null
    : null;
  const actionable = view !== null && !dirty && !busy;
  const isCurrent = selected !== null && view !== null && selected.name === view.current;
  const last = view !== null && view.entries.length <= 1;
  return Object.freeze({
    setCurrent: actionable && selected !== null && !isCurrent,
    add: actionable,
    rename: actionable && selected !== null,
    delete: actionable && selected !== null && !isCurrent && !last,
    reset: actionable && selected !== null,
  });
}

/** Whether one action id is enabled by the current state. */
export function profilesActionEnabled(id: ProfilesActionId, state: ProfilesActionState): boolean {
  switch (id) {
    case 'set_current': return state.setCurrent;
    case 'add_to_list': return state.add;
    case 'rename': return state.rename;
    case 'delete': return state.delete;
    case 'reset': return state.reset;
    default: return false;
  }
}

/**
 * The short neutral reason a disabled action carries (a catalog key), or `null`
 * when the action is enabled. Export/Import always carry their own reason.
 */
export function profileActionReason(
  id: ProfilesActionId,
  view: ProfilesView | null,
  selectedName: string | null,
  dirty: boolean,
  busy: boolean,
): string | null {
  if (id === 'export') return 'options.profiles.reason.export_unavailable';
  if (id === 'import') return 'options.profiles.reason.import_unavailable';
  const state = profilesActionState(view, selectedName, dirty, busy);
  if (profilesActionEnabled(id, state)) return null;
  if (busy) return 'options.profiles.reason.busy';
  if (dirty) return 'options.profiles.reason.dirty';
  if (view === null) return PENDING_UNAVAILABLE_KEY;
  if (selectedName === null || !view.entries.some(entry => entry.name === selectedName)) {
    return 'options.profiles.reason.no_selection';
  }
  if (id === 'delete') {
    if (view.entries.length <= 1) return 'options.profiles.reason.last_profile';
    if (selectedName === view.current) return 'options.profiles.reason.cannot_delete_current';
  }
  if (id === 'set_current') return 'options.profiles.reason.already_current';
  return PENDING_UNAVAILABLE_KEY;
}

/** The catalog key of an action label by id. */
export function profilesActionLabelKey(id: ProfilesActionId): string {
  const descriptor = PROFILES_ACTIONS.find(action => action.id === id);
  return descriptor ? descriptor.labelKey : '';
}

/** The view predicate one action must confirm through a fresh `cad_settings` read. */
export function profilesActionMatch(action: ProfilesAction): (view: ProfilesView) => boolean {
  if (action.action === 'setCurrent') {
    return view => sameProfileName(view.current, action.name);
  }
  if (action.action === 'add') {
    return view => view.entries.some(entry =>
      sameProfileName(entry.name, action.name) && entry.description === action.description);
  }
  if (action.action === 'rename') {
    return view => view.entries.some(entry =>
      sameProfileName(entry.name, action.newName) && entry.description === action.description);
  }
  if (action.action === 'delete') {
    return view => !view.entries.some(entry => sameProfileName(entry.name, action.name));
  }
  return view => view.entries.some(entry => sameProfileName(entry.name, action.name));
}

/** Injectable settle options (the same shape as `settleSettings`). */
export interface ProfilesSettleOptions {
  readonly attempts?: number;
  readonly delayMs?: number;
  readonly sleep?: (ms: number) => Promise<void>;
}

const defaultSleep = (ms: number): Promise<void> =>
  new Promise(resolve => { setTimeout(resolve, ms); });

/** The settled answer after one whole-view write. */
export type ProfilesSettleResult =
  | { readonly kind: 'ok'; readonly settings: SettingsSnapshot; readonly view: ProfilesView }
  | { readonly kind: 'stale'; readonly settings: SettingsSnapshot | null };

/**
 * Re-read through `refresh` until the expected view is visible.
 *
 * `refresh` is the dialog's re-read of `cad_settings` (it updates the dialog's
 * settings/draft). A missing view never counts as a match; the budget ending
 * returns `stale` so the caller reports failure instead of claiming success.
 */
export async function settleProfilesView(
  refresh: () => Promise<SettingsSnapshot | null>,
  match: (view: ProfilesView) => boolean,
  { attempts = 12, delayMs = 100, sleep = defaultSleep }: ProfilesSettleOptions = {},
): Promise<ProfilesSettleResult> {
  const rounds = Math.max(1, attempts);
  let last: SettingsSnapshot | null = null;
  for (let round = 0; round < rounds; round += 1) {
    if (round > 0) await sleep(delayMs);
    const settings = await refresh();
    if (settings === null) continue;
    last = settings;
    const view = profilesViewFromSettings(settings);
    if (view && match(view)) return { kind: 'ok', settings, view };
  }
  return { kind: 'stale', settings: last };
}

/** The fate of one profiles action. */
export type ProfilesWriteResult =
  | { readonly kind: 'ok'; readonly settings: SettingsSnapshot; readonly view: ProfilesView }
  | { readonly kind: 'failed'; readonly code: string };

function failureCode(code: string, readHostError?: () => string | null): string {
  const host = readHostError ? readHostError() : null;
  if (typeof host === 'string' && host.trim().startsWith('profiles.')) return host.trim();
  return code.trim().replace(/^Error:\s*/, '');
}

/**
 * Write one action, then wait for a re-read that confirms it. A refusal or a
 * stale read-back re-reads the real host state once (so a partial `setCurrent`
 * application is shown honestly) and returns the host's error text/code; the
 * caller keeps showing the previous list and this error.
 */
export async function applyProfilesAction(
  invoke: Invoke,
  action: ProfilesAction,
  refresh: () => Promise<SettingsSnapshot | null>,
  options: ProfilesSettleOptions & { readonly readHostError?: () => string | null } = {},
): Promise<ProfilesWriteResult> {
  const written = await writeSetting(
    invoke,
    PROFILES_SETTING_KEY,
    profilesActionPayload(action),
  );
  if (written.kind !== 'accepted') {
    await refresh();
    return { kind: 'failed', code: failureCode(written.code, options.readHostError) };
  }
  const settled = await settleProfilesView(refresh, profilesActionMatch(action), options);
  if (settled.kind === 'ok') {
    return { kind: 'ok', settings: settled.settings, view: settled.view };
  }
  await refresh();
  return { kind: 'failed', code: failureCode(PROFILES_ERROR.notVisible, options.readHostError) };
}

/** A plain `cad_settings` read used by callers that only need the latest snapshot. */
export async function readProfilesSnapshot(invoke: Invoke): Promise<SettingsSnapshot | null> {
  const read = await readSettings(invoke);
  return read.kind === 'ok' ? read.settings : null;
}

/**
 * The visible message for a profiles error code.
 *
 * Known `profiles.*` codes map to catalog copy; any other host refusal is shown
 * verbatim (the real error text), never swallowed into a success sentence.
 */
export function profilesErrorText(code: string, t: Translator): string {
  const lookup = code.startsWith('profiles.')
    ? `options.profiles.error.${code.slice('profiles.'.length)}`
    : `options.error.${code}`;
  const text = t(lookup);
  return text === lookup ? code : text;
}
