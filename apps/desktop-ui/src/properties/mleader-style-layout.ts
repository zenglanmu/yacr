// Modify Multileader Style dialog layout (pure data, no React/DOM).
//
// The Modify Multileader Style dialog has three tabs in a fixed order (Leader
// Format, Leader Structure, Content). The host `MLeaderStyle` row stores the
// base fields plus the 22 extended minor-70 fields, so every official control
// except `scaleToLayout` and `extendLeader` is a real editable row. `scaleToLayout`
// stays pending because the layout-scale encoding is unverified and this build
// has no layout scale model; `extendLeader` has no 2024 DXF group code. The
// vertical attachment landing-gap control binds the same host `landingGap` field
// as the horizontal one, and the text-style browse button is an `action` row
// that opens the Text Style Manager.
import type { MLeaderStyleDraft, MLeaderStyleField } from './mleader-style.ts';

/** The fixed official tab order. */
export type MLeaderStyleTabId = 'leaderFormat' | 'leaderStructure' | 'content';

/** Control kinds a pending row may render as a disabled reference control. */
export type MLeaderStylePendingControl = 'text' | 'select' | 'checkbox' | 'button';

export interface MLeaderStyleRealRow {
  readonly id: string;
  readonly kind: 'real';
  /** The host-backed draft field this row edits. */
  readonly field: MLeaderStyleField;
  readonly labelKey: string;
  /** Optional visible note explaining a semantic difference from the official field. */
  readonly noteKey?: string;
}

export interface MLeaderStyleActionRow {
  readonly id: string;
  readonly kind: 'action';
  readonly labelKey: string;
  /** The shared chrome action this row dispatches (no host write). */
  readonly action: 'openTextStyle';
}

export interface MLeaderStylePendingRow {
  readonly id: string;
  readonly kind: 'pending';
  readonly labelKey: string;
  readonly control: MLeaderStylePendingControl;
  /** Visible pending explanation (`title` on the disabled control). */
  readonly pendingKey: string;
  /** Catalog key for a reference display value (used by select/text rows). */
  readonly referenceKey?: string;
  /** Literal reference display value (numbers / empty placeholder only). */
  readonly referenceValue?: string;
  /** Reference checked state for a disabled checkbox. */
  readonly referenceChecked?: boolean;
}

export type MLeaderStyleFormRow = MLeaderStyleRealRow | MLeaderStyleActionRow | MLeaderStylePendingRow;

export interface MLeaderStyleFormGroup {
  readonly id: string;
  readonly titleKey: string;
  readonly rows: readonly MLeaderStyleFormRow[];
  /** Nested official sub-groups (Horizontal/Vertical Attachment). */
  readonly subgroups?: readonly MLeaderStyleFormGroup[];
}

export interface MLeaderStyleTabSpec {
  readonly id: MLeaderStyleTabId;
  readonly labelKey: string;
  readonly pendingNoticeKey: string;
  readonly groups: readonly MLeaderStyleFormGroup[];
}

const PENDING_KEY = 'mleader_style.pending.field';

function realRow(
  field: MLeaderStyleField,
  labelKey: string,
  noteKey?: string,
  rowId: string = field,
): MLeaderStyleRealRow {
  return Object.freeze({ id: `real.${rowId}`, kind: 'real', field, labelKey, noteKey });
}

function actionRow(
  id: string,
  labelKey: string,
  action: MLeaderStyleActionRow['action'],
): MLeaderStyleActionRow {
  return Object.freeze({ id: `action.${id}`, kind: 'action', labelKey, action });
}

function pendingRow(
  id: string,
  labelKey: string,
  control: MLeaderStylePendingControl,
  reference: {
    readonly referenceKey?: string;
    readonly referenceValue?: string;
    readonly referenceChecked?: boolean;
    readonly pendingKey?: string;
  } = {},
): MLeaderStylePendingRow {
  return Object.freeze({
    id: `pending.${id}`,
    kind: 'pending',
    labelKey,
    control,
    pendingKey: reference.pendingKey ?? PENDING_KEY,
    ...(reference.referenceKey === undefined ? {} : { referenceKey: reference.referenceKey }),
    ...(reference.referenceValue === undefined ? {} : { referenceValue: reference.referenceValue }),
    ...(reference.referenceChecked === undefined
      ? {}
      : { referenceChecked: reference.referenceChecked }),
  });
}

function group(
  id: string,
  titleKey: string,
  rows: readonly MLeaderStyleFormRow[],
  subgroups?: readonly MLeaderStyleFormGroup[],
): MLeaderStyleFormGroup {
  return Object.freeze({
    id,
    titleKey,
    rows: Object.freeze([...rows]),
    ...(subgroups ? { subgroups: Object.freeze([...subgroups]) } : {}),
  });
}

/** Leader Format: General, Arrowhead, Leader break. */
const LEADER_FORMAT_GROUPS: readonly MLeaderStyleFormGroup[] = Object.freeze([
  group('general', 'mleader_style.group.general', [
    realRow('pathType', 'mleader_style.row.type'),
    realRow('leaderColor', 'mleader_style.row.color', 'mleader_style.note.leaderColor'),
    realRow('leaderLinetype', 'mleader_style.row.linetype'),
    realRow('leaderLineweight', 'mleader_style.row.lineweight'),
  ]),
  group('arrowhead', 'mleader_style.group.arrowhead', [
    realRow('arrowheadBlock', 'mleader_style.row.arrowheadSymbol', 'mleader_style.note.arrowhead'),
    realRow('arrowheadSize', 'mleader_style.row.arrowheadSize'),
  ]),
  group('leaderBreak', 'mleader_style.group.leaderBreak', [
    realRow('breakSize', 'mleader_style.row.breakSize'),
  ]),
]);

/** Leader Structure: Constraints, Landing settings, Scale. */
const LEADER_STRUCTURE_GROUPS: readonly MLeaderStyleFormGroup[] = Object.freeze([
  group('constraints', 'mleader_style.group.constraints', [
    realRow('maxLeaderPoints', 'mleader_style.row.maxLeaderPoints'),
    realRow('firstSegmentAngle', 'mleader_style.row.firstSegmentAngle'),
    realRow('secondSegmentAngle', 'mleader_style.row.secondSegmentAngle'),
  ]),
  group('landing', 'mleader_style.group.landing', [
    realRow('autoLanding', 'mleader_style.row.autoLanding'),
    realRow('doglegLength', 'mleader_style.row.landingDistance', 'mleader_style.note.dogleg'),
  ]),
  group('scale', 'mleader_style.group.scale', [
    realRow('annotative', 'mleader_style.row.annotative', 'mleader_style.note.annotative'),
    pendingRow('scaleToLayout', 'mleader_style.row.scaleToLayout', 'checkbox', {
      referenceChecked: false,
      pendingKey: 'mleader_style.pending.scaleToLayout',
    }),
    realRow('scaleFactor', 'mleader_style.row.specifyScale', 'mleader_style.note.scaleFactor'),
  ]),
]);

/** Content: Multileader Type, MText options, leader connection, block options. */
const CONTENT_GROUPS: readonly MLeaderStyleFormGroup[] = Object.freeze([
  group('multileaderType', 'mleader_style.group.multileaderType', [
    realRow('contentType', 'mleader_style.row.multileaderType'),
  ]),
  group('textOptions', 'mleader_style.group.textOptions', [
    realRow('defaultText', 'mleader_style.row.defaultText'),
    realRow('textStyleName', 'mleader_style.row.textStyle'),
    actionRow('textStyleButton', 'mleader_style.row.textStyleButton', 'openTextStyle'),
    realRow('textAngleType', 'mleader_style.row.textAngle', 'mleader_style.note.textAngle'),
    realRow('textColor', 'mleader_style.row.textColor'),
    realRow('textHeight', 'mleader_style.row.textHeight'),
    realRow('alwaysLeftJustify', 'mleader_style.row.alwaysLeftJustify'),
    realRow('frameText', 'mleader_style.row.frameText'),
  ]),
  group('leaderConnection', 'mleader_style.group.leaderConnection', [], [
    group('horizontalAttachment', 'mleader_style.group.horizontalAttachment', [
      realRow('leftAttachment', 'mleader_style.row.leftAttachment', 'mleader_style.note.leftAttachment'),
      realRow('rightAttachment', 'mleader_style.row.rightAttachment'),
      realRow('landingGap', 'mleader_style.row.landingGap', 'mleader_style.note.landingGap'),
      pendingRow('extendLeader', 'mleader_style.row.extendLeader', 'checkbox', {
        referenceChecked: false,
        pendingKey: 'mleader_style.pending.extendLeader',
      }),
    ]),
    group('verticalAttachment', 'mleader_style.group.verticalAttachment', [
      realRow('topAttachment', 'mleader_style.row.topAttachment', 'mleader_style.note.topBottomAttachment'),
      realRow('bottomAttachment', 'mleader_style.row.bottomAttachment'),
      realRow('landingGap', 'mleader_style.row.landingGap', 'mleader_style.note.landingGap', 'verticalLandingGap'),
    ]),
  ]),
  group('blockOptions', 'mleader_style.group.blockOptions', [
    realRow('blockName', 'mleader_style.row.sourceBlock'),
    realRow('blockConnection', 'mleader_style.row.attachment'),
    realRow('blockColor', 'mleader_style.row.color', 'mleader_style.note.blockColor'),
    realRow('blockScale', 'mleader_style.row.blockScale', 'mleader_style.note.blockScale'),
  ]),
]);

/** The three official tabs in fixed order, each with its groups and pending sanity note. */
export const MLEADER_STYLE_TABS: readonly MLeaderStyleTabSpec[] = Object.freeze([
  Object.freeze({
    id: 'leaderFormat',
    labelKey: 'mleader_style.tab.leaderFormat',
    pendingNoticeKey: 'mleader_style.pending.notice',
    groups: LEADER_FORMAT_GROUPS,
  }),
  Object.freeze({
    id: 'leaderStructure',
    labelKey: 'mleader_style.tab.leaderStructure',
    pendingNoticeKey: 'mleader_style.pending.notice',
    groups: LEADER_STRUCTURE_GROUPS,
  }),
  Object.freeze({
    id: 'content',
    labelKey: 'mleader_style.tab.content',
    pendingNoticeKey: 'mleader_style.pending.notice',
    groups: CONTENT_GROUPS,
  }),
]);

/** One tab spec by id, falling back to Leader Format for an unknown host value. */
export function mleaderStyleTab(id: MLeaderStyleTabId): MLeaderStyleTabSpec {
  return MLEADER_STYLE_TABS.find(tab => tab.id === id) ?? MLEADER_STYLE_TABS[0];
}

/** Flatten a group's rows plus every nested subgroup's rows in official order. */
export function mleaderStyleGroupRows(groupSpec: MLeaderStyleFormGroup): readonly MLeaderStyleFormRow[] {
  const rows: MLeaderStyleFormRow[] = [...groupSpec.rows];
  for (const subgroup of groupSpec.subgroups ?? []) rows.push(...mleaderStyleGroupRows(subgroup));
  return rows;
}

/** Every row of one tab, flattened in official display order. */
export function mleaderStyleTabRows(id: MLeaderStyleTabId): readonly MLeaderStyleFormRow[] {
  const rows: MLeaderStyleFormRow[] = [];
  for (const groupSpec of mleaderStyleTab(id).groups) rows.push(...mleaderStyleGroupRows(groupSpec));
  return rows;
}

/** The host-backed rows rendered on a tab. */
export function mleaderStyleRealRows(id: MLeaderStyleTabId): readonly MLeaderStyleRealRow[] {
  return mleaderStyleTabRows(id).filter((row): row is MLeaderStyleRealRow => row.kind === 'real');
}

/** The disabled official placeholder rows rendered on a tab. */
export function mleaderStylePendingRows(id: MLeaderStyleTabId): readonly MLeaderStylePendingRow[] {
  return mleaderStyleTabRows(id).filter((row): row is MLeaderStylePendingRow => row.kind === 'pending');
}

/** The non-draft action rows (Text Style browse) rendered on a tab. */
export function mleaderStyleActionRows(id: MLeaderStyleTabId): readonly MLeaderStyleActionRow[] {
  return mleaderStyleTabRows(id).filter((row): row is MLeaderStyleActionRow => row.kind === 'action');
}

/** Which tab owns one host field (the base fields plus the 22 extended fields). */
export function mleaderStyleTabForField(field: MLeaderStyleField): MLeaderStyleTabId | null {
  for (const tab of MLEADER_STYLE_TABS) {
    if (mleaderStyleTabRows(tab.id).some(row => row.kind === 'real' && row.field === field)) return tab.id;
  }
  return null;
}

const TEXT_OPTION_FIELDS: readonly MLeaderStyleField[] = Object.freeze([
  'defaultText', 'textStyleName', 'textAngleType', 'textColor', 'textHeight',
  'alwaysLeftJustify', 'frameText',
]);
const BLOCK_OPTION_FIELDS: readonly MLeaderStyleField[] = Object.freeze([
  'blockName', 'blockConnection', 'blockColor', 'blockScale',
]);
const ATTACHMENT_FIELDS: readonly MLeaderStyleField[] = Object.freeze([
  'leftAttachment', 'rightAttachment', 'landingGap', 'topAttachment', 'bottomAttachment',
]);

/**
 * Whether a real row is conditionally disabled for the current draft, following
 * the official dialog: the multileader type decides whether the MText or block
 * options are available; a leader connection needs some content; `Specify
 * scale` is available only when Annotative is unchecked.
 */
export function mleaderStyleRowDisabled(
  field: MLeaderStyleField,
  draft: MLeaderStyleDraft,
): boolean {
  const content = Number(String(draft.contentType ?? '').trim());
  const annotative = String(draft.annotative ?? '').trim() === 'true';
  if (field === 'scaleFactor') return annotative;
  if (TEXT_OPTION_FIELDS.includes(field)) return content !== 2 && content !== 3;
  if (BLOCK_OPTION_FIELDS.includes(field)) return content !== 1;
  if (ATTACHMENT_FIELDS.includes(field)) return content === 0;
  return false;
}
