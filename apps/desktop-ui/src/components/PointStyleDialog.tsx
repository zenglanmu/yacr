// AutoCAD-style Point Style dialog (bare PTYPE).
//
// Reads the drawing's live $PDMODE/$PDSIZE from the modelled system-variable
// rows and writes through the real typed `PTYPE <code> [<size>]` command. The
// renderer's supported domain is base bits 0..4 plus surround bits 32/64; other
// modes/bits are shown as unsupported and never silently rewritten. Header
// writes are not undoable; PDMODE 0 dot is drawn by the line-only overlay as a
// small plus approximation.
import React, { useEffect, useMemo, useState } from 'react';
import { createPortal } from 'react-dom';
import { Icon } from '../icons.tsx';
import { Button, IconButton } from './primitives.tsx';
import { useI18n, useShell } from '../context.ts';
import {
  POINT_BASE_STYLES,
  POINT_SURROUNDS,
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
import type { PointBaseKey, PointStyleDraft, PointSurroundKey } from '../cad/point-style.ts';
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
  const baseKey = base ?? 'none';
  return (
    <svg viewBox="0 0 64 64" className="point-style__svg" aria-hidden="true">
      {showSquare ? (
        <rect x="8" y="8" width="48" height="48" fill="none" stroke="currentColor" strokeWidth="1.6" />
      ) : null}
      {showCircle ? (
        <circle cx="32" cy="32" r="24" fill="none" stroke="currentColor" strokeWidth="1.6" />
      ) : null}
      {baseKey === 'dot' || baseKey === 'plus' ? (
        <>
          <line x1="20" y1="32" x2="44" y2="32" stroke="currentColor" strokeWidth="1.8" />
          <line x1="32" y1="20" x2="32" y2="44" stroke="currentColor" strokeWidth="1.8" />
        </>
      ) : null}
      {baseKey === 'cross' ? (
        <>
          <line x1="21" y1="21" x2="43" y2="43" stroke="currentColor" strokeWidth="1.8" />
          <line x1="43" y1="21" x2="21" y2="43" stroke="currentColor" strokeWidth="1.8" />
        </>
      ) : null}
      {baseKey === 'tick' ? (
        <line x1="32" y1="20" x2="32" y2="44" stroke="currentColor" strokeWidth="1.8" />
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
            <form className="point-style__form" onSubmit={event => { void apply(event); }}>
              <div className="point-style__layout">
                <div className="point-style__left">
                  <section className="point-style__card">
                    <h3 className="point-style__section">{t('point_style.base_section')}</h3>
                    <div className="point-style__tiles" role="group" aria-label={t('point_style.base_section')}>
                      {POINT_BASE_STYLES.map(style => (
                        <button
                          key={style.key}
                          type="button"
                          className={['point-style__tile', activeDraft.base === style.key ? 'is-selected' : ''].filter(Boolean).join(' ')}
                          data-point-base={style.key}
                          aria-pressed={activeDraft.base === style.key}
                          disabled={disabled}
                          onClick={() => patch({ base: style.key })}
                        >
                          <Glyph base={style.key} surround="none" />
                          <span>{t(`point_style.base.${style.key}`)}</span>
                        </button>
                      ))}
                    </div>
                  </section>
                  <section className="point-style__card">
                    <h3 className="point-style__section">{t('point_style.surround_section')}</h3>
                    <div className="point-style__tiles" role="group" aria-label={t('point_style.surround_section')}>
                      {POINT_SURROUNDS.map(style => (
                        <button
                          key={style.key}
                          type="button"
                          className={['point-style__tile', activeDraft.surround === style.key ? 'is-selected' : ''].filter(Boolean).join(' ')}
                          data-point-surround={style.key}
                          aria-pressed={activeDraft.surround === style.key}
                          disabled={disabled}
                          onClick={() => patch({ surround: style.key })}
                        >
                          <Glyph base="plus" surround={style.key} />
                          <span>{t(`point_style.surround.${style.key}`)}</span>
                        </button>
                      ))}
                    </div>
                  </section>
                  <section className="point-style__card">
                    <h3 className="point-style__section">{t('point_style.size_section')}</h3>
                    <label className="point-style__field">
                      <span>{t('point_style.size_mode')}</span>
                      <select
                        id="point-size-mode"
                        value={activeDraft.sizeMode}
                        disabled={disabled}
                        onChange={event => patch({ sizeMode: event.target.value as PointStyleDraft['sizeMode'] })}
                      >
                        <option value="default">{t('point_style.size_mode.default')}</option>
                        <option value="relative">{t('point_style.size_mode.relative')}</option>
                        <option value="absolute">{t('point_style.size_mode.absolute')}</option>
                      </select>
                    </label>
                    {activeDraft.sizeMode !== 'default' ? (
                      <label className="point-style__field">
                        <span>{t(activeDraft.sizeMode === 'relative'
                          ? 'point_style.size_relative'
                          : 'point_style.size_absolute')}</span>
                        <input
                          id="point-size-value"
                          type="text"
                          inputMode="decimal"
                          value={activeDraft.sizeInput}
                          autoComplete="off"
                          spellCheck={false}
                          disabled={disabled}
                          onChange={event => patch({ sizeInput: event.target.value })}
                        />
                      </label>
                    ) : null}
                  </section>
                </div>
                <div className="point-style__right">
                  <section className="point-style__card">
                    <h3 className="point-style__section">{t('point_style.preview_section')}</h3>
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
                    <h3 className="point-style__section">{t('point_style.boundary_section')}</h3>
                    <p className="point-style__note">{t('point_style.boundary_note')}</p>
                  </section>
                </div>
              </div>
              {errorKey !== null ? (
                <p className="point-style__error" role="alert">{t(errorKey)}</p>
              ) : null}
              {error !== null ? <p className="point-style__error" role="alert">{error}</p> : null}
              <div className="point-style__actions">
                <Button
                  size="xs"
                  disabled={disabled || draft === null}
                  onClick={() => { setDraft(null); setError(null); }}
                >
                  {t('point_style.reset')}
                </Button>
                <Button
                  type="submit"
                  variant="solid"
                  size="xs"
                  icon="check"
                  iconSize={13}
                  disabled={disabled || !changed || errorKey !== null}
                  aria-busy={busy || undefined}
                >
                  {t('point_style.apply')}
                </Button>
              </div>
            </form>
          )}
        </div>
        <footer className="point-style__footer">
          <Button onClick={onClose}>{t('dialog.options.close')}</Button>
        </footer>
      </section>
    </div>,
    document.body,
  );
}
