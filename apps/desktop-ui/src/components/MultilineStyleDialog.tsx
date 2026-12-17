// AutoCAD-style Multiline Style dialog (bare MLSTYLE).
//
// Reads the session-only MLSTYLE store from `cad_status.multilineStyles[]` and
// dispatches the real `MLSTYLE SET <name> <spacing>` command, which creates or
// updates one style and makes it current. The host store is bounded at 16
// styles, feeds MLINE's default spacing, and is never persisted to the drawing;
// element tables, caps/joins and linetypes are not modelled and not invented.
import React, { useEffect, useMemo, useRef, useState } from 'react';
import { createPortal } from 'react-dom';
import { Icon } from '../icons.tsx';
import { Button, IconButton } from './primitives.tsx';
import { useI18n, useShell } from '../context.ts';
import {
  MULTILINE_STYLE_CAP,
  currentMultilineStyle,
  formatMultilineSpacing,
  multilineStyleNameErrorKey,
  multilineStyleRows,
  multilineStyleSetCommand,
  multilineStyleSpacingErrorKey,
} from '../cad/multiline-style.ts';
import './ml-style.css';

export interface MultilineStyleDialogProps {
  readonly onClose: () => void;
}

function reasonText(error: unknown): string {
  return error instanceof Error ? error.message : String(error ?? '');
}

export function MultilineStyleDialog({ onClose }: MultilineStyleDialogProps) {
  const { t } = useI18n();
  const shell = useShell();
  const rows = useMemo(() => multilineStyleRows(shell.status), [shell.status?.multilineStyles]);
  const current = useMemo(() => currentMultilineStyle(rows), [rows]);
  const initial = current ?? rows[0] ?? null;
  const [selected, setSelected] = useState<string | null>(initial?.name ?? null);
  const [draftingNew, setDraftingNew] = useState(false);
  const [name, setName] = useState(initial?.name ?? '');
  const [spacing, setSpacing] = useState(initial ? formatMultilineSpacing(initial.spacing) : '1');
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const pendingRef = useRef<string | null>(null);
  const nameRef = useRef<HTMLInputElement | null>(null);
  const hasDocument = Boolean(shell.status?.documentLabel) && !shell.status?.loading;

  const selectedRow = rows.find(row => row.name === selected) ?? null;

  useEffect(() => {
    const pending = pendingRef.current;
    const pendingRow = pending === null
      ? undefined
      : rows.find(row => row.name.toLowerCase() === pending.toLowerCase());
    if (pendingRow) {
      pendingRef.current = null;
      setDraftingNew(false);
      setSelected(pendingRow.name);
      setName(pendingRow.name);
      setSpacing(formatMultilineSpacing(pendingRow.spacing));
      return;
    }
    if (draftingNew) return;
    if (selected !== null && rows.some(row => row.name === selected)) return;
    const fallback = current?.name ?? rows[0]?.name ?? null;
    if (selected !== fallback) {
      setSelected(fallback);
      const row = fallback === null ? undefined : rows.find(entry => entry.name === fallback);
      if (row) {
        setName(row.name);
        setSpacing(formatMultilineSpacing(row.spacing));
      } else {
        setName('');
        setSpacing('1');
      }
    }
  }, [rows, selected, current?.name, draftingNew]);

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

  function choose(row: { readonly name: string; readonly spacing: number }) {
    setDraftingNew(false);
    setSelected(row.name);
    setName(row.name);
    setSpacing(formatMultilineSpacing(row.spacing));
    setError(null);
  }

  function startNew() {
    setDraftingNew(true);
    setSelected(null);
    setName('');
    setSpacing('1');
    setError(null);
    nameRef.current?.focus?.({ preventScroll: true });
  }

  async function submit(event: React.FormEvent<HTMLFormElement>) {
    event.preventDefault();
    const errorKey = multilineStyleNameErrorKey(name, rows.map(row => row.name))
      ?? multilineStyleSpacingErrorKey(spacing);
    if (errorKey !== null) {
      setError(t(errorKey));
      return;
    }
    const line = multilineStyleSetCommand(name, spacing);
    if (line === null || busy) return;
    setBusy(true);
    setError(null);
    try {
      await shell.submitCommand(line);
      pendingRef.current = name.trim();
      setDraftingNew(false);
    } catch (reason) {
      setError(t('ml_style.error.failed', { reason: reasonText(reason) }));
    } finally {
      setBusy(false);
    }
  }

  const disabled = busy || !hasDocument;

  return createPortal(
    <div
      className="ml-style__backdrop"
      onPointerDown={event => { if (event.target === event.currentTarget) onClose(); }}
    >
      <section
        className="ml-style"
        role="dialog"
        aria-modal="true"
        aria-labelledby="ml-style-heading"
        data-testid="multiline-style"
      >
        <header className="ml-style__head">
          <h2 id="ml-style-heading"><Icon name="properties" size={15} />{t('ml_style.title')}</h2>
          <IconButton icon="close" size="xs" label={t('dialog.options.close')} onClick={onClose} />
        </header>
        <div className="ml-style__body">
          <p className="ml-style__hint">{t('ml_style.hint')}</p>
          {!hasDocument ? (
            <p className="ml-style__notice" role="status">{t('ml_style.no_document')}</p>
          ) : (
            <div className="ml-style__layout">
              <div className="ml-style__left">
                <h3 className="ml-style__section">
                  {t('ml_style.styles')}
                  <span className="ml-style__count">{rows.length}/{MULTILINE_STYLE_CAP}</span>
                </h3>
                {rows.length === 0 ? (
                  <p className="ml-style__notice">{t('ml_style.empty')}</p>
                ) : (
                  <ul className="ml-style__list" role="list">
                    {rows.map(row => (
                      <li key={row.name}>
                        <button
                          type="button"
                          className={['ml-style__row', row.name === selected ? 'is-selected' : ''].filter(Boolean).join(' ')}
                          aria-pressed={row.name === selected}
                          aria-current={row.current ? 'true' : undefined}
                          data-ml-style-name={row.name}
                          disabled={disabled}
                          onClick={() => choose(row)}
                        >
                          <span className="ml-style__row-name" title={row.name}>{row.name}</span>
                          <span className="ml-style__row-spacing">{formatMultilineSpacing(row.spacing)}</span>
                          {row.current ? <span className="ml-style__badge">{t('ml_style.current')}</span> : null}
                        </button>
                      </li>
                    ))}
                  </ul>
                )}
                <div className="ml-style__actions">
                  <Button
                    size="xs"
                    icon="plus"
                    iconSize={13}
                    disabled={disabled}
                    onClick={startNew}
                  >
                    {t('ml_style.new')}
                  </Button>
                </div>
                <form className="ml-style__inline" onSubmit={event => { void submit(event); }}>
                  <h4 className="ml-style__inline-title">{t('ml_style.form_title')}</h4>
                  <label className="ml-style__field">
                    <span>{t('ml_style.name')}</span>
                    <input
                      id="ml-style-name"
                      ref={nameRef}
                      type="text"
                      value={name}
                      autoComplete="off"
                      spellCheck={false}
                      disabled={disabled}
                      onChange={event => { setName(event.target.value); setError(null); }}
                    />
                  </label>
                  <label className="ml-style__field">
                    <span>{t('ml_style.spacing')}</span>
                    <input
                      id="ml-style-spacing"
                      type="text"
                      inputMode="decimal"
                      value={spacing}
                      autoComplete="off"
                      spellCheck={false}
                      disabled={disabled}
                      onChange={event => { setSpacing(event.target.value); setError(null); }}
                    />
                  </label>
                  <div className="ml-style__inline-actions">
                    <Button type="submit" variant="solid" size="xs" disabled={disabled}>
                      {t('ml_style.apply')}
                    </Button>
                  </div>
                </form>
              </div>
              <div className="ml-style__right">
                <div className="ml-style__card">
                  <h3 className="ml-style__card-title">{t('ml_style.selected_section')}</h3>
                  {selectedRow ? (
                    <>
                      <p className="ml-style__style-name" title={selectedRow.name}>{selectedRow.name}</p>
                      <dl className="ml-style__details">
                        <dt>{t('ml_style.spacing')}</dt>
                        <dd>{formatMultilineSpacing(selectedRow.spacing)}</dd>
                      </dl>
                    </>
                  ) : (
                    <p className="ml-style__notice">{t('ml_style.empty')}</p>
                  )}
                </div>
                <div className="ml-style__card">
                  <h3 className="ml-style__card-title">{t('ml_style.current_section')}</h3>
                  {current ? (
                    <>
                      <p className="ml-style__style-name" title={current.name}>{current.name}</p>
                      <dl className="ml-style__details">
                        <dt>{t('ml_style.spacing')}</dt>
                        <dd>{formatMultilineSpacing(current.spacing)}</dd>
                      </dl>
                      <p className="ml-style__note">{t('ml_style.current_note')}</p>
                    </>
                  ) : (
                    <p className="ml-style__notice">{t('ml_style.current_none')}</p>
                  )}
                </div>
              </div>
            </div>
          )}
          {error !== null ? <p className="ml-style__error" role="alert">{error}</p> : null}
        </div>
        <footer className="ml-style__footer">
          <Button onClick={onClose}>{t('dialog.options.close')}</Button>
        </footer>
      </section>
    </div>,
    document.body,
  );
}
