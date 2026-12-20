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

export interface TextStyleModifyPlan {
  readonly keys: readonly string[];
  readonly errorKey: string | null;
  readonly changed: boolean;
}

const CONTROL = /[\u0000-\u001f\u007f]/;
const INVALID_KEY = /[\s,]/;

/** Whether typed text is the bare `STYLE` dialog selector. */
export function isTextStyleDialogCommand(text: unknown): boolean {
  return String(text ?? '').trim().toUpperCase() === 'STYLE';
}

/** The stored text styles, tolerating an older host's omission. */
export function textStyleRows(
  status: Partial<CadStatus> | null | undefined,
): readonly CadTextStyleStatus[] {
  return Array.isArray(status?.textStyles) ? status.textStyles : [];
}

/** Styles-list filter choices. */
export type TextStyleListFilterId = 'all' | 'inUse';

export interface TextStyleListFilterSpec {
  readonly id: TextStyleListFilterId;
  readonly labelKey: string;
  /** Catalog key explaining why the filter is pending on an older host. */
  readonly pendingKey: string | null;
}

export const TEXT_STYLE_LIST_FILTERS: readonly TextStyleListFilterSpec[] =
  Object.freeze([
    Object.freeze({
      id: 'all',
      labelKey: 'text_style.filter.all',
      pendingKey: null,
    }),
    Object.freeze({
      id: 'inUse',
      labelKey: 'text_style.filter.in_use',
      pendingKey: 'text_style.pending.filter',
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
 * host omits `inUse`/`usageCount`, so the Styles in use filter stays pending
 * rather than guessing from names or the current style token.
 */
export function textStyleUsageCountsKnown(
  styles: readonly CadTextStyleStatus[],
): boolean {
  return styles.length > 0 && styles.every(hasCompleteUsage);
}

/** Whether a Styles-list filter is unavailable because the host reports no counts. */
export function textStyleListFilterPending(
  filter: TextStyleListFilterId,
  styles: readonly CadTextStyleStatus[] = [],
): boolean {
  return filter === 'inUse' && !textStyleUsageCountsKnown(styles);
}

/**
 * Apply the Styles-list filter. `inUse` lists only rows whose real host usage
 * is positive; the current style is included only when it is actually
 * referenced, never merely because it is current. On an older host without
 * usage counts the filter stays a pending no-op and the option is disabled.
 */
export function filterTextStyleRows(
  styles: readonly CadTextStyleStatus[],
  filter: TextStyleListFilterId,
): readonly CadTextStyleStatus[] {
  if (filter !== 'inUse') return styles;
  if (!textStyleUsageCountsKnown(styles)) return styles;
  return styles.filter(style => style.inUse === true);
}

/** Local validation key for a style name, or `null` when it can be sent. */
export function textStyleNameErrorKey(
  rawName: unknown,
  existingNames: readonly string[],
  allowSame: string | null = null,
): string | null {
  const name = String(rawName ?? '').trim();
  if (name.length === 0) return 'text_style.error.required';
  if (CONTROL.test(name) || name.includes('"')) return 'text_style.error.invalid_name';
  const lower = name.toLowerCase();
  const same = allowSame === null ? null : allowSame.trim().toLowerCase();
  for (const existing of existingNames) {
    const candidate = existing.trim().toLowerCase();
    if (candidate !== lower) continue;
    if (same !== null && candidate === same) continue;
    return 'text_style.error.duplicate';
  }
  return null;
}

/** One token for the host's quoted-token parser (names with spaces are quoted). */
export function textStyleNameToken(rawName: unknown): string | null {
  const name = String(rawName ?? '').trim();
  if (name.length === 0 || CONTROL.test(name) || name.includes('"')) return null;
  return /\s/.test(name) ? `"${name}"` : name;
}

/** `STYLE NEW <name> [<base>]`. */
export function textStyleNewCommand(rawName: unknown, rawBase: unknown = null): string | null {
  const name = textStyleNameToken(rawName);
  if (name === null) return null;
  if (rawBase === null || rawBase === undefined || String(rawBase).trim() === '') {
    return `STYLE NEW ${name}`;
  }
  const base = textStyleNameToken(rawBase);
  return base === null ? null : `STYLE NEW ${name} ${base}`;
}

/** `STYLE RENAME <old> <new>`. */
export function textStyleRenameCommand(rawOld: unknown, rawNew: unknown): string | null {
  const old = textStyleNameToken(rawOld);
  const next = textStyleNameToken(rawNew);
  return old === null || next === null ? null : `STYLE RENAME ${old} ${next}`;
}

/** `STYLE DELETE <name>`. */
export function textStyleDeleteCommand(rawName: unknown): string | null {
  const name = textStyleNameToken(rawName);
  return name === null ? null : `STYLE DELETE ${name}`;
}

/** Local validation key for one font resource key, or `null` when usable. */
export function textStyleKeyErrorKey(rawKey: unknown): string | null {
  const key = String(rawKey ?? '').trim();
  if (key.length === 0) return 'text_style.error.key_required';
  if (CONTROL.test(key) || INVALID_KEY.test(key)) return 'text_style.error.key_invalid';
  return null;
}

/** Normalize a draft key list (trim, drop blanks, preserve first occurrence). */
export function normalizeTextStyleKeys(keys: readonly unknown[] | null | undefined): string[] {
  const result: string[] = [];
  for (const raw of Array.isArray(keys) ? keys : []) {
    const key = String(raw ?? '').trim();
    if (key.length === 0 || result.includes(key)) continue;
    result.push(key);
  }
  return result;
}

/** The key-list changes for one selected style, or the first invalid key. */
export function textStyleModifyPlan(
  style: CadTextStyleStatus,
  keys: readonly unknown[] | null | undefined,
): TextStyleModifyPlan {
  for (const raw of Array.isArray(keys) ? keys : []) {
    const errorKey = textStyleKeyErrorKey(raw);
    if (errorKey !== null) return { keys: [], errorKey, changed: false };
  }
  const next = normalizeTextStyleKeys(keys);
  const current = normalizeTextStyleKeys(style.resourceKeys);
  const changed = next.length !== current.length || next.some((key, index) => key !== current[index]);
  return { keys: next, errorKey: null, changed };
}

/** `STYLE SET <name> KEYS <key1,key2,...>` for a changed key list. */
export function textStyleKeysCommand(
  rawName: unknown,
  keys: readonly unknown[] | null | undefined,
): string | null {
  const name = textStyleNameToken(rawName);
  if (name === null) return null;
  for (const raw of Array.isArray(keys) ? keys : []) {
    if (textStyleKeyErrorKey(raw) !== null) return null;
  }
  const normalized = normalizeTextStyleKeys(keys);
  const value = normalized.length === 0 ? '""' : normalized.join(',');
  return `STYLE SET ${name} KEYS ${value}`;
}

/** The host-projected current text style token, or `null` when not reported. */
export function textStyleCurrentName(status: Partial<CadStatus> | null | undefined): string | null {
  const value = status?.currentProperties?.textStyle;
  return typeof value === 'string' && value.trim() !== '' ? value : null;
}

/** Whether `styleName` names the host's current text style. */
export function textStyleIsCurrent(styleName: string, currentName: string | null): boolean {
  return currentName !== null && styleName.trim().toLowerCase() === currentName.trim().toLowerCase();
}

/** The style the dialog selects on open: the current one, else the first row. */
export function textStyleInitialName(
  styles: readonly CadTextStyleStatus[],
  currentName: string | null,
): string | null {
  if (currentName !== null) {
    const match = styles.find(style => textStyleIsCurrent(style.name, currentName));
    if (match) return match.name;
  }
  return styles[0]?.name ?? null;
}

/** `SETVAR TEXTSTYLE <name>`, spelled exactly like the ribbon's Text Style list. */
export function textStyleCurrentCommand(rawName: unknown): string | null {
  return textStyleSetCommand(rawName);
}

export interface TextStyleSetCurrentPlan {
  readonly command: string | null;
  readonly enabled: boolean;
  readonly reasonKey: string | null;
}

/**
 * The Set Current decision for the selected row. The host's `TEXTSTYLE` token
 * (`currentProperties.textStyle`) is the only current indicator: no optimistic
 * local flag is kept, and an absent token disables the button instead of
 * guessing. `SETVAR TEXTSTYLE <name>` validates the style table on the host.
 */
export function textStyleSetCurrentPlan(
  selectedName: string | null,
  currentName: string | null,
): TextStyleSetCurrentPlan {
  if (selectedName === null || selectedName.trim() === '') {
    return { command: null, enabled: false, reasonKey: 'text_style.set_current.no_selection' };
  }
  const command = textStyleCurrentCommand(selectedName);
  if (command === null) {
    return { command: null, enabled: false, reasonKey: 'text_style.set_current.invalid_name' };
  }
  if (currentName === null) {
    return { command, enabled: false, reasonKey: 'text_style.set_current.no_current' };
  }
  if (textStyleIsCurrent(selectedName, currentName)) {
    return { command, enabled: false, reasonKey: 'text_style.set_current.already_current' };
  }
  return { command, enabled: true, reasonKey: null };
}

/** The extra text-style fields the host stores beside one row. */
export interface TextStyleAttributes {
  readonly fontName: string | null;
  readonly fontStyle: string | null;
  readonly bigFont: string | null;
  readonly useBigFont: boolean;
  readonly height: number;
  readonly widthFactor: number;
  readonly obliqueAngle: number;
  readonly backwards: boolean;
  readonly upsideDown: boolean;
  readonly vertical: boolean;
  readonly annotative: boolean;
  readonly matchOrientation: boolean;
}

/** The documented defaults of every extra field (a row that stores none). */
export const TEXT_STYLE_ATTRIBUTE_DEFAULTS: TextStyleAttributes = {
  fontName: null,
  fontStyle: null,
  bigFont: null,
  useBigFont: false,
  height: 0,
  widthFactor: 1,
  obliqueAngle: 0,
  backwards: false,
  upsideDown: false,
  vertical: false,
  annotative: false,
  matchOrientation: false,
};

/**
 * One row's extra fields, defaulted for an older host that omits them.
 *
 * The status parser already rejects a malformed row, so this only fills the
 * documented defaults for absent keys: a host built before the fields existed
 * still yields an editable, truthful row (no field, not a guessed one).
 */
export function textStyleAttributes(
  style: CadTextStyleStatus | null | undefined,
): TextStyleAttributes {
  if (!style) return TEXT_STYLE_ATTRIBUTE_DEFAULTS;
  const num = (value: unknown, fallback: number): number =>
    typeof value === 'number' && Number.isFinite(value) ? value : fallback;
  const flag = (value: unknown): boolean => value === true;
  const text = (value: unknown): string | null =>
    typeof value === 'string' && value.trim() !== '' ? value : null;
  return {
    fontName: text(style.fontName),
    fontStyle: text(style.fontStyle),
    bigFont: text(style.bigFont),
    useBigFont: flag(style.useBigFont),
    height: num(style.height, 0),
    widthFactor: num(style.widthFactor, 1),
    obliqueAngle: num(style.obliqueAngle, 0),
    backwards: flag(style.backwards),
    upsideDown: flag(style.upsideDown),
    vertical: flag(style.vertical),
    annotative: flag(style.annotative),
    matchOrientation: flag(style.matchOrientation),
  };
}

/** The editable draft of one row: text inputs stay strings until Apply. */
export interface TextStyleDraft {
  readonly fontName: string;
  readonly fontStyle: string;
  readonly bigFont: string;
  readonly useBigFont: boolean;
  readonly height: string;
  readonly widthFactor: string;
  readonly obliqueAngle: string;
  readonly backwards: boolean;
  readonly upsideDown: boolean;
  readonly vertical: boolean;
  readonly annotative: boolean;
  readonly matchOrientation: boolean;
}

/** Format a stored number for its input box (integers lose the trailing `.0`). */
export function textStyleNumberText(value: number): string {
  return Number.isFinite(value) ? String(value) : '';
}

/** The draft a selected row opens with. */
export function textStyleDraft(style: CadTextStyleStatus | null | undefined): TextStyleDraft {
  const attributes = textStyleAttributes(style);
  return {
    fontName: attributes.fontName ?? '',
    fontStyle: attributes.fontStyle ?? '',
    bigFont: attributes.bigFont ?? '',
    useBigFont: attributes.useBigFont,
    height: textStyleNumberText(attributes.height),
    widthFactor: textStyleNumberText(attributes.widthFactor),
    obliqueAngle: textStyleNumberText(attributes.obliqueAngle),
    backwards: attributes.backwards,
    upsideDown: attributes.upsideDown,
    vertical: attributes.vertical,
    annotative: attributes.annotative,
    matchOrientation: attributes.matchOrientation,
  };
}

/**
 * Apply one dialog edit to a draft. Unchecking Use Big Font also clears the
 * big-font token: the host clears `big_font` on `USE_BIG_FONT OFF`, and the
 * Big Font Name control is hidden while Use Big Font is off, so a stale token
 * must not keep the "a big font needs a primary font" rule blocking a primary
 * font clear.
 */
export function textStyleDraftEdit(
  draft: TextStyleDraft,
  id: keyof TextStyleDraft,
  value: string | boolean,
): TextStyleDraft {
  if (id === 'useBigFont' && value === false) {
    return { ...draft, useBigFont: false, bigFont: '' };
  }
  return { ...draft, [id]: value } as TextStyleDraft;
}

/** Which control a field is rendered as. */
export type TextStyleFieldKind = 'text' | 'number' | 'checkbox';

/** One editable field: its draft key, its label and its host field token. */
export interface TextStyleFieldDescriptor {
  readonly id: keyof TextStyleDraft;
  readonly labelKey: string;
  readonly kind: TextStyleFieldKind;
  /** The `STYLE SET <name> <hostField> <value>` token the host parses. */
  readonly hostField: string;
  /**
   * Conditional visibility: the Font group shows the Font Style control while
   * Use Big Font is off, and the Big Font Name control while it is on. The
   * hidden control's stored value stays on the row and is never sent unless it
   * changed.
   */
  readonly visibleWhen?: { readonly useBigFont: boolean };
}

/** One reference grouping of the editable fields (Font / Size / Effects). */
export interface TextStyleFieldGroup {
  readonly id: 'font' | 'size' | 'effects';
  readonly labelKey: string;
  readonly fields: readonly TextStyleFieldDescriptor[];
}

/**
 * The dialog's Font / Size / Effects fields. Every field is a real host write:
 * the value shown is the row's stored value and Apply sends one `STYLE SET` pair
 * per changed field. The Font group follows the reference order — Font Name →
 * Use Big Font → Font Style — and the third slot becomes Big Font Name while
 * Use Big Font is checked.
 */
export const TEXT_STYLE_FIELD_GROUPS: readonly TextStyleFieldGroup[] = [
  {
    id: 'font',
    labelKey: 'text_style.group.font',
    fields: [
      { id: 'fontName', labelKey: 'text_style.field.font_name', kind: 'text', hostField: 'FONTNAME' },
      { id: 'useBigFont', labelKey: 'text_style.field.use_big_font', kind: 'checkbox', hostField: 'USE_BIG_FONT' },
      {
        id: 'fontStyle',
        labelKey: 'text_style.field.font_style',
        kind: 'text',
        hostField: 'FONTSTYLE',
        visibleWhen: { useBigFont: false },
      },
      {
        id: 'bigFont',
        labelKey: 'text_style.field.big_font_name',
        kind: 'text',
        hostField: 'BIGFONT',
        visibleWhen: { useBigFont: true },
      },
    ],
  },
  {
    id: 'size',
    labelKey: 'text_style.group.size',
    fields: [
      { id: 'annotative', labelKey: 'text_style.field.annotative', kind: 'checkbox', hostField: 'ANNOTATIVE' },
      { id: 'matchOrientation', labelKey: 'text_style.field.match_orientation', kind: 'checkbox', hostField: 'MATCHORIENTATION' },
      { id: 'height', labelKey: 'text_style.field.height', kind: 'number', hostField: 'HEIGHT' },
    ],
  },
  {
    id: 'effects',
    labelKey: 'text_style.group.effects',
    fields: [
      { id: 'upsideDown', labelKey: 'text_style.field.upside_down', kind: 'checkbox', hostField: 'UPSIDEDOWN' },
      { id: 'backwards', labelKey: 'text_style.field.backwards', kind: 'checkbox', hostField: 'BACKWARDS' },
      { id: 'vertical', labelKey: 'text_style.field.vertical', kind: 'checkbox', hostField: 'VERTICAL' },
      { id: 'widthFactor', labelKey: 'text_style.field.width_factor', kind: 'number', hostField: 'WIDTHFACTOR' },
      { id: 'obliqueAngle', labelKey: 'text_style.field.oblique_angle', kind: 'number', hostField: 'OBLIQUE' },
    ],
  },
];

/** Whether one field is shown for the current Use Big Font state. */
export function textStyleFieldVisible(
  field: TextStyleFieldDescriptor,
  useBigFont: boolean,
): boolean {
  return field.visibleWhen === undefined || field.visibleWhen.useBigFont === useBigFont;
}

/**
 * The Font group's controls for one Use Big Font state, in display order:
 * Font Name → Use Big Font → Font Style (Font Style is replaced by Big Font
 * Name while Use Big Font is checked).
 */
export function textStyleFontFields(useBigFont: boolean): readonly TextStyleFieldDescriptor[] {
  const font = TEXT_STYLE_FIELD_GROUPS.find(group => group.id === 'font');
  return (font?.fields ?? []).filter(field => textStyleFieldVisible(field, useBigFont));
}

const FONT_TOKEN_MAX = 255;
const HEIGHT_MAX = 1_000_000;
const WIDTH_FACTOR_MAX = 100;
const OBLIQUE_ANGLE_MAX = 85;

/** Local validation key for one font token, or `null` when the host accepts it. */
export function textStyleFontTokenErrorKey(rawToken: unknown): string | null {
  const token = String(rawToken ?? '').trim();
  if (token.length === 0) return null;
  if (token.length > FONT_TOKEN_MAX) return 'text_style.error.font_invalid';
  if (CONTROL.test(token)) return 'text_style.error.font_invalid';
  if (token.includes('/') || token.includes('\\')) return 'text_style.error.font_invalid';
  return null;
}

/** Engine sentinel for the host's system default face; not a font-name token. */
const DEFAULT_FALLBACK_FACE_KEY = '__yacr_default__';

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
