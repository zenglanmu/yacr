// Confirmation dialog for the real XREF Change Path action, shared by the
// References panel and the classic external-references panel.
//
// It shows the host row's current stored and resolved paths, explains what the
// host does (resolve, read and merge the new source first; only then update the
// stored path, resolved path and content in one undoable transaction; a failing
// path keeps the old path, content and status unchanged), and offers a new path
// input. The typed path is validated locally (empty, control characters, a
// quote that cannot be carried in one quoted token) and the exact
// `-XREF PATH "<name>" "<newpath>"` line is previewed. While the command is in
// flight it waits; on success the host row stays in the list with the refreshed
// raw/resolved paths and status, on failure the host's own words are shown
// verbatim and the row stays where the host left it.
import React, { useRef } from 'react';
import { createPortal } from 'react-dom';
import { Icon } from '../icons.tsx';
import { IconButton } from '../components/primitives.tsx';
import { useI18n } from '../context.ts';
import { useConfirmDialogFocus } from '../components/confirm-focus.ts';
import type {
  ChangePathFailure, ChangePathInputRefusalKey,
} from './xref-change-path.ts';
import type { XrefChangePathPhase } from './use-xref-change-path.ts';
import './xref-detach.css';

export interface XrefChangePathDialogProps {
  readonly name: string;
  readonly currentPath: string;
  readonly currentResolvedPath: string | null;
  readonly newPath: string;
  readonly pathRefusalKey: ChangePathInputRefusalKey | null;
  readonly phase: XrefChangePathPhase;
  readonly failure: ChangePathFailure | null;
  readonly command: string | null;
  readonly pending: boolean;
  readonly onNewPathChange: (value: string) => void;
  readonly onConfirm: () => void;
  readonly onClose: () => void;
}

export function XrefChangePathDialog({
  name,
  currentPath,
  currentResolvedPath,
  newPath,
  pathRefusalKey,
  phase,
  failure,
  command,
  pending,
  onNewPathChange,
  onConfirm,
  onClose,
}: XrefChangePathDialogProps) {
  const { t } = useI18n();
  const dialogRef = useRef<HTMLDivElement | null>(null);
  const inputRef = useRef<HTMLInputElement | null>(null);
  useConfirmDialogFocus({ dialog: dialogRef, initial: inputRef }, onClose);
  const submitting = phase === 'submitting';
  const failed = phase === 'failed';
  const succeeded = phase === 'succeeded';
  const confirmLabel = submitting
    ? t('references.change_path.submitting_button')
    : failed
      ? t('references.change_path.retry')
      : t('references.change_path.confirm_button');
  const safeLabel = succeeded || submitting
    ? t('references.change_path.close')
    : t('references.change_path.cancel');
  const inputLocked = submitting || succeeded;
  const failureIsInput = failed && failure !== null && failure.kind === 'local'
    && failure.key === pathRefusalKey;
  const showInputError = pathRefusalKey !== null && newPath.length > 0 && !failureIsInput;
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
        aria-labelledby="xref-change-path-heading"
        aria-describedby="xref-change-path-message"
        tabIndex={-1}
      >
        <header className="xref-detach__head">
          <h2 id="xref-change-path-heading">
            <Icon name="reference" size={14} />
            {t('references.change_path.title')}
          </h2>
          <IconButton icon="close" size="xs" label={t('resources.close')} onClick={onClose} />
        </header>
        <div className="xref-detach__body">
          <p id="xref-change-path-message" className="xref-detach__note">
            {t('references.change_path.confirm', { name })}
          </p>
          <dl className="xref-detach__paths">
            <dt>{t('references.change_path.current_path_label')}</dt>
            <dd><code>{currentPath}</code></dd>
            <dt>{t('references.change_path.resolved_path_label')}</dt>
            <dd>
              {currentResolvedPath === null
                ? <span className="xref-detach__muted">{t('references.change_path.resolved_none')}</span>
                : <code>{currentResolvedPath}</code>}
            </dd>
          </dl>
          <label className="xref-detach__field" htmlFor="xref-change-path-input">
            <span>{t('references.change_path.new_path_label')}</span>
            <input
              ref={inputRef}
              id="xref-change-path-input"
              className="xref-detach__input"
              type="text"
              value={newPath}
              spellCheck={false}
              autoComplete="off"
              disabled={inputLocked}
              aria-invalid={showInputError ? true : undefined}
              aria-describedby="xref-change-path-input-hint"
              onChange={event => onNewPathChange(event.target.value)}
            />
          </label>
          <p id="xref-change-path-input-hint" className="xref-detach__hint">
            {t('references.change_path.new_path_hint')}
          </p>
          {showInputError && pathRefusalKey !== null ? (
            <p className="xref-detach__error" role="alert">
              {t(pathRefusalKey)}
            </p>
          ) : null}
          {command === null ? null : (
            <p className="xref-detach__command">
              <span>{t('references.change_path.command_label')}</span>
              <code>{command}</code>
            </p>
          )}
          {submitting ? (
            <p className="xref-detach__status" role="status">
              {t('references.change_path.submitting', { name })}
            </p>
          ) : null}
          {failed && failure !== null ? (
            <p className="xref-detach__error" role="alert">
              {failure.kind === 'host' ? failure.detail : t(failure.key, failure.params)}
            </p>
          ) : null}
          {succeeded ? (
            <p className="xref-detach__status" role="status">
              {t('references.change_path.success', { name })}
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
