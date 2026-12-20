// Layer States Manager: the Layer Properties Manager's companion dialog.
//
// Reads the structured `cad_layer_states` host read and writes through the
// existing typed `LAYERSTATE SAVE|RESTORE|DELETE <name>` command path via the
// shared command funnel. The store is bounded by the host's cap and is saved
// with the drawing (`.ymodel` `document.json` → `variables.layer_states`); the
// dialog says so plainly and never invents a state or hides a failure.
//
// Layout follows the recorded official reference screenshot:
//   - `Layer states` list (Name + the host's real layer count) with the
//     official right-hand button column: New..., Update, Edit..., Rename,
//     Delete, Import..., Export...
//   - `Don't list layer states in Xrefs` and `Restore options` on the left
//   - `Layer properties to restore` (11 items) + Select All / Clear All on the
//     right, collapsible from the footer's circular arrow button
//   - `Current layer state:` status line and the Restore / Close / Help footer.
//
// `Update` is a real write: `LAYERSTATE SAVE <selected>` re-saves the current
// layer table under the selected name, which the host's store replaces (and
// re-appends as the newest snapshot). The dialog then **reads back**
// `cad_layer_states` plus the live `cad_layers` row count and only reports the
// update once the host's own answer shows that state as newest with the drawing's
// layer count; a stale or partial answer is reported as unconfirmed.
//
// `Edit...` opens the Edit Layer State shell: the real state name and captured
// layer count, with every per-layer `Restore` checkbox, the two `Restore options`
// and the Restore column rendered disabled pending — the host has no per-layer
// edit or partial-restore command, so the shell writes nothing (OK closes).
//
// Honest gaps: `cad_layer_states` carries only `{name, layerCount}` and a cap,
// so the official Space / Same as DWG / Description columns are omitted with a
// visible note; the host has no Rename/Import/Export/Help command, no Xref
// filter, no per-property restore selection and no "current layer state"
// concept. Those controls are disabled with explicit pending sentences (never a
// fake success), and the status line says the current state is not tracked.
//
// The dialog is portalled to `document.body`: `.palette-window` animates with a
// transform and clips children with `overflow: hidden`, so a fixed dialog inside
// the palette would be offset or cut off. Escape closes (or cancels a pending
// delete confirm first), the backdrop press closes, and initial focus lands on
// the new-state name field.
import React, { useCallback, useEffect, useRef, useState } from 'react';
import { createPortal } from 'react-dom';
import { Icon } from '../icons.tsx';
import { Button, IconButton } from './primitives.tsx';
import { useI18n, useShell } from '../context.ts';
import { invoke } from '../host/invoke.ts';
import {
  LAYER_STATE_MANAGER_ACTIONS,
  LAYER_STATE_PROPERTY_LABEL_KEYS,
  LAYER_STATE_RESTORE_OPTION_LABEL_KEYS,
  confirmLayerStateExportStatus,
  confirmLayerStateImport,
  confirmLayerStateImportStatus,
  confirmLayerStateUpdate,
  findLayerStateRow,
  isLayerStateError,
  layerStateExportCommand,
  layerStateCommand,
  layerStateImportCommand,
  readLayerStates,
  updateLayerStateCommand,
} from '../layers/layer-states.ts';
import type { LayerStateRow, LayerStatesAnswer, LayerStateUpdateVerdict } from '../layers/layer-states.ts';
import { refreshLayers } from '../layers/layers-commands.ts';
import './layer-states.css';

export interface LayerStatesDialogProps {
  readonly onClose: () => void;
  /** Called after a successful restore so the layer table is re-read. */
  readonly onChanged?: () => void;
}

function reasonText(error: unknown): string {
  const text = error instanceof Error ? error.message : String(error ?? '');
  return text || 'unknown';
}

function sleep(ms: number): Promise<void> {
  return new Promise(resolve => { setTimeout(resolve, ms); });
}

export function LayerStatesDialog({ onClose, onChanged }: LayerStatesDialogProps) {
  const { t } = useI18n();
  const shell = useShell();
  const nameRef = useRef<HTMLInputElement | null>(null);
  const statusErrorRef = useRef<string | null>(null);
  const [states, setStates] = useState<readonly LayerStateRow[]>([]);
  const [cap, setCap] = useState(0);
  const [loading, setLoading] = useState(true);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [notice, setNotice] = useState<string | null>(null);
  const [draft, setDraft] = useState('');
  const [selected, setSelected] = useState<string | null>(null);
  const [confirmDelete, setConfirmDelete] = useState<string | null>(null);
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

  // The name field is disabled while the first read is in flight, so the mount
  // effect cannot focus it. Focus it once loading settles (and only once, so a
  // later save/restore never steals focus from the list or footer buttons).
  useEffect(() => {
    if (loading || initialFocusDone.current) return;
    initialFocusDone.current = true;
    nameRef.current?.focus?.({ preventScroll: true });
  }, [loading]);

  // `New...` reuses the inline name form: it focuses (and selects) the field
  // instead of opening a second dialog. Saving stays a real `LAYERSTATE SAVE`.
  const focusNewState = useCallback(() => {
    nameRef.current?.focus?.({ preventScroll: true });
    nameRef.current?.select?.();
  }, []);

  // Escape closes (or backs out of a pending delete confirmation first); the
  // dialog owns this key while it is open so the shell does not also cancel a
  // tool behind it. When the Edit Layer State shell is open it owns Escape, so
  // the manager leaves the key alone instead of closing both dialogs.
  useEffect(() => {
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.key !== 'Escape' || event.isComposing) return;
      if (editName !== null) return;
      event.preventDefault();
      event.stopPropagation();
      if (confirmDelete !== null) {
        setConfirmDelete(null);
        return;
      }
      onClose();
    };
    window.addEventListener('keydown', onKeyDown, true);
    return () => window.removeEventListener('keydown', onKeyDown, true);
  }, [confirmDelete, editName, onClose]);

  /**
   * Poll the bounded `cad_layer_states` read until `settled` accepts an answer,
   * returning the last answer read (or `null` when every attempt failed). The
   * host appends queued commands on its owner tick, so a read in the same turn
   * would hand back the pre-write list; nothing is ever assumed from the ack.
   */
  async function pollStates(
    settled: (answer: LayerStatesAnswer) => boolean,
  ): Promise<LayerStatesAnswer | null> {
    let latest: LayerStatesAnswer | null = null;
    for (let attempt = 0; attempt < 5; attempt += 1) {
      await sleep(70);
      try {
        latest = await readLayerStates(invoke);
      } catch {
        latest = null;
      }
      if (latest && settled(latest)) break;
    }
    return latest;
  }

  /** The drawing's own layer-row count, or `null` when `cad_layers` refuses. */
  async function liveLayerCount(): Promise<number | null> {
    const answer = await refreshLayers(invoke);
    return answer.kind === 'ok' ? answer.layers.length : null;
  }

  async function runAction(action: 'save' | 'restore' | 'delete', rawName: string): Promise<void> {
    if (busy) return;
    const name = rawName.trim();
    const line = layerStateCommand(action, name);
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
      // The host applies queued commands on its owner tick; poll the bounded
      // read a few frames for the host's own settled answer. Never optimistic.
      const latest = await pollStates(next => {
        const has = next.states.some(row => row.name === name);
        if (action === 'save') return has;
        if (action === 'delete') return !has;
        return true;
      });
      const hostReason = statusErrorRef.current;
      const hostRefused = hostReason !== null && hostReason !== beforeStatus && isLayerStateError(hostReason);
      if (latest) applyAnswer(latest);
      if (hostRefused) {
        setError(hostReason);
        return;
      }
      if (action === 'save') {
        if (!latest || !latest.states.some(row => row.name === name)) {
          setError(t('layers.states.write_failed'));
          return;
        }
        setDraft('');
        setSelected(name);
        setNotice(t('layers.states.saved', { name }));
      } else if (action === 'restore') {
        setNotice(t('layers.states.restored', { name }));
        onChanged?.();
      } else {
        if (latest && latest.states.some(row => row.name === name)) {
          setError(t('layers.states.write_failed'));
          return;
        }
        setConfirmDelete(null);
        setNotice(t('layers.states.deleted', { name }));
      }
    } catch (writeError) {
      const reason = reasonText(writeError);
      setError(isLayerStateError(reason) ? reason : t('layers.states.write_failed'));
    } finally {
      setBusy(false);
    }
  }

  /**
   * `Update`: re-save the current layer table into the selected state.
   *
   * The write is the ordinary `LAYERSTATE SAVE <selected>` line (the host's store
   * replaces a same-name snapshot and re-appends it), and the result is only
   * reported after a **read-back**: the state must be listed, be the newest row
   * and record exactly as many layer attributes as the drawing has layer rows
   * (`cad_layers`). Anything weaker is reported as unconfirmed — never as an
   * update that did not happen.
   */
  async function runUpdate(rawName: string): Promise<void> {
    if (busy) return;
    const name = rawName.trim();
    const line = updateLayerStateCommand(name);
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
        verdict = confirmLayerStateUpdate(name, await liveLayerCount(), latest);
        if (verdict.kind === 'ok') break;
      }
      if (latest) applyAnswer(latest);
      const hostReason = statusErrorRef.current;
      if (hostReason !== null && hostReason !== beforeStatus && isLayerStateError(hostReason)) {
        setError(hostReason);
        return;
      }
      if (verdict && verdict.kind === 'ok') {
        setSelected(name);
        setNotice(t('layers.states.updated', { name, count: verdict.layerCount }));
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
      setError(t('layers.states.update_unconfirmed', { name }));
    } catch (writeError) {
      const reason = reasonText(writeError);
      setError(isLayerStateError(reason) ? reason : t('layers.states.write_failed'));
    } finally {
      setBusy(false);
    }
  }

  /**
   * `Export...`: `LAYERSTATE EXPORT "<name>" "<path.las>"`. Success is only
   * reported after the host's own `layerstate.exported` status (the actual
   * written byte count) and a `cad_layer_states` read-back still list the
   * state. Nothing is inferred from `submitCommand`'s queue acceptance.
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
   * `Import...`: `LAYERSTATE IMPORT "<path.las>" [REPLACE]`. The host's
   * `layerstate.imported` status names the state; the success is reported only
   * after a `cad_layer_states` read-back shows that state as the newest row
   * (and, without REPLACE, as a name that was absent before the command).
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
    void runAction('save', draft);
  }

  const editRow = editName !== null ? findLayerStateRow({ states, cap }, editName) : null;
  // If the selected state disappears while its Edit shell is open (a re-read
  // answered without it), close the shell instead of leaving a stale name that
  // would also swallow the manager's Escape key.
  useEffect(() => {
    if (editName !== null && !states.some(row => row.name === editName)) setEditName(null);
  }, [editName, states]);
  const canUpdate = selected !== null && !loading && !busy;
  const canEdit = selected !== null && !loading && !busy;
  const canDelete = selected !== null && !busy;
  const pendingRestoreScope = t('layers.states.pending_restore_scope');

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
          </form>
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
                              onClick={() => { setSelected(row.name); setConfirmDelete(null); setError(null); }}
                              onDoubleClick={() => { if (!busy) void runAction('restore', row.name); }}
                            >
                              <span className="layer-states__row-name">{row.name}</span>
                              <span className="layer-states__row-count">{row.layerCount}</span>
                            </button>
                          </li>
                        );
                      })}
                    </ul>
                  )}
                  {/* Honest gap: the host read has no Space / Same as DWG /
                      Description fields, so those official columns are omitted
                      rather than filled with invented cells. */}
                  <p className="layer-states__omitted">{t('layers.states.columns_omitted')}</p>
                </fieldset>

                {/* Official button order: New..., Update, Edit..., Rename,
                    Delete, Import..., Export... `New...` focuses the inline
                    form, `Update` re-saves under the selected name,
                    `Delete` is the two-step confirmation and `Edit...` opens
                    the Edit Layer State shell. Import.../Export... open the
                    path form for the real host file bridge; Rename stays
                    disabled with its pending sentence. */}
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

              {/* Official `Don't list layer states in Xrefs` checkbox: the host
                  read has no Xref provenance, so it stays disabled and says so. */}
              <label className="layer-states__check" title={t('layers.states.pending_xref')}>
                <input type="checkbox" disabled aria-describedby="layer-states-pending-note" />
                <span>{t('layers.states.xref_filter')}</span>
              </label>

              <fieldset className="layer-states__group">
                <legend>{t('layers.states.restore_options')}</legend>
                {LAYER_STATE_RESTORE_OPTION_LABEL_KEYS.map(key => (
                  <label key={key} className="layer-states__check" title={pendingRestoreScope}>
                    <input type="checkbox" disabled aria-describedby="layer-states-pending-note" />
                    <span>{t(key)}</span>
                  </label>
                ))}
              </fieldset>
            </div>

            {/* Official `Layer properties to restore` list (11 checkboxes, in
                order) with Select All / Clear All. LAYERSTATE restores the
                whole snapshot at once, so these are disabled placeholders. */}
            <fieldset
              id="layer-states-properties"
              className="layer-states__group layer-states__properties"
              hidden={!propertiesExpanded}
            >
              <legend>{t('layers.states.properties_group')}</legend>
              <ul className="layer-states__property-list">
                {LAYER_STATE_PROPERTY_LABEL_KEYS.map(key => (
                  <li key={key}>
                    <label className="layer-states__check" title={pendingRestoreScope}>
                      <input type="checkbox" disabled aria-describedby="layer-states-pending-note" />
                      <span>{t(key)}</span>
                    </label>
                  </li>
                ))}
              </ul>
              <div className="layer-states__property-actions">
                <Button
                  variant="ghost"
                  size="xs"
                  disabled
                  title={pendingRestoreScope}
                  aria-describedby="layer-states-pending-note"
                >
                  {t('layers.states.select_all')}
                </Button>
                <Button
                  variant="ghost"
                  size="xs"
                  disabled
                  title={pendingRestoreScope}
                  aria-describedby="layer-states-pending-note"
                >
                  {t('layers.states.clear_all')}
                </Button>
              </div>
            </fieldset>
          </div>

          {/* Visible pending statement covering every disabled control; the
              individual `title` tooltips repeat the specific missing capability. */}
          <p id="layer-states-pending-note" className="layer-states__pending">{t('layers.states.pending_note')}</p>

          {/* Honest status line: the host's `cad_layer_states` answer has no
              current-state field, so it never prints a quoted local guess. */}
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
                  onClick={() => { void runAction('delete', confirmDelete); }}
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
            onClick={() => { if (selected !== null) void runAction('restore', selected); }}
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
        <EditLayerStateDialog
          name={editRow.name}
          layerCount={editRow.layerCount}
          onClose={() => setEditName(null)}
        />
      ) : null}
    </div>,
    document.body,
  );
}

interface EditLayerStateDialogProps {
  /** The selected state's stored name (the host read is the only source). */
  readonly name: string;
  /** How many layer attributes that snapshot captured, as the host reports it. */
  readonly layerCount: number;
  readonly onClose: () => void;
}

/**
 * The `Edit...` shell: the Edit Layer State dialog as this build can honestly
 * fill it.
 *
 * `cad_layer_states` answers `{name, layerCount}` per state, so the only real row
 * is the selected state's own name plus how many layer attributes its snapshot
 * captured. The official per-layer `Restore` column (11 property checkboxes), the
 * two `Restore options` and Help are rendered **disabled** with visible pending
 * sentences: the host has no per-layer edit, partial-restore or per-property
 * restore command, and LAYERSTATE always restores the whole snapshot. The shell
 * therefore performs **no write** — OK and Cancel both just close it, and Escape
 * (owned by the shell) does the same.
 */
function EditLayerStateDialog({ name, layerCount, onClose }: EditLayerStateDialogProps) {
  const { t } = useI18n();

  // The shell owns Escape while it is open (the manager's handler stands down);
  // stopPropagation keeps the key from cancelling a tool behind both dialogs.
  useEffect(() => {
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.key !== 'Escape' || event.isComposing) return;
      event.preventDefault();
      event.stopPropagation();
      onClose();
    };
    window.addEventListener('keydown', onKeyDown, true);
    return () => window.removeEventListener('keydown', onKeyDown, true);
  }, [onClose]);

  const scope = t('layers.states.pending_restore_scope');

  return createPortal(
    <div
      className="layer-states__backdrop"
      onPointerDown={event => { if (event.target === event.currentTarget) onClose(); }}
    >
      <section
        className="layer-states"
        role="dialog"
        aria-modal="true"
        aria-labelledby="layer-state-edit-title"
        aria-describedby="layer-state-edit-hint"
      >
        <header className="layer-states__head">
          <h2 id="layer-state-edit-title"><Icon name="layers" size={15} />{t('layers.states.edit_title')}</h2>
          <IconButton
            icon="close"
            size="xs"
            label={t('layers.states.close')}
            onClick={onClose}
          />
        </header>
        <div className="layer-states__body">
          <p id="layer-state-edit-hint" className="layer-states__hint">
            {t('layers.states.edit_intro')}
          </p>
          {/* The one real row the host read supports: the state's own name and
              the number of layer attributes its snapshot captured. */}
          <fieldset className="layer-states__group">
            <legend>{t('layers.states.list_group')}</legend>
            <div className="layer-states__columns" aria-hidden="true">
              <span>{t('layers.column.name')}</span>
              <span>{t('layers.states.col_layers')}</span>
            </div>
            <ul className="layer-states__list" aria-label={t('layers.states.edit_title')}>
              <li>
                <div className="layer-states__row is-selected">
                  <span className="layer-states__row-name">{name}</span>
                  <span className="layer-states__row-count">{layerCount}</span>
                </div>
              </li>
            </ul>
            <p className="layer-states__omitted">{t('layers.states.edit_no_properties')}</p>
          </fieldset>
          {/* Official `Restore` column: 11 property checkboxes, disabled pending
              because the host restores the whole snapshot and exposes no
              per-property selection. */}
          <fieldset className="layer-states__group">
            <legend>{t('layers.states.edit_restore_group')}</legend>
            <ul className="layer-states__property-list">
              {LAYER_STATE_PROPERTY_LABEL_KEYS.map(key => (
                <li key={key}>
                  <label className="layer-states__check" title={scope}>
                    <input type="checkbox" disabled aria-describedby="layer-state-edit-pending" />
                    <span>{t(key)}</span>
                  </label>
                </li>
              ))}
            </ul>
          </fieldset>
          <fieldset className="layer-states__group">
            <legend>{t('layers.states.restore_options')}</legend>
            {LAYER_STATE_RESTORE_OPTION_LABEL_KEYS.map(key => (
              <label key={key} className="layer-states__check" title={scope}>
                <input type="checkbox" disabled aria-describedby="layer-state-edit-pending" />
                <span>{t(key)}</span>
              </label>
            ))}
          </fieldset>
          <p id="layer-state-edit-pending" className="layer-states__pending">
            {t('layers.states.edit_pending_note')}
          </p>
        </div>
        <footer className="layer-states__footer">
          <span className="layer-states__spacer" />
          <Button variant="ghost" size="xs" autoFocus onClick={onClose}>
            {t('layers.states.ok')}
          </Button>
          <Button variant="ghost" size="xs" onClick={onClose}>
            {t('tool.cancel')}
          </Button>
          <Button
            variant="ghost"
            size="xs"
            disabled
            title={t('layers.states.pending_help')}
            aria-describedby="layer-state-edit-pending"
          >
            {t('layers.states.help')}
          </Button>
        </footer>
      </section>
    </div>,
    document.body,
  );
}
