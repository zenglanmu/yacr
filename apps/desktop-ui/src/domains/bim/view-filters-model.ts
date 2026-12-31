// The BIM view filters panel's pure model: validation, command construction
// and the applied-filter projection comparison.
//
// The host owns the document's view-filter store and every refusal; these
// helpers only answer whether the typed filter name and category have a usable
// shape, which command line the panel should dispatch, and which stored filter
// names the host reports as applied. No DOM, no React, no I/O and no local
// filter store.

/** The name-carrying actions the panel can dispatch besides ADD. */
export type ViewFilterNameAction = 'APPLY' | 'DELETE';

/** Longest filter name the host accepts, in characters. */
export const VIEW_FILTER_NAME_MAX_CHARS = 64;
/** Longest filter category token the host accepts, in characters. */
export const VIEW_FILTER_CATEGORY_MAX_CHARS = 64;
/** Longest filter parameter token the host accepts, in characters. */
export const VIEW_FILTER_PARAMETER_MAX_CHARS = 64;
/** Longest filter parameter value the host accepts, in characters. */
export const VIEW_FILTER_VALUE_MAX_CHARS = 128;
/** The i18n key shown when either input is unusable. */
export const VIEW_FILTER_INVALID_KEY = 'bim.viewfilters.invalid';

const NAME_ACTIONS: readonly ViewFilterNameAction[] = ['APPLY', 'DELETE'];
/** The ADD-only condition delimiter, matched ASCII case-insensitively. */
const PARAM_KEYWORD_TOKEN = /^[Pp][Aa][Rr][Aa][Mm]$/;

function hasControlCharacter(value: string): boolean {
  for (let index = 0; index < value.length; index += 1) {
    const code = value.charCodeAt(index);
    if (code < 0x20 || (code >= 0x7f && code <= 0x9f)) return true;
  }
  return false;
}

/**
 * True when any whitespace-separated token is the reserved `PARAM` keyword.
 *
 * `VIEWFILTER ADD <name> <category> [PARAM <parameter> <value...>]` splits on
 * that keyword to find the optional condition. A name, category, parameter or
 * value carrying a `PARAM` token would therefore be split apart by the command
 * grammar (or rejected as a second delimiter), silently writing a different
 * filter than the fields show. The host's stored-name rule itself allows the
 * word, so APPLY/DELETE names are still validated by
 * [`normalizedViewFilterName`] alone; only the ADD builder consults this.
 */
export function viewFilterHasParamToken(text: string): boolean {
  return text
    .trim()
    .split(/\s+/u)
    .some(token => PARAM_KEYWORD_TOKEN.test(token));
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
 * Normalize the optional `PARAM` parameter token: trim the edges, then require
 * a single token of 1..=64 characters without control characters
 * (0x00-0x1f, 0x7f-0x9f). Inner whitespace is refused; the input's letter case
 * is preserved.
 */
export function normalizedViewFilterParameter(parameter: string): string | null {
  const trimmed = parameter.trim();
  if (trimmed === '') return null;
  if ([...trimmed].length > VIEW_FILTER_PARAMETER_MAX_CHARS) return null;
  if (hasControlCharacter(trimmed)) return null;
  if (/\s/u.test(trimmed)) return null;
  return trimmed;
}

/**
 * Normalize the optional `PARAM` value: trim the edges, then require
 * 1..=128 characters without control characters (0x00-0x1f, 0x7f-0x9f).
 * Inner spaces and the input's letter case are preserved; the whole trimmed
 * value is the trailing argument (no quotes are added).
 */
export function normalizedViewFilterValue(value: string): string | null {
  const trimmed = value.trim();
  if (trimmed === '') return null;
  if ([...trimmed].length > VIEW_FILTER_VALUE_MAX_CHARS) return null;
  if (hasControlCharacter(trimmed)) return null;
  return trimmed;
}

/**
 * The host's `cad_status.activeViewFilters` projection: the applied view
 * filter names, in host order. Each entry is normalized with the same name
 * rule as a stored filter name (trim, then 1..=64 characters without control
 * characters); non-strings, blanks and unusable names are ignored, and a
 * repeated normalized name keeps its first occurrence. A missing, null or
 * non-array value reads as an empty list. The result is a fresh array; the
 * input is never mutated.
 */
export function normalizedActiveViewFilters(value: unknown): readonly string[] {
  if (!Array.isArray(value)) return [];
  const active: string[] = [];
  const seen = new Set<string>();
  for (const entry of value) {
    if (typeof entry !== 'string') continue;
    const normalized = normalizedViewFilterName(entry);
    if (normalized === null) continue;
    if (seen.has(normalized)) continue;
    seen.add(normalized);
    active.push(normalized);
  }
  return active;
}

/**
 * True when `name` is one of the host's applied view filter names. Both sides
 * are compared exactly as stored: the name is not trimmed or case-folded here,
 * and the list is expected to come from `normalizedActiveViewFilters`. A
 * missing, null or empty list reads as "nothing applied".
 */
export function viewFilterIsActive(
  name: string,
  active: readonly string[] | null | undefined,
): boolean {
  if (!Array.isArray(active) || active.length === 0) return false;
  return active.includes(name);
}

/**
 * `VIEWFILTER ADD <name> <category>`, or with both optional inputs filled
 * `VIEWFILTER ADD <name> <category> PARAM <parameter> <value>`. Returns null
 * when either input is unusable, when only one of parameter/value is filled,
 * when a filled parameter/value is invalid, or when any of the four inputs
 * carries the ADD-only `PARAM` keyword token (see
 * [`viewFilterHasParamToken`]) that the command grammar would treat as the
 * condition delimiter.
 *
 * The whole trimmed name is the joined tokens before the category (inner
 * spaces are part of it and no quotes are added). The host still owns the
 * authoritative validation and the refusal sentence.
 */
export function viewFilterAddCommand(
  name: string,
  category: string,
  parameter?: string,
  value?: string,
): string | null {
  const normalizedName = normalizedViewFilterName(name);
  const normalizedCategory = normalizedViewFilterCategory(category);
  if (normalizedName === null || normalizedCategory === null) return null;
  if (viewFilterHasParamToken(normalizedName) || viewFilterHasParamToken(normalizedCategory)) {
    return null;
  }
  const parameterText = parameter ?? '';
  const valueText = value ?? '';
  const hasParameter = parameterText.trim() !== '';
  const hasValue = valueText.trim() !== '';
  if (!hasParameter && !hasValue) {
    return `VIEWFILTER ADD ${normalizedName} ${normalizedCategory}`;
  }
  if (!hasParameter || !hasValue) return null;
  const normalizedParameter = normalizedViewFilterParameter(parameterText);
  const normalizedValue = normalizedViewFilterValue(valueText);
  if (normalizedParameter === null || normalizedValue === null) return null;
  if (viewFilterHasParamToken(normalizedParameter) || viewFilterHasParamToken(normalizedValue)) {
    return null;
  }
  return `VIEWFILTER ADD ${normalizedName} ${normalizedCategory} PARAM ${normalizedParameter} ${normalizedValue}`;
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
 * both usable and the optional parameter/value pair is either fully blank or
 * fully valid and unambiguous for the ADD grammar. A `PARAM` keyword token in
 * the name, category, parameter or value makes the ADD line ambiguous, so it
 * yields the invalid key. APPLY/DELETE gate on the name alone; the panel
 * disables the ADD button when this returns a key.
 */
export function viewFilterInputError(
  name: string,
  category: string,
  parameter?: string,
  value?: string,
): string | null {
  const base = viewFilterNameError(name) ?? viewFilterCategoryError(category);
  if (base !== null) return base;
  if (viewFilterHasParamToken(name) || viewFilterHasParamToken(category)) {
    return VIEW_FILTER_INVALID_KEY;
  }
  const parameterText = parameter ?? '';
  const valueText = value ?? '';
  const hasParameter = parameterText.trim() !== '';
  const hasValue = valueText.trim() !== '';
  if (!hasParameter && !hasValue) return null;
  if (!hasParameter || !hasValue) return VIEW_FILTER_INVALID_KEY;
  if (normalizedViewFilterParameter(parameterText) === null) return VIEW_FILTER_INVALID_KEY;
  if (normalizedViewFilterValue(valueText) === null) return VIEW_FILTER_INVALID_KEY;
  if (viewFilterHasParamToken(parameterText) || viewFilterHasParamToken(valueText)) {
    return VIEW_FILTER_INVALID_KEY;
  }
  return null;
}
