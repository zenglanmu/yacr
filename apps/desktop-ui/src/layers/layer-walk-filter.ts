// Layer Walk filter model: wildcard validation, list filtering and the
// session-level saved-filter store (pure data, no React/DOM).
//
// The Layer Walk dialog's `Filter` checkbox applies one AutoCAD wildcard
// pattern (`*`, `?`, `#`, `@`, `.`, `~`, `[set]`, backquote escape) on top of
// the search box's local view. The pattern grammar and the case-insensitive
// matching reuse the layers palette's own `layerNamePattern`/`filterLayers`
// helpers, so the two surfaces agree; this module only adds the strict
// whole-pattern validation the Filter field needs (a lone `~` is not a valid
// pattern here) and the observable list of named filters saved in this session.
//
// Saved filters are session-only view state: they never write the drawing and
// never survive a session rebuild. Names are trimmed, case-insensitively
// unique, and saving an existing name replaces its pattern in place.
import { filterLayers, layerNamePattern } from './layers-model.ts';
import type { LayerRow } from './layers-wire.ts';

/** Characters that switch an already-valid pattern to the wildcard compiler. */
const WILDCARD_TRIGGER = /[*?#@.~[\]`]/;
const CONTROL = /[\u0000-\u001f\u007f]/;

/** One named layer filter saved for the current session. */
export interface LayerWalkSavedFilter {
  readonly name: string;
  readonly pattern: string;
}

/** What `save` answers: the stored row, or the catalog key of the refusal. */
export type LayerWalkFilterSaveResult =
  | { readonly kind: 'saved'; readonly filter: LayerWalkSavedFilter; readonly replaced: boolean }
  | { readonly kind: 'error'; readonly errorKey: string };

/** The trimmed wildcard pattern the Filter field carries. */
export function normalizeLayerWalkFilterPattern(value: unknown): string {
  return typeof value === 'string' ? value.trim() : '';
}

/**
 * Whether the Filter field can use this wildcard pattern.
 *
 * An empty pattern is valid (it filters nothing). A control character is
 * refused locally, and a pattern carrying wildcard syntax that the existing
 * `layerNamePattern` compiler cannot build (a lone `~`, for example) is
 * refused too instead of silently falling back to a substring search.
 */
export function layerWalkFilterPatternValid(value: unknown): boolean {
  const pattern = normalizeLayerWalkFilterPattern(value);
  if (pattern === '') return true;
  if (CONTROL.test(pattern)) return false;
  if (WILDCARD_TRIGGER.test(pattern) && layerNamePattern(pattern) === null) return false;
  return true;
}

/**
 * Filter the rows by the wildcard pattern, when the pattern is usable.
 *
 * An empty or invalid pattern filters nothing (the dialog shows the local
 * invalid-pattern sentence instead of pretending the pattern matched nothing).
 * A valid pattern uses the shared case-insensitive `filterLayers` rule.
 */
export function layerWalkFilterRows(
  layers: readonly LayerRow[] | null | undefined,
  pattern: unknown,
): LayerRow[] {
  const rows = Array.isArray(layers) ? layers as LayerRow[] : [];
  const trimmed = normalizeLayerWalkFilterPattern(pattern);
  if (trimmed === '' || !layerWalkFilterPatternValid(trimmed)) return rows;
  return filterLayers(rows, trimmed);
}

/**
 * The visible rows of the Layer Walk list: the search box's local view first,
 * then the wildcard filter when the Filter checkbox is on. The Filter checkbox
 * never changes the keep-set; turning it off leaves the search view intact.
 */
export function layerWalkVisibleRows(
  layers: readonly LayerRow[] | null | undefined,
  search: unknown,
  filterEnabled: boolean,
  filterPattern: unknown,
): LayerRow[] {
  const searched = filterLayers(Array.isArray(layers) ? layers as LayerRow[] : [], search);
  if (filterEnabled !== true) return searched;
  return layerWalkFilterRows(searched, filterPattern);
}

/** A saved filter name, trimmed. */
export function normalizeLayerWalkFilterName(value: unknown): string {
  return typeof value === 'string' ? value.trim() : '';
}

/** Whether a filter name can be stored: non-empty and free of control chars. */
export function layerWalkFilterNameValid(value: unknown): boolean {
  const name = normalizeLayerWalkFilterName(value);
  return name.length > 0 && !CONTROL.test(name);
}

/** Resolve one saved filter by name (case-insensitive), or `null`. */
export function layerWalkFilterNamed(
  filters: readonly LayerWalkSavedFilter[] | null | undefined,
  name: unknown,
): LayerWalkSavedFilter | null {
  const wanted = normalizeLayerWalkFilterName(name).toLowerCase();
  if (wanted === '') return null;
  return (Array.isArray(filters) ? filters : [])
    .find(filter => filter.name.toLowerCase() === wanted) ?? null;
}

/** The observable session store contract the dialog subscribes to. */
export interface LayerWalkFilterStore {
  /** The current immutable snapshot (identity changes only after a mutation). */
  getSnapshot(): readonly LayerWalkSavedFilter[];
  subscribe(listener: () => void): () => void;
  save(name: unknown, pattern: unknown): LayerWalkFilterSaveResult;
  remove(name: unknown): boolean;
  clear(): void;
}

/**
 * Create one isolated saved-filter store.
 *
 * `save` validates both fields before touching the snapshot; a case-insensitive
 * duplicate name replaces that row's pattern in place (reported as
 * `replaced: true`). `remove` answers whether a row was actually removed.
 * Listeners receive one notification per real mutation, never on a no-op.
 */
export function createLayerWalkFilterStore(): LayerWalkFilterStore {
  let snapshot: readonly LayerWalkSavedFilter[] = Object.freeze([]);
  const listeners = new Set<() => void>();
  function publish(next: readonly LayerWalkSavedFilter[]): void {
    snapshot = Object.freeze(next);
    for (const listener of [...listeners]) listener();
  }
  return {
    getSnapshot: () => snapshot,
    subscribe(listener: () => void): () => void {
      listeners.add(listener);
      return () => { listeners.delete(listener); };
    },
    save(rawName: unknown, rawPattern: unknown): LayerWalkFilterSaveResult {
      const name = normalizeLayerWalkFilterName(rawName);
      if (!layerWalkFilterNameValid(name)) {
        return { kind: 'error', errorKey: 'layer_walk.filter_name_invalid' };
      }
      const pattern = normalizeLayerWalkFilterPattern(rawPattern);
      if (pattern === '' || !layerWalkFilterPatternValid(pattern)) {
        return { kind: 'error', errorKey: 'layer_walk.filter_pattern_invalid' };
      }
      const existing = layerWalkFilterNamed(snapshot, name);
      if (existing !== null) {
        const updated: LayerWalkSavedFilter = Object.freeze({ name, pattern });
        publish(snapshot.map(filter => (filter === existing ? updated : filter)));
        return { kind: 'saved', filter: updated, replaced: true };
      }
      const added: LayerWalkSavedFilter = Object.freeze({ name, pattern });
      publish([...snapshot, added]);
      return { kind: 'saved', filter: added, replaced: false };
    },
    remove(rawName: unknown): boolean {
      const wanted = normalizeLayerWalkFilterName(rawName).toLowerCase();
      if (wanted === '') return false;
      const next = snapshot.filter(filter => filter.name.toLowerCase() !== wanted);
      if (next.length === snapshot.length) return false;
      publish(next);
      return true;
    },
    clear(): void {
      if (snapshot.length === 0) return;
      publish([]);
    },
  };
}

/** The chrome's one session-level saved-filter store (never persisted). */
export const sessionLayerWalkFilters: LayerWalkFilterStore = createLayerWalkFilterStore();
