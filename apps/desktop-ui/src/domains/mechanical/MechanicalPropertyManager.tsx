// The mechanical PropertyManager: the active feature edit, the active tool's
// real parameter panel, or the existing EntityInfo body when neither is live.
//
// A design-tree double click or the feature menu's chrome-local "Edit feature"
// item begins an edit in `feature-edit-store`; that store switches the manager
// strip to `mechanical.properties`. While an edit is live this panel shows the
// real operation label as the title, a green confirm check and a red cancel
// cross, the feature's real order and distance fields, and any host refusal
// verbatim. Confirm and cancel delegate to the shared `feature-edit-actions`
// module (the same actions the graphics-area Confirmation Corner uses): only an
// admitted `FEATUREEDIT` clears the edit, and cancel is a local reset that sends
// nothing. With no live edit for the open document the panel falls back to the
// active tool's real parameter panel while a tool runs, and otherwise to the
// reused `EntityInfoBody`, so the manager keeps showing the selection properties
// it always showed.
//
// The edit root also owns the keyboard: while the two numeric fields have
// focus, Enter runs the same `submitFeatureEdit(t)` as the green check and
// Escape runs the same `cancelFeatureEdit()` as the red cross. The pure key
// mapping lives in `property-keyboard.ts`; a busy submit, an IME composition
// and an already-handled event do nothing, and a focused button keeps its own
// Enter click instead of submitting twice.
import React, { useEffect, useSyncExternalStore } from 'react';
import { Icon } from '../../icons.tsx';
import { useI18n, useShell } from '../../context.ts';
import { EntityInfoBody } from '../ui/tray-bodies.tsx';
import { MechanicalToolPropertyManager } from './MechanicalToolPropertyManager.tsx';
import { activeToolForPropertyManager } from './tool-manager-transition.ts';
import { cancelFeatureEdit, submitFeatureEdit } from './feature-edit-actions.ts';
import { propertyKeyboardAction } from './property-keyboard.ts';
import {
  discardFeatureEditForDocument,
  featureEditForDocument,
  featureEditSnapshot,
  subscribeFeatureEdit,
  updateFeatureEdit,
} from './feature-edit-store.ts';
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
  if (snapshot.edit === null || edit === null) {
    if (activeToolForPropertyManager(shell.status?.tool ?? null) === null) return <EntityInfoBody />;
    return <MechanicalToolPropertyManager />;
  }

  const onEditKeyDown = (event: React.KeyboardEvent<HTMLDivElement>): void => {
    const action = propertyKeyboardAction({
      key: event.key,
      isComposing: event.nativeEvent.isComposing,
      keyCode: event.keyCode,
      defaultPrevented: event.defaultPrevented,
      target: event.target,
    }, edit.busy);
    if (action === 'none') return;
    event.preventDefault();
    if (action === 'cancel') {
      event.stopPropagation();
      cancelFeatureEdit();
      return;
    }
    void submitFeatureEdit(t);
  };

  return (
    <div className="mechanical-property" onKeyDown={onEditKeyDown}>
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
            onClick={() => { void submitFeatureEdit(t); }}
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
