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
import {
  DIM_STYLE_ANGULAR_UNIT_FORMAT_OPTIONS,
  DIM_STYLE_TEXT_DIRECTION_OPTIONS,
} from './dimension-style-a1.ts';
import {
  DIM_STYLE_ALT_UNIT_FORMAT_OPTIONS,
  DIM_STYLE_TOLERANCE_VERTICAL_OPTIONS,
} from './dimension-style-a2.ts';
import type { DimStyleDisabledReason } from './dimension-style-a2.ts';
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
  /** Optional visible stored-only / semantic note shown under the control. */
  readonly noteKey?: string;
  /** Optional stored-value rule that disables this control while it applies. */
  readonly disabledWhen?: DimStyleDisabledReason;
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

/** The `DIMTFILL`/`DIMTFILLCLR` text background fill pair. */
export interface DimStyleTextFillEntry {
  readonly kind: 'textFill';
  readonly fields: readonly DimStyleField[];
  readonly noteKey?: string;
}

/** The `DIMTMOVE` text placement radio group. */
export interface DimStyleTextPlacementEntry {
  readonly kind: 'textPlacement';
  readonly fields: readonly DimStyleField[];
  readonly noteKey?: string;
}

/** The two `DIMAZIN` angle zero-suppression checkboxes. */
export interface DimStyleAngularZeroSuppressionEntry {
  readonly kind: 'angularZeroSuppression';
  readonly fields: readonly DimStyleField[];
  readonly noteKey?: string;
}

/** The `DIMAPOST` alternate prefix/suffix pair (one template around `<>`). */
export interface DimStyleAltPostfixEntry {
  readonly kind: 'altPostfix';
  readonly fields: readonly DimStyleField[];
  readonly disabledWhen?: DimStyleDisabledReason;
  readonly noteKey?: string;
}

/** The derived Tolerances Method select (`DIMTOL`/`DIMLIM`/`DIMGAP`). */
export interface DimStyleToleranceMethodEntry {
  readonly kind: 'toleranceMethod';
  readonly fields: readonly DimStyleField[];
  readonly noteKey?: string;
}

/** One Batch A2 shared zero-suppression bit field group. */
export interface DimStyleA2ZeroSuppressionEntry {
  readonly kind:
    | 'altZeroSuppression'
    | 'toleranceZeroSuppression'
    | 'altToleranceZeroSuppression';
  readonly fields: readonly DimStyleField[];
  readonly disabledWhen?: DimStyleDisabledReason;
  readonly noteKey?: string;
}

export type DimStyleLayoutEntry =
  | DimStyleFieldEntry
  | DimStylePendingEntry
  | DimStyleCenterMarkTypeEntry
  | DimStyleTextAlignmentEntry
  | DimStyleFitOptionsEntry
  | DimStyleZeroSuppressionEntry
  | DimStyleTextFrameEntry
  | DimStyleLayoutFactorEntry
  | DimStyleTextFillEntry
  | DimStyleTextPlacementEntry
  | DimStyleAngularZeroSuppressionEntry
  | DimStyleAltPostfixEntry
  | DimStyleToleranceMethodEntry
  | DimStyleA2ZeroSuppressionEntry;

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

const field = (
  key: DimStyleField,
  control?: 'unitFormat',
  noteKey?: string,
  disabledWhen?: DimStyleDisabledReason,
): DimStyleFieldEntry =>
  Object.freeze({
    kind: 'field',
    field: key,
    ...(control === undefined ? {} : { control }),
    ...(noteKey === undefined ? {} : { noteKey }),
    ...(disabledWhen === undefined ? {} : { disabledWhen }),
  });

/** The DIMPOST prefix/suffix pair (one stored template around `<>`). */
const postfixField = (): DimStyleFieldEntry =>
  Object.freeze({ kind: 'field', field: 'postfix', control: 'postfix' });

/** A field whose value is picked from a drawing list (linetype, weight, block). */
const selectField = (
  key: DimStyleField,
  optionSource: 'linetype' | 'lineweight' | 'block' | 'fixed',
  options?: readonly { readonly value: string; readonly labelKey: string }[],
  noteKey?: string,
  disabledWhen?: DimStyleDisabledReason,
): DimStyleFieldEntry =>
  Object.freeze({
    kind: 'field',
    field: key,
    control: 'select',
    optionSource,
    ...(options === undefined ? {} : { options: Object.freeze([...options]) }),
    ...(noteKey === undefined ? {} : { noteKey }),
    ...(disabledWhen === undefined ? {} : { disabledWhen }),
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

const textFill = (): DimStyleTextFillEntry =>
  Object.freeze({
    kind: 'textFill',
    fields: Object.freeze(['textFill', 'textFillColor'] as DimStyleField[]),
    noteKey: 'dim_style.note.textFill',
  });

const textPlacement = (): DimStyleTextPlacementEntry =>
  Object.freeze({
    kind: 'textPlacement',
    fields: Object.freeze(['textMove'] as DimStyleField[]),
    noteKey: 'dim_style.note.textPlacement',
  });

const angularZeroSuppression = (): DimStyleAngularZeroSuppressionEntry =>
  Object.freeze({
    kind: 'angularZeroSuppression',
    fields: Object.freeze(['angularZeroSuppression'] as DimStyleField[]),
    noteKey: 'dim_style.note.angularUnits',
  });

const altPostfix = (): DimStyleAltPostfixEntry =>
  Object.freeze({
    kind: 'altPostfix',
    fields: Object.freeze(['altPost'] as DimStyleField[]),
    disabledWhen: 'altOff',
    noteKey: 'dim_style.note.altPostfix',
  });

const toleranceMethod = (): DimStyleToleranceMethodEntry =>
  Object.freeze({
    kind: 'toleranceMethod',
    fields: Object.freeze(['toleranceGenerate', 'toleranceLimits'] as DimStyleField[]),
    noteKey: 'dim_style.note.toleranceMethod',
  });

const a2ZeroBits = (
  kind: 'altZeroSuppression' | 'toleranceZeroSuppression' | 'altToleranceZeroSuppression',
  noteKey: string,
  disabledWhen?: DimStyleDisabledReason,
): DimStyleA2ZeroSuppressionEntry =>
  Object.freeze({
    kind,
    fields: Object.freeze([kind] as DimStyleField[]),
    ...(disabledWhen === undefined ? {} : { disabledWhen }),
    noteKey,
  });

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
          field('fixedLengthExt', undefined, 'dim_style.note.fixedLengthExt'),
          field('fixedLengthExtLength'),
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
          field('radiusJogAngle', undefined, 'dim_style.note.radiusJogAngle'),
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
          textFill(),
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
          selectField('textDirection', 'fixed', DIM_STYLE_TEXT_DIRECTION_OPTIONS, 'dim_style.note.textDirection'),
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
          field('suppressOutsideArrows', undefined, 'dim_style.note.suppressOutsideArrows'),
        ]),
      }),
      Object.freeze({
        id: 'fit_text_placement',
        labelKey: 'dim_style.group.text_placement',
        entries: Object.freeze([
          textPlacement(),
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
          field('placeTextManually', undefined, 'dim_style.note.placeTextManually'),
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
          selectField('angularUnitFormat', 'fixed', DIM_STYLE_ANGULAR_UNIT_FORMAT_OPTIONS, 'dim_style.note.angularUnits'),
          field('angularDecimals'),
        ]),
      }),
      Object.freeze({
        id: 'angular_zero_suppression',
        labelKey: 'dim_style.group.zero_suppression',
        entries: Object.freeze([
          angularZeroSuppression(),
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
          field('displayAlternateUnits', undefined, 'dim_style.note.alternateUnits'),
          // Official alternate-units variables: DIMALTU is the format and
          // DIMAPOST the single prefix/suffix template.
          selectField('altUnitFormat', 'fixed', DIM_STYLE_ALT_UNIT_FORMAT_OPTIONS, undefined, 'altOff'),
          field('altDecimals', undefined, undefined, 'altOff'),
          field('altMultiplier', undefined, undefined, 'altOff'),
          field('altRound', undefined, undefined, 'altOff'),
          altPostfix(),
        ]),
      }),
      Object.freeze({
        id: 'alternate_zero_suppression',
        labelKey: 'dim_style.group.zero_suppression',
        entries: Object.freeze([
          a2ZeroBits('altZeroSuppression', 'dim_style.note.altZero', 'altOff'),
          pending('altSubUnitsFactor', 'dim_style.pending.sub_units_factor', 'input', { reference: '100.0000' }),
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
          toleranceMethod(),
          field('toleranceDecimals', undefined, undefined, 'toleranceNoValue'),
          field('toleranceUpper', undefined, undefined, 'toleranceNoValue'),
          field('toleranceLower', undefined, undefined, 'toleranceLower'),
          selectField('toleranceVertical', 'fixed', DIM_STYLE_TOLERANCE_VERTICAL_OPTIONS, undefined, 'toleranceVertical'),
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
          a2ZeroBits('toleranceZeroSuppression', 'dim_style.note.toleranceZero'),
        ]),
      }),
      Object.freeze({
        id: 'alternate_unit_tolerance',
        labelKey: 'dim_style.group.alternate_unit_tolerance',
        entries: Object.freeze([
          field('altToleranceDecimals'),
          a2ZeroBits('altToleranceZeroSuppression', 'dim_style.note.altToleranceZero'),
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
 * control), in layout order and without repetitions (covers all 70).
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
