// Edit Drawing Scales dialog (bare SCALELISTEDIT).
//
// Reads the drawing's stored ACAD_SCALELIST rows and CANNOSCALE header value
// from `cad_status.scales` / `cad_status.activeScale` and dispatches the
// existing typed commands `SCALELISTEDIT ADD`, `RENAME` and `DELETE`. The host
// owns name uniqueness, ratio rules, reference cascades, the delete refusal and
// the non-undoable revision.
//
// Layout: Edit Drawing Scales, the Scale List group with the selected-row
// status line (`1 paper unit = N drawing units`), the Add... / Edit... /
// Move Up / Move Down / Delete / Reset action column, and OK / Cancel / Help.
// Add... and Edit... open the Add Scale / Edit Scale subdialogs (Scale name,
// Scale properties with Paper units = Drawing units). The ratio fields in Edit
// Scale are read-only because the host grammar has no ratio edit; Move Up,
// Move Down, Reset and ratio editing have no host model and stay disabled.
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
  scaleRenameCommand,
  scaleTypedEditable,
} from '../cad/scale-list.ts';
import { scaleStatusLine } from '../cad/scale-list-status.ts';
import './scale-list.css';

export interface ScaleListDialogProps {
  readonly onClose: () => void;
}

type InlineMode = 'none' | 'add' | 'edit' | 'delete';

const FOCUSABLE = [
  'button:not([disabled])',
  '[href]',
  'input:not([disabled])',
  'select:not([disabled])',
  'textarea:not([disabled])',
  '[tabindex]:not([tabindex="-1"])',
].join(', ');

/** Keep Tab inside the active modal card; Shift+Tab from the first control wraps. */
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
  const [editName, setEditName] = useState('');
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const pendingRef = useRef<string | null>(null);
  const dialogRef = useRef<HTMLElement | null>(null);
  const subDialogRef = useRef<HTMLElement | null>(null);
  const addButtonRef = useRef<HTMLButtonElement | null>(null);
  const editButtonRef = useRef<HTMLButtonElement | null>(null);
  const deleteButtonRef = useRef<HTMLButtonElement | null>(null);
  const addNameRef = useRef<HTMLInputElement | null>(null);
  const editNameRef = useRef<HTMLInputElement | null>(null);
  const loading = shell.status?.loading === true;
  const hasDocument = Boolean(shell.status?.documentLabel) && !loading;
  const subOpen = mode === 'add' || mode === 'edit';

  const selectedRow = rows.find(row => row.name === selected) ?? null;
  const editable = selectedRow !== null && scaleTypedEditable(selectedRow.name);
  const status = selectedRow ? scaleStatusLine(selectedRow) : null;
  const statusText = status === null
    ? t('scale_list.status_none')
    : status.key === 'scale_list.status_line_single'
      ? t('scale_list.status_line_single', { paper: status.paper, drawing: status.drawing })
      : t('scale_list.status_line_plural', { paper: status.paper, drawing: status.drawing });

  // A write in flight keeps the dialog open: the fields and every dismiss
  // control are disabled while busy, so Escape, the backdrop, Close and
  // Cancel share the same lock instead of closing behind the command.
  function requestClose(): void {
    if (busy) return;
    onClose();
  }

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
    if (mode === 'edit') {
      editNameRef.current?.focus?.({ preventScroll: true });
      editNameRef.current?.select?.();
    }
  }, [mode]);

  // Initial focus lands on the selected row (or the first live control);
  // closing restores whatever had focus when the dialog opened.
  useEffect(() => {
    const previous = document.activeElement instanceof HTMLElement ? document.activeElement : null;
    const root = dialogRef.current;
    const target = root?.querySelector<HTMLElement>('[data-autofocus="true"]:not(:disabled)')
      ?? root?.querySelector<HTMLElement>('[data-scale-name]:not(:disabled)')
      ?? root?.querySelector<HTMLElement>('button:not(:disabled)');
    if (target) target.focus({ preventScroll: true });
    else dialogRef.current?.focus?.({ preventScroll: true });
    return () => {
      if (previous && previous.isConnected && typeof previous.focus === 'function') {
        previous.focus({ preventScroll: true });
      }
    };
  }, []);

  // Leaving an inline subdialog returns focus to the action that opened it.
  const previousModeRef = useRef<InlineMode>('none');
  useEffect(() => {
    const previousMode = previousModeRef.current;
    previousModeRef.current = mode;
    if (previousMode === 'none' || mode !== 'none') return;
    const opener = previousMode === 'add'
      ? addButtonRef.current
      : previousMode === 'edit'
        ? editButtonRef.current
        : deleteButtonRef.current;
    if (opener !== null && !opener.disabled) {
      opener.focus({ preventScroll: true });
      return;
    }
    const fallback = dialogRef.current?.querySelector<HTMLElement>('[data-autofocus="true"]:not(:disabled)')
      ?? dialogRef.current?.querySelector<HTMLElement>('[data-scale-name]:not(:disabled)')
      ?? dialogRef.current?.querySelector<HTMLElement>('button:not(:disabled)');
    if (fallback) fallback.focus({ preventScroll: true });
    else dialogRef.current?.focus?.({ preventScroll: true });
  }, [mode]);

  useEffect(() => {
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.isComposing || event.keyCode === 229) return;
      if (event.key !== 'Escape') {
        if (event.key === 'Tab') trapTabKey(event, subOpen ? subDialogRef.current : dialogRef.current);
        return;
      }
      if (event.defaultPrevented) return;
      event.preventDefault();
      event.stopPropagation();
      // A write in flight keeps the dialog and its subdialog open; the same
      // press must not reach the shell either.
      if (busy) return;
      if (mode !== 'none') {
        setMode('none');
        setError(null);
        return;
      }
      requestClose();
    };
    window.addEventListener('keydown', onKeyDown, true);
    return () => window.removeEventListener('keydown', onKeyDown, true);
  }, [busy, mode, onClose, subOpen]);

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
    if (busy) return;
    setAddName('');
    setAddPaper('1');
    setAddDrawing('1');
    setMode('add');
    setError(null);
  }

  function openEdit() {
    if (!selectedRow || !editable || busy) return;
    setEditName(selectedRow.name);
    setMode('edit');
    setError(null);
  }

  function openDelete() {
    if (!selectedRow || !editable || busy) return;
    setMode('delete');
    setError(null);
  }

  function closeSub() {
    if (busy) return;
    setMode('none');
    setError(null);
  }

  async function submitAdd(event: React.FormEvent<HTMLFormElement>) {
    event.preventDefault();
    if (busy) return;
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

  async function submitEdit(event: React.FormEvent<HTMLFormElement>) {
    event.preventDefault();
    if (!selectedRow || !editable || busy) return;
    const errorKey = scaleNameErrorKey(editName, rows.map(row => row.name), selectedRow.name);
    if (errorKey !== null) {
      setError(t(errorKey));
      return;
    }
    const next = editName.trim();
    if (next === selectedRow.name) {
      closeSub();
      return;
    }
    await run(scaleRenameCommand(selectedRow.name, next), next);
  }

  async function confirmDelete() {
    if (!selectedRow || !editable || busy) return;
    await run(scaleDeleteCommand(selectedRow.name), null);
  }

  const disabled = busy || !hasDocument;
  const busyTitle = busy ? t('linux.busy') : undefined;
  const notReadyTitle = !hasDocument
    ? t(loading ? 'field.loading' : 'scale_list.no_document')
    : undefined;
  const unavailableTitle = selectedRow && !editable ? t('scale_list.typed_unavailable') : undefined;
  const pendingTitle = t('scale_list.pending_title');

  const mainDialog = createPortal(
    <div
      className="scale-list__backdrop"
      onPointerDown={event => { if (event.target === event.currentTarget) requestClose(); }}
    >
      <section
        ref={dialogRef}
        className="scale-list"
        role="dialog"
        aria-modal="true"
        aria-labelledby="scale-list-heading"
        aria-busy={busy || undefined}
        tabIndex={-1}
        data-testid="scale-list"
      >
        <header className="scale-list__head">
          <h2 id="scale-list-heading"><Icon name="scale" size={15} />{t('scale_list.title')}</h2>
          <IconButton
            icon="close"
            size="xs"
            label={t('dialog.options.close')}
            title={busy ? busyTitle : t('dialog.options.close')}
            disabled={busy}
            onClick={requestClose}
          />
        </header>
        <div className="scale-list__body">
          {!hasDocument ? (
            <p className="scale-list__notice" role="status">
              {t(loading ? 'field.loading' : 'scale_list.no_document')}
            </p>
          ) : (
            <fieldset className="scale-list__group">
              <legend>{t('scale_list.scales')}</legend>
              <div className="scale-list__layout">
                <div className="scale-list__left">
                  {rows.length === 0 ? (
                    <p className="scale-list__notice" role="status">{t('scale_list.empty')}</p>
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
                            data-autofocus={row.name === selected ? 'true' : undefined}
                            disabled={disabled}
                            title={busy ? busyTitle : row.name}
                            onClick={() => setSelected(row.name)}
                          >
                            <span className="scale-list__row-name" title={row.name}>{row.name}</span>
                          </button>
                        </li>
                      ))}
                    </ul>
                  )}
                  {mode === 'delete' && selectedRow ? (
                    <div className="scale-list__confirm" role="alert">
                      <span>{t('scale_list.delete_confirm', { name: selectedRow.name })}</span>
                      <Button
                        size="xs"
                        variant="solid"
                        disabled={busy}
                        title={busy ? busyTitle : undefined}
                        onClick={() => { void confirmDelete(); }}
                      >
                        {t('scale_list.delete')}
                      </Button>
                      <Button size="xs" disabled={busy} title={busy ? busyTitle : undefined} onClick={closeSub}>
                        {t('dialog.options.cancel')}
                      </Button>
                    </div>
                  ) : null}
                </div>
                <div className="scale-list__actions">
                  <Button
                    ref={addButtonRef}
                    size="xs"
                    disabled={disabled}
                    title={busy ? busyTitle : notReadyTitle}
                    onClick={openAdd}
                  >
                    {t('scale_list.add')}
                  </Button>
                  <Button
                    ref={editButtonRef}
                    size="xs"
                    disabled={disabled || !selectedRow || !editable}
                    title={busy ? busyTitle : !hasDocument ? notReadyTitle : unavailableTitle}
                    onClick={openEdit}
                  >
                    {t('scale_list.edit')}
                  </Button>
                  <Button
                    size="xs"
                    disabled
                    data-pending="true"
                    title={pendingTitle}
                  >
                    {t('scale_list.move_up')}
                  </Button>
                  <Button
                    size="xs"
                    disabled
                    data-pending="true"
                    title={pendingTitle}
                  >
                    {t('scale_list.move_down')}
                  </Button>
                  <Button
                    ref={deleteButtonRef}
                    size="xs"
                    disabled={disabled || !selectedRow || !editable}
                    title={busy ? busyTitle : !hasDocument ? notReadyTitle : unavailableTitle}
                    onClick={openDelete}
                  >
                    {t('scale_list.delete')}
                  </Button>
                  <Button
                    size="xs"
                    disabled
                    data-pending="true"
                    title={pendingTitle}
                  >
                    {t('scale_list.reset')}
                  </Button>
                </div>
              </div>
              <p className="scale-list__status" data-testid="scale-list-status">{statusText}</p>
            </fieldset>
          )}
          {error !== null && !subOpen ? (
            <p className="scale-list__error" role="alert">{error}</p>
          ) : null}
        </div>
        <footer className="scale-list__footer">
          <Button
            type="button"
            variant="solid"
            size="xs"
            disabled={busy}
            title={busy ? busyTitle : undefined}
            onClick={requestClose}
          >
            {t('dialog.options.ok')}
          </Button>
          <Button
            type="button"
            size="xs"
            disabled={busy}
            title={busy ? busyTitle : undefined}
            onClick={requestClose}
          >
            {t('dialog.options.cancel')}
          </Button>
          <Button
            type="button"
            size="xs"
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

  const subDialog = subOpen
    ? createPortal(
        <div
          className="scale-list__sub-backdrop"
          onPointerDown={event => { if (event.target === event.currentTarget) closeSub(); }}
        >
          <section
            ref={subDialogRef}
            className="scale-list__subdialog"
            role="dialog"
            aria-modal="true"
            aria-labelledby="scale-list-sub-heading"
            aria-busy={busy || undefined}
            tabIndex={-1}
            data-testid="scale-list-subdialog"
          >
            <header className="scale-list__sub-head">
              <h2 id="scale-list-sub-heading">
                {mode === 'add' ? t('scale_list.add_dialog_title') : t('scale_list.edit_title')}
              </h2>
            </header>
            <form
              className="scale-list__sub-form"
              onSubmit={event => { void (mode === 'add' ? submitAdd(event) : submitEdit(event)); }}
            >
              <div className="scale-list__sub-body">
                <fieldset className="scale-list__sub-group">
                  <legend>{t('scale_list.group_scale_name')}</legend>
                  <label className="scale-list__field scale-list__field--wide">
                    <span>{t('scale_list.name_label')}</span>
                    <input
                      id={mode === 'add' ? 'scale-list-add-name' : 'scale-list-edit-name'}
                      ref={mode === 'add' ? addNameRef : editNameRef}
                      type="text"
                      value={mode === 'add' ? addName : editName}
                      autoComplete="off"
                      spellCheck={false}
                      disabled={busy}
                      onChange={event => {
                        if (mode === 'add') setAddName(event.target.value);
                        else setEditName(event.target.value);
                        setError(null);
                      }}
                    />
                  </label>
                </fieldset>
                <fieldset className="scale-list__sub-group">
                  <legend>{t('scale_list.group_scale_properties')}</legend>
                  <div className="scale-list__ratio-fields">
                    <label className="scale-list__field">
                      <span>{t('scale_list.paper_label')}</span>
                      <input
                        id="scale-list-add-paper"
                        type="text"
                        inputMode="decimal"
                        value={mode === 'add' ? addPaper : formatScaleNumber(selectedRow?.paperUnits)}
                        autoComplete="off"
                        spellCheck={false}
                        disabled={busy || mode === 'edit'}
                        data-pending={mode === 'edit' ? 'true' : undefined}
                        title={mode === 'edit' ? t('scale_list.ratio_edit_pending') : undefined}
                        onChange={event => { setAddPaper(event.target.value); setError(null); }}
                      />
                    </label>
                    <span className="scale-list__equals">=</span>
                    <label className="scale-list__field">
                      <span>{t('scale_list.drawing_label')}</span>
                      <input
                        id="scale-list-add-drawing"
                        type="text"
                        inputMode="decimal"
                        value={mode === 'add' ? addDrawing : formatScaleNumber(selectedRow?.drawingUnits)}
                        autoComplete="off"
                        spellCheck={false}
                        disabled={busy || mode === 'edit'}
                        data-pending={mode === 'edit' ? 'true' : undefined}
                        title={mode === 'edit' ? t('scale_list.ratio_edit_pending') : undefined}
                        onChange={event => { setAddDrawing(event.target.value); setError(null); }}
                      />
                    </label>
                  </div>
                </fieldset>
                {error !== null ? (
                  <p className="scale-list__error" role="alert">{error}</p>
                ) : null}
              </div>
              <footer className="scale-list__sub-footer">
                <Button
                  type="submit"
                  variant="solid"
                  size="xs"
                  disabled={busy}
                  title={busy ? busyTitle : undefined}
                >
                  {t('dialog.options.ok')}
                </Button>
                <Button
                  type="button"
                  size="xs"
                  disabled={busy}
                  title={busy ? busyTitle : undefined}
                  onClick={closeSub}
                >
                  {t('dialog.options.cancel')}
                </Button>
                <Button
                  type="button"
                  size="xs"
                  disabled
                  data-pending="true"
                  title={t('dialog.options.help_pending')}
                >
                  {t('dialog.options.help')}
                </Button>
              </footer>
            </form>
          </section>
        </div>,
        document.body,
      )
    : null;

  return (
    <>
      {mainDialog}
      {subDialog}
    </>
  );
}
