// HTML5 drag-reorder helper for the Customize dialog's added-command lists.
//
// Both a built-in tab's appended additions and a custom tab's own command list
// render the same rows. Dropping a row onto another row of the *same* list
// reorders it through the existing model helpers
// (`moveCommandInCustomTab` / `moveBuiltInCommandInTab`), whose `to` argument
// is always the final index of the moved command. A drop that comes from
// another list, an empty drag payload, the same row or an invalid target never
// produces a move. Pure data only: no React, storage, IPC or dispatch.

/** HTML5 drag payload carrying an added-command row's token within one list. */
export const ADDED_COMMAND_DRAG_MIME = 'application/x-yacr-added-command';

/** One resolved drop move: the source row index and the final target index. */
export interface AddedCommandDropMove {
  readonly from: number;
  readonly to: number;
}

/**
 * Resolve a drop of `source` onto row `target` of `commands`.
 *
 * `from` is the index of `source` in this exact list; a token that belongs to
 * another list (built-in <-> custom) or to no list is refused. Dropping a row
 * onto itself, an empty payload, a non-integer target and an out-of-range
 * target are refused too, so the caller performs no edit. Unknown stored
 * tokens that are present in the list still resolve, matching the model's
 * reorder rules.
 */
export function addedCommandDropMove(
  commands: readonly string[],
  source: string,
  target: number,
): AddedCommandDropMove | null {
  if (source.length === 0) return null;
  const from = commands.indexOf(source);
  if (from < 0 || from === target) return null;
  if (!Number.isInteger(target) || target < 0 || target >= commands.length) return null;
  return { from, to: target };
}
