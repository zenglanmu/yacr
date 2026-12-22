// The Manage Trays window: Default Tray plus every named tray on the left,
// the selected tray's panel checkboxes in the middle and the action column on
// the right. Every checkbox, name and visibility change reads and writes the
// live chrome-local stores in `tray-layout.ts`, so a toggle here updates the
// tray windows immediately and never touches the document.
//
// New opens an inline name form (Window > New Tray opens this window with the
// form already focused), Rename opens an inline rename form for a named tray,
// and Delete removes the selected named tray; its panels return to Default Tray.
// Default Tray's Rename/Delete stay disabled with a neutral short explanation.
// The component gates itself on the store flag and is mounted by
// `ConceptDialogs`; it is a fixed overlay and does not portal on its own.
import React, { useEffect, useMemo, useRef, useState, useSyncExternalStore } from 'react';
import { Icon } from '../../icons.tsx';
import { useI18n } from '../../context.ts';
import {
  closeManageTraysDialog,
  closeManageTraysNewInput,
  manageTraysDialogOpen,
  manageTraysNewInputOpen,
  manageTraysPanelRows,
  manageTraysSelectedTrayId,
  openManageTraysNewInput,
  selectManageTraysTray,
  subscribeManageTraysDialog,
  subscribeManageTraysNewInput,
  subscribeManageTraysSelection,
} from './manage-trays-dialog.ts';
import {
  CONCEPT_DEFAULT_TRAY_ID,
  conceptTrayLayoutSnapshot,
  conceptTrayNameTaken,
  createConceptTray,
  deleteConceptTray,
  renameConceptTray,
  setConceptTrayPanel,
  setConceptTrayVisible,
  subscribeConceptTrayLayout,
} from './tray-layout.ts';
import { suggestConceptTrayName } from './tray-names.ts';
import './concept-manage-trays.css';

function ManageTraysWindow() {
  const { t } = useI18n();
  // Re-render when a panel moves, a tray changes or its window visibility
  // changes so the checkboxes stay in sync with the tray windows.
  const layout = useSyncExternalStore(
    subscribeConceptTrayLayout,
    conceptTrayLayoutSnapshot,
    conceptTrayLayoutSnapshot,
  );
  const selectedId = useSyncExternalStore(
    subscribeManageTraysSelection,
    manageTraysSelectedTrayId,
    manageTraysSelectedTrayId,
  );
  const newInputOpen = useSyncExternalStore(
    subscribeManageTraysNewInput,
    manageTraysNewInputOpen,
    manageTraysNewInputOpen,
  );
  const [newName, setNewName] = useState('');
  const [renameId, setRenameId] = useState<string | null>(null);
  const [renameName, setRenameName] = useState('');
  const [error, setError] = useState<string | null>(null);
  const firstCheckRef = useRef<HTMLInputElement | null>(null);
  const newInputRef = useRef<HTMLInputElement | null>(null);
  const renameInputRef = useRef<HTMLInputElement | null>(null);

  const trays = layout.trays;
  const requestedCustom = selectedId === CONCEPT_DEFAULT_TRAY_ID
    ? undefined
    : trays.find(tray => tray.id === selectedId);
  const effectiveSelectedId = selectedId === CONCEPT_DEFAULT_TRAY_ID || requestedCustom !== undefined
    ? selectedId
    : CONCEPT_DEFAULT_TRAY_ID;
  const selectedCustom = effectiveSelectedId === CONCEPT_DEFAULT_TRAY_ID
    ? undefined
    : trays.find(tray => tray.id === effectiveSelectedId);
  const renameTray = renameId === null
    ? undefined
    : trays.find(tray => tray.id === renameId);
  const rows = useMemo(
    () => manageTraysPanelRows(effectiveSelectedId),
    [layout, effectiveSelectedId],
  );

  useEffect(() => {
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.key !== 'Escape' || event.isComposing) return;
      const target = event.target;
      if (target instanceof HTMLElement && target.dataset.conceptTrayEdit === 'true') return;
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

  useEffect(() => {
    if (!newInputOpen) return;
    setNewName(suggestConceptTrayName(t));
    setRenameId(null);
    setError(null);
  }, [newInputOpen]);

  useEffect(() => {
    if (newInputOpen) newInputRef.current?.focus();
  }, [newInputOpen]);

  useEffect(() => {
    if (renameId !== null) renameInputRef.current?.focus();
  }, [renameId]);

  useEffect(() => {
    setRenameId(null);
    setError(null);
  }, [effectiveSelectedId]);

  function selectTray(id: string): void {
    selectManageTraysTray(id);
    setRenameId(null);
    setError(null);
  }

  function beginRename(): void {
    if (selectedCustom === undefined) return;
    closeManageTraysNewInput();
    setRenameId(selectedCustom.id);
    setRenameName(selectedCustom.name);
    setError(null);
  }

  function submitNew(): void {
    const name = newName.trim();
    if (name === '') {
      setError(t('concept.trays.name_required'));
      return;
    }
    if (conceptTrayNameTaken(name)) {
      setError(t('concept.trays.name_taken'));
      return;
    }
    const id = createConceptTray(name);
    if (id === null) {
      setError(t('concept.trays.name_taken'));
      return;
    }
    closeManageTraysNewInput();
    setError(null);
    selectManageTraysTray(id);
  }

  function submitRename(): void {
    if (renameTray === undefined) {
      setRenameId(null);
      setError(null);
      return;
    }
    const name = renameName.trim();
    if (name === '') {
      setError(t('concept.trays.name_required'));
      return;
    }
    if (name === renameTray.name) {
      setRenameId(null);
      setError(null);
      return;
    }
    if (conceptTrayNameTaken(name) || !renameConceptTray(renameTray.id, name)) {
      setError(t('concept.trays.name_taken'));
      return;
    }
    setRenameId(null);
    setError(null);
  }

  function deleteSelected(): void {
    if (selectedCustom === undefined) return;
    if (!deleteConceptTray(selectedCustom.id)) return;
    selectManageTraysTray(CONCEPT_DEFAULT_TRAY_ID);
    setRenameId(null);
    setError(null);
  }

  function cancelNew(): void {
    closeManageTraysNewInput();
    setError(null);
  }

  function cancelRename(): void {
    setRenameId(null);
    setError(null);
  }

  const defaultFixed = t('concept.trays.default_fixed');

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
              <div role="listitem">
                <button
                  type="button"
                  className={`concept-manage-trays__tray${effectiveSelectedId === CONCEPT_DEFAULT_TRAY_ID ? ' is-selected' : ''}`}
                  aria-current={effectiveSelectedId === CONCEPT_DEFAULT_TRAY_ID ? 'true' : undefined}
                  onClick={() => selectTray(CONCEPT_DEFAULT_TRAY_ID)}
                >
                  {t('concept.trays.default_tray')}
                </button>
              </div>
              {trays.map(tray => (
                <div key={tray.id} role="listitem">
                  <button
                    type="button"
                    className={`concept-manage-trays__tray${effectiveSelectedId === tray.id ? ' is-selected' : ''}`}
                    aria-current={effectiveSelectedId === tray.id ? 'true' : undefined}
                    onClick={() => selectTray(tray.id)}
                  >
                    {tray.name}
                  </button>
                </div>
              ))}
            </div>

            {newInputOpen ? (
              <form
                className="concept-manage-trays__edit"
                onSubmit={event => {
                  event.preventDefault();
                  submitNew();
                }}
              >
                <input
                  ref={newInputRef}
                  type="text"
                  className="concept-manage-trays__input"
                  data-concept-tray-edit="true"
                  aria-label={t('concept.trays.name_label')}
                  placeholder={t('concept.trays.name_label')}
                  value={newName}
                  onChange={event => setNewName(event.target.value)}
                  onKeyDown={event => {
                    if (event.key !== 'Escape') return;
                    event.preventDefault();
                    event.stopPropagation();
                    cancelNew();
                  }}
                />
                <div className="concept-manage-trays__edit-actions">
                  <button type="submit" className="concept-manage-trays__small-button">
                    {t('concept.trays.create')}
                  </button>
                  <button type="button" className="concept-manage-trays__small-button" onClick={cancelNew}>
                    {t('concept.trays.cancel')}
                  </button>
                </div>
              </form>
            ) : renameTray !== undefined ? (
              <form
                className="concept-manage-trays__edit"
                onSubmit={event => {
                  event.preventDefault();
                  submitRename();
                }}
              >
                <input
                  ref={renameInputRef}
                  type="text"
                  className="concept-manage-trays__input"
                  data-concept-tray-edit="true"
                  aria-label={t('concept.trays.name_label')}
                  value={renameName}
                  onChange={event => setRenameName(event.target.value)}
                  onKeyDown={event => {
                    if (event.key !== 'Escape') return;
                    event.preventDefault();
                    event.stopPropagation();
                    cancelRename();
                  }}
                />
                <div className="concept-manage-trays__edit-actions">
                  <button type="submit" className="concept-manage-trays__small-button">
                    {t('concept.trays.apply_name')}
                  </button>
                  <button type="button" className="concept-manage-trays__small-button" onClick={cancelRename}>
                    {t('concept.trays.cancel')}
                  </button>
                </div>
              </form>
            ) : null}
            {error !== null ? (
              <p role="alert" className="concept-manage-trays__error">{error}</p>
            ) : null}
          </div>

          <div className="concept-manage-trays__column">
            <div
              id="concept-manage-trays-dialogs-label"
              className="concept-manage-trays__label"
            >
              {t('concept.trays.dialogs')}
            </div>
            {selectedCustom !== undefined ? (
              <label className="concept-manage-trays__row concept-manage-trays__window-row">
                <input
                  type="checkbox"
                  className="concept-manage-trays__check"
                  checked={selectedCustom.visible}
                  onChange={event => setConceptTrayVisible(selectedCustom.id, event.target.checked)}
                />
                <span className="concept-manage-trays__row-label">
                  {t('concept.trays.show_tray')}
                </span>
              </label>
            ) : null}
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
                    onChange={event => setConceptTrayPanel(effectiveSelectedId, row.id, event.target.checked)}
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
              onClick={() => {
                setRenameId(null);
                setError(null);
                openManageTraysNewInput();
              }}
            >
              {t('concept.trays.new')}
            </button>
            <button
              type="button"
              className="concept-manage-trays__button"
              title={selectedCustom === undefined ? defaultFixed : undefined}
              disabled={selectedCustom === undefined}
              onClick={beginRename}
            >
              {t('concept.trays.rename')}
            </button>
            <button
              type="button"
              className="concept-manage-trays__button"
              title={selectedCustom === undefined ? defaultFixed : undefined}
              disabled={selectedCustom === undefined}
              onClick={deleteSelected}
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
