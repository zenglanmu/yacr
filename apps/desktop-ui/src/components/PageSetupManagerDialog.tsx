// Page Setup Manager (bare PAGESETUP).
//
// The Manager projects the drawing's real paper layouts and their **stored**
// page setups (`cad/page-setup.ts`) and wires the actions this build can really
// perform: `Set Current` dispatches the same `SPACE #<id>` / `MODEL` selector as
// the layout tabs, `Modify...` opens the existing Page Setup form preselecting
// the selected layout, and `Close` closes the Manager. `Current page setup`
// names the record the current layout really stores (paper + provenance), not a
// named-setup entry: this build has no named page-setup library, so `New`,
// `Import`, `Rename` and `Delete` stay pending with the visible reason. Help and
// the "display when creating a new layout" preference are pending for the same
// kind of reason; the details group shows real stored paper data beside
// disabled placeholders for the unmodelled plot fields.
import React, { useEffect, useMemo, useRef, useState } from 'react';
import { createPortal } from 'react-dom';
import { Icon } from '../icons.tsx';
import { Button, IconButton } from './primitives.tsx';
import { useI18n, useShell } from '../context.ts';
import {
  initialPageSetupManagerSelection,
  pageSetupManagerModel,
  pageSetupManagerRows,
} from '../cad/page-setup.ts';
import { PageSetupDialog } from './PageSetupDialog.tsx';
import './page-setup.css';

export interface PageSetupManagerDialogProps {
  readonly onClose: () => void;
}

export function PageSetupManagerDialog({ onClose }: PageSetupManagerDialogProps) {
  const { t } = useI18n();
  const shell = useShell();
  const [selectedId, setSelectedId] = useState<number | null>(
    () => initialPageSetupManagerSelection(shell.status),
  );
  const [editing, setEditing] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);
  const sectionRef = useRef<HTMLElement | null>(null);
  const previousFocusRef = useRef<HTMLElement | null>(null);
  const hasDocument = Boolean(shell.status?.documentLabel) && !shell.status?.loading;
  const model = useMemo(
    () => pageSetupManagerModel(shell.status, selectedId),
    [shell.status?.layouts, shell.status?.activeSpace, shell.status?.documentLabel, selectedId],
  );

  useEffect(() => {
    const rows = pageSetupManagerRows(shell.status);
    if (selectedId !== null && rows.some(row => row.id === selectedId)) return;
    const fallback = initialPageSetupManagerSelection(shell.status);
    if (selectedId !== fallback) setSelectedId(fallback);
  }, [shell.status?.layouts, shell.status?.activeSpace, shell.status?.documentLabel, selectedId]);

  useEffect(() => {
    previousFocusRef.current = document.activeElement instanceof HTMLElement
      ? document.activeElement
      : null;
    sectionRef.current?.focus?.({ preventScroll: true });
    return () => {
      const target = previousFocusRef.current;
      if (target && target.isConnected !== false) target.focus?.({ preventScroll: true });
    };
  }, []);

  useEffect(() => {
    if (editing !== null) return;
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.key !== 'Escape' || event.isComposing) return;
      event.preventDefault();
      event.stopPropagation();
      onClose();
    };
    window.addEventListener('keydown', onKeyDown, true);
    return () => window.removeEventListener('keydown', onKeyDown, true);
  }, [editing, onClose]);

  const setCurrentCommand = model.buttons.setCurrent.command;
  const setCurrentAdmitted = setCurrentCommand !== null && shell.canCommand(setCurrentCommand);
  const setCurrentEnabled = model.buttons.setCurrent.enabled && setCurrentAdmitted;
  const setCurrentTitle = setCurrentCommand !== null && !setCurrentAdmitted
    ? t('command.unsupported', { command: 'SPACE' })
    : undefined;
  const currentLayoutLabel = model.currentLayout.kind === 'model'
    ? t('layout.tab.model')
    : model.currentLayout.name ?? t('page_setup_manager.current_layout_none');

  function setCurrent() {
    if (!setCurrentEnabled || setCurrentCommand === null) return;
    setError(null);
    shell.runCommand(setCurrentCommand);
  }

  function modify() {
    if (!model.buttons.modify.enabled || model.selected === null) return;
    setError(null);
    setEditing(model.selected.name);
  }

  return (
    <>
      {createPortal(
        <div
          className="page-setup__backdrop"
          onPointerDown={event => { if (event.target === event.currentTarget) onClose(); }}
        >
          <section
            ref={sectionRef}
            tabIndex={-1}
            className="page-setup page-setup-manager"
            role="dialog"
            aria-modal="true"
            aria-labelledby="page-setup-manager-heading"
            data-testid="page-setup-manager"
          >
            <header className="page-setup__head">
              <h2 id="page-setup-manager-heading">
                <Icon name="printer" size={15} />{t('page_setup_manager.title')}
              </h2>
              <IconButton icon="close" size="xs" label={t('dialog.options.close')} onClick={onClose} />
            </header>
            <div className="page-setup__body">
              <p className="page-setup-manager__current">
                <span className="page-setup-manager__current-label">{t('page_setup_manager.current_layout')}</span>
                <span className="page-setup-manager__current-name" data-testid="page-setup-manager-current">
                  {currentLayoutLabel}
                </span>
              </p>
              <section className="page-setup-manager__group" aria-labelledby="page-setup-manager-setups-heading">
                <h3 id="page-setup-manager-setups-heading" className="page-setup__section">
                  {t('page_setup_manager.page_setups')}
                </h3>
                <p className="page-setup-manager__current-setup">
                  <span>{t('page_setup_manager.current_page_setup')}</span>
                  {model.currentPageSetup === null ? (
                    <span className="page-setup-manager__value">{t('page_setup_manager.none')}</span>
                  ) : (
                    <span
                      className="page-setup-manager__value"
                      data-testid="page-setup-manager-current-setup"
                    >
                      {model.currentPageSetup.paper}
                      <span className="page-setup__badge">
                        {t(model.currentPageSetup.provenanceKey)}
                      </span>
                    </span>
                  )}
                </p>
                <p className="page-setup-manager__pending-note" role="note">
                  {t('page_setup_manager.pending.note')}
                </p>
                <div className="page-setup-manager__layout">
                  <div className="page-setup-manager__list-wrap">
                    {model.rows.length === 0 ? (
                      <p className="page-setup__notice" role="status">
                        {hasDocument ? t('page_setup_manager.empty') : t('page_setup.no_document')}
                      </p>
                    ) : (
                      <ul className="page-setup__list page-setup-manager__list" role="list">
                        {model.rows.map(row => (
                          <li key={row.id}>
                            <button
                              type="button"
                              className={[
                                'page-setup__row',
                                row.id === model.selected?.id ? 'is-selected' : '',
                              ].filter(Boolean).join(' ')}
                              aria-pressed={row.id === model.selected?.id}
                              aria-current={row.current ? 'true' : undefined}
                              data-layout-id={row.id}
                              data-layout-name={row.name}
                              onClick={() => { setSelectedId(row.id); setError(null); }}
                            >
                              <span className="page-setup__row-name" title={row.name}>{row.label}</span>
                              {row.current ? (
                                <span className="page-setup__badge">{t('page_setup_manager.current')}</span>
                              ) : null}
                            </button>
                          </li>
                        ))}
                      </ul>
                    )}
                  </div>
                  <div className="page-setup-manager__buttons">
                    <Button
                      size="xs"
                      disabled={!setCurrentEnabled}
                      title={setCurrentTitle}
                      onClick={setCurrent}
                    >
                      {t('page_setup_manager.set_current')}
                    </Button>
                    <Button
                      size="xs"
                      disabled={!model.buttons.create.enabled}
                      title={model.buttons.create.pendingKey !== null
                        ? t(model.buttons.create.pendingKey)
                        : undefined}
                    >
                      {t('page_setup_manager.new')}
                    </Button>
                    <Button
                      size="xs"
                      disabled={!model.buttons.modify.enabled}
                      onClick={modify}
                    >
                      {t('page_setup_manager.modify')}
                    </Button>
                    <Button
                      size="xs"
                      disabled={!model.buttons.importSetup.enabled}
                      title={model.buttons.importSetup.pendingKey !== null
                        ? t(model.buttons.importSetup.pendingKey)
                        : undefined}
                    >
                      {t('page_setup_manager.import')}
                    </Button>
                  </div>
                </div>
              </section>
              <section className="page-setup-manager__group" aria-labelledby="page-setup-manager-details-heading">
                <h3 id="page-setup-manager-details-heading" className="page-setup__section">
                  {t('page_setup_manager.details')}
                </h3>
                {model.selected === null ? (
                  <p className="page-setup__notice">{t('page_setup_manager.no_selection')}</p>
                ) : (
                  <>
                    {model.selected.paper === null ? (
                      <p className="page-setup__notice">{t('page_setup.no_paper')}</p>
                    ) : null}
                    <dl className="page-setup-manager__details">
                      {model.details.map(detail => (
                        <div key={detail.id} className="page-setup-manager__detail">
                          <dt>{t(detail.labelKey)}</dt>
                          <dd>
                            {detail.pending ? (
                              <input
                                type="text"
                                className="page-setup-manager__pending-field"
                                value={t(detail.valueKey ?? 'page_setup_manager.pending.not_modeled')}
                                readOnly
                                disabled
                                data-pending="true"
                                title={t(detail.valueKey ?? 'page_setup_manager.pending.not_modeled')}
                                aria-label={t(detail.labelKey)}
                              />
                            ) : (
                              <span data-testid={`page-setup-manager-detail-${detail.id}`}>
                                {detail.realValueKey !== null
                                  ? t(detail.realValueKey)
                                  : detail.value ?? ''}
                              </span>
                            )}
                          </dd>
                        </div>
                      ))}
                    </dl>
                  </>
                )}
              </section>
              <label
                className="page-setup-manager__display"
                title={t(model.displayWhenCreatingNewLayout.pendingKey)}
              >
                <input type="checkbox" disabled data-pending="true" />
                <span>{t('page_setup_manager.display_new_layout')}</span>
                <span className="page-setup-manager__pending">{t('page_setup_manager.pending_badge')}</span>
              </label>
              {error !== null ? <p className="page-setup__error" role="alert">{error}</p> : null}
            </div>
            <footer className="page-setup__footer">
              <Button
                disabled={!model.buttons.close.enabled}
                onClick={onClose}
              >
                {t('page_setup_manager.close')}
              </Button>
              <Button
                disabled={!model.buttons.help.enabled}
                title={model.buttons.help.pendingKey !== null
                  ? t(model.buttons.help.pendingKey)
                  : undefined}
              >
                {t('page_setup_manager.help')}
              </Button>
            </footer>
          </section>
        </div>,
        document.body,
      )}
      {editing !== null ? (
        <PageSetupDialog initialLayout={editing} onClose={() => setEditing(null)} />
      ) : null}
    </>
  );
}
