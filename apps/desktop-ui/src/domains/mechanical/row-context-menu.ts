// The FeatureManager component/body row shortcut menu: a pure, DOM-free model.
//
// Component and body rows have no feature order, so the feature menu (suppress,
// rollback, edit, delete) cannot address them. Instead they share the real
// selection actions the selection context toolbar already offers: appearance
// (`MATERIALS`), hide (`HIDEOBJECTS`), zoom (`ZOOM OBJECT`) and the chrome-local
// properties palette. The first three carry a router command; properties carries
// no command (`null`) because `PROPERTIES` is a shell action the component runs
// through `runAction`, never through `runCommand`. Every entry is always present
// with a stable id; a command the shell refuses to admit right now is
// `enabled: false` and the shared overlay renders it disabled. The properties
// palette is chrome-local: it is enabled only when the carrier offers palettes
// (`palettesAvailable`), defaults to true for the real host, and needs no
// command gate. No new command, IPC, storage key or catalog key is introduced
// here.
//
// The icon names are the same established glyphs the context toolbar uses
// (`palette`, `eyeOff`, `fit`, `properties`); `ContextMenuItem.icon` is
// presentation only.
import type { ContextMenuModel, ContextMenuItem } from '../../commands/context-menu.ts';
import type { MechanicalRow } from './tree.ts';

/** The menu's one section id (stable: tests and CSS may key on it). */
export const ROW_CONTEXT_MENU_SECTION = 'row';

/** Item ids, in rendering order. Stable: tests and the run path key on them. */
export const ROW_CONTEXT_MENU_ITEMS = Object.freeze({
  appearance: 'row.appearance',
  hide: 'row.hide',
  zoom: 'row.zoom',
  properties: 'mechanical.row_menu.properties',
});

/** The shell admission rule the model reads (`shell.canCommand`). */
export type RowContextMenuAdmission = (command: string) => boolean;

/** Only real component and body rows get this menu; features keep their own. */
export function isRowContextMenuTarget(row: MechanicalRow): boolean {
  return row.kind === 'component' || row.kind === 'body';
}

/**
 * Build the four-item component/body menu, or `null` for any other row kind.
 *
 * Each command item carries its real command even when currently refused;
 * `enabled` comes from the shared shell admission, so the row is only
 * actionable when the same gate the ribbon and toolbar use would admit it. The
 * trailing properties entry is a chrome-local palette action: it has no router
 * command and is enabled only when the carrier offers palettes (the same
 * `palettesAvailable` rule the selection context toolbar uses; callers that
 * omit the flag get the real-host default, `true`).
 */
export function buildRowContextMenu(
  row: MechanicalRow,
  canCommand: RowContextMenuAdmission,
  palettesAvailable = true,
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
    {
      id: ROW_CONTEXT_MENU_ITEMS.properties,
      key: 'properties.panel',
      command: null,
      enabled: palettesAvailable === true,
      icon: 'properties',
    },
  ];
  return { sections: [{ id: ROW_CONTEXT_MENU_SECTION, items }] };
}

/**
 * Whether an item id is the chrome-local properties palette entry.
 *
 * The component uses this to route the entry through `shell.runAction` instead
 * of the command funnel; the model keeps `command: null` so no caller can send
 * it to the router by accident.
 */
export function isRowContextMenuProperties(itemId: string): boolean {
  return itemId === ROW_CONTEXT_MENU_ITEMS.properties;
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
