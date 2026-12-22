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
    }));
}

/** Neutral title key for an empty or mixed official field. */
export function entityInfoFieldTitleKey(state: EntityInfoFieldState): string | null {
  if (state === 'mixed') return 'concept.entity_info.mixed';
  if (state === 'absent') return 'concept.entity_info.unavailable';
  return null;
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
