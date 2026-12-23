// Shared state, store reads, focus effects and tray actions for the Manage
// Trays window, split out of `ManageTraysDialog.tsx`.
//
// This hook owns the four live store subscriptions, the draft names and
// validation error, every focus ref and effect, the derived tray selection and
// the panel rows, and the name validation/create/rename actions. The window
// module keeps the rendered titlebar, tray list, dock controls, panel
// checklist, delete confirmation and the remaining event handlers;
// `ManageTraysDialog` keeps the open-flag gate and export.
import { useEffect, useMemo, useRef, useState, useSyncExternalStore } from 'react';
import { useI18n } from '../../context.ts';
import {
  cancelManageTraysDelete,
  closeManageTraysDialog,
  closeManageTraysNewInput,
  manageTraysDeleteConfirmTrayId,
  manageTraysNewInputOpen,
  manageTraysPanelRows,
  manageTraysSelectedTrayId,
  selectManageTraysTray,
  subscribeManageTraysDeleteConfirm,
  subscribeManageTraysNewInput,
  subscribeManageTraysSelection,
} from './manage-trays-dialog.ts';
import {
  CONCEPT_DEFAULT_TRAY_ID,
  conceptTrayLayoutSnapshot,
  conceptTrayNameTaken,
  createConceptTray,
  renameConceptTray,
  subscribeConceptTrayLayout,
} from './tray-layout.ts';
import { suggestConceptTrayName } from './tray-names.ts';

/** The shared Manage Trays state, refs and actions the window renders. */
export function useManageTraysState() {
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

  return {
    t,
    trays,
    effectiveSelectedId,
    selectedCustom,
    pendingDeleteTray,
    deleteConfirmOpen,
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
  };
}
