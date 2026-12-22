// The drafting profile's selection-time "Text Editor" contextual tab.
//
// The strip opens a selection-time tab at the end of the ribbon strip while the
// current selection is a text-bearing object. It keeps the eight documented
// panels in order: `Style`, `Formatting`, `Paragraph`, `Insert`, `Spell Check`,
// `Tools`, `Options`, `Close`. The documented control rows keep their documented
// order; every unmodelled control is a disabled placeholder carrying the shared
// short status (`ribbon.pending.unavailable`).
//
// Real commands that have no documented row of their own (`TEXTMASK`,
// `TEXTUNMASK`, `SCALETEXT`, `TEXTFIT`, `TEXTALIGN`, `TEXTEDIT`, the properties
// palette, `TEXTTOFRONT`) stay in the panel that owns the same concern, inside
// that panel's `Additional` subgroup at the end — dropping them would remove
// real capability, and mixing them into the documented rows would misstate the
// documented panel.
//
// Live items stay router commands or shell actions through the one shared
// funnel, and the gallery reads `cad_status.currentProperties` only. A command
// whose input is a typed argument (`JUSTIFYTEXT`, `TEXTALIGN`, `TCASE`) keeps
// its bare selector as the button and offers the real argument forms in its
// caret menu.
//
// Detection is deliberately narrow and host-truth only: the selection must be
// non-empty and carry a single, unmixed `type` row whose value names a text
// object family (`AcDbText` / `AcDbMText`); multileaders open their own tab. A
// mixed or unknown selection shows nothing rather than guessing "some text is
// selected".
import type { CadSelection } from '../cad/cad-status-types.ts';
import type { RibbonCommandItem, RibbonItem, RibbonPanel, RibbonSubgroup, RibbonTab } from './ribbon-model.ts';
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

/** The shared short status every unmodelled documented control carries. */
const UNAVAILABLE = 'ribbon.pending.unavailable';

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
 * `TEXTFIT` is an additional width control with no documented row; it lives in
 * the panel's `Additional` subgroup instead of this order.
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
  hintKey: 'ribbon.text_editor.justification.hint',
  variants: JUSTIFICATION_VARIANTS,
});

const CHANGE_CASE: RibbonCommandItem = Object.freeze({
  id: 'TCASE',
  labelKey: 'ribbon.text_editor.change_case',
  icon: 'pencil',
  command: 'TCASE',
  hintKey: 'ribbon.text_editor.change_case.hint',
  variants: CHANGE_CASE_VARIANTS,
});

function subgroup(id: string, titleKey: string, items: readonly RibbonItem[]): RibbonSubgroup {
  return Object.freeze({ id, titleKey, items: Object.freeze([...items]) });
}

function panel(
  id: string,
  titleKey: string,
  items: readonly RibbonItem[],
  subgroups: readonly RibbonSubgroup[] = [],
): RibbonPanel {
  return Object.freeze({
    id,
    titleKey,
    items: Object.freeze([...items]),
    ...(subgroups.length > 0 ? { subgroups: Object.freeze([...subgroups]) } : {}),
  });
}

const STYLE_PANEL: RibbonPanel = Object.freeze({
  ...panel('contextual_text_style', 'ribbon.text_editor.panel.style', [
    // The real controls sit in this panel's gallery slot: the drawing's stored
    // text styles (`SETVAR TEXTSTYLE`), the session text height (`SETVAR
    // TEXTSIZE`) and the find box (`FIND`), all read from `cad_status`.
    pendingItem('ANNOTATIVE', 'ribbon.text_editor.annotative', 'refresh', UNAVAILABLE),
    pendingItem('BACKGROUND_MASK', 'ribbon.text_editor.background_mask', 'palette', UNAVAILABLE),
  ], [
    // Additional: the mask the document *does* have (an independent wiped-out
    // frame behind the estimated text extents, no association) and scale text.
    subgroup('contextual_text_style_extra', 'ribbon.subgroup.additional', [
      commandItem('TEXTMASK', 'draw.kind.textmask', 'eyeOff', 'TEXTMASK', 'ribbon.text_editor.textmask.hint'),
      commandItem('TEXTUNMASK', 'draw.kind.textunmask', 'eye', 'TEXTUNMASK', 'ribbon.text_editor.textunmask.hint'),
      commandItem('SCALETEXT', 'draw.kind.scaletext', 'scale', 'SCALETEXT'),
    ]),
  ]),
  gallery: TEXT_STYLE_GALLERY,
});

const FORMATTING_PANEL: RibbonPanel = panel('contextual_text_formatting', 'ribbon.text_editor.panel.formatting', [
  // The character toggles have no ribbon selection channel into the Edit Text
  // dialog, so they stay disabled placeholders. No fake button.
  pendingItem('MATCH_FORMATTING', 'ribbon.text_editor.match_formatting', 'matchprop', UNAVAILABLE),
  pendingItem('BOLD', 'ribbon.text_editor.bold', 'text', UNAVAILABLE),
  pendingItem('ITALIC', 'ribbon.text_editor.italic', 'text', UNAVAILABLE),
  pendingItem('STRIKETHROUGH', 'ribbon.text_editor.strikethrough', 'text', UNAVAILABLE),
  pendingItem('UNDERLINE', 'ribbon.text_editor.underline', 'text', UNAVAILABLE),
  pendingItem('OVERLINE', 'ribbon.text_editor.overline', 'text', UNAVAILABLE),
  pendingItem('STACK', 'ribbon.text_editor.stack', 'text', UNAVAILABLE),
  pendingItem('SUPERSCRIPT', 'ribbon.text_editor.superscript', 'text', UNAVAILABLE),
  pendingItem('SUBSCRIPT', 'ribbon.text_editor.subscript', 'text', UNAVAILABLE),
  CHANGE_CASE,
  pendingItem('FONT', 'ribbon.text_editor.font', 'font', UNAVAILABLE),
  pendingItem('TEXT_COLOR', 'ribbon.text_editor.color', 'palette', UNAVAILABLE),
  pendingItem('CLEAR_FORMATTING', 'ribbon.text_editor.clear_formatting', 'trash', UNAVAILABLE),
  pendingItem('OBLIQUE_ANGLE', 'ribbon.text_editor.oblique_angle', 'angle', UNAVAILABLE),
  pendingItem('TRACKING', 'ribbon.text_editor.tracking', 'align', UNAVAILABLE),
  pendingItem('WIDTH_FACTOR', 'ribbon.text_editor.width_factor', 'scale', UNAVAILABLE),
], [
  // Additional: Fit Text rewrites the glyph height to a typed target width.
  subgroup('contextual_text_formatting_extra', 'ribbon.subgroup.additional', [
    commandItem('TEXTFIT', 'draw.kind.textfit', 'pencil', 'TEXTFIT', 'ribbon.text_editor.textfit.hint'),
  ]),
]);

const PARAGRAPH_PANEL: RibbonPanel = panel('contextual_text_paragraph', 'ribbon.text_editor.panel.paragraph', [
  TEXT_JUSTIFICATION,
  pendingItem('BULLETS', 'ribbon.text_editor.bullets', 'list', UNAVAILABLE),
  pendingItem('LINE_SPACING', 'ribbon.text_editor.line_spacing', 'align', UNAVAILABLE),
  pendingItem('ALIGN_LEFT', 'ribbon.text_editor.align_left', 'align', UNAVAILABLE),
  pendingItem('ALIGN_CENTER', 'ribbon.text_editor.align_center', 'align', UNAVAILABLE),
  pendingItem('ALIGN_RIGHT', 'ribbon.text_editor.align_right', 'align', UNAVAILABLE),
  pendingItem('ALIGN_JUSTIFIED', 'ribbon.text_editor.align_justified', 'align', UNAVAILABLE),
  pendingItem('ALIGN_DISTRIBUTED', 'ribbon.text_editor.align_distributed', 'align', UNAVAILABLE),
  pendingItem('PARAGRAPH', 'ribbon.text_editor.paragraph', 'pencil', UNAVAILABLE),
], [
  // Additional: aligning several text objects to a common edge is a different
  // operation from one object's justification.
  subgroup('contextual_text_paragraph_extra', 'ribbon.subgroup.additional', [
    commandItem('TEXTALIGN', 'draw.kind.textalign', 'align', 'TEXTALIGN', 'ribbon.text_editor.textalign.hint'),
  ]),
]);

const INSERT_PANEL: RibbonPanel = panel('contextual_text_insert', 'ribbon.text_editor.panel.insert', [
  pendingItem('COLUMNS', 'ribbon.text_editor.columns', 'table', UNAVAILABLE),
  pendingItem('SYMBOL', 'ribbon.text_editor.symbol', 'text', UNAVAILABLE),
  pendingItem('FIELD', 'ribbon.text_editor.field', 'properties', UNAVAILABLE),
]);

const SPELL_PANEL: RibbonPanel = panel('contextual_text_spell', 'ribbon.text_editor.panel.spell', [
  pendingItem('SPELL_CHECK', 'ribbon.text_editor.spell_check', 'check', UNAVAILABLE),
  pendingItem('EDIT_DICTIONARIES', 'ribbon.text_editor.edit_dictionaries', 'list', UNAVAILABLE),
]);

const TOOLS_PANEL: RibbonPanel = panel('contextual_text_tools', 'ribbon.text_editor.panel.tools', [
  // The chrome-local Find and Replace dialog over the existing `FIND` selector.
  actionItem('FIND_REPLACE', 'ribbon.text_editor.find_replace', 'search', SHELL_ACTIONS.findReplace, true),
  pendingItem('IMPORT_TEXT', 'ribbon.text_editor.import_text', 'open', UNAVAILABLE),
  pendingItem('ALLCAPS', 'ribbon.text_editor.allcaps', 'text', UNAVAILABLE),
], [
  // Additional: the real editor entry point (dialog over the stored string),
  // the properties palette and bring-text-to-front have no documented row.
  subgroup('contextual_text_tools_extra', 'ribbon.subgroup.additional', [
    commandItem('TEXTEDIT', 'draw.kind.textedit', 'text', 'TEXTEDIT'),
    actionItem('PROPERTIES', 'properties.panel', 'properties', SHELL_ACTIONS.properties),
    commandItem('TEXTTOFRONT', 'draw.kind.texttofront', 'draworder', 'TEXTTOFRONT'),
  ]),
]);

const OPTIONS_PANEL: RibbonPanel = panel('contextual_text_options', 'ribbon.text_editor.panel.options', [
  pendingItem('MORE', 'ribbon.text_editor.more', 'more', UNAVAILABLE),
  pendingItem('RULER', 'ribbon.text_editor.ruler', 'align', UNAVAILABLE),
  commandItem('UNDO', 'toolbar.undo', 'undo', 'UNDO'),
  commandItem('REDO', 'toolbar.redo', 'redo', 'REDO'),
]);

const CLOSE_PANEL: RibbonPanel = panel('contextual_text_close', 'ribbon.text_editor.panel.close', [
  pendingItem('CLOSE_EDITOR', 'ribbon.text_editor.close_editor', 'close', UNAVAILABLE),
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
