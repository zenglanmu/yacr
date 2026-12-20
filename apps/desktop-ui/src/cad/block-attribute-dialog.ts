// Block-attribute GUI model (pure data, no React/DOM).
//
// The Block Attribute Manager, the Block Attribute Settings shell and the
// Enhanced Attribute Editor all read the same additive status block
// (`cad_status.blockAttributes`, see `crates/cad-ui-core`), so the projections
// live here once:
//
//   * the manager's block dropdown and its `Tag`/`Prompt`/`Default`/`Modes`
//     rows are the real definitions the host reports;
//   * the editor's `Tag`/`Prompt`/`Value` rows are the selected `INSERT`'s
//     stored values, with the prompt/definition flags resolved by the host;
//   * the typed writes this build really has are assembled here —
//     `ATTSYNC <block>`, `BATTORDER <block> <tag>,<tag>,...` (the manager's
//     Move Up/Move Down), `BATTMAN EDIT ...` / `BATTMAN REMOVE ...` (the
//     manager's Edit.../Remove) and `EATTEDIT <block> <TAG>=<value>` — with
//     quoting the host's own tokenizer accepts and an explicit refusal when a
//     name/value cannot be represented at all (a `"` would be stripped by the
//     tokenizer).
//
// Nothing here invents a row, a flag or a text option: everything the host does
// not model stays a disabled placeholder in the components.
import { blockAttributesOf } from './cad-status.ts';
import type {
  CadBlockAttributeBlockStatus,
  CadBlockAttributeDefinitionStatus,
  CadBlockAttributeFlags,
  CadBlockAttributes,
  CadInsertAttributeValueStatus,
  CadSelectedInsertAttributesStatus,
  CadStatus,
} from './cad-status.ts';

/** The bare word that opens the Block Attribute Manager dialog. */
export const BATTMAN_COMMAND = 'BATTMAN';

/** The bare word that opens the Enhanced Attribute Editor dialog. */
export const EATTEDIT_COMMAND = 'EATTEDIT';

/** Whether typed text is the bare `BATTMAN` manager selector. */
export function isBattmanDialogCommand(text: unknown): boolean {
  return String(text ?? '').trim().toUpperCase() === BATTMAN_COMMAND;
}

/** Whether typed text is the bare `EATTEDIT` editor selector. */
export function isEnhancedAttributeEditorDialogCommand(text: unknown): boolean {
  return String(text ?? '').trim().toUpperCase() === EATTEDIT_COMMAND;
}

/** The status projection both dialogs read. */
export interface BlockAttributeModel {
  /** Whether an authoritative document is open. */
  readonly hasDocument: boolean;
  /** The host's additive read model, or `null` when it did not report one. */
  readonly report: CadBlockAttributes | null;
  /** One row per block definition that owns at least one `ATTDEF`. */
  readonly blocks: readonly CadBlockAttributeBlockStatus[];
  /** The one selected top-level `INSERT`, or `null`. */
  readonly selectedInsert: CadSelectedInsertAttributesStatus | null;
}

/** Read the additive `cad_status.blockAttributes` block, never guessing rows. */
export function blockAttributeModel(status: Partial<CadStatus> | null | undefined): BlockAttributeModel {
  const report = blockAttributesOf(status);
  return {
    hasDocument: (status?.documentLabel ?? null) !== null,
    report,
    blocks: report?.blocks ?? [],
    selectedInsert: report?.selectedInsert ?? null,
  };
}

/**
 * The label a block row gets where a name is required.
 *
 * A named block shows its stored name; an unnamed definition (no metadata row)
 * shows the host's own `block#<id>` identity so it stays distinguishable instead
 * of being hidden. `ATTSYNC`/`EATTEDIT` need a stored name, so the components
 * disable those writes for an unnamed row.
 */
export function blockAttributeBlockLabel(
  block: Pick<CadBlockAttributeBlockStatus, 'name' | 'blockId'>,
): string {
  return block.name ?? `block#${block.blockId}`;
}

/** The letters the reference `Modes` column uses, in its documented order. */
export const BLOCK_ATTRIBUTE_MODE_LETTERS: readonly (readonly [keyof CadBlockAttributeFlags, string])[] =
  Object.freeze([
    ['invisible', 'I'],
    ['constant', 'C'],
    ['verify', 'V'],
    ['preset', 'P'],
    ['lockedPosition', 'L'],
  ] as const);

/**
 * The real `Modes` cell text (`I`/`C`/`V`/`P`/`L`, concatenated in the
 * reference order), or `''` when no modelled flag is set.
 *
 * `annotative` is projected by the host but deliberately has no letter here: the
 * reference's Modes legend does not define one, and the Settings dialog's
 * `Annotative` column is pending, so inventing a letter would be a fabricated
 * notation.
 */
export function blockAttributeModes(flags: CadBlockAttributeFlags): string {
  return BLOCK_ATTRIBUTE_MODE_LETTERS
    .filter(([flag]) => flags[flag])
    .map(([, letter]) => letter)
    .join('');
}

/** The case-insensitive tags that occur more than once in `rows`. */
export function duplicateAttributeTags(
  rows: readonly { readonly tag: string }[],
): ReadonlySet<string> {
  const seen = new Set<string>();
  const duplicate = new Set<string>();
  for (const row of rows) {
    const key = row.tag.trim().toLowerCase();
    if (seen.has(key)) duplicate.add(key);
    else seen.add(key);
  }
  return duplicate;
}

/** One block dropdown option: the real label plus the stored name (or `null`). */
export interface BlockAttributeBlockOption {
  readonly blockId: string;
  readonly label: string;
  readonly name: string | null;
  readonly definitionCount: number;
  readonly referenceCount: number;
  readonly currentSpaceReferenceCount: number;
}

/** The dropdown options, in the host's stable name order. */
export function blockAttributeBlockOptions(
  model: BlockAttributeModel,
): readonly BlockAttributeBlockOption[] {
  return model.blocks.map(block => ({
    blockId: block.blockId,
    label: blockAttributeBlockLabel(block),
    name: block.name,
    definitionCount: block.attributes.length,
    referenceCount: block.referenceCount,
    currentSpaceReferenceCount: block.currentSpaceReferenceCount,
  }));
}

/** The definitions of the chosen block, or `[]` when it is not reported. */
export function blockAttributeDefinitions(
  model: BlockAttributeModel,
  blockId: string | null,
): readonly CadBlockAttributeDefinitionStatus[] {
  if (blockId === null) return [];
  return model.blocks.find(block => block.blockId === blockId)?.attributes ?? [];
}

/** The chosen block row, or `null`. */
export function blockAttributeBlock(
  model: BlockAttributeModel,
  blockId: string | null,
): CadBlockAttributeBlockStatus | null {
  if (blockId === null) return null;
  return model.blocks.find(block => block.blockId === blockId) ?? null;
}

/** One planned typed command, or an explicit refusal with its catalog key. */
export type AttributeCommandPlan =
  | { readonly kind: 'command'; readonly command: string }
  | { readonly kind: 'refused'; readonly reasonKey: string };

/** The stable refusal keys the dialogs translate. */
export const BLOCK_ATTRIBUTE_REFUSAL = Object.freeze({
  noBlockName: 'block_attribute.refusal.no_block_name',
  noTag: 'block_attribute.refusal.no_tag',
  unrepresentable: 'block_attribute.refusal.unrepresentable',
  noSelection: 'block_attribute.refusal.no_selection',
  noMove: 'block_attribute.refusal.no_move',
  constantAttribute: 'block_attribute.refusal.constant_attribute',
  noChange: 'block_attribute.refusal.no_change',
  constantTag: 'block_attribute.refusal.constant_tag',
  constantMode: 'block_attribute.refusal.constant_mode',
  lastAttribute: 'block_attribute.refusal.last_attribute',
  invalidTag: 'block_attribute.refusal.invalid_tag',
} as const);

/**
 * Quote one token for the host's `split_quoted_tokens` grammar.
 *
 * The tokenizer drops `"` characters and treats them as grouping, so a token
 * that itself contains `"` cannot be transmitted at all (`null`). A token with
 * whitespace is wrapped; everything else is sent verbatim.
 */
function quoteToken(token: string): string | null {
  if (token.includes('"')) return null;
  return /\s/.test(token) ? `"${token}"` : token;
}

/** The typed `ATTSYNC <block>` this build really runs, or a refusal. */
export function attributeSyncCommand(block: string | null | undefined): AttributeCommandPlan {
  const name = (block ?? '').trim();
  if (name === '') return { kind: 'refused', reasonKey: BLOCK_ATTRIBUTE_REFUSAL.noBlockName };
  const token = quoteToken(name);
  if (token === null) return { kind: 'refused', reasonKey: BLOCK_ATTRIBUTE_REFUSAL.unrepresentable };
  return { kind: 'command', command: `ATTSYNC ${token}` };
}

/**
 * One row's order-relevant data: the stored tag and the constant flag.
 *
 * `BATTORDER` names every definition tag exactly once, so the whole current
 * definition list is always sent. A constant definition is fixed in its
 * position: the manager disables Move Up/Down on it (and on the neighbouring
 * row that would shift it) and the host refuses the same move by name.
 */
export interface BlockAttributeOrderRow {
  readonly tag: string;
  readonly flags: Pick<CadBlockAttributeFlags, 'constant'>;
}

/** One comma-separated token for `BATTORDER`, or `null` when a tag cannot be carried. */
function orderTagList(tags: readonly string[]): string | null {
  if (tags.length === 0) return null;
  for (const tag of tags) {
    if (tag.trim() === '' || tag.includes(',') || tag.includes('"') || /[\r\n]/.test(tag)) return null;
  }
  return tags.join(',');
}

/** The typed `BATTORDER <block> <tag>,<tag>,...` from an explicit complete order. */
export function attributeOrderCommand(
  block: string | null | undefined,
  tags: readonly string[],
): AttributeCommandPlan {
  const name = (block ?? '').trim();
  if (name === '') return { kind: 'refused', reasonKey: BLOCK_ATTRIBUTE_REFUSAL.noBlockName };
  const blockToken = quoteToken(name);
  if (blockToken === null) return { kind: 'refused', reasonKey: BLOCK_ATTRIBUTE_REFUSAL.unrepresentable };
  const order = orderTagList(tags);
  if (order === null) return { kind: 'refused', reasonKey: BLOCK_ATTRIBUTE_REFUSAL.unrepresentable };
  const orderToken = quoteToken(order);
  if (orderToken === null) return { kind: 'refused', reasonKey: BLOCK_ATTRIBUTE_REFUSAL.unrepresentable };
  return { kind: 'command', command: `BATTORDER ${blockToken} ${orderToken}` };
}

/** The manager's two ordering actions. */
export type BlockAttributeMoveDirection = 'up' | 'down';

/**
 * The `BATTORDER` line that moves one definition row one slot, or the refusal.
 *
 * The definition rows are the host's projected `blockAttributes` order (already
 * sorted by stored `order`), so swapping two adjacent tags and sending the whole
 * list is the exact typed `BATTORDER`. Constant rows are refused here (and
 * disabled by the dialog). A missing selection or a boundary move is refused
 * instead of sending a line that would be a no-op or incomplete.
 */
export function attributeOrderMoveCommand(
  block: string | null | undefined,
  rows: readonly BlockAttributeOrderRow[],
  index: number | null,
  direction: BlockAttributeMoveDirection,
): AttributeCommandPlan {
  if (index === null || index < 0 || index >= rows.length) {
    return { kind: 'refused', reasonKey: BLOCK_ATTRIBUTE_REFUSAL.noSelection };
  }
  const target = direction === 'up' ? index - 1 : index + 1;
  if (target < 0 || target >= rows.length) {
    return { kind: 'refused', reasonKey: BLOCK_ATTRIBUTE_REFUSAL.noMove };
  }
  if (rows[index].flags.constant || rows[target].flags.constant) {
    return { kind: 'refused', reasonKey: BLOCK_ATTRIBUTE_REFUSAL.constantAttribute };
  }
  const tags = rows.map(row => row.tag);
  [tags[index], tags[target]] = [tags[target], tags[index]];
  return attributeOrderCommand(block, tags);
}

/**
 * The typed `EATTEDIT <block> <TAG>=<value>` this build really runs, or a
 * refusal.
 *
 * The host's enhanced grammar (`parse_eattedit` + `edit_values`) requires a
 * non-empty block, at least one `TAG=value` assignment, a finite positive
 * `HEIGHT`/finite `ROTATION` (not sent here), and refuses a constant definition.
 * Tags are matched ASCII case-insensitively, so the stored spelling is sent
 * unchanged. A `=` inside the tag or a `"` anywhere is unrepresentable by the
 * tokenizer and is refused before IPC instead of being silently mangled.
 */
export function enhancedAttributeEditCommand(
  block: string | null | undefined,
  tag: string,
  value: string,
): AttributeCommandPlan {
  const name = (block ?? '').trim();
  if (name === '') return { kind: 'refused', reasonKey: BLOCK_ATTRIBUTE_REFUSAL.noBlockName };
  if (tag.trim() === '') return { kind: 'refused', reasonKey: BLOCK_ATTRIBUTE_REFUSAL.noTag };
  if (tag.includes('=') || value.includes('"')) {
    return { kind: 'refused', reasonKey: BLOCK_ATTRIBUTE_REFUSAL.unrepresentable };
  }
  const blockToken = quoteToken(name);
  const assignmentToken = quoteToken(`${tag}=${value}`);
  if (blockToken === null || assignmentToken === null) {
    return { kind: 'refused', reasonKey: BLOCK_ATTRIBUTE_REFUSAL.unrepresentable };
  }
  return { kind: 'command', command: `EATTEDIT ${blockToken} ${assignmentToken}` };
}

/** One real `BATTMAN EDIT` mode checkbox, in the dialog's order. */
export interface BlockAttributeEditModeField {
  readonly id:
    | 'invisible'
    | 'constant'
    | 'verify'
    | 'preset'
    | 'lockedPosition'
    | 'annotative';
  readonly labelKey: string;
  /** The token the host's `MODES` grammar accepts. */
  readonly token:
    | 'INVISIBLE'
    | 'CONSTANT'
    | 'VERIFY'
    | 'PRESET'
    | 'LOCK'
    | 'ANNOTATIVE';
}

/**
 * The six modes `AttributeFlags` really stores, in the dialog's order.
 *
 * `Multiple lines` has no flag in this build, so it is not in this list; the
 * edit dialog renders it as a disabled placeholder instead.
 */
export const BLOCK_ATTRIBUTE_EDIT_MODES: readonly BlockAttributeEditModeField[] = Object.freeze([
  { id: 'invisible', labelKey: 'block_attribute.field.invisible', token: 'INVISIBLE' },
  { id: 'constant', labelKey: 'block_attribute.field.constant', token: 'CONSTANT' },
  { id: 'verify', labelKey: 'block_attribute.field.verify', token: 'VERIFY' },
  { id: 'preset', labelKey: 'block_attribute.field.preset', token: 'PRESET' },
  { id: 'lockedPosition', labelKey: 'block_attribute.field.lock_position', token: 'LOCK' },
  { id: 'annotative', labelKey: 'block_attribute.field.annotative', token: 'ANNOTATIVE' },
]);

/** The Edit Attribute form's draft; every field is the user's text or a flag. */
export interface BlockAttributeEditDraft {
  readonly tag: string;
  readonly prompt: string;
  readonly defaultValue: string;
  readonly invisible: boolean;
  readonly constant: boolean;
  readonly verify: boolean;
  readonly preset: boolean;
  readonly lockedPosition: boolean;
  readonly annotative: boolean;
}

/** The draft seeded from the host's real definition row (nothing invented). */
export function blockAttributeEditDraftFor(
  definition: CadBlockAttributeDefinitionStatus,
): BlockAttributeEditDraft {
  return {
    tag: definition.tag,
    prompt: definition.prompt,
    defaultValue: definition.defaultValue,
    invisible: definition.flags.invisible,
    constant: definition.flags.constant,
    verify: definition.flags.verify,
    preset: definition.flags.preset,
    lockedPosition: definition.flags.lockedPosition,
    annotative: definition.flags.annotative,
  };
}

/**
 * One `BATTMAN EDIT` token, or `null` when the tokenizer cannot carry it.
 *
 * A double quote and a line break are refused (the host tokenizer would drop
 * the quote or split the line). An empty prompt/default is a real value and is
 * sent as an explicit `""` token; an empty tag is not representable.
 */
function editToken(token: string, allowEmpty: boolean): string | null {
  if (token.includes('"') || /[\r\n]/.test(token)) return null;
  if (token === '') return allowEmpty ? '""' : null;
  return /\s/.test(token) ? `"${token}"` : token;
}

/** Whether the draft's flags differ from the stored definition flags. */
function editFlags(draft: BlockAttributeEditDraft): string {
  const tokens = BLOCK_ATTRIBUTE_EDIT_MODES
    .filter(mode => draft[mode.id])
    .map(mode => mode.token);
  return tokens.length === 0 ? 'NONE' : tokens.join(',');
}

/**
 * The typed `BATTMAN EDIT <block> <tag> [TAG <new>] [PROMPT <text>]
 * [DEFAULT <text>] [MODES <list>]` line, or an explicit refusal.
 *
 * Only the fields that actually changed are sent, so an unchanged form is
 * refused as `no_change` instead of sending a no-op. A `constant` definition
 * refuses a tag or mode change before IPC (the host refuses the same two
 * changes by name). The host still re-validates the block, the tag's
 * uniqueness and the reference migration; those verdicts are its own.
 */
export function battmanEditCommand(
  block: string | null | undefined,
  original: Pick<CadBlockAttributeDefinitionStatus, 'tag' | 'prompt' | 'defaultValue' | 'flags'>,
  draft: BlockAttributeEditDraft,
): AttributeCommandPlan {
  const name = (block ?? '').trim();
  if (name === '') return { kind: 'refused', reasonKey: BLOCK_ATTRIBUTE_REFUSAL.noBlockName };
  const blockToken = editToken(name, false);
  if (blockToken === null) return { kind: 'refused', reasonKey: BLOCK_ATTRIBUTE_REFUSAL.unrepresentable };
  const oldTagToken = editToken(original.tag, false);
  if (oldTagToken === null) return { kind: 'refused', reasonKey: BLOCK_ATTRIBUTE_REFUSAL.unrepresentable };

  const newTag = draft.tag.trim();
  if (newTag === '') return { kind: 'refused', reasonKey: BLOCK_ATTRIBUTE_REFUSAL.invalidTag };
  const tagChanged = newTag !== original.tag;
  const promptChanged = draft.prompt !== original.prompt;
  const defaultChanged = draft.defaultValue !== original.defaultValue;
  const flagsChanged = (['invisible', 'constant', 'verify', 'preset', 'lockedPosition', 'annotative'] as const)
    .some(key => draft[key] !== original.flags[key]);

  if (original.flags.constant) {
    if (tagChanged) return { kind: 'refused', reasonKey: BLOCK_ATTRIBUTE_REFUSAL.constantTag };
    if (flagsChanged) return { kind: 'refused', reasonKey: BLOCK_ATTRIBUTE_REFUSAL.constantMode };
  }
  if (!tagChanged && !promptChanged && !defaultChanged && !flagsChanged) {
    return { kind: 'refused', reasonKey: BLOCK_ATTRIBUTE_REFUSAL.noChange };
  }

  const parts: string[] = ['BATTMAN', 'EDIT', blockToken, oldTagToken];
  if (tagChanged) {
    const tagToken = editToken(newTag, false);
    if (tagToken === null) return { kind: 'refused', reasonKey: BLOCK_ATTRIBUTE_REFUSAL.unrepresentable };
    parts.push('TAG', tagToken);
  }
  if (promptChanged) {
    const promptToken = editToken(draft.prompt, true);
    if (promptToken === null) return { kind: 'refused', reasonKey: BLOCK_ATTRIBUTE_REFUSAL.unrepresentable };
    parts.push('PROMPT', promptToken);
  }
  if (defaultChanged) {
    const defaultToken = editToken(draft.defaultValue, true);
    if (defaultToken === null) return { kind: 'refused', reasonKey: BLOCK_ATTRIBUTE_REFUSAL.unrepresentable };
    parts.push('DEFAULT', defaultToken);
  }
  if (flagsChanged) {
    const modesToken = editToken(editFlags(draft), false);
    if (modesToken === null) return { kind: 'refused', reasonKey: BLOCK_ATTRIBUTE_REFUSAL.unrepresentable };
    parts.push('MODES', modesToken);
  }
  return { kind: 'command', command: parts.join(' ') };
}

/** The typed `BATTMAN REMOVE <block> <tag>` line, or an explicit refusal. */
export function battmanRemoveCommand(
  block: string | null | undefined,
  tag: string | null | undefined,
): AttributeCommandPlan {
  const name = (block ?? '').trim();
  if (name === '') return { kind: 'refused', reasonKey: BLOCK_ATTRIBUTE_REFUSAL.noBlockName };
  const trimmedTag = (tag ?? '').trim();
  if (trimmedTag === '') return { kind: 'refused', reasonKey: BLOCK_ATTRIBUTE_REFUSAL.noTag };
  const blockToken = editToken(name, false);
  const tagToken = editToken(trimmedTag, false);
  if (blockToken === null || tagToken === null) {
    return { kind: 'refused', reasonKey: BLOCK_ATTRIBUTE_REFUSAL.unrepresentable };
  }
  return { kind: 'command', command: `BATTMAN REMOVE ${blockToken} ${tagToken}` };
}

/** Whether one value row's text can be edited (a constant is fixed by definition). */
export function attributeValueEditable(row: CadInsertAttributeValueStatus): boolean {
  return !row.flags.constant;
}

/** One Enhanced Attribute Editor row with its duplicate-tag emphasis flag. */
export interface EnhancedAttributeRow {
  readonly row: CadInsertAttributeValueStatus;
  readonly duplicateTag: boolean;
}

/** The editor's real rows (empty when nothing editable is selected). */
export function enhancedAttributeRows(
  model: BlockAttributeModel,
): readonly EnhancedAttributeRow[] {
  const rows = model.selectedInsert?.attributes ?? [];
  const duplicates = duplicateAttributeTags(rows);
  return rows.map(row => ({
    row,
    duplicateTag: duplicates.has(row.tag.trim().toLowerCase()),
  }));
}

/** The rows the Enhanced Attribute Editor can actually write. */
export function enhancedAttributeEditableRows(
  model: BlockAttributeModel,
): readonly CadInsertAttributeValueStatus[] {
  return (model.selectedInsert?.attributes ?? []).filter(attributeValueEditable);
}

/** The Enhanced Attribute Editor tabs, in the reference order. */
export type EnhancedAttributeEditorTabId = 'attribute' | 'textOptions' | 'properties';

/** One editor tab descriptor. */
export interface EnhancedAttributeEditorTab {
  readonly id: EnhancedAttributeEditorTabId;
  readonly labelKey: string;
}

export const ENHANCED_ATTRIBUTE_EDITOR_TABS: readonly EnhancedAttributeEditorTab[] =
  Object.freeze([
    { id: 'attribute', labelKey: 'block_attribute.editor.tab.attribute' },
    { id: 'textOptions', labelKey: 'block_attribute.editor.tab.text_options' },
    { id: 'properties', labelKey: 'block_attribute.editor.tab.properties' },
  ]);

/** One disabled placeholder field of the Text Options / Properties tabs. */
export interface PendingAttributeField {
  readonly id: string;
  readonly labelKey: string;
  readonly pendingKey: string;
}

/** The reference Text Options fields, all pending in this build. */
export const ATTRIBUTE_TEXT_OPTION_FIELDS: readonly PendingAttributeField[] = Object.freeze([
  { id: 'textStyle', labelKey: 'block_attribute.field.text_style', pendingKey: 'block_attribute.pending.text_options' },
  { id: 'justification', labelKey: 'block_attribute.field.justification', pendingKey: 'block_attribute.pending.text_options' },
  { id: 'backwards', labelKey: 'block_attribute.field.backwards', pendingKey: 'block_attribute.pending.text_options' },
  { id: 'upsideDown', labelKey: 'block_attribute.field.upside_down', pendingKey: 'block_attribute.pending.text_options' },
  { id: 'height', labelKey: 'block_attribute.field.height', pendingKey: 'block_attribute.pending.text_options' },
  { id: 'widthFactor', labelKey: 'block_attribute.field.width_factor', pendingKey: 'block_attribute.pending.text_options' },
  { id: 'rotation', labelKey: 'block_attribute.field.rotation', pendingKey: 'block_attribute.pending.text_options' },
  { id: 'obliqueAngle', labelKey: 'block_attribute.field.oblique_angle', pendingKey: 'block_attribute.pending.text_options' },
  { id: 'annotative', labelKey: 'block_attribute.field.annotative', pendingKey: 'block_attribute.pending.text_options' },
  { id: 'boundaryWidth', labelKey: 'block_attribute.field.boundary_width', pendingKey: 'block_attribute.pending.text_options' },
]);

/** The reference Properties fields, all pending in this build. */
export const ATTRIBUTE_PROPERTY_FIELDS: readonly PendingAttributeField[] = Object.freeze([
  { id: 'layer', labelKey: 'block_attribute.field.layer', pendingKey: 'block_attribute.pending.properties' },
  { id: 'linetype', labelKey: 'block_attribute.field.linetype', pendingKey: 'block_attribute.pending.properties' },
  { id: 'color', labelKey: 'block_attribute.field.color', pendingKey: 'block_attribute.pending.properties' },
  { id: 'lineweight', labelKey: 'block_attribute.field.lineweight', pendingKey: 'block_attribute.pending.properties' },
  { id: 'plotStyle', labelKey: 'block_attribute.field.plot_style', pendingKey: 'block_attribute.pending.properties' },
]);

/** One Block Attribute Settings "Display in list" checkbox (all disabled). */
export interface BlockAttributeSettingsField {
  readonly id: string;
  readonly labelKey: string;
  readonly checked: boolean;
  /** `Tag` is always shown and can never be cleared in the reference dialog. */
  readonly locked: boolean;
}

/**
 * The Settings dialog's "Display in list" rows in the reference order.
 *
 * The checked state is the reference default only — this build models no
 * per-column display state, so every control is rendered disabled with the
 * pending note instead of pretending to filter the manager's table.
 */
export const BLOCK_ATTRIBUTE_SETTINGS_FIELDS: readonly BlockAttributeSettingsField[] =
  Object.freeze([
    { id: 'tag', labelKey: 'block_attribute.field.tag', checked: true, locked: true },
    { id: 'prompt', labelKey: 'block_attribute.field.prompt', checked: true, locked: false },
    { id: 'default', labelKey: 'block_attribute.field.default', checked: true, locked: false },
    { id: 'modes', labelKey: 'block_attribute.field.modes', checked: true, locked: false },
    { id: 'annotative', labelKey: 'block_attribute.field.annotative', checked: true, locked: false },
    { id: 'style', labelKey: 'block_attribute.field.style', checked: false, locked: false },
    { id: 'justification', labelKey: 'block_attribute.field.justification', checked: false, locked: false },
    { id: 'height', labelKey: 'block_attribute.field.height', checked: false, locked: false },
    { id: 'rotation', labelKey: 'block_attribute.field.rotation', checked: false, locked: false },
    { id: 'widthFactor', labelKey: 'block_attribute.field.width_factor', checked: false, locked: false },
    { id: 'obliqueAngle', labelKey: 'block_attribute.field.oblique_angle', checked: false, locked: false },
    { id: 'boundaryWidth', labelKey: 'block_attribute.field.boundary_width', checked: false, locked: false },
    { id: 'layer', labelKey: 'block_attribute.field.layer', checked: false, locked: false },
    { id: 'linetype', labelKey: 'block_attribute.field.linetype', checked: false, locked: false },
    { id: 'color', labelKey: 'block_attribute.field.color', checked: false, locked: false },
    { id: 'lineweight', labelKey: 'block_attribute.field.lineweight', checked: false, locked: false },
    { id: 'plotStyle', labelKey: 'block_attribute.field.plot_style', checked: false, locked: false },
  ]);

/** The manager table columns, in the reference order. */
export interface AttributeManagerColumn {
  readonly id: 'tag' | 'prompt' | 'default' | 'modes';
  readonly labelKey: string;
}

export const BLOCK_ATTRIBUTE_MANAGER_COLUMNS: readonly AttributeManagerColumn[] = Object.freeze([
  { id: 'tag', labelKey: 'block_attribute.manager.column.tag' },
  { id: 'prompt', labelKey: 'block_attribute.manager.column.prompt' },
  { id: 'default', labelKey: 'block_attribute.manager.column.default' },
  { id: 'modes', labelKey: 'block_attribute.manager.column.modes' },
]);
