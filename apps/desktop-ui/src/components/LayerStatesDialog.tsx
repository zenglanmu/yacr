// Layer States Manager: reads `cad_layer_states` and writes through the shared
// `LAYERSTATE` command funnel. New/Update, Rename, Delete, Restore and
// Import/Export are real host writes; Restore applies only the checked
// restore-mask bits (unchecked properties keep their values) and is confirmed by
// reading the live layer table back. `Edit...` is a read-only view. The Xref
// filter, the two Restore options, Help and Select layers to add stay pending.
import React, { useCallback, useEffect, useRef, useState } from 'react';
import { createPortal } from 'react-dom';
import { Icon } from '../icons.tsx';
import { Button, IconButton } from './primitives.tsx';
import { useI18n, useShell } from '../context.ts';
import { invoke } from '../host/invoke.ts';
import {
  LAYER_STATE_MANAGER_ACTIONS,
  LAYER_STATE_MASK_ALL,
  LAYER_STATE_PROPERTY_LABEL_KEYS,
  LAYER_STATE_RESTORE_OPTION_LABEL_KEYS,
  confirmLayerStateExportStatus,
  confirmLayerStateImport,
  confirmLayerStateImportStatus,
  confirmLayerStateRename,
  confirmLayerStateUpdate,
  findLayerStateRow,
  isLayerStateError,
  layerStateExportCommand,
  layerStateCommand,
  layerStateImportCommand,
  layerStateMaskHasBit,
  layerStateMaskUnknownBits,
  layerStateRenameCommand,
  layerStateRestoreCommand,
  layerStateRowReportsMask,
  layerStateSaveCommand,
  layerStateUpdateCommand,
  liveLayerCount,
  normalizeLayerStateDescription,
  pollLayerStates,
  readLayerStates,
  reasonText,
  restoreLayerStateAndConfirm,
  sleep,
  toggleLayerStateMaskBit,
} from '../layers/layer-states.ts';
import type {
  LayerStateRenameVerdict,
  LayerStateRestoreVerdict,
  LayerStateRow,
  LayerStatesAnswer,
  LayerStateUpdateVerdict,
} from '../layers/layer-states.ts';
import { LayerStateEditDialog } from './LayerStateEditDialog.tsx';
import './layer-states.css';
export interface LayerStatesDialogProps {
  readonly onClose: () => void;
  /** Called after a successful restore so the layer table is re-read. */
  readonly onChanged?: () => void;
}
export function LayerStatesDialog({ onClose, onChanged }: LayerStatesDialogProps) {
  const { t } = useI18n();
  const shell = useShell();
  const nameRef = useRef<HTMLInputElement | null>(null);
  const renameRef = useRef<HTMLInputElement | null>(null);
  const statusErrorRef = useRef<string | null>(null);
  const metadataSyncRef = useRef<string | null>(null);
  const [states, setStates] = useState<readonly LayerStateRow[]>([]);
  const [cap, setCap] = useState(0);
  const [loading, setLoading] = useState(true);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [notice, setNotice] = useState<string | null>(null);
  const [draft, setDraft] = useState('');
  const [descriptionDraft, setDescriptionDraft] = useState('');
  const [maskDraft, setMaskDraft] = useState(LAYER_STATE_MASK_ALL);
  const [selected, setSelected] = useState<string | null>(null);
  const [confirmDelete, setConfirmDelete] = useState<string | null>(null);
  const [renameOld, setRenameOld] = useState<string | null>(null);
  const [renameDraft, setRenameDraft] = useState('');
  const [editName, setEditName] = useState<string | null>(null);
  const [fileForm, setFileForm] = useState<'import' | 'export' | null>(null);
  const [pathDraft, setPathDraft] = useState('');
  const [replaceExisting, setReplaceExisting] = useState(false);
  const [propertiesExpanded, setPropertiesExpanded] = useState(true);
  statusErrorRef.current = typeof shell.status?.error === 'string' && shell.status.error.length > 0
    ? shell.status.error
    : statusErrorRef.current;
  const applyAnswer = useCallback((answer: { states: readonly LayerStateRow[]; cap: number }) => {
    setStates(answer.states);
    setCap(answer.cap);
    setSelected(previous => {
      if (previous && answer.states.some(row => row.name === previous)) return previous;
      return answer.states[0]?.name ?? null;
    });
  }, []);
  const reload = useCallback(async (retryWaiting = true): Promise<boolean> => {
    try {
      const answer = await readLayerStates(invoke);
      applyAnswer(answer);
      setError(null);
      return true;
    } catch (readError) {
      const reason = reasonText(readError);
      if (retryWaiting && reason.toLowerCase().includes('cad_waiting')) {
        await sleep(120);
        return reload(false);
      }
      setError(t('layers.states.read_failed', { reason }));
      return false;
    }
  }, [applyAnswer, t]);
  const initialFocusDone = useRef(false);
  useEffect(() => {
    let alive = true;
    setLoading(true);
    void (async () => {
      const ok = await reload();
      if (!alive) return;
      if (ok) setLoading(false);
      else setLoading(false);
    })();
    return () => { alive = false; };
  }, [reload]);
  useEffect(() => {
    if (loading || initialFocusDone.current) return;
    initialFocusDone.current = true;
    nameRef.current?.focus?.({ preventScroll: true });
  }, [loading]);
  // Selecting a row loads its stored description and restore-mask bits into the
  // metadata editor that New/Update writes.
  useEffect(() => {
    if (selected === null) return;
    const row = states.find(item => item.name === selected);
    if (!row) return;
    const description = row.description ?? '';
    const mask = row.restoreMask ?? LAYER_STATE_MASK_ALL;
    const signature = `${selected}\u0000${description}\u0000${mask}`;
    if (metadataSyncRef.current === signature) return;
    metadataSyncRef.current = signature;
    setDescriptionDraft(description);
    setMaskDraft(mask);
  }, [selected, states]);
  useEffect(() => {
    if (renameOld !== null && !states.some(row => row.name === renameOld)) {
      setRenameOld(null);
      setRenameDraft('');
    }
  }, [renameOld, states]);
  useEffect(() => {
    if (renameOld === null) return;
    renameRef.current?.focus?.();
    renameRef.current?.select?.();
  }, [renameOld]);
  // `New...` focuses the inline name field; saving stays the real
  // `LAYERSTATE SAVE` with the description and restore mask shown below it.
  const focusNewState = useCallback(() => {
    nameRef.current?.focus?.({ preventScroll: true });
    nameRef.current?.select?.();
  }, []);
  // Escape closes (or cancels a pending rename / delete confirm first). The Edit
  // Layer State dialog owns Escape while it is open, so the manager stands down.
  useEffect(() => {
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.key !== 'Escape' || event.isComposing) return;
      if (editName !== null) return;
      event.preventDefault();
      event.stopPropagation();
      if (renameOld !== null) {
        setRenameOld(null);
        setRenameDraft('');
        return;
      }
      if (confirmDelete !== null) {
        setConfirmDelete(null);
        return;
      }
      onClose();
    };
    window.addEventListener('keydown', onKeyDown, true);
    return () => window.removeEventListener('keydown', onKeyDown, true);
  }, [confirmDelete, editName, onClose, renameOld]);
  async function runRestoreOrDelete(action: 'restore' | 'delete', rawName: string): Promise<void> {
    if (busy) return;
    const name = rawName.trim();
    const row = action === 'restore' ? findLayerStateRow({ states, cap }, name) : null;
    let line: string | null;
    if (action === 'restore' && row && layerStateRowReportsMask(row)) {
      line = layerStateRestoreCommand(name, maskDraft);
    } else if (action === 'restore' && maskDraft !== LAYER_STATE_MASK_ALL) {
      setError(t('layers.states.restore_mask_unsupported_host', { name }));
      setNotice(null);
      return;
    } else {
      line = layerStateCommand(action, name);
    }
    if (!line) {
      setError(t('layers.states.name_empty'));
      setNotice(null);
      return;
    }
    setBusy(true);
    setError(null);
    setNotice(null);
    const beforeStatus = statusErrorRef.current;
    try {
      await shell.submitCommand(line);
      let latest: LayerStatesAnswer | null;
      let restoreVerdict: LayerStateRestoreVerdict | null = null;
      if (action === 'restore' && row) {
        const confirmed = await restoreLayerStateAndConfirm(invoke, row, maskDraft);
        latest = confirmed.latest;
        restoreVerdict = confirmed.verdict;
      } else {
        latest = await pollLayerStates(invoke, next => {
          const has = next.states.some(stateRow => stateRow.name === name);
          return action === 'delete' ? !has : true;
        });
      }
      const hostReason = statusErrorRef.current;
      const hostRefused = hostReason !== null && hostReason !== beforeStatus && isLayerStateError(hostReason);
      if (latest) applyAnswer(latest);
      if (hostRefused) {
        setError(hostReason);
        return;
      }
      if (action === 'restore') {
        if (restoreVerdict?.kind === 'ok') {
          setNotice(t('layers.states.restored', { name }));
          onChanged?.();
        } else if (restoreVerdict?.kind === 'property_mismatch') {
          setError(t('layers.states.restore_mismatch', {
            name, layer: restoreVerdict.layer, property: t(restoreVerdict.propertyKey),
          }));
        } else if (restoreVerdict?.kind === 'missing_layer') {
          setError(t('layers.states.restore_missing_layer', { name, layer: restoreVerdict.layer }));
        } else {
          setError(t('layers.states.restore_unconfirmed', { name }));
        }
        return;
      }
      if (latest && latest.states.some(stateRow => stateRow.name === name)) {
        setError(t('layers.states.write_failed'));
        return;
      }
      setConfirmDelete(null);
      setNotice(t('layers.states.deleted', { name }));
    } catch (writeError) {
      const reason = reasonText(writeError);
      setError(isLayerStateError(reason) ? reason : t('layers.states.write_failed'));
    } finally {
      setBusy(false);
    }
  }
  /** `New`/`Update`: write the current layer table with description and mask. */
  async function runMetadataWrite(mode: 'save' | 'update', rawName: string): Promise<void> {
    if (busy) return;
    const name = rawName.trim();
    if (!name) {
      setError(t('layers.states.name_empty'));
      setNotice(null);
      return;
    }
    const description = normalizeLayerStateDescription(descriptionDraft);
    if (description === null) {
      setError(t('layers.states.description_invalid'));
      setNotice(null);
      return;
    }
    const line = mode === 'save'
      ? layerStateSaveCommand(name, description, maskDraft)
      : layerStateUpdateCommand(name, description, maskDraft);
    if (!line) {
      setError(t('layers.states.name_invalid'));
      setNotice(null);
      return;
    }
    setBusy(true);
    setError(null);
    setNotice(null);
    const beforeStatus = statusErrorRef.current;
    try {
      await shell.submitCommand(line);
      let latest: LayerStatesAnswer | null = null;
      let verdict: LayerStateUpdateVerdict | null = null;
      for (let attempt = 0; attempt < 5; attempt += 1) {
        await sleep(70);
        try {
          latest = await readLayerStates(invoke);
        } catch {
          latest = null;
        }
        if (!latest) continue;
        verdict = confirmLayerStateUpdate(name, await liveLayerCount(invoke), latest, description, maskDraft);
        if (verdict.kind === 'ok') break;
      }
      if (latest) applyAnswer(latest);
      const hostReason = statusErrorRef.current;
      if (hostReason !== null && hostReason !== beforeStatus && isLayerStateError(hostReason)) {
        setError(hostReason);
        return;
      }
      if (verdict && verdict.kind === 'ok') {
        if (mode === 'save') {
          setDraft('');
          setSelected(name);
          setNotice(t('layers.states.saved', { name }));
        } else {
          setSelected(name);
          setNotice(t('layers.states.updated', { name, count: verdict.layerCount }));
        }
        return;
      }
      if (verdict && (verdict.kind === 'description_mismatch' || verdict.kind === 'mask_mismatch')) {
        setError(t('layers.states.update_metadata_mismatch', { name }));
        return;
      }
      if (verdict && verdict.kind === 'count_mismatch') {
        setError(t('layers.states.update_count_mismatch', {
          name,
          count: verdict.layerCount,
          expected: verdict.expected,
        }));
        return;
      }
      setError(t(mode === 'save' ? 'layers.states.save_unconfirmed' : 'layers.states.update_unconfirmed', { name }));
    } catch (writeError) {
      const reason = reasonText(writeError);
      setError(isLayerStateError(reason) ? reason : t('layers.states.write_failed'));
    } finally {
      setBusy(false);
    }
  }
  async function runSave(): Promise<void> {
    await runMetadataWrite('save', draft);
  }
  async function runUpdate(rawName: string): Promise<void> {
    await runMetadataWrite('update', rawName);
  }
  /** `Rename`: rename the selected state in place and confirm the read-back. */
  async function runRename(): Promise<void> {
    if (busy || renameOld === null) return;
    const oldName = renameOld;
    const newName = renameDraft.trim();
    if (!newName) {
      setError(t('layers.states.name_empty'));
      setNotice(null);
      return;
    }
    const line = layerStateRenameCommand(oldName, newName);
    if (!line) {
      setError(t('layers.states.rename_invalid'));
      setNotice(null);
      return;
    }
    setBusy(true);
    setError(null);
    setNotice(null);
    const beforeStatus = statusErrorRef.current;
    let before: LayerStatesAnswer = { states, cap };
    try {
      before = await readLayerStates(invoke);
    } catch {
      before = { states, cap };
    }
    try {
      await shell.submitCommand(line);
      let latest: LayerStatesAnswer | null = null;
      let verdict: LayerStateRenameVerdict | null = null;
      for (let attempt = 0; attempt < 6; attempt += 1) {
        await sleep(70);
        try {
          latest = await readLayerStates(invoke);
        } catch {
          latest = null;
        }
        if (!latest) continue;
        verdict = confirmLayerStateRename(before, latest, oldName, newName);
        if (verdict.kind === 'ok') break;
      }
      if (latest) applyAnswer(latest);
      const hostReason = statusErrorRef.current;
      if (hostReason !== null && hostReason !== beforeStatus && isLayerStateError(hostReason)) {
        setError(hostReason);
        return;
      }
      if (verdict && verdict.kind === 'ok') {
        setSelected(verdict.name);
        setRenameOld(null);
        setRenameDraft('');
        setNotice(t('layers.states.renamed', { old: oldName, new: verdict.name }));
        return;
      }
      setError(t('layers.states.rename_unconfirmed', { old: oldName, new: newName }));
    } catch (writeError) {
      const reason = reasonText(writeError);
      setError(isLayerStateError(reason) ? reason : t('layers.states.write_failed'));
    } finally {
      setBusy(false);
    }
  }
  /**
   * `Export...`: `LAYERSTATE EXPORT "<name>" "<path.las>"`. Success is only
   * reported after the host's own `layerstate.exported` status and a state
   * read-back still lists the state.
   */
  async function runExport(rawPath: string): Promise<void> {
    if (busy || selected === null) return;
    const name = selected;
    const path = rawPath.trim();
    const line = layerStateExportCommand(name, path);
    if (!line) {
      setError(t('layers.states.path_invalid'));
      setNotice(null);
      return;
    }
    setBusy(true);
    setError(null);
    setNotice(null);
    const beforeStatus = statusErrorRef.current;
    try {
      await shell.submitCommand(line);
      for (let attempt = 0; attempt < 6; attempt += 1) {
        await sleep(70);
        const status = statusErrorRef.current;
        if (status === null || status === beforeStatus) continue;
        const confirmed = confirmLayerStateExportStatus(status, name, path);
        if (confirmed.kind === 'ok') {
          try {
            const answer = await readLayerStates(invoke);
            if (!findLayerStateRow(answer, name)) {
              setError(t('layers.states.export_unconfirmed', { name, path }));
              return;
            }
            applyAnswer(answer);
          } catch {
            setError(t('layers.states.export_unconfirmed', { name, path }));
            return;
          }
          setFileForm(null);
          setPathDraft('');
          setNotice(t('layers.states.exported', { name, path, bytes: confirmed.bytes }));
          return;
        }
        if (isLayerStateError(status)) {
          setError(status);
          return;
        }
      }
      setError(t('layers.states.export_unconfirmed', { name, path }));
    } catch (writeError) {
      const reason = reasonText(writeError);
      setError(isLayerStateError(reason) ? reason : t('layers.states.write_failed'));
    } finally {
      setBusy(false);
    }
  }
  /**
   * `Import...`: `LAYERSTATE IMPORT "<path.las>" [REPLACE]`, confirmed by the
   * host's status and a read-back showing the imported state as newest.
   */
  async function runImport(rawPath: string, replace: boolean): Promise<void> {
    if (busy) return;
    const path = rawPath.trim();
    const line = layerStateImportCommand(path, replace);
    if (!line) {
      setError(t('layers.states.path_invalid'));
      setNotice(null);
      return;
    }
    setBusy(true);
    setError(null);
    setNotice(null);
    const beforeStatus = statusErrorRef.current;
    let before: LayerStatesAnswer = { states: [], cap: 0 };
    try {
      before = await readLayerStates(invoke);
    } catch (readError) {
      setError(t('layers.states.read_failed', { reason: reasonText(readError) }));
      setBusy(false);
      return;
    }
    try {
      await shell.submitCommand(line);
      let latest: LayerStatesAnswer | null = null;
      let importedName: string | null = null;
      for (let attempt = 0; attempt < 6; attempt += 1) {
        await sleep(70);
        try {
          latest = await readLayerStates(invoke);
        } catch {
          latest = null;
        }
        const status = statusErrorRef.current;
        if (status === null || status === beforeStatus) continue;
        const statusCheck = confirmLayerStateImportStatus(status, path, replace);
        if (statusCheck.kind === 'ok') {
          importedName = statusCheck.name;
          if (!latest) continue;
          const verdict = confirmLayerStateImport(before, latest, importedName, replace);
          if (verdict.kind === 'ok') {
            applyAnswer(latest);
            setSelected(importedName);
            setFileForm(null);
            setPathDraft('');
            setReplaceExisting(false);
            setNotice(t('layers.states.imported', { name: importedName, count: verdict.layerCount }));
            return;
          }
          continue;
        }
        if (isLayerStateError(status)) {
          if (latest) applyAnswer(latest);
          setError(status);
          return;
        }
      }
      if (latest) applyAnswer(latest);
      setError(t('layers.states.import_unconfirmed', { name: importedName ?? path, path }));
    } catch (writeError) {
      const reason = reasonText(writeError);
      setError(isLayerStateError(reason) ? reason : t('layers.states.write_failed'));
    } finally {
      setBusy(false);
    }
  }
  function submitSave(event: React.FormEvent<HTMLFormElement>) {
    event.preventDefault();
    void runSave();
  }
  const editRow = editName !== null ? findLayerStateRow({ states, cap }, editName) : null;
  useEffect(() => {
    if (editName !== null && !states.some(row => row.name === editName)) setEditName(null);
  }, [editName, states]);
  const canUpdate = selected !== null && !loading && !busy;
  const canRename = selected !== null && !loading && !busy;
  const canEdit = selected !== null && !loading && !busy;
  const canDelete = selected !== null && !busy;
  const pendingRestoreOptions = t('layers.states.pending_restore_options');
  const canSubmitRename = !busy && renameDraft.trim() !== ''
    && renameDraft.trim() !== renameOld;
  return createPortal(
    <div
      className="layer-states__backdrop"
      onPointerDown={event => { if (event.target === event.currentTarget) onClose(); }}
    >
      <section
        className="layer-states"
        role="dialog"
        aria-modal="true"
        aria-labelledby="layer-states-title"
        aria-describedby="layer-states-hint"
      >
        <header className="layer-states__head">
          <h2 id="layer-states-title"><Icon name="layers" size={15} />{t('layers.states.manager')}</h2>
          <IconButton
            icon="close"
            size="xs"
            label={t('layers.states.close')}
            onClick={onClose}
          />
        </header>
        <div className="layer-states__body" aria-busy={loading || busy}>
          <p id="layer-states-hint" className="layer-states__hint">{t('layers.states.hint')}</p>
          <form className="layer-states__new" onSubmit={submitSave}>
            <label className="layer-states__name-label" htmlFor="layer-states-name">
              {t('layers.states.name_label')}
            </label>
            <input
              id="layer-states-name"
              ref={nameRef}
              className="layer-states__name"
              type="text"
              value={draft}
              placeholder={t('layers.states.new_placeholder')}
              autoComplete="off"
              spellCheck={false}
              aria-invalid={error === t('layers.states.name_empty') ? true : undefined}
              disabled={loading || busy}
              onChange={event => { setDraft(event.target.value); setError(null); setNotice(null); }}
            />
            <Button
              type="submit"
              variant="solid"
              size="xs"
              icon="plus"
              iconSize={13}
              disabled={loading || busy || draft.trim() === ''}
            >
              {t('layers.states.save')}
            </Button>
            <label className="layer-states__name-label" htmlFor="layer-states-description">
              {t('layers.states.description_label')}
            </label>
            <input
              id="layer-states-description"
              className="layer-states__name layer-states__name-wide"
              type="text"
              value={descriptionDraft}
              placeholder={t('layers.states.description_placeholder')}
              autoComplete="off"
              spellCheck={false}
              disabled={loading || busy}
              onChange={event => {
                setDescriptionDraft(event.target.value);
                setError(null);
                setNotice(null);
              }}
            />
          </form>
          {renameOld !== null ? (
            <form
              className="layer-states__rename-form"
              onSubmit={event => { event.preventDefault(); void runRename(); }}
            >
              <label className="layer-states__name-label" htmlFor="layer-states-rename">
                {t('layers.states.rename_label', { name: renameOld })}
              </label>
              <input
                id="layer-states-rename"
                ref={renameRef}
                className="layer-states__name"
                type="text"
                value={renameDraft}
                autoComplete="off"
                spellCheck={false}
                disabled={busy}
                onChange={event => {
                  setRenameDraft(event.target.value);
                  setError(null);
                  setNotice(null);
                }}
              />
              <Button
                type="submit"
                variant="solid"
                size="xs"
                disabled={!canSubmitRename}
              >
                {t('layers.states.rename_action')}
              </Button>
              <Button
                type="button"
                variant="ghost"
                size="xs"
                disabled={busy}
                onClick={() => { setRenameOld(null); setRenameDraft(''); }}
              >
                {t('tool.cancel')}
              </Button>
            </form>
          ) : null}
          <div className="layer-states__meta">
            <span>{t('layers.states.count', { count: states.length, cap })}</span>
            {busy ? <span className="layer-states__busy" role="status">{t('layers.states.busy')}</span> : null}
          </div>
          {error ? <p className="layer-states__error" role="alert">{error}</p> : null}
          {notice ? <p className="layer-states__notice" role="status">{notice}</p> : null}
          {fileForm !== null ? (
            <form
              className="layer-states__file-form"
              onSubmit={event => {
                event.preventDefault();
                if (fileForm === 'export') void runExport(pathDraft);
                else void runImport(pathDraft, replaceExisting);
              }}
            >
              <label className="layer-states__name-label" htmlFor="layer-states-path">
                {t(fileForm === 'export' ? 'layers.states.export_path_label' : 'layers.states.import_path_label')}
              </label>
              <input
                id="layer-states-path"
                className="layer-states__name"
                type="text"
                value={pathDraft}
                placeholder={t('layers.states.path_placeholder')}
                autoComplete="off"
                spellCheck={false}
                disabled={busy}
                onChange={event => { setPathDraft(event.target.value); setError(null); setNotice(null); }}
              />
              {fileForm === 'import' ? (
                <label className="layer-states__check">
                  <input
                    type="checkbox"
                    checked={replaceExisting}
                    disabled={busy}
                    onChange={event => { setReplaceExisting(event.target.checked); setError(null); setNotice(null); }}
                  />
                  <span>{t('layers.states.replace_existing')}</span>
                </label>
              ) : null}
              <Button
                type="submit"
                variant="solid"
                size="xs"
                disabled={busy || pathDraft.trim() === ''}
              >
                {t(fileForm === 'export' ? 'layers.states.export_action' : 'layers.states.import_action')}
              </Button>
              <Button
                type="button"
                variant="ghost"
                size="xs"
                disabled={busy}
                onClick={() => { setFileForm(null); setPathDraft(''); setReplaceExisting(false); }}
              >
                {t('tool.cancel')}
              </Button>
            </form>
          ) : null}
          <div className={['layer-states__main', propertiesExpanded ? '' : 'is-collapsed'].filter(Boolean).join(' ')}>
            <div className="layer-states__list-area">
              <div className="layer-states__list-row">
                <fieldset className="layer-states__group layer-states__list-group">
                  <legend>{t('layers.states.list_group')}</legend>
                  <div className="layer-states__columns" aria-hidden="true">
                    <span>{t('layers.column.name')}</span>
                    <span>{t('layers.states.col_layers')}</span>
                    <span>{t('layers.states.col_description')}</span>
                    <span>{t('layers.states.col_space')}</span>
                  </div>
                  {loading ? (
                    <div className="layer-states__skeleton" aria-hidden="true"><span /><span /><span /></div>
                  ) : states.length === 0 ? (
                    <p className="layer-states__empty">{t('layers.states.empty')}</p>
                  ) : (
                    <ul className="layer-states__list" aria-label={t('layers.states.manager')}>
                      {states.map(row => {
                        const active = selected === row.name;
                        return (
                          <li key={row.name}>
                            <button
                              type="button"
                              className={['layer-states__row', active ? 'is-selected' : ''].filter(Boolean).join(' ')}
                              aria-pressed={active}
                              disabled={busy}
                              onClick={() => {
                                setSelected(row.name);
                                setConfirmDelete(null);
                                setRenameOld(null);
                                setError(null);
                              }}
                              onDoubleClick={() => { if (!busy) void runRestoreOrDelete('restore', row.name); }}
                            >
                              <span className="layer-states__row-name">{row.name}</span>
                              <span className="layer-states__row-count">{row.layerCount}</span>
                              <span className="layer-states__row-description" title={row.description ?? ''}>
                                {row.description || '—'}
                              </span>
                              <span className="layer-states__row-space" title={t('layers.states.space_raw_note')}>
                                {t('layers.states.space_raw_value', { value: row.spaceRaw ?? 0 })}
                              </span>
                            </button>
                          </li>
                        );
                      })}
                    </ul>
                  )}
                  <p className="layer-states__omitted">{t('layers.states.columns_omitted')}</p>
                </fieldset>
                {/* Official button order: New..., Update, Edit..., Rename,
                    Delete, Import..., Export... Every list-side button is real;
                    Edit... opens the read-only captured-layer dialog. */}
                <div className="layer-states__state-actions" aria-label={t('layers.states.list_group')} role="group">
                  {LAYER_STATE_MANAGER_ACTIONS.map(action => (
                    <React.Fragment key={action.id}>
                      {action.id === 'import' ? (
                        <span className="layer-states__actions-gap" aria-hidden="true" />
                      ) : null}
                      {action.id === 'new' ? (
                        <Button
                          variant="ghost"
                          size="xs"
                          disabled={loading || busy}
                          onClick={focusNewState}
                        >
                          {t(action.labelKey)}
                        </Button>
                      ) : action.id === 'update' ? (
                        <Button
                          variant="ghost"
                          size="xs"
                          disabled={!canUpdate}
                          title={t('layers.states.update_hint')}
                          onClick={() => { if (selected !== null) void runUpdate(selected); }}
                        >
                          {t(action.labelKey)}
                        </Button>
                      ) : action.id === 'edit' ? (
                        <Button
                          variant="ghost"
                          size="xs"
                          disabled={!canEdit}
                          title={t('layers.states.edit_hint')}
                          aria-haspopup="dialog"
                          onClick={() => { if (selected !== null) setEditName(selected); }}
                        >
                          {t(action.labelKey)}
                        </Button>
                      ) : action.id === 'rename' ? (
                        <Button
                          variant="ghost"
                          size="xs"
                          disabled={!canRename}
                          title={t('layers.states.rename_hint')}
                          onClick={() => {
                            if (selected === null) return;
                            setRenameOld(selected);
                            setRenameDraft(selected);
                            setError(null);
                            setNotice(null);
                          }}
                        >
                          {t(action.labelKey)}
                        </Button>
                      ) : action.id === 'delete' ? (
                        <Button
                          variant="ghost"
                          size="xs"
                          className="layer-states__danger"
                          disabled={!canDelete || confirmDelete !== null}
                          onClick={() => { if (selected !== null) setConfirmDelete(selected); }}
                        >
                          {t(action.labelKey)}
                        </Button>
                      ) : action.id === 'export' ? (
                        <Button
                          variant="ghost"
                          size="xs"
                          disabled={selected === null || loading || busy}
                          title={t('layers.states.export_hint')}
                          onClick={() => { setFileForm('export'); setPathDraft(''); setError(null); setNotice(null); }}
                        >
                          {t(action.labelKey)}
                        </Button>
                      ) : action.id === 'import' ? (
                        <Button
                          variant="ghost"
                          size="xs"
                          disabled={loading || busy}
                          title={t('layers.states.import_hint')}
                          onClick={() => { setFileForm('import'); setPathDraft(''); setReplaceExisting(false); setError(null); setNotice(null); }}
                        >
                          {t(action.labelKey)}
                        </Button>
                      ) : (
                        <Button
                          variant="ghost"
                          size="xs"
                          disabled
                          title={action.pendingKey !== null ? t(action.pendingKey) : undefined}
                          aria-describedby="layer-states-pending-note"
                        >
                          {t(action.labelKey)}
                        </Button>
                      )}
                    </React.Fragment>
                  ))}
                </div>
              </div>
              {/* Disabled pending: the host read has no Xref provenance to filter. */}
              <label className="layer-states__check" title={t('layers.states.pending_xref')}>
                <input type="checkbox" disabled aria-describedby="layer-states-pending-note" />
                <span>{t('layers.states.xref_filter')}</span>
              </label>
              <fieldset className="layer-states__group">
                <legend>{t('layers.states.restore_options')}</legend>
                {LAYER_STATE_RESTORE_OPTION_LABEL_KEYS.map(key => (
                  <label key={key} className="layer-states__check" title={pendingRestoreOptions}>
                    <input type="checkbox" disabled aria-describedby="layer-states-pending-note" />
                    <span>{t(key)}</span>
                  </label>
                ))}
              </fieldset>
            </div>
            {/* The 11 restore-mask bits are real stored values: checked from the
                selected state's mask, gate Restore, and are written by New/Update or RESTORE MASK. */}
            <fieldset
              id="layer-states-properties"
              className="layer-states__group layer-states__properties"
              hidden={!propertiesExpanded}
            >
              <legend>{t('layers.states.properties_group')}</legend>
              <ul className="layer-states__property-list">
                {LAYER_STATE_PROPERTY_LABEL_KEYS.map((key, index) => (
                  <li key={key}>
                    <label className="layer-states__check" title={t('layers.states.mask_note')}>
                      <input
                        type="checkbox"
                        checked={layerStateMaskHasBit(maskDraft, index)}
                        disabled={loading || busy}
                        aria-describedby="layer-states-mask-note"
                        onChange={() => {
                          setMaskDraft(mask => toggleLayerStateMaskBit(mask, index));
                          setError(null);
                          setNotice(null);
                        }}
                      />
                      <span>{t(key)}</span>
                    </label>
                  </li>
                ))}
              </ul>
              <div className="layer-states__property-actions">
                <Button
                  variant="ghost"
                  size="xs"
                  disabled={loading || busy}
                  onClick={() => { setMaskDraft(LAYER_STATE_MASK_ALL); setError(null); setNotice(null); }}
                >
                  {t('layers.states.select_all')}
                </Button>
                <Button
                  variant="ghost"
                  size="xs"
                  disabled={loading || busy}
                  onClick={() => { setMaskDraft(0); setError(null); setNotice(null); }}
                >
                  {t('layers.states.clear_all')}
                </Button>
              </div>
              <p id="layer-states-mask-note" className="layer-states__pending">
                {t('layers.states.mask_note')}
              </p>
              {layerStateMaskUnknownBits(maskDraft) !== 0 ? (
                <p className="layer-states__pending">
                  {t('layers.states.mask_unknown_bits', { mask: maskDraft })}
                </p>
              ) : null}
            </fieldset>
          </div>
          <p id="layer-states-pending-note" className="layer-states__pending">{t('layers.states.pending_note')}</p>
          <p className="layer-states__current">{t('layers.states.current_state')}</p>
          {confirmDelete !== null ? (
            <div className="layer-states__confirm" role="group" aria-label={t('layers.states.delete_confirm', { name: confirmDelete })}>
              <p>{t('layers.states.delete_confirm', { name: confirmDelete })}</p>
              <div className="layer-states__confirm-actions">
                <Button variant="ghost" size="xs" onClick={() => setConfirmDelete(null)}>
                  {t('tool.cancel')}
                </Button>
                <Button
                  variant="ghost"
                  size="xs"
                  icon="trash"
                  iconSize={13}
                  className="layer-states__danger"
                  disabled={busy}
                  onClick={() => { void runRestoreOrDelete('delete', confirmDelete); }}
                >
                  {t('layers.states.confirm_delete')}
                </Button>
              </div>
            </div>
          ) : null}
        </div>
        <footer className="layer-states__footer">
          <span className="layer-states__spacer" />
          <Button
            variant="ghost"
            size="xs"
            disabled={!selected || busy}
            onClick={() => { if (selected !== null) void runRestoreOrDelete('restore', selected); }}
          >
            {t('layers.states.restore')}
          </Button>
          <Button variant="ghost" size="xs" onClick={onClose}>
            {t('layers.states.close')}
          </Button>
          <Button
            variant="ghost"
            size="xs"
            disabled
            title={t('layers.states.pending_help')}
            aria-describedby="layer-states-pending-note"
          >
            {t('layers.states.help')}
          </Button>
          <IconButton
            icon={propertiesExpanded ? 'chevronLeft' : 'chevronRight'}
            size="xs"
            label={propertiesExpanded
              ? t('layers.states.collapse_properties')
              : t('layers.states.expand_properties')}
            className="layer-states__collapse"
            aria-expanded={propertiesExpanded}
            aria-controls="layer-states-properties"
            onClick={() => setPropertiesExpanded(open => !open)}
          />
        </footer>
      </section>
      {editName !== null && editRow !== null ? (
        <LayerStateEditDialog
          row={editRow}
          onClose={() => setEditName(null)}
        />
      ) : null}
    </div>,
    document.body,
  );
}
