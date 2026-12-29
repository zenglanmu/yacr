// The collapsed ribbon as an AutoCAD-classic menu bar.
//
// Collapsing used to leave the tab strip standing over empty space: the "File"
// tab read as the selected tab of a band that was not there. This component
// replaces that row with the thing AutoCAD's simplified ribbon actually shows —
// a menu bar. The tab names become top-level menus, each menu is built from that
// tab's own `RIBBON_TABS` panels (through `ribbonMenuEntriesFor`), a panel with
// many items becomes a submenu, and an item that owns variants opens one more
// submenu. Nothing here is a second definition of the ribbon: the same model,
// the same carrier reduction (`offeredPanels`/`offeredItems`), and the same
// dispatch and refusal helpers the expanded band uses (`runItem`, `itemEnabled`,
// `unavailable` from `Ribbon.tsx`). A tool that is disabled in the band is
// disabled in the menu, worded by the same sentence, and running one reaches the
// host by the identical path.
//
// Shape, and why it is the same row as the tab strip:
//
//   * **One 26px row** (`--ribbon-bar-h`, shared with `.ribbon__tabs`). The host
//     samples the CAD partition rect from this chrome, so the collapsed and
//     expanded rows must measure the same; a shared token is what makes drift
//     impossible.
//   * **The dropdown is an in-DOM overlay**, exactly like `ContextMenu`: fixed
//     position, no portal and no backdrop, clamped/flipped inside the window by
//     the same `placeContextMenu` helper. It paints over the drawing (the ribbon
//     lifts its own stacking order while a menu is open) and changes no layout
//     height, so the partition rect is untouched by opening or closing it.
//
// Keyboard model: the menubar row is a `menubar`; ArrowDown opens a menu,
// ArrowLeft/Right walk the triggers while closed; inside a menu ArrowDown/Up
// move over the operable rows only, Home/End jump, Enter/Space run or open a
// submenu, ArrowRight opens a submenu, ArrowLeft closes the deepest level,
// Escape closes one level per press and finally returns focus to the trigger,
// and Tab closes everything. The listener is installed in the capture phase so
// the menu owns Escape while it is open (the shell's tool-cancel Escape never
// fires for the same press).
//
// Pointer model: click a trigger to open or close it, hover another trigger
// while a menu is open to switch menus (AutoCAD behaviour), hover a row to
// highlight it, click to run or open its submenu. Resting on a submenu parent
// opens its flyout after a short intent delay (`RIBBON_MENU_HOVER_OPEN_MS`), the
// Windows/AutoCAD convention; hovering any other row (a sibling leaf, a caption,
// another parent) retires the flyout that row did not own. A press outside, a
// window blur or a window resize dismisses without consuming the press.
import { useEffect, useLayoutEffect, useRef, useState } from 'react';
import type { ReactNode } from 'react';
import { Icon } from '../icons.tsx';
import type { IconName } from '../icons.tsx';
import { IconButton } from './primitives.tsx';
import { useRibbonTabContextMenu } from './RibbonTabContextMenu.tsx';
import { itemEnabled, runItem } from './Ribbon.tsx';
import { MenuSurface } from './RibbonMenuSurface.tsx';
import { itemView, levelViews, rectOf, tabViews } from './ribbon-menu-views.ts';
import type { AnchorRect, MenubarState, RowView } from './ribbon-menu-views.ts';
import { useI18n, useShell } from '../context.ts';
import type { ShellValue } from '../context.ts';
import type { Translator } from '../i18n.ts';
import { RIBBON_TABS } from '../ribbon/ribbon-model.ts';
import type { RibbonItem, RibbonTab } from '../ribbon/ribbon-model.ts';
import { ribbonMenuEntriesFor, ribbonMenuFlyoutAnchor, ribbonMenuMaxHeight, RIBBON_MENU_HOVER_OPEN_MS } from '../ribbon/ribbon-menu.ts';
import { edgeEnabledIndex, nextEnabledIndex } from '../commands/context-menu.ts';
import type { MenuPlacement } from '../commands/context-menu.ts';
import { RibbonMenuBar } from "./props.tsx";
import type { RibbonMenuBarProps } from "./props.tsx";
export { RibbonMenuBar } from "./props.tsx";
export type { RibbonMenuBarProps } from "./props.tsx";
