// Confirmation modal for deleting one FeatureManager feature row.
//
// The row's shortcut menu and the floating context toolbar open this modal
// before dispatching `FEATUREDELETE <order>`. The modal only names the feature
// and asks for a real answer: Confirm runs the tree's one dispatch path, while
// Cancel, Escape, and a click on the backdrop close it without sending a
// command. Focus starts on the safe Cancel action, stays inside the card, and
// returns to the opener on unmount. While the command is in flight both actions
// are disabled and a repeated confirm is ignored by the tree's busy guard.
import React, { useRef } from 'react';
import { createPortal } from 'react-dom';
import { useI18n } from '../../context.ts';
import { useConfirmDialogFocus } from '../../components/confirm-focus.ts';
import { featureOperationKey } from './tree.ts';
import type { MechanicalRow } from './tree.ts';
import './mechanical-delete-confirm.css';

export interface FeatureDeleteConfirmDialogProps {
  /** The feature row whose label names the delete target. */
  readonly row: MechanicalRow;
  /** True while the host command is in flight; both actions stay disabled. */
  readonly busy: boolean;
  /** The host's refusal when the delete was not accepted; empty otherwise. */
  readonly error: string;
  /** Run the real `FEATUREDELETE <order>` dispatch. */
  readonly onConfirm: () => void;
  /** Close without sending a command. */
  readonly onCancel: () => void;
}

export function FeatureDeleteConfirmDialog({
  row,
  busy,
  error,
  onConfirm,
  onCancel,
}: FeatureDeleteConfirmDialogProps) {
  const { t } = useI18n();
  const dialogRef = useRef<HTMLDivElement | null>(null);
  const safeRef = useRef<HTMLButtonElement | null>(null);
  useConfirmDialogFocus({ dialog: dialogRef, initial: safeRef }, onCancel);
  const labelKey = featureOperationKey(row.token);
  const name = labelKey === null ? row.token : t(labelKey);

  return createPortal(
    <div
      className="sw-feature-delete__backdrop"
      onPointerDown={event => {
        if (event.target === event.currentTarget) onCancel();
      }}
    >
      <div
        ref={dialogRef}
        className="sw-feature-delete"
        role="dialog"
        aria-modal="true"
        aria-labelledby="feature-delete-heading"
        aria-describedby="feature-delete-message"
        aria-busy={busy}
        tabIndex={-1}
        data-feature-delete-dialog=""
      >
        <h2 id="feature-delete-heading" className="sw-feature-delete__title">
          {t('feature.ops.delete')}
        </h2>
        <p id="feature-delete-message" className="sw-feature-delete__message">
          {t('mechanical.tree.delete_confirm', { name })}
        </p>
        {error !== '' ? (
          <p className="sw-feature-delete__error" role="alert">{error}</p>
        ) : null}
        <footer className="sw-feature-delete__actions">
          <button
            ref={safeRef}
            type="button"
            className="sw-feature-delete__cancel"
            disabled={busy}
            onClick={onCancel}
          >
            {t('tool.cancel')}
          </button>
          <button
            type="button"
            className="sw-feature-delete__confirm"
            disabled={busy}
            onClick={onConfirm}
          >
            {t('draw.kind.erase')}
          </button>
        </footer>
      </div>
    </div>,
    document.body,
  );
}
