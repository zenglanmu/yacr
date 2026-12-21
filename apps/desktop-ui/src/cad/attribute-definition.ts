// Attribute Definition dialog model (pure data, no React/DOM).
//
// The Attribute Definition dialog (bare `ATTDEF`) is the two-column form: the
// left column holds `Mode` and `Insertion Point`, the right column holds
// `Attribute` and `Text Settings`. This module owns the parts that can be
// decided without the DOM:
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
// Real writes among the visible controls: the classic mode flags plus
// `Lock position` (`LOCK`), `Multiple lines` (`MULTILINE ON`), `Justification`
// (`JUSTIFY`), `Text style` (`STYLE`), `Annotative` (`ANNOTATIVE`), `Text
// height` (`HEIGHT`), `Rotation` (`ROTATION`), `Boundary width` (`WRAP`, the
// attribute text's wrap width, only while `Multiple lines` is on) and the
// insertion point (`POSITION`). The host parser and the definition write carry
// all of them (`crates/cad-ui-core/src/session/commands/attribute.rs` and
// `crates/cad-app/src/app_drawing/attribute_commands/definition.rs`), so the
// dialog sends them on the same typed line. `WIDTH`/`OBLIQUE` stay in the
// grammar and this module's command assembly (both keep their host defaults
// here); the dialog no longer exposes them because the reference form does not.
//
// Nothing here invents a capability: the host is the semantic authority for the
// block, the duplicate tag, the text style resolution and every limit, and it
// reports its own verdict on the command line. The dialog reports no success.
//
// Grammar mirrored (crates/cad-ui-core/src/session/commands/attribute.rs):
//   ATTDEF <block> <tag> <default> [PROMPT <text>] [POSITION <x> <y> [<z>]]
//          [HEIGHT <h>] [ROTATION <degrees>] [STYLE <name>] [JUSTIFY <h> <v>]
//          [ORDER <n>] [WIDTH <factor>] [WRAP <width>] [OBLIQUE <degrees>]
//          [CONSTANT] [INVISIBLE] [VERIFY] [PRESET] [LOCK] [ANNOTATIVE]
//          [BACKWARDS] [UPSIDE_DOWN] [MULTILINE ON|OFF]
//
// The reference Attribute Definition form has no Backwards/Upside down
// controls (those live in the Enhanced Attribute Editor Text Options), so this
// dialog does not render them; the host grammar accepts them for `-ATTDEF`.
import { blockAttributesOf, blocksOf } from './cad-status.ts';
import type { CadAttributeAlignH, CadAttributeAlignV, CadStatus } from './cad-status.ts';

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
  /** `WIDTH <factor>`; `1` is the host default and is not sent. No visible field. */
  readonly widthFactor: string;
  /** `OBLIQUE <degrees>`; `0` is the host default and is not sent. No visible field. */
  readonly oblique: string;
  /**
   * `WRAP <width>` (the reference `Boundary width`); empty means no wrap. Only
   * carried while `multipleLines` is on, matching the disabled field.
   */
  readonly wrapWidth: string;
  /** `STYLE <name>`; empty keeps the session current text style. */
  readonly textStyle: string;
  /** `JUSTIFY <horizontal> <vertical>`. */
  readonly hAlign: CadAttributeAlignH;
  readonly vAlign: CadAttributeAlignV;
  readonly x: string;
  readonly y: string;
  readonly z: string;
  readonly invisible: boolean;
  readonly constant: boolean;
  readonly verify: boolean;
  readonly preset: boolean;
  readonly lockPosition: boolean;
  readonly annotative: boolean;
  /** `MULTILINE ON|OFF`: the multi-line (embedded MTEXT) attribute flag. */
  readonly multipleLines: boolean;
}

/** One real `Mode` checkbox, in the dialog's order. */
export interface AttributeDefinitionModeField {
  readonly id:
    | 'invisible'
    | 'constant'
    | 'verify'
    | 'preset'
    | 'lockPosition'
    | 'multipleLines';
  readonly labelKey: string;
}

/**
 * The six modelled `Mode` flags.
 *
 * These are exactly the bits `AttributeFlags` stores for a new definition and
 * the grammar spells (`INVISIBLE`, `CONSTANT`, `VERIFY`, `PRESET`, `LOCK`), plus
 * the minor-74 `Multiple lines` flag (`MULTILINE ON|OFF`).
 */
export const ATTRIBUTE_DEFINITION_MODES: readonly AttributeDefinitionModeField[] = Object.freeze([
  { id: 'invisible', labelKey: 'attdef.mode.invisible' },
  { id: 'constant', labelKey: 'attdef.mode.constant' },
  { id: 'verify', labelKey: 'attdef.mode.verify' },
  { id: 'preset', labelKey: 'attdef.mode.preset' },
  { id: 'lockPosition', labelKey: 'attdef.field.lock_position' },
  { id: 'multipleLines', labelKey: 'attdef.field.multiple_lines' },
]);

/** The real `Justification` horizontal choices. */
export const ATTRIBUTE_DEFINITION_JUSTIFY_H_OPTIONS: readonly { readonly value: CadAttributeAlignH; readonly labelKey: string }[] =
  Object.freeze([
    { value: 'left', labelKey: 'block_attribute.align.left' },
    { value: 'center', labelKey: 'block_attribute.align.center' },
    { value: 'right', labelKey: 'block_attribute.align.right' },
  ]);

/** The real `Justification` vertical choices. */
export const ATTRIBUTE_DEFINITION_JUSTIFY_V_OPTIONS: readonly { readonly value: CadAttributeAlignV; readonly labelKey: string }[] =
  Object.freeze([
    { value: 'baseline', labelKey: 'block_attribute.align.baseline' },
    { value: 'bottom', labelKey: 'block_attribute.align.bottom' },
    { value: 'middle', labelKey: 'block_attribute.align.middle' },
    { value: 'top', labelKey: 'block_attribute.align.top' },
  ]);

/** One combined `Justification` choice: the real host horizontal/vertical pair. */
export interface AttributeDefinitionJustificationOption {
  /** Stable `<hAlign>/<vAlign>` form used as the `<select>` value. */
  readonly value: string;
  readonly hAlign: CadAttributeAlignH;
  readonly vAlign: CadAttributeAlignV;
  readonly labelKey: string;
}

/**
 * Every combined `Justification` choice, derived from the two host enums.
 *
 * The reference form has one `Justification` dropdown; selecting an entry sets
 * both `JUSTIFY <h> <v>` values, so no host capability is lost by merging them.
 */
export const ATTRIBUTE_DEFINITION_JUSTIFICATION_OPTIONS: readonly AttributeDefinitionJustificationOption[] =
  Object.freeze([
    { value: 'left/baseline', hAlign: 'left', vAlign: 'baseline', labelKey: 'attdef.justify.left_baseline' },
    { value: 'left/bottom', hAlign: 'left', vAlign: 'bottom', labelKey: 'attdef.justify.left_bottom' },
    { value: 'left/middle', hAlign: 'left', vAlign: 'middle', labelKey: 'attdef.justify.left_middle' },
    { value: 'left/top', hAlign: 'left', vAlign: 'top', labelKey: 'attdef.justify.left_top' },
    { value: 'center/baseline', hAlign: 'center', vAlign: 'baseline', labelKey: 'attdef.justify.center_baseline' },
    { value: 'center/bottom', hAlign: 'center', vAlign: 'bottom', labelKey: 'attdef.justify.center_bottom' },
    { value: 'center/middle', hAlign: 'center', vAlign: 'middle', labelKey: 'attdef.justify.center_middle' },
    { value: 'center/top', hAlign: 'center', vAlign: 'top', labelKey: 'attdef.justify.center_top' },
    { value: 'right/baseline', hAlign: 'right', vAlign: 'baseline', labelKey: 'attdef.justify.right_baseline' },
    { value: 'right/bottom', hAlign: 'right', vAlign: 'bottom', labelKey: 'attdef.justify.right_bottom' },
    { value: 'right/middle', hAlign: 'right', vAlign: 'middle', labelKey: 'attdef.justify.right_middle' },
    { value: 'right/top', hAlign: 'right', vAlign: 'top', labelKey: 'attdef.justify.right_top' },
  ]);

/** The combined `Justification` value for a host alignment pair. */
export function attributeDefinitionJustificationValue(
  hAlign: CadAttributeAlignH,
  vAlign: CadAttributeAlignV,
): string {
  return `${hAlign}/${vAlign}`;
}

/** The host alignment pair for one combined `Justification` value, or `null`. */
export function attributeDefinitionJustificationSelection(
  value: string,
): { readonly hAlign: CadAttributeAlignH; readonly vAlign: CadAttributeAlignV } | null {
  const option = ATTRIBUTE_DEFINITION_JUSTIFICATION_OPTIONS.find(candidate => candidate.value === value);
  if (option === undefined) return null;
  return { hAlign: option.hAlign, vAlign: option.vAlign };
}

/**
 * Every real text-style choice the host reports: the session's option list,
 * the stored style rows, and the current style name (when present). Nothing is
 * invented when the host reports none.
 */
export function attributeDefinitionTextStyles(
  status: Partial<CadStatus> | null | undefined,
): readonly string[] {
  const seen = new Set<string>();
  const styles: string[] = [];
  const add = (name: unknown): void => {
    if (typeof name !== 'string') return;
    const trimmed = name.trim();
    if (trimmed === '' || seen.has(trimmed)) return;
    seen.add(trimmed);
    styles.push(trimmed);
  };
  for (const name of status?.currentProperties?.textStyleOptions ?? []) add(name);
  add(status?.currentProperties?.textStyle);
  for (const style of status?.textStyles ?? []) add(style.name);
  return styles;
}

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

/** The disabled `Specify on-screen` checkbox's short reason key. */
export const ATTDEF_SPECIFY_ON_SCREEN_PENDING_KEY = 'attdef.pending.specify_on_screen';

/** The disabled `Align below previous attribute definition` reason key. */
export const ATTDEF_ALIGN_BELOW_PENDING_KEY = 'attdef.pending.align_below';

/** The `Help` button's pending sentence key. */
export const ATTDEF_HELP_PENDING_KEY = 'attdef.pending.help';

/** The stable refusal keys the dialog translates before IPC. */
export const ATTDEF_REFUSAL = Object.freeze({
  noBlock: 'attdef.refusal.no_block',
  noTag: 'attdef.refusal.no_tag',
  badHeight: 'attdef.refusal.bad_height',
  badWidth: 'attdef.refusal.bad_width',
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
    widthFactor: '1',
    oblique: '0',
    wrapWidth: '',
    textStyle: (status?.currentProperties?.textStyle ?? '').trim(),
    hAlign: 'left',
    vAlign: 'baseline',
    x: '0',
    y: '0',
    z: '0',
    invisible: false,
    constant: false,
    verify: false,
    preset: false,
    lockPosition: false,
    annotative: false,
    multipleLines: false,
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
  const widthFactor = finiteNumber(draft.widthFactor);
  if (widthFactor === null) {
    return { kind: 'refused', reasonKey: ATTDEF_REFUSAL.badNumber };
  }
  if (widthFactor <= 0) {
    return { kind: 'refused', reasonKey: ATTDEF_REFUSAL.badWidth };
  }
  const oblique = finiteNumber(draft.oblique);
  if (oblique === null) {
    return { kind: 'refused', reasonKey: ATTDEF_REFUSAL.badNumber };
  }
  // `Boundary width` is disabled while `Multiple lines` is off, so a value left
  // in the field is neither validated nor sent: the single-line attribute has
  // no wrap width.
  let wrapWidth: number | null = null;
  if (draft.multipleLines) {
    const wrapText = draft.wrapWidth.trim();
    if (wrapText !== '') {
      wrapWidth = finiteNumber(wrapText);
      if (wrapWidth === null) {
        return { kind: 'refused', reasonKey: ATTDEF_REFUSAL.badNumber };
      }
      if (wrapWidth <= 0) {
        return { kind: 'refused', reasonKey: ATTDEF_REFUSAL.badWidth };
      }
    }
  }

  const parts: string[] = ['ATTDEF', blockToken, tagToken, defaultToken];
  if (promptToken !== null) parts.push('PROMPT', promptToken);
  // `POSITION <x> <y> [<z>]`: the elevation is optional in the grammar, so a
  // zero elevation is left out instead of being sent as a redundant token.
  parts.push('POSITION', formatNumber(x), formatNumber(y));
  if (z !== 0) parts.push(formatNumber(z));
  parts.push('HEIGHT', formatNumber(height), 'ROTATION', formatNumber(rotation));
  const textStyle = draft.textStyle.trim();
  if (textStyle !== '') {
    const styleToken = quoteToken(textStyle);
    if (styleToken === null) {
      return { kind: 'refused', reasonKey: ATTDEF_REFUSAL.unrepresentable };
    }
    parts.push('STYLE', styleToken);
  }
  if (draft.hAlign !== 'left' || draft.vAlign !== 'baseline') {
    parts.push('JUSTIFY', draft.hAlign.toUpperCase(), draft.vAlign.toUpperCase());
  }
  // `WIDTH`/`OBLIQUE` defaults are the host defaults, so they are only spelled
  // out when the draft changes them; `WRAP` exists only for a multi-line
  // attribute with a boundary set.
  if (widthFactor !== 1) parts.push('WIDTH', formatNumber(widthFactor));
  if (oblique !== 0) parts.push('OBLIQUE', formatNumber(oblique));
  if (wrapWidth !== null) parts.push('WRAP', formatNumber(wrapWidth));
  if (draft.invisible) parts.push('INVISIBLE');
  if (draft.constant) parts.push('CONSTANT');
  if (draft.verify) parts.push('VERIFY');
  if (draft.preset) parts.push('PRESET');
  if (draft.lockPosition) parts.push('LOCK');
  if (draft.annotative) parts.push('ANNOTATIVE');
  // `MULTILINE ON` is sent only when checked: the host default is single-line.
  if (draft.multipleLines) parts.push('MULTILINE', 'ON');
  return { kind: 'command', command: parts.join(' ') };
}
