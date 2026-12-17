// AutoCAD Edit Drawing Scales dialog (bare SCALELISTEDIT).
//
// Reads the drawing's stored ACAD_SCALELIST rows and CANNOSCALE header value
// from `cad_status.scales` / `cad_status.activeScale` and dispatches the
// existing typed commands `SCALELISTEDIT ADD`, `RENAME` and `DELETE`. The host
// owns name uniqueness, ratio rules, reference cascades, the delete refusal and
// the non-undoable revision; RESET has no default template in this build, so
// the dialog offers no fake Reset button.
import React, { useEffect, useMemo, useRef, useState } from 'react';
import { createPortal } from 'react-dom';
import { Icon } from '../icons.tsx';
import { Button, IconButton } from './primitives.tsx';
import { useI18n, useShell } from '../context.ts';
import {
  activeScaleRow,
  activeScaleStatus,
  formatScaleNumber,
  scaleAddCommand,
  scaleDeleteCommand,
  scaleListRows,
  scaleNameErrorKey,
  scaleRatioErrorKey,
  scaleRatioText,
  scaleRenameCommand,
  scaleTypedEditable,
} from '../cad/scale-list.ts';
import './scale-list.css';

export interface ScaleListDialogProps {
  readonly onClose: () => void;
}

type InlineMode = 'none' | 'add' | 'rename' | 'delete';

function reasonText(error: unknown): string {
  return error instanceof Error ? error.message : String(error ?? '');
}

export function ScaleListDialog({ onClose }: ScaleListDialogProps) {
  const { t } = useI18n();
  const shell = useShell();
  const rows = useMemo(() => scaleListRows(shell.status), [shell.status?.scales]);
  const active = useMemo(() => activeScaleStatus(shell.status), [shell.status?.activeScale]);
  const activeRow = useMemo(() => activeScaleRow(rows, active), [rows, active]);
  const [selected, setSelected] = useState<string | null>(() => {
    const list = scaleListRows(shell.status);
    const current = activeScaleRow(list, activeScaleStatus(shell.status));
    return current?.name ?? list[0]?.name ?? null;
  });
  const [mode, setMode] = useState<InlineMode>('none');
  const [addName, setAddName] = useState('');
  const [addPaper, setAddPaper] = useState('1');
  const [addDrawing, setAddDrawing] = useState('1');
  const [renameName, setRenameName] = useState('');
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const pendingRef = useRef<string | null>(null);
  const addNameRef = useRef<HTMLInputElement | null>(null);
  const renameNameRef = useRef<HTMLInputElement | null>(null);
  const hasDocument = Boolean(shell.status?.documentLabel) && !shell.status?.loading;

  const selectedRow = rows.find(row => row.name === selected) ?? null;
  const editable = selectedRow !== null && scaleTypedEditable(selectedRow.name);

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
    const fallback = activeRow?.name ?? rows[0]?.name ?? null;
    if (selected !== fallback) setSelected(fallback);
  }, [rows, selected, activeRow?.name]);

  useEffect(() => {
    setMode('none');
    setError(null);
  }, [selected]);

  useEffect(() => {
    if (mode === 'add') addNameRef.current?.focus?.({ preventScroll: true });
    if (mode === 'rename') {
      renameNameRef.current?.focus?.({ preventScroll: true });
      renameNameRef.current?.select?.();
    }
  }, [mode]);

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

  async function run(line: string | null, pendingName: string | null = null): Promise<boolean> {
    if (line === null) {
      setError(t('scale_list.typed_unavailable'));
      return false;
    }
    if (busy) return false;
    setBusy(true);
    setError(null);
    try {
      await shell.submitCommand(line);
      if (pendingName !== null) pendingRef.current = pendingName;
      setMode('none');
      return true;
    } catch (reason) {
      setError(t('scale_list.error.failed', { reason: reasonText(reason) }));
      return false;
    } finally {
      setBusy(false);
    }
  }

  function openAdd() {
    setAddName('');
    setAddPaper('1');
    setAddDrawing('1');
    setMode('add');
    setError(null);
  }

  function openRename() {
    if (!selectedRow || !editable) return;
    setRenameName(selectedRow.name);
    setMode('rename');
    setError(null);
  }

  async function submitAdd(event: React.FormEvent<HTMLFormElement>) {
    event.preventDefault();
    const errorKey = scaleNameErrorKey(addName, rows.map(row => row.name))
      ?? scaleRatioErrorKey(addPaper)
      ?? scaleRatioErrorKey(addDrawing);
    if (errorKey !== null) {
      setError(t(errorKey));
      return;
    }
    const line = scaleAddCommand(addName, addPaper, addDrawing);
    if (await run(line, addName.trim())) {
      setAddName('');
      setAddPaper('1');
      setAddDrawing('1');
    }
  }

  async function submitRename(event: React.FormEvent<HTMLFormElement>) {
    event.preventDefault();
    if (!selectedRow || !editable) return;
    const errorKey = scaleNameErrorKey(renameName, rows.map(row => row.name), selectedRow.name);
    if (errorKey !== null) {
      setError(t(errorKey));
      return;
    }
    const next = renameName.trim();
    if (next === selectedRow.name) {
      setMode('none');
      return;
    }
    await run(scaleRenameCommand(selectedRow.name, next), next);
  }

  async function confirmDelete() {
    if (!selectedRow || !editable) return;
    await run(scaleDeleteCommand(selectedRow.name), null);
  }

  const disabled = busy || !hasDocument;
  const unavailableTitle = selectedRow && !editable ? t('scale_list.typed_unavailable') : undefined;

  return createPortal(
    <div
      className="scale-list__backdrop"
      onPointerDown={event => { if (event.target === event.currentTarget) onClose(); }}
    >
      <section
        className="scale-list"
        role="dialog"
        aria-modal="true"
        aria-labelledby="scale-list-heading"
        data-testid="scale-list"
      >
        <header className="scale-list__head">
          <h2 id="scale-list-heading"><Icon name="scale" size={15} />{t('scale_list.title')}</h2>
          <IconButton icon="close" size="xs" label={t('dialog.options.close')} onClick={onClose} />
        </header>
        <div className="scale-list__body">
          <p className="scale-list__hint">{t('scale_list.hint')}</p>
          {!hasDocument ? (
            <p className="scale-list__notice" role="status">{t('scale_list.no_document')}</p>
          ) : (
            <div className="scale-list__layout">
              <div className="scale-list__left">
                <h3 className="scale-list__section">{t('scale_list.scales')}</h3>
                {rows.length === 0 ? (
                  <p className="scale-list__notice">{t('scale_list.empty')}</p>
                ) : (
                  <ul className="scale-list__list" role="list">
                    {rows.map(row => (
                      <li key={row.name}>
                        <button
                          type="button"
                          className={['scale-list__row', row.name === selected ? 'is-selected' : ''].filter(Boolean).join(' ')}
                          aria-pressed={row.name === selected}
                          aria-current={row.name === activeRow?.name ? 'true' : undefined}
                          data-scale-name={row.name}
                          disabled={disabled}
                          onClick={() => setSelected(row.name)}
                        >
                          <span className="scale-list__row-name" title={row.name}>{row.name}</span>
                          <span className="scale-list__row-ratio">{scaleRatioText(row)}</span>
                          {row.name === activeRow?.name ? (
                            <span className="scale-list__badge">{t('scale_list.current')}</span>
                          ) : null}
                        </button>
                      </li>
                    ))}
                  </ul>
                )}
                <div className="scale-list__actions">
                  <Button
                    size="xs"
                    icon="plus"
                    iconSize={13}
                    disabled={disabled}
                    onClick={openAdd}
                  >
                    {t('scale_list.add')}
                  </Button>
                  <Button
                    size="xs"
                    icon="pencil"
                    iconSize={13}
                    disabled={disabled || !selectedRow || !editable}
                    title={unavailableTitle}
                    onClick={openRename}
                  >
                    {t('scale_list.rename')}
                  </Button>
                  <Button
                    size="xs"
                    icon="trash"
                    iconSize={13}
                    disabled={disabled || !selectedRow || !editable}
                    title={unavailableTitle}
                    onClick={() => { setMode('delete'); setError(null); }}
                  >
                    {t('scale_list.delete')}
                  </Button>
                </div>
                {selectedRow && !editable ? (
                  <p className="scale-list__warning">{t('scale_list.typed_unavailable')}</p>
                ) : null}
                {mode === 'add' ? (
                  <form className="scale-list__inline" onSubmit={event => { void submitAdd(event); }}>
                    <h4 className="scale-list__inline-title">{t('scale_list.add_title')}</h4>
                    <label className="scale-list__field scale-list__field--wide">
                      <span>{t('scale_list.add_name')}</span>
                      <input
                        id="scale-list-add-name"
                        ref={addNameRef}
                        type="text"
                        value={addName}
                        autoComplete="off"
                        spellCheck={false}
                        disabled={busy}
                        onChange={event => { setAddName(event.target.value); setError(null); }}
                      />
                    </label>
                    <div className="scale-list__ratio-fields">
                      <label className="scale-list__field">
                        <span>{t('scale_list.add_paper')}</span>
                        <input
                          id="scale-list-add-paper"
                          type="text"
                          inputMode="decimal"
                          value={addPaper}
                          autoComplete="off"
                          spellCheck={false}
                          disabled={busy}
                          onChange={event => { setAddPaper(event.target.value); setError(null); }}
                        />
                      </label>
                      <label className="scale-list__field">
                        <span>{t('scale_list.add_drawing')}</span>
                        <input
                          id="scale-list-add-drawing"
                          type="text"
                          inputMode="decimal"
                          value={addDrawing}
                          autoComplete="off"
                          spellCheck={false}
                          disabled={busy}
                          onChange={event => { setAddDrawing(event.target.value); setError(null); }}
                        />
                      </label>
                    </div>
                    <div className="scale-list__inline-actions">
                      <Button type="submit" variant="solid" size="xs" disabled={busy}>
                        {t('scale_list.create')}
                      </Button>
                      <Button size="xs" disabled={busy} onClick={() => setMode('none')}>
                        {t('tool.cancel')}
                      </Button>
                    </div>
                  </form>
                ) : null}
                {mode === 'rename' && selectedRow ? (
                  <form className="scale-list__inline" onSubmit={event => { void submitRename(event); }}>
                    <h4 className="scale-list__inline-title">{t('scale_list.rename_title')}</h4>
                    <label className="scale-list__field scale-list__field--wide">
                      <span>{t('scale_list.add_name')}</span>
                      <input
                        id="scale-list-rename-name"
                        ref={renameNameRef}
                        type="text"
                        value={renameName}
                        autoComplete="off"
                        spellCheck={false}
                        disabled={busy}
                        onChange={event => { setRenameName(event.target.value); setError(null); }}
                      />
                    </label>
                    <div className="scale-list__inline-actions">
                      <Button type="submit" variant="solid" size="xs" disabled={busy}>
                        {t('scale_list.apply_rename')}
                      </Button>
                      <Button size="xs" disabled={busy} onClick={() => setMode('none')}>
                        {t('tool.cancel')}
                      </Button>
                    </div>
                  </form>
                ) : null}
                {mode === 'delete' && selectedRow ? (
                  <div className="scale-list__confirm" role="alert">
                    <span>{t('scale_list.delete_confirm', { name: selectedRow.name })}</span>
                    <Button
                      size="xs"
                      variant="solid"
                      icon="trash"
                      iconSize={13}
                      disabled={busy}
                      onClick={() => { void confirmDelete(); }}
                    >
                      {t('scale_list.delete')}
                    </Button>
                    <Button size="xs" disabled={busy} onClick={() => setMode('none')}>
                      {t('dialog.options.cancel')}
                    </Button>
                  </div>
                ) : null}
              </div>
              <div className="scale-list__right">
                <div className="scale-list__card">
                  <h3 className="scale-list__card-title">{t('scale_list.selected_section')}</h3>
                  {selectedRow ? (
                    <>
                      <p className="scale-list__scale-name" title={selectedRow.name}>{selectedRow.name}</p>
                      <dl className="scale-list__details">
                        <dt>{t('scale_list.ratio')}</dt><dd>{scaleRatioText(selectedRow)}</dd>
                        <dt>{t('scale_list.factor')}</dt><dd>{formatScaleNumber(selectedRow.factor)}</dd>
                      </dl>
                    </>
                  ) : (
                    <p className="scale-list__notice">{t('scale_list.empty')}</p>
                  )}
                </div>
                <div className="scale-list__card">
                  <h3 className="scale-list__card-title">{t('scale_list.active_section')}</h3>
                  {active === null ? (
                    <p className="scale-list__notice">{t('scale_list.active_none')}</p>
                  ) : (
                    <>
                      <p className="scale-list__scale-name" title={active.name}>{active.name}</p>
                      <dl className="scale-list__details">
                        <dt>{t('scale_list.active_header_value')}</dt><dd>{formatScaleNumber(active.value)}</dd>
                        <dt>{t('scale_list.factor')}</dt>
                        <dd>
                          {activeRow
                            ? t('scale_list.active_resolved')
                            : t('scale_list.active_fallback')}
                        </dd>
                      </dl>
                      {!activeRow ? (
                        <p className="scale-list__warning">
                          {t('scale_list.active_not_in_table', {
                            name: active.name,
                            value: formatScaleNumber(active.value),
                          })}
                        </p>
                      ) : null}
                    </>
                  )}
                </div>
              </div>
            </div>
          )}
          {error !== null ? <p className="scale-list__error" role="alert">{error}</p> : null}
        </div>
        <footer className="scale-list__footer">
          <Button onClick={onClose}>{t('dialog.options.close')}</Button>
        </footer>
      </section>
    </div>,
    document.body,
  );
}
