// The mechanical Confirmation Corner: the accept/cancel pair in the graphics
// area's top-right while a feature edit or a host tool is live.
//
// With a feature edit it is a view of the same chrome-local
// `feature-edit-store` the PropertyManager reads, and it calls the same shared
// actions: the green check submits the edit through `submitFeatureEdit` (the
// one existing `FEATUREEDIT`/`cad_command` path), the red cross calls
// `cancelFeatureEdit` and writes nothing. With no feature edit but a host
// reported active tool (`cad_status.tool`), the same pair sends the ordinary
// `CONFIRM`/`CANCEL` selectors through `shell.submitCommand` — the same funnel
// as Enter/Escape — and keeps no local confirmation state; the host's next
// `cad_status.tool` decides when the corner disappears. A feature edit always
// wins over a tool. It renders nothing outside the mechanical desktop profile,
// in the read-only viewer, with no visible document, or with neither a live
// edit nor a usable tool.
//
// While the corner is on screen, `D` moves it to the pointer and a second `D`
// returns it to its fixed top-right slot (`usePointerPlacement`). A live popup
// blocks the toggle, and closing the corner resets the transient placement.
//
// The store subscription is unconditional. The gate decides only the output, so
// hook order never depends on whether an edit is present.
import React, { useSyncExternalStore } from 'react';
import { Icon } from '../../icons.tsx';
import { useI18n, useShell } from '../../context.ts';
import { renderedDomain } from '../store.ts';
import { confirmationCornerPattern } from './confirmation-corner.ts';
import { cancelFeatureEdit, submitFeatureEdit } from './feature-edit-actions.ts';
import {
  featureEditForDocument,
  featureEditSnapshot,
  subscribeFeatureEdit,
} from './feature-edit-store.ts';
import { usePointerPlacement } from './pointer-placement.ts';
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
  const pattern = confirmationCornerPattern({
    domain: renderedDomain(shell.status),
    mobile: shell.mobile,
    viewerMode: shell.viewerMode,
    documentVisible: shell.documentVisible,
    documentLabel,
    edit,
    tool: shell.status?.tool ?? null,
  });
  // Shares the D-key placement with the breadcrumbs; the hook is unconditional
  // and runs before the early return, so its order never depends on the gate.
  const placement = usePointerPlacement<HTMLDivElement>({
    enabled: pattern !== 'none',
    blocked: shell.popupOpen,
  });
  if (pattern === 'none') return null;
  // `feature` guarantees an edit for this document; `tool` keeps the feature
  // actions and their error line out of the render entirely.
  const live = pattern === 'feature' ? edit : null;

  return (
    <div
      ref={placement.ref}
      style={placement.style}
      className="sw-confirmation-corner"
      role="group"
      aria-label={t('mechanical.tree.menu.label')}
    >
      <div className="sw-confirmation-corner__actions">
        <button
          type="button"
          className="sw-confirmation-corner__button sw-confirmation-corner__confirm"
          title={live !== null ? t('mechanical.tree.edit_apply') : t('tool.prompt.confirm')}
          aria-label={live !== null ? t('mechanical.tree.edit_apply') : t('tool.prompt.confirm')}
          aria-busy={live !== null ? live.busy : undefined}
          disabled={live !== null ? live.busy : undefined}
          onClick={live !== null
            ? () => { void submitFeatureEdit(t); }
            : () => { void shell.submitCommand('CONFIRM'); }}
        >
          <Icon name="check" size={14} />
        </button>
        <button
          type="button"
          className="sw-confirmation-corner__button sw-confirmation-corner__cancel"
          title={live !== null ? t('tool.cancel') : t('tool.prompt.cancel')}
          aria-label={live !== null ? t('tool.cancel') : t('tool.prompt.cancel')}
          disabled={live !== null ? live.busy : undefined}
          onClick={live !== null
            ? cancelFeatureEdit
            : () => { void shell.submitCommand('CANCEL'); }}
        >
          <Icon name="close" size={14} />
        </button>
      </div>
      {live !== null && live.error !== '' ? (
        <p className="sw-confirmation-corner__error" role="alert">{live.error}</p>
      ) : null}
    </div>
  );
}
