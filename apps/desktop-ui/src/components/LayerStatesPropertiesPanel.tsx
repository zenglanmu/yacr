// Right-hand `Layer properties to restore` panel of the Layer States Manager.
// The 11 checkboxes are the selected state's real restore-mask bits: they gate
// Restore and are written by New/Update, while unknown upper bits are kept and
// shown only as a short tooltip. The panel stays visible by default.
import React from 'react';
import { Button } from './primitives.tsx';
import { useI18n } from '../context.ts';
import {
  LAYER_STATE_PROPERTY_LABEL_KEYS,
  layerStateMaskHasBit,
  layerStateMaskUnknownBits,
} from '../layers/layer-states.ts';

export interface LayerStatesPropertiesPanelProps {
  readonly mask: number;
  readonly loading: boolean;
  readonly busy: boolean;
  readonly noDocument: boolean;
  readonly expanded: boolean;
  readonly onToggle: (index: number) => void;
  readonly onSelectAll: () => void;
  readonly onClearAll: () => void;
}

export function LayerStatesPropertiesPanel({
  mask,
  loading,
  busy,
  noDocument,
  expanded,
  onToggle,
  onSelectAll,
  onClearAll,
}: LayerStatesPropertiesPanelProps) {
  const { t } = useI18n();
  const unknownBits = layerStateMaskUnknownBits(mask);
  return (
    <fieldset
      id="layer-states-properties"
      className="layer-states__group layer-states__properties"
      hidden={!expanded}
      title={unknownBits !== 0
        ? t('layers.states.mask_unknown_bits', { mask: unknownBits })
        : undefined}
    >
      <legend>{t('layers.states.properties_group')}</legend>
      <ul className="layer-states__property-list">
        {LAYER_STATE_PROPERTY_LABEL_KEYS.map((key, index) => (
          <li key={key}>
            <label className="layer-states__check">
              <input
                type="checkbox"
                checked={layerStateMaskHasBit(mask, index)}
                disabled={loading || busy || noDocument}
                onChange={() => onToggle(index)}
              />
              <span>{t(key)}</span>
            </label>
          </li>
        ))}
      </ul>
      <div className="layer-states__property-actions">
        <Button
          variant="ghost"
          size="xs"
          disabled={loading || busy || noDocument}
          onClick={onSelectAll}
        >
          {t('layers.states.select_all')}
        </Button>
        <Button
          variant="ghost"
          size="xs"
          disabled={loading || busy || noDocument}
          onClick={onClearAll}
        >
          {t('layers.states.clear_all')}
        </Button>
      </div>
    </fieldset>
  );
}
