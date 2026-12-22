// Pure projection of the validated selection block into the Entity Info panel.
//
// The host's `selection.rows` are the only source of truth: mapped official
// fields keep the row's real value, a mixed row stays mixed, and a field the
// host did not report stays absent (the component renders it as an empty,
// disabled field rather than inventing a value). Translations stay out of this
// module: labels carry catalog keys and values are the host's own strings.
import type { CatalogTranslate } from '../../properties/property-labels.ts';
import { propertyRowLabel } from '../../properties/property-labels.ts';
import type { CadSelection, PropertyRowKind, SelectionPropertyRow } from '../../cad/selection-wire.ts';
import type { Translator } from '../../i18n.ts';
import type { LayerRow, LayersError, LayersPhase } from '../../layers/layers-wire.ts';

/** The four official Info-tab field names this panel maps onto real rows. */
export type EntityInfoFieldId = 'tag' | 'instance' | 'definition' | 'type';

export interface EntityInfoFieldSpec {
  readonly id: EntityInfoFieldId;
  readonly rowKey: string;
  readonly labelKey: string;
}

/**
 * Source row key → official field name. `layer` is the host's Tag row, `block`
 * is the component definition, `instance` is the instance name and `type` is
 * the entity/classification type. The order follows the official Info tab.
 */
export const ENTITY_INFO_FIELD_SPECS: readonly EntityInfoFieldSpec[] = [
  { id: 'tag', rowKey: 'layer', labelKey: 'concept.entity_info.field_tag' },
  { id: 'instance', rowKey: 'instance', labelKey: 'concept.entity_info.field_instance' },
  { id: 'definition', rowKey: 'block', labelKey: 'concept.entity_info.field_definition' },
  { id: 'type', rowKey: 'type', labelKey: 'concept.entity_info.field_type' },
];

export type EntityInfoFieldState = 'value' | 'mixed' | 'absent';

export interface EntityInfoField {
  readonly id: EntityInfoFieldId;
  readonly rowKey: string;
  readonly labelKey: string;
  readonly value: string | null;
  readonly state: EntityInfoFieldState;
}

/**
 * The display text of one row: `null` for a mixed row or a blank value, which
 * the panel renders as an em dash instead of an empty string.
 */
export function entityRowValue(row: SelectionPropertyRow): string | null {
  if (row.mixed || row.value === null) return null;
  return row.value.trim() === '' ? null : row.value;
}

/** The official Info-tab fields resolved against the real selection rows. */
export function entityInfoFields(rows: readonly SelectionPropertyRow[]): EntityInfoField[] {
  return ENTITY_INFO_FIELD_SPECS.map(spec => {
    const row = rows.find(entry => entry.key === spec.rowKey);
    if (row === undefined) return { ...spec, value: null, state: 'absent' };
    if (row.mixed) return { ...spec, value: null, state: 'mixed' };
    const value = entityRowValue(row);
    if (value === null) return { ...spec, value: null, state: 'absent' };
    return { ...spec, value, state: 'value' };
  });
}

/** The real type value when every selected entity agrees, else `null`. */
export function entityInfoTypeValue(rows: readonly SelectionPropertyRow[]): string | null {
  const row = rows.find(entry => entry.key === 'type');
  if (row === undefined) return null;
  return entityRowValue(row);
}

export interface EntityInfoAttribute {
  readonly key: string;
  readonly label: string;
  readonly value: string | null;
  readonly mixed: boolean;
  readonly editable: boolean;
  readonly kind: PropertyRowKind;
  /** The host row's real allowed values (empty when the key has no option list). */
  readonly options: readonly string[];
}

/**
 * The remaining real rows (everything not consumed by an official field),
 * labeled through `propertyRowLabel`; a dynamic row keeps its source-provided
 * `label` verbatim.
 */
export function entityInfoAttributes(
  t: CatalogTranslate,
  rows: readonly SelectionPropertyRow[],
): EntityInfoAttribute[] {
  const mapped = new Set<string>(ENTITY_INFO_FIELD_SPECS.map(spec => spec.rowKey));
  return rows
    .filter(row => !mapped.has(row.key))
    .map(row => ({
      key: row.key,
      label: typeof row.label === 'string' && row.label.trim() !== ''
        ? row.label
        : propertyRowLabel(t, row.key),
      value: entityRowValue(row),
      mixed: row.mixed,
      editable: row.editable,
      kind: row.kind,
      options: row.options,
    }));
}

/** Neutral title key for an empty or mixed official field. */
export function entityInfoFieldTitleKey(state: EntityInfoFieldState): string | null {
  if (state === 'mixed') return 'concept.entity_info.mixed';
  if (state === 'absent') return 'concept.entity_info.unavailable';
  return null;
}

/**
 * The bare layer name behind the host's `layer` row display text.
 *
 * The host formats the row as `name (id)` (for example `WALLS (1)`), while the
 * layer table's option names and the `layer` write grammar both use the bare
 * name. A value that does not carry that suffix is returned trimmed as-is.
 */
export function entityInfoLayerName(value: string | null | undefined): string | null {
  if (typeof value !== 'string') return null;
  const trimmed = value.trim();
  if (trimmed === '') return null;
  const match = /^(.*) \(\d+\)$/.exec(trimmed);
  const name = match !== null ? match[1].trim() : trimmed;
  return name === '' ? null : name;
}

/** One real tag choice mapped from a host layer row. */
export interface EntityInfoTagOption {
  /** The layer/tag name used by both the picker and the `layer` write grammar. */
  readonly name: string;
  /** The host-reported `#rrggbb` colour, or `null` when the row has none. */
  readonly color: string | null;
  /** Whether the host marks this row as the drawing's current layer. */
  readonly active: boolean;
}

/**
 * Map the host's layer rows onto tag choices, preserving the host's row order.
 * A blank or repeated name is skipped; a missing or malformed colour becomes
 * `null` instead of an invented swatch.
 */
export function entityInfoTagOptions(layers: readonly LayerRow[]): EntityInfoTagOption[] {
  const seen = new Set<string>();
  const options: EntityInfoTagOption[] = [];
  for (const layer of layers) {
    if (typeof layer?.name !== 'string') continue;
    const name = layer.name;
    if (name.trim() === '' || seen.has(name)) continue;
    seen.add(name);
    const rgb = layer.color?.rgb;
    const color = typeof rgb === 'string' && /^#[0-9a-fA-F]{6}$/.test(rgb) ? rgb.toLowerCase() : null;
    options.push({ name, color, active: layer.current === true });
  }
  return options;
}

/**
 * Keep the real current tag selectable even when the layer table snapshot does
 * not contain it (a stale table read). The current name comes from the
 * selection row, never from a guessed neighbouring name.
 */
export function entityInfoTagChoices(
  options: readonly EntityInfoTagOption[],
  current: string | null,
): EntityInfoTagOption[] {
  const choices = options.slice();
  if (current !== null && !choices.some(option => option.name === current)) {
    choices.unshift({ name: current, color: null, active: false });
  }
  return choices;
}

/** The Tag field's combined selection-row / layer-table state. */
export type EntityInfoTagStatus =
  | 'ready'
  | 'loading'
  | 'waiting'
  | 'empty'
  | 'read_failed'
  | 'unavailable'
  | 'mixed'
  | 'read_only';

/** The layer-table facts the Tag field needs (the store's published state). */
export interface EntityInfoTagLayerState {
  readonly phase: LayersPhase;
  readonly layers: readonly LayerRow[];
  readonly error: LayersError | null;
}

/** The Tag field's resolved model. */
export interface EntityInfoTagField {
  readonly status: EntityInfoTagStatus;
  /** True only when the selection row is writable and real choices are ready. */
  readonly editable: boolean;
  /** The bare current layer name for the select value and the write call. */
  readonly current: string | null;
  /** The host's own display value for the row (for example `WALLS (1)`). */
  readonly display: string | null;
  readonly choices: EntityInfoTagOption[];
  readonly titleKey: string | null;
  /** The host's read failure reason, reported verbatim when one exists. */
  readonly readError: string | null;
}

/**
 * Resolve the Entity Info Tag field from the validated selection rows and the
 * real layer table state.
 *
 * The selection row decides whether a tag may be written: it must exist, be
 * unmixed, carry a non-blank value and be marked editable by the host. Only
 * then does the layer table decide whether the choice list is ready. A failed
 * or empty layer read disables the control and keeps the real current value;
 * it never fabricates an option.
 */
export function entityInfoTagField(
  rows: readonly SelectionPropertyRow[],
  table: EntityInfoTagLayerState,
): EntityInfoTagField {
  const row = rows.find(entry => entry.key === 'layer');
  if (row === undefined) {
    return {
      status: 'unavailable',
      editable: false,
      current: null,
      display: null,
      choices: [],
      titleKey: entityInfoTagTitleKey('unavailable'),
      readError: null,
    };
  }
  if (row.mixed) {
    return {
      status: 'mixed',
      editable: false,
      current: null,
      display: null,
      choices: [],
      titleKey: entityInfoTagTitleKey('mixed'),
      readError: null,
    };
  }
  const display = entityRowValue(row);
  if (display === null) {
    return {
      status: 'unavailable',
      editable: false,
      current: null,
      display: null,
      choices: [],
      titleKey: entityInfoTagTitleKey('unavailable'),
      readError: null,
    };
  }
  const current = entityInfoLayerName(display);
  if (current === null) {
    return {
      status: 'unavailable',
      editable: false,
      current: null,
      display,
      choices: [],
      titleKey: entityInfoTagTitleKey('unavailable'),
      readError: null,
    };
  }
  if (row.editable !== true) {
    return {
      status: 'read_only',
      editable: false,
      current,
      display,
      choices: entityInfoTagChoices([], current),
      titleKey: entityInfoTagTitleKey('read_only'),
      readError: null,
    };
  }
  if (table.phase === 'idle' || table.phase === 'loading') {
    return {
      status: 'loading',
      editable: false,
      current,
      display,
      choices: entityInfoTagChoices([], current),
      titleKey: entityInfoTagTitleKey('loading'),
      readError: null,
    };
  }
  if (table.phase === 'waiting') {
    return {
      status: 'waiting',
      editable: false,
      current,
      display,
      choices: entityInfoTagChoices([], current),
      titleKey: entityInfoTagTitleKey('waiting'),
      readError: null,
    };
  }
  const options = entityInfoTagOptions(table.layers);
  const readError = table.error !== null && typeof table.error.reason === 'string'
    && table.error.reason.trim() !== ''
    ? table.error.reason
    : null;
  if (options.length === 0) {
    const status: EntityInfoTagStatus = table.phase === 'error' || readError !== null
      ? 'read_failed'
      : 'empty';
    return {
      status,
      editable: false,
      current,
      display,
      choices: entityInfoTagChoices([], current),
      titleKey: entityInfoTagTitleKey(status),
      readError,
    };
  }
  return {
    status: 'ready',
    editable: true,
    current,
    display,
    choices: entityInfoTagChoices(options, current),
    titleKey: entityInfoTagTitleKey('ready'),
    readError,
  };
}

/** Neutral title key for one Tag field state, or `null` when the field has its value title. */
export function entityInfoTagTitleKey(status: EntityInfoTagStatus): string | null {
  switch (status) {
    case 'unavailable': return 'concept.entity_info.unavailable';
    case 'mixed': return 'concept.entity_info.mixed';
    case 'read_only': return 'concept.entity_info.tag_read_only';
    case 'loading': return 'concept.entity_info.tag_loading';
    case 'waiting': return 'concept.entity_info.tag_waiting';
    case 'empty': return 'concept.entity_info.tag_empty';
    case 'read_failed': return 'concept.entity_info.tag_read_failed';
    case 'ready': return null;
  }
}

/** Inline status copy for a Tag field state that is still loading or unavailable. */
export function entityInfoTagMessageKey(status: EntityInfoTagStatus): string | null {
  switch (status) {
    case 'loading': return 'concept.entity_info.tag_loading';
    case 'waiting': return 'concept.entity_info.tag_waiting';
    case 'empty': return 'concept.entity_info.tag_empty';
    case 'read_failed': return 'concept.entity_info.tag_read_failed';
    default: return null;
  }
}

/** One queued or confirmed tag write's facts (kept pure for settlement tests). */
export interface EntityInfoTagWrite {
  readonly target: string;
  readonly documentLabel: string | null;
  readonly selectionKey: string | null;
  readonly errorAtStart: string | null;
  readonly polls: number;
}

/** The status-poll facts a queued tag write is settled against. */
export interface EntityInfoTagStatusSnapshot {
  readonly documentLabel: string | null;
  readonly selectionKey: string | null;
  readonly rows: readonly SelectionPropertyRow[];
  readonly error: unknown;
}

/** What one host status answer means for the queued tag write. */
export type EntityInfoTagSettlement =
  | { readonly kind: 'confirmed' }
  | { readonly kind: 'selection_changed' }
  | { readonly kind: 'refused'; readonly reason: string }
  | { readonly kind: 'unconfirmed' }
  | { readonly kind: 'waiting' };

/** How many host status polls a queued tag write is waited for before it is called unconfirmed. */
export const ENTITY_INFO_TAG_CONFIRM_POLLS = 8;

/** The wall-clock cap for a queued tag write when the host stops publishing status. */
export const ENTITY_INFO_TAG_CONFIRM_MS = 3000;

/** The raw host `property.*`/`popup.*` error text, or `null` for any other status error. */
export function entityInfoTagStatusError(error: unknown): string | null {
  if (error === null || error === undefined) return null;
  const text = typeof error === 'string' ? error.trim() : String(error).trim();
  if (text === '') return null;
  return /^(?:property|popup)\./.test(text) ? text : null;
}

/** The host reason for a refused tag write, with a stable fallback when none was delivered. */
export function entityInfoTagErrorReason(error: unknown): string {
  if (typeof error === 'string' && error.trim() !== '') return error.trim();
  if (error !== null && error !== undefined) {
    const text = String(error).trim();
    if (text !== '') return text;
  }
  return 'property.write_failed';
}

/**
 * Settle a queued tag write against one host status answer.
 *
 * The host's own layer row confirms the write when its bare name equals the
 * target. A new `property.*`/`popup.*` status error refuses it in the host's
 * words, a selection/document change abandons it, and a write the host never
 * confirms is reported as unconfirmed instead of being shown as success.
 */
export function entityInfoTagSettlement(
  write: EntityInfoTagWrite,
  status: EntityInfoTagStatusSnapshot,
  maxPolls: number = ENTITY_INFO_TAG_CONFIRM_POLLS,
): EntityInfoTagSettlement {
  if (status.documentLabel !== write.documentLabel || status.selectionKey !== write.selectionKey) {
    return { kind: 'selection_changed' };
  }
  const row = status.rows.find(entry => entry.key === 'layer');
  const current = row !== undefined && !row.mixed ? entityInfoLayerName(entityRowValue(row)) : null;
  if (current !== null && current === write.target) return { kind: 'confirmed' };
  const reason = entityInfoTagStatusError(status.error);
  if (reason !== null && reason !== write.errorAtStart) return { kind: 'refused', reason };
  if (write.polls + 1 > maxPolls) return { kind: 'unconfirmed' };
  return { kind: 'waiting' };
}

/** One failed tag write: the host's own refusal text or the local unconfirmed state. */
export interface EntityInfoTagFailure {
  readonly kind: 'host' | 'unconfirmed';
  readonly reason: string | null;
}

/** The user-facing failure line for one tag write, keeping the host reason intact. */
export function entityInfoTagFailureText(
  t: Translator,
  failure: EntityInfoTagFailure | null,
): string | null {
  if (failure === null) return null;
  if (failure.kind === 'unconfirmed') return t('concept.entity_info.tag_unconfirmed');
  return t('concept.entity_info.tag_write_failed', { reason: failure.reason ?? '' });
}

/** The Info / Controls tab ids, in tab order. */
export const ENTITY_INFO_TABS = ['info', 'controls'] as const;
export type EntityInfoTab = (typeof ENTITY_INFO_TABS)[number];

export function entityInfoTabLabelKey(tab: EntityInfoTab): string {
  return tab === 'info' ? 'concept.entity_info.tab_info' : 'concept.entity_info.tab_controls';
}

/** Roving-tab keyboard navigation: arrows wrap, Home/End jump to the ends. */
export function entityInfoTabForKey(current: EntityInfoTab, key: string): EntityInfoTab | null {
  const index = ENTITY_INFO_TABS.indexOf(current);
  if (key === 'ArrowRight' || key === 'ArrowDown') {
    return ENTITY_INFO_TABS[(index + 1) % ENTITY_INFO_TABS.length];
  }
  if (key === 'ArrowLeft' || key === 'ArrowUp') {
    return ENTITY_INFO_TABS[(index + ENTITY_INFO_TABS.length - 1) % ENTITY_INFO_TABS.length];
  }
  if (key === 'Home') return ENTITY_INFO_TABS[0];
  if (key === 'End') return ENTITY_INFO_TABS[ENTITY_INFO_TABS.length - 1];
  return null;
}

export interface EntityInfoSummary {
  readonly subject: string | null;
  readonly count: number;
}

/**
 * The summary subject: the agreed type value when the selection has one, else
 * `null` (the component falls back to a generic selection noun).
 */
export function entityInfoSummary(selection: CadSelection): EntityInfoSummary {
  return { subject: entityInfoTypeValue(selection.rows), count: selection.count };
}

export interface EntityInfoPreview {
  readonly kind: 'color' | 'neutral';
  readonly color: string | null;
}

// The unambiguous ACI entries only: basic colours plus the gray ramp. ACI 7
// swaps black/white by background, so it stays neutral instead of guessing.
const ACI_COLORS: Readonly<Record<number, string>> = {
  1: '#ff0000',
  2: '#ffff00',
  3: '#00ff00',
  4: '#00ffff',
  5: '#0000ff',
  6: '#ff00ff',
  8: '#808080',
  9: '#c0c0c0',
  250: '#333333',
  251: '#5b5b5b',
  252: '#848484',
  253: '#adadad',
  254: '#d6d6d6',
  255: '#ffffff',
};

/** The CSS hex colour for a real explicit `color` row value, else `null`. */
export function parseEntityColor(value: string | null | undefined): string | null {
  if (typeof value !== 'string') return null;
  const trimmed = value.trim();
  const hex = /^#([0-9a-fA-F]{6})$/.exec(trimmed);
  if (hex !== null) return `#${hex[1].toLowerCase()}`;
  const aci = /^aci:(\d{1,3})$/.exec(trimmed);
  if (aci !== null) return ACI_COLORS[Number(aci[1])] ?? null;
  return null;
}

/** A colour swatch only when the selection reports an explicit colour; else a neutral tile. */
export function entityInfoPreview(rows: readonly SelectionPropertyRow[]): EntityInfoPreview {
  const row = rows.find(entry => entry.key === 'color');
  if (row !== undefined && !row.mixed) {
    const color = parseEntityColor(row.value);
    if (color !== null) return { kind: 'color', color };
  }
  return { kind: 'neutral', color: null };
}
