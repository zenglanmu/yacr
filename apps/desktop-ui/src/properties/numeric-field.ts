// Split out of `mleader-style.ts` (piece 2) to keep both files within the 500-line gate.
import type { CadMLeaderStyleStatus, CadStatus } from '../cad/cad-status.ts';


export type MLeaderStyleNumericField =
  | 'textHeight' | 'arrowheadSize' | 'landingGap' | 'doglegLength' | 'leftAttachment'
  | 'breakSize' | 'maxLeaderPoints' | 'firstSegmentAngle' | 'secondSegmentAngle'
  | 'scaleFactor' | 'rightAttachment' | 'topAttachment' | 'bottomAttachment' | 'blockScale';
export type MLeaderStyleSelectField = 'pathType' | 'contentType' | 'textAngleType' | 'blockConnection';
export type MLeaderStyleBooleanField =
  | 'autoLanding' | 'annotative' | 'alwaysLeftJustify' | 'frameText';
export type MLeaderStyleTextField =
  | 'textStyleName' | 'leaderColor' | 'leaderLinetype' | 'leaderLineweight' | 'arrowheadBlock'
  | 'defaultText' | 'textColor' | 'blockName' | 'blockColor';
export type MLeaderStyleField =
  | MLeaderStyleNumericField
  | MLeaderStyleSelectField
  | MLeaderStyleBooleanField
  | MLeaderStyleTextField;

export interface MLeaderStyleNumericSpec {
  readonly key: MLeaderStyleNumericField;
  /** The host's MLEADERSTYLE variable name. */
  readonly variable: string;
  readonly kind: 'positive' | 'nonNegative' | 'integer' | 'finite';
  readonly min?: number;
  readonly max?: number;
  /** Optional catalog key for a range refusal (defaults to integer_range). */
  readonly rangeKey?: string;
}

export const MLEADER_STYLE_NUMERIC_FIELDS: readonly MLeaderStyleNumericSpec[] = Object.freeze([
  Object.freeze({ key: 'textHeight', variable: 'TEXT_HEIGHT', kind: 'positive' }),
  Object.freeze({ key: 'arrowheadSize', variable: 'ARROWHEAD_SIZE', kind: 'positive' }),
  Object.freeze({ key: 'landingGap', variable: 'LANDING_GAP', kind: 'nonNegative' }),
  Object.freeze({ key: 'doglegLength', variable: 'DOGLEG_LENGTH', kind: 'nonNegative' }),
  Object.freeze({ key: 'leftAttachment', variable: 'LEFT_ATTACHMENT', kind: 'integer', max: 10 }),
  Object.freeze({ key: 'breakSize', variable: 'BREAK_SIZE', kind: 'nonNegative' }),
  Object.freeze({
    key: 'maxLeaderPoints', variable: 'MAX_LEADER_POINTS', kind: 'integer', max: 2147483647,
    rangeKey: 'mleader_style.error.integer_nonnegative',
  }),
  Object.freeze({ key: 'firstSegmentAngle', variable: 'FIRST_SEGMENT_ANGLE', kind: 'finite' }),
  Object.freeze({ key: 'secondSegmentAngle', variable: 'SECOND_SEGMENT_ANGLE', kind: 'finite' }),
  Object.freeze({ key: 'scaleFactor', variable: 'SCALE_FACTOR', kind: 'positive' }),
  Object.freeze({ key: 'rightAttachment', variable: 'RIGHT_ATTACHMENT', kind: 'integer', max: 10 }),
  Object.freeze({ key: 'topAttachment', variable: 'TOP_ATTACHMENT', kind: 'integer', max: 10 }),
  Object.freeze({ key: 'bottomAttachment', variable: 'BOTTOM_ATTACHMENT', kind: 'integer', max: 10 }),
  Object.freeze({ key: 'blockScale', variable: 'BLOCK_SCALE', kind: 'positive' }),
]);

export const MLEADER_STYLE_NUMERIC_DEFAULTS: Readonly<Record<MLeaderStyleNumericField, number>> =
  Object.freeze({
    textHeight: 0.18,
    arrowheadSize: 0.18,
    landingGap: 0.09,
    doglegLength: 0.36,
    leftAttachment: 1,
    breakSize: 0.125,
    maxLeaderPoints: 2,
    firstSegmentAngle: 0,
    secondSegmentAngle: 0,
    scaleFactor: 1,
    rightAttachment: 1,
    topAttachment: 0,
    bottomAttachment: 4,
    blockScale: 1,
  });

export const MLEADER_PATH_TYPES: readonly string[] = Object.freeze(['INVISIBLE', 'STRAIGHT', 'SPLINE']);
export const MLEADER_CONTENT_TYPES: readonly string[] = Object.freeze(['0', '1', '2', '3']);
export const MLEADER_TEXT_ANGLES: readonly string[] = Object.freeze(['PARALLEL', 'HORIZONTAL', 'OPTIMIZED']);
export const MLEADER_BLOCK_CONNECTIONS: readonly string[] = Object.freeze(['0', '1']);

export const MLEADER_STYLE_SELECT_FIELDS: readonly {
  readonly key: MLeaderStyleSelectField;
  readonly variable: string;
  readonly options: readonly string[];
  readonly defaultValue: string;
}[] = Object.freeze([
  Object.freeze({
    key: 'pathType', variable: 'PATH_TYPE', options: MLEADER_PATH_TYPES, defaultValue: 'STRAIGHT',
  }),
  Object.freeze({
    key: 'contentType', variable: 'CONTENT_TYPE', options: MLEADER_CONTENT_TYPES, defaultValue: '2',
  }),
  Object.freeze({
    key: 'textAngleType', variable: 'TEXT_ANGLE_TYPE', options: MLEADER_TEXT_ANGLES,
    defaultValue: 'HORIZONTAL',
  }),
  Object.freeze({
    key: 'blockConnection', variable: 'BLOCK_CONNECTION', options: MLEADER_BLOCK_CONNECTIONS,
    defaultValue: '0',
  }),
]);

export const MLEADER_STYLE_BOOLEAN_FIELDS: readonly {
  readonly key: MLeaderStyleBooleanField;
  readonly variable: string;
  readonly defaultValue: boolean;
}[] = Object.freeze([
  Object.freeze({ key: 'autoLanding', variable: 'AUTO_LANDING', defaultValue: true }),
  Object.freeze({ key: 'annotative', variable: 'ANNOTATIVE', defaultValue: false }),
  Object.freeze({ key: 'alwaysLeftJustify', variable: 'ALWAYS_LEFT_JUSTIFY', defaultValue: false }),
  Object.freeze({ key: 'frameText', variable: 'FRAME_TEXT', defaultValue: false }),
]);

export const MLEADER_STYLE_BOOLEAN_DEFAULTS: Readonly<Record<MLeaderStyleBooleanField, boolean>> =
  Object.freeze({
    autoLanding: true,
    annotative: false,
    alwaysLeftJustify: false,
    frameText: false,
  });

export interface MLeaderStyleTextSpec {
  readonly key: MLeaderStyleTextField;
  readonly variable: string;
  readonly defaultValue: string;
  /** Required (non-empty) value. */
  readonly required?: boolean;
  /** A colour token instead of free text. */
  readonly color?: boolean;
  readonly errorKey: string;
}

export const MLEADER_STYLE_TEXT_FIELDS: readonly MLeaderStyleTextSpec[] = Object.freeze([
  Object.freeze({
    key: 'textStyleName', variable: 'TEXT_STYLE', defaultValue: '', required: true,
    errorKey: 'mleader_style.error.text_style',
  }),
  Object.freeze({
    key: 'leaderColor', variable: 'LEADER_COLOR', defaultValue: 'ByBlock', required: true,
    color: true, errorKey: 'mleader_style.error.color',
  }),
  Object.freeze({
    key: 'leaderLinetype', variable: 'LEADER_LINETYPE', defaultValue: 'ByBlock', required: true,
    errorKey: 'mleader_style.error.text',
  }),
  Object.freeze({
    key: 'leaderLineweight', variable: 'LEADER_LINEWEIGHT', defaultValue: 'ByBlock', required: true,
    errorKey: 'mleader_style.error.text',
  }),
  Object.freeze({
    key: 'arrowheadBlock', variable: 'ARROWHEAD_BLOCK', defaultValue: '',
    errorKey: 'mleader_style.error.text',
  }),
  Object.freeze({
    key: 'defaultText', variable: 'DEFAULT_TEXT', defaultValue: '',
    errorKey: 'mleader_style.error.text',
  }),
  Object.freeze({
    key: 'textColor', variable: 'TEXT_COLOR', defaultValue: 'ByBlock', required: true,
    color: true, errorKey: 'mleader_style.error.color',
  }),
  Object.freeze({
    key: 'blockName', variable: 'BLOCK_NAME', defaultValue: '',
    errorKey: 'mleader_style.error.text',
  }),
  Object.freeze({
    key: 'blockColor', variable: 'BLOCK_COLOR', defaultValue: 'ByBlock', required: true,
    color: true, errorKey: 'mleader_style.error.color',
  }),
]);

export const MLEADER_STYLE_FIELDS: readonly MLeaderStyleField[] = Object.freeze([
  'pathType', 'leaderColor', 'leaderLinetype', 'leaderLineweight', 'arrowheadBlock',
  'arrowheadSize', 'breakSize', 'maxLeaderPoints', 'firstSegmentAngle', 'secondSegmentAngle',
  'autoLanding', 'doglegLength', 'annotative', 'scaleFactor', 'contentType', 'defaultText',
  'textStyleName', 'textAngleType', 'textColor', 'textHeight', 'alwaysLeftJustify', 'frameText',
  'leftAttachment', 'rightAttachment', 'landingGap', 'topAttachment', 'bottomAttachment',
  'blockName', 'blockConnection', 'blockColor', 'blockScale',
]);

export type MLeaderStyleDraft = Readonly<Record<MLeaderStyleField, string>>;

/** The four official Manager buttons, in their official top-to-bottom order. */
export const MLEADER_STYLE_MANAGER_ACTIONS = Object.freeze([
  Object.freeze({ id: 'setCurrent', labelKey: 'mleader_style.set_current' }),
  Object.freeze({ id: 'new', labelKey: 'mleader_style.new' }),
  Object.freeze({ id: 'modify', labelKey: 'mleader_style.modify' }),
  Object.freeze({ id: 'delete', labelKey: 'mleader_style.delete' }),
]);

/** Manager `List:` filters. */
export type MLeaderStyleListFilterId = 'all' | 'inUse';

export interface MLeaderStyleListFilterSpec {
  readonly id: MLeaderStyleListFilterId;
  readonly labelKey: string;
  /** Catalog key explaining why the filter is pending on an older host. */
  readonly pendingKey: string | null;
}

export const MLEADER_STYLE_LIST_FILTERS: readonly MLeaderStyleListFilterSpec[] =
  Object.freeze([
    Object.freeze({
      id: 'all',
      labelKey: 'mleader_style.list_all',
      pendingKey: null,
    }),
    Object.freeze({
      id: 'inUse',
      labelKey: 'mleader_style.list_in_use',
      pendingKey: 'mleader_style.list_pending',
    }),
  ]);

/** Whether one row carries a complete, consistent `inUse`/`usageCount` pair. */
function hasCompleteUsage(row: {
  readonly inUse?: boolean;
  readonly usageCount?: number;
}): boolean {
  return typeof row.inUse === 'boolean'
    && typeof row.usageCount === 'number'
    && Number.isSafeInteger(row.usageCount)
    && row.usageCount >= 0
    && row.inUse === (row.usageCount > 0);
}

/**
 * Whether the host reported real usage counts for every stored row. An older
 * host omits `inUse`/`usageCount`, so the Styles in Use filter stays pending
 * rather than guessing from names or the current flag.
 */
export function mleaderStyleUsageCountsKnown(
  styles: readonly CadMLeaderStyleStatus[],
): boolean {
  return styles.length > 0 && styles.every(hasCompleteUsage);
}

/** Whether a manager list filter is unavailable because the host reports no counts. */
export function mleaderStyleListFilterPending(
  filter: MLeaderStyleListFilterId,
  styles: readonly CadMLeaderStyleStatus[] = [],
): boolean {
  return filter === 'inUse' && !mleaderStyleUsageCountsKnown(styles);
}
export { hasCompleteUsage };
