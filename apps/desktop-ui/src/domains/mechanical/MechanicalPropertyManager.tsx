// The mechanical PropertyManager: the active feature edit, or the existing
// EntityInfo body when no feature is being edited.
//
// A design-tree double click or the feature menu's chrome-local "Edit feature"
// item begins an edit in `feature-edit-store`; that store switches the manager
// strip to `mechanical.properties`. While an edit is live this panel shows the
// real operation label as the title, a green confirm check and a red cancel
// cross, the feature's real order and distance fields, and any host refusal
// verbatim. Confirm builds the one typed `FEATUREEDIT` line with the existing
// builder and sends it through the ordinary `cad_command` funnel; only an
// admitted command clears the edit. Cancel clears the local edit and sends
// nothing. With no live edit for the open document the panel falls back to the
// reused `EntityInfoBody`, so the manager keeps showing the selection properties
// it always showed.
import React, { useEffect, useSyncExternalStore } from 'react';
import { Icon } from '../../icons.tsx';
import { useI18n, useShell } from '../../context.ts';
import { invoke } from '../../host/invoke.ts';
import { EntityInfoBody } from '../ui/tray-bodies.tsx';
import { featureEditCommand } from './tree.ts';
import {
  cancelFeatureEdit,
  clearFeatureEdit,
  discardFeatureEditForDocument,
  failFeatureEdit,
  featureEditForDocument,
  featureEditSnapshot,
  setFeatureEditBusy,
  setFeatureEditError,
  subscribeFeatureEdit,
  updateFeatureEdit,
} from './feature-edit-store.ts';
import type { FeatureEdit } from './feature-edit-store.ts';
import './mechanical-property.css';

export function MechanicalPropertyManager() {
  const { t } = useI18n();
  const shell = useShell();
  const documentLabel = shell.status?.documentLabel ?? null;
  const snapshot = useSyncExternalStore(
    subscribeFeatureEdit,
    featureEditSnapshot,
    featureEditSnapshot,
  );
  // Drop an edit from another document: the store transition runs after the
  // render, and the selector below already treats that edit as absent so the
  // old feature never flashes against the new document.
  useEffect(() => {
    discardFeatureEditForDocument(documentLabel);
  }, [documentLabel]);
  const edit = featureEditForDocument(documentLabel);
  if (snapshot.edit === null || edit === null) return <EntityInfoBody />;

  // The in-flight submit's identity: a document switch discards the edit and a
  // new row edit replaces it, so a late answer from the old feature must not
  // settle (or clear) the new one.
  const stillSubmitting = (target: FeatureEdit): boolean => {
    const latest = featureEditSnapshot().edit;
    return latest !== null
      && latest.document === target.document
      && latest.order === target.order
      && latest.value === target.value
      && latest.busy;
  };

  const confirm = async (target: FeatureEdit) => {
    if (target.busy) return;
    const command = featureEditCommand(target.order, target.value);
    if (command === null) {
      failFeatureEdit(t('mechanical.tree.edit_invalid'));
      return;
    }
    setFeatureEditError('');
    setFeatureEditBusy(true);
    try {
      const answer = await invoke('cad_command', { command });
      if (!answer || (answer as { accepted?: unknown }).accepted !== true) {
        throw new Error(command);
      }
      if (stillSubmitting(target)) clearFeatureEdit();
    } catch (reason: unknown) {
      const message = reason instanceof Error ? reason.message : String(reason);
      if (stillSubmitting(target)) failFeatureEdit(message);
    }
  };

  return (
    <div className="mechanical-property">
      <div className="mechanical-property__header">
        <span className="mechanical-property__title" title={edit.label}>{edit.label}</span>
        <div className="mechanical-property__actions">
          <button
            type="button"
            className="mechanical-property__action mechanical-property__confirm"
            title={t('mechanical.tree.edit_apply')}
            aria-label={t('mechanical.tree.edit_apply')}
            aria-busy={edit.busy}
            disabled={edit.busy}
            onClick={() => { void confirm(edit); }}
          >
            <Icon name="check" size={14} />
          </button>
          <button
            type="button"
            className="mechanical-property__action mechanical-property__cancel"
            title={t('tool.cancel')}
            aria-label={t('tool.cancel')}
            disabled={edit.busy}
            onClick={cancelFeatureEdit}
          >
            <Icon name="close" size={14} />
          </button>
        </div>
      </div>
      <div className="mechanical-property__fields">
        <label className="mechanical-property__field">
          <span className="mechanical-property__label">{t('mechanical.tree.edit_order')}</span>
          <input
            type="number"
            min={0}
            step={1}
            value={edit.order}
            title={t('mechanical.tree.edit_order')}
            aria-label={t('mechanical.tree.edit_order')}
            disabled={edit.busy}
            onChange={event => updateFeatureEdit({ order: event.currentTarget.value })}
          />
        </label>
        <label className="mechanical-property__field">
          <span className="mechanical-property__label">{t('mechanical.tree.edit_value')}</span>
          <input
            type="number"
            step="any"
            value={edit.value}
            placeholder={t('mechanical.tree.edit_value')}
            title={t('mechanical.tree.edit_value')}
            aria-label={t('mechanical.tree.edit_value')}
            disabled={edit.busy}
            onChange={event => updateFeatureEdit({ value: event.currentTarget.value })}
          />
        </label>
      </div>
      {edit.error !== '' ? (
        <p className="mechanical-property__error" role="alert">{edit.error}</p>
      ) : null}
    </div>
  );
}
