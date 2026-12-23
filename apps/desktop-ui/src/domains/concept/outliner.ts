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

import { outlinerRowKey } from './outliner-rows.ts';
import type { OutlinerAnswer, OutlinerRow } from './outliner-rows.ts';
import {
  groupCreateCommand,
  groupEditCommand,
  groupRenameCommand,
  outlinerEraseSelectionCommand,
  outlinerZoomSelectionCommand,
} from './outliner-commands.ts';

/** The one read command (`kind: "outliner"`). */
export const OUTLINER_COMMAND = 'cad_outliner';

export type { OutlinerAnswer, OutlinerRow } from './outliner-rows.ts';
export { outlinerRowKey } from './outliner-rows.ts';

function recordOf(value: unknown): Record<string, unknown> | null {
  return value !== null && typeof value === 'object' && !Array.isArray(value)
    ? value as Record<string, unknown>
    : null;
}

function idOf(value: unknown): number | null {
  return typeof value === 'number' && Number.isSafeInteger(value) && value >= 0 ? value : null;
}

export {
  groupCreateCommand,
  groupEditCommand,
  groupRenameCommand,
  outlinerRowRenamable,
  selectedOutlinerIds,
  ungroupCommands,
} from './outliner-commands.ts';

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

export {
  OUTLINER_ERASE_COMMAND,
  OUTLINER_ZOOM_COMMAND,
  outlinerEraseSelectionCommand,
  outlinerRowDeletable,
  outlinerZoomSelectionCommand,
} from './outliner-commands.ts';

export {
  OUTLINER_ROW_NAME_NAVIGATION_KEYS,
  isOutlinerRowNameNavigationKey,
  outlinerRowNameNavigation,
} from './outliner-navigation.ts';
export type {
  OutlinerRowNameKeyGuards,
  OutlinerRowNameKeyModifiers,
  OutlinerRowNameNavigation,
  OutlinerRowNameNavigationKey,
} from './outliner-navigation.ts';

/** The modifier state of a row name key event. */
export interface OutlinerRowMenuKeyModifiers {
  readonly ctrl: boolean;
  readonly alt: boolean;
  readonly meta: boolean;
  readonly shift: boolean;
}

/** What is already open in the panel when a row menu key arrives. */
export interface OutlinerRowMenuKeyGuards {
  readonly renaming: boolean;
  readonly rowMenu: boolean;
}

/**
 * Whether a focused row name's key opens that row's context menu.
 *
 * Shift+F10 (with no Ctrl/Alt/Meta) and the dedicated ContextMenu key (with no
 * modifier held) open the same row menu a right-click opens. IME composition,
 * the inline rename editor and an already open row menu keep the key inert.
 */
export function isOutlinerRowMenuKey(
  key: string,
  composing: boolean,
  modifiers: OutlinerRowMenuKeyModifiers,
  guards: OutlinerRowMenuKeyGuards,
): boolean {
  if (composing) return false;
  if (modifiers.ctrl || modifiers.alt || modifiers.meta) return false;
  if (guards.renaming || guards.rowMenu) return false;
  if (key === 'ContextMenu') return !modifiers.shift;
  return key === 'F10' && modifiers.shift;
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
