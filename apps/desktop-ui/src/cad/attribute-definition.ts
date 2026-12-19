// Attribute Definition dialog model (pure data, no React/DOM).
//
// The Attribute Definition dialog (bare `ATTDEF`) is the reference's
// `Mode / Attribute / Text Settings / Insertion Point` form. This module owns the
// parts that can be decided without the DOM:
//
//   * the bare-word predicate that makes the chrome open the dialog (every
//     argument form keeps reaching the host, exactly like `BATTMAN`),
//   * the real block choices (`cad_status.blocks`, named definitions only — the
//     host's `resolve_block` needs a stored name),
//   * the draft the fields edit, seeded from real host values only
//     (`currentProperties.textHeight` for `Height`, the selected `INSERT`'s block
//     for the preselection),
//   * the typed `ATTDEF …` line, assembled with the host tokenizer's own quoting
//     rules, or an explicit refusal when the draft cannot be represented.
//
// Nothing here invents a capability: the host is the semantic authority for the
// block, the duplicate tag, the text style resolution and every limit, and it
// reports its own verdict on the command line. The dialog reports no success.
//
// Grammar mirrored (crates/cad-ui-core/src/session/commands/attribute.rs):
//   ATTDEF <block> <tag> <default> [PROMPT <text>] [POSITION <x> <y> [<z>]]
//          [HEIGHT <h>] [ROTATION <degrees>] [ORDER <n>] [WIDTH <factor>]
//          [WRAP <width>] [OBLIQUE <degrees>] [CONSTANT] [INVISIBLE] [VERIFY]
//          [PRESET] [LOCK] [ANNOTATIVE]
import { blockAttributesOf, blocksOf } from './cad-status.ts';
import type { CadStatus } from './cad-status.ts';

/** The bare word that opens the Attribute Definition dialog. */
export const ATTDEF_DIALOG_COMMAND = 'ATTDEF';

/**
 * Whether typed text is the **bare** `ATTDEF` selector.
 *
 * Every argument form (`ATTDEF <block> <tag> <default> …`, `-ATTDEF …`) is the
 * host's typed write and must not be intercepted: the dialog assembles one of
 * those lines itself and sends it through the one command funnel.
 */
export function isAttributeDefinitionDialogCommand(text: unknown): boolean {
  return String(text ?? '').trim().toUpperCase() === ATTDEF_DIALOG_COMMAND;
}

/** One real block definition the dialog can add an attribute to. */
export interface AttributeDefinitionBlockOption {
  /** The stored block name `ATTDEF` puts in its first token. */
  readonly name: string;
  /** The definition's real member count, shown next to the name. */
  readonly memberCount: number;
}

/**
 * The block choices: every **named** block definition in the open drawing.
 *
 * An unnamed definition has no stored name, so `ATTDEF` cannot address it
 * (`resolve_block` matches by name); it is left out instead of being labelled
 * with an id the host would not resolve. Duplicate spellings keep their first
 * row. The host's own table order is preserved.
 */
export function attributeDefinitionBlockOptions(
  status: Partial<CadStatus> | null | undefined,
): readonly AttributeDefinitionBlockOption[] {
  const seen = new Set<string>();
  const options: AttributeDefinitionBlockOption[] = [];
  for (const block of blocksOf(status)) {
    const name = (block.name ?? '').trim();
    if (name === '' || seen.has(name)) continue;
    seen.add(name);
    options.push({ name, memberCount: block.memberCount });
  }
  return options;
}

/** The dialog's editable draft; every field is the user's text. */
export interface AttributeDefinitionDraft {
  readonly block: string;
  readonly tag: string;
  readonly prompt: string;
  readonly defaultValue: string;
  readonly height: string;
  readonly rotation: string;
  readonly x: string;
  readonly y: string;
  readonly z: string;
  readonly invisible: boolean;
  readonly constant: boolean;
  readonly verify: boolean;
  readonly preset: boolean;
}

/** One real `Mode` checkbox, in the dialog's order. */
export interface AttributeDefinitionModeField {
  readonly id: 'invisible' | 'constant' | 'verify' | 'preset';
  readonly labelKey: string;
}

/**
 * The four modelled `Mode` flags.
 *
 * These are exactly the bits `AttributeFlags` stores for a new definition and the
 * grammar spells (`INVISIBLE`, `CONSTANT`, `VERIFY`, `PRESET`). The reference's
 * `Lock position` / `Multiple lines` boxes are not offered here: the first is not
 * exposed by the command's dialog form and the second is not modelled at all.
 */
export const ATTRIBUTE_DEFINITION_MODES: readonly AttributeDefinitionModeField[] = Object.freeze([
  { id: 'invisible', labelKey: 'attdef.mode.invisible' },
  { id: 'constant', labelKey: 'attdef.mode.constant' },
  { id: 'verify', labelKey: 'attdef.mode.verify' },
  { id: 'preset', labelKey: 'attdef.mode.preset' },
]);

/** One disabled placeholder of the reference layout. */
export interface AttributeDefinitionPendingField {
  readonly id: string;
  readonly labelKey: string;
  readonly pendingKey: string;
}

/**
 * The reference `Mode` boxes this build does not offer.
 *
 * `Lock position` is not exposed by the dialog's command form and `Multiple
 * lines` is not modelled at all, so both stay visible and disabled with their own
 * pending sentence instead of writing a flag the host would ignore.
 */
export const ATTRIBUTE_DEFINITION_PENDING_MODES: readonly AttributeDefinitionPendingField[] =
  Object.freeze([
    { id: 'lockPosition', labelKey: 'attdef.field.lock_position', pendingKey: 'attdef.pending.lock_position' },
    { id: 'multipleLines', labelKey: 'attdef.field.multiple_lines', pendingKey: 'attdef.pending.multiple_lines' },
  ]);

/**
 * The reference `Text Settings` controls this build does not model.
 *
 * `Justification` is fixed to left/baseline by the application, `Text style` is
 * the session token the host resolves (the row only displays it), `Annotative`
 * scaling is not modelled, and `Boundary width` belongs to the multi-line form
 * this build has no flag for.
 */
export const ATTRIBUTE_DEFINITION_PENDING_TEXT_SETTINGS: readonly AttributeDefinitionPendingField[] =
  Object.freeze([
    { id: 'justification', labelKey: 'attdef.field.justification', pendingKey: 'attdef.pending.justification' },
    { id: 'textStyle', labelKey: 'attdef.field.text_style', pendingKey: 'attdef.pending.text_style' },
    { id: 'annotative', labelKey: 'attdef.field.annotative', pendingKey: 'attdef.pending.annotative' },
    { id: 'boundaryWidth', labelKey: 'attdef.field.boundary_width', pendingKey: 'attdef.pending.boundary_width' },
  ]);

/**
 * Every control this build does not model, in the dialog's order.
 *
 * Rendered visible and disabled with its own pending sentence — never hidden,
 * never faked into a value the command cannot carry.
 */
export const ATTRIBUTE_DEFINITION_PENDING_FIELDS: readonly AttributeDefinitionPendingField[] =
  Object.freeze([
    ...ATTRIBUTE_DEFINITION_PENDING_MODES,
    ...ATTRIBUTE_DEFINITION_PENDING_TEXT_SETTINGS,
  ]);

/** One real `Insertion Point` coordinate field, in the reference order. */
export interface AttributeDefinitionAxisField {
  readonly axis: 'x' | 'y' | 'z';
  /** The field's DOM id, spelled out so the form's labels stay static. */
  readonly id: string;
  readonly labelKey: string;
}

/** The three real insertion-point coordinates (`POSITION <x> <y> [<z>]`). */
export const ATTRIBUTE_DEFINITION_AXES: readonly AttributeDefinitionAxisField[] = Object.freeze([
  { axis: 'x', id: 'attdef-x', labelKey: 'attdef.field.x' },
  { axis: 'y', id: 'attdef-y', labelKey: 'attdef.field.y' },
  { axis: 'z', id: 'attdef-z', labelKey: 'attdef.field.z' },
]);

/** The `Pick point` affordance's pending sentence key. */
export const ATTDEF_PICK_POINT_PENDING_KEY = 'attdef.pending.pick_point';

/** The `Help` button's pending sentence key. */
export const ATTDEF_HELP_PENDING_KEY = 'attdef.pending.help';

/**
 * The alignment every new definition gets.
 *
 * `resolved_text` in the application fixes `h_align: Left`, `v_align: Baseline`
 * with no grammar option to change them, so the disabled `Justification` row
 * shows the truth instead of an empty placeholder.
 */
export const ATTDEF_JUSTIFICATION_FIXED_KEY = 'attdef.justification.fixed';

/** The stable refusal keys the dialog translates before IPC. */
export const ATTDEF_REFUSAL = Object.freeze({
  noBlock: 'attdef.refusal.no_block',
  noTag: 'attdef.refusal.no_tag',
  badHeight: 'attdef.refusal.bad_height',
  badNumber: 'attdef.refusal.bad_number',
  unrepresentable: 'attdef.refusal.unrepresentable',
} as const);

/** One planned typed command, or an explicit refusal with its catalog key. */
export type AttributeDefinitionPlan =
  | { readonly kind: 'command'; readonly command: string }
  | { readonly kind: 'refused'; readonly reasonKey: string };

/** The `TEXTSIZE` the host reports as the current text height, or `''`. */
function reportedTextHeight(status: Partial<CadStatus> | null | undefined): string {
  const height = status?.currentProperties?.textHeight;
  if (typeof height !== 'number' || !Number.isFinite(height) || height <= 0) return '';
  return formatNumber(height);
}

/**
 * The stock draft for the open drawing.
 *
 * Real seeds only: the block comes from the selected `INSERT` (when that block is
 * a real choice) or the first named definition, and `Height` comes from the
 * host's `currentProperties.textHeight` (`TEXTSIZE`). When the host reports no
 * text height the field starts empty and `OK` stays disabled with the height
 * sentence — never a fabricated `1.0` the host did not report.
 */
export function attributeDefinitionDraftFor(
  status: Partial<CadStatus> | null | undefined,
): AttributeDefinitionDraft {
  const options = attributeDefinitionBlockOptions(status);
  const selected = (blockAttributesOf(status)?.selectedInsert?.block ?? '').trim();
  const block = selected !== '' && options.some(option => option.name === selected)
    ? selected
    : options[0]?.name ?? '';
  return {
    block,
    tag: '',
    prompt: '',
    defaultValue: '',
    height: reportedTextHeight(status),
    rotation: '0',
    x: '0',
    y: '0',
    z: '0',
    invisible: false,
    constant: false,
    verify: false,
    preset: false,
  };
}

/**
 * Format one finite number the way the host's `f64` parser reads it back.
 *
 * `String` prints the shortest round-tripping decimal and only switches to an
 * exponent outside `1e-6 … 1e21`, which Rust's float parser also accepts, so the
 * value the dialog shows is the value the command carries.
 */
export function formatNumber(value: number): string {
  return String(value);
}

/** A finite number from field text, or `null` (`''`, junk, `NaN`, `Infinity`). */
function finiteNumber(text: string): number | null {
  const trimmed = text.trim();
  if (trimmed === '') return null;
  const value = Number(trimmed);
  return Number.isFinite(value) ? value : null;
}

/**
 * Quote one token for the host's `split_quoted_tokens` grammar.
 *
 * The tokenizer drops `"` characters and treats them as grouping, so a token
 * that itself contains one can never be transmitted (`null`); a line break would
 * split the command line, so it is refused the same way. An empty token has to be
 * written as `""` to stay one positional token (the `<default>` slot is
 * positional and cannot be omitted).
 */
function quoteToken(token: string): string | null {
  if (token.includes('"') || /[\r\n]/.test(token)) return null;
  if (token.length === 0) return '""';
  return /\s/.test(token) ? `"${token}"` : token;
}

/**
 * Assemble the typed `ATTDEF …` line for one draft, or refuse it by name.
 *
 * The order is the documented one — `<block> <tag> <default>`, then `PROMPT`,
 * `POSITION`, `HEIGHT`, `ROTATION`, then the mode flags in the dialog's order —
 * so a line this function produces is a line the host parser accepts. The host
 * still re-checks the block, the tag's uniqueness, the text style row and the
 * document state; those refusals are its own and are never pre-empted here.
 */
export function attributeDefinitionCommand(
  draft: AttributeDefinitionDraft,
): AttributeDefinitionPlan {
  const block = draft.block.trim();
  if (block === '') return { kind: 'refused', reasonKey: ATTDEF_REFUSAL.noBlock };
  const blockToken = quoteToken(block);
  if (blockToken === null) return { kind: 'refused', reasonKey: ATTDEF_REFUSAL.unrepresentable };

  const tag = draft.tag.trim();
  if (tag === '') return { kind: 'refused', reasonKey: ATTDEF_REFUSAL.noTag };
  const tagToken = quoteToken(tag);
  if (tagToken === null) return { kind: 'refused', reasonKey: ATTDEF_REFUSAL.unrepresentable };

  const defaultToken = quoteToken(draft.defaultValue);
  if (defaultToken === null) return { kind: 'refused', reasonKey: ATTDEF_REFUSAL.unrepresentable };

  const promptToken = draft.prompt === '' ? null : quoteToken(draft.prompt);
  if (draft.prompt !== '' && promptToken === null) {
    return { kind: 'refused', reasonKey: ATTDEF_REFUSAL.unrepresentable };
  }

  const height = finiteNumber(draft.height);
  if (height === null || height <= 0) {
    return { kind: 'refused', reasonKey: ATTDEF_REFUSAL.badHeight };
  }
  const rotation = finiteNumber(draft.rotation);
  const x = finiteNumber(draft.x);
  const y = finiteNumber(draft.y);
  const z = finiteNumber(draft.z);
  if (rotation === null || x === null || y === null || z === null) {
    return { kind: 'refused', reasonKey: ATTDEF_REFUSAL.badNumber };
  }

  const parts: string[] = ['ATTDEF', blockToken, tagToken, defaultToken];
  if (promptToken !== null) parts.push('PROMPT', promptToken);
  // `POSITION <x> <y> [<z>]`: the elevation is optional in the grammar, so a
  // zero elevation is left out instead of being sent as a redundant token.
  parts.push('POSITION', formatNumber(x), formatNumber(y));
  if (z !== 0) parts.push(formatNumber(z));
  parts.push('HEIGHT', formatNumber(height), 'ROTATION', formatNumber(rotation));
  if (draft.invisible) parts.push('INVISIBLE');
  if (draft.constant) parts.push('CONSTANT');
  if (draft.verify) parts.push('VERIFY');
  if (draft.preset) parts.push('PRESET');
  return { kind: 'command', command: parts.join(' ') };
}
