// DimStyle Batch A1 (`.ymodel` minor 71) option catalogs and derived controls.
//
// The 12 Batch A1 controls are stored-only in this build: the host stores and
// round-trips them through the DIMSTYLE table and DXF/DWG, but the synthesized
// dimension display does not consume them yet. Pure data/helpers: no React/DOM.
import type { DimStyleDraft } from './dimension-style.ts';

/** `DIMAUNIT` choices (`0..=3`). */
export const DIM_STYLE_ANGULAR_UNIT_FORMAT_OPTIONS: readonly {
  readonly value: string;
  readonly labelKey: string;
}[] = Object.freeze([
  Object.freeze({ value: '0', labelKey: 'dim_style.angular_unit.0' }),
  Object.freeze({ value: '1', labelKey: 'dim_style.angular_unit.1' }),
  Object.freeze({ value: '2', labelKey: 'dim_style.angular_unit.2' }),
  Object.freeze({ value: '3', labelKey: 'dim_style.angular_unit.3' }),
]);

/** `DIMTXTDIRECTION` choices (`false` left-to-right, `true` right-to-left). */
export const DIM_STYLE_TEXT_DIRECTION_OPTIONS: readonly {
  readonly value: string;
  readonly labelKey: string;
}[] = Object.freeze([
  Object.freeze({ value: 'false', labelKey: 'dim_style.text_direction.ltr' }),
  Object.freeze({ value: 'true', labelKey: 'dim_style.text_direction.rtl' }),
]);

/** `DIMTFILL` choices (`0` none, `1` drawing background, `2` custom colour). */
export const DIM_STYLE_TEXT_FILL_OPTIONS: readonly {
  readonly value: string;
  readonly labelKey: string;
}[] = Object.freeze([
  Object.freeze({ value: '0', labelKey: 'dim_style.fill.none' }),
  Object.freeze({ value: '1', labelKey: 'dim_style.fill.background' }),
  Object.freeze({ value: '2', labelKey: 'dim_style.fill.custom' }),
]);

/** Derived official `Text placement` choice from `DIMTMOVE` (`0..=2`). */
export type DimStyleTextPlacement = 'beside' | 'withLeader' | 'withoutLeader' | 'custom';

/** `DIMTMOVE` choices (`0` beside, `1` with leader, `2` without leader). */
export const DIM_STYLE_TEXT_PLACEMENT_OPTIONS: readonly {
  readonly value: Exclude<DimStyleTextPlacement, 'custom'>;
  readonly code: string;
  readonly labelKey: string;
}[] = Object.freeze([
  Object.freeze({
    value: 'beside',
    code: '0',
    labelKey: 'dim_style.text_placement.beside',
  }),
  Object.freeze({
    value: 'withLeader',
    code: '1',
    labelKey: 'dim_style.text_placement.with_leader',
  }),
  Object.freeze({
    value: 'withoutLeader',
    code: '2',
    labelKey: 'dim_style.text_placement.without_leader',
  }),
]);

/** Read the stored `DIMTMOVE` code as the official radio state. */
export function dimStyleTextPlacement(draft: DimStyleDraft): DimStyleTextPlacement {
  const text = String(draft.textMove ?? '').trim();
  if (text === '0') return 'beside';
  if (text === '1') return 'withLeader';
  if (text === '2') return 'withoutLeader';
  return 'custom';
}

/** Apply one official `Text placement` choice to the stored `DIMTMOVE` code. */
export function dimStyleApplyTextPlacement(
  draft: DimStyleDraft,
  placement: Exclude<DimStyleTextPlacement, 'custom'>,
): DimStyleDraft {
  const option = DIM_STYLE_TEXT_PLACEMENT_OPTIONS.find(candidate => candidate.value === placement);
  return option === undefined ? draft : { ...draft, textMove: option.code };
}

/** The two official `DIMAZIN` angle zero-suppression checkboxes. */
export type DimStyleAngularZeroSuppressionBit = 'leading' | 'trailing';

export const DIM_STYLE_ANGULAR_ZERO_SUPPRESSION_OPTIONS: readonly {
  readonly bit: DimStyleAngularZeroSuppressionBit;
  readonly labelKey: string;
}[] = Object.freeze([
  Object.freeze({ bit: 'leading', labelKey: 'dim_style.zero.leading' }),
  Object.freeze({ bit: 'trailing', labelKey: 'dim_style.zero.trailing' }),
]);

function dimStyleAngularZeroCode(draft: DimStyleDraft): number {
  const text = String(draft.angularZeroSuppression ?? '').trim();
  if (!/^[+-]?\d+$/.test(text)) return 0;
  const code = Number(text);
  return Number.isInteger(code) ? code : 0;
}

/** Read the two official angle zero-suppression checkboxes from `DIMAZIN`. */
export function dimStyleAngularZeroSuppressionBits(
  draft: DimStyleDraft,
): Readonly<Record<DimStyleAngularZeroSuppressionBit, boolean>> {
  const code = dimStyleAngularZeroCode(draft);
  return Object.freeze({
    leading: (code & 1) !== 0,
    trailing: (code & 2) !== 0,
  });
}

/**
 * Toggle one angle zero-suppression checkbox, preserving every other bit.
 * `DIMAZIN` is the official 0/1/2/3 combination (0 none, 1 leading, 2 trailing,
 * 3 both), not four independent flags.
 */
export function dimStyleApplyAngularZeroSuppressionBit(
  draft: DimStyleDraft,
  bit: DimStyleAngularZeroSuppressionBit,
  checked: boolean,
): DimStyleDraft {
  const code = dimStyleAngularZeroCode(draft);
  const next = bit === 'leading'
    ? (checked ? code | 1 : code & ~1)
    : (checked ? code | 2 : code & ~2);
  return { ...draft, angularZeroSuppression: String(next) };
}

/**
 * Whether the custom fill colour input is editable: the official dialog only
 * enables it when DIMTFILL selects the custom colour (`2`).
 */
export function dimStyleTextFillColorEnabled(draft: DimStyleDraft): boolean {
  return String(draft.textFill ?? '').trim() === '2';
}
