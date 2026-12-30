// The BIM view filters panel's pure model: validation and command construction.
//
// The host owns the document's view-filter store and every refusal; these
// helpers only answer whether the typed filter name and category have a usable
// shape and which command line the panel should dispatch. No DOM, no React, no
// I/O and no local filter store.

/** The name-carrying actions the panel can dispatch besides ADD. */
export type ViewFilterNameAction = 'APPLY' | 'DELETE';

/** Longest filter name the host accepts, in characters. */
export const VIEW_FILTER_NAME_MAX_CHARS = 64;
/** Longest filter category token the host accepts, in characters. */
export const VIEW_FILTER_CATEGORY_MAX_CHARS = 64;
/** The i18n key shown when either input is unusable. */
export const VIEW_FILTER_INVALID_KEY = 'bim.viewfilters.invalid';

const NAME_ACTIONS: readonly ViewFilterNameAction[] = ['APPLY', 'DELETE'];

function hasControlCharacter(value: string): boolean {
  for (let index = 0; index < value.length; index += 1) {
    const code = value.charCodeAt(index);
    if (code < 0x20 || (code >= 0x7f && code <= 0x9f)) return true;
  }
  return false;
}

/**
 * Normalize one filter name: trim the edges, then require 1..=64 characters
 * without control characters (0x00-0x1f, 0x7f-0x9f). Inner spaces and the
 * input's letter case are preserved; ADD carries the name as the joined tokens
 * before the trailing category. A blank or unusable name returns null.
 */
export function normalizedViewFilterName(name: string): string | null {
  const trimmed = name.trim();
  if (trimmed === '') return null;
  if ([...trimmed].length > VIEW_FILTER_NAME_MAX_CHARS) return null;
  if (hasControlCharacter(trimmed)) return null;
  return trimmed;
}

/**
 * Normalize one filter category: trim the edges, then require a single token
 * of 1..=64 characters without control characters (0x00-0x1f, 0x7f-0x9f).
 * The category is the last token of `VIEWFILTER ADD <name> <category>`, so
 * inner whitespace is refused; `*` and the input's letter case are preserved.
 */
export function normalizedViewFilterCategory(category: string): string | null {
  const trimmed = category.trim();
  if (trimmed === '') return null;
  if ([...trimmed].length > VIEW_FILTER_CATEGORY_MAX_CHARS) return null;
  if (hasControlCharacter(trimmed)) return null;
  if (/\s/u.test(trimmed)) return null;
  return trimmed;
}

/**
 * `VIEWFILTER ADD <name> <category>`, or null when either input is unusable.
 *
 * The whole trimmed name is the joined tokens before the category (inner
 * spaces are part of it and no quotes are added). The host still owns the
 * authoritative validation and the refusal sentence.
 */
export function viewFilterAddCommand(name: string, category: string): string | null {
  const normalizedName = normalizedViewFilterName(name);
  const normalizedCategory = normalizedViewFilterCategory(category);
  if (normalizedName === null || normalizedCategory === null) return null;
  return `VIEWFILTER ADD ${normalizedName} ${normalizedCategory}`;
}

/**
 * `VIEWFILTER <action> <name>` for APPLY/DELETE, or null for an unusable name
 * or action. The whole trimmed name is the trailing argument (inner spaces are
 * part of it and no quotes are added). The host still owns the authoritative
 * validation and the refusal sentence.
 */
export function viewFilterNameCommand(
  action: ViewFilterNameAction,
  name: string,
): string | null {
  if (!NAME_ACTIONS.includes(action)) return null;
  const normalized = normalizedViewFilterName(name);
  if (normalized === null) return null;
  return `VIEWFILTER ${action} ${normalized}`;
}

/** `VIEWFILTER CLEAR`. The host owns the visible hidden-set state. */
export function viewFilterClearCommand(): string {
  return 'VIEWFILTER CLEAR';
}

/**
 * `VIEWFILTER LIST`. The panel reads the host's `cad_status.viewFilters`
 * projection instead of dispatching this; it stays here for completeness.
 */
export function viewFilterListCommand(): string {
  return 'VIEWFILTER LIST';
}

/** The i18n key for an unusable filter name, or null when the name is usable. */
export function viewFilterNameError(name: string): string | null {
  return normalizedViewFilterName(name) === null ? VIEW_FILTER_INVALID_KEY : null;
}

/** The i18n key for an unusable category, or null when the category is usable. */
export function viewFilterCategoryError(category: string): string | null {
  return normalizedViewFilterCategory(category) === null
    ? VIEW_FILTER_INVALID_KEY
    : null;
}

/**
 * The i18n key for a pair of unusable inputs, or null when the ADD fields are
 * both usable. APPLY/DELETE gate on the name alone; the panel disables the
 * ADD button when either input fails.
 */
export function viewFilterInputError(name: string, category: string): string | null {
  return viewFilterNameError(name) ?? viewFilterCategoryError(category);
}
