// Confirmation dialog for the real XREF Reload action, shared by the References
// panel and the classic external-references panel.
//
// It explains what the host does: re-read the saved source file, replace this
// reference's content with the latest saved version, roll the whole reload back
// on any error (the current content stays unchanged) and restore the previous
// content on undo. It also shows the exact `-XREF RELOAD "<name>"` line that
// will be submitted. While the command is in flight it waits; on success the
// host row stays in the list with status `loaded` (refreshed from the host), on
// failure the host's own words are shown verbatim and the row stays where the
// host left it.
import React, { useRef } from 'react';
import { createPortal } from 'react-dom';
import { Icon } from '../icons.tsx';
import { IconButton } from '../components/primitives.tsx';
import { useI18n } from '../context.ts';
import { useConfirmDialogFocus } from '../components/confirm-focus.ts';
import type { ReloadFailure } from './xref-reload.ts';
import type { XrefReloadPhase } from './use-xref-reload.ts';
import './xref-detach.css';

export interface XrefReloadDialogProps {
  readonly name: string;
  readonly phase: XrefReloadPhase;
  readonly failure: ReloadFailure | null;
  readonly command: string | null;
  readonly pending: boolean;
  readonly onConfirm: () => void;
  readonly onClose: () => void;
}

export function XrefReloadDialog({
  name,
  phase,
  failure,
  command,
  pending,
  onConfirm,
  onClose,
}: XrefReloadDialogProps) {
  const { t } = useI18n();
  const dialogRef = useRef<HTMLDivElement | null>(null);
  const safeRef = useRef<HTMLButtonElement | null>(null);
  useConfirmDialogFocus({ dialog: dialogRef, initial: safeRef }, onClose);
  const submitting = phase === 'submitting';
  const failed = phase === 'failed';
  const succeeded = phase === 'succeeded';
  const confirmLabel = submitting
    ? t('references.reload.submitting_button')
    : failed
      ? t('references.reload.retry')
      : t('references.reload.confirm_button');
  const safeLabel = succeeded || submitting
    ? t('references.reload.close')
    : t('references.reload.cancel');
  return createPortal(
    <div
      className="xref-detach__backdrop"
      onPointerDown={event => { if (event.target === event.currentTarget) onClose(); }}
    >
      <div
        ref={dialogRef}
        className="xref-detach"
        role="alertdialog"
        aria-modal="true"
        aria-labelledby="xref-reload-heading"
        aria-describedby="xref-reload-message"
        tabIndex={-1}
      >
        <header className="xref-detach__head">
          <h2 id="xref-reload-heading">
            <Icon name="reference" size={14} />
            {t('references.reload.title')}
          </h2>
          <IconButton icon="close" size="xs" label={t('resources.close')} onClick={onClose} />
        </header>
        <div className="xref-detach__body">
          <p id="xref-reload-message" className="xref-detach__note">
            {t('references.reload.confirm', { name })}
          </p>
          {command === null ? null : (
            <p className="xref-detach__command">
              <span>{t('references.reload.command_label')}</span>
              <code>{command}</code>
            </p>
          )}
          {submitting ? (
            <p className="xref-detach__status" role="status">
              {t('references.reload.submitting', { name })}
            </p>
          ) : null}
          {failed && failure !== null ? (
            <p className="xref-detach__error" role="alert">
              {failure.kind === 'host' ? failure.detail : t(failure.key, failure.params)}
            </p>
          ) : null}
          {succeeded ? (
            <p className="xref-detach__status" role="status">
              {t('references.reload.success', { name })}
            </p>
          ) : null}
        </div>
        <footer className="xref-detach__foot">
          {!succeeded ? (
            <button
              type="button"
              className="xref-detach__confirm"
              disabled={submitting || pending}
              onClick={onConfirm}
            >
              {confirmLabel}
            </button>
          ) : null}
          <button
            ref={safeRef}
            type="button"
            className="xref-detach__cancel"
            onClick={onClose}
          >
            {safeLabel}
          </button>
        </footer>
      </div>
    </div>,
    document.body,
  );
}
