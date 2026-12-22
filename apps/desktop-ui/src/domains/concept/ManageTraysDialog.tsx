// The Manage Trays window: the one real tray (`Default Tray`) on the left and
// the panel checkboxes on the right. Every checkbox reads and writes the live
// chrome-local visibility store in `tray-layout.ts`, so a toggle here updates
// the tray immediately and never touches the document.
//
// This build has one tray whose label is fixed by i18n, so New / Rename /
// Delete stay disabled with a neutral title: the window never pretends to add
// a second tray. The component gates itself on the store flag and is mounted
// by `ConceptDialogs`; it is a fixed overlay and does not portal on its own.
import React, { useEffect, useMemo, useRef, useSyncExternalStore } from 'react';
import { Icon } from '../../icons.tsx';
import { useI18n } from '../../context.ts';
import {
  closeManageTraysDialog,
  manageTraysDialogOpen,
  manageTraysPanelRows,
  subscribeManageTraysDialog,
} from './manage-trays-dialog.ts';
import {
  conceptTrayLayoutSnapshot,
  setConceptTrayPanelVisible,
  subscribeConceptTrayLayout,
} from './tray-layout.ts';
import './concept-manage-trays.css';

function ManageTraysWindow() {
  const { t } = useI18n();
  // Re-render when a panel header hides or shows a panel so the checkboxes
  // stay in sync with the tray.
  const layout = useSyncExternalStore(
    subscribeConceptTrayLayout,
    conceptTrayLayoutSnapshot,
    conceptTrayLayoutSnapshot,
  );
  const rows = useMemo(() => manageTraysPanelRows(), [layout]);
  const firstCheckRef = useRef<HTMLInputElement | null>(null);

  useEffect(() => {
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.key !== 'Escape' || event.isComposing) return;
      event.preventDefault();
      event.stopPropagation();
      closeManageTraysDialog();
    };
    window.addEventListener('keydown', onKeyDown, true);
    return () => window.removeEventListener('keydown', onKeyDown, true);
  }, []);

  // Move focus to the first panel checkbox on open; hand it back on close.
  useEffect(() => {
    const previous = document.activeElement;
    firstCheckRef.current?.focus();
    return () => {
      if (previous instanceof HTMLElement && previous.isConnected) previous.focus();
    };
  }, []);

  const unavailable = t('concept.trays.unavailable');

  return (
    <div
      className="concept-manage-trays-layer"
      onPointerDown={event => {
        if (event.target === event.currentTarget) closeManageTraysDialog();
      }}
    >
      <section
        className="concept-manage-trays"
        role="dialog"
        aria-modal="true"
        aria-labelledby="concept-manage-trays-title"
      >
        <header className="concept-manage-trays__titlebar">
          <h2 id="concept-manage-trays-title" className="concept-manage-trays__title">
            {t('concept.trays.title')}
          </h2>
          <button
            type="button"
            className="concept-manage-trays__close-x"
            aria-label={t('concept.trays.close')}
            title={t('concept.trays.close')}
            onClick={closeManageTraysDialog}
          >
            <Icon name="close" size={12} />
          </button>
        </header>

        <div className="concept-manage-trays__body">
          <div className="concept-manage-trays__column">
            <div
              id="concept-manage-trays-trays-label"
              className="concept-manage-trays__label"
            >
              {t('concept.trays.trays')}
            </div>
            <div
              className="concept-manage-trays__list"
              role="list"
              aria-labelledby="concept-manage-trays-trays-label"
            >
              <div
                className="concept-manage-trays__tray is-selected"
                role="listitem"
                aria-current="true"
              >
                {t('concept.trays.default_tray')}
              </div>
            </div>
          </div>

          <div className="concept-manage-trays__column">
            <div
              id="concept-manage-trays-dialogs-label"
              className="concept-manage-trays__label"
            >
              {t('concept.trays.dialogs')}
            </div>
            <div
              className="concept-manage-trays__list"
              role="group"
              aria-labelledby="concept-manage-trays-dialogs-label"
            >
              {rows.map((row, index) => (
                <label key={row.id} className="concept-manage-trays__row">
                  <input
                    ref={index === 0 ? firstCheckRef : undefined}
                    type="checkbox"
                    className="concept-manage-trays__check"
                    checked={row.visible}
                    onChange={event => setConceptTrayPanelVisible(row.id, event.target.checked)}
                  />
                  <span className="concept-manage-trays__row-label">
                    {row.title ?? t(row.titleKey)}
                  </span>
                </label>
              ))}
            </div>
          </div>

          <div className="concept-manage-trays__actions">
            <button
              type="button"
              className="concept-manage-trays__button"
              title={unavailable}
              aria-describedby="concept-manage-trays-unavailable"
              disabled
            >
              {t('concept.trays.new')}
            </button>
            <button
              type="button"
              className="concept-manage-trays__button"
              title={unavailable}
              aria-describedby="concept-manage-trays-unavailable"
              disabled
            >
              {t('concept.trays.rename')}
            </button>
            <button
              type="button"
              className="concept-manage-trays__button"
              title={unavailable}
              aria-describedby="concept-manage-trays-unavailable"
              disabled
            >
              {t('concept.trays.delete')}
            </button>
            <button
              type="button"
              className="concept-manage-trays__button concept-manage-trays__button--close"
              onClick={closeManageTraysDialog}
            >
              {t('concept.trays.close')}
            </button>
          </div>
          <span id="concept-manage-trays-unavailable" className="sr-only">
            {unavailable}
          </span>
        </div>
      </section>
    </div>
  );
}

/** The concept profile's Manage Trays window; mounted by the dialog host. */
export function ManageTraysDialog() {
  const open = useSyncExternalStore(
    subscribeManageTraysDialog,
    manageTraysDialogOpen,
    manageTraysDialogOpen,
  );
  if (!open) return null;
  return <ManageTraysWindow />;
}
