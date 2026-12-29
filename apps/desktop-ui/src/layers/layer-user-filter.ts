// Session-only user layer filters: AutoCAD 2024's Layer Properties Manager
// `Layer Filter Properties` dialog builds a named property filter over the
// real `LayerRow` fields this build receives.
//
// Semantics (official 2024 wording): all properties specified on a single line
// in the filter definition must be true (logical AND); subsequent lines are
// alternative criteria (logical OR). This build renders one property/operator/
// value condition per definition row, and a definition line may hold several
// ANDed conditions; the rows are ORed.
//
// Storage is session memory only: nothing here calls the host, writes the
// layer table or persists to `.ymodel`. The store is the one session list the
// dialog and the Filters pane share; `useSyncExternalStore` subscribes to it.
//
// Property vocabulary (`LayerRow` fields, never inferred):
//   name          text     Name, case-insensitive; `*` and `?` are wildcards.
//   on            boolean  `off !== true`.
//   freeze        boolean  `frozen === true`.
//   lock          boolean  `locked === true`.
//   plot          boolean  `plottable === true`.
//   color         color    ACI index (`color.aci`) or `#rrggbb` (`color.rgb`).
//   linetype      text     Host linetype name, case-insensitive wildcards.
//   lineweight    number   Millimetres (`0.35`); `ByLayer`/`Default` compare
//                          symbolically with `=` / `<>`.
//   transparency  number   Percent transparent (`0..100`); `opacity:<raw>`
//                          tokens compare with `<>` only.
//   used          boolean  This build's extension: the host `used` projection.
import type { LayerRow } from './layers-wire.ts';
import { BOOLEAN_OPERATORS, LAYER_FILTER_OPERATORS, LAYER_USER_FILTER_PROPERTIES, NUMBER_OPERATORS, TEXT_OPERATORS, compareNumbers, copyDefinitionRows, escapeRegExp, filterLayersByUserFilter, layerColorToken, layerFilterOperatorSpec, layerFilterPropertySpec, lineweightMillimetres, lineweightSymbolic, matchesColorCondition, matchesTextCondition, matchesUserFilter, matchesUserFilterCondition, matchesUserFilterRow, matchesWildcard, normalizeUserFilterName, parseBooleanValue, previewUserFilter, readBooleanProperty, userFilterErrorKey, validConditionValue, validateUserFilterCondition, validateUserFilterDefinition, validateUserFilterInput, validateUserFilterName, wildcardRegExp } from "./property-id.ts";
import type { LayerFilterCondition, LayerFilterOperatorId, LayerFilterOperatorSpec, LayerFilterPropertyId, LayerFilterPropertySpec, LayerFilterValueKind, LayerUserFilter, LayerUserFilterDefinition, LayerUserFilterErrorCode, LayerUserFilterInput, LayerUserFilterMutationResult, LayerUserFilterRow, LayerUserFilterStore, LayerUserFilterStoreState, UserFilterPreview } from "./property-id.ts";

/**
 * Create one in-memory session filter store. Nothing is persisted or sent to
 * the host; each snapshot is a new frozen array so `useSyncExternalStore`
 * re-renders on every mutation.
 */
export function createLayerUserFilterStore(): LayerUserFilterStore {
  let state: LayerUserFilterStoreState = Object.freeze({ filters: Object.freeze([]) });
  const listeners = new Set<() => void>();
  let sequence = 0;
  const publish = (filters: readonly LayerUserFilter[]): void => {
    state = Object.freeze({ filters: Object.freeze(filters) });
    for (const listener of [...listeners]) listener();
  };
  const nextId = (): string => {
    sequence += 1;
    return `user-filter-${sequence}`;
  };
  return {
    getState: () => state,
    subscribe: listener => {
      listeners.add(listener);
      return () => { listeners.delete(listener); };
    },
    create: input => {
      const error = validateUserFilterInput(input.name, input.rows, state.filters);
      if (error !== null) return { kind: 'error', code: error };
      const filter: LayerUserFilter = Object.freeze({
        id: nextId(),
        name: normalizeUserFilterName(input.name),
        rows: Object.freeze(copyDefinitionRows(input.rows)),
      });
      publish([...state.filters, filter]);
      return { kind: 'ok', filter };
    },
    update: (id, input) => {
      if (!state.filters.some(filter => filter.id === id)) return { kind: 'error', code: 'not_found' };
      const error = validateUserFilterInput(input.name, input.rows, state.filters, id);
      if (error !== null) return { kind: 'error', code: error };
      const updated: LayerUserFilter = Object.freeze({
        id,
        name: normalizeUserFilterName(input.name),
        rows: Object.freeze(copyDefinitionRows(input.rows)),
      });
      publish(state.filters.map(filter => (filter.id === id ? updated : filter)));
      return { kind: 'ok', filter: updated };
    },
    remove: id => {
      const next = state.filters.filter(filter => filter.id !== id);
      if (next.length === state.filters.length) return false;
      publish(next);
      return true;
    },
    rename: (id, name) => {
      const current = state.filters.find(filter => filter.id === id);
      if (!current) return { kind: 'error', code: 'not_found' };
      const error = validateUserFilterName(name, state.filters, id);
      if (error !== null) return { kind: 'error', code: error };
      const updated: LayerUserFilter = Object.freeze({
        ...current,
        name: normalizeUserFilterName(name),
      });
      publish(state.filters.map(filter => (filter.id === id ? updated : filter)));
      return { kind: 'ok', filter: updated };
    },
    reset: () => publish([]),
  };
}

let sharedStore: LayerUserFilterStore | null = null;

/** The chrome's one session user filter store, created on first use. */
export function sharedUserFilterStore(): LayerUserFilterStore {
  if (!sharedStore) sharedStore = createLayerUserFilterStore();
  return sharedStore;
}
export { LAYER_FILTER_OPERATORS, LAYER_USER_FILTER_PROPERTIES, filterLayersByUserFilter, layerColorToken, layerFilterOperatorSpec, layerFilterPropertySpec, matchesUserFilter, matchesUserFilterCondition, matchesUserFilterRow, matchesWildcard, normalizeUserFilterName, parseBooleanValue, previewUserFilter, userFilterErrorKey, validateUserFilterCondition, validateUserFilterDefinition, validateUserFilterInput, validateUserFilterName, wildcardRegExp } from "./property-id.ts";
export type { LayerFilterCondition, LayerFilterOperatorId, LayerFilterOperatorSpec, LayerFilterPropertyId, LayerFilterPropertySpec, LayerFilterValueKind, LayerUserFilter, LayerUserFilterDefinition, LayerUserFilterErrorCode, LayerUserFilterInput, LayerUserFilterMutationResult, LayerUserFilterRow, LayerUserFilterStore, LayerUserFilterStoreState, UserFilterPreview } from "./property-id.ts";
