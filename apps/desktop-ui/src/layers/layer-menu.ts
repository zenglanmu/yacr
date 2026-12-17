// The layer row's right-click context menu model, pure data only.
//
// `ContextMenu` is the shared overlay the CAD partition already uses; this file
// builds the same `ContextMenuModel` shape for one layer row, so the palette can
// portal one menu without inventing a second menu component. Nothing here runs a
// write or holds a callback: every item is a stable id plus a catalog key, and
// `LayersPalette` maps the ids back to its existing row handlers.
//
// Every action the row already offers is present in a fixed order with a stable
// id; one that cannot run right now (busy, already current, the default layer)
// is `enabled: false` instead of being hidden, so the menu reads the same for
// every row and never claims a capability is missing. Labels follow the row's
// own state (`layers.visibility_off` while the layer is visible, `layers.thaw`
// while frozen, and so on), reusing the catalog keys the row cells already use.
import type { ContextMenuModel, ContextMenuItem } from '../commands/context-menu.ts';
import type { LayerRow } from './layers.ts';
import { deletableLayer } from './layer-labels.ts';

/** The stable item ids of the layer row context menu. */
export const LAYER_MENU_IDS = Object.freeze({
  setCurrent: 'layer.set_current',
  rename: 'layer.rename',
  delete: 'layer.delete',
  selectAll: 'layer.select_all',
  visibility: 'layer.visibility',
  freeze: 'layer.freeze',
  lock: 'layer.lock',
  plot: 'layer.plot',
  attributes: 'layer.attributes',
});

/** The stable section ids, in rendering order. */
export const LAYER_MENU_SECTIONS = Object.freeze([
  'layer.manage',
  'layer.select',
  'layer.flags',
  'layer.details',
] as const);

/**
 * The structured `QSELECT LAYER = <name>` line selecting every entity on one
 * layer, or `null` when the name cannot be expressed in the host tokenizer
 * (empty, control characters, or an embedded double quote). The host remains
 * the authority for the candidate set; this is a read-only selection query.
 */
export function layerSelectCommand(rawName: unknown): string | null {
  const name = String(rawName ?? '').trim();
  if (name.length === 0 || /[\u0000-\u001f\u007f"]/.test(name)) return null;
  const token = /\s/.test(name) ? `"${name}"` : name;
  return `QSELECT LAYER = ${token}`;
}

function item(id: string, key: string, enabled: boolean): ContextMenuItem {
  return { id, key, command: null, enabled };
}

/**
 * The context menu for one layer row.
 *
 * `busy` is the store's single-flight flag: while a write is in flight the
 * mutation items are disabled (a press would be refused locally anyway), while
 * opening the details line stays available because it is only a local view.
 * The delete item is disabled for the default layer `0`, which the host refuses
 * to delete, and "set current" is disabled when this row already is current.
 */
export function layerContextMenu(layer: LayerRow, busy = false): ContextMenuModel {
  return {
    sections: [
      {
        id: LAYER_MENU_SECTIONS[0],
        items: [
          item(LAYER_MENU_IDS.setCurrent, 'layers.set_current', !busy && !layer.current),
          item(LAYER_MENU_IDS.rename, 'layers.rename', !busy),
          item(LAYER_MENU_IDS.delete, 'layers.delete', !busy && deletableLayer(layer.name)),
        ],
      },
      {
        id: LAYER_MENU_SECTIONS[1],
        items: [
          item(LAYER_MENU_IDS.selectAll, 'layers.select_all', !busy && layerSelectCommand(layer.name) !== null),
        ],
      },
      {
        id: LAYER_MENU_SECTIONS[2],
        items: [
          item(
            LAYER_MENU_IDS.visibility,
            layer.visible ? 'layers.visibility_off' : 'layers.visibility_on',
            !busy,
          ),
          item(LAYER_MENU_IDS.freeze, layer.frozen ? 'layers.thaw' : 'layers.freeze', !busy),
          item(LAYER_MENU_IDS.lock, layer.locked ? 'layers.unlock' : 'layers.lock', !busy),
          item(LAYER_MENU_IDS.plot, layer.plottable ? 'layers.no_plot' : 'layers.plottable', !busy),
        ],
      },
      {
        id: LAYER_MENU_SECTIONS[3],
        items: [
          item(LAYER_MENU_IDS.attributes, 'layers.attributes', true),
        ],
      },
    ],
  };
}
