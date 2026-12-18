// The Layer Properties Manager's collapsible Filters pane (AutoCAD 2024's
// left-hand filter list). It is the same local view state as the toolbar's
// former compact picker: choosing a row sets the state filter, and the
// "Invert filter" checkbox complements the matched rows. Nothing here writes
// the drawing or calls the host; every label comes from the catalog.
import React from 'react';
import { useI18n } from '../context.ts';
import { LAYER_FILTER_KEYS, layerFilterLabelKey } from '../layers/layer-filter.ts';
import type { LayerFilterKey } from '../layers/layer-filter.ts';

export interface LayersFilterPaneProps {
  readonly filter: LayerFilterKey;
  readonly onFilter: (filter: LayerFilterKey) => void;
  readonly invert: boolean;
  readonly onInvert: (value: boolean) => void;
}

export function LayersFilterPane({ filter, onFilter, invert, onInvert }: LayersFilterPaneProps) {
  const { t } = useI18n();
  return (
    <aside className="layers__filters" aria-label={t('layers.filters.title')}>
      <div className="layers__filters-head">
        <span className="layers__filters-title">{t('layers.filters.title')}</span>
      </div>
      <ul className="layers__filter-tree" aria-label={t('layers.filter.label')}>
        {LAYER_FILTER_KEYS.map((key, index) => {
          const active = key === filter;
          return (
            <li key={key} className="layers__filter-node">
              <button
                type="button"
                className={[
                  'layers__filter-item',
                  index === 0 ? 'layers__filter-item--root' : '',
                  active ? 'is-active' : '',
                ].filter(Boolean).join(' ')}
                data-filter={key}
                aria-pressed={active}
                onClick={() => onFilter(key)}
              >
                {t(layerFilterLabelKey(key))}
              </button>
            </li>
          );
        })}
      </ul>
      <label className="layers__invert" title={t('layers.filter.invert_hint')}>
        <input
          type="checkbox"
          className="layers__invert-box"
          checked={invert}
          onChange={event => onInvert(event.target.checked)}
        />
        <span className="layers__invert-label">{t('layers.filter.invert')}</span>
      </label>
    </aside>
  );
}
