// Publish Sheets dialog (bare `PUBLISH`).
//
// The layout follows the official Publish Sheets surface: the sheet list is the
// host's real `cad_status.layouts` (paper-space layouts only; the reserved
// model row is never a sheet), each row is checkable, the checked rows keep the
// publish order (the PDF page order) and can be moved with the two arrow
// buttons, and Select all / Clear set the list. The footer carries the one
// `.pdf` destination path and the Publish button. Publish submits the same
// typed `PUBLISH PDF <path.pdf> [layout...]` line as the command line through
// the one command funnel, so admission, domain gating, the host renderer, the
// atomic named-file write and every refusal (`publish.*`,
// `unsupported-runtime: publish`) behave identically. The dialog never touches
// the filesystem and never fakes a result: a host refusal is shown verbatim.
import React, { useMemo, useRef, useState } from 'react';
import { createPortal } from 'react-dom';
import { Icon } from '../icons.tsx';
import { Button, IconButton } from './primitives.tsx';
import { useI18n, useShell } from '../context.ts';
import { useConfirmDialogFocus } from './confirm-focus.ts';
import {
  movePublishSelection,
  publishCommand,
  publishDefaultSelection,
  publishLayoutsOf,
  publishPathValid,
  publishSheetRows,
  togglePublishSelection,
} from '../cad/publish-dialog.ts';
import './plot-dialog.css';
import './publish-dialog.css';

export interface PublishDialogProps {
  readonly onClose: () => void;
}

function reasonText(error: unknown): string {
  return error instanceof Error ? error.message : String(error ?? '');
}

export function PublishDialog({ onClose }: PublishDialogProps) {
  const { t } = useI18n();
  const shell = useShell();
  const dialogRef = useRef<HTMLDivElement | null>(null);
  const initialRef = useRef<HTMLInputElement | null>(null);
  const [pathDraft, setPathDraft] = useState('');
  const [chosen, setChosen] = useState<readonly number[] | null>(null);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [submitted, setSubmitted] = useState<{ path: string; count: number } | null>(null);

  useConfirmDialogFocus({ dialog: dialogRef, initial: initialRef }, onClose);

  const rows = useMemo(() => publishLayoutsOf(shell.status), [shell.status?.layouts]);
  // Until the user changes it the selection follows the host's list (all
  // sheets, status order); a later status update then adds a new sheet instead
  // of leaving the dialog on a stale snapshot.
  const selected = chosen ?? publishDefaultSelection(rows);
  const effectiveSelected = selected.filter(id => rows.some(row => row.id === id));
  const sheetRows = publishSheetRows(rows, effectiveSelected);
  const line = publishCommand(pathDraft, rows, effectiveSelected);
  const shellBusy = busy || shell.pending;
  const statusError = submitted !== null
    && typeof shell.status?.error === 'string'
    && shell.status.error.length > 0
    ? shell.status.error
    : null;
  const allSelected = rows.length > 0 && effectiveSelected.length === rows.length;
  const canPublish = line !== null && !shellBusy && rows.length > 0;

  function resetFeedback(): void {
    setError(null);
    setSubmitted(null);
  }

  function resetFeedbackAnd(next: readonly number[]): void {
    resetFeedback();
    setChosen(next);
  }

  async function runPublish(): Promise<void> {
    if (line === null || shellBusy) return;
    if (!shell.canCommand(line)) {
      setError(t('publish_dialog.unavailable'));
      return;
    }
    setBusy(true);
    setError(null);
    setSubmitted(null);
    try {
      await shell.submitCommand(line);
      setSubmitted({ path: pathDraft.trim(), count: effectiveSelected.length });
    } catch (reason) {
      setError(t('publish_dialog.failed', { reason: reasonText(reason) }));
    } finally {
      setBusy(false);
    }
  }

  return createPortal(
    <div
      className="plot-dialog__backdrop"
      onPointerDown={event => { if (event.target === event.currentTarget) onClose(); }}
    >
      <div
        ref={dialogRef}
        className="plot-dialog publish-dialog"
        role="dialog"
        aria-modal="true"
        aria-labelledby="publish-dialog-heading"
        data-testid="publish-dialog"
        tabIndex={-1}
      >
        <header className="plot-dialog__head">
          <h2 id="publish-dialog-heading">
            <Icon name="printer" size={15} />
            {t('publish_dialog.title')}
          </h2>
          <IconButton
            icon="close"
            size="xs"
            label={t('publish_dialog.close')}
            onClick={onClose}
          />
        </header>
        <form
          className="plot-dialog__body"
          onSubmit={event => {
            event.preventDefault();
            void runPublish();
          }}
        >
          <p className="plot-dialog__pending" role="note">
            {t('publish_dialog.note')}
          </p>
          <div className="publish-dialog__sheets-head">
            <span className="plot-dialog__label">{t('publish_dialog.sheets_label')}</span>
            <p className="plot-dialog__notice" role="note">
              {t('publish_dialog.selected_count', {
                count: effectiveSelected.length,
                total: rows.length,
              })}
            </p>
            <Button
              type="button"
              variant="ghost"
              size="xs"
              disabled={rows.length === 0 || allSelected || shellBusy}
              onClick={() => resetFeedbackAnd(publishDefaultSelection(rows))}
            >
              {t('publish_dialog.select_all')}
            </Button>
            <Button
              type="button"
              variant="ghost"
              size="xs"
              disabled={effectiveSelected.length === 0 || shellBusy}
              onClick={() => resetFeedbackAnd([])}
            >
              {t('publish_dialog.clear_all')}
            </Button>
          </div>
          {rows.length === 0 ? (
            <p className="plot-dialog__notice" role="note">
              {t('publish_dialog.no_sheets')}
            </p>
          ) : (
            <ul className="publish-dialog__list" data-testid="publish-sheets">
              {sheetRows.map(row => (
                <li key={row.id} className="publish-dialog__sheet">
                  <label className="publish-dialog__sheet-main">
                    <input
                      type="checkbox"
                      checked={row.checked}
                      disabled={shellBusy}
                      onChange={() => resetFeedbackAnd(
                        togglePublishSelection(effectiveSelected, row.id),
                      )}
                    />
                    <span className="publish-dialog__order">
                      {row.order !== null ? row.order : ''}
                    </span>
                    <span className="publish-dialog__name">{row.name}</span>
                    <span className="publish-dialog__meta">
                      {row.paperName !== null
                        ? row.paperName
                        : t('publish_dialog.no_paper')}
                      {' · '}
                      {t('publish_dialog.viewports', { count: row.viewportCount })}
                    </span>
                  </label>
                  {row.checked ? (
                    <span className="publish-dialog__moves">
                      <IconButton
                        icon="chevronUp"
                        size="xs"
                        label={t('publish_dialog.move_up', { name: row.name })}
                        disabled={shellBusy || row.order === 1}
                        onClick={() => resetFeedbackAnd(
                          movePublishSelection(effectiveSelected, row.id, -1),
                        )}
                      />
                      <IconButton
                        icon="chevronDown"
                        size="xs"
                        label={t('publish_dialog.move_down', { name: row.name })}
                        disabled={shellBusy || row.order === effectiveSelected.length}
                        onClick={() => resetFeedbackAnd(
                          movePublishSelection(effectiveSelected, row.id, 1),
                        )}
                      />
                    </span>
                  ) : null}
                </li>
              ))}
            </ul>
          )}
          {rows.length > 0 && effectiveSelected.length === 0 ? (
            <p className="plot-dialog__notice" role="note">
              {t('publish_dialog.selection_empty')}
            </p>
          ) : null}
          <label className="plot-dialog__label" htmlFor="publish-dialog-path">
            {t('publish_dialog.path_label')}
          </label>
          <input
            ref={initialRef}
            id="publish-dialog-path"
            className="plot-dialog__control"
            type="text"
            value={pathDraft}
            placeholder={t('publish_dialog.path_placeholder')}
            autoComplete="off"
            spellCheck={false}
            disabled={shellBusy}
            aria-invalid={pathDraft.trim() !== '' && !publishPathValid(pathDraft)}
            onChange={event => {
              resetFeedback();
              setPathDraft(event.target.value);
            }}
          />
          {error !== null ? (
            <p className="plot-dialog__notice" role="alert">{error}</p>
          ) : null}
          {statusError !== null ? (
            <p className="plot-dialog__notice" role="alert" data-testid="publish-host-error">
              {statusError}
            </p>
          ) : submitted !== null ? (
            <p className="plot-dialog__notice" role="status">
              {t('publish_dialog.submitted', {
                path: submitted.path,
                count: submitted.count,
              })}
            </p>
          ) : null}
          <div className="plot-dialog__footer">
            <Button type="button" variant="ghost" size="xs" onClick={onClose}>
              {t('tool.cancel')}
            </Button>
            <Button type="submit" variant="solid" size="xs" disabled={!canPublish}>
              {t('publish_dialog.publish_action')}
            </Button>
          </div>
        </form>
      </div>
    </div>,
    document.body,
  );
}
