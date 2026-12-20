// Layer Walk dialog model (pure data, no React/DOM).
//
// AutoCAD's bare LAYWALK opens the Layer Walk palette. The host still owns the
// write: LAYWALK <name>[,<name>...] hides every layer not named (plus the
// active layer) with session-only overrides, and LAYUNISO clears them. This
// module only owns the keep-set, the local validation the comma-separated
// grammar requires, and the exact command lines.
import type { LayerRow } from './layers-wire.ts';
import type { ContextMenuModel, ContextMenuItem, ContextMenuSection } from '../commands/context-menu.ts';
import {
  normalizeLayerWalkFilterName,
  normalizeLayerWalkFilterPattern,
  layerWalkFilterNamed,
  layerWalkFilterPatternValid,
} from './layer-walk-filter.ts';
import type { LayerWalkSavedFilter } from './layer-walk-filter.ts';
import { layerStateCommand } from './layer-states.ts';

/** The one command that clears every temporary visibility override. */
export const LAYER_WALK_RESTORE_COMMAND = 'LAYUNISO';

/** Official default for the `Restore on Exit` checkbox (checked). */
export const LAYER_WALK_RESTORE_ON_EXIT_DEFAULT = true;

/** The real host purge line for the Layer Walk `Purge` action. */
export const LAYER_WALK_PURGE_COMMAND = 'PURGE LAYER';

/** The typed prefix the host reads for the Layer Walk `Save Layer State` action. */
export const LAYER_WALK_SAVE_STATE_PREFIX = 'LAYERSTATE SAVE ';

const CONTROL = /[\u0000-\u001f\u007f]/;

/** Whether typed text is the bare `LAYWALK` dialog selector (never its list form). */
export function isLayerWalkDialogCommand(text: unknown): boolean {
  return String(text ?? '').trim().toUpperCase() === 'LAYWALK';
}

/**
 * The initial keep-set for an open dialog: every currently effective-visible
 * layer plus the current layer (which LAYWALK always keeps visible). The order
 * is the host layer-table order; duplicates are impossible in a valid table.
 */
export function layerWalkInitialSelection(layers: readonly LayerRow[] | null | undefined): Set<string> {
  const selected = new Set<string>();
  for (const layer of Array.isArray(layers) ? layers : []) {
    if (layer.visible || layer.current) selected.add(layer.name);
  }
  return selected;
}

/** The selected layer names in the host layer-table order. */
export function layerWalkSelectedNames(
  layers: readonly LayerRow[] | null | undefined,
  selected: ReadonlySet<string> | null | undefined,
): string[] {
  if (!(selected instanceof Set) || selected.size === 0) return [];
  return (Array.isArray(layers) ? layers : [])
    .filter(layer => selected.has(layer.name))
    .map(layer => layer.name);
}

/** Local validation key for a keep-set, or `null` when `LAYWALK` can take it. */
export function layerWalkErrorKey(names: readonly unknown[] | null | undefined): string | null {
  if (!Array.isArray(names) || names.length === 0) return 'layer_walk.error.none';
  for (const raw of names) {
    const name = String(raw ?? '').trim();
    if (name.length === 0 || CONTROL.test(name) || name.includes(',')) {
      return 'layer_walk.error.name';
    }
  }
  return null;
}

/** `LAYWALK <name>[,<name>...]` for the selected keep-set, or `null`. */
export function layerWalkCommand(names: readonly unknown[] | null | undefined): string | null {
  if (layerWalkErrorKey(names) !== null) return null;
  return `LAYWALK ${(names ?? []).map(raw => String(raw ?? '').trim()).join(',')}`;
}

/**
 * Whether one row is kept visible / Always Show in the walk. The current layer
 * is always kept by `LAYWALK`, so it shows the `*` marker even when the local
 * selection set does not list it.
 */
export function layerWalkRowKept(
  layer: LayerRow,
  selected: ReadonlySet<string> | null | undefined,
): boolean {
  return layer.current === true || (selected instanceof Set && selected.has(layer.name));
}

export interface LayerWalkCloseState {
  readonly restoreOnExit: boolean;
  readonly ready: boolean;
  readonly overridden: number;
  readonly busy: boolean;
}

export type LayerWalkCloseAction = 'close' | 'restore' | 'blocked';

/**
 * Decide what closing the dialog does. With `Restore on Exit` (the default)
 * and real temporary overrides present, the close runs the host Restore path
 * (`LAYUNISO`) first and only closes after the read-back confirms
 * `overridden === 0`; a write already in flight blocks the close instead of
 * skipping that promised restore. With the checkbox cleared, or when there is
 * nothing to restore, the dialog closes directly and keeps session overrides.
 */
export function layerWalkCloseAction(state: LayerWalkCloseState): LayerWalkCloseAction {
  if (!(state.restoreOnExit && state.ready && state.overridden > 0)) return 'close';
  if (state.busy) return 'blocked';
  return 'restore';
}

/**
 * Whether Apply must clear existing temporary overrides first.
 *
 * The host `LAYWALK` command only adds hides for layers outside the keep-set;
 * it never removes an override from a previous walk. Re-applying with a layer
 * the previous walk hid would therefore leave that kept layer hidden. In that
 * case the dialog runs the real Restore command (`LAYUNISO`) before submitting
 * the new `LAYWALK`, so Apply matches the keep-set the user sees.
 */
export function layerWalkApplyNeedsRestore(
  layers: readonly LayerRow[] | null | undefined,
  names: readonly string[] | null | undefined,
): boolean {
  if (!Array.isArray(layers) || !Array.isArray(names) || names.length === 0) return false;
  const keep = new Set(names);
  return layers.some(layer => keep.has(layer.name) && layer.overridden && !layer.visible);
}

/**
 * Invert the keep-set over the real layer table. The current layer stays kept
 * (the host always keeps it visible), so it never flips out of the set.
 */
export function layerWalkInvertSelection(
  layers: readonly LayerRow[] | null | undefined,
  selected: ReadonlySet<string> | null | undefined,
): Set<string> {
  const next = new Set<string>();
  for (const layer of Array.isArray(layers) ? layers : []) {
    if (layer.current === true || !(selected instanceof Set && selected.has(layer.name))) {
      next.add(layer.name);
    }
  }
  return next;
}

/** Keep all currently highlighted rows visible (the local keep-set gains them). */
export function layerWalkHoldSelection(
  layers: readonly LayerRow[] | null | undefined,
  selected: ReadonlySet<string> | null | undefined,
  held: ReadonlySet<string> | null | undefined,
): Set<string> {
  const next = new Set<string>();
  for (const layer of Array.isArray(layers) ? layers : []) {
    if (layer.current === true
      || (selected instanceof Set && selected.has(layer.name))
      || (held instanceof Set && held.has(layer.name))) {
      next.add(layer.name);
    }
  }
  return next;
}

/** Release the highlighted rows from the keep-set (the current layer stays). */
export function layerWalkReleaseSelection(
  layers: readonly LayerRow[] | null | undefined,
  selected: ReadonlySet<string> | null | undefined,
  released: ReadonlySet<string> | null | undefined,
): Set<string> {
  const next = new Set<string>();
  for (const layer of Array.isArray(layers) ? layers : []) {
    if (layer.current === true) {
      next.add(layer.name);
      continue;
    }
    if (selected instanceof Set && selected.has(layer.name)
      && !(released instanceof Set && released.has(layer.name))) {
      next.add(layer.name);
    }
  }
  return next;
}

/** Release every held layer except the current layer (`Clear All` equivalent). */
export function layerWalkReleaseAll(layers: readonly LayerRow[] | null | undefined): Set<string> {
  const next = new Set<string>();
  for (const layer of Array.isArray(layers) ? layers : []) {
    if (layer.current === true) next.add(layer.name);
  }
  return next;
}

/** The layer names kept visible in the walk (Always Show: checked or current). */
export function layerWalkKeptNames(
  layers: readonly LayerRow[] | null | undefined,
  selected: ReadonlySet<string> | null | undefined,
): string[] {
  return (Array.isArray(layers) ? layers : [])
    .filter(layer => layerWalkRowKept(layer, selected))
    .map(layer => layer.name);
}

/** Every layer the host reports as unreferenced (`used !== true`), in table order. */
export function layerWalkUnreferencedNames(
  layers: readonly LayerRow[] | null | undefined,
): string[] {
  return (Array.isArray(layers) ? layers : [])
    .filter(layer => layer.used !== true)
    .map(layer => layer.name);
}

/**
 * Select every unreferenced layer (`used !== true`) into the keep-set.
 *
 * Existing keep-set rows stay, the current layer stays pinned, and only rows
 * the host really sent are returned — the dialog highlights the same names so
 * the next Hold/Inspect/Purge action sees them.
 */
export function layerWalkSelectUnreferenced(
  layers: readonly LayerRow[] | null | undefined,
  selected: ReadonlySet<string> | null | undefined,
): Set<string> {
  const next = new Set<string>();
  for (const layer of Array.isArray(layers) ? layers : []) {
    if (layer.current === true
      || layer.used !== true
      || (selected instanceof Set && selected.has(layer.name))) {
      next.add(layer.name);
    }
  }
  return next;
}

/**
 * The `Copy as Filter` text: the kept layer names in host layer-table order,
 * joined with commas. `null` when there is no layer to copy.
 */
export function layerWalkCopyFilterText(
  layers: readonly LayerRow[] | null | undefined,
  selected: ReadonlySet<string> | null | undefined,
): string | null {
  const names = layerWalkKeptNames(layers, selected);
  return names.length === 0 ? null : names.join(',');
}

/**
 * The layer `Inspect` shows: the first highlighted row in host layer-table
 * order, or `null` when nothing highlighted still exists.
 */
export function layerWalkInspectTarget(
  layers: readonly LayerRow[] | null | undefined,
  highlighted: ReadonlySet<string> | null | undefined,
): LayerRow | null {
  if (!(highlighted instanceof Set) || highlighted.size === 0) return null;
  return (Array.isArray(layers) ? layers : [])
    .find(layer => highlighted.has(layer.name)) ?? null;
}

/**
 * The `Save Layer State` line (`LAYERSTATE SAVE <name>`), validated with the
 * Layer States Manager's own typed command grammar. `null` when the name
 * cannot ride the one-line command (empty or control character).
 */
export function layerWalkSaveStateCommand(name: unknown): string | null {
  return layerStateCommand('save', name);
}

/** Stable menu ids, in the official Layer Walk Layer List shortcut order. */
export const LAYER_WALK_MENU_IDS = Object.freeze({
  holdSelection: 'layer_walk.menu.hold_selection',
  releaseSelection: 'layer_walk.menu.release_selection',
  releaseAll: 'layer_walk.menu.release_all',
  selectAll: 'layer_walk.menu.select_all',
  clearAll: 'layer_walk.menu.clear_all',
  invertSelection: 'layer_walk.menu.invert_selection',
  selectUnreferenced: 'layer_walk.menu.select_unreferenced',
  saveLayerState: 'layer_walk.menu.save_layer_state',
  inspect: 'layer_walk.menu.inspect',
  copyAsFilter: 'layer_walk.menu.copy_as_filter',
  saveCurrentFilter: 'layer_walk.menu.save_current_filter',
  deleteCurrentFilter: 'layer_walk.menu.delete_current_filter',
});

/** The official twelve Layer List menu entries, in order. */
export const LAYER_WALK_MENU_ORDER: readonly string[] = Object.freeze([
  LAYER_WALK_MENU_IDS.holdSelection,
  LAYER_WALK_MENU_IDS.releaseSelection,
  LAYER_WALK_MENU_IDS.releaseAll,
  LAYER_WALK_MENU_IDS.selectAll,
  LAYER_WALK_MENU_IDS.clearAll,
  LAYER_WALK_MENU_IDS.invertSelection,
  LAYER_WALK_MENU_IDS.selectUnreferenced,
  LAYER_WALK_MENU_IDS.saveLayerState,
  LAYER_WALK_MENU_IDS.inspect,
  LAYER_WALK_MENU_IDS.copyAsFilter,
  LAYER_WALK_MENU_IDS.saveCurrentFilter,
  LAYER_WALK_MENU_IDS.deleteCurrentFilter,
]);

/** Entries the host has no model for: always disabled with a pending sentence. */
export const LAYER_WALK_MENU_PENDING_IDS: readonly string[] = Object.freeze([]);

export interface LayerWalkMenuContext {
  readonly layers?: readonly LayerRow[] | null;
  /** The local keep-set (checkbox / Always Show). */
  readonly selected?: ReadonlySet<string> | null;
  /** The highlighted layer rows the Hold/Release Selection entries act on. */
  readonly highlighted?: ReadonlySet<string> | null;
  /** The Filter field's current wildcard text. */
  readonly filterPattern?: string | null;
  /** The saved filter currently selected in the Filter List. */
  readonly selectedFilter?: string | null;
  /** The session's saved filters (for Delete Current Filter enablement). */
  readonly savedFilters?: readonly LayerWalkSavedFilter[] | null;
  readonly busy?: boolean;
  readonly ready?: boolean;
}

function walkMenuItem(id: string, enabled: boolean): ContextMenuItem {
  return { id, key: id, command: null, enabled };
}

function walkPendingItem(id: string): ContextMenuItem {
  return {
    id,
    key: id,
    command: null,
    enabled: false,
    pendingKey: id.replace('.menu.', '.menu.pending.'),
  };
}

/**
 * Build the Layer Walk Layer List shortcut menu.
 *
 * The first six entries are real local keep-set operations derived from the
 * dialog's own selection sets (no host write beyond the existing Apply):
 * Hold/Release Selection add/remove the highlighted rows from the keep-set
 * (Always Show), Release All and Clear All keep only the current layer, and
 * Invert Selection complements the keep-set while pinning the current layer.
 * The last six entries are real too: Select Unreferenced derives from the
 * host's `used` flag, Save Layer State submits the typed `LAYERSTATE SAVE`
 * command, Inspect opens the inline read-only panel, Copy as Filter copies the
 * kept names, and Save/Delete Current Filter operate on the session filter
 * store. The pending list stays exported for the contract; nothing is pending
 * in this menu any more.
 */
export function layerWalkContextMenu(context: LayerWalkMenuContext = {}): ContextMenuModel {
  const layers = Array.isArray(context.layers) ? context.layers : [];
  const selected = context.selected instanceof Set ? context.selected : new Set<string>();
  const highlighted = context.highlighted instanceof Set ? context.highlighted : new Set<string>();
  const filterPattern = normalizeLayerWalkFilterPattern(context.filterPattern);
  const savedFilters = Array.isArray(context.savedFilters) ? context.savedFilters : [];
  const selectedFilter = normalizeLayerWalkFilterName(context.selectedFilter);
  const editable = context.ready !== false && context.busy !== true && layers.length > 0;
  const layerNamed = (name: string) => layers.find(layer => layer.name === name) ?? null;
  const holdsSomething = [...highlighted].some(name => {
    const layer = layerNamed(name);
    return layer !== null && layer.current !== true && !selected.has(name);
  });
  const releasesSomething = [...highlighted].some(name => {
    const layer = layerNamed(name);
    return layer !== null && layer.current !== true && selected.has(name);
  });
  const nonCurrentKept = layers.some(layer => layer.current !== true && selected.has(layer.name));
  const allKept = layers.length > 0
    && layers.every(layer => layer.current === true || selected.has(layer.name));
  const invertible = layers.some(layer => layer.current !== true);
  const unreferenced = layerWalkUnreferencedNames(layers);
  const inspectTarget = layerWalkInspectTarget(layers, highlighted);
  const copyText = layerWalkCopyFilterText(layers, selected);
  const canSaveFilter = filterPattern !== '' && layerWalkFilterPatternValid(filterPattern);
  const canDeleteFilter = selectedFilter !== ''
    && layerWalkFilterNamed(savedFilters, selectedFilter) !== null;
  const sections: ContextMenuSection[] = [
    {
      id: 'layer_walk.menu.selection',
      items: [
        walkMenuItem(LAYER_WALK_MENU_IDS.holdSelection, editable && holdsSomething),
        walkMenuItem(LAYER_WALK_MENU_IDS.releaseSelection, editable && releasesSomething),
        walkMenuItem(LAYER_WALK_MENU_IDS.releaseAll, editable && nonCurrentKept),
        walkMenuItem(LAYER_WALK_MENU_IDS.selectAll, editable && !allKept),
        walkMenuItem(LAYER_WALK_MENU_IDS.clearAll, editable && nonCurrentKept),
        walkMenuItem(LAYER_WALK_MENU_IDS.invertSelection, editable && invertible),
      ],
    },
    {
      id: 'layer_walk.menu.actions',
      items: [
        walkMenuItem(LAYER_WALK_MENU_IDS.selectUnreferenced, editable && unreferenced.length > 0),
        walkMenuItem(LAYER_WALK_MENU_IDS.saveLayerState, editable),
        walkMenuItem(LAYER_WALK_MENU_IDS.inspect, editable && inspectTarget !== null),
        walkMenuItem(LAYER_WALK_MENU_IDS.copyAsFilter, editable && copyText !== null),
        walkMenuItem(LAYER_WALK_MENU_IDS.saveCurrentFilter, editable && canSaveFilter),
        walkMenuItem(LAYER_WALK_MENU_IDS.deleteCurrentFilter, editable && canDeleteFilter),
      ],
    },
  ];
  if (LAYER_WALK_MENU_PENDING_IDS.length > 0) {
    sections.push({
      id: 'layer_walk.menu.pending',
      items: LAYER_WALK_MENU_PENDING_IDS.map(walkPendingItem),
    });
  }
  return {
    sections,
  };
}
