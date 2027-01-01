// file-size-exempt: single React component/function exceeds the limit; splitting requires component decomposition
// Layer States Manager: reads `cad_layer_states` and writes through the shared
// `LAYERSTATE` command funnel. New/Update, Rename, Delete, Restore and
// Import/Export are real host writes; Restore applies only the checked
// restore-mask bits (unchecked properties keep their values) and is confirmed by
// reading the live layer table back. `Edit...` is a read-only view.
import React, { useCallback, useEffect, useRef, useState } from 'react';
import { createPortal } from 'react-dom';
import { Icon } from '../icons.tsx';
import { Button, IconButton } from './primitives.tsx';
import { useI18n, useShell } from '../context.ts';
import { invoke } from '../host/invoke.ts';
import {
  LAYER_STATE_MANAGER_ACTIONS,
  LAYER_STATE_MASK_ALL,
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
import {
  LAYER_STATE_EMPTY_CELL,
  LAYER_STATE_LIST_COLUMN_KEYS,
  layerStateRowSummaryOf,
  layerStateSpaceLabelKey,
} from '../layers/layer-states-view.ts';
import { LayerStateEditDialog } from './LayerStateEditDialog.tsx';
import { LayerStateNamingDialog } from './LayerStateNamingDialog.tsx';
import { LayerStatesFileDialog } from './LayerStatesFileDialog.tsx';
import { LayerStatesPropertiesPanel } from './LayerStatesPropertiesPanel.tsx';
import './layer-states.css';

const FOCUSABLE = [
  'button:not([disabled])',
  '[href]',
  'input:not([disabled])',
  'select:not([disabled])',
  'textarea:not([disabled])',
  '[tabindex]:not([tabindex="-1"])',
].join(', ');

function trapTabKey(event: KeyboardEvent, node: HTMLElement | null): void {
  if (node === null) return;
  const focusable = Array.from(node.querySelectorAll<HTMLElement>(FOCUSABLE))
    .filter(element => element.getClientRects().length > 0);
  const first = focusable[0];
  if (first === undefined) {
    event.preventDefault();
    event.stopPropagation();
    node.focus();
    return;
  }
  const last = focusable[focusable.length - 1] ?? first;
  const active = document.activeElement;
  const inside = active !== null && active !== node && node.contains(active);
  if (event.shiftKey && (!inside || active === first)) {
    event.preventDefault();
    event.stopPropagation();
    last.focus({ preventScroll: true });
  } else if (!event.shiftKey && (!inside || active === last)) {
    event.preventDefault();
    event.stopPropagation();
    first.focus({ preventScroll: true });
  }
}

export interface LayerStatesDialogProps {
  readonly onClose: () => void;
  /** Called after a successful restore so the layer table is re-read. */
  readonly onChanged?: () => void;
}

type NamingRequest =
  | { readonly mode: 'new' }
  | { readonly mode: 'update'; readonly name: string }
  | { readonly mode: 'rename'; readonly name: string };

export function LayerStatesDialog({ onClose, onChanged }: LayerStatesDialogProps) {
  const { t } = useI18n();
  const shell = useShell();
  const noDocument = (shell.documentLabel ?? null) === null;
  // The additive status block is the live store summary; each row uses it for
  // the layer-count/mask line, falling back to the typed list read when the
  // block is absent or the row is newer than the last snapshot.
  const projectedLayerStates = shell.status?.layerStates?.states;
  const statusCapacity = shell.status?.layerStates?.capacity;
  const dialogRef = useRef<HTMLElement | null>(null);
  const statusErrorRef = useRef<string | null>(null);
  const metadataSyncRef = useRef<string | null>(null);
  const [states, setStates] = useState<readonly LayerStateRow[]>([]);
  const [cap, setCap] = useState(0);
  const [loading, setLoading] = useState(true);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [notice, setNotice] = useState<string | null>(null);
  const [descriptionDraft, setDescriptionDraft] = useState('');
  const [maskDraft, setMaskDraft] = useState(LAYER_STATE_MASK_ALL);
  const [selected, setSelected] = useState<string | null>(null);
  const [confirmDelete, setConfirmDelete] = useState<string | null>(null);
  const [naming, setNaming] = useState<NamingRequest | null>(null);
  const [editName, setEditName] = useState<string | null>(null);
  const [fileForm, setFileForm] = useState<'import' | 'export' | null>(null);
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
  useEffect(() => {
    let alive = true;
    if (noDocument) {
      setLoading(false);
      setStates([]);
      setCap(0);
      setSelected(null);
      setError(null);
      setNotice(null);
      return () => { alive = false; };
    }
    setLoading(true);
    void (async () => {
      await reload();
      if (!alive) return;
      setLoading(false);
    })();
    return () => { alive = false; };
  }, [noDocument, reload]);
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
    if (editName !== null && !states.some(row => row.name === editName)) setEditName(null);
  }, [editName, states]);
  // Escape closes the manager, or cancels the delete confirmation first. The
  // sub-dialogs and the Edit Layer State dialog own Escape/Tab while open, and
  // an in-flight write refuses every close path. Focus starts on the dialog and
  // returns to the opener when it unmounts.
  useEffect(() => {
    const previous = document.activeElement instanceof HTMLElement ? document.activeElement : null;
    dialogRef.current?.focus({ preventScroll: true });
    return () => {
      if (previous === null || !document.contains(previous)) return;
      try {
        previous.focus({ preventScroll: true });
      } catch {
        // The opener may have unmounted with its owner.
      }
    };
  }, []);
  useEffect(() => {
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.key === 'Tab') {
        if (event.isComposing || event.keyCode === 229) return;
        if (editName !== null || naming !== null || fileForm !== null) return;
        trapTabKey(event, dialogRef.current);
        return;
      }
      if (event.key !== 'Escape' || event.isComposing || event.keyCode === 229) return;
      if (editName !== null || naming !== null || fileForm !== null) return;
      event.preventDefault();
      event.stopPropagation();
      if (busy) return;
      if (confirmDelete !== null) {
        setConfirmDelete(null);
        return;
      }
      onClose();
    };
    window.addEventListener('keydown', onKeyDown, true);
    return () => window.removeEventListener('keydown', onKeyDown, true);
  }, [busy, confirmDelete, editName, fileForm, naming, onClose]);
  async function runRestoreOrDelete(action: 'restore' | 'delete', rawName: string): Promise<void> {
    if (busy || loading || noDocument) return;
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
  async function runMetadataWrite(
    mode: 'save' | 'update',
    rawName: string,
    descriptionInput: string,
    mask: number,
  ): Promise<boolean> {
    if (busy) return false;
    const name = rawName.trim();
    if (!name) {
      setError(t('layers.states.name_empty'));
      setNotice(null);
      return false;
    }
    const description = normalizeLayerStateDescription(descriptionInput);
    if (description === null) {
      setError(t('layers.states.description_invalid'));
      setNotice(null);
      return false;
    }
    const line = mode === 'save'
      ? layerStateSaveCommand(name, description, mask)
      : layerStateUpdateCommand(name, description, mask);
    if (!line) {
      setError(t('layers.states.name_invalid'));
      setNotice(null);
      return false;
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
        verdict = confirmLayerStateUpdate(name, await liveLayerCount(invoke), latest, description, mask);
        if (verdict.kind === 'ok') break;
      }
      if (latest) applyAnswer(latest);
      const hostReason = statusErrorRef.current;
      if (hostReason !== null && hostReason !== beforeStatus && isLayerStateError(hostReason)) {
        setError(hostReason);
        return false;
      }
      if (verdict && verdict.kind === 'ok') {
        setSelected(name);
        if (mode === 'save') setNotice(t('layers.states.saved', { name }));
        else setNotice(t('layers.states.updated', { name, count: verdict.layerCount }));
        return true;
      }
      if (verdict && (verdict.kind === 'description_mismatch' || verdict.kind === 'mask_mismatch')) {
        setError(t('layers.states.update_metadata_mismatch', { name }));
        return false;
      }
      if (verdict && verdict.kind === 'count_mismatch') {
        setError(t('layers.states.update_count_mismatch', {
          name,
          count: verdict.layerCount,
          expected: verdict.expected,
        }));
        return false;
      }
      setError(t(mode === 'save' ? 'layers.states.save_unconfirmed' : 'layers.states.update_unconfirmed', { name }));
      return false;
    } catch (writeError) {
      const reason = reasonText(writeError);
      setError(isLayerStateError(reason) ? reason : t('layers.states.write_failed'));
      return false;
    } finally {
      setBusy(false);
    }
  }
  /** `Rename`: rename the selected state in place and confirm the read-back. */
  async function runRename(oldName: string, newNameInput: string): Promise<boolean> {
    if (busy) return false;
    const newName = newNameInput.trim();
    if (!newName) {
      setError(t('layers.states.name_empty'));
      setNotice(null);
      return false;
    }
    const line = layerStateRenameCommand(oldName, newName);
    if (!line) {
      setError(t('layers.states.rename_invalid'));
      setNotice(null);
      return false;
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
        return false;
      }
      if (verdict && verdict.kind === 'ok') {
        setSelected(verdict.name);
        setNotice(t('layers.states.renamed', { old: oldName, new: verdict.name }));
        return true;
      }
      setError(t('layers.states.rename_unconfirmed', { old: oldName, new: newName }));
      return false;
    } catch (writeError) {
      const reason = reasonText(writeError);
      setError(isLayerStateError(reason) ? reason : t('layers.states.write_failed'));
      return false;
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
  async function submitNaming(name: string, description: string): Promise<void> {
    if (naming === null) return;
    let ok = false;
    if (naming.mode === 'rename') ok = await runRename(naming.name, name);
    else if (naming.mode === 'update') {
      ok = await runMetadataWrite('update', naming.name, description, maskDraft);
    } else {
      ok = await runMetadataWrite('save', name, description, maskDraft);
    }
    if (ok) setNaming(null);
  }
  const editRow = editName !== null ? findLayerStateRow({ states, cap }, editName) : null;
  const canNew = !loading && !busy && !noDocument;
  const canUpdate = selected !== null && !loading && !busy && !noDocument;
  const canRename = selected !== null && !loading && !busy && !noDocument;
  const canEdit = selected !== null && !loading && !busy && !noDocument;
  const canDelete = selected !== null && !loading && !busy && !noDocument;
  const requestClose = useCallback(() => {
    if (busy) return;
    onClose();
  }, [busy, onClose]);
  const pendingRestoreOptions = t('layers.states.pending_restore_options');
  return createPortal(
    <div
      className="layer-states__backdrop"
      onPointerDown={event => { if (event.target === event.currentTarget) requestClose(); }}
    >
      <section
        ref={dialogRef}
        className="layer-states"
        role="dialog"
        aria-modal="true"
        aria-labelledby="layer-states-title"
        aria-hidden={editName !== null || naming !== null || fileForm !== null || undefined}
        tabIndex={-1}
      >
        <header className="layer-states__head">
          <h2 id="layer-states-title"><Icon name="layers" size={15} />{t('layers.states.manager')}</h2>
          <IconButton
            icon="close"
            size="xs"
            label={t('layers.states.close')}
            title={busy ? t('layers.states.busy') : t('layers.states.close')}
            disabled={busy}
            onClick={requestClose}
          />
        </header>
        <div className="layer-states__body" aria-busy={loading || busy}>
          <div className="layer-states__meta">
            <span>{t('layers.states.count', { count: states.length, cap })}</span>
            {busy ? <span className="layer-states__busy" role="status">{t('layers.states.busy')}</span> : null}
          </div>
          {error ? <p className="layer-states__error" role="alert">{error}</p> : null}
          {notice ? <p className="layer-states__notice" role="status">{notice}</p> : null}
          {!loading && !noDocument && (statusCapacity ?? cap) > 0 && states.length >= (statusCapacity ?? cap) ? (
            <p className="layer-states__limit" role="status">
              {t('layers.states.limit_reached', { cap: statusCapacity ?? cap })}
            </p>
          ) : null}
          <div className={['layer-states__main', propertiesExpanded ? '' : 'is-collapsed'].filter(Boolean).join(' ')}>
            <div className="layer-states__list-area">
              <div className="layer-states__list-row">
                <fieldset className="layer-states__group layer-states__list-group">
                  <legend>{t('layers.states.list_group')}</legend>
                  <div className="layer-states__columns" aria-hidden="true">
                    {LAYER_STATE_LIST_COLUMN_KEYS.map(key => (
                      <span key={key}>{t(key)}</span>
                    ))}
                  </div>
                  {loading ? (
                    <div className="layer-states__skeleton" aria-hidden="true"><span /><span /><span /></div>
                  ) : noDocument ? (
                    <p className="layer-states__empty" role="status">{t('concept.tags.no_document')}</p>
                  ) : states.length === 0 ? (
                    error === null ? <p className="layer-states__empty">{t('layers.states.empty')}</p> : null
                  ) : (
                    <ul className="layer-states__list" aria-label={t('layers.states.manager')}>
                      {states.map(row => {
                        const active = selected === row.name;
                        const spaceKey = layerStateSpaceLabelKey(row.spaceRaw);
                        const summary = layerStateRowSummaryOf(row, projectedLayerStates);
                        return (
                          <li key={row.name}>
                            <button
                              type="button"
                              className={['layer-states__row', active ? 'is-selected' : ''].filter(Boolean).join(' ')}
                              aria-pressed={active}
                              disabled={busy || noDocument}
                              onClick={() => {
                                setSelected(row.name);
                                setConfirmDelete(null);
                                setNaming(null);
                                setError(null);
                              }}
                              onDoubleClick={() => { if (!busy) void runRestoreOrDelete('restore', row.name); }}
                            >
                              <span className="layer-states__row-name" title={row.name}>{row.name}</span>
                              <span className="layer-states__row-space">
                                {spaceKey ? t(spaceKey) : LAYER_STATE_EMPTY_CELL}
                              </span>
                              <span
                                className="layer-states__row-same"
                                title={t('layers.states.same_as_dwg_unavailable')}
                              >
                                {LAYER_STATE_EMPTY_CELL}
                              </span>
                              <span className="layer-states__row-description" title={row.description ?? ''}>
                                {row.description || LAYER_STATE_EMPTY_CELL}
                              </span>
                              <span className="layer-states__row-meta">
                                {summary.layerCount === null
                                  ? LAYER_STATE_EMPTY_CELL
                                  : t('layers.states.row_layer_count', { count: summary.layerCount })}
                                {' · '}
                                {summary.restoreMask === null
                                  ? LAYER_STATE_EMPTY_CELL
                                  : t('layers.states.row_restore_mask', { mask: summary.restoreMask })}
                              </span>
                            </button>
                          </li>
                        );
                      })}
                    </ul>
                  )}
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
                          disabled={!canNew}
                          onClick={() => {
                            setError(null);
                            setNotice(null);
                            setNaming({ mode: 'new' });
                          }}
                        >
                          {t(action.labelKey)}
                        </Button>
                      ) : action.id === 'update' ? (
                        <Button
                          variant="ghost"
                          size="xs"
                          disabled={!canUpdate}
                          title={t('layers.states.update_hint')}
                          onClick={() => {
                            if (selected === null) return;
                            setError(null);
                            setNotice(null);
                            setNaming({ mode: 'update', name: selected });
                          }}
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
                            setError(null);
                            setNotice(null);
                            setNaming({ mode: 'rename', name: selected });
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
                          disabled={selected === null || loading || busy || noDocument}
                          title={t('layers.states.export_hint')}
                          onClick={() => {
                            setFileForm('export');
                            setError(null);
                            setNotice(null);
                          }}
                        >
                          {t(action.labelKey)}
                        </Button>
                      ) : action.id === 'import' ? (
                        <Button
                          variant="ghost"
                          size="xs"
                          disabled={loading || busy || noDocument}
                          title={t('layers.states.import_hint')}
                          onClick={() => {
                            setFileForm('import');
                            setError(null);
                            setNotice(null);
                          }}
                        >
                          {t(action.labelKey)}
                        </Button>
                      ) : (
                        <Button
                          variant="ghost"
                          size="xs"
                          disabled
                          title={action.pendingKey !== null ? t(action.pendingKey) : undefined}
                        >
                          {t(action.labelKey)}
                        </Button>
                      )}
                    </React.Fragment>
                  ))}
                </div>
              </div>
              {/* Disabled: the host read has no Xref provenance to filter. */}
              <label className="layer-states__check" title={t('layers.states.pending_xref')}>
                <input type="checkbox" disabled />
                <span>{t('layers.states.xref_filter')}</span>
              </label>
              <fieldset className="layer-states__group">
                <legend>{t('layers.states.restore_options')}</legend>
                {LAYER_STATE_RESTORE_OPTION_LABEL_KEYS.map(key => (
                  <label key={key} className="layer-states__check" title={pendingRestoreOptions}>
                    <input type="checkbox" disabled />
                    <span>{t(key)}</span>
                  </label>
                ))}
              </fieldset>
            </div>
            {/* The 11 restore-mask bits are real stored values: checked from the
                selected state's mask, gate Restore, and are written by New/Update or RESTORE MASK. */}
            <LayerStatesPropertiesPanel
              mask={maskDraft}
              loading={loading}
              busy={busy}
              noDocument={noDocument}
              expanded={propertiesExpanded}
              onToggle={index => {
                setMaskDraft(mask => toggleLayerStateMaskBit(mask, index));
                setError(null);
                setNotice(null);
              }}
              onSelectAll={() => {
                setMaskDraft(LAYER_STATE_MASK_ALL);
                setError(null);
                setNotice(null);
              }}
              onClearAll={() => {
                setMaskDraft(0);
                setError(null);
                setNotice(null);
              }}
            />
          </div>
          <p className="layer-states__current">{t('layers.states.current_state')}</p>
          {confirmDelete !== null ? (
            <div className="layer-states__confirm" role="group" aria-label={t('layers.states.delete_confirm', { name: confirmDelete })}>
              <p>{t('layers.states.delete_confirm', { name: confirmDelete })}</p>
              <div className="layer-states__confirm-actions">
                <Button variant="ghost" size="xs" disabled={busy} onClick={() => setConfirmDelete(null)}>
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
            disabled={!selected || loading || busy || noDocument}
            onClick={() => { if (selected !== null) void runRestoreOrDelete('restore', selected); }}
          >
            {t('layers.states.restore')}
          </Button>
          <Button
            variant="ghost"
            size="xs"
            disabled={busy}
            title={busy ? t('layers.states.busy') : t('layers.states.close')}
            onClick={requestClose}
          >
            {t('layers.states.close')}
          </Button>
          <Button
            variant="ghost"
            size="xs"
            disabled
            title={t('layers.states.pending_help')}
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
      {naming !== null ? (
        <LayerStateNamingDialog
          mode={naming.mode}
          subjectName={naming.mode === 'new' ? undefined : naming.name}
          initialName={naming.mode === 'new' ? '' : naming.name}
          initialDescription={descriptionDraft}
          busy={busy}
          error={error}
          onSubmit={submitNaming}
          onClose={() => {
            if (busy) return;
            setNaming(null);
            setError(null);
          }}
        />
      ) : null}
      {fileForm !== null ? (
        <LayerStatesFileDialog
          mode={fileForm}
          busy={busy}
          error={error}
          onSubmit={async (path, replace) => {
            if (fileForm === 'export') await runExport(path);
            else await runImport(path, replace);
          }}
          onClose={() => {
            if (busy) return;
            setFileForm(null);
            setError(null);
          }}
        />
      ) : null}
    </div>,
    document.body,
  );
}
