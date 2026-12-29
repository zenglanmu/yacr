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
import { ENTITY_INFO_FIELD_SPECS, ENTITY_INFO_TABS, ENTITY_INFO_TAG_CONFIRM_MS, ENTITY_INFO_TAG_CONFIRM_POLLS, entityInfoAttributes, entityInfoFieldTitleKey, entityInfoFields, entityInfoLayerName, entityInfoSummary, entityInfoTabForKey, entityInfoTabLabelKey, entityInfoTagChoices, entityInfoTagErrorReason, entityInfoTagFailureText, entityInfoTagField, entityInfoTagMessageKey, entityInfoTagOptions, entityInfoTagSettlement, entityInfoTagStatusError, entityInfoTagTitleKey, entityInfoTypeValue, entityRowValue } from "./field-id.ts";
import type { EntityInfoAttribute, EntityInfoField, EntityInfoFieldId, EntityInfoFieldSpec, EntityInfoFieldState, EntityInfoPreview, EntityInfoSummary, EntityInfoTab, EntityInfoTagFailure, EntityInfoTagField, EntityInfoTagLayerState, EntityInfoTagOption, EntityInfoTagSettlement, EntityInfoTagStatus, EntityInfoTagStatusSnapshot, EntityInfoTagWrite } from "./field-id.ts";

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
export { ENTITY_INFO_FIELD_SPECS, ENTITY_INFO_TABS, ENTITY_INFO_TAG_CONFIRM_MS, ENTITY_INFO_TAG_CONFIRM_POLLS, entityInfoAttributes, entityInfoFieldTitleKey, entityInfoFields, entityInfoLayerName, entityInfoSummary, entityInfoTabForKey, entityInfoTabLabelKey, entityInfoTagChoices, entityInfoTagErrorReason, entityInfoTagFailureText, entityInfoTagField, entityInfoTagMessageKey, entityInfoTagOptions, entityInfoTagSettlement, entityInfoTagStatusError, entityInfoTagTitleKey, entityInfoTypeValue, entityRowValue } from "./field-id.ts";
export type { EntityInfoAttribute, EntityInfoField, EntityInfoFieldId, EntityInfoFieldSpec, EntityInfoFieldState, EntityInfoPreview, EntityInfoSummary, EntityInfoTab, EntityInfoTagFailure, EntityInfoTagField, EntityInfoTagLayerState, EntityInfoTagOption, EntityInfoTagSettlement, EntityInfoTagStatus, EntityInfoTagStatusSnapshot, EntityInfoTagWrite } from "./field-id.ts";
