// AutoCAD 2024 Object Selection Filters dialog contract (bare `FILTER`): the
// selector route, the real expression-builder model (closed property/operator
// sets, term validation, list operations, top-level logic and the generated
// `FILTER <expr>` line), button readiness, the pending controls, the FILTER
// argument admission predicate (structured prefix expressions + legacy form),
// the chrome surface wiring, the component source contract and the bilingual
// catalog.
//
// The Rust host remains the authority for semantics; this suite pins the local
// grammar mirror (`parse_filter_request` / `split_tokens`) and the dialog that
// submits through the shared command funnel.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import { localSelectorFor } from '../src/commands/local-selectors.ts';
import { admitCommandText, setCommandCatalog } from '../src/commands/commands.ts';
import { ARGUMENT_COMMANDS } from '../src/commands/gating.ts';
import { LOCAL_CHROME_COMMANDS } from '../src/commands/gating.ts';
import { HOST_NAMES } from './helpers.ts';
import {
  isFilterArgument,
  splitFilterTokens,
  STRUCTURED_FILTER_OPERATORS,
  STRUCTURED_FILTER_PROPERTIES,
} from '../src/commands/argument-command-predicates.ts';
import {
  SELECTION_FILTER_AXIS_OPERATOR,
  SELECTION_FILTER_AXIS_ROWS,
  SELECTION_FILTER_AXIS_HINT_KEY,
  SELECTION_FILTER_APPLY_HINT_KEY,
  SELECTION_FILTER_BUTTONS,
  SELECTION_FILTER_BUILDER_HINT_KEY,
  SELECTION_FILTER_COMPARATORS,
  SELECTION_FILTER_CURRENT_NONE_KEY,
  SELECTION_FILTER_DEFAULT_LOGIC,
  SELECTION_FILTER_DEFAULT_OPERATOR,
  SELECTION_FILTER_DEFAULT_PROPERTY,
  SELECTION_FILTER_EXPRESSION_HINT_KEY,
  SELECTION_FILTER_EXPRESSION_SAMPLE,
  SELECTION_FILTER_HELP_PENDING_KEY,
  SELECTION_FILTER_LIST_EMPTY_KEY,
  SELECTION_FILTER_LOADING_KEY,
  SELECTION_FILTER_LOGIC_HINT_KEY,
  SELECTION_FILTER_LOGIC_LABEL_KEY,
  SELECTION_FILTER_LOGIC_OPTIONS,
  SELECTION_FILTER_NAME_MAX,
  SELECTION_FILTER_NAMED_HINT_KEY,
  SELECTION_FILTER_NO_DOCUMENT_KEY,
  SELECTION_FILTER_OPERATORS,
  SELECTION_FILTER_OPERATOR_LABEL_KEY,
  SELECTION_FILTER_PENDING_HINT_KEY,
  SELECTION_FILTER_PENDING_NOTE_KEY,
  SELECTION_FILTER_PROPERTIES,
  SELECTION_FILTER_SAVE_AS_PLACEHOLDER_KEY,
  SELECTION_FILTER_SELECT_ITEM_HINT_KEY,
  SELECTION_FILTER_SUBMIT_FAILED_KEY,
  SELECTION_FILTER_VALUE_HINT_KEY,
  SELECTION_FILTER_VALUE_LABEL_KEY,
  SELECTION_FILTER_VALUE_PLACEHOLDER_KEY,
  addSelectionFilterTerm,
  clearSelectionFilterTerms,
  deleteSelectionFilterTerm,
  formatSelectionFilterValue,
  selectionFilterButton,
  selectionFilterButtonState,
  selectionFilterButtonStates,
  selectionFilterDialogModel,
  selectionFilterExpression,
  selectionFilterLogicForCount,
  selectionFilterSelection,
  selectionFilterSelectionAfterDelete,
  selectionFilterTerm,
  selectionFilterTermAt,
  selectionFilterTermError,
  selectionFilterTermText,
  substituteSelectionFilterTerm,
  isSelectionFilterDialogCommand,
} from '../src/cad/selection-filter-dialog.ts';
import {
  chromeSurfaceSnapshot,
  closeSelectionFilter,
  openLayerWalk,
  openQuickSelect,
  openSelectionFilter,
  resetChromeSurfaces,
} from '../src/chrome/surfaces.ts';
import { ARC, CJK, LINE, LOADED, WALLS, en, zh } from "./bare-opens-dialog.ts";

test('button states: live controls enable by state; pending controls never enable', () => {
  assert.deepEqual(SELECTION_FILTER_BUTTONS.map(button => button.id), [
    'select', 'add_to_list', 'substitute', 'add_selected_object',
    'edit_item', 'delete', 'clear_list', 'delete_current_filter_list',
    'apply', 'cancel', 'help',
  ]);
  const pendingIds = ['select', 'add_selected_object', 'delete_current_filter_list', 'help'];
  for (const button of SELECTION_FILTER_BUTTONS) {
    assert.equal(button.pending, pendingIds.includes(button.id), button.id);
    assert.equal(button.labelKey.startsWith('selection_filter.'), true, button.id);
    assert.equal(typeof en[button.labelKey], 'string', button.labelKey);
    assert.equal(typeof zh[button.labelKey], 'string', button.labelKey);
  }
  assert.equal(selectionFilterButton('apply').pending, false);
  assert.equal(selectionFilterButton('cancel').enabled, true);
  assert.throws(() => selectionFilterButton('nope'), /unknown selection filter button/);

  const suits = (overrides = {}) => selectionFilterButtonStates({
    hasDocument: true,
    termValid: false,
    selectedIndex: null,
    terms: [],
    logic: 'AND',
    ...overrides,
  });
  const enabled = (states, id) => selectionFilterButtonState(states, id).enabled;
  assert.throws(() => selectionFilterButtonState(suits(), 'nope'),
    /unknown selection filter button/);

  // Empty list, invalid draft, no selection: only Cancel is enabled.
  const empty = suits();
  for (const button of empty) {
    assert.equal(button.enabled, button.id === 'cancel', button.id);
  }
  for (const id of pendingIds) {
    assert.equal(selectionFilterButtonState(empty, id).enabled, false, id);
  }

  // Valid draft appends; no selection keeps Substitute/Edit/Delete disabled.
  const draft = suits({ termValid: true });
  assert.equal(enabled(draft, 'add_to_list'), true);
  assert.equal(enabled(draft, 'substitute'), false);
  assert.equal(enabled(draft, 'edit_item'), false);
  assert.equal(enabled(draft, 'delete'), false);
  assert.equal(enabled(draft, 'clear_list'), false);
  assert.equal(enabled(draft, 'apply'), false);

  // One listed term: list/edit/delete/apply enable; selection gates substitution.
  const one = suits({ terms: [WALLS], selectedIndex: 0, termValid: true });
  assert.equal(enabled(one, 'add_to_list'), true);
  assert.equal(enabled(one, 'substitute'), true);
  assert.equal(enabled(one, 'edit_item'), true);
  assert.equal(enabled(one, 'delete'), true);
  assert.equal(enabled(one, 'clear_list'), true);
  assert.equal(enabled(one, 'apply'), true);

  // Apply needs an open drawing; building stays possible without one.
  const noDocument = suits({ hasDocument: false, terms: [WALLS], selectedIndex: 0, termValid: true });
  assert.equal(enabled(noDocument, 'apply'), false);
  assert.equal(enabled(noDocument, 'add_to_list'), true);
  assert.equal(enabled(noDocument, 'delete'), true);

  // XOR with three terms is a local refusal: Apply disables.
  const xorThree = suits({ terms: [WALLS, LINE, ARC], selectedIndex: 0, termValid: true, logic: 'XOR' });
  assert.equal(enabled(xorThree, 'apply'), false);
  const xorTwo = suits({ terms: [LINE, ARC], selectedIndex: 0, termValid: true, logic: 'XOR' });
  assert.equal(enabled(xorTwo, 'apply'), true);
});

test('the dialog model reports document state; named filters stay unmodelled', () => {
  assert.deepEqual(selectionFilterDialogModel(LOADED), {
    hasDocument: true,
    loading: false,
    currentName: null,
    namedFiltersModelled: false,
  });
  assert.deepEqual(selectionFilterDialogModel(null), {
    hasDocument: false,
    loading: false,
    currentName: null,
    namedFiltersModelled: false,
  });
  assert.deepEqual(selectionFilterDialogModel(undefined), {
    hasDocument: false,
    loading: false,
    currentName: null,
    namedFiltersModelled: false,
  });
  const loading = selectionFilterDialogModel({ ...LOADED, loading: true });
  assert.equal(loading.hasDocument, false);
  assert.equal(loading.loading, true);
  const noDocument = selectionFilterDialogModel({ ...LOADED, documentLabel: null });
  assert.equal(noDocument.hasDocument, false);
  assert.equal(noDocument.loading, false);
  assert.equal(selectionFilterDialogModel({ documentLabel: 'fixture.dwg' }).hasDocument, true);
});

test('the chrome surface store opens and closes selectionFilter idempotently', () => {
  resetChromeSurfaces();
  assert.equal(chromeSurfaceSnapshot().selectionFilter, false);
  openSelectionFilter();
  assert.equal(chromeSurfaceSnapshot().selectionFilter, true);
  openLayerWalk();
  assert.equal(chromeSurfaceSnapshot().selectionFilter, false);
  openSelectionFilter();
  openQuickSelect();
  assert.equal(chromeSurfaceSnapshot().selectionFilter, false);
  openSelectionFilter();
  closeSelectionFilter();
  assert.equal(chromeSurfaceSnapshot().selectionFilter, false);
  closeSelectionFilter();
  assert.equal(chromeSurfaceSnapshot().selectionFilter, false, 'a repeat close is a success');
  resetChromeSurfaces();
});

test('the dialog is a real builder with named/nested/X/Y/Z/select pending controls', async () => {
  const dialog = await readModule('components/ObjectSelectionFiltersDialog.tsx');
  assert.ok(dialog.includes('createPortal('));
  assert.ok(dialog.includes('role="dialog"'));
  assert.ok(dialog.includes('aria-modal="true"'));
  assert.ok(dialog.includes('aria-labelledby="selection-filter-heading"'));
  assert.ok(dialog.includes('useConfirmDialogFocus('));
  assert.ok(dialog.includes('onPointerDown={event => { if (event.target === event.currentTarget) requestClose(); }}'));
  assert.ok(dialog.includes("import './object-selection-filters.css'"));
  assert.ok(dialog.includes("t('selection_filter.title')"));
  assert.equal(CJK.test(dialog), false, 'no hardcoded CJK');

  // Section labels and fields in officially ordered positions.
  const order = [
    "t('selection_filter.list.label')",
    't(SELECTION_FILTER_LIST_EMPTY_KEY)',
    't(SELECTION_FILTER_LOGIC_LABEL_KEY)',
    "t('selection_filter.group.select')",
    't(SELECTION_FILTER_BUILDER_HINT_KEY)',
    'SELECTION_FILTER_PROPERTIES.map',
    'SELECTION_FILTER_OPERATORS.map',
    'placeholder={SELECTION_FILTER_EXPRESSION_SAMPLE}',
    'SELECTION_FILTER_COMPARATORS.map',
    't(SELECTION_FILTER_VALUE_LABEL_KEY)',
    't(SELECTION_FILTER_VALUE_HINT_KEY)',
    'SELECTION_FILTER_AXIS_ROWS.map',
    "label('add_to_list')",
    "label('substitute')",
    "label('add_selected_object')",
    "label('edit_item')",
    "label('delete')",
    "label('clear_list')",
    "t('selection_filter.group.named')",
    't(SELECTION_FILTER_CURRENT_NONE_KEY)',
    "t('selection_filter.save_as')",
    "label('delete_current_filter_list')",
    "label('apply')",
    "label('cancel')",
    "label('help')",
  ];
  let previous = -1;
  for (const needle of order) {
    const index = dialog.indexOf(needle);
    assert.ok(index > previous, `${needle} must appear after the previous field`);
    previous = index;
  }

  // Real builder wiring: controlled inputs, live handlers and the funnel submit.
  assert.ok(dialog.includes('selectionFilterDialogModel(shell.status)'));
  assert.ok(dialog.includes('selectionFilterExpression(terms, logic)'));
  assert.ok(dialog.includes('selectionFilterTermError({ property, operator, value })'));
  assert.ok(dialog.includes('selectionFilterButtonStates({'));
  assert.ok(dialog.includes('onChange={event => changeProperty(event.target.value)}'));
  assert.ok(dialog.includes('onChange={event => changeOperator(event.target.value)}'));
  assert.ok(dialog.includes('onChange={event => changeValue(event.target.value)}'));
  assert.ok(dialog.includes('onClick={addToList}'));
  assert.ok(dialog.includes('onClick={substituteSelected}'));
  assert.ok(dialog.includes('onClick={editSelected}'));
  assert.ok(dialog.includes('onClick={deleteSelected}'));
  assert.ok(dialog.includes('onClick={clearList}'));
  assert.ok(dialog.includes('onClick={() => { void applyFilter(); }}'));
  assert.ok(dialog.includes("shell.canCommand(command)"));
  assert.ok(dialog.includes('await shell.submitCommand(command)'));
  assert.ok(dialog.includes('onClose();'), 'Apply closes after an admitted submit');
  assert.equal(dialog.includes('invoke('), false, 'the dialog never calls IPC directly');
  assert.equal(dialog.includes('defaultChecked'), false, 'no fake checked default');

  // Pending controls stay disabled with data-pending="true".
  assert.equal((dialog.match(/data-pending="true"/g) ?? []).length, 9);
  for (const pending of [
    "title={pendingTitleFor('select')}",
    'SELECTION_FILTER_OPERATORS.map',
    'SELECTION_FILTER_AXIS_ROWS.map',
    "title={pendingTitleFor('add_selected_object')}",
    'id="selection-filter-current"',
    'id="selection-filter-save-as"',
    "title={pendingTitleFor('delete_current_filter_list')}",
    't(SELECTION_FILTER_HELP_PENDING_KEY)',
  ]) {
    assert.ok(dialog.includes(pending), pending);
  }
  assert.ok(dialog.includes('maxLength={SELECTION_FILTER_NAME_MAX}'));
  assert.ok(dialog.includes('placeholder={t(SELECTION_FILTER_SAVE_AS_PLACEHOLDER_KEY)}'));
  assert.ok(dialog.includes('placeholder={SELECTION_FILTER_EXPRESSION_SAMPLE}'));
  assert.ok(dialog.includes('readOnly'));
  assert.ok(dialog.includes('t(SELECTION_FILTER_PENDING_NOTE_KEY)'));
  assert.ok(dialog.includes('t(SELECTION_FILTER_NAMED_HINT_KEY)'));
  assert.ok(dialog.includes('t(SELECTION_FILTER_AXIS_HINT_KEY)'));
  assert.ok(dialog.includes('t(SELECTION_FILTER_LOGIC_HINT_KEY)'));
  assert.ok(dialog.includes('t(SELECTION_FILTER_APPLY_HINT_KEY)'));
  assert.ok(dialog.includes('selection-filter-pending-note'));
  assert.ok(dialog.includes('role="alert"'));
  assert.ok(dialog.includes("t(SELECTION_FILTER_SUBMIT_FAILED_KEY"));

  // Close paths remain: header ×, Cancel and the backdrop all share the
  // busy-guarded close, so an in-flight Apply cannot be dismissed silently.
  assert.equal((dialog.match(/onClick=\{requestClose\}/g) ?? []).length, 2, 'header close + Cancel');
  assert.ok(dialog.includes('<Button ref={cancelRef} disabled={busy} title={busyTitle} onClick={requestClose}>'));

  // The official layout containers and the live list rows exist.
  assert.ok(dialog.includes('role="listbox"'));
  assert.ok(dialog.includes('role="option"'));
  assert.ok(dialog.includes('selection-filter__list-item'));

  const css = await readModule('components/object-selection-filters.css');
  assert.ok(css.includes('.selection-filter__backdrop'));
  assert.ok(css.includes('.selection-filter__columns'));
  assert.ok(css.includes('.selection-filter__footer'));
  assert.ok(css.includes('.selection-filter__option[disabled]'));
  assert.ok(css.includes('.selection-filter__control[disabled]'));
  assert.ok(css.includes('.selection-filter__control[data-pending="true"]'));
  assert.ok(css.includes('.selection-filter__list-item'));
  assert.ok(css.includes('.selection-filter__logic-row'));
  assert.ok(css.includes('.selection-filter__condition-row'));
  assert.ok(css.includes('.selection-filter__error'));
  assert.equal(CJK.test(css), false, 'no hardcoded CJK in the stylesheet');
});

test('the surface, App, ChromeSurfaces and selector table wire bare FILTER to the dialog', async () => {
  const surfaces = await readModule('chrome/surfaces.ts');
  assert.ok(surfaces.includes('readonly selectionFilter: boolean'));
  assert.ok(surfaces.includes('selectionFilter: false,'));
  assert.ok(surfaces.includes('export function openSelectionFilter()'));
  assert.ok(surfaces.includes('export function closeSelectionFilter()'));

  const chrome = await readModule('components/ChromeSurfaces.tsx');
  assert.ok(chrome.includes("import { ObjectSelectionFiltersDialog } from './ObjectSelectionFiltersDialog.tsx'"));
  assert.ok(chrome.includes('state.selectionFilter'));
  assert.ok(chrome.includes('<ObjectSelectionFiltersDialog onClose={closeSelectionFilter} />'));

  const app = await readModule('App.tsx');
  assert.ok(app.includes('openSelectionFilter,'));

  const selectors = await readModule('commands/local-selectors.ts');
  assert.ok(selectors.includes("import { isSelectionFilterDialogCommand } from '../cad/selection-filter-dialog.ts'"));
  assert.ok(selectors.includes("readonly openSelectionFilter: () => void;"));
  assert.ok(selectors.includes("if (isSelectionFilterDialogCommand(text)) return { kind: 'selectionFilter' };"));
  assert.ok(selectors.includes("case 'selectionFilter': openSelectionFilter(); break;"));
});

test('the Object Selection Filters catalog keys exist in both languages with matching placeholders', () => {
  const keys = [
    'selection_filter.title', 'selection_filter.pending.note',
    'selection_filter.pending.hint', 'selection_filter.no_document',
    'selection_filter.loading', 'selection_filter.group.select',
    'selection_filter.group.named', 'selection_filter.property_list',
    'selection_filter.properties_heading', 'selection_filter.operators_heading',
    'selection_filter.expression_label', 'selection_filter.expression_hint',
    'selection_filter.select', 'selection_filter.add_to_list',
    'selection_filter.substitute', 'selection_filter.add_selected_object',
    'selection_filter.edit_item', 'selection_filter.delete',
    'selection_filter.clear_list', 'selection_filter.list.label',
    'selection_filter.list.empty', 'selection_filter.current',
    'selection_filter.current.none', 'selection_filter.named_hint',
    'selection_filter.save_as', 'selection_filter.save_as_placeholder',
    'selection_filter.delete_current_filter_list', 'selection_filter.apply',
    'selection_filter.apply_hint', 'selection_filter.cancel',
    'selection_filter.help', 'selection_filter.help_pending',
    'selection_filter.builder_hint', 'selection_filter.axis.x',
    'selection_filter.axis.y', 'selection_filter.axis.z',
    'selection_filter.axis_hint',
    'selection_filter.property.object', 'selection_filter.property.color',
    'selection_filter.property.layer', 'selection_filter.property.linetype',
    'selection_filter.property.lineweight', 'selection_filter.property.linetype_scale',
    'selection_filter.property.transparency', 'selection_filter.property.space',
    'selection_filter.property.text', 'selection_filter.property.block_name',
    'selection_filter.operator.begin_and', 'selection_filter.operator.begin_or',
    'selection_filter.operator.begin_xor', 'selection_filter.operator.begin_not',
    'selection_filter.operator.end_and', 'selection_filter.operator.end_or',
    'selection_filter.operator.end_xor', 'selection_filter.operator.end_not',
    'selection_filter.operator_label', 'selection_filter.value_label',
    'selection_filter.value_placeholder', 'selection_filter.value_hint',
    'selection_filter.logic.label', 'selection_filter.logic_hint',
    'selection_filter.logic.and', 'selection_filter.logic.or',
    'selection_filter.logic.xor', 'selection_filter.select_item_hint',
    'selection_filter.submit_failed',
    'selection_filter.error.property', 'selection_filter.error.operator',
    'selection_filter.error.value_required', 'selection_filter.error.quote',
    'selection_filter.error.empty', 'selection_filter.error.xor_arity',
    'selection_filter.error.logic',
    'selection_filter.comparator.equal', 'selection_filter.comparator.equal_alias',
    'selection_filter.comparator.not_equal', 'selection_filter.comparator.not_equal_alias',
    'selection_filter.comparator.greater', 'selection_filter.comparator.less',
    'selection_filter.comparator.greater_equal', 'selection_filter.comparator.less_equal',
    'selection_filter.comparator.wildcard', 'selection_filter.comparator.select_all',
  ];
  // Cover every selection_filter key in the catalog without pinning a total.
  for (const key of Object.keys(en).filter(key => key.startsWith('selection_filter.'))) {
    assert.ok(keys.includes(key), `listed catalog key ${key}`);
  }
  for (const key of keys) {
    assert.equal(typeof zh[key], 'string', `zh-CN ${key}`);
    assert.equal(typeof en[key], 'string', `en ${key}`);
    assert.ok(zh[key].trim().length > 0, `zh-CN empty ${key}`);
    assert.ok(en[key].trim().length > 0, `en empty ${key}`);
    const zhPlaceholders = [...zh[key].matchAll(/\{([A-Za-z_][A-Za-z0-9_]*)\}/g)].map(m => m[1]).sort();
    const enPlaceholders = [...en[key].matchAll(/\{([A-Za-z_][A-Za-z0-9_]*)\}/g)].map(m => m[1]).sort();
    assert.deepEqual(zhPlaceholders, enPlaceholders, key);
  }

  // Catalog-key constants used by the dialog resolve to real entries.
  for (const key of [
    SELECTION_FILTER_PENDING_NOTE_KEY, SELECTION_FILTER_PENDING_HINT_KEY,
    SELECTION_FILTER_NO_DOCUMENT_KEY, SELECTION_FILTER_LOADING_KEY,
    SELECTION_FILTER_BUILDER_HINT_KEY, SELECTION_FILTER_EXPRESSION_HINT_KEY,
    SELECTION_FILTER_AXIS_HINT_KEY, SELECTION_FILTER_LIST_EMPTY_KEY,
    SELECTION_FILTER_NAMED_HINT_KEY, SELECTION_FILTER_APPLY_HINT_KEY,
    SELECTION_FILTER_HELP_PENDING_KEY, SELECTION_FILTER_CURRENT_NONE_KEY,
    SELECTION_FILTER_SAVE_AS_PLACEHOLDER_KEY, SELECTION_FILTER_OPERATOR_LABEL_KEY,
    SELECTION_FILTER_VALUE_LABEL_KEY, SELECTION_FILTER_VALUE_PLACEHOLDER_KEY,
    SELECTION_FILTER_VALUE_HINT_KEY, SELECTION_FILTER_LOGIC_LABEL_KEY,
    SELECTION_FILTER_LOGIC_HINT_KEY, SELECTION_FILTER_SELECT_ITEM_HINT_KEY,
    SELECTION_FILTER_SUBMIT_FAILED_KEY,
  ]) {
    assert.equal(typeof zh[key], 'string', `zh-CN ${key}`);
    assert.equal(typeof en[key], 'string', `en ${key}`);
  }

  // Official AutoCAD 2024 English labels and honest boundary sentences.
  assert.equal(en['selection_filter.title'], 'Object Selection Filters');
  assert.equal(en['selection_filter.group.select'], 'Select Filter');
  assert.equal(en['selection_filter.group.named'], 'Named Filters');
  assert.equal(en['selection_filter.property_list'], 'Filter Property List');
  assert.equal(en['selection_filter.add_to_list'], 'Add to List');
  assert.equal(en['selection_filter.substitute'], 'Substitute');
  assert.equal(en['selection_filter.add_selected_object'], 'Add Selected Object <');
  assert.equal(en['selection_filter.edit_item'], 'Edit Item');
  assert.equal(en['selection_filter.delete'], 'Delete');
  assert.equal(en['selection_filter.clear_list'], 'Clear List');
  assert.equal(en['selection_filter.current'], 'Current:');
  assert.equal(en['selection_filter.current.none'], '<None>');
  assert.equal(en['selection_filter.save_as'], 'Save As...');
  assert.equal(en['selection_filter.delete_current_filter_list'], 'Delete Current Filter List');
  assert.equal(en['selection_filter.apply'], 'Apply');
  assert.equal(en['selection_filter.cancel'], 'Cancel');
  assert.equal(en['selection_filter.help'], 'Help');
  assert.match(en['selection_filter.pending.note'], /filter\.nfl/);
  assert.match(en['selection_filter.pending.note'], /FILTER <expr>/);
  assert.match(zh['selection_filter.pending.note'], /filter\.nfl/);
  assert.match(zh['selection_filter.pending.note'], /FILTER <expr>/);
  assert.match(en['selection_filter.expression_hint'], /FILTER \(AND \(LAYER = "Walls"\) \.\.\.\)/);
  assert.match(zh['selection_filter.expression_hint'], /FILTER \(AND \(LAYER = "Walls"\) \.\.\.\)/);
  assert.match(en['selection_filter.named_hint'], /18 characters/);
  assert.match(en['selection_filter.apply_hint'], /FILTER <expr>/);
  assert.match(en['selection_filter.apply_hint'], /Named filters are not available/);
  assert.match(en['selection_filter.builder_hint'], /Begin\/End/);
  assert.match(en['selection_filter.logic_hint'], /XOR needs exactly two terms/);
  assert.match(en['selection_filter.value_hint'], /double quotes/);
  assert.match(en['selection_filter.submit_failed'], /\{reason\}/);
  assert.equal(en['selection_filter.error.quote'].includes('double quotes'), true);
});
