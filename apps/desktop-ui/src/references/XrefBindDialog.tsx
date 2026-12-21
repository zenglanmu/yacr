// Confirmation dialog for the real XREF Bind/Insert action, shared by the
// References panel and the classic external-references panel.
//
// The layout follows the official Bind Xrefs dialog: a Bind Type group with
// Bind and Insert both selectable, and OK / Cancel on the right with no Help
// button. Bind renames the reference's namespaced blocks and xref-dependent
// layers to local names; Insert keeps the xref namespace (blocks keep their
// `<prefix>$0$` names, layers become `<prefix>$0$` names rather than a
// prefixless local name). Both remove the external-reference row, keep its
// entities and placement, add a `_<n>` suffix on a name collision, and stay
// undoable. The dialog previews the exact `-XREF BIND "<name>"` or
// `-XREF INSERT "<name>"` line that will be submitted for the selected type.
// While the command is in flight it waits; on success the host row is gone and
// the panel list is already re-read, on failure the host's own words are shown
// verbatim and the row stays in the list.
import React, { useRef } from 'react';
import { createPortal } from 'react-dom';
import { Icon } from '../icons.tsx';
import { IconButton } from '../components/primitives.tsx';
import { useI18n } from '../context.ts';
import { useConfirmDialogFocus } from '../components/confirm-focus.ts';
import type { BindFailure, XrefBindType } from './xref-bind.ts';
import type { XrefBindPhase } from './use-xref-bind.ts';
import './xref-detach.css';

export interface XrefBindDialogProps {
  readonly name: string;
  readonly bindType: XrefBindType;
  readonly phase: XrefBindPhase;
  readonly failure: BindFailure | null;
  readonly command: string | null;
  readonly pending: boolean;
  readonly onTypeChange: (type: XrefBindType) => void;
  readonly onConfirm: () => void;
  readonly onClose: () => void;
}

export function XrefBindDialog({
  name,
  bindType,
  phase,
  failure,
  command,
  pending,
  onTypeChange,
  onConfirm,
  onClose,
}: XrefBindDialogProps) {
  const { t } = useI18n();
  const dialogRef = useRef<HTMLDivElement | null>(null);
  const safeRef = useRef<HTMLButtonElement | null>(null);
  useConfirmDialogFocus({ dialog: dialogRef, initial: safeRef }, onClose);
  const submitting = phase === 'submitting';
  const failed = phase === 'failed';
  const succeeded = phase === 'succeeded';
  const isInsert = bindType === 'insert';
  const typeDisabled = submitting || succeeded;
  const confirmLabel = submitting
    ? t(isInsert ? 'references.bind.submitting_button_insert' : 'references.bind.submitting_button')
    : failed
      ? t('references.bind.retry')
      : t('references.bind.ok');
  const safeLabel = succeeded || submitting
    ? t('references.bind.close')
    : t('references.bind.cancel');
  return createPortal(
    <div
      className="xref-detach__backdrop"
      onPointerDown={event => { if (event.target === event.currentTarget) onClose(); }}
    >
      <div
        ref={dialogRef}
        className="xref-detach xref-bind"
        role="alertdialog"
        aria-modal="true"
        aria-labelledby="xref-bind-heading"
        aria-describedby="xref-bind-message"
        tabIndex={-1}
      >
        <header className="xref-detach__head">
          <h2 id="xref-bind-heading">
            <Icon name="reference" size={14} />
            {t('references.bind.title')}
          </h2>
          <IconButton icon="close" size="xs" label={t('resources.close')} onClick={onClose} />
        </header>
        <div className="xref-detach__body xref-bind__body">
          <p id="xref-bind-message" className="xref-detach__note">
            {t(isInsert ? 'references.bind.confirm_insert' : 'references.bind.confirm', { name })}
          </p>
          <div className="xref-bind__row">
            <fieldset className="xref-attach__group xref-bind__type">
              <legend>{t('references.bind.type_group')}</legend>
              <label className="xref-bind__radio">
                <input
                  type="radio"
                  name="xref-bind-type"
                  checked={bindType === 'bind'}
                  disabled={typeDisabled}
                  onChange={() => onTypeChange('bind')}
                />
                {t('references.bind.type_bind')}
              </label>
              <label className="xref-bind__radio">
                <input
                  type="radio"
                  name="xref-bind-type"
                  checked={bindType === 'insert'}
                  disabled={typeDisabled}
                  onChange={() => onTypeChange('insert')}
                />
                {t('references.bind.type_insert')}
              </label>
            </fieldset>
            <div className="xref-bind__buttons">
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
            </div>
          </div>
          {command === null ? null : (
            <p className="xref-detach__command">
              <span>{t('references.bind.command_label')}</span>
              <code>{command}</code>
            </p>
          )}
          {submitting ? (
            <p className="xref-detach__status" role="status">
              {t(isInsert ? 'references.bind.submitting_insert' : 'references.bind.submitting', { name })}
            </p>
          ) : null}
          {failed && failure !== null ? (
            <p className="xref-detach__error" role="alert">
              {failure.kind === 'host' ? failure.detail : t(failure.key, failure.params)}
            </p>
          ) : null}
          {succeeded ? (
            <p className="xref-detach__status" role="status">
              {t(isInsert ? 'references.bind.success_insert' : 'references.bind.success', { name })}
            </p>
          ) : null}
        </div>
      </div>
    </div>,
    document.body,
  );
}
