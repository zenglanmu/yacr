// Options > Files model: the official 28-category tree order, the right-hand
// action rules, and the real Support File Search Path list.
//
// Only Support File Search Path is editable: its rows are the paths the host
// persisted under the root `supportFileSearchPaths` preference (empty by
// default; no product default folders are ever fabricated). Every other
// category is a selectable neutral "unavailable" item and shows no fake paths.
// A path edit is written as one whole ordered list and confirmed by re-reading
// `cad_settings`; a refusal keeps the previous list and reports the real error.

import type { Translator } from '../i18n.ts';
import type { Invoke, SettingsSnapshot } from './options-draft.ts';
import { readSettings } from './options.ts';

/** The one settings key (and root preference leaf) of the path list. */
export const SUPPORT_FILE_SEARCH_PATHS_KEY = 'supportFileSearchPaths';
/** The one editable tree category. */
export const SUPPORT_FILE_SEARCH_PATH_CATEGORY = 'support_file_search_path';

/** Client-side refusal codes mapped to catalog copy by `supportPathsErrorText`. */
export const FILES_INVALID_PATH = 'files.invalid_path';
export const FILES_NOT_VISIBLE = 'files.not_visible';

/** One official top-level Files category. */
export interface FilesCategory {
  readonly id: string;
  readonly labelKey: string;
}

// The official Files categories, in the official Help order. Leaf categories
// reuse the existing official field labels; the seven categories with official
// child options reuse their existing group labels. No sub-option rows are
// exposed: selecting any category other than Support File Search Path shows
// the neutral unavailable state instead of fabricated paths.
export const FILES_CATEGORIES: readonly FilesCategory[] = Object.freeze([
  Object.freeze({ id: SUPPORT_FILE_SEARCH_PATH_CATEGORY, labelKey: 'options.pending.files.field.support_file_search_path' }),
  Object.freeze({ id: 'working_support_file_search_path', labelKey: 'options.pending.files.field.working_support_file_search_path' }),
  Object.freeze({ id: 'trusted_locations', labelKey: 'options.pending.files.field.trusted_locations' }),
  Object.freeze({ id: 'device_driver_file_search_path', labelKey: 'options.pending.files.field.device_driver_file_search_path' }),
  Object.freeze({ id: 'project_files_search_path', labelKey: 'options.pending.files.field.project_files_search_path' }),
  Object.freeze({ id: 'customization_files', labelKey: 'options.pending.files.group.customization_files' }),
  Object.freeze({ id: 'help_and_miscellaneous_file_names', labelKey: 'options.pending.files.group.help_and_miscellaneous_file_names' }),
  Object.freeze({ id: 'text_editor_dictionary_and_font_file_names', labelKey: 'options.pending.files.group.text_editor_dictionary_and_font_file_names' }),
  Object.freeze({ id: 'print_file_spooler_and_prolog_section_names', labelKey: 'options.pending.files.group.print_file_spooler_and_prolog_section_names' }),
  Object.freeze({ id: 'printer_support_file_path', labelKey: 'options.pending.files.group.printer_support_file_path' }),
  Object.freeze({ id: 'automatic_save_file_location', labelKey: 'options.pending.files.field.automatic_save_file_location' }),
  Object.freeze({ id: 'color_book_locations', labelKey: 'options.pending.files.field.color_book_locations' }),
  Object.freeze({ id: 'pdf_import_image_location', labelKey: 'options.pending.files.field.pdf_import_image_location' }),
  Object.freeze({ id: 'data_sources_location', labelKey: 'options.pending.files.field.data_sources_location' }),
  Object.freeze({ id: 'template_settings', labelKey: 'options.pending.files.group.template_settings' }),
  Object.freeze({ id: 'blocks_sync_folder_location', labelKey: 'options.pending.files.field.blocks_sync_folder_location' }),
  Object.freeze({ id: 'tool_palettes_file_locations', labelKey: 'options.pending.files.field.tool_palettes_file_locations' }),
  Object.freeze({ id: 'authoring_palette_file_locations', labelKey: 'options.pending.files.field.authoring_palette_file_locations' }),
  Object.freeze({ id: 'log_file_location', labelKey: 'options.pending.files.field.log_file_location' }),
  Object.freeze({ id: 'action_recorder_settings', labelKey: 'options.pending.files.group.action_recorder_settings' }),
  Object.freeze({ id: 'plot_and_publish_log_file_location', labelKey: 'options.pending.files.field.plot_and_publish_log_file_location' }),
  Object.freeze({ id: 'xref_backup_file_location', labelKey: 'options.pending.files.field.xref_backup_file_location' }),
  Object.freeze({ id: 'temporary_drawing_file_location', labelKey: 'options.pending.files.field.temporary_drawing_file_location' }),
  Object.freeze({ id: 'temporary_external_reference_file_location', labelKey: 'options.pending.files.field.temporary_external_reference_file_location' }),
  Object.freeze({ id: 'texture_maps_search_path', labelKey: 'options.pending.files.field.texture_maps_search_path' }),
  Object.freeze({ id: 'web_file_search_path', labelKey: 'options.pending.files.field.web_file_search_path' }),
  Object.freeze({ id: 'dgn_mapping_setups_location', labelKey: 'options.pending.files.field.dgn_mapping_setups_location' }),
  Object.freeze({ id: 'activity_insights_event_location', labelKey: 'options.pending.files.field.activity_insights_event_location' }),
]);

/** One official right-hand action button. */
export interface FilesAction {
  readonly id: 'browse' | 'add' | 'remove' | 'move_up' | 'move_down' | 'set_current';
  readonly labelKey: string;
}

/** The six official action buttons, in the official order. */
export const FILES_ACTIONS: readonly FilesAction[] = Object.freeze([
  Object.freeze({ id: 'browse', labelKey: 'options.pending.files.action.browse' }),
  Object.freeze({ id: 'add', labelKey: 'options.pending.files.action.add' }),
  Object.freeze({ id: 'remove', labelKey: 'options.pending.files.action.remove' }),
  Object.freeze({ id: 'move_up', labelKey: 'options.pending.files.action.move_up' }),
  Object.freeze({ id: 'move_down', labelKey: 'options.pending.files.action.move_down' }),
  Object.freeze({ id: 'set_current', labelKey: 'options.pending.files.action.set_current' }),
]);

/** Which tree row is selected. `pathIndex` is `null` for the category row. */
export interface FilesSelection {
  readonly categoryId: string;
  readonly pathIndex: number | null;
}

/** Whether one action button is enabled for the current selection. */
export interface FilesActionState {
  readonly browse: boolean;
  readonly add: boolean;
  readonly remove: boolean;
  readonly moveUp: boolean;
  readonly moveDown: boolean;
  readonly setCurrent: boolean;
}

/** Whether the category is the one editable path category. */
export function isSupportPathCategory(categoryId: string): boolean {
  return categoryId === SUPPORT_FILE_SEARCH_PATH_CATEGORY;
}

/**
 * The enabled state of the six action buttons.
 *
 * Only Support File Search Path has real actions: Add applies to the category
 * or any of its path rows; Browse (directory picker) applies when a path row is
 * selected and the carrier has a directory picker; Remove and Move Up/Move Down
 * apply to a selected path row (and the moves only when a neighbour exists).
 * Set Current never applies to a path list. Every other category leaves all six
 * disabled so its short neutral reason is shown.
 */
export function filesActionState(
  selection: FilesSelection,
  pathCount: number,
  canPick: boolean,
): FilesActionState {
  const onSupport = isSupportPathCategory(selection.categoryId);
  const index = selection.pathIndex;
  const validPath = onSupport && index !== null && Number.isInteger(index) && index >= 0 && index < pathCount;
  return Object.freeze({
    browse: validPath && canPick,
    add: onSupport,
    remove: validPath,
    moveUp: validPath && index !== null && index > 0,
    moveDown: validPath && index !== null && index < pathCount - 1,
    setCurrent: false,
  });
}

/**
 * Trim and validate one folder path. Surrounding whitespace is dropped; an
 * empty result or any control character (C0, DEL, C1) is refused.
 */
export function normalizeSupportPath(raw: unknown): string | null {
  if (typeof raw !== 'string') return null;
  const trimmed = raw.trim();
  if (trimmed.length === 0) return null;
  if (/[\u0000-\u001f\u007f-\u009f]/.test(trimmed)) return null;
  return trimmed;
}

/** Validate one path, returning the stable refusal code or `null`. */
export function validateSupportPath(raw: unknown): string | null {
  return normalizeSupportPath(raw) === null ? FILES_INVALID_PATH : null;
}

/** The result of one whole-list path operation. */
export type SupportPathListResult =
  | { readonly ok: true; readonly paths: string[] }
  | { readonly ok: false; readonly code: string };

/** Append one validated folder; order is preserved and duplicates stay. */
export function addSupportPath(paths: readonly string[], raw: unknown): SupportPathListResult {
  const normalized = normalizeSupportPath(raw);
  if (normalized === null) return { ok: false, code: FILES_INVALID_PATH };
  return { ok: true, paths: [...paths, normalized] };
}

/** Replace one validated folder at `index`. */
export function replaceSupportPath(
  paths: readonly string[],
  index: number,
  raw: unknown,
): SupportPathListResult {
  if (!Number.isInteger(index) || index < 0 || index >= paths.length) {
    return { ok: false, code: FILES_INVALID_PATH };
  }
  const normalized = normalizeSupportPath(raw);
  if (normalized === null) return { ok: false, code: FILES_INVALID_PATH };
  const next = [...paths];
  next[index] = normalized;
  return { ok: true, paths: next };
}

/** Remove one folder; an out-of-range index leaves the list unchanged. */
export function removeSupportPath(paths: readonly string[], index: number): string[] {
  if (!Number.isInteger(index) || index < 0 || index >= paths.length) return [...paths];
  return paths.filter((_, position) => position !== index);
}

/** Move one folder one step up; the first entry and bad indices are no-ops. */
export function moveSupportPathUp(paths: readonly string[], index: number): string[] {
  if (!Number.isInteger(index) || index <= 0 || index >= paths.length) return [...paths];
  const next = [...paths];
  const [item] = next.splice(index, 1);
  next.splice(index - 1, 0, item);
  return next;
}

/** Move one folder one step down; the last entry and bad indices are no-ops. */
export function moveSupportPathDown(paths: readonly string[], index: number): string[] {
  if (!Number.isInteger(index) || index < 0 || index >= paths.length - 1) return [...paths];
  const next = [...paths];
  const [item] = next.splice(index, 1);
  next.splice(index + 1, 0, item);
  return next;
}

/** The exact whole-list value sent to `cad_set_setting`. */
export function supportPathsPayload(paths: readonly string[]): string[] {
  return paths.map(path => path.trim());
}

/** Order-sensitive equality (the read-back confirmation compares the whole list). */
export function sameSupportPaths(
  left: readonly string[],
  right: readonly string[],
): boolean {
  return left.length === right.length && left.every((path, index) => path === right[index]);
}

/**
 * Read the host's path list from a `cad_settings` snapshot.
 *
 * Absent (an older host), non-array and malformed values all yield the empty
 * list instead of crashing or inventing a path; valid entries are trimmed.
 */
export function supportPathsFromSettings(
  settings: SettingsSnapshot | null | undefined,
): string[] {
  const value = settings?.[SUPPORT_FILE_SEARCH_PATHS_KEY];
  if (!Array.isArray(value)) return [];
  const paths: string[] = [];
  for (const item of value) {
    const normalized = normalizeSupportPath(item);
    if (normalized === null) return [];
    paths.push(normalized);
  }
  return paths;
}

/**
 * The visible message for a path error code.
 *
 * Client validation codes and known host `settings.*` codes use catalog copy;
 * an unrecognised host refusal is shown verbatim (the real error), never
 * swallowed into a generic success or an invented sentence.
 */
export function supportPathsErrorText(code: string, t: Translator): string {
  const key = code === FILES_INVALID_PATH
    ? 'options.files.error.invalid_path'
    : code === FILES_NOT_VISIBLE
      ? 'options.files.error.not_visible'
      : `options.error.${code}`;
  const text = t(key);
  return text === key ? code : text;
}

/** Injectable settle options (the same shape as `settleSettings`). */
export interface SupportPathsSettleOptions {
  readonly attempts?: number;
  readonly delayMs?: number;
  readonly sleep?: (ms: number) => Promise<void>;
}

/** The host's settled answer after one whole-list write. */
export type SupportPathsSettleResult =
  | { readonly kind: 'ok'; readonly settings: SettingsSnapshot }
  | { readonly kind: 'failed'; readonly error: string }
  | { readonly kind: 'stale'; readonly settings: SettingsSnapshot | null };

const defaultSleep = (ms: number): Promise<void> =>
  new Promise(resolve => { setTimeout(resolve, ms); });

/**
 * Re-read `cad_settings` until the stored list equals the expected sequence.
 *
 * Writes are queued to the owner thread, so an immediate read can still be the
 * previous snapshot. Order-sensitive comparison means a reversed list is never
 * mistaken for the written one; the budget ending returns `stale` and the
 * caller keeps the previous list and reports the failure.
 */
export async function settleSupportPaths(
  invoke: Invoke,
  expected: readonly string[],
  { attempts = 12, delayMs = 100, sleep = defaultSleep }: SupportPathsSettleOptions = {},
): Promise<SupportPathsSettleResult> {
  const wanted = supportPathsPayload(expected);
  const rounds = Math.max(1, attempts);
  let last: SettingsSnapshot | null = null;
  for (let round = 0; round < rounds; round += 1) {
    if (round > 0) await sleep(delayMs);
    const read = await readSettings(invoke);
    if (read.kind === 'failed') return { kind: 'failed', error: read.error };
    if (read.kind === 'waiting') continue;
    last = read.settings;
    if (sameSupportPaths(supportPathsFromSettings(read.settings), wanted)) {
      return { kind: 'ok', settings: read.settings };
    }
  }
  return { kind: 'stale', settings: last };
}
