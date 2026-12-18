// The Layers palette's filter/invert view state, extracted so `LayersPalette`
// stays under the 1000-line ceiling. The state filter and a session user filter
// are mutually exclusive: choosing one clears the other. The Invert checkbox
// applies to whichever filter is active and still complements against the full
// host layer list. Nothing here writes the drawing or calls the host.
import { useEffect, useMemo, useState, useSyncExternalStore } from 'react';
import type { LayerRow } from './layers-wire.ts';
import { filterLayersByState, invertLayerRows } from './layer-filter.ts';
import type { LayerFilterKey } from './layer-filter.ts';
import { filterLayersByUserFilter, sharedUserFilterStore } from './layer-user-filter.ts';
import type { LayerUserFilter } from './layer-user-filter.ts';

/** What the palette needs from its filter view state. */
export interface LayerViewFilters {
  /** The active predefined/state filter key; `all` while a user filter is active. */
  readonly stateFilter: LayerFilterKey;
  /** The active session user filter id, or `null` when a state filter is active. */
  readonly userFilterId: string | null;
  /** The resolved session user filter (stale ids fall back to the state filter). */
  readonly activeUserFilter: LayerUserFilter | null;
  readonly invertFilter: boolean;
  /** The rows after search + state/user filter and the Invert checkbox, unsorted. */
  readonly viewRows: LayerRow[];
  /** Choose one state filter (clears the user filter). */
  readonly selectStateFilter: (key: LayerFilterKey) => void;
  /** Choose one user filter (clears the state filter), or `null` to clear it. */
  readonly selectUserFilter: (id: string | null) => void;
  /** Toggle/set the Invert checkbox. */
  readonly setInvertFilter: (value: boolean | ((current: boolean) => boolean)) => void;
}

/**
 * Build the palette's filtered view from the host rows and the searched rows.
 * The state and user filters are one exclusive choice; Invert complements the
 * active matched set against the full `layers` list.
 */
export function useLayerViewFilters(
  layers: readonly LayerRow[],
  searched: readonly LayerRow[],
): LayerViewFilters {
  const [stateFilter, setStateFilter] = useState<LayerFilterKey>('all');
  const [invertFilter, setInvertFilter] = useState(false);
  const [userFilterId, setUserFilterId] = useState<string | null>(null);
  const userStore = sharedUserFilterStore();
  const userState = useSyncExternalStore(userStore.subscribe, userStore.getState);
  const activeUserFilter = userFilterId === null
    ? null
    : userState.filters.find(filter => filter.id === userFilterId) ?? null;

  // A deleted session filter must not stay "active": drop the stale id so the
  // list falls back to the state filter (which selectUserFilter reset to all).
  useEffect(() => {
    if (userFilterId !== null && activeUserFilter === null) setUserFilterId(null);
  }, [userFilterId, activeUserFilter]);

  const selectStateFilter = (key: LayerFilterKey) => {
    setStateFilter(key);
    setUserFilterId(null);
  };
  const selectUserFilter = (id: string | null) => {
    setUserFilterId(id);
    if (id !== null) setStateFilter('all');
  };

  const stateRows = useMemo(
    () => filterLayersByState(searched, stateFilter),
    [searched, stateFilter],
  );
  const matchedRows = useMemo(
    () => (activeUserFilter ? filterLayersByUserFilter(searched, activeUserFilter) : stateRows),
    [searched, stateRows, activeUserFilter],
  );
  const viewRows = useMemo(
    () => (invertFilter ? invertLayerRows(layers, matchedRows) : matchedRows),
    [layers, matchedRows, invertFilter],
  );

  return {
    stateFilter,
    userFilterId,
    activeUserFilter,
    invertFilter,
    viewRows,
    selectStateFilter,
    selectUserFilter,
    setInvertFilter,
  };
}
