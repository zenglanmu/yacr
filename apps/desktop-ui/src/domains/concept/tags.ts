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
 * The local search over the host's tag rows: a case-insensitive substring of
 * the tag name. A search never rewrites the host table and never changes the
 * current or visible tags; it only selects which reported rows the panel
 * paints. An empty or blank query returns the same rows in the host's order.
 */
export function conceptTagsFilterRows<T extends { readonly name: string }>(
  rows: readonly T[],
  query: string,
): readonly T[] {
  const needle = query.trim().toLowerCase();
  if (needle === '') return rows;
  return rows.filter(row => row.name.toLowerCase().includes(needle));
}

/** Which open row editors a search hides (and the panel must close unwritten). */
export interface ConceptTagHiddenEditors {
  readonly rename: boolean;
  readonly color: boolean;
  readonly remove: boolean;
}

/**
 * Whether a query hides the row an editor or confirmation is open for.
 *
 * A hidden row is no longer on screen, so its inline rename, colour editor and
 * delete confirmation are closed without submitting anything. A row that is
 * absent from the host rows (never visible under any query) counts as hidden
 * too, so a stale draft cannot linger invisibly.
 */
export function conceptTagsHiddenEditors(
  layers: readonly Pick<LayerRow, 'name'>[],
  query: string,
  open: {
    readonly rename: string | null;
    readonly color: string | null;
    readonly remove: string | null;
  },
): ConceptTagHiddenEditors {
  const visible = new Set(conceptTagsFilterRows(layers, query).map(layer => layer.name));
  return {
    rename: open.rename !== null && !visible.has(open.rename),
    color: open.color !== null && !visible.has(open.color),
    remove: open.remove !== null && !visible.has(open.remove),
  };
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

/** What a focused tag row's name control asks for with one primary key. */
export type ConceptTagRowKeyAction = 'rename' | 'remove';

/** The modifier state of a row key event: any held modifier keeps the key inert. */
export interface ConceptTagRowKeyModifiers {
  readonly ctrl: boolean;
  readonly alt: boolean;
  readonly meta: boolean;
  readonly shift: boolean;
}

/** What is already open in the panel when a row key arrives. */
export interface ConceptTagRowKeyGuards {
  readonly busy: boolean;
  readonly renaming: boolean;
  readonly confirming: boolean;
  readonly colorEditing: boolean;
}

/** Whether a row key event belongs to an IME, a modifier chord or an open editor. */
function conceptTagRowKeyInert(
  composing: boolean,
  modifiers: ConceptTagRowKeyModifiers,
  guards: ConceptTagRowKeyGuards,
): boolean {
  if (composing) return true;
  if (modifiers.ctrl || modifiers.alt || modifiers.meta || modifiers.shift) return true;
  return guards.busy || guards.renaming || guards.confirming || guards.colorEditing;
}

/**
 * Decide the one row keyboard action for a focused tag name.
 *
 * Only a bare F2 (open the inline rename) or Delete (ask for the delete
 * confirmation) on the row's own name control is accepted. An IME composition,
 * any held modifier, a busy store, or an open rename, delete confirmation or
 * colour editor keeps the key inert, so the keyboard never submits a write or
 * steals keys from another editor. Backspace and every other key are ignored.
 */
export function conceptTagRowKeyAction(
  key: string,
  composing: boolean,
  modifiers: ConceptTagRowKeyModifiers,
  guards: ConceptTagRowKeyGuards,
): ConceptTagRowKeyAction | null {
  if (conceptTagRowKeyInert(composing, modifiers, guards)) return null;
  if (key === 'F2') return 'rename';
  if (key === 'Delete') return 'remove';
  return null;
}

/** The keys a focused tag name uses to move focus between the painted rows. */
export const CONCEPT_TAG_NAME_NAVIGATION_KEYS = Object.freeze([
  'ArrowUp',
  'ArrowDown',
  'Home',
  'End',
] as const);

/** One handled tag-name focus navigation key. */
export type ConceptTagNameNavigationKey = (typeof CONCEPT_TAG_NAME_NAVIGATION_KEYS)[number];

/** Whether a key moves focus between tag name controls (never activation). */
export function isConceptTagNameNavigationKey(key: string): key is ConceptTagNameNavigationKey {
  return (CONCEPT_TAG_NAME_NAVIGATION_KEYS as readonly string[]).includes(key);
}

/** The outcome of one tag-name focus key: handled and where focus goes. */
export interface ConceptTagNameNavigation {
  /** `false` for an unhandled key or a guarded/IME/modifier event. */
  readonly handled: boolean;
  /** The row name to focus, or `null` when focus stays on the current row. */
  readonly target: string | null;
}

/**
 * Move focus between the currently painted tag name controls.
 *
 * `names` is the row names of the enabled name buttons in paint order (the
 * caller reads them from the DOM, so search filtering, a rename field that
 * replaced one name button and disabled rows are already reflected). Arrow
 * Up/Down move one row and clamp at the ends, Home/End go to the first/last
 * row; focus never wraps. An unknown current name, an empty list, a single row
 * or an edge already at the target stays put (`target: null`). Enter, Space,
 * F2 and Delete are not navigation keys, so native activation and the row
 * rename/delete keys stay untouched; IME composition, any modifier or an open
 * editor/confirmation leaves the key to the browser (`handled: false`).
 */
export function conceptTagNameNavigation(
  names: readonly string[],
  current: string,
  key: string,
  composing: boolean,
  modifiers: ConceptTagRowKeyModifiers,
  guards: ConceptTagRowKeyGuards,
): ConceptTagNameNavigation {
  if (!isConceptTagNameNavigationKey(key)) return { handled: false, target: null };
  if (conceptTagRowKeyInert(composing, modifiers, guards)) return { handled: false, target: null };
  const count = names.length;
  const index = names.indexOf(current);
  if (count === 0 || index < 0) return { handled: true, target: null };
  let next = index;
  if (key === 'ArrowUp') {
    if (index > 0) next = index - 1;
  } else if (key === 'ArrowDown') {
    if (index + 1 < count) next = index + 1;
  } else if (key === 'Home') {
    next = 0;
  } else if (key === 'End') {
    next = count - 1;
  }
  return { handled: true, target: next === index ? null : names[next] };
}

/** The two colour spellings the Tags editor accepts from the host's layer grammar. */
export type ConceptTagColorField = 'aci' | 'hex';

/**
 * The open inline colour editor for one tag row.
 *
 * A layer colour carries two independent facts, the ACI index and the sRGB
 * triple, and the host never derives one from the other. The draft keeps the
 * host's initial facts and both text fields, plus which control the user edited
 * last. While `source` is `null` nothing has been chosen: opening the editor
 * and pressing Apply writes nothing. Editing the hex field or picking a true
 * colour is an explicit RGB choice (the host stores `aci = None`); editing the
 * ACI field is an explicit index choice (the host stores both facts).
 */
export interface ConceptTagColorDraft {
  /** The host-reported name of the row being edited. */
  readonly layer: string;
  /** The host-reported index, `null` for a true colour (or when none was reported). */
  readonly initialAci: number | null;
  /** The host-reported `#rrggbb`, lowercased, or `''` when none was usable. */
  readonly initialRgb: string;
  /** The index field text (prefilled `aci:N` when the row has an index). */
  readonly aciText: string;
  /** The true-colour field text (prefilled from the row's hex). */
  readonly hexText: string;
  /** Which field the user changed last; `null` means untouched (no write). */
  readonly source: ConceptTagColorField | null;
  /** A local refusal catalog key, or `null`. */
  readonly errorKey: string | null;
}

const CONCEPT_TAG_HEX = /^#[0-9a-f]{6}$/i;
const CONCEPT_TAG_ACI = /^(?:aci:)?(\d+)$/i;

/** The canonical `#RRGGBB` a true-colour field spells, or `null` when it is not one. */
export function conceptTagColorParseHex(text: string): string | null {
  const value = text.trim();
  if (!CONCEPT_TAG_HEX.test(value)) return null;
  return `#${value.slice(1).toUpperCase()}`;
}

/**
 * The ACI index (`1..=255`) an index field spells, or `null`.
 *
 * Both `aci:7` and a bare `7` are accepted as spellings of the same host value;
 * `0` (ByBlock) and `256` (ByLayer) are symbolic and refused, as are the words
 * `ByLayer` / `ByBlock` themselves — a layer has nothing to inherit from.
 */
export function conceptTagColorParseAci(text: string): number | null {
  const match = CONCEPT_TAG_ACI.exec(text.trim());
  if (match === null) return null;
  const index = Number(match[1]);
  if (!Number.isSafeInteger(index) || index < 1 || index > 255) return null;
  return index;
}

/** Open the colour editor on one host row, with the row's own facts prefilled. */
export function conceptTagsBeginColorEdit(
  row: Pick<LayerRow, 'name' | 'color'>,
): ConceptTagColorDraft {
  const rawAci = row.color.aci;
  const aci = typeof rawAci === 'number'
    && Number.isSafeInteger(rawAci)
    && rawAci >= 1
    && rawAci <= 255
    ? rawAci
    : null;
  const hex = conceptTagColorParseHex(typeof row.color.rgb === 'string' ? row.color.rgb : '');
  const rgb = hex === null ? '' : hex.toLowerCase();
  return {
    layer: row.name,
    initialAci: aci,
    initialRgb: rgb,
    aciText: aci === null ? '' : `aci:${aci}`,
    hexText: rgb,
    source: null,
    errorKey: null,
  };
}

/** One text field changed: it becomes the user's explicit colour choice. */
export function conceptTagsColorText(
  draft: ConceptTagColorDraft,
  field: ConceptTagColorField,
  text: string,
): ConceptTagColorDraft {
  return field === 'aci'
    ? { ...draft, aciText: text, source: 'aci', errorKey: null }
    : { ...draft, hexText: text, source: 'hex', errorKey: null };
}

/**
 * The native colour input picked a true colour: canonicalise it into the hex
 * field and mark the choice as RGB. A string the grammar cannot take is ignored
 * (the native control reports `#rrggbb`, so this is a guard, not a path).
 */
export function conceptTagsColorPickHex(
  draft: ConceptTagColorDraft,
  raw: string,
): ConceptTagColorDraft {
  const hex = conceptTagColorParseHex(raw);
  if (hex === null) return draft;
  return { ...draft, hexText: hex, source: 'hex', errorKey: null };
}

/** Record (or clear) a local refusal key on the open colour draft. */
export function conceptTagsColorDraftError(
  draft: ConceptTagColorDraft,
  key: string | null,
): ConceptTagColorDraft {
  return { ...draft, errorKey: key };
}

/** What the native colour control shows: a valid hex field, else the row's own hex. */
export function conceptTagsColorPickerValue(draft: ConceptTagColorDraft): string {
  const hex = conceptTagColorParseHex(draft.hexText);
  if (hex !== null) return hex.toLowerCase();
  return draft.initialRgb !== '' ? draft.initialRgb : '#000000';
}

/** What Apply would do: write one legal wire value, do nothing, or refuse locally. */
export type ConceptTagColorPlan =
  | { readonly kind: 'write'; readonly layer: string; readonly value: string }
  | { readonly kind: 'noop'; readonly why: 'untouched' | 'unchanged' }
  | { readonly kind: 'invalid'; readonly errorKey: string };

/**
 * Decide the one colour write (if any) for the open draft.
 *
 * `aci:{n}` and `#RRGGBB` are the host's own two colour spellings; no ACI is
 * inferred from a hex and no hex is invented for an index. A true-colour choice
 * on a row that currently carries an index is still a write even when the hex
 * paints the same colour, because the host then stores `aci = None` — that is
 * the user's explicit RGB choice, not a silent conversion.
 */
export function conceptTagsColorPlan(draft: ConceptTagColorDraft): ConceptTagColorPlan {
  if (draft.source === 'aci') {
    const index = conceptTagColorParseAci(draft.aciText);
    if (index === null) return { kind: 'invalid', errorKey: 'concept.tags.color_invalid_aci' };
    if (index === draft.initialAci) return { kind: 'noop', why: 'unchanged' };
    return { kind: 'write', layer: draft.layer, value: `aci:${index}` };
  }
  if (draft.source === 'hex') {
    const hex = conceptTagColorParseHex(draft.hexText);
    if (hex === null) return { kind: 'invalid', errorKey: 'concept.tags.color_invalid_hex' };
    if (draft.initialAci === null && hex.toLowerCase() === draft.initialRgb) {
      return { kind: 'noop', why: 'unchanged' };
    }
    return { kind: 'write', layer: draft.layer, value: hex };
  }
  return { kind: 'noop', why: 'untouched' };
}

/** The two symbolic linetype names a layer cannot store (it has no parent). */
const LAYER_LINETYPE_SYMBOLS = new Set(['bylayer', 'byblock']);

/** Whether a name is a concrete linetype table name, not blank or a symbol. */
export function conceptTagLinetypeWritable(name: string): boolean {
  const value = name.trim();
  return value !== '' && !LAYER_LINETYPE_SYMBOLS.has(value.toLowerCase());
}

/**
 * The writable linetype names offered for one tag row.
 *
 * `hostOptions` is the drawing's own status list
 * (`cad_status.currentProperties.linetypeOptions`): the session symbols
 * (`ByLayer`, `ByBlock`) ahead of the drawing's linetype table names. The
 * symbols are dropped exactly as the host's layer grammar refuses them, blanks
 * and duplicates are ignored and the host's spelling is kept. When the host
 * supplied at least one table name but the row's current linetype is a real
 * table name missing from that list, the current value is appended so the row
 * stays representable. No list (or only symbols) answers no option at all: the
 * panel then offers no write rather than inventing a linetype.
 */
export function conceptTagLinetypeOptions(
  hostOptions: readonly string[] | null | undefined,
  current: string,
): string[] {
  const names: string[] = [];
  if (Array.isArray(hostOptions)) {
    const seen = new Set<string>();
    for (const option of hostOptions) {
      if (typeof option !== 'string') continue;
      if (!conceptTagLinetypeWritable(option)) continue;
      if (seen.has(option)) continue;
      seen.add(option);
      names.push(option);
    }
  }
  if (names.length > 0
    && typeof current === 'string'
    && conceptTagLinetypeWritable(current)
    && !names.includes(current)) {
    names.push(current);
  }
  return names;
}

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
