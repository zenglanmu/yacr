// Modify Multileader Style dialog layout (pure data, no React/DOM).
//
// The Modify Multileader Style dialog has three tabs in a fixed order (Leader
// Format, Leader Structure, Content) and a long official field list. The host
// `MLeaderStyle` row stores nine fields, so this module maps those nine
// existing fields into the official groups. The vertical attachment landing-gap
// control binds the same host `landingGap` field as the horizontal one, and the
// text-style browse button is an `action` row that opens the Text Style Manager
// (the shared chrome surface is exclusive, so the manager replaces this dialog).
// Every other official control is a `pending` row (rendered disabled +
// data-pending). Nothing here invents a host write: the dialog still sends only
// the nine MLSTYLE variables through `mleaderStyleModifyPlan`.
import type { MLeaderStyleField } from './mleader-style.ts';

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
const BYBLOCK = 'mleader_style.ref.byblock';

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
  reference: { readonly referenceKey?: string; readonly referenceValue?: string; readonly referenceChecked?: boolean } = {},
): MLeaderStylePendingRow {
  return Object.freeze({
    id: `pending.${id}`,
    kind: 'pending',
    labelKey,
    control,
    pendingKey: PENDING_KEY,
    ...reference,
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

/** Leader Format: General (Type real, Color/Linetype/Lineweight pending), Arrowhead, Leader break. */
const LEADER_FORMAT_GROUPS: readonly MLeaderStyleFormGroup[] = Object.freeze([
  group('general', 'mleader_style.group.general', [
    realRow('pathType', 'mleader_style.row.type'),
    pendingRow('color', 'mleader_style.row.color', 'select', { referenceKey: BYBLOCK }),
    pendingRow('linetype', 'mleader_style.row.linetype', 'select', { referenceKey: BYBLOCK }),
    pendingRow('lineweight', 'mleader_style.row.lineweight', 'select', { referenceKey: BYBLOCK }),
  ]),
  group('arrowhead', 'mleader_style.group.arrowhead', [
    pendingRow('arrowheadSymbol', 'mleader_style.row.arrowheadSymbol', 'select', {
      referenceKey: 'mleader_style.ref.closedFilled',
    }),
    realRow('arrowheadSize', 'mleader_style.row.arrowheadSize'),
  ]),
  group('leaderBreak', 'mleader_style.group.leaderBreak', [
    pendingRow('breakSize', 'mleader_style.row.breakSize', 'text', { referenceValue: '0.1250' }),
  ]),
]);

/** Leader Structure: Constraints, Landing settings, Scale. */
const LEADER_STRUCTURE_GROUPS: readonly MLeaderStyleFormGroup[] = Object.freeze([
  group('constraints', 'mleader_style.group.constraints', [
    pendingRow('maxLeaderPoints', 'mleader_style.row.maxLeaderPoints', 'text', { referenceValue: '2' }),
    pendingRow('firstSegmentAngle', 'mleader_style.row.firstSegmentAngle', 'text', { referenceValue: '0' }),
    pendingRow('secondSegmentAngle', 'mleader_style.row.secondSegmentAngle', 'text', { referenceValue: '0' }),
  ]),
  group('landing', 'mleader_style.group.landing', [
    pendingRow('autoLanding', 'mleader_style.row.autoLanding', 'checkbox', { referenceChecked: true }),
    realRow('doglegLength', 'mleader_style.row.landingDistance', 'mleader_style.note.dogleg'),
  ]),
  group('scale', 'mleader_style.group.scale', [
    pendingRow('annotative', 'mleader_style.row.annotative', 'checkbox', { referenceChecked: false }),
    pendingRow('scaleToLayout', 'mleader_style.row.scaleToLayout', 'checkbox', { referenceChecked: false }),
    pendingRow('specifyScale', 'mleader_style.row.specifyScale', 'select', {
      referenceKey: 'mleader_style.ref.scale',
    }),
  ]),
]);

/** Content: Multileader Type, MText options, leader connection, block options. */
const CONTENT_GROUPS: readonly MLeaderStyleFormGroup[] = Object.freeze([
  group('multileaderType', 'mleader_style.group.multileaderType', [
    realRow('contentType', 'mleader_style.row.multileaderType'),
  ]),
  group('textOptions', 'mleader_style.group.textOptions', [
    pendingRow('defaultText', 'mleader_style.row.defaultText', 'text', {
      referenceKey: 'mleader_style.ref.defaultText',
    }),
    realRow('textStyleName', 'mleader_style.row.textStyle'),
    actionRow('textStyleButton', 'mleader_style.row.textStyleButton', 'openTextStyle'),
    realRow('textAngleType', 'mleader_style.row.textAngle', 'mleader_style.note.textAngle'),
    pendingRow('textColor', 'mleader_style.row.textColor', 'select', { referenceKey: BYBLOCK }),
    realRow('textHeight', 'mleader_style.row.textHeight'),
    pendingRow('alwaysLeftJustify', 'mleader_style.row.alwaysLeftJustify', 'checkbox', { referenceChecked: false }),
    pendingRow('frameText', 'mleader_style.row.frameText', 'checkbox', { referenceChecked: false }),
  ]),
  group('leaderConnection', 'mleader_style.group.leaderConnection', [], [
    group('horizontalAttachment', 'mleader_style.group.horizontalAttachment', [
      realRow('leftAttachment', 'mleader_style.row.leftAttachment', 'mleader_style.note.leftAttachment'),
      pendingRow('rightAttachment', 'mleader_style.row.rightAttachment', 'select', {
        referenceKey: 'mleader_style.ref.middleTopLine',
      }),
      realRow('landingGap', 'mleader_style.row.landingGap', 'mleader_style.note.landingGap'),
      pendingRow('extendLeader', 'mleader_style.row.extendLeader', 'checkbox', { referenceChecked: false }),
    ]),
    group('verticalAttachment', 'mleader_style.group.verticalAttachment', [
      pendingRow('topAttachment', 'mleader_style.row.topAttachment', 'select', {
        referenceKey: 'mleader_style.ref.middleTopLine',
      }),
      pendingRow('bottomAttachment', 'mleader_style.row.bottomAttachment', 'select', {
        referenceKey: 'mleader_style.ref.middleBottomLine',
      }),
      realRow('landingGap', 'mleader_style.row.landingGap', 'mleader_style.note.landingGap', 'verticalLandingGap'),
    ]),
  ]),
  group('blockOptions', 'mleader_style.group.blockOptions', [
    pendingRow('sourceBlock', 'mleader_style.row.sourceBlock', 'text', { referenceValue: '' }),
    pendingRow('blockAttachment', 'mleader_style.row.attachment', 'select', {
      referenceKey: 'mleader_style.ref.middleTopLine',
    }),
    pendingRow('blockColor', 'mleader_style.row.color', 'select', { referenceKey: BYBLOCK }),
    pendingRow('blockScale', 'mleader_style.row.blockScale', 'text', { referenceValue: '1.0000' }),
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

/** Which tab owns one host field (the nine fields; landingGap appears twice). */
export function mleaderStyleTabForField(field: MLeaderStyleField): MLeaderStyleTabId | null {
  for (const tab of MLEADER_STYLE_TABS) {
    if (mleaderStyleTabRows(tab.id).some(row => row.kind === 'real' && row.field === field)) return tab.id;
  }
  return null;
}
