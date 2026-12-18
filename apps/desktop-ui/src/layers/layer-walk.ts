// Layer Walk dialog model (pure data, no React/DOM).
//
// AutoCAD's bare LAYWALK opens the Layer Walk palette. The host still owns the
// write: LAYWALK <name>[,<name>...] hides every layer not named (plus the
// active layer) with session-only overrides, and LAYUNISO clears them. This
// module only owns the keep-set, the local validation the comma-separated
// grammar requires, and the exact command lines.
import type { LayerRow } from './layers-wire.ts';
import type { ContextMenuModel, ContextMenuItem } from '../commands/context-menu.ts';

/** The one command that clears every temporary visibility override. */
export const LAYER_WALK_RESTORE_COMMAND = 'LAYUNISO';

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
export const LAYER_WALK_MENU_PENDING_IDS: readonly string[] = Object.freeze([
  LAYER_WALK_MENU_IDS.selectUnreferenced,
  LAYER_WALK_MENU_IDS.saveLayerState,
  LAYER_WALK_MENU_IDS.inspect,
  LAYER_WALK_MENU_IDS.copyAsFilter,
  LAYER_WALK_MENU_IDS.saveCurrentFilter,
  LAYER_WALK_MENU_IDS.deleteCurrentFilter,
]);

export interface LayerWalkMenuContext {
  readonly layers?: readonly LayerRow[] | null;
  /** The local keep-set (checkbox / Always Show). */
  readonly selected?: ReadonlySet<string> | null;
  /** The highlighted layer rows the Hold/Release Selection entries act on. */
  readonly highlighted?: ReadonlySet<string> | null;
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
 * The last six entries need host models this build does not have (unreferenced
 * detection, layer states from Layer Walk, inspection, named filters) and stay
 * disabled with a pending sentence.
 */
export function layerWalkContextMenu(context: LayerWalkMenuContext = {}): ContextMenuModel {
  const layers = Array.isArray(context.layers) ? context.layers : [];
  const selected = context.selected instanceof Set ? context.selected : new Set<string>();
  const highlighted = context.highlighted instanceof Set ? context.highlighted : new Set<string>();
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
  return {
    sections: [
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
        id: 'layer_walk.menu.pending',
        items: LAYER_WALK_MENU_PENDING_IDS.map(walkPendingItem),
      },
    ],
  };
}
