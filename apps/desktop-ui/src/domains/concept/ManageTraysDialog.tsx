// The Manage Trays window: Default Tray plus every named tray on the left,
// the selected tray's panel checkboxes in the middle and the action column on
// the right. Every checkbox, name and visibility change reads and writes the
// live chrome-local stores in `tray-layout.ts`, so a toggle here updates the
// tray windows immediately and never touches the document.
//
// New opens an inline name form (Window > New Tray opens this window with the
// form already focused), Rename opens an inline rename form for a named tray,
// and Delete asks for confirmation inside the window before removing the
// selected named tray; its panels return to Default Tray. The confirmation can
// be cancelled, and Escape or a click outside it closes only the confirmation,
// not Manage Trays. Default Tray's Rename/Delete stay disabled with a neutral
// short explanation. The component gates itself on the store flag and is
// mounted by `ConceptDialogs`; it is a fixed overlay and does not portal on its
// own.
import React, { useEffect, useMemo, useRef, useState, useSyncExternalStore } from 'react';
import { Icon } from '../../icons.tsx';
import { useI18n } from '../../context.ts';
import {
  cancelManageTraysDelete,
  closeManageTraysDialog,
  closeManageTraysNewInput,
  confirmManageTraysDelete,
  manageTraysDeleteConfirmTrayId,
  manageTraysDialogOpen,
  manageTraysNewInputOpen,
  manageTraysPanelRows,
  manageTraysSelectedTrayId,
  openManageTraysNewInput,
  requestManageTraysDelete,
  selectManageTraysTray,
  subscribeManageTraysDeleteConfirm,
  subscribeManageTraysDialog,
  subscribeManageTraysNewInput,
  subscribeManageTraysSelection,
} from './manage-trays-dialog.ts';
import {
  CONCEPT_DEFAULT_TRAY_ID,
  conceptDefaultTrayDock,
  conceptTrayLayoutSnapshot,
  conceptTrayNameTaken,
  createConceptTray,
  renameConceptTray,
  setConceptDefaultTrayDock,
  setConceptTrayDock,
  setConceptTrayPanel,
  setConceptTrayVisible,
  subscribeConceptTrayLayout,
} from './tray-layout.ts';
import { suggestConceptTrayName } from './tray-names.ts';
import './concept-manage-trays.css';
import './concept-docked-trays.css';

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
  const pendingDeleteId = useSyncExternalStore(
    subscribeManageTraysDeleteConfirm,
    manageTraysDeleteConfirmTrayId,
    manageTraysDeleteConfirmTrayId,
  );
  const [newName, setNewName] = useState('');
  const [renameId, setRenameId] = useState<string | null>(null);
  const [renameName, setRenameName] = useState('');
  const [error, setError] = useState<string | null>(null);
  const firstCheckRef = useRef<HTMLInputElement | null>(null);
  const newInputRef = useRef<HTMLInputElement | null>(null);
  const renameInputRef = useRef<HTMLInputElement | null>(null);
  const deleteButtonRef = useRef<HTMLButtonElement | null>(null);
  const confirmRef = useRef<HTMLElement | null>(null);
  const confirmCancelRef = useRef<HTMLButtonElement | null>(null);
  const confirmPreviousFocusRef = useRef<HTMLElement | null>(null);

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
  const pendingDeleteTray = pendingDeleteId === null
    ? undefined
    : trays.find(tray => tray.id === pendingDeleteId);
  const deleteConfirmOpen = pendingDeleteTray !== undefined;
  const renameTray = renameId === null
    ? undefined
    : trays.find(tray => tray.id === renameId);
  const rows = useMemo(
    () => manageTraysPanelRows(effectiveSelectedId),
    [layout, effectiveSelectedId],
  );

  useEffect(() => {
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.key === 'Tab' && deleteConfirmOpen) {
        const dialog = confirmRef.current;
        if (dialog === null) return;
        const focusable = Array.from(dialog.querySelectorAll<HTMLButtonElement>('button:not([disabled])'));
        if (focusable.length === 0) {
          event.preventDefault();
          return;
        }
        const first = focusable[0];
        const last = focusable[focusable.length - 1];
        const active = document.activeElement;
        const inside = active !== null && dialog.contains(active);
        if (event.shiftKey && (!inside || active === first)) {
          event.preventDefault();
          last.focus();
        } else if (!event.shiftKey && (!inside || active === last)) {
          event.preventDefault();
          first.focus();
        }
        return;
      }
      if (event.key !== 'Escape' || event.isComposing) return;
      const target = event.target;
      if (target instanceof HTMLElement && target.dataset.conceptTrayEdit === 'true') return;
      event.preventDefault();
      event.stopPropagation();
      if (deleteConfirmOpen) {
        cancelManageTraysDelete();
        return;
      }
      closeManageTraysDialog();
    };
    window.addEventListener('keydown', onKeyDown, true);
    return () => window.removeEventListener('keydown', onKeyDown, true);
  }, [deleteConfirmOpen]);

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

  // Keep the delete confirmation honest: if its tray disappears (deleted
  // elsewhere or the layout reset), drop the confirmation step.
  useEffect(() => {
    if (pendingDeleteId !== null && pendingDeleteTray === undefined) {
      cancelManageTraysDelete();
    }
  }, [pendingDeleteId, pendingDeleteTray]);

  // Focus the safe Cancel action when the confirmation opens; hand focus back
  // to the Delete button on cancel, or to the first checkbox after a delete
  // (the Delete button is disabled once the selection returns to Default Tray).
  useEffect(() => {
    if (!deleteConfirmOpen) return;
    const previous = document.activeElement;
    confirmPreviousFocusRef.current = previous instanceof HTMLElement ? previous : null;
    confirmCancelRef.current?.focus();
    return () => {
      const target = confirmPreviousFocusRef.current;
      confirmPreviousFocusRef.current = null;
      const fallback = deleteButtonRef.current !== null && !deleteButtonRef.current.disabled
        ? deleteButtonRef.current
        : firstCheckRef.current;
      const focusable = target !== null
        && target.isConnected
        && !(target instanceof HTMLButtonElement && target.disabled)
        ? target
        : fallback;
      if (focusable !== null && focusable.isConnected) focusable.focus();
    };
  }, [deleteConfirmOpen]);

  useEffect(() => {
    setRenameId(null);
    setError(null);
  }, [effectiveSelectedId]);

  function selectTray(id: string): void {
    cancelManageTraysDelete();
    selectManageTraysTray(id);
    setRenameId(null);
    setError(null);
  }

  function beginRename(): void {
    if (selectedCustom === undefined) return;
    cancelManageTraysDelete();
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

  function beginDelete(): void {
    if (selectedCustom === undefined) return;
    closeManageTraysNewInput();
    setRenameId(null);
    setError(null);
    requestManageTraysDelete(selectedCustom.id);
  }

  function confirmDelete(): void {
    if (pendingDeleteTray === undefined) return;
    if (!confirmManageTraysDelete()) {
      setError(t('concept.trays.delete_failed'));
      return;
    }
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
              <>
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
                <div
                  className="concept-manage-trays__dock"
                  role="radiogroup"
                  aria-label={t('concept.trays.dock_label')}
                >
                  <span className="concept-manage-trays__label">
                    {t('concept.trays.dock_label')}
                  </span>
                  <div className="concept-manage-trays__dock-options">
                    {([
                      { dock: 'left', labelKey: 'concept.trays.dock_left' },
                      { dock: 'right', labelKey: 'concept.trays.dock_right' },
                      { dock: null, labelKey: 'concept.trays.dock_float' },
                    ] as const).map(entry => (
                      <button
                        key={entry.dock ?? 'float'}
                        type="button"
                        role="radio"
                        aria-checked={selectedCustom.dock === entry.dock}
                        className="concept-manage-trays__dock-option"
                        onClick={() => setConceptTrayDock(selectedCustom.id, entry.dock)}
                      >
                        {t(entry.labelKey)}
                      </button>
                    ))}
                  </div>
                </div>
              </>
            ) : (
              <div
                className="concept-manage-trays__dock concept-manage-trays__dock--default"
                role="radiogroup"
                aria-label={t('concept.trays.dock_label')}
                data-manage-trays-dock="default"
              >
                <span className="concept-manage-trays__label">
                  {t('concept.trays.dock_label')}
                </span>
                <div className="concept-manage-trays__dock-options">
                  {([
                    { dock: 'left', labelKey: 'concept.trays.dock_left' },
                    { dock: 'right', labelKey: 'concept.trays.dock_right' },
                    { dock: 'floating', labelKey: 'concept.trays.dock_float' },
                  ] as const).map(entry => (
                    <button
                      key={entry.dock}
                      type="button"
                      role="radio"
                      aria-checked={conceptDefaultTrayDock() === entry.dock}
                      className="concept-manage-trays__dock-option"
                      onClick={() => setConceptDefaultTrayDock(entry.dock)}
                    >
                      {t(entry.labelKey)}
                    </button>
                  ))}
                </div>
              </div>
            )}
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
                cancelManageTraysDelete();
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
              ref={deleteButtonRef}
              type="button"
              className="concept-manage-trays__button"
              title={selectedCustom === undefined ? defaultFixed : undefined}
              disabled={selectedCustom === undefined}
              onClick={beginDelete}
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

        {pendingDeleteTray !== undefined ? (
          <div
            className="concept-manage-trays__confirm-layer"
            onPointerDown={event => {
              if (event.target !== event.currentTarget) return;
              event.stopPropagation();
              cancelManageTraysDelete();
            }}
          >
            <section
              ref={confirmRef}
              className="concept-manage-trays__confirm"
              role="alertdialog"
              aria-modal="true"
              aria-labelledby="concept-manage-trays-delete-title"
              aria-describedby="concept-manage-trays-delete-message"
            >
              <h3
                id="concept-manage-trays-delete-title"
                className="concept-manage-trays__confirm-title"
              >
                {t('concept.trays.delete_confirm_title')}
              </h3>
              <p
                id="concept-manage-trays-delete-message"
                className="concept-manage-trays__confirm-text"
              >
                {t('concept.trays.delete_confirm_message', { name: pendingDeleteTray.name })}
              </p>
              <div className="concept-manage-trays__confirm-actions">
                <button
                  ref={confirmCancelRef}
                  type="button"
                  className="concept-manage-trays__confirm-button"
                  onClick={cancelManageTraysDelete}
                >
                  {t('concept.trays.delete_cancel')}
                </button>
                <button
                  type="button"
                  className="concept-manage-trays__confirm-button concept-manage-trays__confirm-button--delete"
                  onClick={confirmDelete}
                >
                  {t('concept.trays.delete_confirm')}
                </button>
              </div>
            </section>
          </div>
        ) : null}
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
