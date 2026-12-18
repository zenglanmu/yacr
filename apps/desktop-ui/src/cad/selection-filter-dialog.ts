// Object Selection Filters dialog model (pure data, no React/DOM).
//
// AutoCAD's bare `FILTER` (exactly one trimmed token) opens the AutoCAD 2024
// Object Selection Filters dialog. The argument form `FILTER <expr>` stays the
// host's: `parse_filter_request` supports AND/OR/XOR/NOT with parenthesised
// groups, and named filters are refused (`filter.named_unsupported`, because
// `filter.nfl` is host file I/O). This build has no dialog-style filter builder
// and no named-filter store, so every builder and named-filter control is a
// disabled pending placeholder and `Apply` is never enabled — the dialog never
// fabricates a filter or a selection.
import type { CadStatus } from './cad-status-shape.ts';

/** One property row of the official 2024 `Filter Property List`. */
export interface SelectionFilterPropertyRow {
  readonly id: string;
  readonly labelKey: string;
}

/** One logical-operator row of the official 2024 list (Begin/End pairs). */
export interface SelectionFilterOperatorRow {
  readonly id: string;
  readonly labelKey: string;
}

/** One coordinate-parameter row (X / Y / Z) of the `Select Filter` group. */
export interface SelectionFilterAxisRow {
  readonly id: 'x' | 'y' | 'z';
  readonly labelKey: string;
}

/**
 * The official 2024 property rows in visible order (NOTES-ROUND5 §1): object
 * type, general properties, space, text and block name. All rows are disabled
 * placeholders — the host has no dialog filter builder.
 */
export const SELECTION_FILTER_PROPERTIES: readonly SelectionFilterPropertyRow[] = Object.freeze([
  Object.freeze({ id: 'object', labelKey: 'selection_filter.property.object' }),
  Object.freeze({ id: 'color', labelKey: 'selection_filter.property.color' }),
  Object.freeze({ id: 'layer', labelKey: 'selection_filter.property.layer' }),
  Object.freeze({ id: 'linetype', labelKey: 'selection_filter.property.linetype' }),
  Object.freeze({ id: 'lineweight', labelKey: 'selection_filter.property.lineweight' }),
  Object.freeze({ id: 'linetype_scale', labelKey: 'selection_filter.property.linetype_scale' }),
  Object.freeze({ id: 'transparency', labelKey: 'selection_filter.property.transparency' }),
  Object.freeze({ id: 'space', labelKey: 'selection_filter.property.space' }),
  Object.freeze({ id: 'text', labelKey: 'selection_filter.property.text' }),
  Object.freeze({ id: 'block_name', labelKey: 'selection_filter.property.block_name' }),
]);

/**
 * The logical operators in the official 2024 table order (NOTES-ROUND5 §1):
 * Begin AND / OR / XOR / NOT, then the matching End operator for each.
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

/** The three coordinate-parameter rows, in official X / Y / Z order. */
export const SELECTION_FILTER_AXIS_ROWS: readonly SelectionFilterAxisRow[] = Object.freeze([
  Object.freeze({ id: 'x', labelKey: 'selection_filter.axis.x' }),
  Object.freeze({ id: 'y', labelKey: 'selection_filter.axis.y' }),
  Object.freeze({ id: 'z', labelKey: 'selection_filter.axis.z' }),
]);

/** The one comparison operator the X / Y / Z rows show (all disabled). */
export const SELECTION_FILTER_AXIS_OPERATOR = '=';

/**
 * The structured command-line expression the host already accepts. The dialog
 * shows this read-only so the real entry point stays visible while the visual
 * builder is unmodelled.
 */
export const SELECTION_FILTER_EXPRESSION_SAMPLE = 'FILTER (AND (LAYER = "Walls") ...)';

/** AutoCAD limits a `filter.nfl` filter name to 18 characters. */
export const SELECTION_FILTER_NAME_MAX = 18;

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
 * Every button state in the dialog. Only `Cancel` is live: it closes the
 * dialog. Every other action is a disabled pending placeholder because the
 * host models neither the dialog builder nor named filters — and `Apply` never
 * runs a selection, so the dialog cannot claim a filter was applied.
 */
export const SELECTION_FILTER_BUTTONS: readonly SelectionFilterButtonState[] = Object.freeze([
  Object.freeze({ id: 'select', labelKey: 'selection_filter.select', enabled: false, pending: true }),
  Object.freeze({ id: 'add_to_list', labelKey: 'selection_filter.add_to_list', enabled: false, pending: true }),
  Object.freeze({ id: 'substitute', labelKey: 'selection_filter.substitute', enabled: false, pending: true }),
  Object.freeze({ id: 'add_selected_object', labelKey: 'selection_filter.add_selected_object', enabled: false, pending: true }),
  Object.freeze({ id: 'edit_item', labelKey: 'selection_filter.edit_item', enabled: false, pending: true }),
  Object.freeze({ id: 'delete', labelKey: 'selection_filter.delete', enabled: false, pending: true }),
  Object.freeze({ id: 'clear_list', labelKey: 'selection_filter.clear_list', enabled: false, pending: true }),
  Object.freeze({ id: 'delete_current_filter_list', labelKey: 'selection_filter.delete_current_filter_list', enabled: false, pending: true }),
  Object.freeze({ id: 'apply', labelKey: 'selection_filter.apply', enabled: false, pending: true }),
  Object.freeze({ id: 'cancel', labelKey: 'selection_filter.cancel', enabled: true, pending: false }),
  Object.freeze({ id: 'help', labelKey: 'selection_filter.help', enabled: false, pending: true }),
]);

/** Look up one action button state; an unknown id is a programming error. */
export function selectionFilterButton(id: SelectionFilterButtonId): SelectionFilterButtonState {
  const found = SELECTION_FILTER_BUTTONS.find(button => button.id === id);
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

/** The dialog projection for one drawing status. */
export interface SelectionFilterDialogModel {
  /** Whether a ready drawing is open (loading counts as not ready). */
  readonly hasDocument: boolean;
  readonly loading: boolean;
  /** The dialog builder is unmodelled: Apply is never enabled. */
  readonly applyEnabled: false;
  /** Named filters are unmodelled: Current is always the unnamed empty entry. */
  readonly currentName: null;
}

/** Map the live drawing status to the dialog's read-only projection. */
export function selectionFilterDialogModel(
  status: Partial<CadStatus> | null | undefined,
): SelectionFilterDialogModel {
  const loading = status?.loading === true;
  return {
    hasDocument: Boolean(status?.documentLabel) && !loading,
    loading,
    applyEnabled: false,
    currentName: null,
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
