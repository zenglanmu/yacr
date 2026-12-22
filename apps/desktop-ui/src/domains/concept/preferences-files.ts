// Pure path-list helpers for the Preferences Files page.
//
// The page edits the real root preference `supportFileSearchPaths` as one
// ordered list. A list that the host does not report, or reports in a malformed
// shape, stays unavailable (`null`) so the page never invents an empty list and
// never writes a value the user did not edit. Adding a path trims and validates
// it through the shared Files helper and refuses duplicates; removing and
// moving keep the search order the user chose.
import type { Translator } from '../../i18n.ts';
import type { SettingsSnapshot } from '../../options/options-draft.ts';
import {
  FILES_INVALID_PATH,
  SUPPORT_FILE_SEARCH_PATHS_KEY,
  normalizeSupportPath,
  supportPathsErrorText,
} from '../../options/options-files.ts';

/** Refusal code for a folder that is already in the list. */
export const SUPPORT_PATH_DUPLICATE = 'support_paths.duplicate';

/** The result of adding one folder to the staged list. */
export type SupportPathAddResult =
  | { readonly ok: true; readonly paths: string[] }
  | { readonly ok: false; readonly code: string };

/**
 * Read the real path list, keeping unavailability distinct from an empty list.
 *
 * Absent, non-array and malformed snapshots return `null`; a real array with
 * valid entries returns the trimmed sequence in order. An actual `[]` from the
 * host is the documented empty list and stays editable.
 */
export function supportPathsSettingFrom(
  snapshot: SettingsSnapshot | null | undefined,
): string[] | null {
  if (snapshot === null || snapshot === undefined) return null;
  if (!Object.prototype.hasOwnProperty.call(snapshot, SUPPORT_FILE_SEARCH_PATHS_KEY)) return null;
  const value = snapshot[SUPPORT_FILE_SEARCH_PATHS_KEY];
  if (!Array.isArray(value)) return null;
  const paths: string[] = [];
  for (const item of value) {
    const normalized = normalizeSupportPath(item);
    if (normalized === null) return null;
    paths.push(normalized);
  }
  return paths;
}

/** Append one validated folder, refusing empty/invalid values and duplicates. */
export function addConceptSupportPath(
  paths: readonly string[],
  raw: string,
): SupportPathAddResult {
  const normalized = normalizeSupportPath(raw);
  if (normalized === null) return { ok: false, code: FILES_INVALID_PATH };
  if (paths.includes(normalized)) return { ok: false, code: SUPPORT_PATH_DUPLICATE };
  return { ok: true, paths: [...paths, normalized] };
}

/**
 * The localized message for a path refusal. Known client and host codes map to
 * catalog copy; an unrecognized host code is shown verbatim (never hidden).
 */
export function conceptSupportPathsErrorText(code: string, t: Translator): string {
  if (code === SUPPORT_PATH_DUPLICATE) return t('concept.preferences.files.duplicate_path');
  return supportPathsErrorText(code, t);
}
