// Confirmation dialog for the real XREF Detach action, shared by the References
// panel and the classic external-references panel.
//
// It shows the cascade the host performs (inserted instances, the xref block
// definition and the layer used only by this reference; shared layers stay) and
// the exact `-XREF DETACH "<name>"` line that will be submitted. While the
// command is in flight it waits; on success the host row is gone and the panel
// list is already re-read, on failure the host's own words are shown verbatim
// and the row stays in the list.
import React, { useRef } from 'react';
import { createPortal } from 'react-dom';
import { Icon } from '../icons.tsx';
import { IconButton } from '../components/primitives.tsx';
import { useI18n } from '../context.ts';
import { useConfirmDialogFocus } from '../components/confirm-focus.ts';
import type { DetachFailure } from './xref-detach.ts';
import type { XrefDetachPhase } from './use-xref-detach.ts';
import './xref-detach.css';

export interface XrefDetachDialogProps {
  readonly name: string;
  readonly phase: XrefDetachPhase;
  readonly failure: DetachFailure | null;
  readonly command: string | null;
  readonly pending: boolean;
  readonly onConfirm: () => void;
  readonly onClose: () => void;
}

export function XrefDetachDialog({
  name,
  phase,
  failure,
  command,
  pending,
  onConfirm,
  onClose,
}: XrefDetachDialogProps) {
  const { t } = useI18n();
  const dialogRef = useRef<HTMLDivElement | null>(null);
  const safeRef = useRef<HTMLButtonElement | null>(null);
  useConfirmDialogFocus({ dialog: dialogRef, initial: safeRef }, onClose);
  const submitting = phase === 'submitting';
  const failed = phase === 'failed';
  const succeeded = phase === 'succeeded';
  const confirmLabel = submitting
    ? t('references.detach.submitting_button')
    : failed
      ? t('references.detach.retry')
      : t('references.detach.confirm_button');
  const safeLabel = succeeded || submitting
    ? t('references.detach.close')
    : t('references.detach.cancel');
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
        aria-labelledby="xref-detach-heading"
        aria-describedby="xref-detach-message"
        tabIndex={-1}
      >
        <header className="xref-detach__head">
          <h2 id="xref-detach-heading">
            <Icon name="reference" size={14} />
            {t('references.detach.title')}
          </h2>
          <IconButton icon="close" size="xs" label={t('resources.close')} onClick={onClose} />
        </header>
        <div className="xref-detach__body">
          <p id="xref-detach-message" className="xref-detach__note">
            {t('references.detach.confirm', { name })}
          </p>
          {command === null ? null : (
            <p className="xref-detach__command">
              <span>{t('references.detach.command_label')}</span>
              <code>{command}</code>
            </p>
          )}
          {submitting ? (
            <p className="xref-detach__status" role="status">
              {t('references.detach.submitting', { name })}
            </p>
          ) : null}
          {failed && failure !== null ? (
            <p className="xref-detach__error" role="alert">
              {failure.kind === 'host' ? failure.detail : t(failure.key, failure.params)}
            </p>
          ) : null}
          {succeeded ? (
            <p className="xref-detach__status" role="status">
              {t('references.detach.success', { name })}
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
