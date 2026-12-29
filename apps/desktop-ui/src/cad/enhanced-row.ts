// Split out of `block-attribute-dialog.ts` (piece 3) to keep both files within the 500-line gate.
import { blockAttributesOf } from './cad-status.ts';
import type {
  CadAttributeAlignH,
  CadAttributeAlignV,
  CadBlockAttributeBlockStatus,
  CadBlockAttributeDefinitionStatus,
  CadBlockAttributeFlags,
  CadBlockAttributes,
  CadInsertAttributeValueStatus,
  CadSelectedInsertAttributesStatus,
  CadStatus,
} from './cad-status.ts';

import { BATTMAN_COMMAND, BLOCK_ATTRIBUTE_MODE_LETTERS, BLOCK_ATTRIBUTE_REFUSAL, EATTEDIT_COMMAND, attributeOrderCommand, attributeOrderMoveCommand, attributeSyncCommand, blockAttributeBlock, blockAttributeBlockLabel, blockAttributeBlockOptions, blockAttributeDefinitions, blockAttributeModel, blockAttributeModes, duplicateAttributeTags, enhancedAttributeDraftFor, enhancedAttributeEditCommand, enhancedAttributeValueForCommand, enhancedAttributeValueForInput, enhancedToken, isBattmanDialogCommand, isEnhancedAttributeEditorDialogCommand, orderTagList, parseDraftNumber, quoteToken } from "./battman-command.ts";
import type { AttributeCommandPlan, BlockAttributeBlockOption, BlockAttributeModel, BlockAttributeMoveDirection, BlockAttributeOrderRow, EnhancedAttributeDraft } from "./battman-command.ts";


/**
 * Assemble the typed `EATTEDIT` line for the selected value row and the draft.
 *
 * The assignment is always present (the host grammar requires a tag); every
 * option is sent only when it really differs from the stored row, so an
 * unchanged form refuses `no_change` instead of sending a no-op. Text options
 * are emitted only when the host projected a `text` block, and properties only
 * when it projected a `properties` block — an older host keeps those fields
 * pending instead of guessing their values.
 */
export function enhancedAttributeRowCommand(
  block: string | null | undefined,
  tag: string,
  row: CadInsertAttributeValueStatus,
  draft: EnhancedAttributeDraft,
): AttributeCommandPlan {
  const name = (block ?? '').trim();
  if (name === '') return { kind: 'refused', reasonKey: BLOCK_ATTRIBUTE_REFUSAL.noBlockName };
  if (tag.trim() === '') return { kind: 'refused', reasonKey: BLOCK_ATTRIBUTE_REFUSAL.noTag };
  const multiline = row.flags.multipleLines === true;
  const value = multiline ? enhancedAttributeValueForCommand(draft.value) : draft.value;
  if (tag.includes('=') || value.includes('"')) {
    return { kind: 'refused', reasonKey: BLOCK_ATTRIBUTE_REFUSAL.unrepresentable };
  }
  const blockToken = enhancedToken(name);
  const assignmentToken = enhancedToken(`${tag}=${value}`);
  if (blockToken === null || assignmentToken === null) {
    return { kind: 'refused', reasonKey: BLOCK_ATTRIBUTE_REFUSAL.unrepresentable };
  }
  const parts: string[] = ['EATTEDIT', blockToken, assignmentToken];
  let changed = value !== row.value;

  const text = row.text ?? null;
  if (text !== null) {
    if (draft.height !== String(text.height)) {
      const height = parseDraftNumber(draft.height);
      if (height === null || height <= 0) {
        return { kind: 'refused', reasonKey: BLOCK_ATTRIBUTE_REFUSAL.badHeight };
      }
      parts.push('HEIGHT', String(height));
      changed = true;
    }
    if (draft.rotation !== String(text.rotation)) {
      const rotation = parseDraftNumber(draft.rotation);
      if (rotation === null) {
        return { kind: 'refused', reasonKey: BLOCK_ATTRIBUTE_REFUSAL.badNumber };
      }
      parts.push('ROTATION', String(rotation));
      changed = true;
    }
    if (draft.widthFactor !== String(text.widthFactor)) {
      const width = parseDraftNumber(draft.widthFactor);
      if (width === null) {
        return { kind: 'refused', reasonKey: BLOCK_ATTRIBUTE_REFUSAL.badNumber };
      }
      if (width <= 0) {
        return { kind: 'refused', reasonKey: BLOCK_ATTRIBUTE_REFUSAL.badWidth };
      }
      parts.push('WIDTH', String(width));
      changed = true;
    }
    if (draft.oblique !== String(text.oblique)) {
      const oblique = parseDraftNumber(draft.oblique);
      if (oblique === null) {
        return { kind: 'refused', reasonKey: BLOCK_ATTRIBUTE_REFUSAL.badNumber };
      }
      parts.push('OBLIQUE', String(oblique));
      changed = true;
    }
    const currentWrap = text.wrapWidth === null ? '' : String(text.wrapWidth);
    if (draft.wrapWidth.trim() !== currentWrap) {
      const wrapText = draft.wrapWidth.trim();
      if (wrapText === '') {
        parts.push('WRAP', '0');
        changed = true;
      } else {
        const wrap = parseDraftNumber(wrapText);
        if (wrap === null) {
          return { kind: 'refused', reasonKey: BLOCK_ATTRIBUTE_REFUSAL.badNumber };
        }
        if (wrap <= 0) {
          return { kind: 'refused', reasonKey: BLOCK_ATTRIBUTE_REFUSAL.badWidth };
        }
        parts.push('WRAP', String(wrap));
        changed = true;
      }
    }
    const style = draft.textStyle.trim();
    if (style !== (text.style ?? '')) {
      if (style === '') {
        return { kind: 'refused', reasonKey: BLOCK_ATTRIBUTE_REFUSAL.noStyle };
      }
      const styleToken = enhancedToken(style);
      if (styleToken === null) {
        return { kind: 'refused', reasonKey: BLOCK_ATTRIBUTE_REFUSAL.unrepresentable };
      }
      parts.push('STYLE', styleToken);
      changed = true;
    }
    if (draft.hAlign !== text.hAlign || draft.vAlign !== text.vAlign) {
      parts.push('JUSTIFY', draft.hAlign.toUpperCase(), draft.vAlign.toUpperCase());
      changed = true;
    }
    if (draft.annotative !== row.flags.annotative) {
      parts.push('ANNOTATIVE', draft.annotative ? 'ON' : 'OFF');
      changed = true;
    }
    if (draft.backwards !== text.backwards) {
      parts.push('BACKWARDS', draft.backwards ? 'ON' : 'OFF');
      changed = true;
    }
    if (draft.upsideDown !== text.upsideDown) {
      parts.push('UPSIDEDOWN', draft.upsideDown ? 'ON' : 'OFF');
      changed = true;
    }
  }

  const properties = row.properties ?? null;
  if (properties !== null) {
    const layer = draft.layer.trim();
    if (layer !== (properties.layer ?? '')) {
      if (layer === '') {
        return { kind: 'refused', reasonKey: BLOCK_ATTRIBUTE_REFUSAL.noLayer };
      }
      const layerToken = enhancedToken(layer);
      if (layerToken === null) {
        return { kind: 'refused', reasonKey: BLOCK_ATTRIBUTE_REFUSAL.unrepresentable };
      }
      parts.push('LAYER', layerToken);
      changed = true;
    }
    for (const [keyword, value, stored] of [
      ['COLOR', draft.color.trim(), properties.color],
      ['LINETYPE', draft.linetype.trim(), properties.linetype],
      ['LINEWEIGHT', draft.lineweight.trim(), properties.lineweight],
    ] as const) {
      if (value === stored) continue;
      if (value === '') {
        return { kind: 'refused', reasonKey: BLOCK_ATTRIBUTE_REFUSAL.unrepresentable };
      }
      const token = enhancedToken(value);
      if (token === null) {
        return { kind: 'refused', reasonKey: BLOCK_ATTRIBUTE_REFUSAL.unrepresentable };
      }
      parts.push(keyword, token);
      changed = true;
    }
  }

  if (!changed) return { kind: 'refused', reasonKey: BLOCK_ATTRIBUTE_REFUSAL.noChange };
  return { kind: 'command', command: parts.join(' ') };
}

/** One real `BATTMAN EDIT` mode checkbox, in the dialog's order. */
export interface BlockAttributeEditModeField {
  readonly id:
    | 'invisible'
    | 'constant'
    | 'verify'
    | 'preset'
    | 'lockedPosition'
    | 'annotative'
    | 'multipleLines';
  readonly labelKey: string;
  /** The token the host's `MODES` grammar accepts. */
  readonly token:
    | 'INVISIBLE'
    | 'CONSTANT'
    | 'VERIFY'
    | 'PRESET'
    | 'LOCK'
    | 'ANNOTATIVE'
    | 'MULTILINE';
}

/**
 * The seven modes `AttributeFlags` really stores, in the dialog's order.
 * `Multiple lines` is the minor-74 multi-line flag (`MULTILINE` in `MODES`).
 */
export const BLOCK_ATTRIBUTE_EDIT_MODES: readonly BlockAttributeEditModeField[] = Object.freeze([
  { id: 'invisible', labelKey: 'block_attribute.field.invisible', token: 'INVISIBLE' },
  { id: 'constant', labelKey: 'block_attribute.field.constant', token: 'CONSTANT' },
  { id: 'verify', labelKey: 'block_attribute.field.verify', token: 'VERIFY' },
  { id: 'preset', labelKey: 'block_attribute.field.preset', token: 'PRESET' },
  { id: 'lockedPosition', labelKey: 'block_attribute.field.lock_position', token: 'LOCK' },
  { id: 'annotative', labelKey: 'block_attribute.field.annotative', token: 'ANNOTATIVE' },
  { id: 'multipleLines', labelKey: 'block_attribute.field.multiple_lines', token: 'MULTILINE' },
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
  readonly multipleLines: boolean;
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
    multipleLines: definition.flags.multipleLines === true,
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
    .some(key => draft[key] !== original.flags[key])
    // An older host omits `multipleLines`; absent means `false`.
    || draft.multipleLines !== (original.flags.multipleLines === true);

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

/**
 * The typed `BATTMAN APPLY <block>` line (the manager's Apply action), or an
 * explicit refusal.
 *
 * The host propagates the block's current attribute definitions to every
 * existing reference in one transaction while keeping each matching stored
 * value. The session's "Apply changes to existing references" switch gates
 * this command (`block_attribute.apply_disabled`); `ATTSYNC` ignores it.
 */
export function battmanApplyCommand(block: string | null | undefined): AttributeCommandPlan {
  const name = (block ?? '').trim();
  if (name === '') return { kind: 'refused', reasonKey: BLOCK_ATTRIBUTE_REFUSAL.noBlockName };
  const token = editToken(name, false);
  if (token === null) return { kind: 'refused', reasonKey: BLOCK_ATTRIBUTE_REFUSAL.unrepresentable };
  return { kind: 'command', command: `BATTMAN APPLY ${token}` };
}

/** The typed `BATTMAN SETTINGS APPLY ON|OFF` session switch write. */
export function battmanApplySettingsCommand(enabled: boolean): string {
  return `BATTMAN SETTINGS APPLY ${enabled ? 'ON' : 'OFF'}`;
}

/**
 * The session's real "Apply changes to existing references" switch, or `null`
 * when an older host does not report it (the Settings checkbox stays disabled).
 */
export function blockAttributeApplyExistingSetting(model: BlockAttributeModel): boolean | null {
  const value = model.report?.applyChangesToExistingReferences;
  return typeof value === 'boolean' ? value : null;
}

/**
 * The block id the manager's Select block action can adopt: the one selected
 * top-level `INSERT`'s block when that block is in the real block list, else
 * `null` (no single `INSERT` selected, or its block owns no definitions).
 */
export function blockAttributeSelectedBlockId(model: BlockAttributeModel): string | null {
  const blockId = model.selectedInsert?.blockId ?? null;
  if (blockId === null) return null;
  return model.blocks.some(block => block.blockId === blockId) ? blockId : null;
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

/** The real `Justify` horizontal tokens, in the grammar's order. */
export const ATTRIBUTE_ALIGN_H_OPTIONS: readonly { readonly value: CadAttributeAlignH; readonly labelKey: string }[] =
  Object.freeze([
    { value: 'left', labelKey: 'block_attribute.align.left' },
    { value: 'center', labelKey: 'block_attribute.align.center' },
    { value: 'right', labelKey: 'block_attribute.align.right' },
  ]);

/** The real `Justify` vertical tokens, in the grammar's order. */
export const ATTRIBUTE_ALIGN_V_OPTIONS: readonly { readonly value: CadAttributeAlignV; readonly labelKey: string }[] =
  Object.freeze([
    { value: 'baseline', labelKey: 'block_attribute.align.baseline' },
    { value: 'bottom', labelKey: 'block_attribute.align.bottom' },
    { value: 'middle', labelKey: 'block_attribute.align.middle' },
    { value: 'top', labelKey: 'block_attribute.align.top' },
  ]);

/**
 * Text Options fields that stay disabled placeholders.
 *
 * Empty: `Backwards` and `Upside down` are now real boolean writes backed by
 * `AttributeText` (minor 68), so no Text Options control remains unmodelled.
 */
export const ATTRIBUTE_TEXT_OPTION_FIELDS: readonly PendingAttributeField[] = Object.freeze([]);

/** The Properties field that stays a disabled placeholder (`Plot style` is unmodelled). */
export const ATTRIBUTE_PROPERTY_FIELDS: readonly PendingAttributeField[] = Object.freeze([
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
export { editFlags, editToken };
