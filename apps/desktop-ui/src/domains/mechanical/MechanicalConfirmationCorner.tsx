// The mechanical Confirmation Corner: the accept/cancel pair in the graphics
// area's top-right while a feature edit is live.
//
// It is a view of the same chrome-local `feature-edit-store` the PropertyManager
// reads, and it calls the same shared actions: the green check submits the edit
// through `submitFeatureEdit` (the one existing `FEATUREEDIT`/`cad_command`
// path), the red cross calls `cancelFeatureEdit` and writes nothing. It renders
// nothing outside the mechanical desktop profile, in the read-only viewer, with
// no visible document, or with no live edit for that document; a document
// switch removes it because the selector returns `null`.
//
// The store subscription is unconditional. The gate decides only the output, so
// hook order never depends on whether an edit is present.
import React, { useSyncExternalStore } from 'react';
import { Icon } from '../../icons.tsx';
import { useI18n, useShell } from '../../context.ts';
import { renderedDomain } from '../store.ts';
import { confirmationCornerActive } from './confirmation-corner.ts';
import { cancelFeatureEdit, submitFeatureEdit } from './feature-edit-actions.ts';
import {
  featureEditForDocument,
  featureEditSnapshot,
  subscribeFeatureEdit,
} from './feature-edit-store.ts';
import './mechanical-confirmation.css';

export function MechanicalConfirmationCorner() {
  const { t } = useI18n();
  const shell = useShell();
  useSyncExternalStore(
    subscribeFeatureEdit,
    featureEditSnapshot,
    featureEditSnapshot,
  );
  // The tree begins edits with the host document label; read the same field.
  const documentLabel = shell.status?.documentLabel ?? null;
  const edit = featureEditForDocument(documentLabel);
  const active = confirmationCornerActive({
    domain: renderedDomain(shell.status),
    mobile: shell.mobile,
    viewerMode: shell.viewerMode,
    documentVisible: shell.documentVisible,
    documentLabel,
    edit,
  });
  const live = active ? edit : null;
  if (live === null) return null;

  return (
    <div className="sw-confirmation-corner" role="group" aria-label={t('mechanical.tree.menu.label')}>
      <div className="sw-confirmation-corner__actions">
        <button
          type="button"
          className="sw-confirmation-corner__button sw-confirmation-corner__confirm"
          title={t('mechanical.tree.edit_apply')}
          aria-label={t('mechanical.tree.edit_apply')}
          aria-busy={live.busy}
          disabled={live.busy}
          onClick={() => { void submitFeatureEdit(t); }}
        >
          <Icon name="check" size={14} />
        </button>
        <button
          type="button"
          className="sw-confirmation-corner__button sw-confirmation-corner__cancel"
          title={t('tool.cancel')}
          aria-label={t('tool.cancel')}
          disabled={live.busy}
          onClick={cancelFeatureEdit}
        >
          <Icon name="close" size={14} />
        </button>
      </div>
      {live.error !== '' ? (
        <p className="sw-confirmation-corner__error" role="alert">{live.error}</p>
      ) : null}
    </div>
  );
}
