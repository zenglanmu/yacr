// Text Style model (pure data, no React/DOM).
//
// The bare STYLE command opens the Text Style dialog; the typed table forms
// (`?`/LIST, NEW, RENAME, DELETE and `SET <name> <field> <value> ...`) are the
// real host writes. Each stored style row has a name, logical font resource keys
// and the extra fields the host persists beside it — the font tokens, the fixed
// height, the width factor, the oblique angle and the generation/annotative
// flags. The session `TEXTSTYLE` token (`currentProperties.textStyle`) names the
// current style.
//
// Every value here comes from `cad_status.textStyles[]`; nothing is mirrored
// locally. A dialog edit becomes one `STYLE SET` line with one `<field> <value>`
// pair per changed value, so the host applies the whole edit as one transaction /
// one undo step and refuses an out-of-range value without writing.
import { textStyleSetCommand } from '../ribbon/gallery.ts';
import type { CadStatus, CadTextStyleStatus } from '../cad/cad-status.ts';
import { fontsOf } from '../cad/cad-status-shape.ts';
import { CONTROL, DEFAULT_FALLBACK_FACE_KEY, FONT_TOKEN_MAX, HEIGHT_MAX, INVALID_KEY, OBLIQUE_ANGLE_MAX, TEXT_STYLE_ATTRIBUTE_DEFAULTS, TEXT_STYLE_FIELD_GROUPS, TEXT_STYLE_LIST_FILTERS, WIDTH_FACTOR_MAX, filterTextStyleRows, hasCompleteUsage, isTextStyleDialogCommand, normalizeTextStyleKeys, textStyleAttributes, textStyleCurrentCommand, textStyleCurrentName, textStyleDeleteCommand, textStyleDraft, textStyleDraftEdit, textStyleFieldVisible, textStyleFontFields, textStyleFontTokenErrorKey, textStyleInitialName, textStyleIsCurrent, textStyleKeyErrorKey, textStyleKeysCommand, textStyleListFilterPending, textStyleModifyPlan, textStyleNameErrorKey, textStyleNameToken, textStyleNewCommand, textStyleNumberText, textStyleRenameCommand, textStyleRows, textStyleSetCurrentPlan, textStyleUsageCountsKnown } from "./modify-plan.ts";
import type { TextStyleAttributes, TextStyleDraft, TextStyleFieldDescriptor, TextStyleFieldGroup, TextStyleFieldKind, TextStyleListFilterId, TextStyleListFilterSpec, TextStyleModifyPlan, TextStyleSetCurrentPlan } from "./modify-plan.ts";

/** How the host font list can drive the dialog's font-name controls. */
export type TextStyleFontListState = 'absent' | 'unavailable' | 'empty' | 'available';

/** The real, usable font choices projected from `cad_status.fonts`. */
export interface TextStyleFontList {
  readonly state: TextStyleFontListState;
  /** Loaded face names usable as a `FONTNAME` font token. */
  readonly names: readonly string[];
  /** Loaded SHX shape faces usable as a `BIGFONT` token. */
  readonly bigFonts: readonly string[];
  /** The host's machine reason when `available` is false, else `null`. */
  readonly reason: string | null;
  /** Catalog key for the honest note the dialog shows for this state. */
  readonly noteKey: string;
}

function faceFontName(face: { readonly key: string; readonly file: string | null }): string | null {
  const key = face.key.trim();
  if (key.length > 0 && key !== DEFAULT_FALLBACK_FACE_KEY
    && textStyleFontTokenErrorKey(key) === null) {
    return key;
  }
  const file = String(face.file ?? '').trim();
  if (file.length > 0 && textStyleFontTokenErrorKey(file) === null) return file;
  return null;
}

/**
 * Project the host's real font report (`cad_status.fonts`) into choices.
 *
 * Only `loaded` faces are offered: failed, unresolved and unsupported rows are
 * never presented as usable fonts. The system-default sentinel key is internal,
 * so its resolved file name (a real font) is used instead. Loaded SHX faces are
 * the Big Font choices; Font Style has no per-face style field in the report, so
 * it stays free text rather than inventing a style list.
 */
export function textStyleFontList(
  status: Partial<CadStatus> | null | undefined,
): TextStyleFontList {
  const answer = fontsOf(status);
  if (answer === null) {
    return {
      state: 'absent',
      names: [],
      bigFonts: [],
      reason: null,
      noteKey: 'text_style.fonts.note.absent',
    };
  }
  if (!answer.available) {
    return {
      state: 'unavailable',
      names: [],
      bigFonts: [],
      reason: answer.reason,
      noteKey: 'text_style.fonts.note.unavailable',
    };
  }
  const names: string[] = [];
  const bigFonts: string[] = [];
  const seen = new Set<string>();
  const seenBig = new Set<string>();
  for (const face of answer.faces) {
    if (face.status !== 'loaded') continue;
    const name = faceFontName(face);
    if (name === null) continue;
    const lower = name.toLowerCase();
    if (!seen.has(lower)) {
      seen.add(lower);
      names.push(name);
    }
    if (face.kind === 'shx' && !seenBig.has(lower)) {
      seenBig.add(lower);
      bigFonts.push(name);
    }
  }
  if (names.length === 0) {
    return {
      state: 'empty',
      names: [],
      bigFonts: [],
      reason: null,
      noteKey: 'text_style.fonts.note.empty',
    };
  }
  return {
    state: 'available',
    names,
    bigFonts,
    reason: null,
    noteKey: 'text_style.fonts.note.loaded',
  };
}

/**
 * The select choices for one field, or `null` when the control stays free text.
 * Only the font-name slots have a real host source; Font Style has none.
 */
export function textStyleFieldChoices(
  id: keyof TextStyleDraft,
  list: TextStyleFontList,
): readonly string[] | null {
  if (id === 'fontName') return list.names.length > 0 ? list.names : null;
  if (id === 'bigFont') return list.bigFonts.length > 0 ? list.bigFonts : null;
  return null;
}

/**
 * Select options for the current draft value: real candidates plus the stored
 * token when the report lacks it, so a style never displays a blank select.
 */
export function textStyleSelectValues(
  current: string,
  choices: readonly string[],
): readonly string[] {
  const value = current.trim();
  if (value.length === 0) return choices;
  if (choices.some(choice => choice.trim() === value)) return choices;
  return [value, ...choices];
}

function parseNumber(raw: unknown): number | null {
  const text = String(raw ?? '').trim();
  if (text.length === 0) return null;
  const value = Number(text);
  return Number.isFinite(value) ? value : null;
}

/**
 * The draft's first local refusal, or `null` when the host would accept it.
 *
 * The ranges mirror the host's `STYLE SET` grammar (finite height in
 * `0 .. 1e6`, width factor in `(0, 100]`, oblique angle inside `±85°`, token-only
 * font values, a big font needs a primary font, match orientation needs an
 * annotative style), so a typo is caught before a round trip and the dialog never
 * offers a command the host would refuse.
 */
export function textStyleDraftErrorKey(draft: TextStyleDraft): string | null {
  for (const key of [draft.fontName, draft.fontStyle, draft.bigFont]) {
    if (textStyleFontTokenErrorKey(key) !== null) return 'text_style.error.font_invalid';
  }
  const height = parseNumber(draft.height);
  if (height === null || height < 0 || height >= HEIGHT_MAX) {
    return 'text_style.error.height_invalid';
  }
  const width = parseNumber(draft.widthFactor);
  if (width === null || width <= 0 || width > WIDTH_FACTOR_MAX) {
    return 'text_style.error.width_factor_invalid';
  }
  const oblique = parseNumber(draft.obliqueAngle);
  if (oblique === null || Math.abs(oblique) > OBLIQUE_ANGLE_MAX) {
    return 'text_style.error.oblique_invalid';
  }
  const fontName = draft.fontName.trim();
  const bigFont = draft.bigFont.trim();
  if (bigFont.length > 0 && fontName.length === 0) return 'text_style.error.big_font_requires_font';
  if (draft.useBigFont && bigFont.length === 0) return 'text_style.error.use_big_font_requires_name';
  if (draft.matchOrientation && !draft.annotative) {
    return 'text_style.error.match_orientation_requires_annotative';
  }
  return null;
}

function flagToken(value: boolean): string {
  return value ? 'ON' : 'OFF';
}

function numberChanged(raw: string, stored: number): boolean {
  const parsed = parseNumber(raw);
  return parsed !== null && parsed !== stored;
}

function tokenChanged(raw: string, stored: string | null): boolean {
  return raw.trim() !== (stored ?? '').trim();
}

/**
 * The `<field> <value>` pairs one Apply must send, in host-safe order.
 *
 * Only changed values are included, so a re-stated row sends nothing. The order
 * matters twice: `BIGFONT` must precede `USE_BIG_FONT` (the host refuses "on"
 * without a token) and `ANNOTATIVE` must precede `MATCHORIENTATION`.
 */
export function textStyleAttributeAssignments(
  style: CadTextStyleStatus | null | undefined,
  draft: TextStyleDraft,
): [string, string][] {
  const stored = textStyleAttributes(style);
  const pairs: [string, string][] = [];
  if (tokenChanged(draft.fontName, stored.fontName)) {
    pairs.push(['FONTNAME', draft.fontName.trim()]);
  }
  if (tokenChanged(draft.fontStyle, stored.fontStyle)) {
    pairs.push(['FONTSTYLE', draft.fontStyle.trim()]);
  }
  if (tokenChanged(draft.bigFont, stored.bigFont)) {
    pairs.push(['BIGFONT', draft.bigFont.trim()]);
  }
  if (draft.useBigFont !== stored.useBigFont) {
    pairs.push(['USE_BIG_FONT', flagToken(draft.useBigFont)]);
  }
  if (draft.annotative !== stored.annotative) {
    pairs.push(['ANNOTATIVE', flagToken(draft.annotative)]);
  }
  if (draft.matchOrientation !== stored.matchOrientation) {
    pairs.push(['MATCHORIENTATION', flagToken(draft.matchOrientation)]);
  }
  if (numberChanged(draft.height, stored.height)) {
    pairs.push(['HEIGHT', draft.height.trim()]);
  }
  if (numberChanged(draft.widthFactor, stored.widthFactor)) {
    pairs.push(['WIDTHFACTOR', draft.widthFactor.trim()]);
  }
  if (numberChanged(draft.obliqueAngle, stored.obliqueAngle)) {
    pairs.push(['OBLIQUE', draft.obliqueAngle.trim()]);
  }
  if (draft.upsideDown !== stored.upsideDown) {
    pairs.push(['UPSIDEDOWN', flagToken(draft.upsideDown)]);
  }
  if (draft.backwards !== stored.backwards) {
    pairs.push(['BACKWARDS', flagToken(draft.backwards)]);
  }
  if (draft.vertical !== stored.vertical) {
    pairs.push(['VERTICAL', flagToken(draft.vertical)]);
  }
  return pairs;
}

export interface TextStyleApplyPlan {
  /** The one `STYLE SET` line to submit, or `null` when nothing changed. */
  readonly command: string | null;
  /** The local validation key, or `null` when the draft can be sent. */
  readonly errorKey: string | null;
  readonly changed: boolean;
}

/**
 * The whole Apply decision: the draft's field pairs plus the resource-key list,
 * as **one** command so the host records one transaction / one undo step.
 */
export function textStyleApplyPlan(
  style: CadTextStyleStatus | null | undefined,
  draft: TextStyleDraft,
  keys: readonly unknown[] | null | undefined,
): TextStyleApplyPlan {
  if (!style) return { command: null, errorKey: 'text_style.error.required', changed: false };
  const errorKey = textStyleDraftErrorKey(draft);
  if (errorKey !== null) return { command: null, errorKey, changed: false };
  const pairs = textStyleAttributeAssignments(style, draft);
  const keyPlan = textStyleModifyPlan(style, keys ?? style.resourceKeys);
  if (keyPlan.errorKey !== null) {
    return { command: null, errorKey: keyPlan.errorKey, changed: false };
  }
  const name = textStyleNameToken(style.name);
  if (name === null) return { command: null, errorKey: 'text_style.error.invalid_name', changed: false };
  const tokens = pairs.map(([field, value]) => `${field} ${quoteValue(value)}`);
  if (keyPlan.changed) {
    tokens.push(`KEYS ${keyPlan.keys.length === 0 ? '""' : keyPlan.keys.join(',')}`);
  }
  if (tokens.length === 0) return { command: null, errorKey: null, changed: false };
  return { command: `STYLE SET ${name} ${tokens.join(' ')}`, errorKey: null, changed: true };
}

/** Quote one token for the host's quoted-token parser (`""` clears a value). */
function quoteValue(value: string): string {
  const text = String(value ?? '');
  if (text.length === 0) return '""';
  return /\s/.test(text) ? `"${text}"` : text;
}

/** The static sample text in the (unmodelled) preview box. */
export const TEXT_STYLE_PREVIEW_SAMPLE = 'AaBb123';
export { TEXT_STYLE_ATTRIBUTE_DEFAULTS, TEXT_STYLE_FIELD_GROUPS, TEXT_STYLE_LIST_FILTERS, filterTextStyleRows, isTextStyleDialogCommand, normalizeTextStyleKeys, textStyleAttributes, textStyleCurrentCommand, textStyleCurrentName, textStyleDeleteCommand, textStyleDraft, textStyleDraftEdit, textStyleFieldVisible, textStyleFontFields, textStyleFontTokenErrorKey, textStyleInitialName, textStyleIsCurrent, textStyleKeyErrorKey, textStyleKeysCommand, textStyleListFilterPending, textStyleModifyPlan, textStyleNameErrorKey, textStyleNameToken, textStyleNewCommand, textStyleNumberText, textStyleRenameCommand, textStyleRows, textStyleSetCurrentPlan, textStyleUsageCountsKnown } from "./modify-plan.ts";
export type { TextStyleAttributes, TextStyleDraft, TextStyleFieldDescriptor, TextStyleFieldGroup, TextStyleFieldKind, TextStyleListFilterId, TextStyleListFilterSpec, TextStyleModifyPlan, TextStyleSetCurrentPlan } from "./modify-plan.ts";
