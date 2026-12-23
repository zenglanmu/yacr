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
//     header (all panels listed, checked when shown, click toggles);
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
import { useI18n } from '../../context.ts';
import { Icon } from '../../icons.tsx';
import { clearFocusedTrayPanel, setTrayHidden, toggleTray } from '../store.ts';
import { openManageTraysDialog } from './manage-trays-dialog.ts';
import type { TrayPanel } from '../ui/slots.ts';
import { Body } from '../ui/tray-body.tsx';
import { placeContextMenu } from '../../commands/context-menu.ts';
import {
  CONCEPT_DEFAULT_TRAY_ID,
  conceptTrayLayoutSnapshot,
  conceptTrayMenuRows,
  dockConceptDefaultTray,
  floatConceptTrayPanel,
  hideConceptTrayPanel,
  isConceptTrayPanelFloating,
  moveConceptPanelBetweenTrays,
  moveConceptTrayPanel,
  raiseConceptTrayFloatingPanel,
  reorderConceptTrayPanel,
  setConceptDefaultTrayDock,
  setConceptDefaultTrayPosition,
  setConceptTrayPanelVisible,
  subscribeConceptTrayLayout,
  toggleConceptTrayPanel,
  visibleConceptTrayPanels,
} from './tray-layout.ts';
import type { ConceptDefaultTrayDock, ConceptTrayDropPosition } from './tray-layout.ts';
import { trayPanelMenuAnchor, trayPanelMenuKey } from './tray-panel-menu.ts';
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
import './concept-tray-drag.css';
import './concept-default-tray.css';

const DEFAULT_DOCK_ROWS: readonly {
  readonly dock: ConceptDefaultTrayDock;
  readonly labelKey: string;
}[] = [
  { dock: 'left', labelKey: 'concept.tray.dock_left' },
  { dock: 'right', labelKey: 'concept.tray.dock_right' },
  { dock: 'floating', labelKey: 'concept.tray.float_default' },
];

/**
 * The panel header or its collapse toggle that owns a keyboard menu gesture.
 * Nested controls (the close button, body fields and other buttons) never
 * qualify, so their own keys and focus behavior stay untouched.
 */
function panelMenuTrigger(
  currentTarget: HTMLElement,
  target: EventTarget | null,
): HTMLElement | null {
  if (target === currentTarget) return currentTarget;
  if (!(target instanceof Element)) return null;
  const toggle = target.closest<HTMLElement>('button.concept-tray__toggle');
  if (toggle === null) return null;
  if (currentTarget.classList.contains('concept-tray__toggle')) {
    return currentTarget === toggle ? currentTarget : null;
  }
  return currentTarget.contains(toggle) ? toggle : null;
}

interface PanelSectionProps {
  readonly panel: TrayPanel;
  readonly open: boolean;
  readonly register: (id: string, node: HTMLElement | null) => void;
  readonly onToggle: (id: string) => void;
  readonly onOpenMenu: (event: React.MouseEvent<HTMLElement>) => void;
  readonly draggable: boolean;
  readonly dragging: boolean;
  readonly dropPosition: ConceptTrayDropPosition | null;
  readonly onDragStart: (event: React.DragEvent<HTMLElement>, id: string) => void;
  readonly onDragOver: (event: React.DragEvent<HTMLElement>, id: string) => void;
  readonly onDrop: (event: React.DragEvent<HTMLElement>, id: string) => void;
  readonly onDragEnd: (event: React.DragEvent<HTMLElement>, id: string) => void;
  readonly onDrag: (event: React.DragEvent<HTMLElement>) => void;
  readonly onMoveKey: (event: React.KeyboardEvent<HTMLElement>, id: string) => void;
}

function PanelSection({
  panel,
  open,
  register,
  onToggle,
  onOpenMenu,
  draggable,
  dragging,
  dropPosition,
  onDragStart,
  onDragOver,
  onDrop,
  onDragEnd,
  onDrag,
  onMoveKey,
}: PanelSectionProps) {
  const { t } = useI18n();
  const bodyId = useId();
  const title = panel.title ?? t(panel.titleKey);
  const className = [
    'concept-tray__panel',
    'concept-tray__section',
    dragging ? 'concept-traymanager__drag-source' : '',
    dropPosition === 'before' ? 'concept-traymanager__drop-before' : '',
    dropPosition === 'after' ? 'concept-traymanager__drop-after' : '',
  ].filter(Boolean).join(' ');
  return (
    <section
      ref={node => register(panel.id, node)}
      className={className}
      data-kind={panel.kind}
      data-open={open ? 'true' : undefined}
      data-dragging={dragging ? 'true' : undefined}
      data-drop={dropPosition ?? undefined}
      aria-label={title}
    >
      <div className="concept-tray__panel-head" onContextMenu={onOpenMenu}
        tabIndex={-1}
        draggable={draggable}
        onDragStart={event => onDragStart(event, panel.id)}
        onDragOver={event => onDragOver(event, panel.id)}
        onDrop={event => onDrop(event, panel.id)}
        onDragEnd={event => onDragEnd(event, panel.id)}
        onDrag={onDrag}
        onKeyDown={event => onMoveKey(event, panel.id)}
      >
        <button
          type="button"
          className="concept-tray__toggle"
          aria-expanded={open}
          aria-controls={bodyId}
          aria-keyshortcuts="Alt+ArrowUp Alt+ArrowDown"
          title={t('concept.tray.drag_hint')}
          onClick={() => onToggle(panel.id)}
          onKeyDown={event => onMoveKey(event, panel.id)}
        >
          <Icon name={open ? 'chevronDown' : 'chevronRight'} size={12} />
          <span className="concept-tray__panel-title">{title}</span>
        </button>
        <button
          type="button"
          className="concept-tray__panel-close"
          aria-label={t('concept.tray.close_panel', { name: title })}
          title={t('concept.tray.close_panel', { name: title })}
          onClick={() => hideConceptTrayPanel(panel.id)}
        >
          <Icon name="close" size={11} />
        </button>
      </div>
      {open ? (
        <div id={bodyId} className="concept-tray__body" role="region" aria-label={title}>
          <Body panel={panel} />
        </div>
      ) : null}
    </section>
  );
}

export interface ConceptTrayProps {
  readonly panels: readonly TrayPanel[];
  readonly focusedPanel: string | null;
  /** Which edge the docked tray sits on; defaults to the right edge. */
  readonly side?: 'left' | 'right';
  /** Render as a movable floating window instead of a docked flex column. */
  readonly floating?: boolean;
}

interface MenuAnchor {
  readonly x: number;
  readonly y: number;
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
  const { t } = useI18n();
  const layout = useSyncExternalStore(
    subscribeConceptTrayLayout,
    conceptTrayLayoutSnapshot,
    conceptTrayLayoutSnapshot,
  );
  // All panels start collapsed; a click on the header toggles one section and
  // the menu focus request below expands the named one.
  const [openIds, setOpenIds] = useState<readonly string[]>([]);
  const [menu, setMenu] = useState<MenuAnchor | null>(null);
  const [menuPlaced, setMenuPlaced] = useState<{ readonly left: number; readonly top: number } | null>(null);
  const [dragId, setDragId] = useState<string | null>(null);
  const [dropTarget, setDropTarget] = useState<{ readonly id: string; readonly position: ConceptTrayDropPosition } | null>(null);
  const menuRef = useRef<HTMLDivElement | null>(null);
  const menuTriggerRef = useRef<HTMLElement | null>(null);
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
  const menuRows = useMemo(
    () => conceptTrayMenuRows(panels, layout.hidden),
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

  const openMenu = useCallback((event: React.MouseEvent<HTMLElement>) => {
    event.preventDefault();
    event.stopPropagation();
    menuTriggerRef.current = null;
    setMenuPlaced(null);
    setMenu({ x: event.clientX, y: event.clientY });
  }, []);

  const closeMenu = useCallback(() => {
    // Only the keyboard entry records a trigger; the mouse path leaves it null.
    const trigger = menuTriggerRef.current;
    menuTriggerRef.current = null;
    setMenu(null);
    setMenuPlaced(null);
    if (trigger !== null && trigger.isConnected) trigger.focus({ preventScroll: true });
  }, []);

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
    const gesture = trayPanelMenuKey(
      event.key,
      event.nativeEvent.isComposing || event.keyCode === 229,
      { ctrl: event.ctrlKey, alt: event.altKey, meta: event.metaKey, shift: event.shiftKey },
      { menuOpen: menu !== null },
    );
    if (gesture === null) return;
    event.preventDefault();
    event.stopPropagation();
    const anchor = trayPanelMenuAnchor(trigger.getBoundingClientRect());
    menuTriggerRef.current = trigger;
    setMenuPlaced(null);
    setMenu({ x: anchor.x, y: anchor.y });
  }, [menu]);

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

  useLayoutEffect(() => {
    if (menu === null) return;
    const node = menuRef.current;
    if (node === null) return;
    const rect = node.getBoundingClientRect();
    setMenuPlaced(placeContextMenu({
      anchor: { x: menu.x, y: menu.y },
      size: { width: rect.width, height: rect.height },
      viewport: { width: window.innerWidth, height: window.innerHeight },
    }));
  }, [menu, menuRows, t]);

  useEffect(() => {
    if (menu === null) return undefined;
    const root = menuRef.current;
    const first = root?.querySelector<HTMLButtonElement>('[role="menuitemcheckbox"], [role="menuitem"]');
    (first ?? root)?.focus({ preventScroll: true });
    const dismiss = () => closeMenu();
    const contains = (target: EventTarget | null): boolean =>
      root !== null && target instanceof Node && root.contains(target);
    const onPointerDown = (event: PointerEvent) => { if (!contains(event.target)) dismiss(); };
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.key !== 'Escape') return;
      event.preventDefault();
      event.stopPropagation();
      dismiss();
    };
    const onScroll = (event: Event) => { if (!contains(event.target)) dismiss(); };
    document.addEventListener('pointerdown', onPointerDown, true);
    // Capture phase so Escape closes this menu before any shell-level cancel.
    window.addEventListener('keydown', onKeyDown, true);
    window.addEventListener('blur', dismiss);
    window.addEventListener('resize', dismiss);
    window.addEventListener('scroll', onScroll, true);
    return () => {
      document.removeEventListener('pointerdown', onPointerDown, true);
      window.removeEventListener('keydown', onKeyDown, true);
      window.removeEventListener('blur', dismiss);
      window.removeEventListener('resize', dismiss);
      window.removeEventListener('scroll', onScroll, true);
    };
  }, [menu, closeMenu]);

  const onMenuKeyDown = (event: React.KeyboardEvent<HTMLDivElement>) => {
    if (event.key === 'Tab') {
      event.preventDefault();
      closeMenu();
      return;
    }
    const items = Array.from(event.currentTarget.querySelectorAll<HTMLButtonElement>('[role="menuitemcheckbox"], [role="menuitem"]'));
    if (items.length === 0) return;
    const active = items.indexOf(document.activeElement as HTMLButtonElement);
    let next = active;
    if (event.key === 'ArrowDown') next = active < 0 ? 0 : (active + 1) % items.length;
    else if (event.key === 'ArrowUp') next = active < 0 ? items.length - 1 : (active - 1 + items.length) % items.length;
    else if (event.key === 'Home') next = 0;
    else if (event.key === 'End') next = items.length - 1;
    else return;
    event.preventDefault();
    items[next]?.focus();
  };

  const panelList = (
    <div
      className="concept-tray__panels"
      onDragOver={event => {
        if (dragId !== null) return;
        if (activeConceptTrayPanelDrag() === null) return;
        event.preventDefault();
        if (event.dataTransfer) event.dataTransfer.dropEffect = 'move';
      }}
      onDrop={event => {
        if (dragId !== null) return;
        const crossId = conceptTrayDraggedPanel(event);
        if (crossId === null) return;
        event.preventDefault();
        event.stopPropagation();
        if (moveConceptPanelBetweenTrays(crossId, CONCEPT_DEFAULT_TRAY_ID)) {
          markConceptTrayPanelDropHandled();
        }
        setDropTarget(null);
      }}
    >
      {visible.map(panel => (
        <PanelSection
          key={panel.id}
          panel={panel}
          open={openIds.includes(panel.id)}
          register={registerSection}
          onToggle={togglePanel}
          onOpenMenu={openMenu}
          draggable={layout.order.includes(panel.id)}
          dragging={dragId === panel.id}
          dropPosition={dropTarget !== null && dropTarget.id === panel.id && dragId !== panel.id
            ? dropTarget.position
            : null}
          onDragStart={beginDrag}
          onDragOver={overPanel}
          onDrop={dropOnPanel}
          onDragEnd={endDrag}
          onDrag={trackDrag}
          onMoveKey={moveByKey}
        />
      ))}
    </div>
  );

  const menuNode = menu !== null ? (
    <div
      ref={menuRef}
      className={['concept-tray__menu', menuPlaced === null ? 'is-unplaced' : ''].filter(Boolean).join(' ')}
      role="menu"
      tabIndex={-1}
      aria-label={t('concept.tray.menu')}
      style={{ left: `${menuPlaced?.left ?? 0}px`, top: `${menuPlaced?.top ?? 0}px` }}
      onKeyDown={onMenuKeyDown}
      onContextMenu={event => event.preventDefault()}
    >
      {menuRows.map(row => (
        <button
          key={row.id}
          type="button"
          role="menuitemcheckbox"
          aria-checked={row.visible}
          className="concept-tray__menu-item"
          onClick={() => {
            toggleConceptTrayPanel(row.id);
            closeMenu();
          }}
        >
          <span className="concept-tray__menu-check" aria-hidden="true">{row.visible ? '✓' : ''}</span>
          <span className="concept-tray__menu-label">{row.title ?? t(row.titleKey)}</span>
        </button>
      ))}
      <div className="ribbon-menu__separator" role="separator" />
      {DEFAULT_DOCK_ROWS.map(entry => (
        <button
          key={entry.dock}
          type="button"
          role="menuitem"
          data-dock={entry.dock}
          aria-current={layout.defaultDock === entry.dock ? 'true' : undefined}
          className={['concept-tray__menu-item', 'concept-default-tray__dock-item', layout.defaultDock === entry.dock ? 'is-current' : ''].filter(Boolean).join(' ')}
          onClick={() => {
            setConceptDefaultTrayDock(entry.dock);
            closeMenu();
          }}
        >
          <span className="concept-tray__menu-check" aria-hidden="true">{layout.defaultDock === entry.dock ? '✓' : ''}</span>
          <span className="concept-tray__menu-label">{t(entry.labelKey)}</span>
        </button>
      ))}
      <div className="ribbon-menu__separator" role="separator" />
      <button
        type="button"
        role="menuitem"
        className="concept-tray__menu-item"
        onClick={() => {
          closeMenu();
          openManageTraysDialog();
        }}
      >
        <span className="concept-tray__menu-check" aria-hidden="true" />
        <span className="concept-tray__menu-label">{t('concept.trays.manage')}</span>
      </button>
    </div>
  ) : null;

  if (floating) {
    return (
      <section
        ref={trayRef}
        className="concept-tray--default concept-floating-tray concept-floating-tray--default"
        data-default-tray="floating"
        role="dialog"
        aria-modal="false"
        aria-labelledby={titleId}
        tabIndex={-1}
        style={{ left: `${floatingPosition?.x ?? 0}px`, top: `${floatingPosition?.y ?? 0}px` }}
        onKeyDown={onFloatingKeyDown}
      >
        <header
          className="concept-floating-tray__titlebar"
          onPointerDown={onTitlePointerDown}
          onPointerMove={onTitlePointerMove}
          onPointerUp={onTitlePointerEnd}
          onPointerCancel={onTitlePointerEnd}
          onContextMenu={openMenu}
          onDoubleClick={onTitleDoubleClick}
        >
          <h2 id={titleId} className="concept-floating-tray__title">{t('concept.tray.title')}</h2>
          <button
            type="button"
            className="concept-floating-tray__dock"
            aria-label={t('concept.tray.dock_default')}
            title={t('concept.tray.dock_default')}
            onClick={dockFloatingDefaultTray}
          >
            <Icon name="pin" size={12} />
          </button>
          <button
            type="button"
            className="concept-floating-tray__close"
            aria-label={t('concept.tray.hide_default')}
            title={t('concept.tray.hide_default')}
            onClick={closeFloatingDefaultTray}
          >
            <Icon name="close" size={11} />
          </button>
        </header>
        {panelList}
        {menuNode}
      </section>
    );
  }

  return (
    <aside
      ref={trayRef}
      className={['concept-tray', 'concept-tray--default', side === 'left' ? 'concept-tray--left' : ''].filter(Boolean).join(' ')}
      aria-label={t('concept.tray.title')}
    >
      <div className="concept-tray__head" onContextMenu={openMenu}>
        <span className="concept-tray__title">{t('concept.tray.title')}</span>
        <button
          type="button"
          className="concept-tray__hide"
          aria-label={t('domain.tray_hide')}
          title={t('domain.tray_hide')}
          onClick={toggleTray}
        >
          <Icon name="close" size={13} />
        </button>
      </div>
      {panelList}
      {menuNode}
    </aside>
  );
}
