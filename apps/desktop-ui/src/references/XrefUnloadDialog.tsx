// Confirmation dialog for the real XREF Unload action, shared by the References
// panel and the classic external-references panel.
//
// It explains what the host keeps (the external-reference row, its block
// definitions and its layers) and that the inserted instances are hidden by
// marking the reference unloaded, with undo restoring the previous status and
// display. It also shows the exact `-XREF UNLOAD "<name>"` line that will be
// submitted. While the command is in flight it waits; on success the host row
// stays in the list with status `unloaded`, on failure the host's own words are
// shown verbatim and the row stays where the host left it.
import React, { useRef } from 'react';
import { createPortal } from 'react-dom';
import { Icon } from '../icons.tsx';
import { IconButton } from '../components/primitives.tsx';
import { useI18n } from '../context.ts';
import { useConfirmDialogFocus } from '../components/confirm-focus.ts';
import type { UnloadFailure } from './xref-unload.ts';
import type { XrefUnloadPhase } from './use-xref-unload.ts';
import './xref-detach.css';

export interface XrefUnloadDialogProps {
  readonly name: string;
  readonly phase: XrefUnloadPhase;
  readonly failure: UnloadFailure | null;
  readonly command: string | null;
  readonly pending: boolean;
  readonly onConfirm: () => void;
  readonly onClose: () => void;
}

export function XrefUnloadDialog({
  name,
  phase,
  failure,
  command,
  pending,
  onConfirm,
  onClose,
}: XrefUnloadDialogProps) {
  const { t } = useI18n();
  const dialogRef = useRef<HTMLDivElement | null>(null);
  const safeRef = useRef<HTMLButtonElement | null>(null);
  useConfirmDialogFocus({ dialog: dialogRef, initial: safeRef }, onClose);
  const submitting = phase === 'submitting';
  const failed = phase === 'failed';
  const succeeded = phase === 'succeeded';
  const confirmLabel = submitting
    ? t('references.unload.submitting_button')
    : failed
      ? t('references.unload.retry')
      : t('references.unload.confirm_button');
  const safeLabel = succeeded || submitting
    ? t('references.unload.close')
    : t('references.unload.cancel');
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
        aria-labelledby="xref-unload-heading"
        aria-describedby="xref-unload-message"
        tabIndex={-1}
      >
        <header className="xref-detach__head">
          <h2 id="xref-unload-heading">
            <Icon name="reference" size={14} />
            {t('references.unload.title')}
          </h2>
          <IconButton icon="close" size="xs" label={t('resources.close')} onClick={onClose} />
        </header>
        <div className="xref-detach__body">
          <p id="xref-unload-message" className="xref-detach__note">
            {t('references.unload.confirm', { name })}
          </p>
          {command === null ? null : (
            <p className="xref-detach__command">
              <span>{t('references.unload.command_label')}</span>
              <code>{command}</code>
            </p>
          )}
          {submitting ? (
            <p className="xref-detach__status" role="status">
              {t('references.unload.submitting', { name })}
            </p>
          ) : null}
          {failed && failure !== null ? (
            <p className="xref-detach__error" role="alert">
              {failure.kind === 'host' ? failure.detail : t(failure.key, failure.params)}
            </p>
          ) : null}
          {succeeded ? (
            <p className="xref-detach__status" role="status">
              {t('references.unload.success', { name })}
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
