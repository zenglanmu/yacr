// Split out of `object-selection-filters.test.ts` (piece 2) to keep both files within the 500-line gate.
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
export { ARC, CJK, LINE, LOADED, WALLS, en, zh };
