// The layout tab strip's menus: the 2024 hamburger layout menu, the layout
// name right-click menu and the two-step delete confirmation (pure data).
//
// Uses the shared `ContextMenu` shape so the layout strip gets the same
// dismiss/keyboard behaviour as the layer-row and CAD shortcut menus. Every
// item is a stable id plus a catalog key; `LayoutTabs` maps them onto the
// existing `SPACE`/`MODEL`/`LAYOUT RENAME`/`LAYOUT DELETE` selectors and the
// inline new-layout form. `Delete…` is a two-step menu so a destructive press
// is never one click away.
//
// Every official AutoCAD 2024 entry stays visible in the official order; an
// entry this build has no model or command for is disabled with a `pendingKey`
// refusal sentence, never dropped and never given a fake action. Real entries
// carry the exact string they dispatch. The bottom layout list is built from
// the same real `LayoutTabView[]` the strip renders, so it never invents a
// layout.
import type { ContextMenuModel, ContextMenuItem, ContextMenuSection } from '../commands/context-menu.ts';
import type { LayoutTabView } from './layout-tabs.ts';
import { MODEL_SPACE_COMMAND } from './layout-tabs.ts';

export const LAYOUT_MENU_IDS = Object.freeze({
  activate: 'layout.activate',
  rename: 'layout.rename',
  copy: 'layout.copy',
  delete: 'layout.delete',
  pageSetupManager: 'layout.page_setup_manager',
  create: 'layout.create',
  plot: 'layout.plot',
  export: 'layout.export',
  activateModelTab: 'layout.activate_model_tab',
  activatePrevious: 'layout.activate_previous',
  moveOrCopy: 'layout.move_or_copy',
  selectAllLayouts: 'layout.select_all_layouts',
  publishSelected: 'layout.publish_selected',
  draftingStandardSetup: 'layout.drafting_standard_setup',
  importAsSheet: 'layout.import_as_sheet',
  exportToModel: 'layout.export_to_model',
  fromTemplate: 'layout.from_template',
  dockAboveStatusBar: 'layout.dock_above_status_bar',
  dockInlineStatusBar: 'layout.dock_inline_status_bar',
  deleteYes: 'layout.delete_yes',
  deleteNo: 'layout.delete_no',
});

/** Prefix of a bottom layout-list row id (`layout.switch.model` / `layout.switch.<id>`). */
export const LAYOUT_SWITCH_PREFIX = 'layout.switch.';

/** The stable menu id of a real tab row in the bottom layout list. */
export function layoutSwitchItemId(tab: LayoutTabView): string {
  return tab.id === null ? `${LAYOUT_SWITCH_PREFIX}model` : `${LAYOUT_SWITCH_PREFIX}${tab.id}`;
}

/**
 * The layout ids the "Publish Selected Layouts..." row preselects in the
 * Publish Sheets dialog.
 *
 * The row opens the same dialog bare `PUBLISH` opens, with the layout the menu
 * belongs to already checked: the right-clicked tab (tab menu) or the active
 * tab (hamburger). The model tab is not a sheet, so it returns `null` and the
 * dialog keeps its default selection (every paper layout, status order).
 */
export function layoutPublishPreselection(
  tab: LayoutTabView | null | undefined,
): readonly number[] | null {
  if (!tab || tab.id === null) return null;
  return [tab.id];
}

/**
 * The label key of a bottom layout-list row. Model and an unnamed layout use
 * catalog keys; a real layout's name is its own label (the translator returns
 * an unknown key verbatim, so the user's drawing text is never replaced by an
 * invented catalog string).
 */
export function layoutSwitchLabelKey(tab: LayoutTabView): string {
  if (tab.id === null) return 'layout.tab.model';
  const name = tab.name?.trim() ?? '';
  return name.length > 0 ? name : 'layout.tab.unnamed';
}

function item(id: string, key: string, enabled: boolean, command: string | null = null): ContextMenuItem {
  return { id, key, command, enabled };
}

function pendingItem(id: string, key: string, pendingKey: string): ContextMenuItem {
  return { id, key, command: null, enabled: false, pendingKey };
}

/** The real layout rows at the bottom of both menus (model first, host order after). */
function switchItems(tabs: readonly LayoutTabView[] | undefined): ContextMenuItem[] {
  if (!tabs || tabs.length === 0) return [];
  return tabs.map(tab => ({
    id: layoutSwitchItemId(tab),
    key: layoutSwitchLabelKey(tab),
    command: tab.command,
    enabled: tab.active || tab.command !== null,
    checked: tab.active,
  }));
}

export interface LayoutOutputAdmission {
  readonly plot: boolean;
  readonly export: boolean;
}

export interface LayoutTabMenuOptions extends LayoutOutputAdmission {
  /** Real tabs (model + layouts) for the bottom layout list and Model tab state. */
  readonly tabs?: readonly LayoutTabView[];
  /** The tab that was active before the current one (local history). */
  readonly previous?: LayoutTabView | null;
}

/**
 * The layout-name right-click menu.
 *
 * Existing real entries keep their relative order (Activate, Rename, Copy,
 * Delete, Page Setup Manager, Plot, Export, New); the official 2024 entries
 * are inserted at their official relative positions. Pending entries are
 * disabled and explain themselves through `pendingKey`; the layout list at the
 * bottom is a real switch section when `tabs` is supplied.
 */
export function layoutTabMenu(
  tab: LayoutTabView,
  canCreate: boolean,
  output: LayoutTabMenuOptions = { plot: true, export: true },
): ContextMenuModel {
  const paper = tab.id !== null && tab.supported;
  const tabs = output.tabs;
  const modelTab = tabs?.find(candidate => candidate.id === null) ?? null;
  const modelEnabled = modelTab === null
    ? tab.id !== null
    : !modelTab.active && modelTab.command !== null;
  const previous = output.previous ?? null;
  const previousCommand = previous !== null && !previous.active ? previous.command : null;
  const rows = switchItems(tabs);
  const sections: ContextMenuSection[] = [
    {
      id: 'layout.manage',
      items: [
        item(LAYOUT_MENU_IDS.activate, 'layout.menu.activate', tab.supported && tab.command !== null),
        item(LAYOUT_MENU_IDS.rename, 'layout.menu.rename', paper),
        item(LAYOUT_MENU_IDS.copy, 'layout.menu.copy', paper),
        item(LAYOUT_MENU_IDS.delete, 'layout.menu.delete', paper),
        // Official 2024 order after Delete: Move or Copy..., Select All Layouts,
        // Activate Previous Layout, Activate Model Tab, then Page Setup Manager...
        pendingItem(LAYOUT_MENU_IDS.moveOrCopy, 'layout.menu.move_or_copy', 'layout.menu.pending.move_or_copy'),
        pendingItem(
          LAYOUT_MENU_IDS.selectAllLayouts,
          'layout.menu.select_all_layouts',
          'layout.menu.pending.select_all_layouts',
        ),
        item(
          LAYOUT_MENU_IDS.activatePrevious,
          'layout.menu.activate_previous',
          previousCommand !== null,
          previousCommand,
        ),
        item(
          LAYOUT_MENU_IDS.activateModelTab,
          'layout.menu.activate_model_tab',
          modelEnabled,
          modelEnabled ? MODEL_SPACE_COMMAND : null,
        ),
        // The official 2024 layout context menu places Page Setup Manager...
        // above Plot...; it is real in every tab state (the Manager itself
        // reports the no-document state).
        item(LAYOUT_MENU_IDS.pageSetupManager, 'layout.menu.page_setup_manager', true),
      ],
    },
    {
      id: 'layout.output',
      items: [
        item(LAYOUT_MENU_IDS.plot, 'file.plot', output.plot, 'PLOT'),
        // Official 2024 order after Plot...: Publish Selected Layouts...,
        // Drafting Standard Setup..., Import Layout as Sheet..., Export Layout
        // to Model... . Publish Selected Layouts... opens the Publish Sheets
        // dialog with this tab preselected (the dialog owns the actual submit);
        // Export keeps its real file-export action at the end.
        item(LAYOUT_MENU_IDS.publishSelected, 'layout.menu.publish_selected', true),
        pendingItem(
          LAYOUT_MENU_IDS.draftingStandardSetup,
          'layout.menu.drafting_standard_setup',
          'layout.menu.pending.drafting_standard_setup',
        ),
        pendingItem(
          LAYOUT_MENU_IDS.importAsSheet,
          'layout.menu.import_as_sheet',
          'layout.menu.pending.import_as_sheet',
        ),
        pendingItem(
          LAYOUT_MENU_IDS.exportToModel,
          'layout.menu.export_to_model',
          'layout.menu.pending.export_to_model',
        ),
        item(LAYOUT_MENU_IDS.export, 'file.export', output.export, 'EXPORT'),
      ],
    },
    {
      id: 'layout.manage.new',
      items: [
        item(LAYOUT_MENU_IDS.create, 'layout.menu.new', canCreate),
      ],
    },
  ];
  if (rows.length > 0) sections.push({ id: 'layout.switch', items: rows });
  return { sections };
}

/**
 * The 2024 layout tab strip hamburger menu (left of the tabs).
 *
 * Official order: New Layout, From Template..., Page Setup Manager..., Select
 * All Layouts, Publish Selected Layouts..., Dock above Status Bar, Dock Inline
 * with Status Bar, then the real layout list. The dock entries are kept in
 * official order but disabled: this build has no docked-vs-inline strip model.
 */
export function layoutHamburgerMenu(
  tabs: readonly LayoutTabView[] | undefined,
  canCreate: boolean,
): ContextMenuModel {
  const sections: ContextMenuSection[] = [
    {
      id: 'layout.hamburger.create',
      items: [
        item(LAYOUT_MENU_IDS.create, 'layout.menu.new_layout', canCreate),
        pendingItem(LAYOUT_MENU_IDS.fromTemplate, 'layout.menu.from_template', 'layout.menu.pending.from_template'),
      ],
    },
    {
      id: 'layout.hamburger.manage',
      items: [
        item(LAYOUT_MENU_IDS.pageSetupManager, 'layout.menu.page_setup_manager', true),
        pendingItem(
          LAYOUT_MENU_IDS.selectAllLayouts,
          'layout.menu.select_all_layouts',
          'layout.menu.pending.select_all_layouts',
        ),
        // Publish Selected Layouts... opens the Publish Sheets dialog with the
        // active paper layout preselected (LayoutTabs resolves it from the tab
        // list; the model tab leaves the dialog's default selection).
        item(LAYOUT_MENU_IDS.publishSelected, 'layout.menu.publish_selected', true),
      ],
    },
    {
      id: 'layout.hamburger.dock',
      items: [
        pendingItem(
          LAYOUT_MENU_IDS.dockAboveStatusBar,
          'layout.menu.dock_above_status_bar',
          'layout.menu.pending.dock',
        ),
        pendingItem(
          LAYOUT_MENU_IDS.dockInlineStatusBar,
          'layout.menu.dock_inline_status_bar',
          'layout.menu.pending.dock',
        ),
      ],
    },
  ];
  const rows = switchItems(tabs);
  if (rows.length > 0) sections.push({ id: 'layout.switch', items: rows });
  return { sections };
}

/** Second-step delete confirmation menu (Delete layout / Cancel). */
export function layoutDeleteConfirmMenu(): ContextMenuModel {
  return {
    sections: [
      {
        id: 'layout.delete_confirm',
        items: [
          item(LAYOUT_MENU_IDS.deleteYes, 'layout.delete_yes', true),
          item(LAYOUT_MENU_IDS.deleteNo, 'dialog.options.cancel', true),
        ],
      },
    ],
  };
}
