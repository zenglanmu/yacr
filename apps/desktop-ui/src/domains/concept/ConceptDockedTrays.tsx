// Docked named-tray columns for the concept profile.
//
// A named tray docked to the left or right edge is a real flex column in the
// workspace row, not a fixed floating window: the canvas keeps its own width
// and the column reserves its own. Each rail stacks its visible docked trays
// vertically and scrolls as one column. A tray's panel list, collapse state
// and drag reordering reuse the same section component as the floating named
// tray windows, so a panel header behaves the same on either surface.
//
// The title bar keeps the tray name, an undock control (returns the tray to a
// floating window at its remembered position) and the close control (hides the
// tray; Manage Trays can show it again). Right-clicking the title bar or a
// panel header opens the tray's panel list with the dock choices; Shift+F10 or
// the ContextMenu key on the focused title bar, a panel header or its collapse
// toggle opens the same menu anchored at that real box. Panel drags move panels
// between trays or back to Default Tray through the shared drag helpers. An
// empty side renders nothing, so no rail takes width.
import React, { useCallback, useEffect, useId, useLayoutEffect, useMemo, useRef, useState, useSyncExternalStore } from 'react';
import { useI18n } from '../../context.ts';
import { Icon } from '../../icons.tsx';
import { placeContextMenu } from '../../commands/context-menu.ts';
import { CONCEPT_TRAY } from './tray.ts';
import type { TrayPanel } from '../ui/slots.ts';
import { openManageTraysDialog, selectManageTraysTray } from './manage-trays-dialog.ts';
import { conceptCustomTrayMenuRows, toggleConceptCustomTrayPanel } from './tray-menu.ts';
import { trayPanelMenuAnchor, trayPanelMenuKey } from './tray-panel-menu.ts';
import {
  conceptTrayLayoutSnapshot,
  dockedConceptTrays,
  moveConceptCustomTrayPanel,
  reorderConceptCustomTrayPanel,
  setConceptTrayDock,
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
import { CustomTrayPanel } from './ConceptCustomTrays.tsx';
import './concept-docked-trays.css';

const DOCK_ROWS: readonly { readonly dock: ConceptTrayDock; readonly labelKey: string }[] = [
  { dock: 'left', labelKey: 'concept.tray.dock_left' },
  { dock: 'right', labelKey: 'concept.tray.dock_right' },
  { dock: null, labelKey: 'concept.tray.dock_float' },
];

interface MenuAnchor {
  readonly x: number;
  readonly y: number;
}

/**
 * The docked tray titlebar that owns a keyboard menu gesture. The titlebar
 * itself and its title text qualify; the undock and close buttons never do, so
 * their own keys and focus behavior stay untouched.
 */
function titleMenuTrigger(
  currentTarget: HTMLElement,
  target: EventTarget | null,
): HTMLElement | null {
  if (target === currentTarget) return currentTarget;
  if (!(target instanceof Element)) return null;
  const title = target.closest<HTMLElement>('.concept-docked-tray__title');
  if (title === null || !currentTarget.contains(title)) return null;
  return currentTarget;
}

/**
 * The panel header or its collapse toggle that owns a keyboard menu gesture.
 * The close button, body fields and other controls never qualify, so their
 * own keys and focus behavior stay untouched.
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

function DockedTray({
  tray,
  side,
}: {
  readonly tray: ConceptTray;
  readonly side: 'left' | 'right';
}) {
  const { t } = useI18n();
  const titleId = useId();
  const menuRef = useRef<HTMLDivElement | null>(null);
  const menuTriggerRef = useRef<HTMLElement | null>(null);
  const [openIds, setOpenIds] = useState<readonly string[]>([]);
  const [dragId, setDragId] = useState<string | null>(null);
  const [dropTarget, setDropTarget] = useState<{
    readonly id: string;
    readonly position: ConceptTrayDropPosition;
  } | null>(null);
  const [menu, setMenu] = useState<MenuAnchor | null>(null);
  const [menuPlaced, setMenuPlaced] = useState<{ readonly left: number; readonly top: number } | null>(null);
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
  // Shift+F10 / ContextMenu on a focused titlebar, panel header or collapse
  // toggle open the same controlled menu as a right-click, anchored at that
  // real header/toggle box. IME composition and every other key fall through;
  // a recognized gesture is consumed even when the menu is already open, so
  // plain F10 and the browser menu never see it.
  const openMenuByKey = useCallback((event: React.KeyboardEvent<HTMLElement>, trigger: HTMLElement) => {
    if (event.nativeEvent.isComposing || event.keyCode === 229) return;
    const modifiers = {
      ctrl: event.ctrlKey,
      alt: event.altKey,
      meta: event.metaKey,
      shift: event.shiftKey,
    };
    if (trayPanelMenuKey(event.key, false, modifiers, { menuOpen: false }) === null) return;
    event.preventDefault();
    event.stopPropagation();
    if (trayPanelMenuKey(event.key, false, modifiers, { menuOpen: menu !== null }) === null) return;
    const anchor = trayPanelMenuAnchor(trigger.getBoundingClientRect());
    menuTriggerRef.current = trigger;
    setMenuPlaced(null);
    setMenu({ x: anchor.x, y: anchor.y });
  }, [menu]);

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

  const panels: TrayPanel[] = [];
  for (const id of tray.panelIds) {
    const panel = CONCEPT_TRAY.find(entry => entry.id === id);
    if (panel !== undefined) panels.push(panel);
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
    const trigger = panelMenuTrigger(event.currentTarget, event.target);
    if (trigger === null) return;
    openMenuByKey(event, trigger);
  }

  function onTitleKeyDown(event: React.KeyboardEvent<HTMLElement>): void {
    const trigger = titleMenuTrigger(event.currentTarget, event.target);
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

  return (
    <section
      className="concept-tray concept-tray--default concept-docked-tray"
      data-tray={tray.id}
      data-dock={side}
      role="region"
      aria-labelledby={titleId}
    >
      <header
        className="concept-docked-tray__titlebar"
        tabIndex={-1}
        onContextMenu={openMenu}
        onKeyDown={onTitleKeyDown}
      >
        <h2 id={titleId} className="concept-docked-tray__title">{tray.name}</h2>
        <button
          type="button"
          className="concept-docked-tray__undock"
          aria-label={t('concept.tray.dock_float')}
          title={t('concept.tray.dock_float')}
          onClick={() => setConceptTrayDock(tray.id, null)}
        >
          <Icon name="pin" size={11} />
        </button>
        <button
          type="button"
          className="concept-docked-tray__close"
          aria-label={t('concept.traywindow.close', { name: tray.name })}
          title={t('concept.traywindow.close', { name: tray.name })}
          onClick={() => setConceptTrayVisible(tray.id, false)}
        >
          <Icon name="close" size={11} />
        </button>
      </header>
      <div
        className="concept-tray__body concept-docked-tray__body"
        role="region"
        aria-label={tray.name}
        onDragOver={event => {
          if (activeConceptTrayPanelDrag() === null) return;
          event.preventDefault();
          if (event.dataTransfer) event.dataTransfer.dropEffect = 'move';
        }}
        onDrop={event => {
          const draggedId = conceptTrayDraggedPanel(event);
          if (draggedId === null) return;
          event.preventDefault();
          event.stopPropagation();
          if (moveConceptPanelBetweenTrays(draggedId, tray.id)) {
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
        <div
          ref={menuRef}
          className={['concept-tray__menu', 'concept-custom-tray__menu', menuPlaced === null ? 'is-unplaced' : ''].filter(Boolean).join(' ')}
          role="menu"
          tabIndex={-1}
          aria-label={t('concept.traywindow.menu_named', { name: tray.name })}
          style={{ left: `${menuPlaced?.left ?? 0}px`, top: `${menuPlaced?.top ?? 0}px` }}
          onKeyDown={onMenuKeyDown}
          onContextMenu={event => event.preventDefault()}
        >
          <div className="concept-custom-tray__menu-title" role="presentation">{tray.name}</div>
          {menuRows.map(row => (
            <button
              key={row.id}
              type="button"
              role="menuitemcheckbox"
              aria-checked={row.checked}
              className="concept-tray__menu-item"
              onClick={() => {
                toggleConceptCustomTrayPanel(tray.id, row.id);
                closeMenu();
              }}
            >
              <span className="concept-tray__menu-check" aria-hidden="true">{row.checked ? '✓' : ''}</span>
              <span className="concept-tray__menu-label">{row.title ?? t(row.titleKey)}</span>
            </button>
          ))}
          <div className="ribbon-menu__separator" role="separator" />
          {DOCK_ROWS.map(entry => (
            <button
              key={entry.dock ?? 'float'}
              type="button"
              role="menuitem"
              data-dock={entry.dock ?? 'float'}
              aria-current={tray.dock === entry.dock ? 'true' : undefined}
              className={['concept-tray__menu-item', 'concept-custom-tray__dock-item', tray.dock === entry.dock ? 'is-current' : ''].filter(Boolean).join(' ')}
              onClick={() => {
                setConceptTrayDock(tray.id, entry.dock);
                closeMenu();
              }}
            >
              <span className="concept-tray__menu-check" aria-hidden="true">{tray.dock === entry.dock ? '✓' : ''}</span>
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
              selectManageTraysTray(tray.id);
              openManageTraysDialog();
            }}
          >
            <span className="concept-tray__menu-check" aria-hidden="true" />
            <span className="concept-tray__menu-label">{t('concept.trays.manage')}</span>
          </button>
        </div>
      ) : null}
    </section>
  );
}

export interface ConceptDockedTraysProps {
  readonly side: 'left' | 'right';
}

/** The visible docked named trays for one workspace edge; empty sides render nothing. */
export function ConceptDockedTrays({ side }: ConceptDockedTraysProps) {
  const { t } = useI18n();
  useSyncExternalStore(
    subscribeConceptTrayLayout,
    conceptTrayLayoutSnapshot,
    conceptTrayLayoutSnapshot,
  );
  const trays = dockedConceptTrays(side);
  if (trays.length === 0) return null;
  return (
    <aside
      className={`concept-docked-trays concept-docked-trays--${side}`}
      data-dock-side={side}
      aria-label={t(side === 'left' ? 'concept.trays.dock_rail_left' : 'concept.trays.dock_rail_right')}
    >
      {trays.map(tray => (
        <DockedTray key={tray.id} tray={tray} side={side} />
      ))}
    </aside>
  );
}
