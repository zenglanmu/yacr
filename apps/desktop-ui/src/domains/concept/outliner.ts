// The Outliner tray wire: normalisation, the one read, and the local
// expand/collapse projection.
//
// The host owns the tree (`cad_outliner` → `kind: "outliner"`): a flat pre-order
// list of groups, block references, model-space entities and block members, each
// carrying `depth` and exactly the entity ids a click should select. This module
// validates the answer and computes which rows are visible under the user's
// collapse state; it never re-orders, invents or drops rows.
//
// Selection is not this read: the panel dispatches the existing
// `cad_select_entities` wire command with a row's `selectIds`.
//
// Wire shape (frozen):
//
// ```jsonc
// { "revision": 3,
//   "rows": [{ "kind": "group", "id": 1, "label": "walls", "depth": 0,
//              "hasChildren": true, "selectable": true, "selectIds": [12, 13] }],
//   "total": 1, "truncated": false }
// ```

import type { Invoke } from '../../host/invoke.ts';
import type { IconName } from '../../icons.tsx';

/** The one read command (`kind: "outliner"`). */
export const OUTLINER_COMMAND = 'cad_outliner';

/** One Outliner row. */
export interface OutlinerRow {
  /** `"group"`, `"insert"`, `"entity"` or `"member"`. */
  readonly kind: string;
  /** Entity id, or the group sequence for a group row. */
  readonly id: number;
  /** Display label. */
  readonly label: string;
  /** Containing group name for a group member row, else `null`. */
  readonly parentGroup: string | null;
  /** Nesting depth (top level is `0`). */
  readonly depth: number;
  /** Whether the row is temporarily hidden in this session. */
  readonly hidden: boolean;
  /** Whether the row has children. */
  readonly hasChildren: boolean;
  /** Whether a click can select this row. */
  readonly selectable: boolean;
  /** The entity ids one click sends. */
  readonly selectIds: readonly number[];
}

/** One normalised answer. */
export interface OutlinerAnswer {
  readonly revision: number;
  readonly rows: readonly OutlinerRow[];
  /** The host's own total (may exceed `rows.length`). */
  readonly total: number;
  readonly truncated: boolean;
}

function recordOf(value: unknown): Record<string, unknown> | null {
  return value !== null && typeof value === 'object' && !Array.isArray(value)
    ? value as Record<string, unknown>
    : null;
}

function idOf(value: unknown): number | null {
  return typeof value === 'number' && Number.isSafeInteger(value) && value >= 0 ? value : null;
}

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

/** One Outliner draw-order move. */
export interface ReorderPlan {
  /** Selection ids in the command's [reference, moving] order. */
  readonly ids: readonly number[];
  /** `DRAWORDER BELOW` moves earlier; `ABOVE` moves later. */
  readonly command: 'DRAWORDER BELOW' | 'DRAWORDER ABOVE';
}

/**
 * The `DRAWORDER` plan for moving one top-level row up/down.
 *
 * Only depth-0 entity/INSERT rows participate; group rows carry no draw order
 * and block members are not model-space addresses. The reference is the sibling
 * above (move up) or below (move down), and the row to move is second.
 */
export function reorderPlan(
  rows: readonly OutlinerRow[],
  key: string,
  direction: 'up' | 'down',
): ReorderPlan | null {
  const target = rows.find(row => outlinerRowKey(row) === key);
  if (!target) return null;
  const topLevel = target.depth === 0 && target.kind !== 'group';
  const groupMember = target.depth === 1 && target.kind === 'entity'
    && target.parentGroup !== null;
  if (!topLevel && !groupMember) return null;
  const targets = rows.filter(row => {
    if (!row.selectable || row.selectIds.length !== 1) return false;
    if (topLevel) return row.depth === 0 && row.kind !== 'group';
    return row.depth === 1 && row.kind === 'entity'
      && row.parentGroup === target.parentGroup;
  });
  const index = targets.findIndex(row => outlinerRowKey(row) === key);
  if (index < 0) return null;
  const row = targets[index];
  const sibling = direction === 'up' ? targets[index - 1] : targets[index + 1];
  if (!sibling) return null;
  return {
    ids: [sibling.selectIds[0], row.selectIds[0]],
    command: direction === 'up' ? 'DRAWORDER BELOW' : 'DRAWORDER ABOVE',
  };
}

/** The stable key for one row (its kind and id are unique in one tree). */
export function outlinerRowKey(row: Pick<OutlinerRow, 'kind' | 'id'>): string {
  return `${row.kind}:${row.id}`;
}

/** Normalise one `cad_outliner` answer; a row without a label or id is dropped. */
export function parseOutlinerAnswer(answer: unknown): OutlinerAnswer {
  const source = recordOf(answer);
  if (source === null) throw new Error('outliner.invalid_answer: expected an object');
  const rawRows: unknown[] = Array.isArray(source.rows) ? source.rows : [];
  const rows: OutlinerRow[] = [];
  for (const raw of rawRows) {
    const fields = recordOf(raw);
    if (!fields) continue;
    const id = idOf(fields.id);
    const label = typeof fields.label === 'string' ? fields.label : null;
    const kind = typeof fields.kind === 'string' && fields.kind !== '' ? fields.kind : null;
    if (id === null || label === null || kind === null) continue;
    const parentGroup = typeof fields.parentGroup === 'string' && fields.parentGroup !== ''
      ? fields.parentGroup
      : null;
    const depth = idOf(fields.depth) ?? 0;
    const selectIds: number[] = [];
    for (const candidate of Array.isArray(fields.selectIds) ? fields.selectIds : []) {
      const value = idOf(candidate);
      if (value !== null && !selectIds.includes(value)) selectIds.push(value);
    }
    rows.push({
      kind,
      id,
      label,
      parentGroup,
      depth,
      hidden: fields.hidden === true,
      hasChildren: fields.hasChildren === true,
      selectable: fields.selectable === true && selectIds.length > 0,
      selectIds,
    });
  }
  const reported = source.total;
  return {
    revision: idOf(source.revision) ?? 0,
    rows,
    total: typeof reported === 'number' && Number.isSafeInteger(reported) && reported >= 0
      ? reported
      : rows.length,
    truncated: source.truncated === true,
  };
}

/**
 * The rows visible under `collapsed`, in wire order.
 *
 * A row is hidden when any ancestor is collapsed. Rows are a pre-order walk with
 * an explicit `depth`, so one pass with the depth of the last hidden container is
 * enough; a collapsed row's whole subtree is the contiguous run deeper than it.
 */
export function visibleOutlinerRows(
  rows: readonly OutlinerRow[],
  collapsed: ReadonlySet<string>,
): readonly OutlinerRow[] {
  const visible: OutlinerRow[] = [];
  let hiddenDepth: number | null = null;
  for (const row of rows) {
    if (hiddenDepth !== null) {
      if (row.depth > hiddenDepth) continue;
      hiddenDepth = null;
    }
    visible.push(row);
    if (row.hasChildren && collapsed.has(outlinerRowKey(row))) hiddenDepth = row.depth;
  }
  return visible;
}

/**
 * The keys of real rows that currently own a child subtree.
 *
 * `hasChildren` is the same flag the row caret uses, so this set contains
 * exactly the rows the panel can collapse (groups, component instances and any
 * other container), including nested ones. Leaves and unknown keys are never
 * added.
 */
export function outlinerCollapsibleKeys(
  rows: readonly OutlinerRow[],
): ReadonlySet<string> {
  const keys = new Set<string>();
  for (const row of rows) {
    if (row.hasChildren) keys.add(outlinerRowKey(row));
  }
  return keys;
}

/**
 * The local collapse set after "Collapse All".
 *
 * Every real collapsible row (nested containers included) is collapsed and
 * nothing else enters the set; stale keys from an earlier tree are dropped.
 * When the result is already the current set, the previous set is returned so
 * the caller can keep the same state reference.
 */
export function collapseAllOutlinerRows(
  rows: readonly OutlinerRow[],
  previous: ReadonlySet<string>,
): ReadonlySet<string> {
  const next = outlinerCollapsibleKeys(rows);
  if (next.size === previous.size) {
    let same = true;
    for (const key of next) {
      if (!previous.has(key)) {
        same = false;
        break;
      }
    }
    if (same) return previous;
  }
  return next;
}

/**
 * The local collapse set after "Expand All".
 *
 * The whole local collapse set is cleared so every real subtree is visible
 * again. An already empty set is returned unchanged.
 */
export function expandAllOutlinerRows(
  previous: ReadonlySet<string>,
): ReadonlySet<string> {
  return previous.size === 0 ? previous : new Set<string>();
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

/** The modifier state of a row name key event: any held modifier keeps the key inert. */
export interface OutlinerRowNameKeyModifiers {
  readonly ctrl: boolean;
  readonly alt: boolean;
  readonly meta: boolean;
  readonly shift: boolean;
}

/** What is already open in the panel when a row name key arrives. */
export interface OutlinerRowNameKeyGuards {
  readonly renaming: boolean;
  readonly rowMenu: boolean;
}

/** The keys a focused row name uses to move focus between the painted rows. */
export const OUTLINER_ROW_NAME_NAVIGATION_KEYS = Object.freeze([
  'ArrowUp',
  'ArrowDown',
  'Home',
  'End',
] as const);

/** One handled row name focus navigation key. */
export type OutlinerRowNameNavigationKey = (typeof OUTLINER_ROW_NAME_NAVIGATION_KEYS)[number];

/** Whether a key moves focus between row name controls (never activation). */
export function isOutlinerRowNameNavigationKey(
  key: string,
): key is OutlinerRowNameNavigationKey {
  return (OUTLINER_ROW_NAME_NAVIGATION_KEYS as readonly string[]).includes(key);
}

/** The outcome of one row name focus key: handled and where focus goes. */
export interface OutlinerRowNameNavigation {
  /** `false` for an unhandled key or a guarded/IME/modifier event. */
  readonly handled: boolean;
  /** The row key to focus, or `null` when focus stays on the current row. */
  readonly target: string | null;
}

/**
 * Move focus between the currently painted Outliner row name controls.
 *
 * `keys` is the row keys of the enabled name buttons in paint order (the
 * caller reads them from the DOM, so search filtering, a rename field that
 * replaced one name button, collapsed children and disabled rows are already
 * reflected). Arrow Up/Down move one row and clamp at the ends, Home/End go to
 * the first/last row; focus never wraps. An unknown current row, an empty list,
 * a single row or an edge already at the target stays put (`target: null`).
 * Enter, Space, F2 and Delete are not navigation keys, so native activation
 * and the row rename/delete keys stay untouched; IME composition, any modifier
 * or an open rename editor/row menu leaves the key to the browser
 * (`handled: false`).
 */
export function outlinerRowNameNavigation(
  keys: readonly string[],
  current: string,
  key: string,
  composing: boolean,
  modifiers: OutlinerRowNameKeyModifiers,
  guards: OutlinerRowNameKeyGuards,
): OutlinerRowNameNavigation {
  if (!isOutlinerRowNameNavigationKey(key)) return { handled: false, target: null };
  if (composing) return { handled: false, target: null };
  if (modifiers.ctrl || modifiers.alt || modifiers.meta || modifiers.shift) {
    return { handled: false, target: null };
  }
  if (guards.renaming || guards.rowMenu) return { handled: false, target: null };
  const count = keys.length;
  const index = keys.indexOf(current);
  if (count === 0 || index < 0) return { handled: true, target: null };
  let next = index;
  if (key === 'ArrowUp') {
    if (index > 0) next = index - 1;
  } else if (key === 'ArrowDown') {
    if (index + 1 < count) next = index + 1;
  } else if (key === 'Home') {
    next = 0;
  } else if (key === 'End') {
    next = count - 1;
  }
  return { handled: true, target: next === index ? null : keys[next] };
}

/** The row context menu's item ids, in rendering order (stable). */
export const OUTLINER_MENU_ITEMS = Object.freeze({
  zoom: 'outliner.menu.zoom',
  erase: 'outliner.menu.erase',
  rename: 'outliner.menu.rename',
  visibility: 'outliner.menu.visibility',
  group: 'outliner.menu.group',
  removeFromGroup: 'outliner.menu.remove_from_group',
});

/** The row context menu's section ids, in rendering order. */
export const OUTLINER_MENU_SECTIONS = Object.freeze({
  view: 'view',
  object: 'object',
  group: 'group',
});

/** One actionable row of the Outliner row menu. */
export interface OutlinerMenuItem {
  /** Stable id; tests and the run path key on it. */
  readonly id: string;
  /** The label's catalog key. */
  readonly key: string;
  /** The tooltip's catalog key (neutral for disabled items). */
  readonly titleKey: string;
  /** Whether the action can run now. */
  readonly enabled: boolean;
  /** The command line the action dispatches, when it has a fixed one. */
  readonly command: string | null;
}

/** One section of the Outliner row menu. */
export interface OutlinerMenuSection {
  readonly id: string;
  readonly items: readonly OutlinerMenuItem[];
}

/** The Outliner row menu model. */
export interface OutlinerMenuModel {
  readonly sections: readonly OutlinerMenuSection[];
}

/** The facts the row menu reads; every one is real chrome state. */
export interface OutlinerRowMenuInput {
  /** Host selection count (`cad_status.selection`), the zoom/erase gate. */
  readonly selection: unknown;
  /** Shared command admission (`shell.canCommand`). */
  readonly canCommand: (command: string) => boolean;
  /** The local selected rows' ids, as the group button computes them. */
  readonly selectedIds: readonly number[];
  /** The new-group name field's current value. */
  readonly groupName: unknown;
  /** Whether this row is currently in the inline rename editor. */
  readonly renaming?: boolean;
}

function outlinerSelectionEmpty(selection: unknown): boolean {
  return typeof selection !== 'number' || !Number.isSafeInteger(selection) || selection <= 0;
}

/**
 * The row context menu for one real row.
 *
 * Every row carries the actions this panel already owns; an action whose gate
 * is closed stays present and disabled with a neutral title, exactly like the
 * shared shortcut menu. No item invents a command: zoom, erase, visibility,
 * grouping and removal carry the same lines the panel's buttons dispatch, while
 * rename is the existing inline editor and therefore carries no line of its own.
 */
export function buildOutlinerRowMenu(
  row: OutlinerRow,
  { selection, canCommand, selectedIds, groupName, renaming = false }: OutlinerRowMenuInput,
): OutlinerMenuModel {
  const zoom = outlinerZoomSelectionCommand(selection, canCommand('ZOOM OBJECT'));
  const erase = outlinerEraseSelectionCommand(selection, canCommand('ERASE'));
  const noSelection = outlinerSelectionEmpty(selection);
  const renameable = row.kind === 'group' && groupRenameCommand(row.label, row.label) !== null;
  const renameEnabled = renameable && !renaming && canCommand('GROUPEDIT');
  const visibilityCommand = row.hidden ? 'SHOWOBJECTS' : 'HIDEOBJECTS';
  const visibilityEnabled = row.selectable && canCommand(visibilityCommand);
  const groupCommand = groupCreateCommand(groupName);
  const groupEnabled = selectedIds.length > 0 && groupCommand !== null && canCommand('GROUP');
  const removeCommand = row.parentGroup === null
    ? null
    : groupEditCommand(row.parentGroup, 'REMOVE', row.selectIds);
  const removeEnabled = row.selectable && removeCommand !== null && canCommand('GROUPEDIT');

  return {
    sections: [
      {
        id: OUTLINER_MENU_SECTIONS.view,
        items: [{
          id: OUTLINER_MENU_ITEMS.zoom,
          key: 'concept.outliner.zoom_selection',
          titleKey: zoom !== null
            ? 'concept.outliner.zoom_selection'
            : noSelection
              ? 'concept.outliner.zoom_no_selection'
              : 'concept.outliner.zoom_unavailable',
          enabled: zoom !== null,
          command: zoom,
        }],
      },
      {
        id: OUTLINER_MENU_SECTIONS.object,
        items: [
          {
            id: OUTLINER_MENU_ITEMS.erase,
            key: 'concept.outliner.erase_selection',
            titleKey: erase !== null
              ? 'concept.outliner.erase_selection'
              : noSelection
                ? 'concept.outliner.erase_no_selection'
                : 'concept.outliner.erase_unavailable',
            enabled: erase !== null,
            command: erase,
          },
          {
            id: OUTLINER_MENU_ITEMS.rename,
            key: 'concept.outliner.rename',
            titleKey: renameEnabled
              ? 'concept.outliner.rename'
              : renameable
                ? 'concept.outliner.menu_unavailable'
                : 'concept.outliner.rename_unavailable',
            enabled: renameEnabled,
            command: null,
          },
          {
            id: OUTLINER_MENU_ITEMS.visibility,
            key: row.hidden ? 'concept.outliner.show' : 'concept.outliner.hide',
            titleKey: visibilityEnabled
              ? (row.hidden ? 'concept.outliner.show' : 'concept.outliner.hide')
              : row.selectable
                ? 'concept.outliner.menu_unavailable'
                : 'concept.outliner.not_selectable',
            enabled: visibilityEnabled,
            command: visibilityEnabled ? visibilityCommand : null,
          },
        ],
      },
      {
        id: OUTLINER_MENU_SECTIONS.group,
        items: [
          {
            id: OUTLINER_MENU_ITEMS.group,
            key: 'concept.outliner.group_selected',
            titleKey: groupEnabled
              ? 'concept.outliner.group_selected'
              : 'concept.outliner.menu_unavailable',
            enabled: groupEnabled,
            command: groupEnabled ? groupCommand : null,
          },
          {
            id: OUTLINER_MENU_ITEMS.removeFromGroup,
            key: 'concept.outliner.remove_from_group',
            titleKey: removeEnabled
              ? 'concept.outliner.remove_from_group'
              : 'concept.outliner.menu_unavailable',
            enabled: removeEnabled,
            command: removeEnabled ? removeCommand : null,
          },
        ],
      },
    ],
  };
}

/** The flat item order keyboard navigation walks (section after section). */
export function outlinerMenuItems(
  model: OutlinerMenuModel | null | undefined,
): readonly OutlinerMenuItem[] {
  const sections = Array.isArray(model?.sections) ? model.sections : [];
  return sections.flatMap(section => (Array.isArray(section.items) ? section.items : []));
}

/** The tree glyph for one row kind (reference Outliner vocabulary). */
export function outlinerRowIcon(kind: string): IconName {
  if (kind === 'group') return 'group';
  if (kind === 'insert' || kind === 'member') return 'app';
  return 'drawing';
}

/** The result of the panel's local name search. */
export interface OutlinerFilter {
  /** The trimmed query that was applied (`''` means no filter). */
  readonly query: string;
  /** Whether a filter is active. */
  readonly active: boolean;
  /** Matching rows plus their ancestors, in wire order. */
  readonly rows: readonly OutlinerRow[];
  /** Keys of rows whose own label matched. */
  readonly matchedKeys: ReadonlySet<string>;
  /** Keys of rows kept only as ancestors of a match. */
  readonly ancestorKeys: ReadonlySet<string>;
}

/**
 * Filter the host tree by name, case-insensitively.
 *
 * Only real rows are kept: a matching row and its ancestors (for context). A
 * child that does not match is not dragged in just because its parent matched,
 * and a non-matching row is never synthesised. The wire order and each row's
 * `depth` are preserved so indentation and the host's row identity stay intact.
 * An empty or blank query returns the whole tree unchanged.
 */
export function filterOutlinerRows(
  rows: readonly OutlinerRow[],
  query: unknown,
): OutlinerFilter {
  const text = typeof query === 'string' ? query.trim() : '';
  const needle = text.toLowerCase();
  if (needle === '') {
    return {
      query: '',
      active: false,
      rows,
      matchedKeys: new Set<string>(),
      ancestorKeys: new Set<string>(),
    };
  }
  const matchedKeys = new Set<string>();
  const ancestorKeys = new Set<string>();
  const keep = new Set<string>();
  const stack: OutlinerRow[] = [];
  for (const row of rows) {
    while (stack.length > 0 && stack[stack.length - 1].depth >= row.depth) stack.pop();
    if (row.label.toLowerCase().includes(needle)) {
      const key = outlinerRowKey(row);
      matchedKeys.add(key);
      keep.add(key);
      for (const ancestor of stack) {
        const ancestorKey = outlinerRowKey(ancestor);
        if (!matchedKeys.has(ancestorKey) && !ancestorKeys.has(ancestorKey)) {
          ancestorKeys.add(ancestorKey);
        }
        keep.add(ancestorKey);
      }
    }
    stack.push(row);
  }
  return {
    query: text,
    active: true,
    rows: rows.filter(row => keep.has(outlinerRowKey(row))),
    matchedKeys,
    ancestorKeys,
  };
}

/** The panel's visible rows plus the filter that produced them. */
export interface OutlinerPanelView {
  readonly rows: readonly OutlinerRow[];
  readonly filter: OutlinerFilter;
}

/**
 * The rows the panel shows for one collapse state and query.
 *
 * Without an active query this is exactly `visibleOutlinerRows`. With a query
 * the ancestors of every match are shown regardless of collapse state so a
 * match is never hidden behind a collapsed row; the user's collapse set is left
 * untouched and applies again as soon as the query is cleared.
 */
export function outlinerPanelRows(
  rows: readonly OutlinerRow[],
  collapsed: ReadonlySet<string>,
  query: unknown,
): OutlinerPanelView {
  const filter = filterOutlinerRows(rows, query);
  if (filter.active) return { rows: filter.rows, filter };
  return { rows: visibleOutlinerRows(rows, collapsed), filter };
}

/** The one read. */
export async function readOutliner(invoke: Invoke): Promise<OutlinerAnswer> {
  return parseOutlinerAnswer(await invoke(OUTLINER_COMMAND));
}
