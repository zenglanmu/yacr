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

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');
const CJK = /[\u3400-\u4dbf\u4e00-\u9fff\u3000-\u303f\uff00-\uffef]/;

setCommandCatalog(HOST_NAMES);

const LOADED = {
  documentLabel: 'fixture.dwg',
  entityCount: 3,
  loading: false,
  canOpen: true,
  canNew: true,
  gridEnabled: true,
  snapGridEnabled: false,
  snapSpacing: 10,
  orthoEnabled: false,
  canSave: true,
  canPlot: true,
  canFit: true,
};

const WALLS = Object.freeze({ property: 'LAYER', operator: '=', value: 'WALLS' });
const LINE = Object.freeze({ property: 'TYPE', operator: '=', value: 'LINE' });
const ARC = Object.freeze({ property: 'TYPE', operator: '=', value: 'ARC' });

test('bare FILTER opens the dialog while argument, dashed and SSX forms stay router lines', () => {
  for (const text of ['FILTER', 'filter', ' Filter ', '\tFiLtEr\n']) {
    assert.equal(isSelectionFilterDialogCommand(text), true, JSON.stringify(text));
  }
  for (const text of [
    'FILTER (AND (LAYER = "Walls"))',
    'FILTER LAYER Walls',
    '-FILTER',
    'SSX',
    'FILTERS',
    'FILTER2',
    'F I L T E R',
    '',
    null,
    undefined,
  ]) {
    assert.equal(isSelectionFilterDialogCommand(text), false, JSON.stringify(text));
  }
  assert.deepEqual(localSelectorFor('FILTER', 'desktop'), { kind: 'selectionFilter' });
  assert.deepEqual(localSelectorFor(' filter ', 'mobile'), { kind: 'selectionFilter' });
  // Argument forms are not intercepted: they remain the host command's lines.
  assert.equal(localSelectorFor('FILTER (AND (LAYER = "Walls"))', 'desktop'), null);
  assert.equal(localSelectorFor('FILTER LAYER Walls', 'desktop'), null);
  assert.equal(localSelectorFor('-FILTER', 'desktop'), null);
  assert.equal(localSelectorFor('SSX', 'desktop'), null);

  // Admission: FILTER is not a chrome-local command; the bare word, the legacy
  // form and the structured prefix expression are all admitted.
  assert.equal(LOCAL_CHROME_COMMANDS.includes('FILTER'), false);
  assert.deepEqual(admitCommandText('FILTER', { status: LOADED }), {
    kind: 'admitted', command: 'FILTER', reasonKey: null,
  });
  assert.deepEqual(admitCommandText('FILTER LAYER Walls', { status: LOADED }), {
    kind: 'admitted', command: 'FILTER LAYER WALLS', reasonKey: null,
  });
  assert.deepEqual(
    admitCommandText('FILTER (AND (LAYER = "Walls 2") (TYPE = LINE))', { status: LOADED }),
    {
      kind: 'admitted',
      command: 'FILTER (AND (LAYER = "WALLS 2") (TYPE = LINE))',
      reasonKey: null,
    },
  );
});

test('FILTER admission mirrors the host split_tokens quote and parenthesis rules', () => {
  assert.deepEqual(
    splitFilterTokens('(AND (LAYER = "Walls 2") (TYPE = LINE))'),
    ['(', 'AND', '(', 'LAYER', '=', 'Walls 2', ')', '(', 'TYPE', '=', 'LINE', ')', ')'],
  );
  // Quoted parentheses stay inside the value token.
  assert.deepEqual(splitFilterTokens('LAYER = "A(B)C"'), ['LAYER', '=', 'A(B)C']);
  // Unquoted parentheses are standalone tokens.
  assert.deepEqual(splitFilterTokens('LAYER = A(B)C'), ['LAYER', '=', 'A', '(', 'B', ')', 'C']);
  // No escape sequence: an escaped-looking quote still toggles the quoted run.
  assert.equal(splitFilterTokens('LAYER = "A\\"B"'), null);
  assert.equal(splitFilterTokens('LAYER = "unclosed'), null);
  // Empty quoted tokens are preserved (and then rejected as values).
  assert.deepEqual(splitFilterTokens('""'), ['']);
});

test('FILTER admission accepts structured prefix expressions and legacy lines', () => {
  const parse = ARGUMENT_COMMANDS.FILTER.parse;
  assert.equal(parse, isFilterArgument);
  const valid = [
    'LAYER = WALLS',
    'LAYER = "Walls 2"',
    '(LAYER = WALLS)',
    '((LAYER = WALLS))',
    '(AND (LAYER = WALLS) (TYPE = LINE))',
    'AND LAYER = WALLS TYPE = LINE',
    '(OR TYPE = LINE (AND LAYER = "Walls 2" COLOR = 1))',
    '(XOR TYPE = LINE TYPE = ARC)',
    'XOR TYPE = LINE TYPE = ARC',
    'NOT LAYER = WALLS',
    '(NOT (LAYER = WALLS))',
    'and layer = walls type = line',
    'LINEWEIGHT >= 25',
    'LINETYPESCALE <= 2',
    'TRANSPARENCY <> 0',
    'TEXT ~ "Wall*"',
    'NAME = Door',
    'SPACE = Model',
    'TYPE * *',
    'LAYER = "A(B)C"',
    // A known property followed by an unknown operator is the host's legacy
    // `PROPERTY VALUE` line (the value is `! 1`), not a structured term.
    'LAYER ! 1',
    // A line that starts with a legacy property word and fails the structured
    // parse falls back to the host's legacy one-shot form; `= ""` and an
    // unbalanced quote are then just the legacy value text. (The builder never
    // emits these forms; it refuses an empty value or an embedded quote.)
    'LAYER = ""',
    'LAYER = "unclosed',
    // Legacy `<PROPERTY> <VALUE>` form (FILTER_PROPERTIES, unchanged).
    'LAYER WALLS',
    'TYPE LINE',
    'COLOR 1',
    'LINETYPE DASHED',
    'LAYER My Layer',
    'layer walls',
  ];
  for (const ok of valid) assert.equal(parse(ok), true, ok);

  const invalid = [
    '',
    '   ',
    'AND',
    'OR',
    'XOR',
    'NOT',
    '()',
    '(AND)',
    '(OR)',
    '(XOR)',
    '(NOT)',
    '(LAYER = WALLS',
    '(AND (LAYER = WALLS)',
    '(LAYER = WALLS))',
    '(AND (LAYER = WALLS) (TYPE = LINE)) extra',
    '(XOR TYPE = LINE)',
    '(XOR TYPE = LINE TYPE = ARC TYPE = CIRCLE)',
    'XOR TYPE = LINE',
    '(NOT LAYER = WALLS TYPE = LINE)',
    'NOT NOT',
    'FOO = X',
    '(FOO = X)',
    '(LAYER ! 1)',
    '(LAYER = "")',
    '(LAYER = "unclosed)',
    'AND LAYER WALLS',
    'AND (FOO = X)',
    // Legacy keeps the existing four-word FILTER_PROPERTIES set: SPACE is only
    // reachable through the structured form (`SPACE = Model` above), matching
    // the existing isPropertyFilter boundary rather than widening it.
    'SPACE Model',
  ];
  for (const bad of invalid) assert.equal(parse(bad), false, bad);

  // GETSEL / QSELECT predicates are unchanged.
  assert.equal(ARGUMENT_COMMANDS.GETSEL.parse('LAYER WALLS'), true);
  assert.equal(ARGUMENT_COMMANDS.GETSEL.parse('SPACE MODEL'), false);
  assert.equal(ARGUMENT_COMMANDS.QSELECT.parse('LAYER = WALLS'), true);
});

test('the model pins the official 2024 property/operator order and host vocabulary', () => {
  assert.deepEqual(SELECTION_FILTER_PROPERTIES.map(row => row.id), [
    'object', 'color', 'layer', 'linetype', 'lineweight',
    'linetype_scale', 'transparency', 'space', 'text', 'block_name',
  ]);
  assert.deepEqual(SELECTION_FILTER_PROPERTIES.map(row => row.labelKey), [
    'selection_filter.property.object', 'selection_filter.property.color',
    'selection_filter.property.layer', 'selection_filter.property.linetype',
    'selection_filter.property.lineweight', 'selection_filter.property.linetype_scale',
    'selection_filter.property.transparency', 'selection_filter.property.space',
    'selection_filter.property.text', 'selection_filter.property.block_name',
  ]);
  assert.deepEqual(SELECTION_FILTER_PROPERTIES.map(row => row.command), [
    'TYPE', 'COLOR', 'LAYER', 'LINETYPE', 'LINEWEIGHT',
    'LINETYPESCALE', 'TRANSPARENCY', 'SPACE', 'TEXT', 'NAME',
  ]);
  assert.deepEqual(
    SELECTION_FILTER_PROPERTIES.map(row => row.command).sort(),
    [...STRUCTURED_FILTER_PROPERTIES].sort(),
  );
  assert.deepEqual(SELECTION_FILTER_PROPERTIES.map(row => en[row.labelKey]), [
    'Object', 'Color', 'Layer', 'Linetype', 'Lineweight',
    'Linetype scale', 'Transparency', 'Space', 'Text', 'Block name',
  ]);

  assert.deepEqual(SELECTION_FILTER_OPERATORS.map(row => row.id), [
    'begin_and', 'begin_or', 'begin_xor', 'begin_not',
    'end_and', 'end_or', 'end_xor', 'end_not',
  ]);
  assert.deepEqual(SELECTION_FILTER_OPERATORS.map(row => en[row.labelKey]), [
    'Begin AND', 'Begin OR', 'Begin XOR', 'Begin NOT',
    'End AND', 'End OR', 'End XOR', 'End NOT',
  ]);

  // The comparison dropdown is the host closed set, in host token order.
  assert.deepEqual(SELECTION_FILTER_COMPARATORS.map(row => row.token), [
    '=', '==', '!=', '<>', '>', '<', '>=', '<=', '~', '*',
  ]);
  assert.deepEqual(
    SELECTION_FILTER_COMPARATORS.map(row => row.token),
    [...STRUCTURED_FILTER_OPERATORS],
  );
  assert.deepEqual(SELECTION_FILTER_COMPARATORS.map(row => en[row.labelKey]), [
    '= Equals', '== Equals (alias)', '!= Not equal', '<> Not equal (alias)',
    '> Greater than', '< Less than', '>= Greater than or equal',
    '<= Less than or equal', '~ Wildcard match', '* Select all',
  ]);
  assert.equal(zh['selection_filter.comparator.equal'], '= 等于');
  assert.equal(zh['selection_filter.comparator.select_all'], '* 选择全部');

  assert.deepEqual(SELECTION_FILTER_LOGIC_OPTIONS.map(row => row.id), ['AND', 'OR', 'XOR']);
  assert.deepEqual(SELECTION_FILTER_LOGIC_OPTIONS.map(row => row.labelKey), [
    'selection_filter.logic.and', 'selection_filter.logic.or', 'selection_filter.logic.xor',
  ]);
  assert.equal(SELECTION_FILTER_DEFAULT_PROPERTY, 'TYPE');
  assert.equal(SELECTION_FILTER_DEFAULT_OPERATOR, '=');
  assert.equal(SELECTION_FILTER_DEFAULT_LOGIC, 'AND');

  assert.deepEqual(SELECTION_FILTER_AXIS_ROWS.map(row => row.id), ['x', 'y', 'z']);
  assert.deepEqual(SELECTION_FILTER_AXIS_ROWS.map(row => en[row.labelKey]), ['X:', 'Y:', 'Z:']);
  assert.equal(SELECTION_FILTER_AXIS_OPERATOR, '=');
  assert.equal(SELECTION_FILTER_EXPRESSION_SAMPLE, 'FILTER (AND (LAYER = "Walls") ...)');
  assert.equal(SELECTION_FILTER_NAME_MAX, 18, 'filter.nfl name limit');
});

test('term validation, formatting and the wildcard Select all token', () => {
  assert.equal(selectionFilterTermError({ property: 'LAYER', operator: '=', value: 'WALLS' }), null);
  assert.equal(selectionFilterTermError({ property: 'FOO', operator: '=', value: 'X' }),
    'selection_filter.error.property');
  assert.equal(selectionFilterTermError({ property: 'LAYER', operator: 'LIKE', value: 'X' }),
    'selection_filter.error.operator');
  assert.equal(selectionFilterTermError({ property: 'LAYER', operator: '=', value: '' }),
    'selection_filter.error.value_required');
  assert.equal(selectionFilterTermError({ property: 'LAYER', operator: '=', value: '   ' }),
    'selection_filter.error.value_required');
  assert.equal(selectionFilterTermError({ property: 'LAYER', operator: '=', value: 'A"B' }),
    'selection_filter.error.quote');
  // `*` ignores its value like the host matcher; the grammar still needs a token.
  assert.equal(selectionFilterTermError({ property: 'TYPE', operator: '*', value: '' }), null);
  assert.equal(selectionFilterTermError({ property: 'TYPE', operator: '*', value: 'ignored' }), null);

  assert.deepEqual(selectionFilterTerm({ property: ' layer ', operator: '=', value: ' Walls 2 ' }), {
    property: 'LAYER', operator: '=', value: 'Walls 2',
  });
  assert.deepEqual(selectionFilterTerm({ property: 'TYPE', operator: '*', value: '' }), {
    property: 'TYPE', operator: '*', value: '*',
  });
  assert.equal(selectionFilterTerm({ property: 'FOO', operator: '=', value: 'X' }), null);

  assert.equal(formatSelectionFilterValue('WALLS'), 'WALLS');
  assert.equal(formatSelectionFilterValue('Walls*'), 'Walls*');
  assert.equal(formatSelectionFilterValue('Walls 2'), '"Walls 2"');
  assert.equal(formatSelectionFilterValue('A(B)'), '"A(B)"');
  assert.equal(formatSelectionFilterValue('A B(C)'), '"A B(C)"');
  assert.equal(selectionFilterTermText(WALLS), 'LAYER = WALLS');
  assert.equal(selectionFilterTermText({ property: 'LAYER', operator: '=', value: 'Walls 2' }),
    'LAYER = "Walls 2"');
});

test('list operations and selection helpers never mutate the input list', () => {
  const empty = clearSelectionFilterTerms();
  assert.deepEqual([...empty], []);
  const one = addSelectionFilterTerm(empty, WALLS);
  assert.deepEqual([...one], [WALLS]);
  const two = addSelectionFilterTerm(one, LINE);
  assert.deepEqual([...two], [WALLS, LINE]);
  assert.deepEqual([...one], [WALLS], 'add never mutates the source list');
  const replaced = substituteSelectionFilterTerm(two, 1, ARC);
  assert.deepEqual([...replaced], [WALLS, ARC]);
  assert.deepEqual([...two], [WALLS, LINE]);
  assert.equal(substituteSelectionFilterTerm(two, null, ARC), two);
  assert.equal(substituteSelectionFilterTerm(two, 5, ARC), two);
  const deleted = deleteSelectionFilterTerm(two, 0);
  assert.deepEqual([...deleted], [LINE]);
  assert.equal(deleteSelectionFilterTerm(two, null), two);
  assert.equal(deleteSelectionFilterTerm(two, -1), two);

  assert.equal(selectionFilterTermAt(two, 1), LINE);
  assert.equal(selectionFilterTermAt(two, null), null);
  assert.equal(selectionFilterTermAt(two, 2), null);
  assert.equal(selectionFilterSelection(2, 1), 1);
  assert.equal(selectionFilterSelection(2, 2), null);
  assert.equal(selectionFilterSelection(0, 0), null);
  assert.equal(selectionFilterSelectionAfterDelete(1, 1, 1), 0);
  assert.equal(selectionFilterSelectionAfterDelete(0, 0, 2), 0);
  assert.equal(selectionFilterSelectionAfterDelete(2, 0, 2), 1);
  assert.equal(selectionFilterSelectionAfterDelete(0, 0, 0), null);
  assert.equal(selectionFilterSelectionAfterDelete(null, 0, 2), null);

  assert.equal(selectionFilterLogicForCount('AND', 0), 'AND');
  assert.equal(selectionFilterLogicForCount('OR', 1), 'AND');
  assert.equal(selectionFilterLogicForCount('XOR', 2), 'XOR');
  assert.equal(selectionFilterLogicForCount('XOR', 3), 'AND');
  assert.equal(selectionFilterLogicForCount('OR', 3), 'OR');
});

test('the generated FILTER <expr> line follows the host grammar and is admitted', () => {
  assert.deepEqual(selectionFilterExpression([], 'AND'), {
    command: null, errorKey: 'selection_filter.error.empty',
  });
  // Single term is the host root-term form (no parentheses).
  assert.deepEqual(selectionFilterExpression([WALLS], 'AND'), {
    command: 'FILTER LAYER = WALLS', errorKey: null,
  });
  // A value with whitespace is double-quoted.
  assert.deepEqual(
    selectionFilterExpression([{ property: 'LAYER', operator: '=', value: 'Walls 2' }], 'AND'),
    { command: 'FILTER LAYER = "Walls 2"', errorKey: null },
  );
  // A value with parentheses is double-quoted so split_tokens keeps it whole.
  assert.deepEqual(
    selectionFilterExpression([{ property: 'TEXT', operator: '~', value: 'Detail (A)' }], 'AND'),
    { command: 'FILTER TEXT ~ "Detail (A)"', errorKey: null },
  );
  assert.deepEqual(selectionFilterExpression([WALLS, LINE], 'AND'), {
    command: 'FILTER (AND (LAYER = WALLS) (TYPE = LINE))', errorKey: null,
  });
  assert.deepEqual(selectionFilterExpression([WALLS, LINE], 'OR'), {
    command: 'FILTER (OR (LAYER = WALLS) (TYPE = LINE))', errorKey: null,
  });
  assert.deepEqual(selectionFilterExpression([LINE, ARC], 'XOR'), {
    command: 'FILTER (XOR (TYPE = LINE) (TYPE = ARC))', errorKey: null,
  });
  assert.deepEqual(selectionFilterExpression([WALLS, LINE, ARC], 'AND'), {
    command: 'FILTER (AND (LAYER = WALLS) (TYPE = LINE) (TYPE = ARC))', errorKey: null,
  });
  // XOR needs exactly two terms; NOT is not a builder logic.
  assert.deepEqual(selectionFilterExpression([WALLS], 'XOR'), {
    command: null, errorKey: 'selection_filter.error.xor_arity',
  });
  assert.deepEqual(selectionFilterExpression([WALLS, LINE, ARC], 'XOR'), {
    command: null, errorKey: 'selection_filter.error.xor_arity',
  });
  assert.deepEqual(selectionFilterExpression([WALLS, LINE], 'NOR'), {
    command: null, errorKey: 'selection_filter.error.logic',
  });
  assert.deepEqual(
    selectionFilterExpression([{ property: 'LAYER', operator: '=', value: '' }], 'AND'),
    { command: null, errorKey: 'selection_filter.error.value_required' },
  );
  // Select all emits the literal `*` value token (the host ignores it).
  const selectAll = Object.freeze({ property: 'TYPE', operator: '*', value: '*' });
  assert.deepEqual(selectionFilterExpression([selectAll, WALLS], 'AND'), {
    command: 'FILTER (AND (TYPE * *) (LAYER = WALLS))', errorKey: null,
  });

  // Every generated line passes frontend admission and reaches the router.
  for (const [terms, logic] of [
    [[WALLS], 'AND'],
    [[{ property: 'LAYER', operator: '=', value: 'Walls 2' }], 'AND'],
    [[{ property: 'TEXT', operator: '~', value: 'Detail (A)' }], 'AND'],
    [[WALLS, LINE], 'AND'],
    [[WALLS, LINE], 'OR'],
    [[LINE, ARC], 'XOR'],
    [[selectAll, WALLS], 'AND'],
  ]) {
    const { command, errorKey } = selectionFilterExpression(terms, logic);
    assert.equal(errorKey, null);
    assert.equal(ARGUMENT_COMMANDS.FILTER.parse(command.slice('FILTER '.length)), true, command);
    const admitted = admitCommandText(command, { status: LOADED });
    assert.equal(admitted.kind, 'admitted', command);
  }
});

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
  assert.ok(dialog.includes('onPointerDown={event => { if (event.target === event.currentTarget) onClose(); }}'));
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

  // Close paths remain: header ×, Cancel and the backdrop.
  assert.equal((dialog.match(/onClick=\{onClose\}/g) ?? []).length, 2, 'header close + Cancel');
  assert.ok(dialog.includes('<Button ref={cancelRef} onClick={onClose}>'));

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
  assert.equal(keys.length, 83);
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
