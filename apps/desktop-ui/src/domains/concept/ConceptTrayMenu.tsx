// The concept default tray's panel-visibility menu, split out of
// `ConceptTray.tsx`.
//
// Display-only: it draws the controlled menu (panel checkboxes, default-tray
// dock rows and the tray management entry) from explicit props. The tray body still owns the
// open state, the placement effect, the dismissal listeners, the menu keyboard
// navigation and every store/dialog dispatch.
import type { KeyboardEvent, RefObject } from 'react';
import { useI18n } from '../../context.ts';
import type { ConceptDefaultTrayDock, ConceptTrayMenuRow } from './tray-layout.ts';

export interface ConceptTrayMenuDockRow {
  readonly dock: ConceptDefaultTrayDock;
  readonly labelKey: string;
}

interface ConceptTrayMenuProps {
  readonly menuRef: RefObject<HTMLDivElement | null>;
  readonly placed: { readonly left: number; readonly top: number } | null;
  readonly rows: readonly ConceptTrayMenuRow[];
  readonly dockRows: readonly ConceptTrayMenuDockRow[];
  readonly defaultDock: ConceptDefaultTrayDock;
  readonly onKeyDown: (event: KeyboardEvent<HTMLDivElement>) => void;
  readonly onTogglePanel: (id: string) => void;
  readonly onSelectDock: (dock: ConceptDefaultTrayDock) => void;
  readonly onManage: () => void;
}

/** The controlled panel-visibility menu of the default tray. */
export function ConceptTrayMenu({
  menuRef,
  placed,
  rows,
  dockRows,
  defaultDock,
  onKeyDown,
  onTogglePanel,
  onSelectDock,
  onManage,
}: ConceptTrayMenuProps) {
  const { t } = useI18n();
  return (
    <div
      ref={menuRef}
      className={['concept-tray__menu', placed === null ? 'is-unplaced' : ''].filter(Boolean).join(' ')}
      role="menu"
      tabIndex={-1}
      aria-label={t('concept.tray.menu')}
      style={{ left: `${placed?.left ?? 0}px`, top: `${placed?.top ?? 0}px` }}
      onKeyDown={onKeyDown}
      onContextMenu={event => event.preventDefault()}
    >
      {rows.map(row => (
        <button
          key={row.id}
          type="button"
          role="menuitemcheckbox"
          aria-checked={row.visible}
          className="concept-tray__menu-item"
          onClick={() => onTogglePanel(row.id)}
        >
          <span className="concept-tray__menu-check" aria-hidden="true">{row.visible ? '✓' : ''}</span>
          <span className="concept-tray__menu-label">{row.title ?? t(row.titleKey)}</span>
        </button>
      ))}
      <div className="ribbon-menu__separator" role="separator" />
      {dockRows.map(entry => (
        <button
          key={entry.dock}
          type="button"
          role="menuitem"
          data-dock={entry.dock}
          aria-current={defaultDock === entry.dock ? 'true' : undefined}
          className={['concept-tray__menu-item', 'concept-default-tray__dock-item', defaultDock === entry.dock ? 'is-current' : ''].filter(Boolean).join(' ')}
          onClick={() => onSelectDock(entry.dock)}
        >
          <span className="concept-tray__menu-check" aria-hidden="true">{defaultDock === entry.dock ? '✓' : ''}</span>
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
