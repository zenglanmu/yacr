// The BIM global parameters panel's pure model: validation and command
// construction.
//
// The host owns the document's global-parameter table and every refusal; these
// helpers only answer whether the typed parameter name and formula have a
// usable shape and which command line the panel should dispatch. No DOM, no
// React, no I/O and no local parameter store.

/** The command actions the panel can dispatch. */
export type GlobalParamAction = 'ADD' | 'SET' | 'DELETE';

/** Longest parameter name the host accepts, in characters. */
export const GLOBAL_PARAM_NAME_MAX_CHARS = 64;
/** Longest formula the host accepts, in characters. */
export const GLOBAL_PARAM_FORMULA_MAX_CHARS = 256;
/** The i18n key shown when either input is unusable. */
export const GLOBAL_PARAMS_INVALID_KEY = 'bim.globalparams.invalid';

const ACTIONS: readonly GlobalParamAction[] = ['ADD', 'SET', 'DELETE'];
const IDENTIFIER = /^[A-Za-z_][A-Za-z0-9_]*$/u;

function hasControlCharacter(value: string): boolean {
  for (let index = 0; index < value.length; index += 1) {
    const code = value.charCodeAt(index);
    if (code < 0x20 || (code >= 0x7f && code <= 0x9f)) return true;
  }
  return false;
}

/**
 * Normalize one parameter name: trim the edges, then require 1..=64 characters
 * that form an identifier `[A-Za-z_][A-Za-z0-9_]*` (which also excludes
 * control characters). The input's letter case is preserved. A blank or
 * unusable name returns null.
 */
export function normalizedGlobalParamName(name: string): string | null {
  const trimmed = name.trim();
  if (trimmed === '') return null;
  if ([...trimmed].length > GLOBAL_PARAM_NAME_MAX_CHARS) return null;
  if (!IDENTIFIER.test(trimmed)) return null;
  return trimmed;
}

/**
 * Normalize one formula: trim the edges, then require 1..=256 characters
 * without control characters (0x00-0x1f, 0x7f-0x9f). Inner spaces are
 * preserved; the host joins the command's remainder tokens with single spaces.
 * A blank or unusable formula returns null.
 */
export function normalizedGlobalParamFormula(formula: string): string | null {
  const trimmed = formula.trim();
  if (trimmed === '') return null;
  if (hasControlCharacter(trimmed)) return null;
  if ([...trimmed].length > GLOBAL_PARAM_FORMULA_MAX_CHARS) return null;
  return trimmed;
}

/**
 * `GLOBALPARAM ADD <name> <formula>`, `GLOBALPARAM SET <name> <formula>` or
 * `GLOBALPARAM DELETE <name>`, or null for an unusable name/formula or action.
 *
 * ADD/SET require both a valid name and formula; DELETE gates on the name
 * alone. The formula is the joined remainder tokens (inner spaces are part of
 * it and no quotes are added). The host still owns the authoritative
 * validation and the refusal sentence.
 */
export function globalParamCommand(
  action: GlobalParamAction,
  name: string,
  formula = '',
): string | null {
  if (!ACTIONS.includes(action)) return null;
  const normalizedName = normalizedGlobalParamName(name);
  if (normalizedName === null) return null;
  if (action === 'DELETE') return `GLOBALPARAM DELETE ${normalizedName}`;
  const normalizedFormula = normalizedGlobalParamFormula(formula);
  if (normalizedFormula === null) return null;
  return `GLOBALPARAM ${action} ${normalizedName} ${normalizedFormula}`;
}

/**
 * Extract the parameter name from one `shell.status.globalParameters` entry
 * (`"Name = value"`): the trimmed text before the first `=`, falling back to
 * the whole trimmed entry when no `=` is present. Returns null when the
 * extracted name is not a usable identifier.
 */
export function globalParamEntryName(entry: string): string | null {
  if (typeof entry !== 'string') return null;
  const equals = entry.indexOf('=');
  const candidate = equals < 0 ? entry : entry.slice(0, equals);
  return normalizedGlobalParamName(candidate);
}

/** The i18n key for an unusable parameter name, or null when it is usable. */
export function globalParamNameError(name: string): string | null {
  return normalizedGlobalParamName(name) === null ? GLOBAL_PARAMS_INVALID_KEY : null;
}

/** The i18n key for an unusable formula, or null when it is usable. */
export function globalParamFormulaError(formula: string): string | null {
  return normalizedGlobalParamFormula(formula) === null ? GLOBAL_PARAMS_INVALID_KEY : null;
}

/**
 * The i18n key for a pair of unusable inputs, or null when both the name and
 * formula are usable. The panel disables ADD/SET when either input fails and
 * DELETE when the name fails.
 */
export function globalParamInputError(name: string, formula: string): string | null {
  return globalParamNameError(name) ?? globalParamFormulaError(formula);
}
