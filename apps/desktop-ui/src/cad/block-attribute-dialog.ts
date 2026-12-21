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
//     manager's Edit.../Remove), `BATTMAN APPLY <block>` (the manager's
//     Apply), `BATTMAN SETTINGS APPLY ON|OFF` (the session switch) and
//     `EATTEDIT <block> <TAG>=<value>` — with
//     quoting the host's own tokenizer accepts and an explicit refusal when a
//     name/value cannot be represented at all (a `"` would be stripped by the
//     tokenizer).
//
// Nothing here invents a row, a flag or a text option: everything the host does
// not model stays a disabled placeholder in the components.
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
    ['multipleLines', 'M'],
  ] as const);

/**
 * The real `Modes` cell text (`I`/`C`/`V`/`P`/`L`, concatenated in the
 * reference order), or `''` when no modelled flag is set.
 *
 * `annotative` is projected by the host but deliberately has no letter here: the
 * reference's Modes legend does not define one, so inventing a letter would be a
 * fabricated notation. `multipleLines` is the minor-74 multi-line flag.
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
  noStyle: 'block_attribute.refusal.no_style',
  noLayer: 'block_attribute.refusal.no_layer',
  badHeight: 'block_attribute.refusal.bad_height',
  badNumber: 'block_attribute.refusal.bad_number',
  badWidth: 'block_attribute.refusal.bad_width',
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

/** The editable fields of the Enhanced Attribute Editor (all tabs). */
export interface EnhancedAttributeDraft {
  readonly value: string;
  readonly textStyle: string;
  readonly hAlign: CadAttributeAlignH;
  readonly vAlign: CadAttributeAlignV;
  readonly height: string;
  readonly rotation: string;
  readonly widthFactor: string;
  readonly oblique: string;
  readonly wrapWidth: string;
  readonly annotative: boolean;
  readonly backwards: boolean;
  readonly upsideDown: boolean;
  readonly layer: string;
  readonly color: string;
  readonly linetype: string;
  readonly lineweight: string;
}

/** The draft seeded from one real value row (empty fields when the host omits them). */
export function enhancedAttributeDraftFor(row: CadInsertAttributeValueStatus): EnhancedAttributeDraft {
  const text = row.text ?? null;
  const properties = row.properties ?? null;
  // A multi-line attribute stores `\P` line breaks in its text; the editor
  // textarea shows real newlines and `enhancedAttributeRowCommand` converts
  // them back to `\P` before sending the host grammar.
  const multiline = row.flags.multipleLines === true;
  return {
    value: multiline ? enhancedAttributeValueForInput(row.value) : row.value,
    textStyle: text?.style ?? '',
    hAlign: text?.hAlign ?? 'left',
    vAlign: text?.vAlign ?? 'baseline',
    height: text === null ? '' : String(text.height),
    rotation: text === null ? '' : String(text.rotation),
    widthFactor: text === null ? '' : String(text.widthFactor),
    oblique: text === null ? '' : String(text.oblique),
    wrapWidth: text === null || text.wrapWidth === null ? '' : String(text.wrapWidth),
    annotative: row.flags.annotative,
    backwards: text?.backwards ?? false,
    upsideDown: text?.upsideDown ?? false,
    layer: properties?.layer ?? '',
    color: properties?.color ?? '',
    linetype: properties?.linetype ?? '',
    lineweight: properties?.lineweight ?? '',
  };
}

/** The textarea form of a stored multi-line attribute value (`\P` → newline). */
export function enhancedAttributeValueForInput(value: string): string {
  return value.replace(/\\P/g, '\n');
}

/** The stored command form of an edited multi-line value (newline → `\P`). */
export function enhancedAttributeValueForCommand(value: string): string {
  return value.replace(/\r\n|\r|\n/g, '\\P');
}

/** One option token, or `null` when the command tokenizer cannot carry it. */
function enhancedToken(token: string): string | null {
  if (token.includes('"') || /[\r\n]/.test(token)) return null;
  return /\s/.test(token) ? `"${token}"` : token;
}

function parseDraftNumber(text: string): number | null {
  const trimmed = text.trim();
  if (trimmed === '') return null;
  const value = Number(trimmed);
  return Number.isFinite(value) ? value : null;
}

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
