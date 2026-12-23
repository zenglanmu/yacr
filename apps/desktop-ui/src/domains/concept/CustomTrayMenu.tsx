// Display-only panel-list menu of a named tray window, split out of
// `ConceptCustomTrays.tsx`: the checked panel rows, the dock choices and the
// Manage Trays entry. The tray window owns the menu state, placement, keyboard
// navigation, dismissal and focus return; this view renders the rows and
// callbacks it is handed.
import type { KeyboardEvent, RefObject } from 'react';
import { useI18n } from '../../context.ts';
import type { ConceptTray, ConceptTrayDock } from './tray-layout.ts';
import type { ConceptCustomTrayMenuRow } from './tray-menu.ts';

const DOCK_ROWS: readonly { readonly dock: ConceptTrayDock; readonly labelKey: string }[] = [
  { dock: 'left', labelKey: 'concept.tray.dock_left' },
  { dock: 'right', labelKey: 'concept.tray.dock_right' },
  { dock: null, labelKey: 'concept.tray.dock_float' },
];

export interface CustomTrayMenuProps {
  readonly menuRef: RefObject<HTMLDivElement | null>;
  readonly tray: Pick<ConceptTray, 'name' | 'dock'>;
  readonly rows: readonly ConceptCustomTrayMenuRow[];
  readonly menuPlaced: { readonly left: number; readonly top: number } | null;
  readonly onKeyDown: (event: KeyboardEvent<HTMLDivElement>) => void;
  readonly onTogglePanel: (panelId: string) => void;
  readonly onSelectDock: (dock: ConceptTrayDock) => void;
  readonly onManage: () => void;
}

/** The checked panel, dock and manage menu of one named tray. */
export function CustomTrayMenu({
  menuRef,
  tray,
  rows,
  menuPlaced,
  onKeyDown,
  onTogglePanel,
  onSelectDock,
  onManage,
}: CustomTrayMenuProps) {
  const { t } = useI18n();
  return (
    <div
      ref={menuRef}
      className={['concept-tray__menu', 'concept-custom-tray__menu', menuPlaced === null ? 'is-unplaced' : ''].filter(Boolean).join(' ')}
      role="menu"
      tabIndex={-1}
      aria-label={t('concept.traywindow.menu_named', { name: tray.name })}
      style={{ left: `${menuPlaced?.left ?? 0}px`, top: `${menuPlaced?.top ?? 0}px` }}
      onKeyDown={onKeyDown}
      onContextMenu={event => event.preventDefault()}
    >
      <div className="concept-custom-tray__menu-title" role="presentation">{tray.name}</div>
      {rows.map(row => (
        <button
          key={row.id}
          type="button"
          role="menuitemcheckbox"
          aria-checked={row.checked}
          className="concept-tray__menu-item"
          onClick={() => onTogglePanel(row.id)}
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
          onClick={() => onSelectDock(entry.dock)}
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
        onClick={onManage}
      >
        <span className="concept-tray__menu-check" aria-hidden="true" />
        <span className="concept-tray__menu-label">{t('concept.trays.manage')}</span>
      </button>
    </div>
  );
}
