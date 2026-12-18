// Object Selection Filters dialog model (pure data, no React/DOM).
//
// AutoCAD's bare `FILTER` (exactly one trimmed token) opens the AutoCAD 2024
// Object Selection Filters dialog. The dialog is now a real **expression
// builder** over the host's closed grammar (`parse_filter_request` in
// `crates/cad-ui-core/src/session/commands/modify/parse_qselect_request.rs`):
// terms are `PROPERTY OP VALUE` with the 10 canonical properties and the 10
// comparison operators, the list builds one top-level AND/OR/XOR group, and
// Apply submits `FILTER <expr>` through the shared command funnel.
//
// Still explicitly pending (no fabricated nesting or storage): named filters
// (`filter.nfl` is host file I/O, refused as `filter.named_unsupported`), the
// nested Begin/End logical-operator rows, X/Y/Z coordinate parameters (the host
// grammar has no coordinate predicates), the `Select...` value browser and
// `Add Selected Object`. Those stay disabled placeholders with pending hints.
import type { CadStatus } from './cad-status-shape.ts';
import {
  STRUCTURED_FILTER_OPERATORS,
  STRUCTURED_FILTER_PROPERTIES,
} from '../commands/argument-command-predicates.ts';

/** One property row of the official 2024 `Filter Property List`. */
export interface SelectionFilterPropertyRow {
  readonly id: string;
  readonly labelKey: string;
  /** The host `SelectionProperty` word this row emits in a term. */
  readonly command: string;
}

/** One logical-operator row of the official 2024 list (Begin/End pairs). */
export interface SelectionFilterOperatorRow {
  readonly id: string;
  readonly labelKey: string;
}

/** One comparison-operator row of the `Select Filter` operator list. */
export interface SelectionFilterComparatorRow {
  readonly id: string;
  readonly token: string;
  readonly labelKey: string;
}

/** One top-level logical connective the builder offers (AND / OR / XOR). */
export type SelectionFilterLogic = 'AND' | 'OR' | 'XOR';

/** One top-level logic option. */
export interface SelectionFilterLogicOption {
  readonly id: SelectionFilterLogic;
  readonly labelKey: string;
}

/** One coordinate-parameter row (X / Y / Z) of the `Select Filter` group. */
export interface SelectionFilterAxisRow {
  readonly id: 'x' | 'y' | 'z';
  readonly labelKey: string;
}

/**
 * The official 2024 property rows in visible order (NOTES-ROUND5 §1): object
 * type, general properties, space, text and block name. Every row is live and
 * maps onto one host property word; the mapping covers all 10 canonical
 * `STRUCTURED_FILTER_PROPERTIES` exactly once.
 */
export const SELECTION_FILTER_PROPERTIES: readonly SelectionFilterPropertyRow[] = Object.freeze([
  Object.freeze({ id: 'object', labelKey: 'selection_filter.property.object', command: 'TYPE' }),
  Object.freeze({ id: 'color', labelKey: 'selection_filter.property.color', command: 'COLOR' }),
  Object.freeze({ id: 'layer', labelKey: 'selection_filter.property.layer', command: 'LAYER' }),
  Object.freeze({ id: 'linetype', labelKey: 'selection_filter.property.linetype', command: 'LINETYPE' }),
  Object.freeze({ id: 'lineweight', labelKey: 'selection_filter.property.lineweight', command: 'LINEWEIGHT' }),
  Object.freeze({
    id: 'linetype_scale', labelKey: 'selection_filter.property.linetype_scale',
    command: 'LINETYPESCALE',
  }),
  Object.freeze({
    id: 'transparency', labelKey: 'selection_filter.property.transparency', command: 'TRANSPARENCY',
  }),
  Object.freeze({ id: 'space', labelKey: 'selection_filter.property.space', command: 'SPACE' }),
  Object.freeze({ id: 'text', labelKey: 'selection_filter.property.text', command: 'TEXT' }),
  Object.freeze({ id: 'block_name', labelKey: 'selection_filter.property.block_name', command: 'NAME' }),
]);

/**
 * The logical operators in the official 2024 table order (NOTES-ROUND5 §1):
 * Begin AND / OR / XOR / NOT, then the matching End operator for each.
 *
 * These rows stay **disabled pending placeholders**: the builder emits one
 * top-level group and never fabricates nested Begin/End pairs (the command line
 * still accepts nested expressions).
 */
export const SELECTION_FILTER_OPERATORS: readonly SelectionFilterOperatorRow[] = Object.freeze([
  Object.freeze({ id: 'begin_and', labelKey: 'selection_filter.operator.begin_and' }),
  Object.freeze({ id: 'begin_or', labelKey: 'selection_filter.operator.begin_or' }),
  Object.freeze({ id: 'begin_xor', labelKey: 'selection_filter.operator.begin_xor' }),
  Object.freeze({ id: 'begin_not', labelKey: 'selection_filter.operator.begin_not' }),
  Object.freeze({ id: 'end_and', labelKey: 'selection_filter.operator.end_and' }),
  Object.freeze({ id: 'end_or', labelKey: 'selection_filter.operator.end_or' }),
  Object.freeze({ id: 'end_xor', labelKey: 'selection_filter.operator.end_xor' }),
  Object.freeze({ id: 'end_not', labelKey: 'selection_filter.operator.end_not' }),
]);

/**
 * The host comparison-operator closed set (`parse_selection_operator`), in the
 * official Quick Select order plus the two alias spellings (`==`, `<>`) the host
 * also parses. `*` is Select All: the host still requires a value token in the
 * grammar but ignores it when matching, so the builder emits `*` as the value.
 */
export const SELECTION_FILTER_COMPARATORS: readonly SelectionFilterComparatorRow[] = Object.freeze([
  Object.freeze({ id: 'equals', token: '=', labelKey: 'selection_filter.comparator.equal' }),
  Object.freeze({ id: 'equals_alias', token: '==', labelKey: 'selection_filter.comparator.equal_alias' }),
  Object.freeze({ id: 'not_equal', token: '!=', labelKey: 'selection_filter.comparator.not_equal' }),
  Object.freeze({
    id: 'not_equal_alias', token: '<>', labelKey: 'selection_filter.comparator.not_equal_alias',
  }),
  Object.freeze({ id: 'greater', token: '>', labelKey: 'selection_filter.comparator.greater' }),
  Object.freeze({ id: 'less', token: '<', labelKey: 'selection_filter.comparator.less' }),
  Object.freeze({
    id: 'greater_equal', token: '>=', labelKey: 'selection_filter.comparator.greater_equal',
  }),
  Object.freeze({ id: 'less_equal', token: '<=', labelKey: 'selection_filter.comparator.less_equal' }),
  Object.freeze({ id: 'wildcard', token: '~', labelKey: 'selection_filter.comparator.wildcard' }),
  Object.freeze({
    id: 'select_all', token: '*', labelKey: 'selection_filter.comparator.select_all',
  }),
]);

/** The top-level logical connectives the builder offers, in official order. */
export const SELECTION_FILTER_LOGIC_OPTIONS: readonly SelectionFilterLogicOption[] = Object.freeze([
  Object.freeze({ id: 'AND', labelKey: 'selection_filter.logic.and' }),
  Object.freeze({ id: 'OR', labelKey: 'selection_filter.logic.or' }),
  Object.freeze({ id: 'XOR', labelKey: 'selection_filter.logic.xor' }),
]);

/** The three coordinate-parameter rows, in official X / Y / Z order. */
export const SELECTION_FILTER_AXIS_ROWS: readonly SelectionFilterAxisRow[] = Object.freeze([
  Object.freeze({ id: 'x', labelKey: 'selection_filter.axis.x' }),
  Object.freeze({ id: 'y', labelKey: 'selection_filter.axis.y' }),
  Object.freeze({ id: 'z', labelKey: 'selection_filter.axis.z' }),
]);

/** The one comparison operator the X / Y / Z rows show (all disabled). */
export const SELECTION_FILTER_AXIS_OPERATOR = '=';

/** The sample structured line the expression hint names. */
export const SELECTION_FILTER_EXPRESSION_SAMPLE = 'FILTER (AND (LAYER = "Walls") ...)';

/** AutoCAD limits a `filter.nfl` filter name to 18 characters. */
export const SELECTION_FILTER_NAME_MAX = 18;

/** The initial builder draft: Object type equals an empty value. */
export const SELECTION_FILTER_DEFAULT_PROPERTY = 'TYPE';
export const SELECTION_FILTER_DEFAULT_OPERATOR = '=';
export const SELECTION_FILTER_DEFAULT_LOGIC: SelectionFilterLogic = 'AND';

/** One validated filter term in the list. */
export interface SelectionFilterTerm {
  readonly property: string;
  readonly operator: string;
  readonly value: string;
}

/** The live draft of the `Select Filter` group. */
export interface SelectionFilterTermDraft {
  readonly property: string;
  readonly operator: string;
  readonly value: string;
}

/** Local validation error keys (all bilingual in the catalog). */
export type SelectionFilterErrorKey =
  | 'selection_filter.error.property'
  | 'selection_filter.error.operator'
  | 'selection_filter.error.value_required'
  | 'selection_filter.error.quote'
  | 'selection_filter.error.empty'
  | 'selection_filter.error.xor_arity'
  | 'selection_filter.error.logic';

/** The generated command line and its local error, if any. */
export interface SelectionFilterExpression {
  readonly command: string | null;
  readonly errorKey: SelectionFilterErrorKey | null;
}

/** Look up the canonical host property word for an id/word, or `null`. */
export function selectionFilterPropertyCommand(property: string): string | null {
  const word = property.trim().toUpperCase();
  const row = SELECTION_FILTER_PROPERTIES.find(entry => entry.command === word);
  return row === undefined ? null : row.command;
}

/** Look up one host comparator token, or `null` when outside the closed set. */
export function selectionFilterOperatorToken(operator: string): string | null {
  return STRUCTURED_FILTER_OPERATORS.includes(operator) ? operator : null;
}

/**
 * The local error key for one draft term, or `null` when it can be added.
 *
 * `*` (Select all) ignores its value exactly like the host matcher, so the
 * builder treats it as the literal `*` value token and does not require typed
 * text. Every other operator needs a non-empty trimmed value and no embedded
 * double quote (the host tokenizer has no quote escape).
 */
export function selectionFilterTermError(draft: SelectionFilterTermDraft): SelectionFilterErrorKey | null {
  if (selectionFilterPropertyCommand(draft.property) === null) {
    return 'selection_filter.error.property';
  }
  if (selectionFilterOperatorToken(draft.operator) === null) {
    return 'selection_filter.error.operator';
  }
  if (draft.operator === '*') return null;
  if (draft.value.trim().length === 0) return 'selection_filter.error.value_required';
  if (draft.value.includes('"')) return 'selection_filter.error.quote';
  return null;
}

/** Build one validated term from a draft, or `null` when the draft is invalid. */
export function selectionFilterTerm(draft: SelectionFilterTermDraft): SelectionFilterTerm | null {
  if (selectionFilterTermError(draft) !== null) return null;
  const property = selectionFilterPropertyCommand(draft.property);
  const operator = selectionFilterOperatorToken(draft.operator);
  if (property === null || operator === null) return null;
  const value = operator === '*' ? '*' : draft.value.trim();
  return Object.freeze({ property, operator, value });
}

/**
 * One value token for the host grammar: a value with whitespace or parentheses
 * is double-quoted so `split_tokens` keeps it whole; everything else is bare.
 * Embedded quotes are refused before this point (`selectionFilterTermError`).
 */
export function formatSelectionFilterValue(value: string): string {
  return /[\s()]/.test(value) ? `"${value}"` : value;
}

/** The display/preview text of one term (`LAYER = "Walls 2"`). */
export function selectionFilterTermText(term: SelectionFilterTerm): string {
  return `${term.property} ${term.operator} ${formatSelectionFilterValue(term.value)}`;
}

/** The term at `index`, or `null` when nothing (valid) is selected. */
export function selectionFilterTermAt(
  terms: readonly SelectionFilterTerm[],
  index: number | null,
): SelectionFilterTerm | null {
  if (index === null || index < 0 || index >= terms.length) return null;
  return terms[index];
}

/** Clamp a selection index to the list, or `null` when the list is empty. */
export function selectionFilterSelection(count: number, index: number | null): number | null {
  return index !== null && index >= 0 && index < count ? index : null;
}

/** The selection after deleting `deletedIndex` from a list with `remaining` items. */
export function selectionFilterSelectionAfterDelete(
  selectedIndex: number | null,
  deletedIndex: number,
  remaining: number,
): number | null {
  if (remaining === 0 || selectedIndex === null) return null;
  if (selectedIndex === deletedIndex) return Math.min(deletedIndex, remaining - 1);
  if (selectedIndex > deletedIndex) return selectedIndex - 1;
  return selectedIndex;
}

/** Append one term to the list (the caller owns selection). */
export function addSelectionFilterTerm(
  terms: readonly SelectionFilterTerm[],
  term: SelectionFilterTerm,
): readonly SelectionFilterTerm[] {
  return Object.freeze([...terms, term]);
}

/** Replace the term at `index` (no selection/out of range keeps the list). */
export function substituteSelectionFilterTerm(
  terms: readonly SelectionFilterTerm[],
  index: number | null,
  term: SelectionFilterTerm,
): readonly SelectionFilterTerm[] {
  if (index === null || index < 0 || index >= terms.length) return terms;
  const next = terms.slice();
  next[index] = term;
  return Object.freeze(next);
}

/** Delete the term at `index` (no selection/out of range keeps the list). */
export function deleteSelectionFilterTerm(
  terms: readonly SelectionFilterTerm[],
  index: number | null,
): readonly SelectionFilterTerm[] {
  if (index === null || index < 0 || index >= terms.length) return terms;
  return Object.freeze(terms.filter((_, position) => position !== index));
}

/** An empty filter list. */
export function clearSelectionFilterTerms(): readonly SelectionFilterTerm[] {
  return Object.freeze([]);
}

/**
 * Keep the top-level logic valid for the list size: fewer than two terms has no
 * group (AND is shown, the single-term form ignores it) and XOR only exists for
 * exactly two terms.
 */
export function selectionFilterLogicForCount(
  logic: SelectionFilterLogic,
  count: number,
): SelectionFilterLogic {
  if (count < 2) return 'AND';
  if (logic === 'XOR' && count !== 2) return 'AND';
  return logic;
}

/**
 * The exact `FILTER <expr>` line for the list, or a local error key.
 *
 * One term is the host's root term form (`FILTER LAYER = Walls`); two or more
 * build one top-level prefix group (`FILTER (AND (LAYER = Walls) (TYPE = LINE))`).
 * `XOR` needs exactly two terms; AND/OR take any count from two up. The value
 * quoting and all validation mirror `parse_filter_request` + `split_tokens`.
 */
export function selectionFilterExpression(
  terms: readonly SelectionFilterTerm[],
  logic: SelectionFilterLogic,
): SelectionFilterExpression {
  if (terms.length === 0) return { command: null, errorKey: 'selection_filter.error.empty' };
  for (const term of terms) {
    const errorKey = selectionFilterTermError(term);
    if (errorKey !== null) return { command: null, errorKey };
  }
  if (logic !== 'AND' && logic !== 'OR' && logic !== 'XOR') {
    return { command: null, errorKey: 'selection_filter.error.logic' };
  }
  if (logic === 'XOR' && terms.length !== 2) {
    return { command: null, errorKey: 'selection_filter.error.xor_arity' };
  }
  if (terms.length === 1) {
    return { command: `FILTER ${selectionFilterTermText(terms[0])}`, errorKey: null };
  }
  const members = terms.map(term => `(${selectionFilterTermText(term)})`).join(' ');
  return { command: `FILTER (${logic} ${members})`, errorKey: null };
}

/** One action button and whether it is a live control or a pending placeholder. */
export type SelectionFilterButtonId =
  | 'select'
  | 'add_to_list'
  | 'substitute'
  | 'add_selected_object'
  | 'edit_item'
  | 'delete'
  | 'clear_list'
  | 'delete_current_filter_list'
  | 'apply'
  | 'cancel'
  | 'help';

export interface SelectionFilterButtonState {
  readonly id: SelectionFilterButtonId;
  readonly labelKey: string;
  readonly enabled: boolean;
  readonly pending: boolean;
}

/**
 * Base button states in dialog order. `pending: true` marks a control this host
 * does not model (`Select...`, `Add Selected Object`, named filters, `Help`);
 * the live controls' `enabled` flags here are the disabled default and
 * `selectionFilterButtonStates` computes the real readiness.
 */
export const SELECTION_FILTER_BUTTONS: readonly SelectionFilterButtonState[] = Object.freeze([
  Object.freeze({ id: 'select', labelKey: 'selection_filter.select', enabled: false, pending: true }),
  Object.freeze({ id: 'add_to_list', labelKey: 'selection_filter.add_to_list', enabled: false, pending: false }),
  Object.freeze({ id: 'substitute', labelKey: 'selection_filter.substitute', enabled: false, pending: false }),
  Object.freeze({
    id: 'add_selected_object', labelKey: 'selection_filter.add_selected_object',
    enabled: false, pending: true,
  }),
  Object.freeze({ id: 'edit_item', labelKey: 'selection_filter.edit_item', enabled: false, pending: false }),
  Object.freeze({ id: 'delete', labelKey: 'selection_filter.delete', enabled: false, pending: false }),
  Object.freeze({ id: 'clear_list', labelKey: 'selection_filter.clear_list', enabled: false, pending: false }),
  Object.freeze({
    id: 'delete_current_filter_list',
    labelKey: 'selection_filter.delete_current_filter_list',
    enabled: false,
    pending: true,
  }),
  Object.freeze({ id: 'apply', labelKey: 'selection_filter.apply', enabled: false, pending: false }),
  Object.freeze({ id: 'cancel', labelKey: 'selection_filter.cancel', enabled: true, pending: false }),
  Object.freeze({ id: 'help', labelKey: 'selection_filter.help', enabled: false, pending: true }),
]);

/** Look up one base button state; an unknown id is a programming error. */
export function selectionFilterButton(id: SelectionFilterButtonId): SelectionFilterButtonState {
  const found = SELECTION_FILTER_BUTTONS.find(button => button.id === id);
  if (found === undefined) throw new Error(`unknown selection filter button: ${id}`);
  return found;
}

/** The live state the button flags derive from. */
export interface SelectionFilterButtonInput {
  readonly hasDocument: boolean;
  /** Whether the current `Select Filter` draft validates into a term. */
  readonly termValid: boolean;
  readonly selectedIndex: number | null;
  readonly terms: readonly SelectionFilterTerm[];
  readonly logic: SelectionFilterLogic;
}

/**
 * The real button states for the current list/draft/selection.
 *
 * Pending controls never enable. `Add to List` needs a valid draft; `Substitute`
 * needs a valid draft and a selected row; `Edit Item`/`Delete` need a selected
 * row; `Clear List` needs a non-empty list; `Apply` needs an open drawing and a
 * valid generated `FILTER <expr>` line; `Cancel` is always live.
 */
export function selectionFilterButtonStates(
  input: SelectionFilterButtonInput,
): readonly SelectionFilterButtonState[] {
  const selected = selectionFilterSelection(input.terms.length, input.selectedIndex);
  const expression = selectionFilterExpression(input.terms, input.logic);
  const enabled: Readonly<Record<SelectionFilterButtonId, boolean>> = Object.freeze({
    select: false,
    add_to_list: input.termValid,
    substitute: input.termValid && selected !== null,
    add_selected_object: false,
    edit_item: selected !== null,
    delete: selected !== null,
    clear_list: input.terms.length > 0,
    delete_current_filter_list: false,
    apply: input.hasDocument && expression.command !== null,
    cancel: true,
    help: false,
  });
  return SELECTION_FILTER_BUTTONS.map(button => Object.freeze({
    ...button,
    enabled: button.pending ? false : enabled[button.id],
  }));
}

/** Look up one button state in a `selectionFilterButtonStates` result. */
export function selectionFilterButtonState(
  states: readonly SelectionFilterButtonState[],
  id: SelectionFilterButtonId,
): SelectionFilterButtonState {
  const found = states.find(button => button.id === id);
  if (found === undefined) throw new Error(`unknown selection filter button: ${id}`);
  return found;
}

/** Catalog keys the dialog renders through the translator (pinned by tests). */
export const SELECTION_FILTER_PENDING_NOTE_KEY = 'selection_filter.pending.note';
export const SELECTION_FILTER_PENDING_HINT_KEY = 'selection_filter.pending.hint';
export const SELECTION_FILTER_NO_DOCUMENT_KEY = 'selection_filter.no_document';
export const SELECTION_FILTER_LOADING_KEY = 'selection_filter.loading';
export const SELECTION_FILTER_BUILDER_HINT_KEY = 'selection_filter.builder_hint';
export const SELECTION_FILTER_EXPRESSION_HINT_KEY = 'selection_filter.expression_hint';
export const SELECTION_FILTER_AXIS_HINT_KEY = 'selection_filter.axis_hint';
export const SELECTION_FILTER_LIST_EMPTY_KEY = 'selection_filter.list.empty';
export const SELECTION_FILTER_NAMED_HINT_KEY = 'selection_filter.named_hint';
export const SELECTION_FILTER_APPLY_HINT_KEY = 'selection_filter.apply_hint';
export const SELECTION_FILTER_HELP_PENDING_KEY = 'selection_filter.help_pending';
export const SELECTION_FILTER_CURRENT_NONE_KEY = 'selection_filter.current.none';
export const SELECTION_FILTER_SAVE_AS_PLACEHOLDER_KEY = 'selection_filter.save_as_placeholder';
export const SELECTION_FILTER_OPERATOR_LABEL_KEY = 'selection_filter.operator_label';
export const SELECTION_FILTER_VALUE_LABEL_KEY = 'selection_filter.value_label';
export const SELECTION_FILTER_VALUE_PLACEHOLDER_KEY = 'selection_filter.value_placeholder';
export const SELECTION_FILTER_VALUE_HINT_KEY = 'selection_filter.value_hint';
export const SELECTION_FILTER_LOGIC_LABEL_KEY = 'selection_filter.logic.label';
export const SELECTION_FILTER_LOGIC_HINT_KEY = 'selection_filter.logic_hint';
export const SELECTION_FILTER_SELECT_ITEM_HINT_KEY = 'selection_filter.select_item_hint';
export const SELECTION_FILTER_SUBMIT_FAILED_KEY = 'selection_filter.submit_failed';

/** The dialog projection for one drawing status. */
export interface SelectionFilterDialogModel {
  /** Whether a ready drawing is open (loading counts as not ready). */
  readonly hasDocument: boolean;
  readonly loading: boolean;
  /** Named filters are unmodelled: Current is always the unnamed empty entry. */
  readonly currentName: null;
  /** Named filters stay pending; the flag makes that explicit to the renderer. */
  readonly namedFiltersModelled: false;
}

/** Map the live drawing status to the dialog's projection. */
export function selectionFilterDialogModel(
  status: Partial<CadStatus> | null | undefined,
): SelectionFilterDialogModel {
  const loading = status?.loading === true;
  return {
    hasDocument: Boolean(status?.documentLabel) && !loading,
    loading,
    currentName: null,
    namedFiltersModelled: false,
  };
}

/**
 * Whether typed text is the bare Object Selection Filters dialog selector.
 *
 * Only exactly one token (whitespace-trimmed, case-insensitive) matches. The
 * argument forms (`FILTER (AND ...)`, `FILTER LAYER Walls`), the dashed
 * `-FILTER` form and other selectors such as `SSX` stay router lines.
 */
export function isSelectionFilterDialogCommand(text: unknown): boolean {
  return String(text ?? '').trim().toUpperCase() === 'FILTER';
}
