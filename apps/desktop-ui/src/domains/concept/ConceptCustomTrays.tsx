// Named tray windows for the concept profile.
//
// Each visible named tray renders as an in-page fixed window (340px, same
// density as a floating panel) with a draggable title bar, viewport clamping,
// stacking order and panel sections. Panels are moved between trays by the
// Manage Trays checkboxes or by dragging a panel title onto another tray's
// drop zone. Right-clicking the title bar or a panel header opens this tray's
// own panel list: checking a panel moves it into the named tray, unchecking
// returns it to the Default Tray visible. Shift+F10 or the ContextMenu key on a
// focused title bar, panel header or collapse toggle opens the same menu at
// that target's real box. A tray docked to a workspace edge is
// rendered by `ConceptDockedTrays` instead, so this host only renders floating
// trays. The windows and their persistence live in `tray-layout.ts`;
// `ConceptDialogs` mounts this host independently of Default Tray visibility.
// The panel section and the checked panel menu render in display-only
// siblings (`CustomTrayPanel.tsx` / `CustomTrayMenu.tsx`); this host keeps the
// window state, menu placement, keyboard handling, drag coordination and every
// store write.
import React, { useCallback, useEffect, useId, useLayoutEffect, useMemo, useRef, useState, useSyncExternalStore } from 'react';
import { useI18n, useShell } from '../../context.ts';
import { Icon } from '../../icons.tsx';
import { placeContextMenu } from '../../commands/context-menu.ts';
import { currentDomain } from '../store.ts';
import type { TrayPanel } from '../ui/slots.ts';
import { CONCEPT_TRAY } from './tray.ts';
import { openManageTraysDialog, selectManageTraysTray } from './manage-trays-dialog.ts';
import { conceptCustomTrayMenuRows, toggleConceptCustomTrayPanel } from './tray-menu.ts';
import { trayPanelMenuAnchor, trayPanelMenuKey } from './tray-panel-menu.ts';
import { CustomTrayMenu } from './CustomTrayMenu.tsx';
import { CustomTrayPanelView } from './CustomTrayPanel.tsx';
import type { CustomTrayPanelViewProps } from './CustomTrayPanel.tsx';
import {
  conceptTrayLayoutSnapshot,
  moveConceptCustomTrayPanel,
  raiseConceptTray,
  reorderConceptCustomTrayPanel,
  setConceptTrayDock,
  setConceptTrayPanelVisible,
  setConceptTrayPosition,
  setConceptTrayVisible,
  subscribeConceptTrayLayout,
  moveConceptPanelBetweenTrays,
} from './tray-layout.ts';
import type { ConceptTray, ConceptTrayDock, ConceptTrayDropPosition } from './tray-layout.ts';
import {
  activeConceptTrayPanelDrag,
  activeConceptTrayPanelDragSource,
  beginConceptTrayPanelDrag,
  conceptTrayDraggedPanel,
  endConceptTrayPanelDrag,
  markConceptTrayPanelDropHandled,
} from './tray-drag.ts';
import {
  CONCEPT_FLOATING_TRAY_WIDTH,
  clampConceptFloatingTrayPosition,
  defaultConceptFloatingTrayPosition,
} from './floating-panels.ts';
import './concept-custom-trays.css';

interface PointerDrag {
  readonly pointerId: number;
  readonly offsetX: number;
  readonly offsetY: number;
}

/**
 * The custom-tray panel header or its collapse toggle that owns a keyboard
 * menu gesture. The close button and panel body controls never qualify, so
 * their own keys and focus behavior stay untouched.
 */
function customTrayPanelMenuTrigger(
  currentTarget: HTMLElement,
  target: EventTarget | null,
): HTMLElement | null {
  if (target === currentTarget) return currentTarget;
  if (!(target instanceof Element)) return null;
  const toggle = target.closest<HTMLElement>('button.concept-tray__toggle');
  if (toggle === null) return null;
  return currentTarget.contains(toggle) ? toggle : null;
}

/**
 * The floating tray titlebar that owns a keyboard menu gesture. Only the
 * titlebar itself or its heading qualifies; the close button never does.
 */
function customTrayTitleMenuTrigger(
  currentTarget: HTMLElement,
  target: EventTarget | null,
): HTMLElement | null {
  if (target === currentTarget) return currentTarget;
  if (!(target instanceof Element)) return null;
  const heading = target.closest('h2');
  return heading !== null && currentTarget.contains(heading) ? currentTarget : null;
}

type CustomTrayPanelHostProps = Omit<CustomTrayPanelViewProps, 'onClose'>;

/** A named tray panel section; the tray window supplies the close action. */
export function CustomTrayPanel({ panel, ...props }: CustomTrayPanelHostProps) {
  return (
    <CustomTrayPanelView
      panel={panel}
      {...props}
      onClose={() => setConceptTrayPanelVisible(panel.id, false)}
    />
  );
}

function CustomTrayWindow({
  tray,
  index,
}: {
  readonly tray: ConceptTray;
  readonly index: number;
}) {
  const { t } = useI18n();
  const titleId = useId();
  const trayRef = useRef<HTMLElement | null>(null);
  const pointer = useRef<PointerDrag | null>(null);
  const menuRef = useRef<HTMLDivElement | null>(null);
  const menuTriggerRef = useRef<HTMLElement | null>(null);
  const [openIds, setOpenIds] = useState<readonly string[]>([]);
  const [dragId, setDragId] = useState<string | null>(null);
  const [dropTarget, setDropTarget] = useState<{
    readonly id: string;
    readonly position: ConceptTrayDropPosition;
  } | null>(null);
  const [menu, setMenu] = useState<{ readonly x: number; readonly y: number } | null>(null);
  const [menuPlaced, setMenuPlaced] = useState<{ readonly left: number; readonly top: number } | null>(null);
  const [viewport, setViewport] = useState(() => ({
    width: typeof window === 'undefined' ? 0 : window.innerWidth,
    height: typeof window === 'undefined' ? 0 : window.innerHeight,
  }));
  const [size, setSize] = useState({ width: CONCEPT_FLOATING_TRAY_WIDTH, height: 0 });
  const menuRows = useMemo(
    () => conceptCustomTrayMenuRows(tray.id),
    [tray.id, tray.panelIds],
  );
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

  useEffect(() => {
    trayRef.current?.focus({ preventScroll: true });
  }, []);

  useEffect(() => {
    const onResize = () => setViewport({ width: window.innerWidth, height: window.innerHeight });
    window.addEventListener('resize', onResize);
    return () => window.removeEventListener('resize', onResize);
  }, []);

  useLayoutEffect(() => {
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
  }, []);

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
    // Capture phase so Escape closes this menu before the tray's own handler.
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

  const width = size.width > 0 ? size.width : CONCEPT_FLOATING_TRAY_WIDTH;
  const fallbackBase = defaultConceptFloatingTrayPosition(viewport, width);
  const offset = (index % 5) * 24;
  const base = tray.position ?? clampConceptFloatingTrayPosition(
    { x: fallbackBase.x - offset, y: fallbackBase.y + offset },
    viewport,
    width,
    size.height,
  );
  const position = clampConceptFloatingTrayPosition(base, viewport, width, size.height);
  const panels: TrayPanel[] = [];
  for (const id of tray.panelIds) {
    const panel = CONCEPT_TRAY.find(entry => entry.id === id);
    if (panel !== undefined) panels.push(panel);
  }

  function onPointerDown(event: React.PointerEvent<HTMLElement>): void {
    if (event.button !== 0) return;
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

  function onPointerMove(event: React.PointerEvent<HTMLElement>): void {
    const active = pointer.current;
    if (active === null || active.pointerId !== event.pointerId) return;
    const next = clampConceptFloatingTrayPosition(
      { x: event.clientX - active.offsetX, y: event.clientY - active.offsetY },
      { width: window.innerWidth, height: window.innerHeight },
      width,
      size.height,
    );
    setConceptTrayPosition(tray.id, next);
  }

  function endPointer(event: React.PointerEvent<HTMLElement>): void {
    if (pointer.current?.pointerId !== event.pointerId) return;
    pointer.current = null;
    if (event.currentTarget.hasPointerCapture(event.pointerId)) {
      event.currentTarget.releasePointerCapture(event.pointerId);
    }
  }

  function onKeyDown(event: React.KeyboardEvent<HTMLElement>): void {
    if (menu !== null) return;
    if (event.key !== 'Escape' || event.nativeEvent.isComposing) return;
    const target = event.target;
    if (target instanceof HTMLElement) {
      const tag = target.tagName;
      if (tag === 'INPUT' || tag === 'TEXTAREA' || tag === 'SELECT' || target.isContentEditable) return;
    }
    event.preventDefault();
    event.stopPropagation();
    setConceptTrayVisible(tray.id, false);
  }

  function openMenuByKey(event: React.KeyboardEvent<HTMLElement>, trigger: HTMLElement): void {
    const composing = event.nativeEvent.isComposing || event.keyCode === 229;
    const modifiers = { ctrl: event.ctrlKey, alt: event.altKey, meta: event.metaKey, shift: event.shiftKey };
    // A recognised menu gesture is consumed before the already-open guard, so
    // a repeated key on the header never leaks through to the shell/browser.
    if (trayPanelMenuKey(event.key, composing, modifiers, { menuOpen: false }) === null) return;
    event.preventDefault();
    event.stopPropagation();
    if (trayPanelMenuKey(event.key, composing, modifiers, { menuOpen: menu !== null }) === null) return;
    const anchor = trayPanelMenuAnchor(trigger.getBoundingClientRect());
    menuTriggerRef.current = trigger;
    setMenuPlaced(null);
    setMenu({ x: anchor.x, y: anchor.y });
  }

  function onTitleKeyDown(event: React.KeyboardEvent<HTMLElement>): void {
    const trigger = customTrayTitleMenuTrigger(event.currentTarget, event.target);
    if (trigger === null) return;
    openMenuByKey(event, trigger);
  }

  function togglePanel(id: string): void {
    setOpenIds(current => current.includes(id)
      ? current.filter(entry => entry !== id)
      : [...current, id]);
  }

  function beginPanelDrag(event: React.DragEvent<HTMLElement>, id: string): void {
    event.stopPropagation();
    setDragId(id);
    setDropTarget(null);
    beginConceptTrayPanelDrag(id, tray.id);
    if (event.dataTransfer) {
      event.dataTransfer.effectAllowed = 'move';
      event.dataTransfer.setData('text/plain', id);
    }
  }

  function overPanel(event: React.DragEvent<HTMLElement>, targetId: string): void {
    const active = activeConceptTrayPanelDrag();
    if (activeConceptTrayPanelDragSource() !== tray.id || active === null || active === targetId) return;
    event.preventDefault();
    event.stopPropagation();
    if (event.dataTransfer) event.dataTransfer.dropEffect = 'move';
    const rect = event.currentTarget.getBoundingClientRect();
    const position: ConceptTrayDropPosition = event.clientY < rect.top + rect.height / 2 ? 'before' : 'after';
    setDropTarget(current => current !== null && current.id === targetId && current.position === position
      ? current
      : { id: targetId, position });
  }

  function dropOnPanel(event: React.DragEvent<HTMLElement>, targetId: string): void {
    const active = activeConceptTrayPanelDrag();
    if (activeConceptTrayPanelDragSource() !== tray.id || active === null || active === targetId) return;
    event.preventDefault();
    event.stopPropagation();
    const rect = event.currentTarget.getBoundingClientRect();
    const position: ConceptTrayDropPosition = event.clientY < rect.top + rect.height / 2 ? 'before' : 'after';
    reorderConceptCustomTrayPanel(tray.id, active, targetId, position);
    markConceptTrayPanelDropHandled();
    setDropTarget(null);
    setDragId(null);
  }

  function endPanelDrag(): void {
    endConceptTrayPanelDrag();
    setDragId(null);
    setDropTarget(null);
  }

  function movePanelByKey(event: React.KeyboardEvent<HTMLElement>, id: string): void {
    if (event.altKey) {
      if (event.key !== 'ArrowUp' && event.key !== 'ArrowDown') return;
      event.preventDefault();
      event.stopPropagation();
      moveConceptCustomTrayPanel(tray.id, id, event.key === 'ArrowUp' ? -1 : 1);
      return;
    }
    const trigger = customTrayPanelMenuTrigger(event.currentTarget, event.target);
    if (trigger === null) return;
    openMenuByKey(event, trigger);
  }

  function onMenuKeyDown(event: React.KeyboardEvent<HTMLDivElement>): void {
    if (event.key === 'Escape') {
      event.preventDefault();
      event.stopPropagation();
      closeMenu();
      return;
    }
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
  }

  function toggleMenuRow(rowId: string): void {
    toggleConceptCustomTrayPanel(tray.id, rowId);
    closeMenu();
  }

  function dockMenu(dock: ConceptTrayDock): void {
    setConceptTrayDock(tray.id, dock);
    closeMenu();
  }

  function openManageMenu(): void {
    closeMenu();
    selectManageTraysTray(tray.id);
    openManageTraysDialog();
  }

  return (
    <section
      ref={trayRef}
      className="concept-tray--default concept-floating-tray concept-custom-tray"
      data-tray={tray.id}
      role="dialog"
      aria-modal="false"
      aria-labelledby={titleId}
      tabIndex={-1}
      style={{ left: `${position.x}px`, top: `${position.y}px` }}
      onPointerDownCapture={() => raiseConceptTray(tray.id)}
      onKeyDown={onKeyDown}
    >
      <header
        className="concept-floating-tray__titlebar"
        tabIndex={-1}
        title={t('concept.traywindow.drag_hint')}
        onContextMenu={openMenu}
        onKeyDown={onTitleKeyDown}
        onPointerDown={onPointerDown}
        onPointerMove={onPointerMove}
        onPointerUp={endPointer}
        onPointerCancel={endPointer}
      >
        <h2 id={titleId} className="concept-floating-tray__title">{tray.name}</h2>
        <button
          type="button"
          className="concept-floating-tray__close"
          aria-label={t('concept.traywindow.close', { name: tray.name })}
          title={t('concept.traywindow.close', { name: tray.name })}
          onClick={() => setConceptTrayVisible(tray.id, false)}
        >
          <Icon name="close" size={11} />
        </button>
      </header>
      <div
        className="concept-tray__body concept-floating-tray__body concept-custom-tray__body"
        role="region"
        aria-label={tray.name}
        onDragOver={event => {
          if (activeConceptTrayPanelDrag() === null) return;
          event.preventDefault();
          if (event.dataTransfer) event.dataTransfer.dropEffect = 'move';
        }}
        onDrop={event => {
          const dragId = conceptTrayDraggedPanel(event);
          if (dragId === null) return;
          event.preventDefault();
          event.stopPropagation();
          if (moveConceptPanelBetweenTrays(dragId, tray.id)) {
            markConceptTrayPanelDropHandled();
          }
        }}
      >
        {panels.length === 0 ? (
          <p className="concept-custom-tray__empty">{t('concept.trays.empty')}</p>
        ) : (
          <div className="concept-tray__panels">
            {panels.map(panel => (
              <CustomTrayPanel
                key={panel.id}
                panel={panel}
                open={openIds.includes(panel.id)}
                dragging={dragId === panel.id}
                dropPosition={dropTarget !== null && dropTarget.id === panel.id
                  ? dropTarget.position
                  : null}
                onToggle={() => togglePanel(panel.id)}
                onOpenMenu={openMenu}
                onDragStart={beginPanelDrag}
                onDragOver={overPanel}
                onDrop={dropOnPanel}
                onDragEnd={endPanelDrag}
                onMoveKey={movePanelByKey}
              />
            ))}
          </div>
        )}
      </div>
      {menu !== null ? (
        <CustomTrayMenu
          menuRef={menuRef}
          tray={tray}
          rows={menuRows}
          menuPlaced={menuPlaced}
          onKeyDown={onMenuKeyDown}
          onTogglePanel={toggleMenuRow}
          onSelectDock={dockMenu}
          onManage={openManageMenu}
        />
      ) : null}
    </section>
  );
}

/** The concept profile's named tray windows; mounted by the dialog host. */
export function ConceptCustomTrays() {
  const { status } = useShell();
  const layout = useSyncExternalStore(
    subscribeConceptTrayLayout,
    conceptTrayLayoutSnapshot,
    conceptTrayLayoutSnapshot,
  );
  const domain = currentDomain(status);
  if (domain !== 'concept') return null;
  const ordered: ConceptTray[] = [];
  for (const id of layout.trayStack) {
    const tray = layout.trays.find(entry => entry.id === id);
    if (tray !== undefined && tray.visible && tray.dock === null) ordered.push(tray);
  }
  for (const tray of layout.trays) {
    if (tray.visible && tray.dock === null && !layout.trayStack.includes(tray.id)) ordered.push(tray);
  }
  if (ordered.length === 0) return null;
  return (
    <div className="concept-floating-trays concept-custom-trays">
      {ordered.map((tray, index) => (
        <CustomTrayWindow key={tray.id} tray={tray} index={index} />
      ))}
    </div>
  );
}
