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
import { SELECTION_FILTER_APPLY_HINT_KEY, SELECTION_FILTER_AXIS_HINT_KEY, SELECTION_FILTER_AXIS_OPERATOR, SELECTION_FILTER_AXIS_ROWS, SELECTION_FILTER_BUILDER_HINT_KEY, SELECTION_FILTER_BUTTONS, SELECTION_FILTER_COMPARATORS, SELECTION_FILTER_CURRENT_NONE_KEY, SELECTION_FILTER_DEFAULT_LOGIC, SELECTION_FILTER_DEFAULT_OPERATOR, SELECTION_FILTER_DEFAULT_PROPERTY, SELECTION_FILTER_EXPRESSION_HINT_KEY, SELECTION_FILTER_EXPRESSION_SAMPLE, SELECTION_FILTER_HELP_PENDING_KEY, SELECTION_FILTER_LIST_EMPTY_KEY, SELECTION_FILTER_LOADING_KEY, SELECTION_FILTER_LOGIC_HINT_KEY, SELECTION_FILTER_LOGIC_LABEL_KEY, SELECTION_FILTER_LOGIC_OPTIONS, SELECTION_FILTER_NAMED_HINT_KEY, SELECTION_FILTER_NAME_MAX, SELECTION_FILTER_NO_DOCUMENT_KEY, SELECTION_FILTER_OPERATORS, SELECTION_FILTER_OPERATOR_LABEL_KEY, SELECTION_FILTER_PENDING_HINT_KEY, SELECTION_FILTER_PENDING_NOTE_KEY, SELECTION_FILTER_PROPERTIES, SELECTION_FILTER_SAVE_AS_PLACEHOLDER_KEY, SELECTION_FILTER_SELECT_ITEM_HINT_KEY, SELECTION_FILTER_SUBMIT_FAILED_KEY, SELECTION_FILTER_VALUE_HINT_KEY, SELECTION_FILTER_VALUE_LABEL_KEY, SELECTION_FILTER_VALUE_PLACEHOLDER_KEY, addSelectionFilterTerm, clearSelectionFilterTerms, deleteSelectionFilterTerm, formatSelectionFilterValue, selectionFilterButton, selectionFilterButtonState, selectionFilterButtonStates, selectionFilterDialogModel, selectionFilterExpression, selectionFilterLogicForCount, selectionFilterOperatorToken, selectionFilterPropertyCommand, selectionFilterSelection, selectionFilterSelectionAfterDelete, selectionFilterTerm, selectionFilterTermAt, selectionFilterTermError, selectionFilterTermText, substituteSelectionFilterTerm } from "./property-row.ts";
import type { SelectionFilterAxisRow, SelectionFilterButtonId, SelectionFilterButtonInput, SelectionFilterButtonState, SelectionFilterComparatorRow, SelectionFilterDialogModel, SelectionFilterErrorKey, SelectionFilterExpression, SelectionFilterLogic, SelectionFilterLogicOption, SelectionFilterOperatorRow, SelectionFilterPropertyRow, SelectionFilterTerm, SelectionFilterTermDraft } from "./property-row.ts";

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
export { SELECTION_FILTER_APPLY_HINT_KEY, SELECTION_FILTER_AXIS_HINT_KEY, SELECTION_FILTER_AXIS_OPERATOR, SELECTION_FILTER_AXIS_ROWS, SELECTION_FILTER_BUILDER_HINT_KEY, SELECTION_FILTER_BUTTONS, SELECTION_FILTER_COMPARATORS, SELECTION_FILTER_CURRENT_NONE_KEY, SELECTION_FILTER_DEFAULT_LOGIC, SELECTION_FILTER_DEFAULT_OPERATOR, SELECTION_FILTER_DEFAULT_PROPERTY, SELECTION_FILTER_EXPRESSION_HINT_KEY, SELECTION_FILTER_EXPRESSION_SAMPLE, SELECTION_FILTER_HELP_PENDING_KEY, SELECTION_FILTER_LIST_EMPTY_KEY, SELECTION_FILTER_LOADING_KEY, SELECTION_FILTER_LOGIC_HINT_KEY, SELECTION_FILTER_LOGIC_LABEL_KEY, SELECTION_FILTER_LOGIC_OPTIONS, SELECTION_FILTER_NAMED_HINT_KEY, SELECTION_FILTER_NAME_MAX, SELECTION_FILTER_NO_DOCUMENT_KEY, SELECTION_FILTER_OPERATORS, SELECTION_FILTER_OPERATOR_LABEL_KEY, SELECTION_FILTER_PENDING_HINT_KEY, SELECTION_FILTER_PENDING_NOTE_KEY, SELECTION_FILTER_PROPERTIES, SELECTION_FILTER_SAVE_AS_PLACEHOLDER_KEY, SELECTION_FILTER_SELECT_ITEM_HINT_KEY, SELECTION_FILTER_SUBMIT_FAILED_KEY, SELECTION_FILTER_VALUE_HINT_KEY, SELECTION_FILTER_VALUE_LABEL_KEY, SELECTION_FILTER_VALUE_PLACEHOLDER_KEY, addSelectionFilterTerm, clearSelectionFilterTerms, deleteSelectionFilterTerm, formatSelectionFilterValue, selectionFilterButton, selectionFilterButtonState, selectionFilterButtonStates, selectionFilterDialogModel, selectionFilterExpression, selectionFilterLogicForCount, selectionFilterOperatorToken, selectionFilterPropertyCommand, selectionFilterSelection, selectionFilterSelectionAfterDelete, selectionFilterTerm, selectionFilterTermAt, selectionFilterTermError, selectionFilterTermText, substituteSelectionFilterTerm } from "./property-row.ts";
export type { SelectionFilterAxisRow, SelectionFilterButtonId, SelectionFilterButtonInput, SelectionFilterButtonState, SelectionFilterComparatorRow, SelectionFilterDialogModel, SelectionFilterErrorKey, SelectionFilterExpression, SelectionFilterLogic, SelectionFilterLogicOption, SelectionFilterOperatorRow, SelectionFilterPropertyRow, SelectionFilterTerm, SelectionFilterTermDraft } from "./property-row.ts";
