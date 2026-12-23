// The concept profile's default tray.
//
// Chrome only: the panel list still comes from the registered `layout.tray`
// (`CONCEPT_TRAY`) and every body still renders through the shared `Body`
// dispatcher, so the commands, reads and writes are unchanged. This module owns
// the tray's visual structure only:
//
//   * a 29px title row with the real hide-tray control;
//   * collapsed-by-default panel headers (chevron left, title, "x" right);
//   * the panel-visibility menu on right-click of the tray title or a panel
//     header (all panels listed, checked when shown, click toggles) — its
//     open state, placement, dismissal, keyboard navigation and actions live
//     in `useDefaultTrayMenu.ts`;
//   * a focus request (`focusedPanel`, from a menu action) shows the panel,
//     expands it and scrolls it into view (or raises its floating window);
//   * dragging a panel header reorders the session panel order, with a drop
//     indicator; dropping outside the tray opens the panel in its own floating
//     window (`ConceptFloatingTrays`);
//   * Alt+ArrowUp / Alt+ArrowDown is the equivalent keyboard reorder path.
//   * Shift+F10 / ContextMenu on a focused panel header or its collapse toggle
//     opens the same panel visibility menu at that real header/toggle box.
//
// Panel visibility, order and floating windows are session-only chrome state in
// `tray-layout.ts`; they never write the document and never persist.
import React, { useCallback, useEffect, useId, useLayoutEffect, useMemo, useRef, useState, useSyncExternalStore } from 'react';
import { clearFocusedTrayPanel, setTrayHidden, toggleTray } from '../store.ts';
import type { TrayPanel } from '../ui/slots.ts';
import { DefaultTrayShell } from './DefaultTrayShell.tsx';
import {
  CONCEPT_DEFAULT_TRAY_ID,
  conceptTrayLayoutSnapshot,
  dockConceptDefaultTray,
  floatConceptTrayPanel,
  hideConceptTrayPanel,
  isConceptTrayPanelFloating,
  moveConceptPanelBetweenTrays,
  moveConceptTrayPanel,
  raiseConceptTrayFloatingPanel,
  reorderConceptTrayPanel,
  setConceptDefaultTrayPosition,
  setConceptTrayPanelVisible,
  subscribeConceptTrayLayout,
  visibleConceptTrayPanels,
} from './tray-layout.ts';
import type { ConceptTrayDropPosition } from './tray-layout.ts';
import {
  CONCEPT_FLOATING_TRAY_WIDTH,
  clampConceptFloatingTrayPosition,
  defaultConceptDefaultTrayPosition,
} from './floating-panels.ts';
import {
  activeConceptTrayPanelDrag,
  beginConceptTrayPanelDrag,
  conceptTrayDraggedPanel,
  consumeConceptTrayPanelDropHandled,
  endConceptTrayPanelDrag,
  markConceptTrayPanelDropHandled,
} from './tray-drag.ts';
import { panelMenuTrigger, useDefaultTrayMenu } from './useDefaultTrayMenu.ts';
import './concept-tray-drag.css';
import './concept-default-tray.css';

export interface ConceptTrayProps {
  readonly panels: readonly TrayPanel[];
  readonly focusedPanel: string | null;
  /** Which edge the docked tray sits on; defaults to the right edge. */
  readonly side?: 'left' | 'right';
  /** Render as a movable floating window instead of a docked flex column. */
  readonly floating?: boolean;
}

interface PointerDrag {
  readonly pointerId: number;
  readonly offsetX: number;
  readonly offsetY: number;
}

export function ConceptTray({
  panels,
  focusedPanel,
  side = 'right',
  floating = false,
}: ConceptTrayProps) {
  const layout = useSyncExternalStore(
    subscribeConceptTrayLayout,
    conceptTrayLayoutSnapshot,
    conceptTrayLayoutSnapshot,
  );
  // All panels start collapsed; a click on the header toggles one section and
  // the menu focus request below expands the named one.
  const [openIds, setOpenIds] = useState<readonly string[]>([]);
  const [dragId, setDragId] = useState<string | null>(null);
  const [dropTarget, setDropTarget] = useState<{ readonly id: string; readonly position: ConceptTrayDropPosition } | null>(null);
  const trayRef = useRef<HTMLElement | null>(null);
  const sections = useRef(new Map<string, HTMLElement>());
  const pendingScroll = useRef<string | null>(null);
  const dropHandled = useRef(false);
  const dragPoint = useRef<{ readonly x: number; readonly y: number } | null>(null);
  const titleId = useId();
  const pointer = useRef<PointerDrag | null>(null);
  const [viewport, setViewport] = useState(() => ({
    width: typeof window === 'undefined' ? 0 : window.innerWidth,
    height: typeof window === 'undefined' ? 0 : window.innerHeight,
  }));
  const [size, setSize] = useState({ width: CONCEPT_FLOATING_TRAY_WIDTH, height: 0 });

  const visible = useMemo(
    () => visibleConceptTrayPanels(panels, layout.hidden),
    [panels, layout.hidden, layout.order, layout.floating],
  );

  const registerSection = useCallback((id: string, node: HTMLElement | null) => {
    if (node === null) sections.current.delete(id);
    else sections.current.set(id, node);
  }, []);

  const togglePanel = useCallback((id: string) => {
    setOpenIds(current => current.includes(id)
      ? current.filter(entry => entry !== id)
      : [...current, id]);
  }, []);

  // A menu action names one panel (`focusTrayPanel`). Show it even when the
  // user had hidden it, expand it, then scroll it into view once React has
  // committed the visible section. A floating panel is always expanded, so the
  // request just raises its window to the top of the floating stack.
  useEffect(() => {
    if (focusedPanel === null) return;
    const panel = panels.find(entry => entry.id === focusedPanel);
    if (!panel) return;
    setConceptTrayPanelVisible(panel.id, true);
    if (isConceptTrayPanelFloating(panel.id)) {
      raiseConceptTrayFloatingPanel(panel.id);
      clearFocusedTrayPanel();
      return;
    }
    setOpenIds(current => current.includes(panel.id) ? current : [...current, panel.id]);
    pendingScroll.current = panel.id;
    clearFocusedTrayPanel();
  }, [focusedPanel, panels]);

  useEffect(() => {
    const id = pendingScroll.current;
    if (id === null) return;
    const node = sections.current.get(id);
    if (node === undefined) return;
    pendingScroll.current = null;
    node.scrollIntoView({ block: 'nearest' });
  });

  // The floating Default Tray keeps its window inside the viewport, tracks its
  // rendered height for the clamp and takes focus when it opens.
  useEffect(() => {
    if (!floating) return undefined;
    const onResize = () => setViewport({ width: window.innerWidth, height: window.innerHeight });
    window.addEventListener('resize', onResize);
    return () => window.removeEventListener('resize', onResize);
  }, [floating]);

  useLayoutEffect(() => {
    if (!floating) return undefined;
    const node = trayRef.current;
    if (node === null) return undefined;
    const measure = () => {
      setSize(current => current.width === node.offsetWidth && current.height === node.offsetHeight
        ? current
        : { width: node.offsetWidth, height: node.offsetHeight });
    };
    measure();
    if (typeof ResizeObserver !== 'function') return undefined;
    const observer = new ResizeObserver(measure);
    observer.observe(node);
    return () => observer.disconnect();
  }, [floating]);

  useEffect(() => {
    if (floating) trayRef.current?.focus({ preventScroll: true });
  }, [floating]);

  // The panel-visibility menu state, placement, dismissal and actions live in
  // the hook; it is called here so its effects keep their registration order
  // after the tray focus/scroll/floating effects and before the panel drag.
  const {
    menu,
    menuRef,
    menuPlaced,
    menuRows,
    openMenu,
    onMenuKeyDown,
    openPanelMenuByKey,
    toggleMenuPanel,
    chooseMenuDock,
    openManageFromMenu,
  } = useDefaultTrayMenu({ panels, layout });

  // --- panel header drag: reorder inside the tray, or float outside ---------
  const beginDrag = useCallback((event: React.DragEvent<HTMLElement>, id: string) => {
    event.stopPropagation();
    dropHandled.current = false;
    dragPoint.current = null;
    beginConceptTrayPanelDrag(id);
    setDragId(id);
    setDropTarget(null);
    if (event.dataTransfer) {
      event.dataTransfer.effectAllowed = 'move';
      event.dataTransfer.setData('text/plain', id);
    }
  }, []);

  const overPanel = useCallback((event: React.DragEvent<HTMLElement>, id: string) => {
    if (dragId === id) return;
    const crossDrag = dragId === null && activeConceptTrayPanelDrag() !== null;
    if (dragId === null && !crossDrag) return;
    event.preventDefault();
    event.stopPropagation();
    if (event.dataTransfer) event.dataTransfer.dropEffect = 'move';
    const rect = event.currentTarget.getBoundingClientRect();
    const position: ConceptTrayDropPosition = event.clientY < rect.top + rect.height / 2 ? 'before' : 'after';
    setDropTarget(current => current !== null && current.id === id && current.position === position
      ? current
      : { id, position });
  }, [dragId]);

  const dropOnPanel = useCallback((event: React.DragEvent<HTMLElement>, id: string) => {
    event.preventDefault();
    event.stopPropagation();
    const position: ConceptTrayDropPosition = (() => {
      const rect = event.currentTarget.getBoundingClientRect();
      return event.clientY < rect.top + rect.height / 2 ? 'before' : 'after';
    })();
    if (dragId !== null && dragId !== id) {
      reorderConceptTrayPanel(dragId, id, position);
      // Even a no-op landing on the same slot is a tray drop, not a float.
      dropHandled.current = true;
    } else if (dragId === null) {
      const crossId = conceptTrayDraggedPanel(event);
      if (crossId !== null && moveConceptPanelBetweenTrays(crossId, CONCEPT_DEFAULT_TRAY_ID)) {
        markConceptTrayPanelDropHandled();
      }
    }
    setDropTarget(null);
    setDragId(null);
  }, [dragId]);

  const endDrag = useCallback((event: React.DragEvent<HTMLElement>, id: string) => {
    const handled = dropHandled.current;
    dropHandled.current = false;
    const crossHandled = consumeConceptTrayPanelDropHandled();
    endConceptTrayPanelDrag();
    const last = dragPoint.current;
    dragPoint.current = null;
    setDragId(null);
    setDropTarget(null);
    if (handled || crossHandled) return;
    const rect = trayRef.current?.getBoundingClientRect();
    // Some engines report (0, 0) on dragend; fall back to the last drag point.
    const reported = event.clientX !== 0 || event.clientY !== 0;
    const x = reported ? event.clientX : (last?.x ?? 0);
    const y = reported ? event.clientY : (last?.y ?? 0);
    const inside = rect !== undefined
      && x >= rect.left && x <= rect.right && y >= rect.top && y <= rect.bottom;
    if (inside) return;
    // A cancelled drag reports (0, 0); do not float the panel for that.
    if (x === 0 && y === 0) return;
    floatConceptTrayPanel(id, { x, y });
  }, []);

  const trackDrag = useCallback((event: React.DragEvent<HTMLElement>) => {
    dragPoint.current = { x: event.clientX, y: event.clientY };
  }, []);

  const moveByKey = useCallback((event: React.KeyboardEvent<HTMLElement>, id: string) => {
    if (event.altKey) {
      if (event.key !== 'ArrowUp' && event.key !== 'ArrowDown') return;
      event.preventDefault();
      event.stopPropagation();
      moveConceptTrayPanel(id, event.key === 'ArrowUp' ? -1 : 1);
      return;
    }
    const trigger = panelMenuTrigger(event.currentTarget, event.target);
    if (trigger === null) return;
    openPanelMenuByKey(event, trigger);
  }, [openPanelMenuByKey]);

  const floatingWidth = size.width > 0 ? size.width : CONCEPT_FLOATING_TRAY_WIDTH;
  const floatingPosition = floating
    ? clampConceptFloatingTrayPosition(
        layout.defaultPosition ?? defaultConceptDefaultTrayPosition(viewport, floatingWidth),
        viewport,
        floatingWidth,
        size.height,
      )
    : null;

  function closeFloatingDefaultTray(): void {
    setTrayHidden(true);
  }

  function dockFloatingDefaultTray(): void {
    setTrayHidden(false);
    dockConceptDefaultTray('right');
  }

  function onFloatingKeyDown(event: React.KeyboardEvent<HTMLElement>): void {
    if (menu !== null) return;
    if (event.key !== 'Escape' || event.nativeEvent.isComposing) return;
    const target = event.target;
    if (target instanceof HTMLElement) {
      const tag = target.tagName;
      if (tag === 'INPUT' || tag === 'TEXTAREA' || tag === 'SELECT' || target.isContentEditable) return;
    }
    event.preventDefault();
    event.stopPropagation();
    closeFloatingDefaultTray();
  }

  function onTitlePointerDown(event: React.PointerEvent<HTMLElement>): void {
    if (!floating || event.button !== 0) return;
    const target = event.target;
    if (target instanceof Element && target.closest('button') !== null) return;
    const rect = trayRef.current?.getBoundingClientRect();
    if (rect === undefined) return;
    pointer.current = {
      pointerId: event.pointerId,
      offsetX: event.clientX - rect.left,
      offsetY: event.clientY - rect.top,
    };
    event.currentTarget.setPointerCapture(event.pointerId);
    event.preventDefault();
  }

  function onTitlePointerMove(event: React.PointerEvent<HTMLElement>): void {
    const active = pointer.current;
    if (active === null || active.pointerId !== event.pointerId) return;
    const next = clampConceptFloatingTrayPosition(
      { x: event.clientX - active.offsetX, y: event.clientY - active.offsetY },
      { width: window.innerWidth, height: window.innerHeight },
      floatingWidth,
      size.height,
    );
    setConceptDefaultTrayPosition(next);
  }

  function onTitlePointerEnd(event: React.PointerEvent<HTMLElement>): void {
    if (pointer.current?.pointerId !== event.pointerId) return;
    pointer.current = null;
    if (event.currentTarget.hasPointerCapture(event.pointerId)) {
      event.currentTarget.releasePointerCapture(event.pointerId);
    }
  }

  function onTitleDoubleClick(event: React.MouseEvent<HTMLElement>): void {
    const target = event.target;
    if (target instanceof Element && target.closest('button') !== null) return;
    dockFloatingDefaultTray();
  }

  function hidePanel(id: string): void {
    hideConceptTrayPanel(id);
  }

  // --- panel list drop target: accept a cross-tray drag on the empty list ----
  function overPanelList(event: React.DragEvent<HTMLDivElement>): void {
    if (dragId !== null) return;
    if (activeConceptTrayPanelDrag() === null) return;
    event.preventDefault();
    if (event.dataTransfer) event.dataTransfer.dropEffect = 'move';
  }

  function dropOnPanelList(event: React.DragEvent<HTMLDivElement>): void {
    if (dragId !== null) return;
    const crossId = conceptTrayDraggedPanel(event);
    if (crossId === null) return;
    event.preventDefault();
    event.stopPropagation();
    if (moveConceptPanelBetweenTrays(crossId, CONCEPT_DEFAULT_TRAY_ID)) {
      markConceptTrayPanelDropHandled();
    }
    setDropTarget(null);
  }

  return (
    <DefaultTrayShell
      floating={floating}
      side={side}
      titleId={titleId}
      trayRef={trayRef}
      floatingPosition={floatingPosition}
      panels={visible}
      openIds={openIds}
      order={layout.order}
      dragId={dragId}
      dropTarget={dropTarget}
      register={registerSection}
      onToggle={togglePanel}
      onOpenMenu={openMenu}
      onClosePanel={hidePanel}
      onDragStart={beginDrag}
      onDragOver={overPanel}
      onDrop={dropOnPanel}
      onDragEnd={endDrag}
      onDrag={trackDrag}
      onMoveKey={moveByKey}
      onListDragOver={overPanelList}
      onListDrop={dropOnPanelList}
      menu={menu}
      menuRef={menuRef}
      menuPlaced={menuPlaced}
      menuRows={menuRows}
      defaultDock={layout.defaultDock}
      onMenuKeyDown={onMenuKeyDown}
      toggleMenuPanel={toggleMenuPanel}
      chooseMenuDock={chooseMenuDock}
      openManageFromMenu={openManageFromMenu}
      onFloatingKeyDown={onFloatingKeyDown}
      onTitlePointerDown={onTitlePointerDown}
      onTitlePointerMove={onTitlePointerMove}
      onTitlePointerEnd={onTitlePointerEnd}
      onTitleDoubleClick={onTitleDoubleClick}
      dockFloatingDefaultTray={dockFloatingDefaultTray}
      closeFloatingDefaultTray={closeFloatingDefaultTray}
      toggleTray={toggleTray}
    />
  );
}
