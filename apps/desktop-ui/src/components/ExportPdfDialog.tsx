// Export PDF dialog (bare `EXPORTPDF`).
//
// The dialog is the chrome's minimal path prompt for the multi-page layout PDF:
// one destination path and an Export button. Export submits the same typed
// `EXPORTPDF <path.pdf>` line as the command line through the one command
// funnel, so admission, domain gating, the host's named-file channel and the
// status line all behave identically. The dialog never touches the filesystem:
// the host reports the written page count or a stable refusal
// (`exportpdf.no_layout`, `unsupported-runtime: exportpdf`,
// `exportpdf.write_failed: ...`) on the status line, and a failed export writes
// nothing.
import React, { useCallback, useRef, useState } from 'react';
import { createPortal } from 'react-dom';
import { Icon } from '../icons.tsx';
import { Button, IconButton } from './primitives.tsx';
import { useI18n, useShell } from '../context.ts';
import { useConfirmDialogFocus } from './confirm-focus.ts';
import { exportPdfCommand, exportPdfPathValid } from '../cad/exportpdf-dialog.ts';
import './plot-dialog.css';

export interface ExportPdfDialogProps {
  readonly onClose: () => void;
}

function reasonText(error: unknown): string {
  return error instanceof Error ? error.message : String(error ?? '');
}

export function ExportPdfDialog({ onClose }: ExportPdfDialogProps) {
  const { t } = useI18n();
  const shell = useShell();
  const dialogRef = useRef<HTMLDivElement | null>(null);
  const initialRef = useRef<HTMLInputElement | null>(null);
  const [pathDraft, setPathDraft] = useState('');
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [submittedPath, setSubmittedPath] = useState<string | null>(null);

  // The in-flight submit owns the dialog: a backdrop click, Escape or a close
  // button cannot dismiss it before the host answer is recorded.
  const requestClose = useCallback(() => {
    if (busy) return;
    onClose();
  }, [busy, onClose]);

  useConfirmDialogFocus({ dialog: dialogRef, initial: initialRef }, requestClose);

  const line = exportPdfCommand(pathDraft);
  const shellBusy = busy || shell.pending;
  const pathInvalid = pathDraft.trim() !== '' && !exportPdfPathValid(pathDraft);
  const statusError = submittedPath !== null
    && typeof shell.status?.error === 'string'
    && shell.status.error.length > 0
    ? shell.status.error
    : null;
  const canExport = line !== null && !shellBusy;
  const describedBy = [
    'export-pdf-dialog-note',
    pathInvalid ? 'export-pdf-dialog-path-error' : null,
    error !== null ? 'export-pdf-dialog-error' : null,
    submittedPath !== null ? 'export-pdf-dialog-status' : null,
    statusError !== null ? 'export-pdf-dialog-status-error' : null,
  ].filter(Boolean).join(' ');

  async function runExport(): Promise<void> {
    if (line === null || shellBusy) return;
    if (!shell.canCommand(line)) {
      setError(t('exportpdf_dialog.unavailable'));
      return;
    }
    setBusy(true);
    setError(null);
    setSubmittedPath(null);
    try {
      await shell.submitCommand(line);
      setSubmittedPath(pathDraft.trim());
    } catch (reason) {
      setError(t('exportpdf_dialog.failed', { reason: reasonText(reason) }));
    } finally {
      setBusy(false);
    }
  }

  return createPortal(
    <div
      className="plot-dialog__backdrop"
      onPointerDown={event => { if (event.target === event.currentTarget) requestClose(); }}
    >
      <div
        ref={dialogRef}
        className="plot-dialog"
        role="dialog"
        aria-modal="true"
        aria-labelledby="export-pdf-dialog-heading"
        aria-describedby={describedBy}
        aria-busy={busy || undefined}
        data-testid="export-pdf-dialog"
        tabIndex={-1}
      >
        <header className="plot-dialog__head">
          <h2 id="export-pdf-dialog-heading">
            <Icon name="printer" size={15} />
            {t('exportpdf_dialog.title')}
          </h2>
          <IconButton
            icon="close"
            size="xs"
            label={t('exportpdf_dialog.close')}
            disabled={busy}
            onClick={requestClose}
          />
        </header>
        <form
          className="plot-dialog__body"
          onSubmit={event => {
            event.preventDefault();
            void runExport();
          }}
        >
          <p id="export-pdf-dialog-note" className="plot-dialog__pending" role="note">
            {t('exportpdf_dialog.note')}
          </p>
          <label className="plot-dialog__label" htmlFor="export-pdf-dialog-path">
            {t('exportpdf_dialog.path_label')}
          </label>
          <input
            ref={initialRef}
            id="export-pdf-dialog-path"
            className="plot-dialog__control"
            type="text"
            value={pathDraft}
            placeholder={t('exportpdf_dialog.path_placeholder')}
            autoComplete="off"
            spellCheck={false}
            disabled={shellBusy}
            aria-invalid={pathInvalid}
            aria-describedby={pathInvalid ? 'export-pdf-dialog-path-error' : undefined}
            onChange={event => {
              setPathDraft(event.target.value);
              setError(null);
              setSubmittedPath(null);
            }}
          />
          {pathInvalid ? (
            <p id="export-pdf-dialog-path-error" className="plot-dialog__notice" role="alert">
              {t('exportpdf_dialog.path_invalid')}
            </p>
          ) : null}
          {error !== null ? (
            <p id="export-pdf-dialog-error" className="plot-dialog__notice" role="alert">{error}</p>
          ) : null}
          {submittedPath !== null ? (
            <p id="export-pdf-dialog-status" className="plot-dialog__notice" role="status">
              {t('exportpdf_dialog.submitted', { path: submittedPath })}
            </p>
          ) : null}
          {statusError !== null ? (
            <p id="export-pdf-dialog-status-error" className="plot-dialog__notice" role="alert">{statusError}</p>
          ) : null}
          <div className="plot-dialog__footer">
            <Button type="button" variant="ghost" size="xs" disabled={busy} onClick={requestClose}>
              {t('tool.cancel')}
            </Button>
            <Button type="submit" variant="solid" size="xs" disabled={!canExport}>
              {t('exportpdf_dialog.export_action')}
            </Button>
          </div>
        </form>
      </div>
    </div>,
    document.body,
  );
}
