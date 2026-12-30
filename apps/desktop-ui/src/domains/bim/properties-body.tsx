// Split out of `BimDock.tsx` (piece 2) to keep both files within the 500-line gate.
//
// The Properties palette body, its disabled Type Selector stand-in and the
// collapsible Palette shell shared by both palettes. The Project Browser body
// (tabs, search, keyboard, zoom) lives in its own split sibling
// `project-browser.tsx`; nothing here reads a second data source: properties
// come only from the host's `cad_status.selection` rows.
import type { ReactNode } from 'react';
import { useI18n, useShell } from '../../context.ts';
import { Icon } from '../../icons.tsx';
import { SHELL_ACTIONS } from '../../ribbon/actions.ts';
import { propertyGroupLabel, propertyRowLabel } from '../../properties/property-labels.ts';
import type { CadSelection } from '../../cad/cad-status.ts';
import { EMPTY_VALUE, groupSelectionRows, selectionValue } from './dock-model.ts';
import './dock.css';

/**
 * The Type Selector row: a disabled field that shows the selected element's
 * `bim_type` row when the host reported one, otherwise the pending placeholder.
 * Switching a selected element's type is not implemented.
 */
function TypeSelector({ typeValue }: { readonly typeValue: string | null }) {
  const { t } = useI18n();
  const pending = t('bim.dock.properties.type_selector_pending');
  return (
    <div className="bim-dock__type">
      <label className="bim-dock__caption" htmlFor="bim-dock-type-selector">
        {t('bim.dock.properties.type_selector')}
      </label>
      <input
        id="bim-dock-type-selector"
        className="bim-dock__type-field"
        type="text"
        value={typeValue ?? t('bim.dock.properties.type_selector_value')}
        readOnly
        disabled
        title={pending}
        aria-label={t('bim.dock.properties.type_selector')}
        aria-describedby="bim-dock-type-pending"
      />
      <p className="bim-dock__hint" id="bim-dock-type-pending">{pending}</p>
    </div>
  );
}

/**
 * The Properties palette body.
 *
 * `cad_status.selection` is the only property source. Rows keep the host's own
 * `group`/`key`/`value` metadata; the browser labels them through the shared
 * property catalog. Imported family types are listed in the Families panel; the
 * Type Selector shows the selected element's reported `bim_type` value read-only
 * and the "Type Properties" lane stays an explicit pending sentence.
 */
export function BimPropertiesBody() {
  const { t } = useI18n();
  const shell = useShell();
  const selection = (shell.status?.selection ?? null) as CadSelection | null;
  const empty = selection === null || selection.empty || selection.count === 0;
  const groups = empty ? [] : groupSelectionRows(selection.rows);
  const typeRow = empty ? undefined : selection.rows.find(row => row.key === 'bim_type');
  const typeValue = typeRow !== undefined
    && !typeRow.mixed
    && typeof typeRow.value === 'string'
    && typeRow.value.trim() !== ''
    ? typeRow.value
    : null;
  return (
    <div className="bim-dock__properties">
      <TypeSelector typeValue={typeValue} />

      <h4 className="bim-dock__section-title">{t('bim.dock.properties.instance')}</h4>
      {empty ? (
        <p className="bim-dock__hint">{t('bim.dock.properties.no_selection')}</p>
      ) : (
        <>
          <p className="bim-dock__hint bim-dock__count">
            {t('bim.dock.properties.count', { count: selection.count })}
          </p>
          {groups.length === 0 ? (
            <p className="bim-dock__hint">{t('bim.dock.properties.no_rows')}</p>
          ) : groups.map(group => (
            <section className="bim-dock__group" key={group.group}>
              {/* Groups are always expanded today; the right-aligned glyph keeps
                  the reference band without adding a new interaction. */}
              <div className="bim-dock__group-title">
                <span className="bim-dock__group-label">{propertyGroupLabel(t, group.group)}</span>
                <Icon name="chevronUp" size={11} />
              </div>
              <ul className="bim-dock__rows">
                {group.rows.map(row => {
                  const value = selectionValue(row);
                  return (
                    <li className="bim-dock__row" key={row.key}>
                      <span className="bim-dock__row-label">{propertyRowLabel(t, row.key)}</span>
                      <span
                        className={[
                          'bim-dock__row-value',
                          value === EMPTY_VALUE ? 'is-empty' : '',
                        ].filter(Boolean).join(' ')}
                        title={row.mixed ? t('bim.dock.properties.mixed') : (row.value ?? undefined)}
                      >
                        {value}
                      </span>
                    </li>
                  );
                })}
              </ul>
            </section>
          ))}
        </>
      )}

      <section className="bim-dock__type-section">
        <h4 className="bim-dock__section-title">{t('bim.dock.properties.type')}</h4>
        <p className="bim-dock__pending" role="status">{t('bim.dock.properties.type_pending')}</p>
        <button
          type="button"
          className="bim-dock__action"
          onClick={() => shell.runAction(SHELL_ACTIONS.properties)}
        >
          {t('bim.dock.properties.open')}
        </button>
      </section>
    </div>
  );
}

/** One collapsible palette with a real title bar and chevron. */
function Palette({
  id,
  titleKey,
  open,
  onToggle,
  onClose,
  children,
}: {
  readonly id: string;
  readonly titleKey: string;
  readonly open: boolean;
  readonly onToggle: (id: string) => void;
  /** The dock-level hide control; only the first palette carries it. */
  readonly onClose?: () => void;
  readonly children: ReactNode;
}) {
  const { t } = useI18n();
  const toggleLabel = t(open ? 'bim.dock.tree.collapse' : 'bim.dock.tree.expand');
  return (
    <section
      className="bim-dock__palette"
      data-palette={id}
      data-open={open ? 'true' : 'false'}
      aria-label={t(titleKey)}
    >
      <div className="bim-dock__palette-head">
        <button
          type="button"
          className="bim-dock__palette-toggle"
          aria-expanded={open}
          onClick={() => onToggle(id)}
        >
          <Icon name={open ? 'chevronDown' : 'chevronRight'} size={13} />
          <span className="bim-dock__palette-title">{t(titleKey)}</span>
          <span className="bim-dock__visually-hidden">{toggleLabel}</span>
        </button>
        {onClose === undefined ? null : (
          <button
            type="button"
            className="bim-dock__hide"
            aria-label={t('domain.tray_hide')}
            title={t('domain.tray_hide')}
            onClick={onClose}
          >
            <Icon name="close" size={13} />
          </button>
        )}
      </div>
      {open ? <div className="bim-dock__palette-body">{children}</div> : null}
    </section>
  );
}
export { Palette, TypeSelector };
