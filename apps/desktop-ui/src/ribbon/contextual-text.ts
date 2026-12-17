// The drafting profile's selection-time contextual ribbon tab (AutoCAD's
// "Text Editor" tab).
//
// AutoCAD shows a contextual tab at the end of the ribbon strip while the
// current selection is a text-bearing object. The tab is presentation only:
// every item is a real command or shell action and still travels through the
// one shared admission/dispatch funnel (`runItem`), and the tab never replaces
// the permanent `RIBBON_TABS` order used by the reference structure fixture.
//
// Detection is deliberately narrow and host-truth only: the selection must be
// non-empty and carry a single, unmixed `type` row whose value names a text
// object family (`AcDbText` / `AcDbMText` / `AcDbMultiLeader`). A mixed or
// unknown selection shows nothing rather than guessing "some text is selected".
import type { CadSelection } from '../cad/cad-status-types.ts';
import type { RibbonTab } from './ribbon-model.ts';

/** Stable id of the contextual tab; never part of `RIBBON_TABS`. */
export const CONTEXTUAL_TEXT_TAB_ID = 'contextual-text';

/** Host type names that open the text contextual tab. */
export const TEXT_SELECTION_TYPES = Object.freeze([
  'AcDbText',
  'AcDbMText',
  'AcDbMultiLeader',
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

/** The frozen contextual Text Editor tab. */
export const CONTEXTUAL_TEXT_TAB: RibbonTab = Object.freeze({
  id: CONTEXTUAL_TEXT_TAB_ID,
  labelKey: 'ribbon.contextual.text',
  contextual: true,
  panels: [
    Object.freeze({
      id: 'contextual_text_edit',
      titleKey: 'ribbon.panel.contextual_text',
      items: Object.freeze([
        Object.freeze({
          id: 'TEXTEDIT',
          labelKey: 'draw.kind.textedit',
          icon: 'text',
          command: 'TEXTEDIT',
          large: true,
        }),
        Object.freeze({ id: 'SCALETEXT', labelKey: 'draw.kind.scaletext', icon: 'scale', command: 'SCALETEXT' }),
        Object.freeze({ id: 'TEXTFIT', labelKey: 'draw.kind.textfit', icon: 'pencil', command: 'TEXTFIT' }),
        Object.freeze({ id: 'JUSTIFYTEXT', labelKey: 'draw.kind.justifytext', icon: 'pencil', command: 'JUSTIFYTEXT' }),
        Object.freeze({ id: 'TEXTALIGN', labelKey: 'draw.kind.textalign', icon: 'align', command: 'TEXTALIGN' }),
        Object.freeze({ id: 'TEXTMASK', labelKey: 'draw.kind.textmask', icon: 'eyeOff', command: 'TEXTMASK' }),
        Object.freeze({ id: 'TEXTUNMASK', labelKey: 'draw.kind.textunmask', icon: 'eye', command: 'TEXTUNMASK' }),
      ]),
    }),
    Object.freeze({
      id: 'contextual_text_tools',
      titleKey: 'properties.panel',
      items: Object.freeze([
        Object.freeze({
          id: 'PROPERTIES',
          labelKey: 'properties.panel',
          icon: 'properties',
          action: 'properties',
          large: true,
        }),
        Object.freeze({ id: 'TEXTTOFRONT', labelKey: 'draw.kind.texttofront', icon: 'draworder', command: 'TEXTTOFRONT' }),
      ]),
    }),
  ],
});

/** The contextual tab for `selection`, or `null` when it is not text-only. */
export function contextualTextTab(selection: CadSelection | null | undefined): RibbonTab | null {
  return textSelectionType(selection) === null ? null : CONTEXTUAL_TEXT_TAB;
}
