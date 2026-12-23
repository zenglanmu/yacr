// The Outliner's pure command builders and admission gates.
//
// Every line the panel can write for grouping, renaming, regrouping,
// ungrouping, reordering, zooming and erasing is assembled here verbatim and
// gated by the shared admission state; nothing in this module invokes a command,
// reads or writes state, or touches the DOM.

import { outlinerRowKey } from './outliner-rows.ts';
import type { OutlinerRow } from './outliner-rows.ts';

/**
 * The `GROUPEDIT "<name>" RENAME "<new>"` line for a group row.
 *
 * Group names are addressed with double quotes in the typed grammar; a name
 * that itself contains a quote (or a line break) cannot be expressed by that
 * grammar and is refused here instead of being escaped into a different name.
 */
export function groupRenameCommand(from: unknown, to: unknown): string | null {
  const name = typeof from === 'string' ? from.trim() : '';
  const next = typeof to === 'string' ? to.trim() : '';
  const unsafe = (value: string) => value === '' || value.includes('"')
    || value.includes('\n') || value.includes('\r');
  if (unsafe(name) || unsafe(next)) return null;
  return `GROUPEDIT "${name}" RENAME "${next}"`;
}

/**
 * Whether a row may enter the inline rename editor from the keyboard (F2) or a
 * double-click on its name.
 *
 * Only a real group row can be renamed: the existing `GROUPEDIT "<name>" RENAME`
 * grammar addresses group names, so entity, insert and read-only component
 * member rows stay out. The current name must be addressable by that grammar
 * and the shared admission must accept `GROUPEDIT`, exactly like the row's
 * rename button and row menu.
 */
export function outlinerRowRenamable(
  row: Pick<OutlinerRow, 'kind' | 'label'> | null | undefined,
  commandAvailable: unknown,
): boolean {
  if (row === null || row === undefined || row.kind !== 'group') return false;
  if (commandAvailable !== true) return false;
  return groupRenameCommand(row.label, row.label) !== null;
}

/** The entity ids of the selected rows, in row order (duplicates dropped). */
export function selectedOutlinerIds(
  rows: readonly OutlinerRow[],
  selectedKeys: ReadonlySet<string>,
): readonly number[] {
  const ids: number[] = [];
  const seen = new Set<number>();
  for (const row of rows) {
    if (!selectedKeys.has(outlinerRowKey(row)) || !row.selectable) continue;
    for (const id of row.selectIds) {
      if (!seen.has(id)) {
        seen.add(id);
        ids.push(id);
      }
    }
  }
  return ids;
}

/**
 * `GROUP CREATE "<name>"` for the selected Outliner rows.
 *
 * The name grammar quotes names and has no escape; a name containing a quote or
 * a line break is refused here rather than silently becoming a different name.
 */
export function groupCreateCommand(name: unknown): string | null {
  const trimmed = typeof name === 'string' ? name.trim() : '';
  if (trimmed === '' || trimmed.includes('"')
    || trimmed.includes('\n') || trimmed.includes('\r')) {
    return null;
  }
  return `GROUP CREATE "${trimmed}"`;
}

/**
 * `GROUPEDIT "<group>" ADD|REMOVE <ids>` for a drag/regroup action.
 *
 * The group name uses the typed grammar's double quotes (no escape); ids are
 * positive safe integers joined by commas. An unsafe name or an empty/invalid
 * id list yields `null`.
 */
export function groupEditCommand(
  group: unknown,
  verb: 'ADD' | 'REMOVE',
  ids: readonly unknown[],
): string | null {
  const name = typeof group === 'string' ? group.trim() : '';
  if (name === '' || name.includes('"') || name.includes('\n') || name.includes('\r')) {
    return null;
  }
  const entityIds: number[] = [];
  for (const raw of ids) {
    if (typeof raw !== 'number' || !Number.isSafeInteger(raw) || raw < 0
      || entityIds.includes(raw)) {
      continue;
    }
    entityIds.push(raw);
  }
  if (entityIds.length === 0) return null;
  return `GROUPEDIT "${name}" ${verb} ${entityIds.join(',')}`;
}

/**
 * `GROUPEDIT "<parent>" REMOVE <ids>` commands for the selected rows that
 * currently belong to a group.
 *
 * Rows are grouped by their `parentGroup`, so one undo step covers each old
 * group; already-ungrouped rows contribute nothing.
 */
export function ungroupCommands(
  rows: readonly OutlinerRow[],
  selectedKeys: ReadonlySet<string>,
): readonly string[] {
  const byParent = new Map<string, number[]>();
  for (const row of rows) {
    if (!selectedKeys.has(outlinerRowKey(row)) || !row.selectable
      || row.parentGroup === null) {
      continue;
    }
    const ids = byParent.get(row.parentGroup) ?? [];
    for (const id of row.selectIds) {
      if (!ids.includes(id)) ids.push(id);
    }
    byParent.set(row.parentGroup, ids);
  }
  const commands: string[] = [];
  for (const [parent, ids] of byParent) {
    const command = groupEditCommand(parent, 'REMOVE', ids);
    if (command !== null) commands.push(command);
  }
  return commands;
}

/**
 * The one zoom line: `ZOOM OBJECT` reframes the current model selection.
 *
 * The words are argument forms of the `ZOOM` selector (see
 * `commands/argument-commands-core.ts`), so the line travels as one
 * `cad_command` and the host refuses a 3D view or an empty selection by name.
 */
export const OUTLINER_ZOOM_COMMAND = 'ZOOM OBJECT';

/**
 * The Outliner's "zoom to selection" line, or `null` when the action cannot be
 * taken.
 *
 * `selected` is the host's `cad_status.selection` count, not the panel's
 * highlighted row set: a row click is a request until the host reports the
 * selection, and zooming to a highlighted-but-unselected row would act on a
 * different set. The command must also pass the shared admission check.
 */
export function outlinerZoomSelectionCommand(
  selected: unknown,
  commandAvailable: unknown,
): string | null {
  if (typeof selected !== 'number' || !Number.isSafeInteger(selected) || selected <= 0) {
    return null;
  }
  if (commandAvailable !== true) return null;
  return OUTLINER_ZOOM_COMMAND;
}

/**
 * The one erase line: `ERASE` deletes the current model selection.
 *
 * The bare command is payload-free and reads the host session selection: an
 * empty selection is a named refusal, the selected entities are removed in one
 * transaction (one undo step), and the host's command result is the only
 * success evidence. There is no confirmation prompt to mirror, so the panel
 * only sends the selection the host already holds.
 */
export const OUTLINER_ERASE_COMMAND = 'ERASE';

/**
 * The Outliner's "erase selection" line, or `null` when the action cannot be
 * taken.
 *
 * `selected` is the host's `cad_status.selection` count, not the panel's
 * highlighted row set: a row click is a request until the host reports the
 * selection, and erasing a highlighted-but-unselected row would act on a
 * different set. The command must also pass the shared admission check.
 */
export function outlinerEraseSelectionCommand(
  selected: unknown,
  commandAvailable: unknown,
): string | null {
  if (typeof selected !== 'number' || !Number.isSafeInteger(selected) || selected <= 0) {
    return null;
  }
  if (commandAvailable !== true) return null;
  return OUTLINER_ERASE_COMMAND;
}

/**
 * Whether a Delete press on one focused row may run the existing `ERASE`
 * handler.
 *
 * Only a selectable row that is the panel's current selected row is eligible:
 * an unselected row, a component-member row, an open inline rename editor and
 * an open row menu stay out, so Delete never erases a different host
 * selection. The caller still checks the host selection count and `ERASE`
 * admission through `outlinerEraseSelectionCommand`, exactly like the Erase
 * button and row menu.
 */
export function outlinerRowDeletable(
  row: Pick<OutlinerRow, 'selectable' | 'kind' | 'id'> | null | undefined,
  selectedKeys: ReadonlySet<string>,
  renaming: boolean,
  menuOpen: boolean,
): boolean {
  if (row === null || row === undefined || !row.selectable) return false;
  if (renaming || menuOpen) return false;
  return selectedKeys.has(outlinerRowKey(row));
}
