// ConfigurationManager tree ordering: a pure, DOM-free model.
//
// The host's `cad_param_list` answer owns the configuration rows and their
// order. This module only derives a display order for those rows, mirroring the
// official ConfigurationManager `Tree Order` menu (Numeric, Literal, Manual
// (Drag and Drop), History-Based). It never adds, removes, renames or invents a
// row: every mode is a permutation of the exact host rows it was given.
//
// * `history` keeps the host order untouched.
// * `numeric` splits each name into alternating runs of digits and non-digits
//   and compares digit runs by numeric value (`C2` before `C10`). Non-digit runs
//   compare case-insensitively first and then by their exact code units, so the
//   order is locale-independent and deterministic. A digit run sorts before a
//   non-digit run when the two runs differ in kind. Equal keys fall back to the
//   original name string and then to the host order.
// * `literal` compares the exact name strings by UTF-16 code unit (`A` before
//   `a`, digits before letters, `_` between), then falls back to host order.
// * `manual` places the rows named in `manualOrder` first, in that order, and
//   appends every row the list does not name in host order. New configurations
//   and stale names in the list therefore never drop or duplicate a row.
//
// The helpers are synchronous and side-effect free; the component and the
// chrome-local store own the chosen mode and manual order.

import type { ParamConfigRow } from '../../params/params.ts';

/** The four real Tree Order modes this build offers. */
export type ConfigurationOrderMode = 'numeric' | 'literal' | 'history' | 'manual';

/** One menu choice: the stable mode id and its catalog label key. */
export interface ConfigurationOrderOption {
  /** The mode id stored in the chrome-local preference. */
  readonly id: ConfigurationOrderMode;
  /** The catalog key for this mode's menu label. */
  readonly labelKey: string;
}

/** The menu label key for the whole Tree Order control. */
export const CONFIGURATION_ORDER_LABEL_KEY = 'configurations.order.label';

/**
 * The four modes in menu order.
 *
 * Design Table is deliberately absent: this build has no Excel design-table
 * model, so no fake row is shown. Tests pin this exact list.
 */
export const CONFIGURATION_ORDER_MODES: readonly ConfigurationOrderOption[] = Object.freeze([
  Object.freeze({ id: 'numeric', labelKey: 'configurations.order.numeric' }),
  Object.freeze({ id: 'literal', labelKey: 'configurations.order.literal' }),
  Object.freeze({ id: 'manual', labelKey: 'configurations.order.manual' }),
  Object.freeze({ id: 'history', labelKey: 'configurations.order.history' }),
]);

/** The default mode preserves the existing host display order. */
export const CONFIGURATION_ORDER_DEFAULT_MODE: ConfigurationOrderMode = 'history';

/** Whether an unknown value names one of the four real modes. */
export function isConfigurationOrderMode(value: unknown): value is ConfigurationOrderMode {
  return value === 'numeric' || value === 'literal' || value === 'manual' || value === 'history';
}

/** Locale-independent code-unit comparison: negative, zero or positive. */
function compareCodeUnits(left: string, right: string): number {
  return left < right ? -1 : left > right ? 1 : 0;
}

/** Split a name into alternating digit and non-digit runs. */
function naturalSegments(name: string): readonly string[] {
  return name.match(/\d+|\D+/g) ?? [];
}

/** Compare two digit runs by numeric value without parsing a number. */
function compareDigitRuns(left: string, right: string): number {
  const leftTrimmed = left.replace(/^0+(?=\d)/, '');
  const rightTrimmed = right.replace(/^0+(?=\d)/, '');
  if (leftTrimmed.length !== rightTrimmed.length) {
    return leftTrimmed.length < rightTrimmed.length ? -1 : 1;
  }
  return compareCodeUnits(leftTrimmed, rightTrimmed);
}

function isDigitRun(run: string): boolean {
  return run.length > 0 && run.charCodeAt(0) >= 48 && run.charCodeAt(0) <= 57;
}

/**
 * Natural name comparison used by `numeric`.
 *
 * Digit runs compare numerically; non-digit runs compare first by lower case
 * and then by exact code units; a digit run sorts before a non-digit run. The
 * final original-string comparison makes equal natural keys (for example `C02`
 * and `C2`) deterministic. Never uses `localeCompare`.
 */
export function compareConfigurationNamesNumeric(left: string, right: string): number {
  const leftRuns = naturalSegments(left);
  const rightRuns = naturalSegments(right);
  const shared = Math.min(leftRuns.length, rightRuns.length);
  for (let index = 0; index < shared; index += 1) {
    const a = leftRuns[index];
    const b = rightRuns[index];
    const aDigit = isDigitRun(a);
    const bDigit = isDigitRun(b);
    let compared: number;
    if (aDigit && bDigit) {
      compared = compareDigitRuns(a, b);
    } else if (aDigit !== bDigit) {
      compared = aDigit ? -1 : 1;
    } else {
      compared = compareCodeUnits(a.toLowerCase(), b.toLowerCase());
      if (compared === 0) compared = compareCodeUnits(a, b);
    }
    if (compared !== 0) return compared;
  }
  if (leftRuns.length !== rightRuns.length) {
    return leftRuns.length < rightRuns.length ? -1 : 1;
  }
  return compareCodeUnits(left, right);
}

/** Literal name comparison used by `literal`: exact UTF-16 code units only. */
export function compareConfigurationNamesLiteral(left: string, right: string): number {
  return compareCodeUnits(left, right);
}

interface IndexedRow {
  readonly row: ParamConfigRow;
  /** The row's position in the host's original array. */
  readonly index: number;
}

/**
 * Return the host rows in the requested display order.
 *
 * The input array and each row object are never modified. `history` returns
 * the input unchanged, as do single-row inputs. Every other mode returns a new
 * array holding the same row objects exactly once.
 */
export function orderConfigurations(
  rows: readonly ParamConfigRow[],
  mode: ConfigurationOrderMode,
  manualOrder: readonly string[],
): readonly ParamConfigRow[] {
  if (mode === 'history' || rows.length <= 1) return rows;
  const indexed: IndexedRow[] = rows.map((row, index) => ({ row, index }));
  if (mode === 'manual') {
    const rank = new Map<string, number>();
    manualOrder.forEach((name, index) => {
      if (!rank.has(name)) rank.set(name, index);
    });
    indexed.sort((left, right) => {
      const leftRank = rank.get(left.row.name);
      const rightRank = rank.get(right.row.name);
      if (leftRank !== undefined && rightRank !== undefined) {
        return leftRank - rightRank || left.index - right.index;
      }
      if (leftRank !== undefined) return -1;
      if (rightRank !== undefined) return 1;
      return left.index - right.index;
    });
    return indexed.map(entry => entry.row);
  }
  const compare = mode === 'numeric'
    ? compareConfigurationNamesNumeric
    : compareConfigurationNamesLiteral;
  indexed.sort((left, right) => compare(left.row.name, right.row.name) || left.index - right.index);
  return indexed.map(entry => entry.row);
}

/**
 * Move one entry in a manual name list from `from` to `to`.
 *
 * `to` is the final index after removal, so `reorderManual(['a','b','c'], 0, 2)`
 * yields `['b','c','a']`. An out-of-range or non-integer index, or a move to the
 * same position, returns the input array unchanged (same reference). Otherwise
 * a new array is returned and the input is never mutated.
 */
export function reorderManual(
  names: readonly string[],
  from: number,
  to: number,
): readonly string[] {
  if (!Number.isInteger(from) || !Number.isInteger(to)) return names;
  if (from < 0 || from >= names.length || to < 0 || to >= names.length || from === to) return names;
  const next = [...names];
  const moved = next.splice(from, 1)[0];
  next.splice(to, 0, moved);
  return next;
}
