// The drafting profile's selection-time "Text Editor" contextual tab.
//
// The strip opens a selection-time tab at the end of the ribbon strip while the
// current selection is a text-bearing object. This build has **no in-place
// editor session** (text is edited in the `TEXTEDIT` dialog over the stored
// string); the dialog's selection toolbar applies Bold, Italic, Underline,
// Overline, Strikethrough, ACI/true colour and Clear (character, paragraph or
// all formatting; with dialog-local Undo/Redo that is separate from the
// drawing's undo stack), but
// the ribbon has no selection channel into that dialog, so the Formatting
// panel's character toggles remain placeholders that name the real dialog path
// instead of claiming no write path exists. The tab keeps the reference
// editor's eight panels in their reference order while only the controls this
// host can really run are live:
//
//   Style        style + text height + find (the real gallery), text mask pair,
//                scale text
//   Formatting   change case (typed forms), fit text
//   Paragraph    text justification (nine typed positions), text align
//   Insert       - (all pending: columns, symbol, field)
//   Spell Check  - (both pending: no dictionary/model)
//   Tools        find and replace, edit text, properties palette, text to front
//   Options      undo, redo
//   Close        - (pending: no editor session to close)
//
// Every other control is a **pending item**: a labelled, disabled placeholder
// that carries the stable `pendingKey` sentence naming the missing capability.
// The ribbon renderer disables it and shows that sentence as its tooltip (the
// compact drawer renders the same sentence as visible text), so a placeholder
// never pretends to be a button and never writes a formatting run the document
// does not store. Nothing here is a local mirror of host state: live items stay
// router commands or shell actions through the one shared funnel, and the
// gallery reads `cad_status.currentProperties` only.
//
// Two consequences worth stating, because they look like departures from the
// reference ordering and are not:
//
//   * a command whose input is a typed argument (`JUSTIFYTEXT`, `TEXTALIGN`,
//     `TCASE`) keeps its bare selector as the button (the same pattern PEDIT and
//     HATCHEDIT use: pressing the head alone is an explicit refusal that lists
//     the typed forms) and offers the real argument forms in its caret menu;
//   * the real commands this tab had before the eight-panel layout
//     (`TEXTEDIT`, `SCALETEXT`, `TEXTFIT`, `TEXTMASK`, `TEXTUNMASK`,
//     `TEXTALIGN`, `TEXTTOFRONT`, the properties palette) have no one-to-one
//     control in the reference editor. They stay in the panel that owns the same
//     concern, because this tab is their only ribbon entry and dropping them
//     would remove real capability from the UI rather than a placeholder.
//
// Detection is deliberately narrow and host-truth only: the selection must be
// non-empty and carry a single, unmixed `type` row whose value names a text
// object family (`AcDbText` / `AcDbMText`); multileaders open their own tab. A
// mixed or unknown selection shows nothing rather than guessing "some text is
// selected".
import type { CadSelection } from '../cad/cad-status-types.ts';
import type { RibbonCommandItem, RibbonItem, RibbonPanel, RibbonTab } from './ribbon-model.ts';
import { SHELL_ACTIONS } from './actions.ts';
import { TEXT_STYLE_GALLERY } from './gallery.ts';

/** Stable id of the contextual tab; never part of `RIBBON_TABS`. */
export const CONTEXTUAL_TEXT_TAB_ID = 'contextual-text';

/** Host type names that open the text contextual tab. */
export const TEXT_SELECTION_TYPES = Object.freeze([
  'AcDbText',
  'AcDbMText',
]);

/**
 * The eight panels in reference order (id, left to right).
 *
 * Exported as data so a test can assert the order without re-deriving it from
 * the frozen tab, and so a later control can be added to the right panel.
 */
export const CONTEXTUAL_TEXT_PANEL_IDS = Object.freeze([
  'contextual_text_style',
  'contextual_text_formatting',
  'contextual_text_paragraph',
  'contextual_text_insert',
  'contextual_text_spell',
  'contextual_text_tools',
  'contextual_text_options',
  'contextual_text_close',
]);

/** The catalog sentences that word one pending family (see the items below). */
export const TEXT_EDITOR_PENDING_KEYS = Object.freeze({
  annotative: 'ribbon.text_editor.pending.annotative',
  backgroundMask: 'ribbon.text_editor.pending.background_mask',
  matchFormatting: 'ribbon.text_editor.pending.match_formatting',
  richText: 'ribbon.text_editor.pending.rich_text',
  fontAndColor: 'ribbon.text_editor.pending.font_and_color',
  characterMetrics: 'ribbon.text_editor.pending.character_metrics',
  bullets: 'ribbon.text_editor.pending.bullets',
  lineSpacing: 'ribbon.text_editor.pending.line_spacing',
  paragraphAlignment: 'ribbon.text_editor.pending.paragraph_alignment',
  paragraphDialog: 'ribbon.text_editor.pending.paragraph_dialog',
  columns: 'ribbon.text_editor.pending.columns',
  symbol: 'ribbon.text_editor.pending.symbol',
  dictionaries: 'ribbon.text_editor.pending.dictionaries',
  importText: 'ribbon.text_editor.pending.import_text',
  allCaps: 'ribbon.text_editor.pending.allcaps',
  more: 'ribbon.text_editor.pending.more',
  ruler: 'ribbon.text_editor.pending.ruler',
  close: 'ribbon.text_editor.pending.close',
});

/**
 * The Formatting panel's control order, as the reference product documents it.
 *
 * Source: the reference help page "Text Editor Ribbon Contextual Tab", section
 * "Formatting Panel", whose table lists the controls in this order — Match Text
 * Formatting, Bold, Italic, Strikethrough, Underline, Overline, Stack,
 * Superscript, Subscript, Change Case, Font, Color, **Clear Formatting**,
 * Oblique Angle, Tracking, Width Factor.
 *
 * `CLEAR_FORMATTING` therefore sits **after** Font and Color. A round of notes
 * asked for it to move before them; that would have diverged from the reference
 * table (and from the older locale of the same page, which also lists the font
 * row before the clear-formatting row), so the panel keeps the documented order
 * and this constant pins it.
 *
 * `TEXTFIT` is this build's own width control — the reference Formatting panel
 * has no such row — and trails the list, where the panel puts it.
 */
export const CONTEXTUAL_TEXT_FORMATTING_ORDER = Object.freeze([
  'MATCH_FORMATTING',
  'BOLD',
  'ITALIC',
  'STRIKETHROUGH',
  'UNDERLINE',
  'OVERLINE',
  'STACK',
  'SUPERSCRIPT',
  'SUBSCRIPT',
  'TCASE',
  'FONT',
  'TEXT_COLOR',
  'CLEAR_FORMATTING',
  'OBLIQUE_ANGLE',
  'TRACKING',
  'WIDTH_FACTOR',
  'TEXTFIT',
]);

/** One labelled placeholder: no dispatch token, one stable refusal sentence. */
function pendingItem(id: string, labelKey: string, icon: string, pendingKey: string): RibbonItem {
  return Object.freeze({ id, labelKey, icon, pendingKey });
}

/** One live router command (argument forms included, e.g. `TCASE UPPER`). */
function commandItem(
  id: string,
  labelKey: string,
  icon: string,
  command: string,
  hintKey?: string,
): RibbonCommandItem {
  return Object.freeze({ id, labelKey, icon, command, ...(hintKey ? { hintKey } : {}) });
}

/** A live shell action that never touches the CAD protocol. */
function actionItem(id: string, labelKey: string, icon: string, action: string, large = false): RibbonItem {
  return Object.freeze({ id, labelKey, icon, action, ...(large ? { large: true } : {}) });
}

/**
 * The nine `JUSTIFYTEXT <horizontal> <vertical>` positions the host parses.
 *
 * The reference editor offers exactly these nine in its Text Justification
 * list; the host keeps the insertion point where it is and only changes the
 * alignment, so each row is a plain typed argument form of the base selector.
 */
const JUSTIFICATION_VARIANTS: readonly RibbonCommandItem[] = Object.freeze([
  commandItem('JUSTIFYTEXT LEFT TOP', 'ribbon.text_editor.justify_top_left', 'pencil', 'JUSTIFYTEXT LEFT TOP'),
  commandItem('JUSTIFYTEXT CENTER TOP', 'ribbon.text_editor.justify_top_center', 'pencil', 'JUSTIFYTEXT CENTER TOP'),
  commandItem('JUSTIFYTEXT RIGHT TOP', 'ribbon.text_editor.justify_top_right', 'pencil', 'JUSTIFYTEXT RIGHT TOP'),
  commandItem('JUSTIFYTEXT LEFT MIDDLE', 'ribbon.text_editor.justify_middle_left', 'pencil', 'JUSTIFYTEXT LEFT MIDDLE'),
  commandItem('JUSTIFYTEXT CENTER MIDDLE', 'ribbon.text_editor.justify_middle_center', 'pencil', 'JUSTIFYTEXT CENTER MIDDLE'),
  commandItem('JUSTIFYTEXT RIGHT MIDDLE', 'ribbon.text_editor.justify_middle_right', 'pencil', 'JUSTIFYTEXT RIGHT MIDDLE'),
  commandItem('JUSTIFYTEXT LEFT BOTTOM', 'ribbon.text_editor.justify_bottom_left', 'pencil', 'JUSTIFYTEXT LEFT BOTTOM'),
  commandItem('JUSTIFYTEXT CENTER BOTTOM', 'ribbon.text_editor.justify_bottom_center', 'pencil', 'JUSTIFYTEXT CENTER BOTTOM'),
  commandItem('JUSTIFYTEXT RIGHT BOTTOM', 'ribbon.text_editor.justify_bottom_right', 'pencil', 'JUSTIFYTEXT RIGHT BOTTOM'),
]);

/**
 * The five `TCASE` case conversions the host parses (upper, lower, title,
 * sentence, toggle). The reference "Change Case" list is the same idea applied
 * to the stored characters; this build has no display-only ALL CAPS property,
 * so the conversion is the honest control (see the All Caps pending item).
 */
const CHANGE_CASE_VARIANTS: readonly RibbonCommandItem[] = Object.freeze([
  commandItem('TCASE UPPER', 'draw.kind.tcase.upper', 'text', 'TCASE UPPER'),
  commandItem('TCASE LOWER', 'draw.kind.tcase.lower', 'text', 'TCASE LOWER'),
  commandItem('TCASE TITLE', 'draw.kind.tcase.title', 'text', 'TCASE TITLE'),
  commandItem('TCASE SENTENCE', 'draw.kind.tcase.sentence', 'text', 'TCASE SENTENCE'),
  commandItem('TCASE TOGGLE', 'draw.kind.tcase.toggle', 'text', 'TCASE TOGGLE'),
]);

const TEXT_JUSTIFICATION: RibbonCommandItem = Object.freeze({
  id: 'JUSTIFYTEXT',
  labelKey: 'ribbon.text_editor.justification',
  icon: 'pencil',
  command: 'JUSTIFYTEXT',
  hintKey: 'draw.kind.justifytext.hint',
  variants: JUSTIFICATION_VARIANTS,
});

const CHANGE_CASE: RibbonCommandItem = Object.freeze({
  id: 'TCASE',
  labelKey: 'ribbon.text_editor.change_case',
  icon: 'pencil',
  command: 'TCASE',
  hintKey: 'draw.kind.tcase.hint',
  variants: CHANGE_CASE_VARIANTS,
});

function panel(id: string, titleKey: string, items: readonly RibbonItem[]): RibbonPanel {
  return Object.freeze({ id, titleKey, items: Object.freeze([...items]) });
}

const STYLE_PANEL: RibbonPanel = Object.freeze({
  ...panel('contextual_text_style', 'ribbon.text_editor.panel.style', [
    // The real controls sit in this panel's gallery slot: the drawing's stored
    // text styles (`SETVAR TEXTSTYLE`), the session text height (`SETVAR
    // TEXTSIZE`) and the find box (`FIND`), all read from `cad_status`.
    pendingItem('ANNOTATIVE', 'ribbon.text_editor.annotative', 'refresh', TEXT_EDITOR_PENDING_KEYS.annotative),
    pendingItem('BACKGROUND_MASK', 'ribbon.text_editor.background_mask', 'palette', TEXT_EDITOR_PENDING_KEYS.backgroundMask),
    // The mask the document *does* have: an independent wiped-out frame behind
    // the estimated text extents (estimate, no association — see the hint).
    commandItem('TEXTMASK', 'draw.kind.textmask', 'eyeOff', 'TEXTMASK', 'draw.kind.textmask.hint'),
    commandItem('TEXTUNMASK', 'draw.kind.textunmask', 'eye', 'TEXTUNMASK', 'draw.kind.textunmask.hint'),
    commandItem('SCALETEXT', 'draw.kind.scaletext', 'scale', 'SCALETEXT'),
  ]),
  gallery: TEXT_STYLE_GALLERY,
});

const FORMATTING_PANEL: RibbonPanel = panel('contextual_text_formatting', 'ribbon.text_editor.panel.formatting', [
  // Bold/Italic/Strike/Underline/Overline/Color/Clear (character, paragraph
  // and all scopes) are live inside the Edit Text dialog for a real selection;
  // the ribbon still cannot start that selection, so these stay pending with
  // copy that points at the dialog (TEXT_EDITOR_PENDING_KEYS.richText /
  // .fontAndColor). No fake button.
  pendingItem('MATCH_FORMATTING', 'ribbon.text_editor.match_formatting', 'matchprop', TEXT_EDITOR_PENDING_KEYS.matchFormatting),
  pendingItem('BOLD', 'ribbon.text_editor.bold', 'text', TEXT_EDITOR_PENDING_KEYS.richText),
  pendingItem('ITALIC', 'ribbon.text_editor.italic', 'text', TEXT_EDITOR_PENDING_KEYS.richText),
  pendingItem('STRIKETHROUGH', 'ribbon.text_editor.strikethrough', 'text', TEXT_EDITOR_PENDING_KEYS.richText),
  pendingItem('UNDERLINE', 'ribbon.text_editor.underline', 'text', TEXT_EDITOR_PENDING_KEYS.richText),
  pendingItem('OVERLINE', 'ribbon.text_editor.overline', 'text', TEXT_EDITOR_PENDING_KEYS.richText),
  pendingItem('STACK', 'ribbon.text_editor.stack', 'text', TEXT_EDITOR_PENDING_KEYS.richText),
  pendingItem('SUPERSCRIPT', 'ribbon.text_editor.superscript', 'text', TEXT_EDITOR_PENDING_KEYS.richText),
  pendingItem('SUBSCRIPT', 'ribbon.text_editor.subscript', 'text', TEXT_EDITOR_PENDING_KEYS.richText),
  CHANGE_CASE,
  pendingItem('FONT', 'ribbon.text_editor.font', 'font', TEXT_EDITOR_PENDING_KEYS.fontAndColor),
  pendingItem('TEXT_COLOR', 'ribbon.text_editor.color', 'palette', TEXT_EDITOR_PENDING_KEYS.fontAndColor),
  pendingItem('CLEAR_FORMATTING', 'ribbon.text_editor.clear_formatting', 'trash', TEXT_EDITOR_PENDING_KEYS.richText),
  pendingItem('OBLIQUE_ANGLE', 'ribbon.text_editor.oblique_angle', 'angle', TEXT_EDITOR_PENDING_KEYS.characterMetrics),
  pendingItem('TRACKING', 'ribbon.text_editor.tracking', 'align', TEXT_EDITOR_PENDING_KEYS.characterMetrics),
  pendingItem('WIDTH_FACTOR', 'ribbon.text_editor.width_factor', 'scale', TEXT_EDITOR_PENDING_KEYS.characterMetrics),
  // Fit Text is the width control this build really has: it rewrites the glyph
  // height to a typed target width (estimated width, see the hint).
  commandItem('TEXTFIT', 'draw.kind.textfit', 'pencil', 'TEXTFIT', 'draw.kind.textfit.hint'),
]);

const PARAGRAPH_PANEL: RibbonPanel = panel('contextual_text_paragraph', 'ribbon.text_editor.panel.paragraph', [
  TEXT_JUSTIFICATION,
  pendingItem('BULLETS', 'ribbon.text_editor.bullets', 'list', TEXT_EDITOR_PENDING_KEYS.bullets),
  pendingItem('LINE_SPACING', 'ribbon.text_editor.line_spacing', 'align', TEXT_EDITOR_PENDING_KEYS.lineSpacing),
  pendingItem('ALIGN_LEFT', 'ribbon.text_editor.align_left', 'align', TEXT_EDITOR_PENDING_KEYS.paragraphAlignment),
  pendingItem('ALIGN_CENTER', 'ribbon.text_editor.align_center', 'align', TEXT_EDITOR_PENDING_KEYS.paragraphAlignment),
  pendingItem('ALIGN_RIGHT', 'ribbon.text_editor.align_right', 'align', TEXT_EDITOR_PENDING_KEYS.paragraphAlignment),
  pendingItem('ALIGN_JUSTIFIED', 'ribbon.text_editor.align_justified', 'align', TEXT_EDITOR_PENDING_KEYS.paragraphAlignment),
  pendingItem('ALIGN_DISTRIBUTED', 'ribbon.text_editor.align_distributed', 'align', TEXT_EDITOR_PENDING_KEYS.paragraphAlignment),
  pendingItem('PARAGRAPH', 'ribbon.text_editor.paragraph', 'pencil', TEXT_EDITOR_PENDING_KEYS.paragraphDialog),
  // Aligning several text objects to a common edge is a different operation
  // from one object's justification; it keeps its own selector (needs two or
  // more selected texts, which the shared selection gate states by name).
  commandItem('TEXTALIGN', 'draw.kind.textalign', 'align', 'TEXTALIGN', 'draw.kind.textalign.hint'),
]);

const INSERT_PANEL: RibbonPanel = panel('contextual_text_insert', 'ribbon.text_editor.panel.insert', [
  pendingItem('COLUMNS', 'ribbon.text_editor.columns', 'table', TEXT_EDITOR_PENDING_KEYS.columns),
  pendingItem('SYMBOL', 'ribbon.text_editor.symbol', 'text', TEXT_EDITOR_PENDING_KEYS.symbol),
  pendingItem('FIELD', 'ribbon.text_editor.field', 'properties', 'draw.kind.field.hint'),
]);

const SPELL_PANEL: RibbonPanel = panel('contextual_text_spell', 'ribbon.text_editor.panel.spell', [
  pendingItem('SPELL_CHECK', 'ribbon.text_editor.spell_check', 'check', 'draw.kind.spell.hint'),
  pendingItem('EDIT_DICTIONARIES', 'ribbon.text_editor.edit_dictionaries', 'list', TEXT_EDITOR_PENDING_KEYS.dictionaries),
]);

const TOOLS_PANEL: RibbonPanel = panel('contextual_text_tools', 'ribbon.text_editor.panel.tools', [
  // The chrome-local Find and Replace dialog over the existing `FIND` selector.
  actionItem('FIND_REPLACE', 'ribbon.text_editor.find_replace', 'search', SHELL_ACTIONS.findReplace, true),
  // This build's editor entry point: the dialog over the stored string.
  commandItem('TEXTEDIT', 'draw.kind.textedit', 'text', 'TEXTEDIT'),
  actionItem('PROPERTIES', 'properties.panel', 'properties', SHELL_ACTIONS.properties),
  commandItem('TEXTTOFRONT', 'draw.kind.texttofront', 'draworder', 'TEXTTOFRONT'),
  pendingItem('IMPORT_TEXT', 'ribbon.text_editor.import_text', 'open', TEXT_EDITOR_PENDING_KEYS.importText),
  pendingItem('ALLCAPS', 'ribbon.text_editor.allcaps', 'text', TEXT_EDITOR_PENDING_KEYS.allCaps),
]);

const OPTIONS_PANEL: RibbonPanel = panel('contextual_text_options', 'ribbon.text_editor.panel.options', [
  pendingItem('MORE', 'ribbon.text_editor.more', 'more', TEXT_EDITOR_PENDING_KEYS.more),
  pendingItem('RULER', 'ribbon.text_editor.ruler', 'align', TEXT_EDITOR_PENDING_KEYS.ruler),
  commandItem('UNDO', 'toolbar.undo', 'undo', 'UNDO'),
  commandItem('REDO', 'toolbar.redo', 'redo', 'REDO'),
]);

const CLOSE_PANEL: RibbonPanel = panel('contextual_text_close', 'ribbon.text_editor.panel.close', [
  pendingItem('CLOSE_EDITOR', 'ribbon.text_editor.close_editor', 'close', TEXT_EDITOR_PENDING_KEYS.close),
]);

/**
 * The text family named by the host's selection `type` row, or `null`.
 *
 * The comparison is case-insensitive (a host spelling variant still matches)
 * and only the trimmed single/unmixed value counts; a missing/blank/mixed type
 * row never opens the tab.
 */
export function textSelectionType(selection: CadSelection | null | undefined): string | null {
  if (!selection || selection.empty === true || !(selection.count > 0)) return null;
  const row = selection.rows.find(candidate => candidate.key === 'type');
  if (!row || row.mixed === true || typeof row.value !== 'string') return null;
  const value = row.value.trim().toLowerCase();
  if (!value) return null;
  return TEXT_SELECTION_TYPES.find(type => type.toLowerCase() === value) ?? null;
}

/** The frozen contextual Text Editor tab: eight panels, reference order. */
export const CONTEXTUAL_TEXT_TAB: RibbonTab = Object.freeze({
  id: CONTEXTUAL_TEXT_TAB_ID,
  labelKey: 'ribbon.contextual.text',
  contextual: true,
  panels: Object.freeze([
    STYLE_PANEL,
    FORMATTING_PANEL,
    PARAGRAPH_PANEL,
    INSERT_PANEL,
    SPELL_PANEL,
    TOOLS_PANEL,
    OPTIONS_PANEL,
    CLOSE_PANEL,
  ]),
});

/** The contextual tab for `selection`, or `null` when it is not text-only. */
export function contextualTextTab(selection: CadSelection | null | undefined): RibbonTab | null {
  return textSelectionType(selection) === null ? null : CONTEXTUAL_TEXT_TAB;
}
