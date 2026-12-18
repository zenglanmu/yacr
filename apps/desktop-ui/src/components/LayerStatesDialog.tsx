// Layer States Manager: AutoCAD 2024's Layer Properties Manager companion
// dialog.
//
// Reads the structured `cad_layer_states` host read and writes through the
// existing typed `LAYERSTATE SAVE|RESTORE|DELETE <name>` command path via the
// shared command funnel. The store is session-only and bounded by the host's
// cap; the dialog says so plainly and never invents a state or hides a failure.
//
// Layout follows the AutoCAD 2024 reference screenshot:
//   - `Layer states` list (Name + the host's real layer count) with the
//     official right-hand button column: New..., Update, Edit..., Rename,
//     Delete, Import..., Export...
//   - `Don't list layer states in Xrefs` and `Restore options` on the left
//   - `Layer properties to restore` (11 items) + Select All / Clear All on the
//     right, collapsible from the footer's circular arrow button
//   - `Current layer state:` status line and the Restore / Close / Help footer.
//
// Honest gaps: `cad_layer_states` carries only `{name, layerCount}` and a cap,
// so the official Space / Same as DWG / Description columns are omitted with a
// visible note; the host has no Update/Edit/Rename/Import/Export/Help command,
// no Xref filter, no per-property restore selection and no "current layer
// state" concept. Those controls are disabled with explicit pending sentences
// (never a fake success), and the status line says the current state is not
// tracked in this build.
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
  isLayerStateError,
  layerStateCommand,
  readLayerStates,
} from '../layers/layer-states.ts';
import type { LayerStateRow } from '../layers/layer-states.ts';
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
  // tool behind it.
  useEffect(() => {
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.key !== 'Escape' || event.isComposing) return;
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
  }, [confirmDelete, onClose]);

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
    try {
      await shell.submitCommand(line);
      // The host applies queued commands on its owner tick; poll the bounded
      // read a few frames for the host's own settled answer. Never optimistic.
      let latest: { states: readonly LayerStateRow[]; cap: number } | null = null;
      for (let attempt = 0; attempt < 5; attempt += 1) {
        await sleep(70);
        try {
          latest = await readLayerStates(invoke);
        } catch {
          latest = null;
        }
        if (latest) {
          const has = latest.states.some(row => row.name === name);
          if (action === 'save' && has) break;
          if (action === 'delete' && !has) break;
          if (action === 'restore') break;
        }
      }
      const hostReason = statusErrorRef.current;
      const hostRefused = hostReason !== null && isLayerStateError(hostReason);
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

  function submitSave(event: React.FormEvent<HTMLFormElement>) {
    event.preventDefault();
    void runAction('save', draft);
  }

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
                    Delete, Import..., Export... Only New... and Delete are
                    real in this build; the rest are disabled with a pending
                    sentence and never dispatch a command. */}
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
    </div>,
    document.body,
  );
}
