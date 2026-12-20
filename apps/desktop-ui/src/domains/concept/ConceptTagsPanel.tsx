// The concept profile's Tags panel.
//
// In this profile a tag *is* a drawing layer: the host's `cad_layers` table is
// the one authority for the names, the current layer and effective visibility.
// This panel is its own surface next to the Layers palette: it reads the table
// through its own `createLayersStore` (never the palette's shared store), sends
// a visibility toggle as the real `cad_set_layer_visible` through the store's
// `setVisible`, and shows only what the host reads back. A failed read or write
// is reported in the host's own words and never becomes a fabricated row.
import React, { useEffect, useSyncExternalStore } from 'react';
import { useI18n, useShell } from '../../context.ts';
import { invoke } from '../../host/invoke.ts';
import { createLayersStore } from '../../layers/layers.ts';
import type { LayersStore } from '../../layers/layers.ts';
import {
  conceptTagsEmptyState,
  conceptTagsMessage,
  currentConceptTag,
  toggledVisibility,
} from './tags.ts';

let conceptTags: LayersStore | null = null;

/** The Concept Tags panel's own host-backed store (separate from the Layers palette). */
export function conceptTagsStore(): LayersStore {
  if (conceptTags === null) conceptTags = createLayersStore(invoke);
  return conceptTags;
}

export function ConceptTagsPanel() {
  const { t } = useI18n();
  const shell = useShell();
  const documentLabel = shell.status?.documentLabel ?? null;
  const store = conceptTagsStore();
  const state = useSyncExternalStore(store.subscribe, store.getState);

  // Read on first mount and whenever the open drawing changes. The store's
  // `load` is serialised, so a remount never races a previous read.
  useEffect(() => {
    if (documentLabel !== null) void store.load();
  }, [store, documentLabel]);

  if (documentLabel === null) {
    return <p className="concept-panel__hint">{t('concept.tags.no_document')}</p>;
  }

  const current = currentConceptTag(state);
  const empty = conceptTagsEmptyState(state);
  const message = conceptTagsMessage(t, state.error);
  const rows = state.layers;

  return (
    <>
      <p className="concept-panel__hint">{t('concept.tags.layers_hint')}</p>
      <p className="concept-panel__hint">{t('concept.tags.visibility_hint')}</p>
      {message !== null ? (
        <p className="concept-panel__hint" role="alert" title={state.error?.reason ?? undefined}>
          {message}
        </p>
      ) : null}
      <p className="concept-panel__hint">
        {t('concept.tags.current_line', { name: current ?? t('concept.tags.no_current') })}
      </p>
      {empty === 'loading' ? (
        <p className="concept-panel__hint">{t('concept.tags.loading')}</p>
      ) : null}
      {empty === 'waiting' ? (
        <p className="concept-panel__hint">{t('host.poll_not_ready')}</p>
      ) : null}
      {empty === 'empty' ? (
        <p className="concept-panel__hint">{t('concept.tags.empty')}</p>
      ) : null}
      {rows.length > 0 ? (
        <ul className="concept-rows">
          {rows.map(layer => (
            <li
              key={layer.name}
              aria-current={layer.name === current ? 'true' : undefined}
            >
              <span className="concept-rows__label" title={layer.name}>{layer.name}</span>
              <button
                type="button"
                className="concept-rows__value concept-scenes__restore"
                aria-pressed={layer.visible}
                aria-label={t('concept.tags.toggle', { name: layer.name })}
                disabled={state.busy}
                onClick={() => {
                  void store.setVisible(layer.name, toggledVisibility(layer));
                }}
              >
                {layer.visible ? t('concept.tags.visible') : t('concept.tags.hidden')}
              </button>
            </li>
          ))}
        </ul>
      ) : null}
    </>
  );
}
