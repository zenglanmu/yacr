// Pure presentation helpers for the concept profile's Tags panel.
//
// In this profile a tag is a drawing layer: the `cad_layers` answer from the
// shared layers store is the one authority for the names, the current layer and
// effective visibility. Nothing here invents a row, a current layer or a
// visibility flip; the helpers only select what the host already reported and
// map a refusal through the existing layer copy.
import type { Translator } from '../../i18n.ts';
import type { LayersState, LayerRow } from '../../layers/layers.ts';
import { CONCEPT_TAG_ACI, CONCEPT_TAG_HEX, CONCEPT_TAG_NAME_NAVIGATION_KEYS, EMPTY_CONCEPT_TAGS_FORM, LAYER_LINETYPE_SYMBOLS, TAG_NAME_FORBIDDEN, conceptTagColorParseAci, conceptTagColorParseHex, conceptTagLinetypeOptions, conceptTagLinetypeWritable, conceptTagNameErrorKey, conceptTagNameNavigation, conceptTagNameProblem, conceptTagRowKeyAction, conceptTagRowKeyInert, conceptTagsBeginColorEdit, conceptTagsBeginRename, conceptTagsCancelRemove, conceptTagsClearCreate, conceptTagsColorDraftError, conceptTagsColorPickHex, conceptTagsColorPickerValue, conceptTagsColorPlan, conceptTagsColorText, conceptTagsCreateText, conceptTagsDraftError, conceptTagsEndRename, conceptTagsFilterRows, conceptTagsHiddenEditors, conceptTagsMessage, conceptTagsRenameText, conceptTagsRequestRemove, currentConceptTag, isConceptTagNameNavigationKey, toggledVisibility } from "./current-concept.ts";
import type { ConceptTagColorDraft, ConceptTagColorField, ConceptTagColorPlan, ConceptTagHiddenEditors, ConceptTagNameNavigation, ConceptTagNameNavigationKey, ConceptTagNameProblem, ConceptTagRenameDraft, ConceptTagRowKeyAction, ConceptTagRowKeyGuards, ConceptTagRowKeyModifiers, ConceptTagsFormState } from "./current-concept.ts";

/** What one row's Dashes cell paints: the real options and the selected value. */
export interface ConceptTagLinetypeField {
  /** The writable table names offered (host spelling, symbols dropped). */
  readonly options: readonly string[];
  /** The row's current linetype as the control's value (`''` for none reported). */
  readonly selected: string;
  /** The row's host-reported linetype verbatim (may be `''`). */
  readonly current: string;
  /** The current value is non-empty but not a writable option; shown read-only. */
  readonly displayOnly: boolean;
  /** At least one writable option exists; otherwise the control stays disabled. */
  readonly editable: boolean;
}

/**
 * The Dashes cell planning for one row. The current value is selectable only
 * when the status list supplied at least one table option and the current
 * value is a concrete name; an empty or symbolic current value is shown
 * read-only and never written.
 */
export function conceptTagLinetypeField(
  hostOptions: readonly string[] | null | undefined,
  current: string,
): ConceptTagLinetypeField {
  const value = typeof current === 'string' ? current : '';
  const options = conceptTagLinetypeOptions(hostOptions, value);
  return {
    options,
    selected: value,
    current: value,
    displayOnly: value !== '' && !options.includes(value),
    editable: options.length > 0,
  };
}

/** What one Dashes choice would do: write one legal table name, or write nothing. */
export type ConceptTagLinetypePlan =
  | { readonly kind: 'write'; readonly layer: string; readonly value: string }
  | { readonly kind: 'noop'; readonly why: 'unchanged' | 'not-offered' };

/**
 * Decide the one linetype write for a row. Only a value the row's own options
 * list offers can be written: the current value is a no-op, and anything not
 * offered (blank, a symbol or an invented name) writes nothing. There is no
 * fallback option here, so the panel cannot select a value the host would
 * refuse on the user's behalf.
 */
export function conceptTagLinetypePlan(
  layer: string,
  field: ConceptTagLinetypeField,
  value: string,
): ConceptTagLinetypePlan {
  if (value === field.current) return { kind: 'noop', why: 'unchanged' };
  if (!field.editable || !field.options.includes(value)) {
    return { kind: 'noop', why: 'not-offered' };
  }
  if (!conceptTagLinetypeWritable(value)) return { kind: 'noop', why: 'not-offered' };
  return { kind: 'write', layer, value };
}

/** What the list area should show when there is no row to paint. */
export type ConceptTagsEmpty = 'loading' | 'waiting' | 'empty' | 'read_failed' | 'ready';

/**
 * Map the store's state word onto this panel's display case.
 *
 * `idle`/`loading` are the first-read window; `waiting` is the host's
 * `cad_waiting` (no session yet, not an empty drawing); a failed first read is
 * its own `read_failed` case (the refusal line above the list carries the host's
 * words); and an answered-but-empty table is `empty`, never a placeholder row.
 */
export function conceptTagsEmptyState(state: Pick<LayersState, 'phase' | 'layers'>): ConceptTagsEmpty {
  if (state.phase === 'idle' || state.phase === 'loading') return 'loading';
  if (state.phase === 'waiting') return 'waiting';
  if (state.phase === 'error' && state.layers.length === 0) return 'read_failed';
  if (state.layers.length === 0) return 'empty';
  return 'ready';
}
export { CONCEPT_TAG_NAME_NAVIGATION_KEYS, EMPTY_CONCEPT_TAGS_FORM, conceptTagColorParseAci, conceptTagColorParseHex, conceptTagLinetypeOptions, conceptTagLinetypeWritable, conceptTagNameErrorKey, conceptTagNameNavigation, conceptTagNameProblem, conceptTagRowKeyAction, conceptTagsBeginColorEdit, conceptTagsBeginRename, conceptTagsCancelRemove, conceptTagsClearCreate, conceptTagsColorDraftError, conceptTagsColorPickHex, conceptTagsColorPickerValue, conceptTagsColorPlan, conceptTagsColorText, conceptTagsCreateText, conceptTagsDraftError, conceptTagsEndRename, conceptTagsFilterRows, conceptTagsHiddenEditors, conceptTagsMessage, conceptTagsRenameText, conceptTagsRequestRemove, currentConceptTag, isConceptTagNameNavigationKey, toggledVisibility } from "./current-concept.ts";
export type { ConceptTagColorDraft, ConceptTagColorField, ConceptTagColorPlan, ConceptTagHiddenEditors, ConceptTagNameNavigation, ConceptTagNameNavigationKey, ConceptTagNameProblem, ConceptTagRenameDraft, ConceptTagRowKeyAction, ConceptTagRowKeyGuards, ConceptTagRowKeyModifiers, ConceptTagsFormState } from "./current-concept.ts";
