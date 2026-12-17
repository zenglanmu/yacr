// Layer States Manager: AutoCAD's Layer Properties Manager companion dialog.
//
// Reads the structured `cad_layer_states` host read and writes through the
// existing typed `LAYERSTATE SAVE|RESTORE|DELETE <name>` command path via the
// shared command funnel. The store is session-only and bounded by the host's
// cap; the dialog says so plainly and never invents a state or hides a failure.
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
          <p className="layer-states__hint">{t('layers.states.hint')}</p>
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
          <Button
            variant="ghost"
            size="xs"
            icon="undo"
            iconSize={13}
            disabled={!selected || busy}
            onClick={() => { if (selected !== null) void runAction('restore', selected); }}
          >
            {t('layers.states.restore')}
          </Button>
          <Button
            variant="ghost"
            size="xs"
            icon="trash"
            iconSize={13}
            className="layer-states__danger"
            disabled={!canDelete || confirmDelete !== null}
            onClick={() => { if (selected !== null) setConfirmDelete(selected); }}
          >
            {t('layers.states.delete')}
          </Button>
          <span className="layer-states__spacer" />
          <Button variant="ghost" size="xs" onClick={onClose}>
            {t('layers.states.close')}
          </Button>
        </footer>
      </section>
    </div>,
    document.body,
  );
}
