// Edit Layer State dialog: a read-only view of one saved state.
//
// Every value comes from the `cad_layer_states` host read: the stored
// description, raw space value, restore mask and the captured per-layer
// attributes. The dialog performs no write (OK and Cancel both close it); the
// Restore mask bits are shown as read-only checkboxes and are edited in the
// manager through New/Update.
import React, { useEffect } from 'react';
import { createPortal } from 'react-dom';
import { Icon } from '../icons.tsx';
import { Button, IconButton } from './primitives.tsx';
import { useI18n } from '../context.ts';
import {
  LAYER_STATE_MASK_ALL,
  LAYER_STATE_PROPERTY_LABEL_KEYS,
  LAYER_STATE_RESTORE_OPTION_LABEL_KEYS,
  layerStateMaskHasBit,
} from '../layers/layer-states.ts';
import type { LayerStateLayerRow, LayerStateRow } from '../layers/layer-states.ts';

export interface LayerStateEditDialogProps {
  readonly row: LayerStateRow;
  readonly onClose: () => void;
}

function hexColor(rgb: readonly number[]): string {
  const channel = (value: number): string => {
    const clamped = Number.isFinite(value) ? Math.max(0, Math.min(255, Math.round(value))) : 0;
    return clamped.toString(16).padStart(2, '0');
  };
  return `#${channel(rgb[0] ?? 0)}${channel(rgb[1] ?? 0)}${channel(rgb[2] ?? 0)}`;
}

export function LayerStateEditDialog({ row, onClose }: LayerStateEditDialogProps) {
  const { t } = useI18n();
  const layers = row.layers ?? [];
  const mask = row.restoreMask ?? LAYER_STATE_MASK_ALL;

  // The shell owns Escape while it is open (the manager's handler stands down);
  // stopPropagation keeps the key from cancelling a tool behind both dialogs.
  useEffect(() => {
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.key !== 'Escape' || event.isComposing) return;
      event.preventDefault();
      event.stopPropagation();
      onClose();
    };
    window.addEventListener('keydown', onKeyDown, true);
    return () => window.removeEventListener('keydown', onKeyDown, true);
  }, [onClose]);

  const lineweightText = (layer: LayerStateLayerRow): string => {
    if (layer.lineweight === -1) return t('layers.states.value.by_layer');
    if (layer.lineweight === -3) return t('layers.states.value.default');
    const mm = (layer.lineweight / 100).toFixed(2).replace(/\.?0+$/, '');
    return t('layers.states.value.lineweight_mm', { value: mm });
  };
  const colorText = (layer: LayerStateLayerRow): string => {
    const hex = hexColor(layer.colorRgb);
    return layer.colorAci === null
      ? hex
      : t('layers.states.value.color_aci', { aci: layer.colorAci, hex });
  };
  const layerName = (layer: LayerStateLayerRow): string => (
    layer.name ?? t('layers.states.edit_missing_layer', { id: layer.layerId })
  );

  return createPortal(
    <div
      className="layer-states__backdrop"
      onPointerDown={event => { if (event.target === event.currentTarget) onClose(); }}
    >
      <section
        className="layer-states layer-states--edit"
        role="dialog"
        aria-modal="true"
        aria-labelledby="layer-state-edit-title"
        aria-describedby="layer-state-edit-hint"
      >
        <header className="layer-states__head">
          <h2 id="layer-state-edit-title"><Icon name="layers" size={15} />{t('layers.states.edit_title')}</h2>
          <IconButton
            icon="close"
            size="xs"
            label={t('layers.states.close')}
            onClick={onClose}
          />
        </header>
        <div className="layer-states__body">
          <p id="layer-state-edit-hint" className="layer-states__hint">
            {t('layers.states.edit_intro')}
          </p>
          <fieldset className="layer-states__group">
            <legend>{t('layers.states.edit_metadata_group')}</legend>
            <p className="layer-states__row-name">{row.name}</p>
            <dl className="layer-states__details">
              <dt>{t('layers.states.description_label')}</dt>
              <dd>{row.description || '—'}</dd>
              <dt>{t('layers.states.col_space')}</dt>
              <dd title={t('layers.states.space_raw_note')}>
                {t('layers.states.space_raw_value', { value: row.spaceRaw ?? 0 })}
              </dd>
              <dt>{t('layers.states.edit_mask_label')}</dt>
              <dd>{t('layers.states.edit_mask_value', { mask })}</dd>
            </dl>
          </fieldset>
          <fieldset className="layer-states__group">
            <legend>{t('layers.states.edit_layers_group')}</legend>
            <div className="layer-states__layer-table-wrap">
              <table className="layer-states__layer-table">
                <thead>
                  <tr>
                    <th>{t('layers.column.name')}</th>
                    <th>{t('layers.states.prop.on_off')}</th>
                    <th>{t('layers.states.prop.frozen')}</th>
                    <th>{t('layers.states.prop.locked')}</th>
                    <th>{t('layers.states.prop.plot')}</th>
                    <th>{t('layers.states.prop.color')}</th>
                    <th>{t('layers.states.prop.linetype')}</th>
                    <th>{t('layers.states.prop.lineweight')}</th>
                    <th>{t('layers.states.prop.transparency')}</th>
                    <th>{t('layers.states.prop.plot_style')}</th>
                    <th>{t('layers.states.prop.new_vp_frozen')}</th>
                    <th>{t('layers.states.col_xref')}</th>
                  </tr>
                </thead>
                <tbody>
                  {layers.map(layer => (
                    <tr key={layer.layerId}>
                      <td className="layer-states__layer-name">{layerName(layer)}</td>
                      <td>{layer.off ? t('layers.states.value.off') : t('layers.states.value.on')}</td>
                      <td>{layer.frozen ? t('layers.states.value.frozen') : t('layers.states.value.thawed')}</td>
                      <td>{layer.locked ? t('layers.states.value.locked') : t('layers.states.value.unlocked')}</td>
                      <td>{layer.plottable ? t('layers.states.value.plot') : t('layers.states.value.no_plot')}</td>
                      <td>{colorText(layer)}</td>
                      <td>{layer.linetype}</td>
                      <td>{lineweightText(layer)}</td>
                      <td>{`${Math.round(layer.opacity * 100)}%`}</td>
                      <td>{layer.plotStyle ?? '—'}</td>
                      <td>
                        {layer.frozenInNewViewport
                          ? t('layers.states.value.frozen')
                          : t('layers.states.value.thawed')}
                      </td>
                      <td>{layer.xrefDependent ? t('layers.states.value.yes') : t('layers.states.value.no')}</td>
                    </tr>
                  ))}
                </tbody>
              </table>
            </div>
            {layers.length === 0 ? (
              <p className="layer-states__empty">{t('layers.states.edit_empty_layers')}</p>
            ) : null}
            <p className="layer-states__omitted">{t('layers.states.edit_no_properties')}</p>
            <Button
              variant="ghost"
              size="xs"
              disabled
              title={t('layers.states.pending_select_layers')}
              aria-describedby="layer-state-edit-pending"
            >
              {t('layers.states.select_layers_to_add')}
            </Button>
          </fieldset>
          {/* The official Restore column: read-only mirror of the stored mask bits. */}
          <fieldset className="layer-states__group">
            <legend>{t('layers.states.edit_restore_group')}</legend>
            <ul className="layer-states__property-list">
              {LAYER_STATE_PROPERTY_LABEL_KEYS.map((key, index) => (
                <li key={key}>
                  <label className="layer-states__check">
                    <input
                      type="checkbox"
                      disabled
                      readOnly
                      checked={layerStateMaskHasBit(mask, index)}
                    />
                    <span>{t(key)}</span>
                  </label>
                </li>
              ))}
            </ul>
            <p className="layer-states__pending">{t('layers.states.edit_mask_readonly_note')}</p>
          </fieldset>
          <fieldset className="layer-states__group">
            <legend>{t('layers.states.restore_options')}</legend>
            {LAYER_STATE_RESTORE_OPTION_LABEL_KEYS.map(key => (
              <label
                key={key}
                className="layer-states__check"
                title={t('layers.states.pending_restore_options')}
              >
                <input type="checkbox" disabled aria-describedby="layer-state-edit-pending" />
                <span>{t(key)}</span>
              </label>
            ))}
          </fieldset>
          <p id="layer-state-edit-pending" className="layer-states__pending">
            {t('layers.states.edit_pending_note')}
          </p>
        </div>
        <footer className="layer-states__footer">
          <span className="layer-states__spacer" />
          <Button variant="ghost" size="xs" autoFocus onClick={onClose}>
            {t('layers.states.ok')}
          </Button>
          <Button variant="ghost" size="xs" onClick={onClose}>
            {t('tool.cancel')}
          </Button>
          <Button
            variant="ghost"
            size="xs"
            disabled
            title={t('layers.states.pending_help')}
            aria-describedby="layer-state-edit-pending"
          >
            {t('layers.states.help')}
          </Button>
        </footer>
      </section>
    </div>,
    document.body,
  );
}
