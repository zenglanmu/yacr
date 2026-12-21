// Attach dialog for the real XREF Attach action, shared by the References
// panel and the classic external-references panel.
//
// It offers the minimal fields of the attach external-reference form: reference
// name (prefilled from the typed path stem until edited), path, reference type
// (attachment or overlay), one uniform scale, rotation in degrees and the
// insertion point X/Y. The scale hint says per-axis scale is not modeled in
// this build (the host applies one uniform factor to X/Y/Z). The typed fields
// are validated locally (required, finite numbers, quotable name/path) and the
// exact `-XREF ATTACH "<name>" "<path>" ...` line that will be submitted is
// previewed. While the command is in flight it waits; on failure the host's own
// words (or the local catalog key) are shown verbatim and the typed inputs stay
// in place; on success the controller closes and resets the dialog and the
// panel already renders the host's refreshed rows.
import React, { useRef } from 'react';
import { createPortal } from 'react-dom';
import { Icon } from '../icons.tsx';
import { IconButton } from '../components/primitives.tsx';
import { useI18n } from '../context.ts';
import { useConfirmDialogFocus } from '../components/confirm-focus.ts';
import { attachInputRefusals } from './xref-attach.ts';
import type { AttachFailure, AttachInputRefusalKey, XrefAttachInput } from './xref-attach.ts';
import type { XrefAttachPhase } from './use-xref-attach.ts';
import './xref-detach.css';

export interface XrefAttachDialogProps {
  readonly phase: XrefAttachPhase;
  readonly failure: AttachFailure | null;
  readonly command: string | null;
  readonly pending: boolean;
  readonly name: string;
  readonly path: string;
  readonly overlay: boolean;
  readonly scale: string;
  readonly rotation: string;
  readonly insertX: string;
  readonly insertY: string;
  readonly onNameChange: (value: string) => void;
  readonly onPathChange: (value: string) => void;
  readonly onOverlayChange: (value: boolean) => void;
  readonly onScaleChange: (value: string) => void;
  readonly onRotationChange: (value: string) => void;
  readonly onInsertXChange: (value: string) => void;
  readonly onInsertYChange: (value: string) => void;
  readonly onConfirm: () => void;
  readonly onClose: () => void;
}

export function XrefAttachDialog({
  phase,
  failure,
  command,
  pending,
  name,
  path,
  overlay,
  scale,
  rotation,
  insertX,
  insertY,
  onNameChange,
  onPathChange,
  onOverlayChange,
  onScaleChange,
  onRotationChange,
  onInsertXChange,
  onInsertYChange,
  onConfirm,
  onClose,
}: XrefAttachDialogProps) {
  const { t } = useI18n();
  const dialogRef = useRef<HTMLDivElement | null>(null);
  const nameRef = useRef<HTMLInputElement | null>(null);
  const safeRef = useRef<HTMLButtonElement | null>(null);
  useConfirmDialogFocus({ dialog: dialogRef, initial: nameRef }, onClose);
  const submitting = phase === 'submitting';
  const failed = phase === 'failed';
  const input: XrefAttachInput = { name, path, overlay, scale, rotation, insertX, insertY };
  const refusals = attachInputRefusals(input);
  const localFailureKey = failed && failure !== null && failure.kind === 'local'
    ? failure.key
    : null;
  const invalid = (key: AttachInputRefusalKey | null): true | undefined =>
    localFailureKey !== null && key !== null && localFailureKey === key ? true : undefined;
  const confirmLabel = submitting
    ? t('references.attach.submitting_button')
    : failed
      ? t('references.attach.retry')
      : t('references.attach.confirm_button');
  const safeLabel = submitting
    ? t('references.attach.close')
    : t('references.attach.cancel');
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
        aria-labelledby="xref-attach-heading"
        aria-describedby="xref-attach-message"
        tabIndex={-1}
      >
        <header className="xref-detach__head">
          <h2 id="xref-attach-heading">
            <Icon name="reference" size={14} />
            {t('references.attach.title')}
          </h2>
          <IconButton icon="close" size="xs" label={t('resources.close')} onClick={onClose} />
        </header>
        <div className="xref-detach__body">
          <p id="xref-attach-message" className="xref-detach__note">
            {t('references.attach.confirm')}
          </p>
          <label className="xref-detach__field" htmlFor="xref-attach-name">
            <span>{t('references.attach.name_label')}</span>
            <input
              ref={nameRef}
              id="xref-attach-name"
              className="xref-detach__input"
              type="text"
              value={name}
              spellCheck={false}
              autoComplete="off"
              disabled={submitting}
              aria-invalid={invalid(refusals.name)}
              aria-describedby="xref-attach-name-hint"
              onChange={event => onNameChange(event.target.value)}
            />
          </label>
          <p id="xref-attach-name-hint" className="xref-detach__hint">
            {t('references.attach.name_hint')}
          </p>
          <label className="xref-detach__field" htmlFor="xref-attach-path">
            <span>{t('references.attach.path_label')}</span>
            <input
              id="xref-attach-path"
              className="xref-detach__input"
              type="text"
              value={path}
              spellCheck={false}
              autoComplete="off"
              disabled={submitting}
              aria-invalid={invalid(refusals.path)}
              aria-describedby="xref-attach-path-hint"
              onChange={event => onPathChange(event.target.value)}
            />
          </label>
          <p id="xref-attach-path-hint" className="xref-detach__hint">
            {t('references.attach.path_hint')}
          </p>
          <label className="xref-detach__field" htmlFor="xref-attach-type">
            <span>{t('references.attach.type_label')}</span>
            <select
              id="xref-attach-type"
              className="xref-detach__input"
              value={overlay ? 'overlay' : 'attach'}
              disabled={submitting}
              onChange={event => onOverlayChange(event.target.value === 'overlay')}
            >
              <option value="attach">{t('references.attach.type_attachment')}</option>
              <option value="overlay">{t('references.attach.type_overlay')}</option>
            </select>
          </label>
          <label className="xref-detach__field" htmlFor="xref-attach-scale">
            <span>{t('references.attach.scale_label')}</span>
            <input
              id="xref-attach-scale"
              className="xref-detach__input"
              type="text"
              inputMode="decimal"
              value={scale}
              spellCheck={false}
              autoComplete="off"
              disabled={submitting}
              aria-invalid={invalid(refusals.scale)}
              aria-describedby="xref-attach-scale-hint"
              onChange={event => onScaleChange(event.target.value)}
            />
          </label>
          <p id="xref-attach-scale-hint" className="xref-detach__hint">
            {t('references.attach.scale_hint')}
          </p>
          <label className="xref-detach__field" htmlFor="xref-attach-rotation">
            <span>{t('references.attach.rotation_label')}</span>
            <input
              id="xref-attach-rotation"
              className="xref-detach__input"
              type="text"
              inputMode="decimal"
              value={rotation}
              spellCheck={false}
              autoComplete="off"
              disabled={submitting}
              aria-invalid={invalid(refusals.rotation)}
              onChange={event => onRotationChange(event.target.value)}
            />
          </label>
          <div className="xref-detach__field">
            <span>{t('references.attach.insert_label')}</span>
            <div className="xref-detach__insert">
              <label htmlFor="xref-attach-insert-x">
                <span>{t('references.attach.insert_x_label')}</span>
                <input
                  id="xref-attach-insert-x"
                  className="xref-detach__input"
                  type="text"
                  inputMode="decimal"
                  value={insertX}
                  spellCheck={false}
                  autoComplete="off"
                  disabled={submitting}
                  aria-invalid={invalid(refusals.insertX)}
                  onChange={event => onInsertXChange(event.target.value)}
                />
              </label>
              <label htmlFor="xref-attach-insert-y">
                <span>{t('references.attach.insert_y_label')}</span>
                <input
                  id="xref-attach-insert-y"
                  className="xref-detach__input"
                  type="text"
                  inputMode="decimal"
                  value={insertY}
                  spellCheck={false}
                  autoComplete="off"
                  disabled={submitting}
                  aria-invalid={invalid(refusals.insertY)}
                  onChange={event => onInsertYChange(event.target.value)}
                />
              </label>
            </div>
          </div>
          {command === null ? null : (
            <p className="xref-detach__command">
              <span>{t('references.attach.command_label')}</span>
              <code>{command}</code>
            </p>
          )}
          {submitting ? (
            <p className="xref-detach__status" role="status">
              {t('references.attach.submitting', { name: name.trim() })}
            </p>
          ) : null}
          {failed && failure !== null ? (
            <p className="xref-detach__error" role="alert">
              {failure.kind === 'host' ? failure.detail : t(failure.key, failure.params)}
            </p>
          ) : null}
        </div>
        <footer className="xref-detach__foot">
          <button
            type="button"
            className="xref-detach__confirm"
            disabled={submitting || pending}
            onClick={onConfirm}
          >
            {confirmLabel}
          </button>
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
