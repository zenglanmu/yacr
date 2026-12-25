// The mechanical left Manager Pane's real primary tabs.
//
// One source of truth for the four managers the strip and the Customize
// Manager Pane Tabs dialog both walk: FeatureManager Design Tree,
// PropertyManager, ConfigurationManager and DisplayManager. The ids are the
// registered tray panel ids, the labels reuse the existing manager catalog
// keys and the glyphs are the established view/properties/layers/palette line
// icons. There is no DimXpertManager row because this build has no such
// manager; the reference image's fifth row is deliberately not fabricated.
//
// This module is pure data and the two small menu-row builders. It names no
// command, IPC, storage or React dependency; the session visibility store and
// the tray/dialog components consume it.
import type { ContextMenuModel, ContextMenuItem } from '../../commands/context-menu.ts';
import type { IconName } from '../../icons.tsx';

/** One real primary manager tab on the left strip. */
export interface MechanicalManagerTab {
  /** The registered tray panel id (`mechanical.tree`, …). */
  readonly id: string;
  /** Existing catalog key naming the manager. */
  readonly labelKey: string;
  /** Shared line glyph shown on the icon-only strip. */
  readonly icon: IconName;
}

/** The four primary managers in reference strip order. */
export const MECHANICAL_MANAGER_TABS: readonly MechanicalManagerTab[] = Object.freeze(
  [
    { id: 'mechanical.tree', labelKey: 'mechanical.manager.feature', icon: 'view' },
    { id: 'mechanical.properties', labelKey: 'mechanical.manager.property', icon: 'properties' },
    { id: 'mechanical.configurations', labelKey: 'mechanical.manager.configuration', icon: 'layers' },
    { id: 'mechanical.display', labelKey: 'mechanical.manager.display', icon: 'palette' },
  ].map(tab => Object.freeze(tab as MechanicalManagerTab)),
);

/** Stable menu row id for the Customize Manager Pane Tabs action. */
export const MECHANICAL_MANAGER_CUSTOMIZE_ITEM_ID = 'manager-tabs.customize';

/** Catalog key shared by the menu row and the dialog title. */
export const MECHANICAL_MANAGER_CUSTOMIZE_KEY = 'mechanical.manager.customize';

/** Catalog key naming the Customize Manager Pane Tabs dialog. */
export const MECHANICAL_MANAGER_CUSTOMIZE_TABS_KEY = 'mechanical.manager.customize_tabs';

/** The context menu's one section id (stable for tests and styling). */
export const MECHANICAL_MANAGER_MENU_SECTION = 'manager-tabs';

/** Structural match for `ContextMenuItem`; an action, never a command. */
export interface MechanicalManagerCustomizeItem {
  readonly id: string;
  readonly key: string;
  readonly command: null;
  readonly enabled: true;
  readonly icon: 'settings';
}

/** Whether an id names one of the real primary manager tabs. */
export function isPrimaryManagerTab(id: string): boolean {
  return MECHANICAL_MANAGER_TABS.some(tab => tab.id === id);
}

/**
 * The primary manager tabs a session hides, in registered order.
 *
 * Unknown ids in `hidden` are ignored, so the strip can never lose a tab it
 * does not know about; an empty or absent set returns the full frozen list.
 */
export function visibleManagerTabs(
  hidden: ReadonlySet<string> | null | undefined,
): readonly MechanicalManagerTab[] {
  if (!hidden || hidden.size === 0) return MECHANICAL_MANAGER_TABS;
  return MECHANICAL_MANAGER_TABS.filter(tab => !hidden.has(tab.id));
}

/**
 * The single "Customize..." row shown by the Manager Pane tab shortcut menu.
 * It is always enabled, carries no CAD command and is not a checkable state;
 * the tray opens the dialog when the row runs.
 */
export function managerTabCustomizeItem(): MechanicalManagerCustomizeItem {
  return {
    id: MECHANICAL_MANAGER_CUSTOMIZE_ITEM_ID,
    key: MECHANICAL_MANAGER_CUSTOMIZE_KEY,
    command: null,
    enabled: true,
    icon: 'settings',
  };
}

/** The one-section context menu for a Manager Pane tab right-click. */
export function managerTabContextMenu(): ContextMenuModel {
  const items: ContextMenuItem[] = [managerTabCustomizeItem()];
  return { sections: [{ id: MECHANICAL_MANAGER_MENU_SECTION, items }] };
}
