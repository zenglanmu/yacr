// The FeatureManager component/body row shortcut menu: a pure, DOM-free model.
//
// Component and body rows have no feature order, so the feature menu (suppress,
// rollback, edit, delete) cannot address them. Instead they share the three real
// selection actions the selection context toolbar already offers: appearance
// (`MATERIALS`), hide (`HIDEOBJECTS`) and zoom (`ZOOM OBJECT`). Every entry is
// always present with a stable id; an action the shell refuses to admit right
// now is `enabled: false` and the shared overlay renders it disabled. No new
// command, IPC, storage key or catalog key is introduced here.
//
// The icon names are the same established glyphs the context toolbar uses
// (`palette`, `eyeOff`, `fit`); `ContextMenuItem.icon` is presentation only.
import type { ContextMenuModel, ContextMenuItem } from '../../commands/context-menu.ts';
import type { MechanicalRow } from './tree.ts';

/** The menu's one section id (stable: tests and CSS may key on it). */
export const ROW_CONTEXT_MENU_SECTION = 'row';

/** Item ids, in rendering order. Stable: tests and the run path key on them. */
export const ROW_CONTEXT_MENU_ITEMS = Object.freeze({
  appearance: 'row.appearance',
  hide: 'row.hide',
  zoom: 'row.zoom',
});

/** The shell admission rule the model reads (`shell.canCommand`). */
export type RowContextMenuAdmission = (command: string) => boolean;

/** Only real component and body rows get this menu; features keep their own. */
export function isRowContextMenuTarget(row: MechanicalRow): boolean {
  return row.kind === 'component' || row.kind === 'body';
}

/**
 * Build the three-item component/body menu, or `null` for any other row kind.
 *
 * Each item carries its real command even when currently refused; `enabled`
 * comes from the shared shell admission, so the row is only actionable when
 * the same gate the ribbon and toolbar use would admit it.
 */
export function buildRowContextMenu(
  row: MechanicalRow,
  canCommand: RowContextMenuAdmission,
): ContextMenuModel | null {
  if (!isRowContextMenuTarget(row)) return null;
  const enabled = (command: string): boolean => canCommand(command) === true;
  const items: ContextMenuItem[] = [
    {
      id: ROW_CONTEXT_MENU_ITEMS.appearance,
      key: 'mechanical.item.appearance',
      command: 'MATERIALS',
      enabled: enabled('MATERIALS'),
      icon: 'palette',
    },
    {
      id: ROW_CONTEXT_MENU_ITEMS.hide,
      key: 'draw.kind.hideobjects',
      command: 'HIDEOBJECTS',
      enabled: enabled('HIDEOBJECTS'),
      icon: 'eyeOff',
    },
    {
      id: ROW_CONTEXT_MENU_ITEMS.zoom,
      key: 'toolbar.zoom_object',
      command: 'ZOOM OBJECT',
      enabled: enabled('ZOOM OBJECT'),
      icon: 'fit',
    },
  ];
  return { sections: [{ id: ROW_CONTEXT_MENU_SECTION, items }] };
}

/**
 * The command to dispatch for one item id on this row, or `null` when the row
 * is not a component/body, the item is absent, disabled, or carries no command.
 *
 * The component uses this at activation time so a disabled row can never be
 * coerced into a command by a stale click.
 */
export function rowContextMenuCommand(
  itemId: string,
  row: MechanicalRow,
  canCommand: RowContextMenuAdmission,
): string | null {
  const model = buildRowContextMenu(row, canCommand);
  if (model === null) return null;
  const item = model.sections
    .flatMap(section => section.items)
    .find(entry => entry.id === itemId);
  if (!item || item.enabled !== true || item.command === null) return null;
  return item.command;
}
