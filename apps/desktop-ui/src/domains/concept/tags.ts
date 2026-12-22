// Pure presentation helpers for the concept profile's Tags panel.
//
// In this profile a tag is a drawing layer: the `cad_layers` answer from the
// shared layers store is the one authority for the names, the current layer and
// effective visibility. Nothing here invents a row, a current layer or a
// visibility flip; the helpers only select what the host already reported and
// map a refusal through the existing layer copy.
import type { Translator } from '../../i18n.ts';
import type { LayersState, LayerRow } from '../../layers/layers.ts';

/** The current tag the host reports: its `active` name, else a row's `current` flag. */
export function currentConceptTag(state: Pick<LayersState, 'active' | 'layers'>): string | null {
  if (typeof state.active === 'string' && state.active !== '') return state.active;
  return state.layers.find(layer => layer.current)?.name ?? null;
}

/** The next effective visibility for one row: the inverse of what the host reported. */
export function toggledVisibility(row: Pick<LayerRow, 'visible'>): boolean {
  return row.visible !== true;
}

/**
 * The one refusal line for this panel. A refusal this panel made itself (a
 * blank or illegal tag name) is shown first because it belongs to the attempt
 * still on screen; a read or write refusal follows with the host's own reason
 * word for word (the panel never paraphrases or hides it).
 */
export function conceptTagsMessage(
  t: Translator,
  error: LayersState['error'],
  draftError: string | null = null,
): string | null {
  if (draftError !== null) return t(draftError);
  if (error === null) return null;
  if (error.kind !== 'mutation') return t('layers.read_failed', { reason: error.reason });
  return t('layers.write_failed', { reason: error.reason });
}

/** What a tag name the user typed may need to be refused for, before any write. */
export type ConceptTagNameProblem = 'empty' | 'illegal';

const TAG_NAME_FORBIDDEN = /["\u0000-\u001f\u007f]/;

/**
 * The basic local check on a new or renamed tag.
 *
 * Only two cases are decided here: a blank name (the drawing would refuse it
 * too) and a double quote or control character (the layer-name grammar cannot
 * carry them). Uniqueness, case folding and every other rule stay the host's,
 * so its own refusal is what the panel reports.
 */
export function conceptTagNameProblem(raw: string): ConceptTagNameProblem | null {
  const name = raw.trim();
  if (name === '') return 'empty';
  if (TAG_NAME_FORBIDDEN.test(name)) return 'illegal';
  return null;
}

/** The catalog key for one local name problem. */
export function conceptTagNameErrorKey(problem: ConceptTagNameProblem): string {
  return problem === 'empty' ? 'concept.tags.name_empty' : 'concept.tags.name_illegal';
}

/** The open inline draft inside the Tags panel (at most one row editor/confirm). */
export interface ConceptTagRenameDraft {
  /** The host-reported name of the row being renamed. */
  readonly layer: string;
  /** The text currently in the rename field. */
  readonly text: string;
}

export interface ConceptTagsFormState {
  /** The new-tag name field (top toolbar). */
  readonly createText: string;
  /** The row currently being renamed inline, or `null`. */
  readonly rename: ConceptTagRenameDraft | null;
  /** The row a delete confirmation is open for, or `null`. */
  readonly remove: string | null;
  /** A local refusal key (see `conceptTagNameProblem`), or `null`. */
  readonly draftError: string | null;
}

/** Nothing open, nothing typed: the panel's first render. */
export const EMPTY_CONCEPT_TAGS_FORM: ConceptTagsFormState = Object.freeze({
  createText: '',
  rename: null,
  remove: null,
  draftError: null,
});

/** The new-tag field changed; any local refusal belonged to the old text. */
export function conceptTagsCreateText(form: ConceptTagsFormState, text: string): ConceptTagsFormState {
  return { ...form, createText: text, draftError: null };
}

/** Clear the new-tag field (after a confirmed create, or Escape in the field). */
export function conceptTagsClearCreate(form: ConceptTagsFormState): ConceptTagsFormState {
  return { ...form, createText: '', draftError: null };
}

/** Open the inline rename on one host row, closing any other row draft. */
export function conceptTagsBeginRename(form: ConceptTagsFormState, layer: string): ConceptTagsFormState {
  return { ...form, rename: { layer, text: layer }, remove: null, draftError: null };
}

/** The rename field changed; any local refusal belonged to the old text. */
export function conceptTagsRenameText(form: ConceptTagsFormState, text: string): ConceptTagsFormState {
  if (form.rename === null) return form;
  return { ...form, rename: { ...form.rename, text }, draftError: null };
}

/** Close the inline rename (saved, cancelled, or the drawing changed). */
export function conceptTagsEndRename(form: ConceptTagsFormState): ConceptTagsFormState {
  return { ...form, rename: null, draftError: null };
}

/** Ask for a delete confirmation on one row: nothing is written yet. */
export function conceptTagsRequestRemove(form: ConceptTagsFormState, layer: string): ConceptTagsFormState {
  return { ...form, remove: layer, rename: null, draftError: null };
}

/** Close the delete confirmation without writing (Cancel, or a settled write). */
export function conceptTagsCancelRemove(form: ConceptTagsFormState): ConceptTagsFormState {
  return { ...form, remove: null, draftError: null };
}

/** Record (or clear, with `null`) a local refusal key. */
export function conceptTagsDraftError(
  form: ConceptTagsFormState,
  key: string | null,
): ConceptTagsFormState {
  return { ...form, draftError: key };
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
