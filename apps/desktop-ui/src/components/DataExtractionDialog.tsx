// Data Extraction dialog (bare `DATAEXTRACTION`).
//
// Real: the destination path field, the explanation of the exported wide table
// (fixed `EntityId`/`Block`/`Layer` columns plus one column per attribute tag,
// RFC 4180, UTF-8 without BOM, drawing untouched) and the `Export` button. The
// button assembles the typed `DATAEXTRACTION <path.csv>` line and submits it
// through the one command funnel (`shell.submitCommand`); the host owns the
// write and every refusal. The result area shows the host's own failure
// sentence (a fresh `cad_status.error`) or the accepted export line.
//
// Pending (visible note, never fabricated): DXE/BLK/DFX template files, the
// extraction wizard, non-block object extraction and an in-drawing extraction
// table.
import React, { useCallback, useRef, useState } from 'react';
import { createPortal } from 'react-dom';
import { Icon } from '../icons.tsx';
import { Button, IconButton } from './primitives.tsx';
import { useI18n, useShell } from '../context.ts';
import { useConfirmDialogFocus } from './confirm-focus.ts';
import {
  dataExtractionCommand,
  dataExtractionPath,
  dataExtractionReady,
} from '../data-extraction/data-extraction.ts';
import './data-extraction-dialog.css';

export interface DataExtractionDialogProps {
  readonly onClose: () => void;
}

function reasonText(error: unknown): string {
  return error instanceof Error ? error.message : String(error ?? '');
}

function statusError(status: { readonly error?: unknown } | null | undefined): string | null {
  return typeof status?.error === 'string' && status.error.length > 0 ? status.error : null;
}

function sleep(ms: number): Promise<void> {
  return new Promise(resolve => { setTimeout(resolve, ms); });
}

export function DataExtractionDialog({ onClose }: DataExtractionDialogProps) {
  const { t } = useI18n();
  const shell = useShell();
  const dialogRef = useRef<HTMLDivElement | null>(null);
  const initialRef = useRef<HTMLButtonElement | null>(null);
  const [path, setPath] = useState('');
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [success, setSuccess] = useState<string | null>(null);
  // The latest status object, not its error string: a fresh host push is the
  // completion signal, and re-using the same refusal sentence after a retry is
  // still a fresh error (the old string comparison called it a success).
  const statusRef = useRef(shell.status);
  statusRef.current = shell.status;

  const loading = shell.status?.loading === true;
  const documentOpen = shell.documentOpen && !loading;
  const command = dataExtractionCommand(path);
  const admitted = command !== null && shell.canCommand(command);
  const shellBusy = busy || shell.pending;
  const canExport = dataExtractionReady({
    path,
    documentOpen,
    commandAdmitted: admitted,
  }) && !shellBusy;
  const pathInvalid = path.trim() !== '' && command === null;
  const pathErrorText = t('data_extraction.error.path');
  const exportTitle = loading
    ? t('plot_dialog.loading')
    : !documentOpen
      ? t('data_extraction.no_document')
      : command === null
        ? pathErrorText
        : shellBusy
          ? t('linux.busy')
          : !admitted
            ? t('data_extraction.error.not_admitted')
            : undefined;
  const describedBy = [
    !documentOpen ? 'data-extraction-no-document' : null,
    pathInvalid ? 'data-extraction-path-error' : null,
    error !== null ? 'data-extraction-error' : null,
    success !== null ? 'data-extraction-success' : null,
  ].filter(Boolean).join(' ');

  // The local export owns the dialog until it settles: Escape, the backdrop and
  // the close buttons stand down while a submit is in flight so a dismissed
  // dialog can never hide a refusal.
  const requestClose = useCallback(() => {
    if (busy) return;
    onClose();
  }, [busy, onClose]);

  useConfirmDialogFocus({ dialog: dialogRef, initial: initialRef }, requestClose);

  async function runExport(): Promise<void> {
    if (busy || shell.pending || command === null) return;
    setError(null);
    setSuccess(null);
    if (!documentOpen) {
      setError(t(loading ? 'plot_dialog.loading' : 'data_extraction.no_document'));
      return;
    }
    if (!shell.canCommand(command)) {
      setError(t('data_extraction.error.not_admitted'));
      return;
    }
    const statusBefore = statusRef.current;
    setBusy(true);
    try {
      await shell.submitCommand(command);
      // The host grades the command through a fresh `cad_status` push. A new
      // status object is the completion evidence; its `error` is the host's own
      // refusal sentence, and a cleared error (a success push) is acceptance of
      // the export, not a claim that a slow filesystem finished.
      let hostReason: string | null = null;
      for (let attempt = 0; attempt < 10; attempt += 1) {
        await sleep(40);
        const current = statusRef.current;
        if (current === statusBefore) continue;
        hostReason = statusError(current);
        break;
      }
      if (hostReason !== null) {
        setError(t('data_extraction.error.failed', { reason: hostReason }));
        return;
      }
      const target = dataExtractionPath(path) ?? path.trim();
      setSuccess(t('data_extraction.success', { path: target }));
    } catch (reason) {
      setError(t('data_extraction.error.failed', { reason: reasonText(reason) }));
    } finally {
      setBusy(false);
    }
  }

  return createPortal(
    <div
      className="data-extraction-dialog__backdrop"
      onPointerDown={event => { if (event.target === event.currentTarget) requestClose(); }}
    >
      <div
        ref={dialogRef}
        className="data-extraction-dialog"
        role="dialog"
        aria-modal="true"
        aria-labelledby="data-extraction-dialog-heading"
        aria-describedby={describedBy.length > 0 ? describedBy : undefined}
        aria-busy={shellBusy || undefined}
        data-testid="data-extraction-dialog"
        tabIndex={-1}
      >
        <header className="data-extraction-dialog__head">
          <h2 id="data-extraction-dialog-heading" title={t('data_extraction.title')}>
            <Icon name="table" size={15} />
            {t('data_extraction.title')}
          </h2>
          <IconButton
            icon="close"
            size="xs"
            label={t('data_extraction.close')}
            title={busy ? t('linux.busy') : t('data_extraction.close')}
            disabled={busy}
            onClick={requestClose}
          />
        </header>
        <div data-testid="data-extraction-body" className="data-extraction-dialog__body">
          <p className="data-extraction-dialog__text">{t('data_extraction.description')}</p>
          <p className="data-extraction-dialog__pending" data-pending="true">
            {t('data_extraction.pending')}
          </p>
          {!documentOpen ? (
            <p id="data-extraction-no-document" className="data-extraction-dialog__text" role="status">
              {t(loading ? 'plot_dialog.loading' : 'data_extraction.no_document')}
            </p>
          ) : null}
          <div className="data-extraction-dialog__row">
            <label className="data-extraction-dialog__label" htmlFor="data-extraction-path">
              {t('data_extraction.field.path')}
            </label>
            <input
              id="data-extraction-path"
              className="data-extraction-dialog__control"
              type="text"
              value={path}
              disabled={shellBusy}
              placeholder={t('data_extraction.field.placeholder')}
              title={path.trim() !== '' ? path.trim() : undefined}
              aria-invalid={pathInvalid}
              aria-describedby={pathInvalid
                ? 'data-extraction-path-hint data-extraction-path-error'
                : 'data-extraction-path-hint'}
              autoComplete="off"
              spellCheck={false}
              onChange={event => { setPath(event.currentTarget.value); setError(null); setSuccess(null); }}
              onKeyDown={event => {
                if (event.key !== 'Enter' || event.nativeEvent.isComposing
                  || event.keyCode === 229 || event.repeat) return;
                if (!canExport) return;
                event.preventDefault();
                void runExport();
              }}
            />
          </div>
          <p id="data-extraction-path-hint" className="data-extraction-dialog__text">
            {t('data_extraction.field.hint')}
          </p>
          {pathInvalid ? (
            <p
              id="data-extraction-path-error"
              className="data-extraction-dialog__error"
              role="alert"
              title={pathErrorText}
            >
              {pathErrorText}
            </p>
          ) : null}
          {shellBusy ? (
            <p className="data-extraction-dialog__busy" role="status" data-testid="data-extraction-busy">
              {t('layers.states.busy')}
            </p>
          ) : null}
          {error !== null ? (
            <p
              id="data-extraction-error"
              className="data-extraction-dialog__error"
              role="alert"
              title={error}
              data-testid="data-extraction-error"
            >
              {error}
            </p>
          ) : null}
          {success !== null ? (
            <p
              id="data-extraction-success"
              className="data-extraction-dialog__success"
              role="status"
              title={success}
              data-testid="data-extraction-success"
            >
              {success}
            </p>
          ) : null}
        </div>
        <footer className="data-extraction-dialog__foot">
          <Button
            variant="solid"
            disabled={!canExport}
            title={exportTitle}
            aria-busy={busy || undefined}
            onClick={() => { void runExport(); }}
          >
            {t('data_extraction.export')}
          </Button>
          <Button
            ref={initialRef}
            variant="ghost"
            disabled={busy}
            title={busy ? t('linux.busy') : t('data_extraction.close')}
            onClick={requestClose}
          >
            {t('data_extraction.close')}
          </Button>
        </footer>
      </div>
    </div>,
    document.body,
  );
}
