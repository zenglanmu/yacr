// AutoCAD-style Point Style dialog (bare PTYPE).
//
// Reads the drawing's live $PDMODE/$PDSIZE from the modelled system-variable
// rows and writes through the real typed `PTYPE <code> [<size>]` command. The
// renderer's supported domain is base bits 0..4 plus surround bits 32/64; other
// modes/bits are shown as unsupported and never silently rewritten. Header
// writes are not undoable; PDMODE 0 dot is drawn by the line-only overlay as a
// small plus approximation.
//
// Official 2024 layout: a 4-row x 5-column icon grid of the 20 point displays
// (rows: no surround, circle, square, circle+square; columns: dot, none, plus,
// cross, vertical tick), Point Size with its `%` suffix in relative mode, the
// Set Size Relative to Screen / Set Size in Absolute Units radios, and
// OK / Cancel / Help. The grid maps one-to-one onto the existing PDMODE bits.
// The Default (PDSIZE 0) radio, the PDMODE/PDSIZE readout and the boundary note
// are host extensions and say so; Help is disabled with a pending reason.
import React, { useEffect, useMemo, useState } from 'react';
import { createPortal } from 'react-dom';
import { Icon } from '../icons.tsx';
import { Button, IconButton } from './primitives.tsx';
import { useI18n, useShell } from '../context.ts';
import {
  decodePointMode,
  draftPointMode,
  draftPointSize,
  formatPointSize,
  pointStyleCommand,
  pointStyleDraft,
  pointStyleDraftChanged,
  pointStyleDraftErrorKey,
  pointStyleState,
} from '../cad/point-style.ts';
import type { PointBaseKey, PointSizeMode, PointStyleDraft, PointSurroundKey } from '../cad/point-style.ts';
import { POINT_STYLE_GRID, pointGridCellFor } from '../cad/point-style-grid.ts';
import './point-style.css';

export interface PointStyleDialogProps {
  readonly onClose: () => void;
}

function reasonText(error: unknown): string {
  return error instanceof Error ? error.message : String(error ?? '');
}

function Glyph({ base, surround }: { readonly base: PointBaseKey | null; readonly surround: PointSurroundKey }) {
  const showCircle = surround === 'circle' || surround === 'both';
  const showSquare = surround === 'square' || surround === 'both';
  return (
    <svg viewBox="0 0 64 64" className="point-style__svg" aria-hidden="true">
      {showSquare ? (
        <rect x="8" y="8" width="48" height="48" fill="none" stroke="currentColor" strokeWidth="1.6" />
      ) : null}
      {showCircle ? (
        <circle cx="32" cy="32" r="24" fill="none" stroke="currentColor" strokeWidth="1.6" />
      ) : null}
      {base === 'dot' ? (
        <circle cx="32" cy="32" r="3.2" fill="currentColor" />
      ) : null}
      {base === 'plus' ? (
        <>
          <line x1="20" y1="32" x2="44" y2="32" stroke="currentColor" strokeWidth="1.8" />
          <line x1="32" y1="20" x2="32" y2="44" stroke="currentColor" strokeWidth="1.8" />
        </>
      ) : null}
      {base === 'cross' ? (
        <>
          <line x1="21" y1="21" x2="43" y2="43" stroke="currentColor" strokeWidth="1.8" />
          <line x1="43" y1="21" x2="21" y2="43" stroke="currentColor" strokeWidth="1.8" />
        </>
      ) : null}
      {base === 'tick' ? (
        <line x1="32" y1="18" x2="32" y2="46" stroke="currentColor" strokeWidth="1.8" />
      ) : null}
    </svg>
  );
}

export function PointStyleDialog({ onClose }: PointStyleDialogProps) {
  const { t } = useI18n();
  const shell = useShell();
  const state = useMemo(() => pointStyleState(shell.status), [shell.status?.systemVariables]);
  const [draft, setDraft] = useState<PointStyleDraft | null>(null);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const hasDocument = Boolean(shell.status?.documentLabel) && !shell.status?.loading;

  const activeDraft = draft ?? (state ? pointStyleDraft(state) : null);
  const errorKey = activeDraft ? pointStyleDraftErrorKey(activeDraft) : null;
  const changed = state !== null && activeDraft !== null
    && pointStyleDraftChanged(state, activeDraft);
  const command = activeDraft ? pointStyleCommand(activeDraft) : null;
  const selectedCell = activeDraft
    ? pointGridCellFor(activeDraft.base, activeDraft.surround)
    : null;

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

  function patch(next: Partial<PointStyleDraft>) {
    if (!state) return;
    setDraft(previous => ({ ...(previous ?? pointStyleDraft(state)), ...next }));
    setError(null);
  }

  function setSizeMode(sizeMode: PointSizeMode) {
    patch({ sizeMode });
  }

  async function apply(event: React.FormEvent<HTMLFormElement>) {
    event.preventDefault();
    if (!changed || errorKey !== null || command === null || busy) return;
    setBusy(true);
    setError(null);
    try {
      await shell.submitCommand(command);
      setDraft(null);
    } catch (reason) {
      setError(t('point_style.error.failed', { reason: reasonText(reason) }));
    } finally {
      setBusy(false);
    }
  }

  const disabled = busy || !hasDocument || state === null || activeDraft === null;
  const decoded = state ? decodePointMode(state.mode) : null;

  return createPortal(
    <div
      className="point-style__backdrop"
      onPointerDown={event => { if (event.target === event.currentTarget) onClose(); }}
    >
      <section
        className="point-style"
        role="dialog"
        aria-modal="true"
        aria-labelledby="point-style-heading"
        data-testid="point-style"
      >
        <header className="point-style__head">
          <h2 id="point-style-heading"><Icon name="point" size={15} />{t('point_style.title')}</h2>
          <IconButton icon="close" size="xs" label={t('dialog.options.close')} onClick={onClose} />
        </header>
        <div className="point-style__body">
          <p className="point-style__hint">{t('point_style.hint')}</p>
          {!hasDocument ? (
            <p className="point-style__notice" role="status">{t('point_style.no_document')}</p>
          ) : state === null || activeDraft === null || decoded === null ? (
            <p className="point-style__notice" role="status">{t('point_style.no_style')}</p>
          ) : (
            <form id="point-style-form" className="point-style__form" onSubmit={event => { void apply(event); }}>
              <div className="point-style__layout">
                <div className="point-style__left">
                  <div className="point-style__grid" role="group" aria-label={t('point_style.grid_section')}>
                    {POINT_STYLE_GRID.map(cell => {
                      const selected = selectedCell?.key === cell.key;
                      return (
                        <button
                          key={cell.key}
                          type="button"
                          className={['point-style__cell', selected ? 'is-selected' : ''].filter(Boolean).join(' ')}
                          data-point-mode={cell.mode}
                          data-point-base={cell.base}
                          data-point-surround={cell.surround}
                          aria-pressed={selected}
                          aria-label={t('point_style.grid_label', {
                            base: t(`point_style.base.${cell.base}`),
                            surround: t(`point_style.surround.${cell.surround}`),
                          })}
                          disabled={disabled}
                          onClick={() => patch({ base: cell.base, surround: cell.surround })}
                        >
                          <Glyph base={cell.base} surround={cell.surround} />
                        </button>
                      );
                    })}
                  </div>
                  <section className="point-style__card">
                    <h3 className="point-style__section">{t('point_style.size_section')}</h3>
                    <div className="point-style__size-row">
                      <label className="point-style__size-label" htmlFor="point-size-value">
                        {t('point_style.point_size')}
                      </label>
                      <span className="point-style__size-field">
                        <input
                          id="point-size-value"
                          type="text"
                          inputMode="decimal"
                          value={activeDraft.sizeInput}
                          autoComplete="off"
                          spellCheck={false}
                          disabled={disabled || activeDraft.sizeMode === 'default'}
                          aria-describedby="point-style-size-default-note"
                          onChange={event => patch({ sizeInput: event.target.value })}
                        />
                        {activeDraft.sizeMode === 'relative' ? (
                          <span className="point-style__unit">%</span>
                        ) : null}
                      </span>
                    </div>
                    <fieldset className="point-style__modes">
                      <legend>{t('point_style.size_mode')}</legend>
                      <label className="point-style__radio">
                        <input
                          type="radio"
                          name="point-size-mode"
                          value="relative"
                          checked={activeDraft.sizeMode === 'relative'}
                          disabled={disabled}
                          onChange={() => setSizeMode('relative')}
                        />
                        <span>{t('point_style.size_relative_radio')}</span>
                      </label>
                      <label className="point-style__radio">
                        <input
                          type="radio"
                          name="point-size-mode"
                          value="absolute"
                          checked={activeDraft.sizeMode === 'absolute'}
                          disabled={disabled}
                          onChange={() => setSizeMode('absolute')}
                        />
                        <span>{t('point_style.size_absolute_radio')}</span>
                      </label>
                      <label className="point-style__radio">
                        <input
                          type="radio"
                          name="point-size-mode"
                          value="default"
                          checked={activeDraft.sizeMode === 'default'}
                          disabled={disabled}
                          onChange={() => setSizeMode('default')}
                        />
                        <span>{t('point_style.size_default_radio')}</span>
                      </label>
                    </fieldset>
                    <p id="point-style-size-default-note" className="point-style__note">
                      {t('point_style.size_default_note')}
                    </p>
                  </section>
                </div>
                <div className="point-style__right">
                  <section className="point-style__card">
                    <h3 className="point-style__section">
                      {t('point_style.preview_section')}
                      <span className="point-style__badge">{t('point_style.extension_badge')}</span>
                    </h3>
                    <div className="point-style__preview">
                      <Glyph base={activeDraft.base} surround={activeDraft.surround} />
                    </div>
                    <dl className="point-style__details">
                      <dt>{t('point_style.pdmode')}</dt>
                      <dd>{draftPointMode(activeDraft) ?? '—'}</dd>
                      <dt>{t('point_style.pdsize')}</dt>
                      <dd>{draftPointSize(activeDraft) === null ? '—' : formatPointSize(draftPointSize(activeDraft) as number)}</dd>
                      <dt>{t('point_style.current')}</dt>
                      <dd>{state.mode} / {formatPointSize(state.size)}</dd>
                    </dl>
                    {!decoded.supported ? (
                      <p className="point-style__warning">
                        {t('point_style.unsupported_mode', { mode: String(state.mode) })}
                      </p>
                    ) : null}
                  </section>
                  <section className="point-style__card">
                    <h3 className="point-style__section">
                      {t('point_style.boundary_section')}
                      <span className="point-style__badge">{t('point_style.extension_badge')}</span>
                    </h3>
                    <p className="point-style__note">{t('point_style.boundary_note')}</p>
                  </section>
                </div>
              </div>
              {errorKey !== null ? (
                <p className="point-style__error" role="alert">{t(errorKey)}</p>
              ) : null}
              {error !== null ? <p className="point-style__error" role="alert">{error}</p> : null}
            </form>
          )}
        </div>
        <footer className="point-style__footer">
          <Button
            type="button"
            size="xs"
            disabled={disabled || draft === null}
            onClick={() => { setDraft(null); setError(null); }}
          >
            {t('point_style.reset')}
          </Button>
          <span className="point-style__spacer" />
          <Button
            type="submit"
            form="point-style-form"
            variant="solid"
            size="xs"
            icon="check"
            iconSize={13}
            disabled={disabled || !changed || errorKey !== null}
            aria-busy={busy || undefined}
          >
            {t('dialog.options.ok')}
          </Button>
          <Button type="button" onClick={onClose}>{t('dialog.options.cancel')}</Button>
          <Button
            type="button"
            disabled
            data-pending="true"
            title={t('dialog.options.help_pending')}
          >
            {t('dialog.options.help')}
          </Button>
        </footer>
      </section>
    </div>,
    document.body,
  );
}
