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
// `ManageTraysChrome`); `useManageTraysState` keeps the shared state owners,
// refs, focus effects, store subscriptions and new/rename validation, and this
// module renders the window, the delete confirmation, the event wiring and the
// self-gating export.
import { useSyncExternalStore } from 'react';
import {
  cancelManageTraysDelete,
  closeManageTraysDialog,
  closeManageTraysNewInput,
  confirmManageTraysDelete,
  manageTraysDialogOpen,
  openManageTraysNewInput,
  requestManageTraysDelete,
  selectManageTraysTray,
  subscribeManageTraysDialog,
} from './manage-trays-dialog.ts';
import {
  conceptDefaultTrayDock,
  setConceptDefaultTrayDock,
  setConceptTrayDock,
  setConceptTrayPanel,
  setConceptTrayVisible,
} from './tray-layout.ts';
import type { ConceptDefaultTrayDock, ConceptTrayDock } from './tray-layout.ts';
import { useManageTraysState } from './useManageTraysState.ts';
import { ManageTraysActions, ManageTraysTitlebar } from './ManageTraysChrome.tsx';
import { ManageTraysDock } from './ManageTraysDock.tsx';
import { ManageTraysList } from './ManageTraysList.tsx';
import { ManageTraysPanels } from './ManageTraysPanels.tsx';
import './concept-manage-trays.css';
import './concept-docked-trays.css';

function ManageTraysWindow() {
  const {
    t,
    trays,
    effectiveSelectedId,
    selectedCustom,
    pendingDeleteTray,
    renameTray,
    rows,
    newInputOpen,
    newName,
    setNewName,
    renameName,
    setRenameName,
    error,
    setRenameId,
    setError,
    firstCheckRef,
    newInputRef,
    renameInputRef,
    deleteButtonRef,
    confirmRef,
    confirmCancelRef,
    submitNew,
    submitRename,
  } = useManageTraysState();

  // Selection, inline-form entry, delete-confirm and dock/panel handlers stay
  // beside the rendered controls; the shared state owners, focus effects,
  // store subscriptions and the new/rename validation actions live in
  // `useManageTraysState`. The handler order below matches the original
  // window so the store writes and resets stay unchanged.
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
