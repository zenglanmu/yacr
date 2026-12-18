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

/** The real `LayerRow` property ids the dialog can filter on. */
export type LayerFilterPropertyId =
  | 'name'
  | 'on'
  | 'freeze'
  | 'lock'
  | 'plot'
  | 'color'
  | 'linetype'
  | 'lineweight'
  | 'transparency'
  | 'used';

/** The operator ids every property chooses from (filtered per property). */
export type LayerFilterOperatorId =
  | 'equals'
  | 'not_equals'
  | 'lt'
  | 'lte'
  | 'gt'
  | 'gte';

/** The value-editor/validator family of one property. */
export type LayerFilterValueKind = 'text' | 'color' | 'boolean' | 'number';

/** One property in the definition rows. */
export interface LayerFilterPropertySpec {
  readonly id: LayerFilterPropertyId;
  /** The catalog key for the property label. */
  readonly labelKey: string;
  readonly kind: LayerFilterValueKind;
  /** The operators this property accepts, in dropdown order. */
  readonly operators: readonly LayerFilterOperatorId[];
  /** `true` for a property outside the 2024 dialog's own vocabulary. */
  readonly extension?: boolean;
}

/** One operator option in the definition rows. */
export interface LayerFilterOperatorSpec {
  readonly id: LayerFilterOperatorId;
  /** The catalog key for the operator label. */
  readonly labelKey: string;
  readonly symbol: string;
}

const TEXT_OPERATORS: readonly LayerFilterOperatorId[] = Object.freeze(['equals', 'not_equals']);
const BOOLEAN_OPERATORS: readonly LayerFilterOperatorId[] = Object.freeze(['equals', 'not_equals']);
const NUMBER_OPERATORS: readonly LayerFilterOperatorId[] = Object.freeze([
  'equals', 'not_equals', 'lt', 'lte', 'gt', 'gte',
]);

/** The operator vocabulary, in dropdown order. */
export const LAYER_FILTER_OPERATORS: readonly LayerFilterOperatorSpec[] = Object.freeze([
  Object.freeze({ id: 'equals', labelKey: 'layers.filter_props.operator.equals', symbol: '=' }),
  Object.freeze({ id: 'not_equals', labelKey: 'layers.filter_props.operator.not_equals', symbol: '<>' }),
  Object.freeze({ id: 'lt', labelKey: 'layers.filter_props.operator.lt', symbol: '<' }),
  Object.freeze({ id: 'lte', labelKey: 'layers.filter_props.operator.lte', symbol: '<=' }),
  Object.freeze({ id: 'gt', labelKey: 'layers.filter_props.operator.gt', symbol: '>' }),
  Object.freeze({ id: 'gte', labelKey: 'layers.filter_props.operator.gte', symbol: '>=' }),
]);

/** The property vocabulary, in the dialog's presentation order. */
export const LAYER_USER_FILTER_PROPERTIES: readonly LayerFilterPropertySpec[] = Object.freeze([
  Object.freeze({ id: 'name', labelKey: 'layers.filter_props.property.name', kind: 'text', operators: TEXT_OPERATORS }),
  Object.freeze({ id: 'on', labelKey: 'layers.filter_props.property.on', kind: 'boolean', operators: BOOLEAN_OPERATORS }),
  Object.freeze({ id: 'freeze', labelKey: 'layers.filter_props.property.freeze', kind: 'boolean', operators: BOOLEAN_OPERATORS }),
  Object.freeze({ id: 'lock', labelKey: 'layers.filter_props.property.lock', kind: 'boolean', operators: BOOLEAN_OPERATORS }),
  Object.freeze({ id: 'plot', labelKey: 'layers.filter_props.property.plot', kind: 'boolean', operators: BOOLEAN_OPERATORS }),
  Object.freeze({ id: 'color', labelKey: 'layers.filter_props.property.color', kind: 'color', operators: TEXT_OPERATORS }),
  Object.freeze({ id: 'linetype', labelKey: 'layers.filter_props.property.linetype', kind: 'text', operators: TEXT_OPERATORS }),
  Object.freeze({ id: 'lineweight', labelKey: 'layers.filter_props.property.lineweight', kind: 'number', operators: NUMBER_OPERATORS }),
  Object.freeze({ id: 'transparency', labelKey: 'layers.filter_props.property.transparency', kind: 'number', operators: NUMBER_OPERATORS }),
  Object.freeze({ id: 'used', labelKey: 'layers.filter_props.property.used', kind: 'boolean', operators: BOOLEAN_OPERATORS, extension: true }),
]);

/** Look up one property spec (or `undefined` for a stale/unknown id). */
export function layerFilterPropertySpec(id: string): LayerFilterPropertySpec | undefined {
  return LAYER_USER_FILTER_PROPERTIES.find(property => property.id === id);
}

/** Look up one operator spec (or `undefined` for a stale/unknown id). */
export function layerFilterOperatorSpec(id: string): LayerFilterOperatorSpec | undefined {
  return LAYER_FILTER_OPERATORS.find(operator => operator.id === id);
}

/** One property/operator/value condition inside a definition line. */
export interface LayerFilterCondition {
  readonly id: string;
  readonly property: LayerFilterPropertyId;
  readonly operator: LayerFilterOperatorId;
  readonly value: string;
}

/** One definition line: its conditions are ANDed. */
export interface LayerUserFilterRow {
  readonly id: string;
  readonly conditions: readonly LayerFilterCondition[];
}

/** A stored session user filter (name plus OR-ed definition lines). */
export interface LayerUserFilter {
  readonly id: string;
  readonly name: string;
  readonly rows: readonly LayerUserFilterRow[];
}

/** The part of a filter matching reads. */
export interface LayerUserFilterDefinition {
  readonly rows: readonly LayerUserFilterRow[];
}

/** The local validation/store refusal codes, each with a catalog key. */
export type LayerUserFilterErrorCode =
  | 'name_empty'
  | 'name_duplicate'
  | 'definition_empty'
  | 'row_empty'
  | 'property_unknown'
  | 'operator_not_allowed'
  | 'value_invalid'
  | 'not_found';

/** The catalog key naming one refusal code. */
export function userFilterErrorKey(code: LayerUserFilterErrorCode): string {
  return `layers.filter_props.error.${code}`;
}

/** Trim the user-entered filter name. */
export function normalizeUserFilterName(name: string): string {
  return name.trim();
}

/** Parse a boolean value token the dialog or a typed value can carry. */
export function parseBooleanValue(raw: string): boolean | null {
  const token = raw.trim().toLowerCase().replace(/\s+/g, ' ').replace(/_/g, ' ');
  switch (token) {
    case 'true': case 'on': case 'yes': case '1': case 'frozen': case 'locked': case 'plotted':
      return true;
    case 'false': case 'off': case 'no': case '0': case 'thawed': case 'unlocked': case 'not plotted': case 'unplotted':
      return false;
    default:
      return null;
  }
}

function escapeRegExp(text: string): string {
  return text.replace(/[.*+?^${}()|[\]\\]/g, '\\$&');
}

/** Compile one AutoCAD-style wildcard pattern (`*` any run, `?` one char). */
export function wildcardRegExp(pattern: string): RegExp {
  let source = '^';
  for (const character of pattern) {
    if (character === '*') source += '.*';
    else if (character === '?') source += '.';
    else source += escapeRegExp(character);
  }
  return new RegExp(`${source}$`, 'i');
}

/** Case-insensitive wildcard match against one text token. */
export function matchesWildcard(text: string, pattern: string): boolean {
  return wildcardRegExp(pattern.trim()).test(text);
}

/** The color text a preview row shows: ACI index first, else `#rrggbb`. */
export function layerColorToken(row: Pick<LayerRow, 'color'>): string {
  const aci = row.color?.aci;
  if (typeof aci === 'number' && Number.isFinite(aci)) return String(aci);
  return typeof row.color?.rgb === 'string' ? row.color.rgb : '';
}

function lineweightSymbolic(raw: string): string | null {
  const token = raw.trim().toLowerCase();
  return token === 'bylayer' || token === 'default' ? token : null;
}

function lineweightMillimetres(raw: string): number | null {
  const token = raw.trim();
  if (lineweightSymbolic(token) !== null) return null;
  if (!/^\d+$/.test(token)) return null;
  return Number(token) / 100;
}

function readBooleanProperty(row: LayerRow, property: LayerFilterPropertyId): boolean {
  switch (property) {
    case 'on': return row.off !== true;
    case 'freeze': return row.frozen === true;
    case 'lock': return row.locked === true;
    case 'plot': return row.plottable === true;
    case 'used': return row.used === true;
    default: return false;
  }
}

function validConditionValue(condition: LayerFilterCondition, spec: LayerFilterPropertySpec): boolean {
  const value = condition.value.trim();
  if (value.length === 0) return false;
  switch (spec.kind) {
    case 'text':
      return true;
    case 'boolean':
      return parseBooleanValue(value) !== null;
    case 'color': {
      if (value.includes('*') || value.includes('?')) return true;
      if (/^#[0-9a-fA-F]{6}$/.test(value)) return true;
      if (/^\d+$/.test(value)) {
        const aci = Number(value);
        return Number.isInteger(aci) && aci >= 0 && aci <= 255;
      }
      return false;
    }
    case 'number': {
      if (spec.id === 'lineweight') {
        if (lineweightSymbolic(value) !== null) {
          return condition.operator === 'equals' || condition.operator === 'not_equals';
        }
        if (!/^\d+(?:\.\d+)?$/.test(value)) return false;
        return Number(value) <= 2.11 + 1e-9;
      }
      if (!/^\d+$/.test(value)) return false;
      const percent = Number(value);
      return Number.isInteger(percent) && percent >= 0 && percent <= 100;
    }
  }
}

/** Validate one definition condition; `null` means it can be evaluated. */
export function validateUserFilterCondition(condition: LayerFilterCondition): LayerUserFilterErrorCode | null {
  const spec = layerFilterPropertySpec(condition.property);
  if (!spec) return 'property_unknown';
  if (!spec.operators.includes(condition.operator)) return 'operator_not_allowed';
  if (!validConditionValue(condition, spec)) return 'value_invalid';
  return null;
}

/** Validate the whole definition (non-empty lines, valid conditions). */
export function validateUserFilterDefinition(rows: readonly LayerUserFilterRow[]): LayerUserFilterErrorCode | null {
  if (rows.length === 0) return 'definition_empty';
  for (const row of rows) {
    if (row.conditions.length === 0) return 'row_empty';
    for (const condition of row.conditions) {
      const error = validateUserFilterCondition(condition);
      if (error !== null) return error;
    }
  }
  return null;
}

/** Validate a filter name against the session list (case-insensitive unique). */
export function validateUserFilterName(
  name: string,
  existing: readonly LayerUserFilter[],
  excludeId: string | null = null,
): LayerUserFilterErrorCode | null {
  const trimmed = normalizeUserFilterName(name);
  if (trimmed.length === 0) return 'name_empty';
  const key = trimmed.toLowerCase();
  if (existing.some(filter => filter.id !== excludeId && filter.name.trim().toLowerCase() === key)) {
    return 'name_duplicate';
  }
  return null;
}

/** Validate name + definition for a create/update request. */
export function validateUserFilterInput(
  name: string,
  rows: readonly LayerUserFilterRow[],
  existing: readonly LayerUserFilter[],
  excludeId: string | null = null,
): LayerUserFilterErrorCode | null {
  return validateUserFilterName(name, existing, excludeId) ?? validateUserFilterDefinition(rows);
}

function compareNumbers(operator: LayerFilterOperatorId, actual: number, expected: number): boolean {
  switch (operator) {
    case 'equals': return Math.abs(actual - expected) < 1e-9;
    case 'not_equals': return Math.abs(actual - expected) >= 1e-9;
    case 'lt': return actual < expected;
    case 'lte': return actual <= expected;
    case 'gt': return actual > expected;
    case 'gte': return actual >= expected;
    default: return false;
  }
}

function matchesTextCondition(row: LayerRow, property: LayerFilterPropertyId, value: string): boolean {
  switch (property) {
    case 'name': return matchesWildcard(row.name, value);
    case 'linetype': return matchesWildcard(row.linetype ?? '', value);
    default: return false;
  }
}

function matchesColorCondition(row: LayerRow, value: string): boolean {
  const tokens: string[] = [];
  const aci = row.color?.aci;
  if (typeof aci === 'number' && Number.isFinite(aci)) tokens.push(String(aci));
  if (typeof row.color?.rgb === 'string' && row.color.rgb.length > 0) tokens.push(row.color.rgb);
  return tokens.some(token => matchesWildcard(token, value));
}

/** Whether one layer row matches one condition (invalid conditions match nothing). */
export function matchesUserFilterCondition(row: LayerRow, condition: LayerFilterCondition): boolean {
  if (validateUserFilterCondition(condition) !== null) return false;
  const spec = layerFilterPropertySpec(condition.property);
  if (!spec) return false;
  const value = condition.value.trim();
  if (spec.kind === 'boolean') {
    const expected = parseBooleanValue(value);
    if (expected === null) return false;
    const actual = readBooleanProperty(row, spec.id);
    return condition.operator === 'equals' ? actual === expected : actual !== expected;
  }
  if (spec.id === 'name' || spec.id === 'linetype') {
    const matched = matchesTextCondition(row, spec.id, value);
    return condition.operator === 'equals' ? matched : !matched;
  }
  if (spec.id === 'color') {
    const matched = matchesColorCondition(row, value);
    return condition.operator === 'equals' ? matched : !matched;
  }
  if (spec.id === 'lineweight') {
    const symbolValue = lineweightSymbolic(value);
    if (symbolValue !== null) {
      const matched = lineweightSymbolic(row.lineweight ?? '') === symbolValue;
      return condition.operator === 'equals' ? matched : !matched;
    }
    const expected = Number(value);
    if (!Number.isFinite(expected)) return false;
    const actual = lineweightMillimetres(row.lineweight ?? '');
    if (actual === null) return condition.operator === 'not_equals';
    return compareNumbers(condition.operator, actual, expected);
  }
  if (spec.id === 'transparency') {
    const expected = Number(value);
    if (!Number.isFinite(expected)) return false;
    const raw = (row.transparency ?? '').trim();
    const actual = /^\d+(?:\.\d+)?$/.test(raw) ? Number(raw) : null;
    if (actual === null) return condition.operator === 'not_equals';
    return compareNumbers(condition.operator, actual, expected);
  }
  return false;
}

/** Whether a row matches one definition line: all its conditions are ANDed. */
export function matchesUserFilterRow(row: LayerRow, filterRow: LayerUserFilterRow): boolean {
  if (filterRow.conditions.length === 0) return false;
  return filterRow.conditions.every(condition => matchesUserFilterCondition(row, condition));
}

/** Whether a row matches a filter: any definition line matches (logical OR). */
export function matchesUserFilter(
  row: LayerRow,
  filter: LayerUserFilterDefinition | LayerUserFilter | null | undefined,
): boolean {
  if (!filter || filter.rows.length === 0) return false;
  return filter.rows.some(line => matchesUserFilterRow(row, line));
}

/** Apply one user filter to a row list without mutating the input. */
export function filterLayersByUserFilter(
  rows: readonly LayerRow[],
  filter: LayerUserFilterDefinition | LayerUserFilter | null | undefined,
): LayerRow[] {
  if (!filter || validateUserFilterDefinition(filter.rows) !== null) return [];
  return rows.filter(row => matchesUserFilter(row, filter));
}

/** One preview computation: validity, total match count and bounded rows. */
export interface UserFilterPreview {
  readonly valid: boolean;
  readonly matchedRows: readonly LayerRow[];
  /** How many rows matched before the display limit was applied. */
  readonly matched: number;
  readonly total: number;
  readonly limit: number;
  readonly truncated: boolean;
}

/** Compute the dialog preview from the session layer rows and a draft definition. */
export function previewUserFilter(
  rows: readonly LayerRow[],
  definition: LayerUserFilterDefinition,
  limit = 10,
): UserFilterPreview {
  if (validateUserFilterDefinition(definition.rows) !== null) {
    return { valid: false, matchedRows: [], matched: 0, total: rows.length, limit, truncated: false };
  }
  const matchedRows = filterLayersByUserFilter(rows, definition);
  return {
    valid: true,
    matchedRows: matchedRows.slice(0, limit),
    matched: matchedRows.length,
    total: rows.length,
    limit,
    truncated: matchedRows.length > limit,
  };
}

/** Normalize a draft definition into immutable store rows (trimmed values). */
function copyDefinitionRows(rows: readonly LayerUserFilterRow[]): LayerUserFilterRow[] {
  return rows.map(row => Object.freeze({
    id: row.id,
    conditions: Object.freeze(row.conditions.map(condition => Object.freeze({
      id: condition.id,
      property: condition.property,
      operator: condition.operator,
      value: condition.value.trim(),
    }))),
  }));
}

/** The session user filter store's published snapshot. */
export interface LayerUserFilterStoreState {
  readonly filters: readonly LayerUserFilter[];
}

/** The name + definition a create/update request carries. */
export interface LayerUserFilterInput {
  readonly name: string;
  readonly rows: readonly LayerUserFilterRow[];
}

/** One mutation outcome: the saved filter or the local refusal code. */
export type LayerUserFilterMutationResult =
  | { readonly kind: 'ok'; readonly filter: LayerUserFilter }
  | { readonly kind: 'error'; readonly code: LayerUserFilterErrorCode };

/** The session-only user layer filter store (in-memory, subscribable). */
export interface LayerUserFilterStore {
  getState: () => LayerUserFilterStoreState;
  subscribe: (listener: () => void) => () => void;
  create: (input: LayerUserFilterInput) => LayerUserFilterMutationResult;
  update: (id: string, input: LayerUserFilterInput) => LayerUserFilterMutationResult;
  remove: (id: string) => boolean;
  rename: (id: string, name: string) => LayerUserFilterMutationResult;
  reset: () => void;
}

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
