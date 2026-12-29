// Split out of `dimension-style-layout.ts` (piece 2) to keep both files within the 500-line gate.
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
}

/** The `DIMTMOVE` text placement radio group. */
export interface DimStyleTextPlacementEntry {
  readonly kind: 'textPlacement';
  readonly fields: readonly DimStyleField[];
}

/** The two `DIMAZIN` angle zero-suppression checkboxes. */
export interface DimStyleAngularZeroSuppressionEntry {
  readonly kind: 'angularZeroSuppression';
  readonly fields: readonly DimStyleField[];
}

/** The `DIMAPOST` alternate prefix/suffix pair (one template around `<>`). */
export interface DimStyleAltPostfixEntry {
  readonly kind: 'altPostfix';
  readonly fields: readonly DimStyleField[];
  readonly disabledWhen?: DimStyleDisabledReason;
}

/** The derived Tolerances Method select (`DIMTOL`/`DIMLIM`/`DIMGAP`). */
export interface DimStyleToleranceMethodEntry {
  readonly kind: 'toleranceMethod';
  readonly fields: readonly DimStyleField[];
}

/** The derived scale-for-features group (`DIMANNO` + `DIMSCALE`). */
export interface DimStyleScaleForFeaturesEntry {
  readonly kind: 'scaleForFeatures';
  readonly fields: readonly DimStyleField[];
}

/** One Batch A2 shared zero-suppression bit field group. */
export interface DimStyleA2ZeroSuppressionEntry {
  readonly kind:
    | 'altZeroSuppression'
    | 'toleranceZeroSuppression'
    | 'altToleranceZeroSuppression';
  readonly fields: readonly DimStyleField[];
  readonly disabledWhen?: DimStyleDisabledReason;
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
  | DimStyleScaleForFeaturesEntry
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
  disabledWhen?: DimStyleDisabledReason,
): DimStyleFieldEntry =>
  Object.freeze({
    kind: 'field',
    field: key,
    ...(control === undefined ? {} : { control }),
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
  disabledWhen?: DimStyleDisabledReason,
): DimStyleFieldEntry =>
  Object.freeze({
    kind: 'field',
    field: key,
    control: 'select',
    optionSource,
    ...(options === undefined ? {} : { options: Object.freeze([...options]) }),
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
  });

const textPlacement = (): DimStyleTextPlacementEntry =>
  Object.freeze({
    kind: 'textPlacement',
    fields: Object.freeze(['textMove'] as DimStyleField[]),
  });

const angularZeroSuppression = (): DimStyleAngularZeroSuppressionEntry =>
  Object.freeze({
    kind: 'angularZeroSuppression',
    fields: Object.freeze(['angularZeroSuppression'] as DimStyleField[]),
  });

const altPostfix = (): DimStyleAltPostfixEntry =>
  Object.freeze({
    kind: 'altPostfix',
    fields: Object.freeze(['altPost'] as DimStyleField[]),
    disabledWhen: 'altOff',
  });

const toleranceMethod = (): DimStyleToleranceMethodEntry =>
  Object.freeze({
    kind: 'toleranceMethod',
    fields: Object.freeze(['toleranceGenerate', 'toleranceLimits'] as DimStyleField[]),
  });

const scaleForFeatures = (): DimStyleScaleForFeaturesEntry =>
  Object.freeze({
    kind: 'scaleForFeatures',
    fields: Object.freeze(['annotative', 'scale'] as DimStyleField[]),
  });

const a2ZeroBits = (
  kind: 'altZeroSuppression' | 'toleranceZeroSuppression' | 'altToleranceZeroSuppression',
  disabledWhen?: DimStyleDisabledReason,
): DimStyleA2ZeroSuppressionEntry =>
  Object.freeze({
    kind,
    fields: Object.freeze([kind] as DimStyleField[]),
    ...(disabledWhen === undefined ? {} : { disabledWhen }),
  });
export { a2ZeroBits, altPostfix, angularZeroSuppression, centerMarkType, field, fitOptions, layoutFactor, pending, postfixField, scaleForFeatures, selectField, textAlignment, textFill, textFrame, textPlacement, toleranceMethod, zeroSuppression };
