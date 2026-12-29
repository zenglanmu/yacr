// Split out of `block-attribute-dialog.ts` (piece 2) to keep both files within the 500-line gate.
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
export { enhancedToken, orderTagList, parseDraftNumber, quoteToken };
