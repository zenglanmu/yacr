// Official Modify Dimension Style layout (7 tabs, group order and
// pending official controls). Pure data: no React/DOM, no host writes.
//
// Every stored host field is referenced by one editable entry (a `field` entry
// or one derived control); official fields the host has no variable for are
// `pending` entries rendered disabled. A raw field covered by a derived control
// (Text alignment pair, Fit options pair, DIMZIN bits) has no second raw row,
// so there is exactly one editor for each stored variable.
import {
  DIM_STYLE_ARC_LENGTH_SYMBOL_OPTIONS,
  DIM_STYLE_FRACTION_FORMAT_OPTIONS,
} from './dimension-style.ts';
import type { DimStyleField } from './dimension-style.ts';

export type DimStyleTabId =
  | 'lines' | 'symbols' | 'text' | 'fit'
  | 'primaryUnits' | 'alternateUnits' | 'tolerances';

export interface DimStyleFieldEntry {
  readonly kind: 'field';
  readonly field: DimStyleField;
  /** Optional label override (defaults to `dim_style.field.<field>`). */
  readonly labelKey?: string;
  /**
   * `unitFormat` renders the official DIMLUNIT choice select; `select` renders
   * a value picker whose options come from `optionSource` or `options`;
   * `postfix` renders the DIMPOST prefix/suffix pair around `<>`.
   */
  readonly control?: 'auto' | 'unitFormat' | 'select' | 'postfix';
  /** Where a `select` control gets its choices. */
  readonly optionSource?: 'linetype' | 'lineweight' | 'block' | 'fixed';
  /** The choices of a `fixed` select control. */
  readonly options?: readonly { readonly value: string; readonly labelKey: string }[];
}

export type DimStylePendingControl = 'input' | 'select' | 'checkbox' | 'radio' | 'radio-group';

export interface DimStylePendingEntry {
  readonly kind: 'pending';
  readonly id: string;
  readonly labelKey: string;
  readonly control: DimStylePendingControl;
  /** Official variable name when Autodesk documents one. */
  readonly variable?: string;
  /** Official reference value shown disabled (never written). */
  readonly reference?: string;
  readonly options?: readonly { readonly labelKey: string }[];
}

export interface DimStyleCenterMarkTypeEntry {
  readonly kind: 'centerMarkType';
  readonly fields: readonly DimStyleField[];
}

export interface DimStyleTextAlignmentEntry {
  readonly kind: 'textAlignment';
  readonly fields: readonly DimStyleField[];
}

export interface DimStyleFitOptionsEntry {
  readonly kind: 'fitOptions';
  readonly fields: readonly DimStyleField[];
}

export interface DimStyleZeroSuppressionEntry {
  readonly kind: 'zeroSuppression';
  readonly fields: readonly DimStyleField[];
}

export interface DimStyleTextFrameEntry {
  readonly kind: 'textFrame';
  readonly fields: readonly DimStyleField[];
}

export interface DimStyleLayoutFactorEntry {
  readonly kind: 'layoutFactor';
  readonly fields: readonly DimStyleField[];
}

export type DimStyleLayoutEntry =
  | DimStyleFieldEntry
  | DimStylePendingEntry
  | DimStyleCenterMarkTypeEntry
  | DimStyleTextAlignmentEntry
  | DimStyleFitOptionsEntry
  | DimStyleZeroSuppressionEntry
  | DimStyleTextFrameEntry
  | DimStyleLayoutFactorEntry;

export interface DimStyleGroupSpec {
  readonly id: string;
  readonly labelKey: string;
  readonly entries: readonly DimStyleLayoutEntry[];
}

export interface DimStyleTabLayout {
  readonly id: DimStyleTabId;
  readonly labelKey: string;
  readonly groups: readonly DimStyleGroupSpec[];
}

const field = (key: DimStyleField, control?: 'unitFormat'): DimStyleFieldEntry =>
  control === 'unitFormat'
    ? Object.freeze({ kind: 'field', field: key, control })
    : Object.freeze({ kind: 'field', field: key });

/** The DIMPOST prefix/suffix pair (one stored template around `<>`). */
const postfixField = (): DimStyleFieldEntry =>
  Object.freeze({ kind: 'field', field: 'postfix', control: 'postfix' });

/** A field whose value is picked from a drawing list (linetype, weight, block). */
const selectField = (
  key: DimStyleField,
  optionSource: 'linetype' | 'lineweight' | 'block' | 'fixed',
  options?: readonly { readonly value: string; readonly labelKey: string }[],
): DimStyleFieldEntry =>
  Object.freeze({
    kind: 'field',
    field: key,
    control: 'select',
    optionSource,
    ...(options === undefined ? {} : { options: Object.freeze([...options]) }),
  });

const pending = (
  id: string,
  labelKey: string,
  control: DimStylePendingControl,
  extra: Partial<Omit<DimStylePendingEntry, 'kind' | 'id' | 'labelKey' | 'control'>> = {},
): DimStylePendingEntry => Object.freeze({ kind: 'pending', id, labelKey, control, ...extra });

const centerMarkType = (): DimStyleCenterMarkTypeEntry =>
  Object.freeze({ kind: 'centerMarkType', fields: Object.freeze(['centerMark'] as DimStyleField[]) });

const textAlignment = (): DimStyleTextAlignmentEntry =>
  Object.freeze({
    kind: 'textAlignment',
    fields: Object.freeze(['textInsideHorizontal', 'textOutsideHorizontal'] as DimStyleField[]),
  });

const fitOptions = (): DimStyleFitOptionsEntry =>
  Object.freeze({
    kind: 'fitOptions',
    fields: Object.freeze(['textFit', 'textInsideExtensions'] as DimStyleField[]),
  });

const zeroSuppression = (): DimStyleZeroSuppressionEntry =>
  Object.freeze({
    kind: 'zeroSuppression',
    fields: Object.freeze(['zeroSuppression'] as DimStyleField[]),
  });

const textFrame = (): DimStyleTextFrameEntry =>
  Object.freeze({ kind: 'textFrame', fields: Object.freeze(['textGap'] as DimStyleField[]) });

const layoutFactor = (): DimStyleLayoutFactorEntry =>
  Object.freeze({ kind: 'layoutFactor', fields: Object.freeze(['linearFactor'] as DimStyleField[]) });

export const DIM_STYLE_TAB_LAYOUT: readonly DimStyleTabLayout[] = Object.freeze([
  Object.freeze({
    id: 'lines',
    labelKey: 'dim_style.tab.lines',
    groups: Object.freeze([
      Object.freeze({
        id: 'dimension_lines',
        labelKey: 'dim_style.group.dimension_lines',
        entries: Object.freeze([
          field('dimLineColor'),
          selectField('dimLineLinetype', 'linetype'),
          selectField('dimLineLineweight', 'lineweight'),
          field('dimLineExtension'),
          field('dimLineIncrement'),
          field('suppressDim1'),
          field('suppressDim2'),
          field('continueMode'),
        ]),
      }),
      Object.freeze({
        id: 'extension_lines',
        labelKey: 'dim_style.group.extension_lines',
        entries: Object.freeze([
          field('extLineColor'),
          pending('extLineLinetype1', 'dim_style.pending.ext_linetype1', 'select', { variable: 'DIMLTEX1', reference: 'ByBlock' }),
          pending('extLineLinetype2', 'dim_style.pending.ext_linetype2', 'select', { variable: 'DIMLTEX2', reference: 'ByBlock' }),
          selectField('extLineLineweight', 'lineweight'),
          field('suppressExt1'),
          field('suppressExt2'),
          field('extBeyond'),
          field('extOffset'),
          pending('fixedLengthExt', 'dim_style.pending.fixed_length', 'checkbox', { variable: 'DIMFXLON' }),
          pending('fixedLengthExtLength', 'dim_style.pending.fixed_length_value', 'input', { variable: 'DIMFXL', reference: '1.0000' }),
        ]),
      }),
    ]),
  }),
  Object.freeze({
    id: 'symbols',
    labelKey: 'dim_style.tab.symbols',
    groups: Object.freeze([
      Object.freeze({
        id: 'arrowheads',
        labelKey: 'dim_style.group.arrowheads',
        entries: Object.freeze([
          selectField('arrowBlock1', 'block'),
          selectField('arrowBlock2', 'block'),
          selectField('leaderArrowBlock', 'block'),
          field('arrowSize'),
        ]),
      }),
      Object.freeze({
        id: 'center_marks',
        labelKey: 'dim_style.group.center_marks',
        entries: Object.freeze([
          centerMarkType(),
          field('centerMark'),
        ]),
      }),
      Object.freeze({
        id: 'dimension_break',
        labelKey: 'dim_style.group.dimension_break',
        entries: Object.freeze([
          pending('breakSize', 'dim_style.pending.break_size', 'input', { variable: 'DIMBREAK', reference: '0.1250' }),
        ]),
      }),
      Object.freeze({
        id: 'arc_length_symbol',
        labelKey: 'dim_style.group.arc_length_symbol',
        entries: Object.freeze([
          selectField('arcLengthSymbol', 'fixed', DIM_STYLE_ARC_LENGTH_SYMBOL_OPTIONS),
        ]),
      }),
      Object.freeze({
        id: 'radius_jog',
        labelKey: 'dim_style.group.radius_jog',
        entries: Object.freeze([
          pending('radiusJogAngle', 'dim_style.pending.radius_jog_angle', 'input', { variable: 'DIMJOGANG', reference: '45' }),
        ]),
      }),
      Object.freeze({
        id: 'linear_jog',
        labelKey: 'dim_style.group.linear_jog',
        entries: Object.freeze([
          pending('linearJogHeight', 'dim_style.pending.linear_jog_height', 'input', { reference: '1.5000' }),
        ]),
      }),
    ]),
  }),
  Object.freeze({
    id: 'text',
    labelKey: 'dim_style.tab.text',
    groups: Object.freeze([
      Object.freeze({
        id: 'text_appearance',
        labelKey: 'dim_style.group.text_appearance',
        entries: Object.freeze([
          field('textStyleName'),
          field('textColor'),
          pending('fillColor', 'dim_style.pending.fill_color', 'select', { variable: 'DIMTFILL' }),
          field('textHeight'),
          field('textFractionScale'),
          textFrame(),
        ]),
      }),
      Object.freeze({
        id: 'text_placement',
        labelKey: 'dim_style.group.text_placement',
        entries: Object.freeze([
          field('textVertical'),
          field('textJustification'),
          pending('viewDirection', 'dim_style.pending.view_direction', 'select', { variable: 'DIMTXTDIRECTION' }),
          field('textGap'),
          field('textVerticalPosition'),
        ]),
      }),
      Object.freeze({
        id: 'text_alignment',
        labelKey: 'dim_style.group.text_alignment',
        entries: Object.freeze([
          textAlignment(),
        ]),
      }),
    ]),
  }),
  Object.freeze({
    id: 'fit',
    labelKey: 'dim_style.tab.fit',
    groups: Object.freeze([
      Object.freeze({
        id: 'fit_options',
        labelKey: 'dim_style.group.fit_options',
        entries: Object.freeze([
          fitOptions(),
          pending('suppressArrows', 'dim_style.pending.suppress_arrows', 'checkbox', { variable: 'DIMSOXD' }),
        ]),
      }),
      Object.freeze({
        id: 'fit_text_placement',
        labelKey: 'dim_style.group.text_placement',
        entries: Object.freeze([
          pending('fitTextPlacement', 'dim_style.pending.text_placement', 'radio-group', {
            variable: 'DIMTMOVE',
            options: Object.freeze([
              Object.freeze({ labelKey: 'dim_style.text_placement.beside' }),
              Object.freeze({ labelKey: 'dim_style.text_placement.with_leader' }),
              Object.freeze({ labelKey: 'dim_style.text_placement.without_leader' }),
            ]),
          }),
        ]),
      }),
      Object.freeze({
        id: 'dimension_feature_scale',
        labelKey: 'dim_style.group.scale',
        entries: Object.freeze([
          pending('annotative', 'dim_style.pending.annotative', 'checkbox', { variable: 'DIMANNO' }),
          pending('scaleToLayout', 'dim_style.pending.scale_to_layout', 'radio'),
          field('scale'),
        ]),
      }),
      Object.freeze({
        id: 'fine_tuning',
        labelKey: 'dim_style.group.fine_tuning',
        entries: Object.freeze([
          pending('placeTextManually', 'dim_style.pending.place_text_manually', 'checkbox', { variable: 'DIMUPT' }),
          field('textOutsideFlowLine'),
        ]),
      }),
    ]),
  }),
  Object.freeze({
    id: 'primaryUnits',
    labelKey: 'dim_style.tab.primary_units',
    groups: Object.freeze([
      Object.freeze({
        id: 'linear_dimensions',
        labelKey: 'dim_style.group.linear_dimensions',
        entries: Object.freeze([
          field('linearUnitFormat', 'unitFormat'),
          field('decimals'),
          selectField('fractionFormat', 'fixed', DIM_STYLE_FRACTION_FORMAT_OPTIONS),
          field('decimalSeparator'),
          field('rounding'),
          postfixField(),
        ]),
      }),
      Object.freeze({
        id: 'measurement_scale',
        labelKey: 'dim_style.group.measurement_scale',
        entries: Object.freeze([
          field('linearFactor'),
          layoutFactor(),
        ]),
      }),
      Object.freeze({
        id: 'zero_suppression',
        labelKey: 'dim_style.group.zero_suppression',
        entries: Object.freeze([
          zeroSuppression(),
          pending('subUnitsFactor', 'dim_style.pending.sub_units_factor', 'input', { reference: '100.0000' }),
          pending('subUnitSuffix', 'dim_style.pending.sub_unit_suffix', 'input'),
        ]),
      }),
      Object.freeze({
        id: 'angular_dimensions',
        labelKey: 'dim_style.group.angular_dimensions',
        entries: Object.freeze([
          pending('angularUnitFormat', 'dim_style.pending.angular_unit_format', 'select', { variable: 'DIMAUNIT', reference: 'Decimal Degrees' }),
          pending('angularPrecision', 'dim_style.pending.angular_precision', 'input', { variable: 'DIMADEC', reference: '0' }),
        ]),
      }),
      Object.freeze({
        id: 'angular_zero_suppression',
        labelKey: 'dim_style.group.zero_suppression',
        entries: Object.freeze([
          pending('angularZeroLeading', 'dim_style.pending.zero_leading', 'checkbox', { variable: 'DIMAZIN' }),
          pending('angularZeroTrailing', 'dim_style.pending.zero_trailing', 'checkbox', { variable: 'DIMAZIN' }),
        ]),
      }),
    ]),
  }),
  Object.freeze({
    id: 'alternateUnits',
    labelKey: 'dim_style.tab.alternate_units',
    groups: Object.freeze([
      Object.freeze({
        id: 'alternate_units',
        labelKey: 'dim_style.group.alternate_units',
        entries: Object.freeze([
          pending('displayAlternateUnits', 'dim_style.pending.display_alt_units', 'checkbox', { variable: 'DIMALT' }),
          // Official alternate-units variables: DIMALTU is the format and
          // DIMAPOST the single prefix/suffix template.
          pending('altUnitFormat', 'dim_style.pending.alt_unit_format', 'select', { variable: 'DIMALTU', reference: 'Decimal' }),
          pending('altPrecision', 'dim_style.pending.alt_precision', 'input', { variable: 'DIMALTD', reference: '2' }),
          pending('altMultiplier', 'dim_style.pending.alt_multiplier', 'input', { variable: 'DIMALTF', reference: '25.4000' }),
          pending('altRound', 'dim_style.pending.alt_round', 'input', { variable: 'DIMALTRND', reference: '0.0000' }),
          pending('altPostfix', 'dim_style.pending.alt_postfix', 'input', { variable: 'DIMAPOST' }),
        ]),
      }),
      Object.freeze({
        id: 'alternate_zero_suppression',
        labelKey: 'dim_style.group.zero_suppression',
        entries: Object.freeze([
          pending('altZeroLeading', 'dim_style.pending.zero_leading', 'checkbox', { variable: 'DIMALTZ' }),
          pending('altZeroTrailing', 'dim_style.pending.zero_trailing', 'checkbox', { variable: 'DIMALTZ' }),
          pending('altSubUnitsFactor', 'dim_style.pending.sub_units_factor', 'input', { reference: '100.0000' }),
          pending('altZeroFeet', 'dim_style.pending.zero_feet', 'checkbox', { variable: 'DIMALTZ' }),
          pending('altZeroInches', 'dim_style.pending.zero_inches', 'checkbox', { variable: 'DIMALTZ' }),
          pending('altSubUnitSuffix', 'dim_style.pending.sub_unit_suffix', 'input'),
        ]),
      }),
      Object.freeze({
        id: 'alternate_placement',
        labelKey: 'dim_style.group.placement',
        entries: Object.freeze([
          pending('altPlacement', 'dim_style.group.placement', 'radio-group', {
            options: Object.freeze([
              Object.freeze({ labelKey: 'dim_style.alt_placement.after' }),
              Object.freeze({ labelKey: 'dim_style.alt_placement.below' }),
            ]),
          }),
        ]),
      }),
    ]),
  }),
  Object.freeze({
    id: 'tolerances',
    labelKey: 'dim_style.tab.tolerances',
    groups: Object.freeze([
      Object.freeze({
        id: 'tolerance_format',
        labelKey: 'dim_style.group.tolerance_format',
        entries: Object.freeze([
          pending('toleranceMethod', 'dim_style.pending.tol_method', 'select', { variable: 'DIMTOL', reference: 'None' }),
          pending('tolerancePrecision', 'dim_style.pending.tol_precision', 'input', { variable: 'DIMTDEC', reference: '2' }),
          pending('toleranceUpper', 'dim_style.pending.tol_upper', 'input', { variable: 'DIMTP', reference: '0.0000' }),
          pending('toleranceLower', 'dim_style.pending.tol_lower', 'input', { variable: 'DIMTM', reference: '0.0000' }),
          pending('toleranceVertical', 'dim_style.pending.tol_vertical', 'select', { variable: 'DIMTOLJ', reference: 'Middle' }),
          pending('toleranceAlignment', 'dim_style.pending.tol_alignment', 'radio-group', {
            options: Object.freeze([
              Object.freeze({ labelKey: 'dim_style.tol_align.decimal' }),
              Object.freeze({ labelKey: 'dim_style.tol_align.symbol' }),
            ]),
          }),
        ]),
      }),
      Object.freeze({
        id: 'tolerance_zero_suppression',
        labelKey: 'dim_style.group.zero_suppression',
        entries: Object.freeze([
          pending('tolZeroLeading', 'dim_style.pending.zero_leading', 'checkbox', { variable: 'DIMTZIN' }),
          pending('tolZeroTrailing', 'dim_style.pending.zero_trailing', 'checkbox', { variable: 'DIMTZIN' }),
          pending('tolZeroFeet', 'dim_style.pending.zero_feet', 'checkbox', { variable: 'DIMTZIN' }),
          pending('tolZeroInches', 'dim_style.pending.zero_inches', 'checkbox', { variable: 'DIMTZIN' }),
        ]),
      }),
      Object.freeze({
        id: 'alternate_unit_tolerance',
        labelKey: 'dim_style.group.alternate_unit_tolerance',
        entries: Object.freeze([
          pending('altTolerancePrecision', 'dim_style.pending.alt_tol_precision', 'input', { variable: 'DIMALTTD', reference: '2' }),
          pending('altTolZeroLeading', 'dim_style.pending.zero_leading', 'checkbox', { variable: 'DIMALTTZ' }),
          pending('altTolZeroTrailing', 'dim_style.pending.zero_trailing', 'checkbox', { variable: 'DIMALTTZ' }),
          pending('altTolZeroFeet', 'dim_style.pending.zero_feet', 'checkbox', { variable: 'DIMALTTZ' }),
          pending('altTolZeroInches', 'dim_style.pending.zero_inches', 'checkbox', { variable: 'DIMALTTZ' }),
        ]),
      }),
    ]),
  }),
]);

export interface DimStyleTabSpec {
  readonly id: DimStyleTabId;
  readonly labelKey: string;
}

export const DIM_STYLE_TABS: readonly DimStyleTabSpec[] = Object.freeze(
  DIM_STYLE_TAB_LAYOUT.map(tab => Object.freeze({ id: tab.id, labelKey: tab.labelKey })),
);

const ALL_ENTRIES: readonly { tab: DimStyleTabId; group: string; entry: DimStyleLayoutEntry }[] = Object.freeze(
  DIM_STYLE_TAB_LAYOUT.flatMap(tab =>
    tab.groups.flatMap(group =>
      group.entries.map(entry => Object.freeze({ tab: tab.id, group: group.id, entry })))),
);

/** The stored fields a derived (non-`field`, non-`pending`) entry edits. */
function derivedFields(entry: DimStyleLayoutEntry): readonly DimStyleField[] {
  return entry.kind === 'field' || entry.kind === 'pending' ? [] : entry.fields;
}

/** Every pending official control, flat, in tab/group order. */
export const DIM_STYLE_PENDING_ENTRIES: readonly DimStylePendingEntry[] = Object.freeze(
  ALL_ENTRIES.map(item => item.entry).filter((entry): entry is DimStylePendingEntry => entry.kind === 'pending'),
);

/**
 * Every stored field referenced by an editable entry (`field` or a derived
 * control), in layout order and without repetitions (covers all 42).
 */
export const DIM_STYLE_LAYOUT_FIELDS: readonly DimStyleField[] = Object.freeze(
  [...new Set(
    ALL_ENTRIES.flatMap(item => {
      const entry = item.entry;
      if (entry.kind === 'field') return [entry.field];
      return derivedFields(entry);
    }),
  )],
);

/** The layout tab (and group) holding one stored field. */
export function dimStyleFieldTab(field: DimStyleField): DimStyleTabId | null {
  const explicit = ALL_ENTRIES.find(item => item.entry.kind === 'field' && item.entry.field === field);
  if (explicit) return explicit.tab;
  const hit = ALL_ENTRIES.find(item => derivedFields(item.entry).includes(field));
  return hit ? hit.tab : null;
}

/** The layout group id holding one stored field. */
export function dimStyleFieldGroup(field: DimStyleField): string | null {
  const explicit = ALL_ENTRIES.find(item => item.entry.kind === 'field' && item.entry.field === field);
  if (explicit) return explicit.group;
  const hit = ALL_ENTRIES.find(item => derivedFields(item.entry).includes(field));
  return hit ? hit.group : null;
}

/** One tab's layout (or null for an unknown id). */
export function dimStyleTabLayout(tab: DimStyleTabId): DimStyleTabLayout | null {
  return DIM_STYLE_TAB_LAYOUT.find(candidate => candidate.id === tab) ?? null;
}

/** Pending official controls shown on one tab. */
export function dimStyleTabPending(tab: DimStyleTabId): readonly DimStylePendingEntry[] {
  return ALL_ENTRIES
    .filter(item => item.tab === tab)
    .map(item => item.entry)
    .filter((entry): entry is DimStylePendingEntry => entry.kind === 'pending');
}

/** Stored fields mapped to one tab, in layout order (including derived refs). */
export function dimStyleTabFields(tab: DimStyleTabId): readonly DimStyleField[] {
  const layout = dimStyleTabLayout(tab);
  if (!layout) return [];
  const seen = new Set<DimStyleField>();
  for (const group of layout.groups) {
    for (const entry of group.entries) {
      if (entry.kind === 'field') seen.add(entry.field);
      else if (entry.kind !== 'pending') for (const field of entry.fields) seen.add(field);
    }
  }
  return [...seen];
}
