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


export interface RibbonMenuBarProps {
  /** Whether a menu is open, so the ribbon can lift its own stacking order. */
  readonly onMenuOpenChange?: (open: boolean) => void;
  /**
   * The menus to render. Defaults to the drafting `RIBBON_TABS`; a domain
   * profile (`concept`) passes its own transcription instead, so this component
   * is one menu renderer rather than a second definition.
   */
  readonly tabs?: readonly RibbonTab[];
  /**
   * Whether to draw the expand affordance. It is the collapsed-ribbon control,
   * so a domain whose top row is a real menu bar (not a collapsed band) hides
   * it instead of offering an expand that has nothing to expand.
   */
  readonly showExpand?: boolean;
  /** The catalog key of the menubar's accessible name. */
  readonly labelKey?: string;
  /**
   * Optional checked-state resolver for checkable rows (the concept Default
   * Tray submenu). Returning `undefined` keeps the row a plain `menuitem`;
   * other domains pass nothing, so their rows and roles are unchanged.
   */
  readonly menuChecked?: (item: RibbonItem) => boolean | undefined;
  /**
   * Optional shortcut-hint resolver for menu rows (the concept profile).
   * Returning `undefined` leaves the row exactly as before — no hint slot is
   * added — so other domains and the default AutoCAD menus keep their DOM.
   */
  readonly menuShortcut?: (item: RibbonItem) => string | undefined;
  /**
   * Optional dynamic-label resolver for menu rows (the concept Default Tray
   * submenu's Show/Hide row). Returning `undefined` leaves the row's catalog
   * label untouched; other domains pass nothing, so their rows and timing are
   * unchanged.
   */
  readonly menuLabel?: (item: RibbonItem) => string | undefined;
}

export function RibbonMenuBar({
  onMenuOpenChange,
  tabs = RIBBON_TABS,
  showExpand = true,
  labelKey = 'ribbon.menubar_label',
  menuChecked,
  menuShortcut,
  menuLabel,
}: RibbonMenuBarProps) {
  const { t } = useI18n();
  const shell = useShell();
  const triggers = useRef<(HTMLButtonElement | null)[]>([]);
  const [state, setState] = useState<MenubarState | null>(null);
  const ribbonTabMenu = useRibbonTabContextMenu(showExpand);

  const levels = state ? levelViews(shell, tabs, state.tab, state.path, menuChecked, menuShortcut, menuLabel) : [];
  // The keyboard listener is registered once per open state change; this ref is
  // how it reads the current rows without listing them in the effect deps (they
  // are rebuilt on every render, and re-registering per render would be churn).
  const levelsRef = useRef<RowView[][]>(levels);
  levelsRef.current = levels;

  // The ribbon reads this to add its `is-menu-open` stacking class: the overlay
  // has to paint above the document tabs and the workspace, which are later
  // siblings in the flex column.
  const open = state !== null;
  useEffect(() => {
    onMenuOpenChange?.(open);
    return open ? () => onMenuOpenChange?.(false) : undefined;
  }, [open, onMenuOpenChange]);

  const focusTrigger = (tabIndex: number | null | undefined) => {
    if (tabIndex === null || tabIndex === undefined) return;
    triggers.current[tabIndex]?.focus?.({ preventScroll: true });
  };

  // The pending hover open. One timer for the whole menu bar: only the row the
  // pointer is resting on may own it, so entering any other row (or leaving one)
  // clears it before a new one is scheduled.
  const hoverTimer = useRef<number | null>(null);
  const cancelHover = () => {
    if (hoverTimer.current === null) return;
    window.clearTimeout(hoverTimer.current);
    hoverTimer.current = null;
  };
  // A delayed hover open must never fire after the component is gone.
  useEffect(() => () => {
    if (hoverTimer.current !== null) window.clearTimeout(hoverTimer.current);
    hoverTimer.current = null;
  }, []);

  const closeAll = (restoreFocus: boolean) => {
    cancelHover();
    const tabIndex = state?.tab ?? null;
    setState(null);
    if (restoreFocus) focusTrigger(tabIndex);
  };

  const openTab = (tabIndex: number, node: Element | null, activateFirst: boolean) => {
    cancelHover();
    const tab = tabs[tabIndex];
    if (!tab) return;
    const rows = tabViews(shell, ribbonMenuEntriesFor(tab, shell.palettesAvailable), 0, menuChecked, menuShortcut, menuLabel);
    setState({
      tab: tabIndex,
      anchors: [rectOf(node)],
      path: [],
      active: [activateFirst ? edgeEnabledIndex(rows, 'first') : -1],
    });
  };

  const setActive = (depth: number, index: number) => {
    setState(previous => (previous
      ? { ...previous, active: previous.active.map((value, level) => (level === depth ? index : value)) }
      : previous));
  };

  // A keyboard move must be able to land on a row the level's height budget has
  // pushed out of view: the Draw flyout is taller than a 700px window, and the
  // active row is driven by `aria-activedescendant`, so the browser never
  // scrolls it in by itself. The flag keeps this to keyboard moves — a hover
  // lands on a row the pointer can already see, and scrolling there would be a
  // surprise.
  const revealActive = useRef(false);
  const moveActive = (depth: number, index: number) => {
    revealActive.current = true;
    setActive(depth, index);
  };
  /**
   * Bring the active row of the deepest level into view.
   *
   * `block: 'nearest'` scrolls the nearest scrollable ancestor — the menu
   * surface — and nothing else when the row is already visible, so the page
   * never moves and the level never changes position. This runs after layout so
   * the new `aria-activedescendant` row exists at its final geometry.
   */
  useLayoutEffect(() => {
    if (!revealActive.current) return;
    revealActive.current = false;
    if (!state) return;
    const depth = state.path.length;
    const index = state.active[depth] ?? -1;
    const id = levelsRef.current[depth]?.[index]?.id;
    if (!id) return;
    const node = typeof document === 'undefined' ? null : document.getElementById(id);
    node?.scrollIntoView?.({ block: 'nearest' });
  }, [state]);

  const closeDeepest = () => {
    cancelHover();
    setState(previous => (previous && previous.path.length > 0
      ? {
        ...previous,
        anchors: previous.anchors.slice(0, -1),
        path: previous.path.slice(0, -1),
        active: previous.active.slice(0, -1),
      }
      : previous));
  };

  /**
   * Collapse every level deeper than `depth`.
   *
   * A flyout belongs to exactly one parent row. The moment the pointer rests on
   * anything else (a sibling leaf, a caption, another parent), that flyout is no
   * longer what the pointer is pointing at, so it must not linger: this is the
   * pointer half of "one open chain per menu".
   */
  const closeDeeper = (depth: number) => {
    cancelHover();
    setState(previous => (previous && previous.path.length > depth
      ? {
        ...previous,
        anchors: previous.anchors.slice(0, depth + 1),
        path: previous.path.slice(0, depth),
        active: previous.active.slice(0, depth + 1),
      }
      : previous));
  };

  const openSubmenu = (depth: number, index: number, activateFirst: boolean) => {
    // An explicit activation (click, Enter, ArrowRight) opens at once and owns
    // the decision: a hover open still pending for another row must not fire
    // afterwards and replace it.
    cancelHover();
    const view = levels[depth]?.[index];
    if (!view?.hasSubmenu) return;
    const rows = view.children.map((row, position) => itemView(shell, row, depth + 1, position, false, menuChecked, menuShortcut, menuLabel));
    const rowNode = typeof document === 'undefined' ? null : document.getElementById(view.id);
    // A flyout abuts the **surface** it springs from, never the row inside it:
    // the row ends inside the parent's padding, so a row-anchored flyout would
    // cover the parent's border, its shadow and its bottom-right corner.
    const surfaceNode = rowNode?.closest?.('.ribbon-menu') ?? null;
    const anchor = ribbonMenuFlyoutAnchor(rectOf(rowNode), rectOf(surfaceNode));
    setState(previous => (previous
      ? {
        ...previous,
        anchors: [...previous.anchors.slice(0, depth + 1), anchor],
        path: [...previous.path.slice(0, depth), index],
        active: [...previous.active.slice(0, depth + 1), activateFirst ? edgeEnabledIndex(rows, 'first') : -1],
      }
      : previous));
  };

  /**
   * Open a submenu after the pointer has rested on its parent row.
   *
   * The timer is the whole point: crossing a list must not flash flyouts, so the
   * open waits [`RIBBON_MENU_HOVER_OPEN_MS`] and any other row entering, the row
   * leaving, or a close clears it first. Only submenu parents get a timer.
   */
  const scheduleSubmenu = (depth: number, index: number) => {
    cancelHover();
    hoverTimer.current = window.setTimeout(() => {
      hoverTimer.current = null;
      openSubmenu(depth, index, false);
    }, RIBBON_MENU_HOVER_OPEN_MS);
  };

  /**
   * The pointer half of one open chain: highlight, cancel any pending hover open,
   * collapse a flyout that belongs to a different row, and (for a submenu parent)
   * arm the intent timer.
   */
  const hoverRow = (depth: number, index: number) => {
    const view = levels[depth]?.[index];
    if (!view) return;
    const openParent = state?.path?.[depth];
    if (state && state.path.length > depth && openParent !== index) {
      // The open flyout belongs to another row: hovering this one retires it now
      // rather than after the intent delay.
      closeDeeper(depth);
    }
    cancelHover();
    if (view.enabled) setActive(depth, index);
    // A leaf row (or a refused one) never owns a timer; it only clears the one
    // the row before it may have armed.
    if (!view.enabled || !view.hasSubmenu) return;
    // Already open: nothing to arm, and re-opening would reset its active row.
    if (openParent === index) return;
    scheduleSubmenu(depth, index);
  };

  /**
   * Activate one row: open its submenu, or run the command and close the menu.
   * Both paths are the shared helpers; nothing here re-derives admission.
   */
  const activateRow = (depth: number, index: number, viaKeyboard: boolean) => {
    const view = levels[depth]?.[index];
    if (!view?.enabled) return;
    if (view.hasSubmenu) {
      openSubmenu(depth, index, viaKeyboard);
      return;
    }
    if (!view.item || !itemEnabled(shell, view.item)) return;
    runItem(shell, view.item);
    closeAll(true);
  };

  // Escape/arrow/Enter ownership while a menu is open. Capture phase, exactly
  // like `ContextMenu`: the shell's own Escape (tool cancel) must not also fire
  // on the press that closes a menu level.
  useEffect(() => {
    if (!state) return undefined;
    const onKeyDown = (event: KeyboardEvent) => {
      // An IME composition owns its keys (Enter/Escape included).
      if (event.isComposing || event.keyCode === 229) return;
      const depth = state.path.length;
      const rows = levelsRef.current[depth] ?? [];
      const activeIndex = state.active[depth] ?? -1;
      const consume = () => {
        event.preventDefault();
        event.stopPropagation();
      };
      switch (event.key) {
        case 'Escape':
          consume();
          if (depth > 0) closeDeepest();
          else closeAll(true);
          return;
        case 'Tab':
          consume();
          closeAll(true);
          return;
        case 'ArrowDown':
          consume();
          moveActive(depth, nextEnabledIndex(rows, activeIndex, 1));
          return;
        case 'ArrowUp':
          consume();
          moveActive(depth, nextEnabledIndex(rows, activeIndex, -1));
          return;
        case 'Home':
          consume();
          moveActive(depth, edgeEnabledIndex(rows, 'first'));
          return;
        case 'End':
          consume();
          moveActive(depth, edgeEnabledIndex(rows, 'last'));
          return;
        case 'ArrowRight':
          consume();
          if (rows[activeIndex]?.hasSubmenu) openSubmenu(depth, activeIndex, true);
          return;
        case 'ArrowLeft':
          consume();
          if (depth > 0) closeDeepest();
          return;
        case 'Enter':
        case ' ':
        case 'Spacebar':
          consume();
          activateRow(depth, activeIndex, true);
          return;
        default:
          return;
      }
    };
    window.addEventListener('keydown', onKeyDown, true);
    return () => window.removeEventListener('keydown', onKeyDown, true);
    // eslint-disable-next-line react-hooks/exhaustive-deps -- the handlers read the current render's shell/levels through closures and `levelsRef`
  }, [state, shell, t, menuChecked, menuShortcut, menuLabel]);

  // Dismissal: a press outside the menubar and its overlays, a window blur, or a
  // resize. The press is never prevented, so it still does whatever it would
  // have done underneath (the CAD partition forwards it as before).
  useEffect(() => {
    if (!open) return undefined;
    const contains = (target: EventTarget | null): boolean => {
      const element = target as Element | null;
      return Boolean(element?.closest?.('.ribbon__menubar') || element?.closest?.('.ribbon-menu'));
    };
    const onPointerDown = (event: PointerEvent) => { if (!contains(event.target)) { cancelHover(); setState(null); } };
    const dismiss = () => { cancelHover(); setState(null); };
    document.addEventListener('pointerdown', onPointerDown, true);
    window.addEventListener('blur', dismiss);
    window.addEventListener('resize', dismiss);
    return () => {
      document.removeEventListener('pointerdown', onPointerDown, true);
      window.removeEventListener('blur', dismiss);
      window.removeEventListener('resize', dismiss);
    };
  }, [open]);

  const activeTab = state ? tabs[state.tab] : undefined;

  return (
    <>
      <div className="ribbon__menubar" role="menubar" aria-label={t(labelKey)}>
        {tabs.map((entry, index) => {
          const expanded = state?.tab === index;
          return (
            <button
              key={entry.id}
              ref={node => { triggers.current[index] = node; }}
              type="button"
              role="menuitem"
              aria-haspopup="menu"
              aria-expanded={expanded}
              className="ribbon-menubar__item"
              onClick={event => {
                if (expanded) closeAll(false);
                else openTab(index, event.currentTarget, false);
              }}
              onContextMenu={showExpand ? ribbonTabMenu.onContextMenu : undefined}
              onPointerEnter={() => {
                // AutoCAD behaviour: once a menu is open, sliding along the bar
                // switches to that tab's menu without another click.
                if (state && state.tab !== index) openTab(index, triggers.current[index], false);
              }}
              onKeyDown={event => {
                if (event.key === 'ArrowDown') {
                  event.preventDefault();
                  openTab(index, event.currentTarget, true);
                  return;
                }
                if (event.key === 'ArrowRight' || event.key === 'ArrowLeft') {
                  event.preventDefault();
                  const step = event.key === 'ArrowRight' ? 1 : -1;
                  const next = (index + step + tabs.length) % tabs.length;
                  focusTrigger(next);
                }
              }}
            >
              {entry.label ?? t(entry.labelKey)}
            </button>
          );
        })}
        <div className="ribbon-menubar__spacer" />
        {showExpand ? (
          <IconButton
            icon="chevronDown"
            size="sm"
            label={t('ribbon.expand')}
            onClick={() => {
              // Close first: the ribbon must not keep its menu stacking class once
              // the band comes back.
              cancelHover();
              setState(null);
              onMenuOpenChange?.(false);
              shell.setRibbonCollapsed(false);
            }}
          />
        ) : null}
      </div>
      {showExpand ? ribbonTabMenu.menu : null}
      {state && activeTab ? levels.map((rows, depth) => {
        const activeIndex = state.active[depth] ?? -1;
        const parent = depth > 0 ? levels[depth - 1]?.[state.path[depth - 1]] : undefined;
        const label = parent
          ? (parent.label ?? t(parent.labelKey))
          : (activeTab.label ?? t(activeTab.labelKey));
        const anchor = state.anchors[depth] ?? state.anchors[0];
        // The level is capped to the space below its anchor, so placement always
        // opens downward; the CSS max-height stays as the no-JS fallback.
        const maxHeight = ribbonMenuMaxHeight({
          anchor,
          depth,
          viewport: { width: window.innerWidth, height: window.innerHeight },
        });
        return (
          <MenuSurface
            key={`${activeTab.id}-${depth}`}
            anchor={anchor}
            depth={depth}
            label={label}
            activeId={rows[activeIndex]?.id}
            rowsKey={rows.map(row => {
              const id = row.shortcut === undefined ? row.id : `${row.id}:${row.shortcut}`;
              return row.label === undefined ? id : `${id}|${row.label}`;
            }).join(',')}
            maxHeight={maxHeight}
            takeFocus={depth === levels.length - 1}
            rows={rows}
            activeIndex={activeIndex}
            openParent={state.path[depth]}
            onCloseDeeper={closeDeeper}
            onHoverRow={hoverRow}
            onCancelHover={cancelHover}
            onActivateRow={activateRow}
          />
        );
      }) : null}
    </>
  );
}
