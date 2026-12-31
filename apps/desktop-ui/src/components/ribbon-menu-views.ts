// The collapsed ribbon's menu view model, split out of `RibbonMenuBar.tsx` so
// that file stays under the code-file ceiling. Pure functions: one tab's rows
// (captions from the tab's own panels, big panels as submenus, an item's variants
// as its submenu), the row ids and the one refusal sentence a row carries. The
// component owns all open/active state; nothing here closes over it.
import type { ShellValue } from '../context.ts';
import type { Translator } from '../i18n.ts';
import { itemEnabled, unavailable } from './Ribbon.tsx';
import type { RibbonItem, RibbonTab } from '../ribbon/ribbon-model.ts';
import { ribbonMenuEntriesFor, panelStartsGroup } from '../ribbon/ribbon-menu.ts';
import type { RibbonMenuEntry, RibbonMenuRow } from '../ribbon/ribbon-menu.ts';

/** One row rectangle the overlay hangs from (a trigger or a parent row). */
export interface AnchorRect {
  readonly left: number;
  readonly right: number;
  readonly top: number;
  readonly bottom: number;
}

/** The open menu state: which tab, and the chain of open submenus. */
export interface MenubarState {
  /** Index into `RIBBON_TABS`. */
  readonly tab: number;
  /** Anchors, one per open level: the trigger, then each opened row. */
  readonly anchors: readonly AnchorRect[];
  /** The row index that opened each deeper level (length = levels - 1). */
  readonly path: readonly number[];
  /** The active row index per level (length = levels). */
  readonly active: readonly number[];
}

/**
 * One rendered row of a menu level.
 *
 * `enabled` is **operable**, not "this command can run": a submenu parent whose
 * own command is refused stays reachable because its children are the point of
 * the row (the band keeps the caret live for the same reason). A leaf row is
 * operable exactly when `itemEnabled` admits it, so the arrow keys only ever
 * land on something the user can act on.
 */
export interface RowView {
  /** Unique DOM id (the level is part of it, so `aria-activedescendant` is exact). */
  readonly id: string;
  readonly kind: 'caption' | 'item' | 'panel';
  /** The catalog key of the label (item label, panel title, or caption). */
  readonly labelKey: string;
  /** Literal text (plugin contribution or dynamic resolver); wins over `labelKey`. */
  readonly label?: string;
  readonly item?: RibbonItem;
  /** Rows this row opens, when it is a submenu parent. */
  readonly children: readonly RibbonMenuRow[];
  readonly enabled: boolean;
  readonly hasSubmenu: boolean;
  /**
   * Present only for a checkable row (`aria-checked`); absent on every other
   * row, which keeps the plain `menuitem` role for all other domains.
   */
  readonly checked?: boolean;
  /**
   * The display label of the row's active shortcut binding when the caller
   * supplied a `menuShortcut` resolver. Absent on every row of a menu that
   * passes none, so other domains gain no shortcut DOM.
   */
  readonly shortcut?: string;
  /**
   * Whether a separator rule belongs above this row: a caption starts a group,
   * and so does the first row of a section whose caption was suppressed (see
   * `RibbonMenuEntry.caption`), so dropping a header never glues two groups
   * together. A `panel` row opens a group only when it follows an inline
   * section — consecutive submenu rows are one block (see `panelStartsGroup`).
   */
  readonly startsGroup: boolean;
}

/** The layout facts a menu level needs from its parent row. */
export function rectOf(node: Element | null): AnchorRect {
  if (!node || typeof node.getBoundingClientRect !== 'function') {
    return { left: 0, right: 0, top: 0, bottom: 0 };
  }
  const rect = node.getBoundingClientRect();
  return { left: rect.left, right: rect.right, top: rect.top, bottom: rect.bottom };
}

/** The row id for one position of one level. */
export function rowId(depth: number, index: number): string {
  return `ribbon-menu-${depth}-${index}`;
}

/** An item as a row, with the item's own variants as its submenu. */
export function itemView(
  shell: ShellValue,
  row: RibbonMenuRow,
  depth: number,
  index: number,
  startsGroup = false,
  menuChecked?: (item: RibbonItem) => boolean | undefined,
  menuShortcut?: (item: RibbonItem) => string | undefined,
  menuLabel?: (item: RibbonItem) => string | undefined,
): RowView {
  const hasSubmenu = row.children.length > 0;
  const checked = menuChecked?.(row.item);
  const shortcut = menuShortcut?.(row.item);
  const label = row.item.label ?? menuLabel?.(row.item);
  return {
    id: rowId(depth, index),
    kind: 'item',
    labelKey: row.item.labelKey,
    ...(label === undefined ? {} : { label }),
    item: row.item,
    children: row.children,
    // A submenu parent stays operable even when its own command is refused: the
    // refusal belongs to the one row, and its children keep their own gates.
    enabled: itemEnabled(shell, row.item) || hasSubmenu,
    hasSubmenu,
    ...(checked === undefined ? {} : { checked }),
    ...(shortcut === undefined || shortcut === '' ? {} : { shortcut }),
    startsGroup,
  };
}

/**
 * The rows of one menu level.
 *
 * A tab level interleaves inline panel sections (a caption, then their rows) and
 * submenu-parent rows for the big panels. Every deeper level is just item rows:
 * a panel's items, or an item's variants.
 */
export function levelViews(
  shell: ShellValue,
  tabs: readonly RibbonTab[],
  tabIndex: number,
  path: readonly number[],
  menuChecked?: (item: RibbonItem) => boolean | undefined,
  menuShortcut?: (item: RibbonItem) => string | undefined,
  menuLabel?: (item: RibbonItem) => string | undefined,
): RowView[][] {
  const tab = tabs[tabIndex];
  if (!tab) return [];
  const entries = ribbonMenuEntriesFor(tab, shell.palettesAvailable);
  const levels: RowView[][] = [tabViews(shell, entries, 0, menuChecked, menuShortcut, menuLabel)];
  for (const index of path) {
    const view = levels[levels.length - 1][index];
    if (!view?.hasSubmenu) break;
    const depth = levels.length;
    levels.push(view.children.map((row, position) => itemView(shell, row, depth, position, false, menuChecked, menuShortcut, menuLabel)));
  }
  return levels;
}

/**
 * The top-level rows of one tab's menu: sections inline, big panels as submenus.
 *
 * A run of sibling panels is one visual block — a list of submenus — so only a
 * panel that follows an inline section opens a new group (`panelStartsGroup`);
 * hair-lining each of them would box three ordinary rows into three sections.
 */
export function tabViews(
  shell: ShellValue,
  entries: readonly RibbonMenuEntry[],
  depth: number,
  menuChecked?: (item: RibbonItem) => boolean | undefined,
  menuShortcut?: (item: RibbonItem) => string | undefined,
  menuLabel?: (item: RibbonItem) => string | undefined,
): RowView[] {
  const views: RowView[] = [];
  entries.forEach((entry, entryIndex) => {
    if (entry.kind === 'panel') {
      views.push({
        id: rowId(depth, views.length),
        kind: 'panel',
        labelKey: entry.titleKey,
        ...(entry.title === undefined ? {} : { label: entry.title }),
        children: entry.rows,
        enabled: entry.rows.length > 0,
        hasSubmenu: entry.rows.length > 0,
        startsGroup: panelStartsGroup(entries, entryIndex),
      });
      return;
    }
    // A caption suppressed by the projection (it would repeat the menu title,
    // or its first row already carries the panel's name) leaves its first row
    // to open the group instead, so the separator rule still separates this
    // section from the one before it.
    if (entry.caption) {
      views.push({
        id: rowId(depth, views.length),
        kind: 'caption',
        labelKey: entry.titleKey,
        ...(entry.title === undefined ? {} : { label: entry.title }),
        children: [],
        enabled: false,
        hasSubmenu: false,
        startsGroup: true,
      });
    }
    entry.rows.forEach((row, position) => {
      const startsGroup = !entry.caption && position === 0 && views.length > 0;
      views.push(itemView(shell, row, depth, views.length, startsGroup, menuChecked, menuShortcut, menuLabel));
    });
  });
  return views;
}

/**
 * The tooltip of one row: its full name plus its own limit, or the shared
 * refusal sentence for a row that cannot be operated.
 *
 * A row's label is ellipsized when the menu is narrow, so the tooltip names the
 * row again before its hint: a long panel or plugin label stays readable on
 * hover. Operability is `view.enabled`, not the row's own command admission: a
 * submenu parent whose own command is refused stays operable for its children
 * and must not word a refusal it does not have (the band's button follows the
 * same rule).
 */
export function rowTitle(t: Translator, shell: ShellValue, view: RowView): string | undefined {
  const item = view.item;
  const label = view.label ?? t(view.labelKey);
  if (!item) return label;
  if (!view.enabled) return unavailable(t, item, shell);
  const hint = item.hintKey ? t(item.hintKey) : undefined;
  return hint === undefined ? label : `${label} — ${hint}`;
}
