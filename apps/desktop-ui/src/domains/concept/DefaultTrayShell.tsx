// The concept default tray shell, split out of `ConceptTray.tsx`.
//
// Display-only: it draws the docked aside or the floating dialog, both title
// rows, the panel list slot and the controlled panel-visibility menu from
// explicit props. The tray body still owns every state value, the menu
// placement/dismissal/keyboard, the panel drag/drop dispatch, the pointer
// geometry and every store action.
import type { DragEvent, KeyboardEvent, MouseEvent, PointerEvent, RefObject } from 'react';
import { useI18n } from '../../context.ts';
import { Icon } from '../../icons.tsx';
import type { TrayPanel } from '../ui/slots.ts';
import { ConceptTrayMenu } from './ConceptTrayMenu.tsx';
import type { ConceptTrayMenuDockRow } from './ConceptTrayMenu.tsx';
import { DefaultTrayPanelList } from './DefaultTrayPanelList.tsx';
import type { ConceptDefaultTrayDock, ConceptTrayDropPosition, ConceptTrayMenuRow } from './tray-layout.ts';

export interface MenuAnchor {
  readonly x: number;
  readonly y: number;
}

const DEFAULT_DOCK_ROWS: readonly ConceptTrayMenuDockRow[] = [
  { dock: 'left', labelKey: 'concept.tray.dock_left' },
  { dock: 'right', labelKey: 'concept.tray.dock_right' },
  { dock: 'floating', labelKey: 'concept.tray.float_default' },
];

export interface DefaultTrayShellProps {
  readonly floating: boolean;
  readonly side: 'left' | 'right';
  readonly titleId: string;
  readonly trayRef: RefObject<HTMLElement | null>;
  readonly floatingPosition: { readonly x: number; readonly y: number } | null;
  readonly panels: readonly TrayPanel[];
  readonly openIds: readonly string[];
  readonly order: readonly string[];
  readonly dragId: string | null;
  readonly dropTarget: { readonly id: string; readonly position: ConceptTrayDropPosition } | null;
  readonly register: (id: string, node: HTMLElement | null) => void;
  readonly onToggle: (id: string) => void;
  readonly onOpenMenu: (event: MouseEvent<HTMLElement>) => void;
  readonly onClosePanel: (id: string) => void;
  readonly onDragStart: (event: DragEvent<HTMLElement>, id: string) => void;
  readonly onDragOver: (event: DragEvent<HTMLElement>, id: string) => void;
  readonly onDrop: (event: DragEvent<HTMLElement>, id: string) => void;
  readonly onDragEnd: (event: DragEvent<HTMLElement>, id: string) => void;
  readonly onDrag: (event: DragEvent<HTMLElement>) => void;
  readonly onMoveKey: (event: KeyboardEvent<HTMLElement>, id: string) => void;
  readonly onListDragOver: (event: DragEvent<HTMLDivElement>) => void;
  readonly onListDrop: (event: DragEvent<HTMLDivElement>) => void;
  readonly menu: MenuAnchor | null;
  readonly menuRef: RefObject<HTMLDivElement | null>;
  readonly menuPlaced: { readonly left: number; readonly top: number } | null;
  readonly menuRows: readonly ConceptTrayMenuRow[];
  readonly defaultDock: ConceptDefaultTrayDock;
  readonly onMenuKeyDown: (event: KeyboardEvent<HTMLDivElement>) => void;
  readonly toggleMenuPanel: (id: string) => void;
  readonly chooseMenuDock: (dock: ConceptDefaultTrayDock) => void;
  readonly openManageFromMenu: () => void;
  readonly onFloatingKeyDown: (event: KeyboardEvent<HTMLElement>) => void;
  readonly onTitlePointerDown: (event: PointerEvent<HTMLElement>) => void;
  readonly onTitlePointerMove: (event: PointerEvent<HTMLElement>) => void;
  readonly onTitlePointerEnd: (event: PointerEvent<HTMLElement>) => void;
  readonly onTitleDoubleClick: (event: MouseEvent<HTMLElement>) => void;
  readonly dockFloatingDefaultTray: () => void;
  readonly closeFloatingDefaultTray: () => void;
  readonly toggleTray: () => void;
}

/** The default tray either as a docked aside or as a floating dialog. */
export function DefaultTrayShell({
  floating,
  side,
  titleId,
  trayRef,
  floatingPosition,
  panels,
  openIds,
  order,
  dragId,
  dropTarget,
  register,
  onToggle,
  onOpenMenu,
  onClosePanel,
  onDragStart,
  onDragOver,
  onDrop,
  onDragEnd,
  onDrag,
  onMoveKey,
  onListDragOver,
  onListDrop,
  menu,
  menuRef,
  menuPlaced,
  menuRows,
  defaultDock,
  onMenuKeyDown,
  toggleMenuPanel,
  chooseMenuDock,
  openManageFromMenu,
  onFloatingKeyDown,
  onTitlePointerDown,
  onTitlePointerMove,
  onTitlePointerEnd,
  onTitleDoubleClick,
  dockFloatingDefaultTray,
  closeFloatingDefaultTray,
  toggleTray,
}: DefaultTrayShellProps) {
  const { t } = useI18n();
  const panelList = (
    <DefaultTrayPanelList
      panels={panels}
      openIds={openIds}
      order={order}
      dragId={dragId}
      dropTarget={dropTarget}
      register={register}
      onToggle={onToggle}
      onOpenMenu={onOpenMenu}
      onClosePanel={onClosePanel}
      onDragStart={onDragStart}
      onDragOver={onDragOver}
      onDrop={onDrop}
      onDragEnd={onDragEnd}
      onDrag={onDrag}
      onMoveKey={onMoveKey}
      onListDragOver={onListDragOver}
      onListDrop={onListDrop}
    />
  );
  const menuNode = menu !== null ? (
    <ConceptTrayMenu
      menuRef={menuRef}
      placed={menuPlaced}
      rows={menuRows}
      dockRows={DEFAULT_DOCK_ROWS}
      defaultDock={defaultDock}
      onKeyDown={onMenuKeyDown}
      onTogglePanel={toggleMenuPanel}
      onSelectDock={chooseMenuDock}
      onManage={openManageFromMenu}
    />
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
          onContextMenu={onOpenMenu}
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
      <div className="concept-tray__head" onContextMenu={onOpenMenu}>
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
