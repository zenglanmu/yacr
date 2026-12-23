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
//
// The tray list, dock controls, panel checklist and chrome are display-only
// siblings (`ManageTraysList`, `ManageTraysDock`, `ManageTraysPanels`,
// `ManageTraysChrome`); this window keeps every state owner, ref, effect,
// validation, focus rule and store write.
import { useEffect, useMemo, useRef, useState, useSyncExternalStore } from 'react';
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
import type { ConceptDefaultTrayDock, ConceptTrayDock } from './tray-layout.ts';
import { suggestConceptTrayName } from './tray-names.ts';
import { ManageTraysActions, ManageTraysTitlebar } from './ManageTraysChrome.tsx';
import { ManageTraysDock } from './ManageTraysDock.tsx';
import { ManageTraysList } from './ManageTraysList.tsx';
import { ManageTraysPanels } from './ManageTraysPanels.tsx';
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

  function beginNew(): void {
    cancelManageTraysDelete();
    setRenameId(null);
    setError(null);
    openManageTraysNewInput();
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

  function setSelectedTrayVisible(visible: boolean): void {
    if (selectedCustom === undefined) return;
    setConceptTrayVisible(selectedCustom.id, visible);
  }

  function setSelectedTrayDock(dock: ConceptTrayDock): void {
    if (selectedCustom === undefined) return;
    setConceptTrayDock(selectedCustom.id, dock);
  }

  function setDefaultTrayDock(dock: ConceptDefaultTrayDock): void {
    setConceptDefaultTrayDock(dock);
  }

  function toggleTrayPanel(panelId: string, visible: boolean): void {
    setConceptTrayPanel(effectiveSelectedId, panelId, visible);
  }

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
        <ManageTraysTitlebar onClose={closeManageTraysDialog} />

        <div className="concept-manage-trays__body">
          <ManageTraysList
            trays={trays}
            effectiveSelectedId={effectiveSelectedId}
            newInputOpen={newInputOpen}
            newName={newName}
            renameTray={renameTray}
            renameName={renameName}
            error={error}
            newInputRef={newInputRef}
            renameInputRef={renameInputRef}
            onSelectTray={selectTray}
            onNewNameChange={setNewName}
            onSubmitNew={submitNew}
            onCancelNew={cancelNew}
            onRenameNameChange={setRenameName}
            onSubmitRename={submitRename}
            onCancelRename={cancelRename}
          />

          <div className="concept-manage-trays__column">
            <div
              id="concept-manage-trays-dialogs-label"
              className="concept-manage-trays__label"
            >
              {t('concept.trays.dialogs')}
            </div>
            <ManageTraysDock
              selectedCustom={selectedCustom}
              defaultDock={conceptDefaultTrayDock()}
              onSetVisible={setSelectedTrayVisible}
              onSetDock={setSelectedTrayDock}
              onSetDefaultDock={setDefaultTrayDock}
            />
            <ManageTraysPanels
              rows={rows}
              firstCheckRef={firstCheckRef}
              onTogglePanel={toggleTrayPanel}
            />
          </div>

          <ManageTraysActions
            canManageCustom={selectedCustom !== undefined}
            deleteButtonRef={deleteButtonRef}
            onNew={beginNew}
            onRename={beginRename}
            onDelete={beginDelete}
            onClose={closeManageTraysDialog}
          />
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
