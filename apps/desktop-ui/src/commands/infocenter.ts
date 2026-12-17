// Pure rules for the title-bar InfoCenter command search.
//
// The component owns the field state and the popover DOM; this module owns the
// decisions that have to stay testable without React: which command token an
// alias row dispatches, whether a row is really runnable (supported *and*
// admitted right now), the shared reason key for a disabled row, and the
// enabled-row navigation rule the listbox uses.
import type { CommandSuggestion } from './command-suggestions.ts';
import { unavailableReasonKey } from './command-support.ts';
import type { AvailabilityOptions } from './command-support.ts';
import { nextEnabledIndex } from './context-menu.ts';

/** The capped number of rows the InfoCenter popover shows at once (8–10). */
export const INFO_CENTER_LIMIT = 9;

/** One rendered result row: the suggestion plus its admission decision. */
export interface InfoCenterRow {
  readonly suggestion: CommandSuggestion;
  /** The command token to dispatch: an alias row runs its canonical target. */
  readonly target: string;
  readonly enabled: boolean;
  /** Catalog key explaining a disabled row, or `null` when it can run. */
  readonly reasonKey: string | null;
}

/** The canonical token for a suggestion: an alias target when present, else its id. */
export function infoCenterTarget(suggestion: Pick<CommandSuggestion, 'id' | 'target'>): string {
  return suggestion.target ?? suggestion.id;
}

/**
 * Decide one row.
 *
 * A row runs only when the suggestion itself is supported **and** the shared
 * admission (`shell.canCommand`) admits its target right now. An alias row is
 * checked against its canonical target — the host resolves the alias, while the
 * target is what admission knows. Disabled rows keep their honest reason key:
 * the suggestion's own refusal first, otherwise the shared `unavailableReasonKey`
 * for the live capability/document/domain state.
 */
export function infoCenterRow(
  suggestion: CommandSuggestion,
  canCommand: (id: string) => boolean,
  options: AvailabilityOptions = {},
): InfoCenterRow {
  const target = infoCenterTarget(suggestion);
  const enabled = suggestion.supported === true && canCommand(target) === true;
  const reasonKey = enabled
    ? null
    : suggestion.reasonKey ?? unavailableReasonKey(target, options);
  return { suggestion, target, enabled, reasonKey };
}

/** Decide every suggestion row in order. */
export function infoCenterRows(
  suggestions: readonly CommandSuggestion[],
  canCommand: (id: string) => boolean,
  options: AvailabilityOptions = {},
): InfoCenterRow[] {
  return suggestions.map(suggestion => infoCenterRow(suggestion, canCommand, options));
}

/**
 * The next enabled row in `direction` (+1/-1), wrapping at both ends and
 * skipping disabled rows. `from < 0` starts at the first enabled row going down
 * and the last enabled row going up. `-1` means no enabled row exists.
 */
export function stepInfoCenterIndex(rows: readonly InfoCenterRow[], from: number, delta: number): number {
  return nextEnabledIndex(rows, from, delta);
}

/** The first enabled row, or `-1` when every row is disabled/empty. */
export function firstEnabledInfoCenterIndex(rows: readonly InfoCenterRow[]): number {
  return nextEnabledIndex(rows, -1, 1);
}

/**
 * The row Enter runs.
 *
 * A highlighted enabled row wins. With no highlight (`highlight < 0`) Enter
 * takes the first enabled row. A highlighted disabled row returns `-1` instead
 * of silently running a different command — the caller keeps the panel open and
 * the row stays honestly disabled.
 */
export function infoCenterEnterIndex(rows: readonly InfoCenterRow[], highlight: number): number {
  if (Number.isInteger(highlight) && highlight >= 0 && highlight < rows.length) {
    return rows[highlight]?.enabled === true ? highlight : -1;
  }
  return firstEnabledInfoCenterIndex(rows);
}
