// The FeatureManager feature row shortcut menu: a pure, DOM-free model.
//
// SolidWorks' FeatureManager opens a short menu on a feature row whose actions
// include suppress/unsuppress, rollback/roll-forward and delete feature. This
// build owns the corresponding commands (`FEATURESUPPRESS`,
// `FEATUREUNSUPPRESS`, `ROLLBACK`, `ROLLFORWARD`, `FEATUREDELETE`), so the menu
// exposes them through the established builders and nothing invented.
//
// The `feature.edit` item is chrome-local: it carries no command. The
// tree body preloads the row's order/current value into the existing edit strip
// and focuses it; the user still presses the existing Rebuild button to run
// `FEATUREEDIT`. Enabled only when the row has a usable order, like the rest.
//
// `feature.delete` is the last item: it preserves the five established actions
// in their existing order and places the destructive action after them, matching
// the official menu where Delete Feature trails the edit/suppress group. The
// model still builds the exact `FEATUREDELETE <order>` line through
// `featureDeleteCommand`; the tree opens its confirmation modal for this item
// instead of dispatching on the click, and only the modal's confirm reaches
// `cad_command`. The host still owns refusal and undo, and the tree refreshes
// from its answer.
//
// The model follows the same rule as the CAD shortcut menu: every item is
// always present with a stable id, and an action the row cannot address is
// `enabled: false` with `command: null`. A missing item would read as "this
// build has no suppress", which is a different and false claim.
//
// A row addresses an order only when `order` is a non-negative safe integer; a
// body row (`order: null`) or a malformed order therefore produces six
// disabled items and never fabricates `FEATURESUPPRESS 0`.
//
// Each row carries one established glyph from the shared inline icon set
// (`eyeOff`, `eye`, `undo`, `redo`, `pencil`, `trash`). The icon is
// presentation only: the shared ContextMenu passes the name straight to `Icon`,
// so no command, key, enabled rule or order changes. `trash` reads as "remove
// this row" at the toolbar's 14px, while the command's catalog glyph stays its
// own choice.
import type { ContextMenuModel, ContextMenuItem } from '../../commands/context-menu.ts';
import type { MechanicalRow } from './tree.ts';
import {
  featureRollbackCommand,
  featureRollforwardCommand,
  featureSuppressCommand,
} from './tree.ts';
import { featureDeleteCommand } from './feature-ops.ts';

/** The menu's one section id (stable: tests and CSS may key on it). */
export const FEATURE_MENU_SECTION = 'feature';

/** Item ids, in rendering order. Stable: tests and the run path key on them. */
export const FEATURE_MENU_ITEMS = Object.freeze({
  suppress: 'feature.suppress',
  unsuppress: 'feature.unsuppress',
  rollback: 'feature.rollback',
  rollforward: 'feature.rollforward',
  edit: 'feature.edit',
  delete: 'feature.delete',
});

/** Whether a row's order can address a feature command. */
function usableOrder(row: MechanicalRow): number | null {
  const order = row.order;
  return typeof order === 'number' && Number.isSafeInteger(order) && order >= 0 ? order : null;
}

/**
 * Build the six-item feature menu for one row.
 *
 * The command is the builder's answer when the order is usable and `null`
 * otherwise; it is never coerced to a string. `enabled` additionally respects
 * the row's current status, so an applied feature offers Suppress and a
 * suppressed one offers Unsuppress. The `edit` item is chrome-local and always
 * carries `command: null`; it is enabled only when the order is usable.
 * The `delete` item is enabled only when the same order also builds a
 * `FEATUREDELETE` line.
 */
export function buildFeatureMenu(row: MechanicalRow): ContextMenuModel {
  const order = usableOrder(row);
  const suppressed = row.status === 'suppressed';
  const suppressCommand = order === null ? null : featureSuppressCommand(order, true);
  const unsuppressCommand = order === null ? null : featureSuppressCommand(order, false);
  const rollbackCommand = order === null ? null : featureRollbackCommand(order);
  const rollforwardCommand = order === null ? null : featureRollforwardCommand();
  const deleteCommand = order === null ? null : featureDeleteCommand(order);

  const items: ContextMenuItem[] = [
    {
      id: FEATURE_MENU_ITEMS.suppress,
      key: 'mechanical.tree.suppress',
      command: suppressCommand,
      enabled: suppressCommand !== null && !suppressed,
      icon: 'eyeOff',
    },
    {
      id: FEATURE_MENU_ITEMS.unsuppress,
      key: 'mechanical.tree.unsuppress',
      command: unsuppressCommand,
      enabled: unsuppressCommand !== null && suppressed,
      icon: 'eye',
    },
    {
      id: FEATURE_MENU_ITEMS.rollback,
      key: 'mechanical.tree.rollback',
      command: rollbackCommand,
      enabled: rollbackCommand !== null,
      icon: 'undo',
    },
    {
      id: FEATURE_MENU_ITEMS.rollforward,
      key: 'mechanical.tree.rollforward',
      command: rollforwardCommand,
      enabled: rollforwardCommand !== null,
      icon: 'redo',
    },
    {
      id: FEATURE_MENU_ITEMS.edit,
      key: 'mechanical.tree.menu.edit_feature',
      command: null,
      enabled: order !== null,
      icon: 'pencil',
    },
    {
      id: FEATURE_MENU_ITEMS.delete,
      key: 'feature.ops.delete',
      command: deleteCommand,
      enabled: deleteCommand !== null,
      icon: 'trash',
    },
  ];

  return { sections: [{ id: FEATURE_MENU_SECTION, items }] };
}

/**
 * The command to dispatch for one menu item id on this row, or `null` when the
 * item is absent, disabled, or carries no command.
 *
 * Kept pure and separate so the component never re-derives the enabled rule
 * and a disabled row can never be coerced into a command.
 */
export function featureMenuCommand(itemId: string, row: MechanicalRow): string | null {
  const item = buildFeatureMenu(row).sections
    .flatMap(section => section.items)
    .find(entry => entry.id === itemId);
  if (!item || item.enabled !== true || item.command === null) return null;
  return item.command;
}
