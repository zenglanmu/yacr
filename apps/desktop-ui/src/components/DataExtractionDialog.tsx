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
import React, { useRef, useState } from 'react';
import { createPortal } from 'react-dom';
import { Icon } from '../icons.tsx';
import { Button, IconButton } from './primitives.tsx';
import { useI18n, useShell } from '../context.ts';
import { useConfirmDialogFocus } from './confirm-focus.ts';
import {
  dataExtractionCommand,
  dataExtractionReady,
} from '../data-extraction/data-extraction.ts';
import './data-extraction-dialog.css';

export interface DataExtractionDialogProps {
  readonly onClose: () => void;
}

function reasonText(error: unknown): string {
  return error instanceof Error ? error.message : String(error ?? '');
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
  const statusErrorRef = useRef<string | null>(null);
  statusErrorRef.current = typeof shell.status?.error === 'string' && shell.status.error.length > 0
    ? shell.status.error
    : statusErrorRef.current;

  useConfirmDialogFocus({ dialog: dialogRef, initial: initialRef }, onClose);

  const documentOpen = shell.documentLabel !== null;
  const command = dataExtractionCommand(path);
  const admitted = command !== null && shell.canCommand(command);
  const shellBusy = busy || shell.pending;
  const canExport = dataExtractionReady({
    path,
    documentOpen,
    commandAdmitted: admitted,
  }) && !shellBusy;
  const pathInvalid = path.trim() !== '' && command === null;
  const exportTitle = !documentOpen
    ? t('data_extraction.no_document')
    : pathInvalid
      ? t('data_extraction.error.path')
      : command !== null && !admitted
        ? t('data_extraction.error.not_admitted')
        : shellBusy
          ? t('linux.busy')
          : undefined;

  async function runExport(): Promise<void> {
    if (busy || command === null) return;
    setError(null);
    setSuccess(null);
    if (!documentOpen) {
      setError(t('data_extraction.no_document'));
      return;
    }
    if (!shell.canCommand(command)) {
      setError(t('data_extraction.error.not_admitted'));
      return;
    }
    const errorBefore = statusErrorRef.current;
    setBusy(true);
    try {
      await shell.submitCommand(command);
      // The host grades the command through `cad_status.error`; wait briefly
      // for the push status so a fresh refusal is shown in the host's own words.
      let hostReason: string | null = null;
      for (let attempt = 0; attempt < 10; attempt += 1) {
        await sleep(40);
        const current = statusErrorRef.current;
        if (current !== null && current !== errorBefore) {
          hostReason = current;
          break;
        }
      }
      if (hostReason !== null) {
        setError(t('data_extraction.error.failed', { reason: hostReason }));
        return;
      }
      setSuccess(t('data_extraction.success', { path: path.trim() }));
    } catch (reason) {
      setError(t('data_extraction.error.failed', { reason: reasonText(reason) }));
    } finally {
      setBusy(false);
    }
  }

  return createPortal(
    <div
      className="data-extraction-dialog__backdrop"
      onPointerDown={event => { if (event.target === event.currentTarget) onClose(); }}
    >
      <div
        ref={dialogRef}
        className="data-extraction-dialog"
        role="dialog"
        aria-modal="true"
        aria-labelledby="data-extraction-dialog-heading"
        data-testid="data-extraction-dialog"
        tabIndex={-1}
      >
        <header className="data-extraction-dialog__head">
          <h2 id="data-extraction-dialog-heading">
            <Icon name="table" size={15} />
            {t('data_extraction.title')}
          </h2>
          <IconButton
            icon="close"
            size="xs"
            label={t('data_extraction.close')}
            onClick={onClose}
          />
        </header>
        <div data-testid="data-extraction-body" className="data-extraction-dialog__body">
          <p className="data-extraction-dialog__text">{t('data_extraction.description')}</p>
          <p className="data-extraction-dialog__pending" data-pending="true">
            {t('data_extraction.pending')}
          </p>
          {!documentOpen ? (
            <p className="data-extraction-dialog__text" role="status">
              {t('data_extraction.no_document')}
            </p>
          ) : null}
          <div className="data-extraction-dialog__row">
            <label className="data-extraction-dialog__label" htmlFor="data-extraction-path">
              {t('data_extraction.field.path')}
            </label>
            <input
              id="data-extraction-path"
              className="data-extraction-dialog__control"
              value={path}
              disabled={shellBusy}
              placeholder={t('data_extraction.field.placeholder')}
              aria-invalid={pathInvalid}
              aria-describedby="data-extraction-path-hint"
              onChange={event => { setPath(event.currentTarget.value); setError(null); setSuccess(null); }}
            />
          </div>
          <p id="data-extraction-path-hint" className="data-extraction-dialog__text">
            {t('data_extraction.field.hint')}
          </p>
          {pathInvalid ? (
            <p className="data-extraction-dialog__error" role="alert">
              {t('data_extraction.error.path')}
            </p>
          ) : null}
          {error !== null ? (
            <p className="data-extraction-dialog__error" role="alert" data-testid="data-extraction-error">
              {error}
            </p>
          ) : null}
          {success !== null ? (
            <p className="data-extraction-dialog__success" role="status" data-testid="data-extraction-success">
              {success}
            </p>
          ) : null}
        </div>
        <footer className="data-extraction-dialog__foot">
          <Button
            variant="solid"
            disabled={!canExport}
            title={exportTitle}
            onClick={() => { void runExport(); }}
          >
            {t('data_extraction.export')}
          </Button>
          <Button ref={initialRef} variant="ghost" onClick={onClose}>{t('data_extraction.close')}</Button>
        </footer>
      </div>
    </div>,
    document.body,
  );
}
