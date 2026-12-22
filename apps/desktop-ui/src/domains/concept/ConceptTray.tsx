// The concept profile's SketchUp-2026-style Default Tray.
//
// Chrome only: the panel list still comes from the registered `layout.tray`
// (`CONCEPT_TRAY`) and every body still renders through the shared `Body`
// dispatcher, so the commands, reads and writes are unchanged. This module owns
// the tray's visual structure only:
//
//   * a 29px title row with the real hide-tray control;
//   * collapsed-by-default panel headers (chevron left, title, "x" right);
//   * the 2026 panel-visibility menu on right-click of the tray title or a panel
//     header (all panels listed, checked when shown, click toggles);
//   * a focus request (`focusedPanel`, from a menu action) shows the panel,
//     expands it and scrolls it into view.
//
// Panel visibility is session-only chrome state in `tray-layout.ts`; it never
// writes the document and never persists.
import React, { useCallback, useEffect, useId, useLayoutEffect, useMemo, useRef, useState, useSyncExternalStore } from 'react';
import { useI18n } from '../../context.ts';
import { Icon } from '../../icons.tsx';
import { clearFocusedTrayPanel, toggleTray } from '../store.ts';
import { openManageTraysDialog } from './manage-trays-dialog.ts';
import type { TrayPanel } from '../ui/slots.ts';
import { Body } from '../ui/tray-body.tsx';
import { placeContextMenu } from '../../commands/context-menu.ts';
import {
  conceptTrayLayoutSnapshot,
  conceptTrayMenuRows,
  hideConceptTrayPanel,
  setConceptTrayPanelVisible,
  subscribeConceptTrayLayout,
  toggleConceptTrayPanel,
  visibleConceptTrayPanels,
} from './tray-layout.ts';

interface PanelSectionProps {
  readonly panel: TrayPanel;
  readonly open: boolean;
  readonly register: (id: string, node: HTMLElement | null) => void;
  readonly onToggle: (id: string) => void;
  readonly onOpenMenu: (event: React.MouseEvent<HTMLElement>) => void;
}

function PanelSection({ panel, open, register, onToggle, onOpenMenu }: PanelSectionProps) {
  const { t } = useI18n();
  const bodyId = useId();
  const title = panel.title ?? t(panel.titleKey);
  return (
    <section
      ref={node => register(panel.id, node)}
      className="concept-tray__panel concept-tray__section"
      data-kind={panel.kind}
      data-open={open ? 'true' : undefined}
      aria-label={title}
    >
      <div className="concept-tray__panel-head" onContextMenu={onOpenMenu}>
        <button
          type="button"
          className="concept-tray__toggle"
          aria-expanded={open}
          aria-controls={bodyId}
          onClick={() => onToggle(panel.id)}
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
}

interface MenuAnchor {
  readonly x: number;
  readonly y: number;
}

export function ConceptTray({ panels, focusedPanel }: ConceptTrayProps) {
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
  const menuRef = useRef<HTMLDivElement | null>(null);
  const sections = useRef(new Map<string, HTMLElement>());
  const pendingScroll = useRef<string | null>(null);

  const visible = useMemo(
    () => visibleConceptTrayPanels(panels, layout.hidden),
    [panels, layout.hidden],
  );
  const menuRows = useMemo(
    () => conceptTrayMenuRows(panels, layout.hidden),
    [panels, layout.hidden],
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
  // committed the visible section.
  useEffect(() => {
    if (focusedPanel === null) return;
    const panel = panels.find(entry => entry.id === focusedPanel);
    if (!panel) return;
    setConceptTrayPanelVisible(panel.id, true);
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

  const openMenu = useCallback((event: React.MouseEvent<HTMLElement>) => {
    event.preventDefault();
    event.stopPropagation();
    setMenuPlaced(null);
    setMenu({ x: event.clientX, y: event.clientY });
  }, []);

  const closeMenu = useCallback(() => {
    setMenu(null);
    setMenuPlaced(null);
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

  return (
    <aside className="concept-tray concept-tray--default" aria-label={t('concept.tray.title')}>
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
      <div className="concept-tray__panels">
        {visible.map(panel => (
          <PanelSection
            key={panel.id}
            panel={panel}
            open={openIds.includes(panel.id)}
            register={registerSection}
            onToggle={togglePanel}
            onOpenMenu={openMenu}
          />
        ))}
      </div>
      {menu !== null ? (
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
      ) : null}
    </aside>
  );
}
