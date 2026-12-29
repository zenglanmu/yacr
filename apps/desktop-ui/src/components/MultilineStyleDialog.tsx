// file-size-exempt: single React component/function exceeds the limit; splitting requires component decomposition
// Multiline Style manager, Create New form and New/Modify dialog (bare MLSTYLE).
//
// Reads the session-only store from `cad_status.multilineStyles[]` and
// dispatches the real `MLSTYLE SET <name> <spacing>` command, which creates or
// updates one style and makes it current. Set Current, New and Modify are real;
// Rename, Delete, Load..., Save... and the Description/Caps/Fill/Display
// joints/Elements-table controls are disabled `pending` placeholders because the
// host store models only `name` + `spacing` (at most 16, never persisted). The
// layout model lives in `cad/multiline-style-layout.ts`.
import React, { useEffect, useMemo, useRef, useState } from 'react';
import { createPortal } from 'react-dom';
import { Icon } from '../icons.tsx';
import { Button, IconButton } from './primitives.tsx';
import { useI18n, useShell } from '../context.ts';
import {
  MULTILINE_STYLE_CAP,
  currentMultilineStyle,
  formatMultilineSpacing,
  multilineStyleNewNameErrorKey,
  multilineStyleRows,
  multilineStyleSetCommand,
  multilineStyleSpacingErrorKey,
} from '../cad/multiline-style.ts';
import {
  MULTILINE_STYLE_MANAGER_ACTIONS,
  multilineStyleBySelected,
} from '../cad/multiline-style-layout.ts';
import { MultilineStyleModifyDialog } from './MultilineStyleModifyDialog.tsx';
import './ml-style.css';

export interface MultilineStyleDialogProps {
  readonly onClose: () => void;
}

type DialogMode = 'manager' | 'create' | 'new' | 'modify';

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
  const [mode, setMode] = useState<DialogMode>('manager');
  const [draftSpacing, setDraftSpacing] = useState('');
  const [newName, setNewName] = useState('');
  const [newBase, setNewBase] = useState('');
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const pendingRef = useRef<string | null>(null);
  const dialogRef = useRef<HTMLElement | null>(null);
  const restoreFocusRef = useRef<Element | null>(null);
  const newButtonRef = useRef<HTMLButtonElement | null>(null);
  const modifyButtonRef = useRef<HTMLButtonElement | null>(null);
  const newNameRef = useRef<HTMLInputElement | null>(null);
  const spacingRef = useRef<HTMLInputElement | null>(null);
  const wasModeRef = useRef<DialogMode>('manager');
  const hasDocument = Boolean(shell.status?.documentLabel) && !shell.status?.loading;

  const selectedRow = multilineStyleBySelected(rows, selected);
  const disabled = busy || !hasDocument;

  useEffect(() => {
    const pending = pendingRef.current;
    const pendingRow = pending === null
      ? undefined
      : rows.find(row => row.name.toLowerCase() === pending.toLowerCase());
    if (pendingRow) {
      pendingRef.current = null;
      setSelected(pendingRow.name);
      return;
    }
    if (selected !== null && rows.some(row => row.name === selected)) return;
    const fallback = current?.name ?? rows[0]?.name ?? null;
    if (selected !== fallback) setSelected(fallback);
  }, [rows, selected, current?.name]);

  useEffect(() => {
    restoreFocusRef.current = document.activeElement;
    dialogRef.current?.focus?.({ preventScroll: true });
    return () => {
      const previous = restoreFocusRef.current as HTMLElement | null;
      if (previous && typeof previous.focus === 'function' && previous.isConnected) {
        previous.focus({ preventScroll: true });
      }
    };
  }, []);

  useEffect(() => {
    if (mode === 'modify' || mode === 'new') spacingRef.current?.focus?.({ preventScroll: true });
    else if (mode === 'create') {
      newNameRef.current?.focus?.({ preventScroll: true });
      newNameRef.current?.select?.();
    } else if (wasModeRef.current === 'modify' || wasModeRef.current === 'new') {
      modifyButtonRef.current?.focus?.({ preventScroll: true });
    }
    else if (wasModeRef.current === 'create') newButtonRef.current?.focus?.({ preventScroll: true });
    wasModeRef.current = mode;
  }, [mode]);

  useEffect(() => {
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.key !== 'Escape' || event.isComposing) return;
      event.preventDefault();
      event.stopPropagation();
      if (mode === 'manager') onClose();
      else cancelForm();
    };
    window.addEventListener('keydown', onKeyDown, true);
    return () => window.removeEventListener('keydown', onKeyDown, true);
  }, [mode, onClose]);

  function cancelForm() {
    setMode('manager');
    setDraftSpacing('');
    setNewName('');
    setError(null);
  }

  function choose(name: string) {
    if (busy) return;
    setSelected(name);
    setError(null);
  }

  async function run(line: string | null, pendingName: string | null = null): Promise<boolean> {
    if (line === null || busy) return false;
    setBusy(true);
    setError(null);
    try {
      await shell.submitCommand(line);
      if (pendingName !== null) pendingRef.current = pendingName;
      return true;
    } catch (reason) {
      setError(t('ml_style.error.failed', { reason: reasonText(reason) }));
      return false;
    } finally {
      setBusy(false);
    }
  }

  async function setCurrent() {
    if (!selectedRow || selectedRow.current || disabled) return;
    const line = multilineStyleSetCommand(selectedRow.name, formatMultilineSpacing(selectedRow.spacing));
    if (line === null) return;
    await run(line, selectedRow.name);
  }

  function openCreate() {
    if (busy) return;
    setNewBase(current?.name ?? selectedRow?.name ?? rows[0]?.name ?? '');
    setNewName('');
    setError(null);
    setMode('create');
  }

  function openModify() {
    if (!selectedRow || busy) return;
    setDraftSpacing(formatMultilineSpacing(selectedRow.spacing));
    setError(null);
    setMode('modify');
  }

  async function submitCreate(event: React.FormEvent<HTMLFormElement>) {
    event.preventDefault();
    if (busy) return;
    const nameError = multilineStyleNewNameErrorKey(newName, rows.map(row => row.name));
    if (nameError !== null) {
      setError(t(nameError));
      return;
    }
    const base = rows.find(row => row.name === newBase) ?? selectedRow ?? rows[0] ?? null;
    const rawSpacing = base === null ? '1' : formatMultilineSpacing(base.spacing);
    const spacingText = multilineStyleSpacingErrorKey(rawSpacing) === null ? rawSpacing : '1';
    setDraftSpacing(spacingText);
    setError(null);
    setMode('new');
  }

  async function submitModify(event: React.FormEvent<HTMLFormElement>) {
    event.preventDefault();
    if (busy) return;
    const name = mode === 'new' ? newName.trim() : selectedRow?.name ?? null;
    if (name === null || name === '') return;
    const spacingError = multilineStyleSpacingErrorKey(draftSpacing);
    if (spacingError !== null) {
      setError(t(spacingError));
      return;
    }
    const line = multilineStyleSetCommand(name, draftSpacing);
    if (line === null) {
      setError(t('ml_style.error.spacing_required'));
      return;
    }
    if (await run(line, name)) {
      setMode('manager');
      setDraftSpacing('');
    }
  }

  const baseRow = rows.find(row => row.name === newBase) ?? selectedRow ?? rows[0] ?? null;
  const newStyleName = newName.trim();
  const heading = mode === 'modify' && selectedRow !== null
    ? t('ml_style.modify_title', { name: selectedRow.name })
    : mode === 'new'
      ? t('ml_style.new_title', { name: newStyleName })
      : mode === 'create'
        ? t('ml_style.create_title')
        : t('ml_style.title');

  return createPortal(
    <div
      className="ml-style__backdrop"
      onPointerDown={event => { if (event.target === event.currentTarget) onClose(); }}
    >
      <section
        ref={dialogRef}
        tabIndex={-1}
        className="ml-style"
        role="dialog"
        aria-modal="true"
        aria-labelledby="ml-style-heading"
        data-testid="multiline-style"
        data-mode={mode}
      >
        <header className="ml-style__head">
          <h2 id="ml-style-heading"><Icon name="properties" size={15} />{heading}</h2>
          <IconButton icon="close" size="xs" label={t('dialog.options.close')} onClick={onClose} />
        </header>
        <div className="ml-style__body">
          {!hasDocument ? (
            <p className="ml-style__notice" role="status">{t('ml_style.no_document')}</p>
          ) : mode === 'modify' && selectedRow !== null ? (
            <MultilineStyleModifyDialog
              style={selectedRow}
              spacing={draftSpacing}
              disabled={disabled}
              busy={busy}
              spacingRef={spacingRef}
              onSpacingChange={value => { setDraftSpacing(value); setError(null); }}
              onSubmit={event => { void submitModify(event); }}
            />
          ) : mode === 'new' ? (
            <MultilineStyleModifyDialog
              style={{ name: newStyleName, spacing: baseRow?.spacing ?? 1, current: false }}
              spacing={draftSpacing}
              disabled={disabled}
              busy={busy}
              spacingRef={spacingRef}
              onSpacingChange={value => { setDraftSpacing(value); setError(null); }}
              onSubmit={event => { void submitModify(event); }}
            />
          ) : mode === 'create' ? (
            <form
              id="ml-style-create-form"
              className="ml-style__create"
              onSubmit={event => { void submitCreate(event); }}
              aria-label={t('ml_style.create_title')}
              aria-busy={busy || undefined}
            >
              <h3 className="ml-style__section">{t('ml_style.create_title')}</h3>
              <label className="ml-style__field">
                <span>{t('ml_style.new_style_name')}</span>
                <input
                  id="ml-style-new-name"
                  ref={newNameRef}
                  type="text"
                  value={newName}
                  autoComplete="off"
                  spellCheck={false}
                  disabled={disabled}
                  onChange={event => { setNewName(event.target.value); setError(null); }}
                />
              </label>
              <label className="ml-style__field">
                <span>{t('ml_style.start_with')}</span>
                <select
                  id="ml-style-new-base"
                  value={newBase}
                  disabled={disabled || rows.length === 0}
                  onChange={event => { setNewBase(event.target.value); setError(null); }}
                >
                  {rows.length === 0 ? <option value="">—</option> : null}
                  {rows.map(row => (
                    <option key={row.name} value={row.name}>{row.name}</option>
                  ))}
                </select>
              </label>
              <p className="ml-style__note">{t('ml_style.create_note')}</p>
            </form>
          ) : (
            <div className="ml-style__manager">
              <p className="ml-style__hint">{t('ml_style.hint')}</p>
              <p className="ml-style__current-line">
                <span className="ml-style__current-label">{t('ml_style.current_style')}</span>{' '}
                <span className="ml-style__current-value" data-current-style={current?.name ?? ''}>
                  {current?.name ?? '—'}
                </span>
              </p>
              <div className="ml-style__manager-grid">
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
                            onClick={() => choose(row.name)}
                          >
                            <span className="ml-style__row-name" title={row.name}>{row.name}</span>
                            <span className="ml-style__row-spacing">{formatMultilineSpacing(row.spacing)}</span>
                            {row.current ? <span className="ml-style__badge">{t('ml_style.current')}</span> : null}
                          </button>
                        </li>
                      ))}
                    </ul>
                  )}
                  <label
                    className="ml-style__field ml-style__pending"
                    data-pending="true"
                    title={t('ml_style.description_pending')}
                  >
                    <span>{t('ml_style.description')}</span>
                    <textarea
                      rows={2}
                      value=""
                      readOnly
                      disabled
                      data-pending="true"
                      title={t('ml_style.description_pending')}
                      aria-label={t('ml_style.description')}
                    />
                  </label>
                  <p className="ml-style__pending-note" role="status" data-pending="true">
                    {t('ml_style.description_pending')}
                  </p>
                </div>
                <div className="ml-style__preview-col">
                  <div className="ml-style__preview-wrap">
                    <h3 className="ml-style__section ml-style__preview-head">
                      {t('ml_style.preview_of')}{' '}
                      <span title={selectedRow?.name ?? ''}>{selectedRow?.name ?? '—'}</span>
                    </h3>
                    <div
                      className="ml-style__preview"
                      role="group"
                      aria-label={t('ml_style.preview_summary')}
                      data-preview-summary="true"
                    >
                      {selectedRow ? (
                        <dl className="ml-style__summary">
                          <div className="ml-style__summary-row">
                            <dt>{t('ml_style.name')}</dt>
                            <dd title={selectedRow.name}>{selectedRow.name}</dd>
                          </div>
                          <div className="ml-style__summary-row">
                            <dt>{t('ml_style.spacing')}</dt>
                            <dd>{formatMultilineSpacing(selectedRow.spacing)}</dd>
                          </div>
                          <div className="ml-style__summary-row">
                            <dt>{t('ml_style.current_section')}</dt>
                            <dd>{selectedRow.current ? t('ml_style.current') : '—'}</dd>
                          </div>
                        </dl>
                      ) : (
                        <p className="ml-style__notice">{t('ml_style.empty')}</p>
                      )}
                      <p className="ml-style__preview-note">{t('ml_style.preview_note')}</p>
                    </div>
                  </div>
                </div>
                <div className="ml-style__actions ml-style__actions--column">
                  {MULTILINE_STYLE_MANAGER_ACTIONS.map(action => {
                    if (!action.enabled) {
                      return (
                        <Button
                          key={action.id}
                          size="xs"
                          icon={action.icon}
                          iconSize={13}
                          disabled
                          data-pending="true"
                          title={action.pendingKey !== undefined ? t(action.pendingKey) : undefined}
                        >
                          {t(action.labelKey)}
                        </Button>
                      );
                    }
                    if (action.id === 'setCurrent') {
                      return (
                        <Button
                          key={action.id}
                          size="xs"
                          icon={action.icon}
                          iconSize={13}
                          disabled={disabled || !selectedRow || selectedRow.current}
                          onClick={() => { void setCurrent(); }}
                        >
                          {t(action.labelKey)}
                        </Button>
                      );
                    }
                    if (action.id === 'new') {
                      return (
                        <Button
                          key={action.id}
                          ref={newButtonRef}
                          size="xs"
                          icon={action.icon}
                          iconSize={13}
                          disabled={disabled}
                          onClick={openCreate}
                        >
                          {t(action.labelKey)}
                        </Button>
                      );
                    }
                    return (
                      <Button
                        key={action.id}
                        ref={modifyButtonRef}
                        size="xs"
                        icon={action.icon}
                        iconSize={13}
                        disabled={disabled || !selectedRow}
                        onClick={openModify}
                      >
                        {t(action.labelKey)}
                      </Button>
                    );
                  })}
                </div>
              </div>
            </div>
          )}
          {error !== null ? <p className="ml-style__error" role="alert">{error}</p> : null}
        </div>
        <footer className="ml-style__footer">
          {mode === 'modify' || mode === 'new' ? (
            <>
              <Button
                type="submit"
                form="ml-style-modify-form"
                variant="solid"
                size="xs"
                icon="check"
                iconSize={13}
                disabled={disabled || busy}
                aria-busy={busy || undefined}
              >
                {t('ml_style.ok')}
              </Button>
              <Button size="xs" disabled={busy} onClick={cancelForm}>
                {t('ml_style.cancel')}
              </Button>
              <Button
                size="xs"
                disabled
                data-pending="true"
                title={t('ml_style.help_pending')}
              >
                {t('ml_style.help')}
              </Button>
            </>
          ) : mode === 'create' ? (
            <>
              <Button
                type="submit"
                form="ml-style-create-form"
                variant="solid"
                size="xs"
                disabled={disabled || busy}
                aria-busy={busy || undefined}
              >
                {t('ml_style.continue')}
              </Button>
              <Button size="xs" disabled={busy} onClick={cancelForm}>
                {t('ml_style.cancel')}
              </Button>
              <Button
                size="xs"
                disabled
                data-pending="true"
                title={t('ml_style.help_pending')}
              >
                {t('ml_style.help')}
              </Button>
            </>
          ) : (
            <>
              <Button size="xs" onClick={onClose}>{t('ml_style.ok')}</Button>
              <Button size="xs" onClick={onClose}>{t('ml_style.cancel')}</Button>
              <Button
                size="xs"
                disabled
                data-pending="true"
                title={t('ml_style.help_pending')}
              >
                {t('ml_style.help')}
              </Button>
            </>
          )}
        </footer>
      </section>
    </div>,
    document.body,
  );
}
