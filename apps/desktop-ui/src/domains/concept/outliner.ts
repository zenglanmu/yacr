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
import { OUTLINER_COMMAND, OUTLINER_MENU_ITEMS, OUTLINER_MENU_SECTIONS, buildOutlinerRowMenu, collapseAllOutlinerRows, expandAllOutlinerRows, filterOutlinerRows, idOf, isOutlinerRowMenuKey, outlinerCollapsibleKeys, outlinerMenuItems, outlinerRowIcon, outlinerSelectionEmpty, parseOutlinerAnswer, recordOf, reorderPlan, visibleOutlinerRows } from "./command-reorder.ts";
import type { OutlinerFilter, OutlinerMenuItem, OutlinerMenuModel, OutlinerMenuSection, OutlinerPanelView, OutlinerRowMenuInput, OutlinerRowMenuKeyGuards, OutlinerRowMenuKeyModifiers, ReorderPlan } from "./command-reorder.ts";

export type { OutlinerAnswer, OutlinerRow } from './outliner-rows.ts';
export { outlinerRowKey } from './outliner-rows.ts';

export {
  groupCreateCommand,
  groupEditCommand,
  groupRenameCommand,
  outlinerRowRenamable,
  selectedOutlinerIds,
  ungroupCommands,
} from './outliner-commands.ts';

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
export { OUTLINER_COMMAND, OUTLINER_MENU_ITEMS, OUTLINER_MENU_SECTIONS, buildOutlinerRowMenu, collapseAllOutlinerRows, expandAllOutlinerRows, filterOutlinerRows, isOutlinerRowMenuKey, outlinerCollapsibleKeys, outlinerMenuItems, outlinerRowIcon, parseOutlinerAnswer, reorderPlan, visibleOutlinerRows } from "./command-reorder.ts";
export type { OutlinerFilter, OutlinerMenuItem, OutlinerMenuModel, OutlinerMenuSection, OutlinerPanelView, OutlinerRowMenuInput, OutlinerRowMenuKeyGuards, OutlinerRowMenuKeyModifiers, ReorderPlan } from "./command-reorder.ts";
