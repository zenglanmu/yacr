// The BIM view filters panel: pure command construction, the applied-filter
// projection comparison + component source contract.
//
// The host owns the document's view-filter list (`cad_status.viewFilters`) and
// applied set (`cad_status.activeViewFilters`) and every semantic refusal.
// These tests pin only the lines the panel emits, the name/category gate, the
// status-driven list read, the active markers and the source-level facts a UI
// edit could otherwise break.
import test from 'node:test';
import assert from 'node:assert/strict';
import {
  VIEW_FILTER_CATEGORY_MAX_CHARS,
  VIEW_FILTER_INVALID_KEY,
  VIEW_FILTER_NAME_MAX_CHARS,
  VIEW_FILTER_PARAMETER_MAX_CHARS,
  VIEW_FILTER_VALUE_MAX_CHARS,
  normalizedActiveViewFilters,
  normalizedViewFilterCategory,
  normalizedViewFilterName,
  normalizedViewFilterParameter,
  normalizedViewFilterValue,
  viewFilterAddCommand,
  viewFilterCategoryError,
  viewFilterClearCommand,
  viewFilterInputError,
  viewFilterIsActive,
  viewFilterListCommand,
  viewFilterNameCommand,
  viewFilterNameError,
} from '../src/domains/bim/view-filters-model.ts';
import { readModule } from './helpers.ts';

test('the view filters panel emits VIEWFILTER ADD <name> <category>', () => {
  assert.equal(viewFilterAddCommand('Coordination', 'Walls'), 'VIEWFILTER ADD Coordination Walls');
  // The whole trimmed name is the joined tokens before the category: inner
  // spaces stay part of it and no quotes are added around it.
  assert.equal(
    viewFilterAddCommand('Plan Level 1', 'Walls'),
    'VIEWFILTER ADD Plan Level 1 Walls',
  );
  assert.equal(
    viewFilterAddCommand('  Plan Level 1  ', '  Walls  '),
    'VIEWFILTER ADD Plan Level 1 Walls',
  );
  assert.equal(
    viewFilterAddCommand('Plan   Level 1', '*'),
    'VIEWFILTER ADD Plan   Level 1 *',
  );
  // The wildcard category is a single accepted token.
  assert.equal(viewFilterAddCommand('Coordination', '*'), 'VIEWFILTER ADD Coordination *');
  assert.equal(viewFilterAddCommand('Coordination', '  *  '), 'VIEWFILTER ADD Coordination *');
  // Input case is preserved, not normalized to a canonical spelling.
  assert.equal(viewFilterAddCommand('myFilter', 'myCategory'), 'VIEWFILTER ADD myFilter myCategory');
  assert.equal(viewFilterAddCommand('MYFILTER', 'WALLS'), 'VIEWFILTER ADD MYFILTER WALLS');
  const maxName = 'a'.repeat(VIEW_FILTER_NAME_MAX_CHARS);
  const maxCategory = 'b'.repeat(VIEW_FILTER_CATEGORY_MAX_CHARS);
  assert.equal(
    viewFilterAddCommand(maxName, maxCategory),
    `VIEWFILTER ADD ${maxName} ${maxCategory}`,
  );
});

test('the view filters panel emits VIEWFILTER APPLY|DELETE <name> and CLEAR/LIST', () => {
  assert.equal(viewFilterNameCommand('APPLY', 'Coordination'), 'VIEWFILTER APPLY Coordination');
  assert.equal(viewFilterNameCommand('DELETE', 'Coordination'), 'VIEWFILTER DELETE Coordination');
  assert.equal(
    viewFilterNameCommand('APPLY', '  Plan Level 1  '),
    'VIEWFILTER APPLY Plan Level 1',
  );
  assert.equal(
    viewFilterNameCommand('DELETE', 'Plan   Level 1'),
    'VIEWFILTER DELETE Plan   Level 1',
  );
  // Input case is preserved.
  assert.equal(viewFilterNameCommand('APPLY', 'myView'), 'VIEWFILTER APPLY myView');
  assert.equal(viewFilterNameCommand('DELETE', 'MYVIEW'), 'VIEWFILTER DELETE MYVIEW');
  const max = 'a'.repeat(VIEW_FILTER_NAME_MAX_CHARS);
  assert.equal(viewFilterNameCommand('DELETE', max), `VIEWFILTER DELETE ${max}`);
  assert.equal(viewFilterClearCommand(), 'VIEWFILTER CLEAR');
  assert.equal(viewFilterListCommand(), 'VIEWFILTER LIST');
});

test('the view filters panel adds an optional PARAM condition only when both inputs are filled', () => {
  // Both optional inputs empty (undefined, empty, or blank) keep the
  // category-only command.
  assert.equal(viewFilterAddCommand('Coordination', 'Walls'), 'VIEWFILTER ADD Coordination Walls');
  assert.equal(
    viewFilterAddCommand('Coordination', 'Walls', undefined, undefined),
    'VIEWFILTER ADD Coordination Walls',
  );
  assert.equal(
    viewFilterAddCommand('Coordination', 'Walls', '', ''),
    'VIEWFILTER ADD Coordination Walls',
  );
  assert.equal(
    viewFilterAddCommand('Coordination', 'Walls', '   ', '  '),
    'VIEWFILTER ADD Coordination Walls',
  );
  assert.equal(
    viewFilterAddCommand('  Plan Level 1  ', '  Walls  ', ' ', ''),
    'VIEWFILTER ADD Plan Level 1 Walls',
  );
  // Both inputs filled and valid add PARAM <parameter> <value>.
  assert.equal(
    viewFilterAddCommand('Coordination', 'Walls', 'Level', '1'),
    'VIEWFILTER ADD Coordination Walls PARAM Level 1',
  );
  assert.equal(
    viewFilterAddCommand('Coordination', 'Walls', '  Level  ', '  First Floor  '),
    'VIEWFILTER ADD Coordination Walls PARAM Level First Floor',
  );
  // The value keeps inner spaces and case; the parameter is one token.
  assert.equal(
    viewFilterAddCommand('Coordination', 'Walls', 'Name', 'Fire Wall   Type A'),
    'VIEWFILTER ADD Coordination Walls PARAM Name Fire Wall   Type A',
  );
  assert.equal(
    viewFilterAddCommand('myFilter', 'myCategory', 'myParam', 'myValue'),
    'VIEWFILTER ADD myFilter myCategory PARAM myParam myValue',
  );
  assert.equal(
    viewFilterAddCommand('MYFILTER', 'WALLS', 'MYPARAM', 'MYVALUE'),
    'VIEWFILTER ADD MYFILTER WALLS PARAM MYPARAM MYVALUE',
  );
  assert.equal(
    viewFilterAddCommand('Coordination', '*', 'Category', '*'),
    'VIEWFILTER ADD Coordination * PARAM Category *',
  );
  // Exactly one of the optional inputs filled yields no command.
  assert.equal(viewFilterAddCommand('Coordination', 'Walls', 'Level', undefined), null);
  assert.equal(viewFilterAddCommand('Coordination', 'Walls', 'Level', ''), null);
  assert.equal(viewFilterAddCommand('Coordination', 'Walls', 'Level', '   '), null);
  assert.equal(viewFilterAddCommand('Coordination', 'Walls', undefined, '1'), null);
  assert.equal(viewFilterAddCommand('Coordination', 'Walls', '', '1'), null);
  assert.equal(viewFilterAddCommand('Coordination', 'Walls', '   ', '1'), null);
  // Invalid parameter or value rejects the whole command.
  assert.equal(viewFilterAddCommand('Coordination', 'Walls', 'Bad Param', '1'), null);
  assert.equal(viewFilterAddCommand('Coordination', 'Walls', 'Level', 'bad\nvalue'), null);
  assert.equal(viewFilterAddCommand('Coordination', 'Walls', 'bad\u0000param', '1'), null);
  assert.equal(
    viewFilterAddCommand(
      'Coordination',
      'Walls',
      'a'.repeat(VIEW_FILTER_PARAMETER_MAX_CHARS + 1),
      '1',
    ),
    null,
  );
  assert.equal(
    viewFilterAddCommand(
      'Coordination',
      'Walls',
      'Level',
      'v'.repeat(VIEW_FILTER_VALUE_MAX_CHARS + 1),
    ),
    null,
  );
  // Maximum lengths are accepted and emitted verbatim.
  const maxParameter = 'p'.repeat(VIEW_FILTER_PARAMETER_MAX_CHARS);
  const maxValue = 'v'.repeat(VIEW_FILTER_VALUE_MAX_CHARS);
  assert.equal(
    viewFilterAddCommand('Coordination', 'Walls', maxParameter, maxValue),
    `VIEWFILTER ADD Coordination Walls PARAM ${maxParameter} ${maxValue}`,
  );
  // A valid name/category pair is still required with a PARAM condition.
  assert.equal(viewFilterAddCommand('', 'Walls', 'Level', '1'), null);
  assert.equal(viewFilterAddCommand('Coordination', 'Wa lls', 'Level', '1'), null);
});

test('filter parameters and values normalize like the host validation', () => {
  assert.equal(normalizedViewFilterParameter('  Level  '), 'Level');
  assert.equal(normalizedViewFilterParameter('Category'), 'Category');
  assert.equal(normalizedViewFilterParameter('myParam'), 'myParam');
  assert.equal(normalizedViewFilterParameter('Param-1_2'), 'Param-1_2');
  assert.equal(normalizedViewFilterParameter('*'), '*');
  assert.equal(
    normalizedViewFilterParameter('\u56fe'.repeat(VIEW_FILTER_PARAMETER_MAX_CHARS)),
    '\u56fe'.repeat(VIEW_FILTER_PARAMETER_MAX_CHARS),
  );
  assert.equal(
    normalizedViewFilterParameter('\u56fe'.repeat(VIEW_FILTER_PARAMETER_MAX_CHARS + 1)),
    null,
  );
  assert.equal(normalizedViewFilterParameter(''), null);
  assert.equal(normalizedViewFilterParameter('   '), null);
  assert.equal(normalizedViewFilterParameter('Bad Param'), null);
  assert.equal(normalizedViewFilterParameter('Bad\tParam'), null);
  assert.equal(normalizedViewFilterParameter('Bad\nParam'), null);
  assert.equal(normalizedViewFilterParameter('bad\u0000param'), null);
  assert.equal(normalizedViewFilterParameter('bad\u001fparam'), null);
  assert.equal(normalizedViewFilterParameter('bad\u007fparam'), null);
  assert.equal(normalizedViewFilterParameter('bad\u009fparam'), null);

  assert.equal(normalizedViewFilterValue('  First Floor  '), 'First Floor');
  assert.equal(normalizedViewFilterValue('1'), '1');
  assert.equal(normalizedViewFilterValue('*'), '*');
  assert.equal(normalizedViewFilterValue('myValue'), 'myValue');
  assert.equal(normalizedViewFilterValue('Fire   Wall  Type A'), 'Fire   Wall  Type A');
  assert.equal(
    normalizedViewFilterValue('\u56fe'.repeat(VIEW_FILTER_VALUE_MAX_CHARS)),
    '\u56fe'.repeat(VIEW_FILTER_VALUE_MAX_CHARS),
  );
  assert.equal(
    normalizedViewFilterValue('\u56fe'.repeat(VIEW_FILTER_VALUE_MAX_CHARS + 1)),
    null,
  );
  assert.equal(normalizedViewFilterValue(''), null);
  assert.equal(normalizedViewFilterValue('   '), null);
  assert.equal(normalizedViewFilterValue('bad\nvalue'), null);
  assert.equal(normalizedViewFilterValue('bad\tvalue'), null);
  assert.equal(normalizedViewFilterValue('bad\u0000value'), null);
  assert.equal(normalizedViewFilterValue('bad\u001fvalue'), null);
  assert.equal(normalizedViewFilterValue('bad\u007fvalue'), null);
  assert.equal(normalizedViewFilterValue('bad\u009fvalue'), null);
  assert.equal(VIEW_FILTER_PARAMETER_MAX_CHARS, 64);
  assert.equal(VIEW_FILTER_VALUE_MAX_CHARS, 128);
});

test('invalid filter names and categories yield no command for every action', () => {
  const badNames = [
    '',
    '   ',
    '\t\n',
    'a'.repeat(VIEW_FILTER_NAME_MAX_CHARS + 1),
    'bad\nname',
    'bad\tname',
    'bad\u0000name',
    'bad\u0001name',
    'bad\u001fname',
    'bad\u007fname',
    'bad\u0080name',
    'bad\u009fname',
  ];
  for (const name of badNames) {
    for (const action of ['APPLY', 'DELETE']) {
      assert.equal(
        viewFilterNameCommand(action, name),
        null,
        `${action}: ${JSON.stringify(name)}`,
      );
    }
    assert.equal(viewFilterAddCommand(name, 'Walls'), null, JSON.stringify(name));
    assert.equal(normalizedViewFilterName(name), null, JSON.stringify(name));
  }
  const badCategories = [
    '',
    '   ',
    '\t\n',
    'b'.repeat(VIEW_FILTER_CATEGORY_MAX_CHARS + 1),
    'Wa lls',
    'Wa   lls',
    'Wa\u00a0lls',
    'bad\ncategory',
    'bad\tcategory',
    'bad\u0000category',
    'bad\u0001category',
    'bad\u001fcategory',
    'bad\u007fcategory',
    'bad\u0080category',
    'bad\u009fcategory',
  ];
  for (const category of badCategories) {
    assert.equal(
      viewFilterAddCommand('Coordination', category),
      null,
      JSON.stringify(category),
    );
    assert.equal(normalizedViewFilterCategory(category), null, JSON.stringify(category));
  }
  // Only APPLY and DELETE are accepted name actions; ADD has its own builder.
  assert.equal(viewFilterNameCommand('ADD', 'Coordination'), null);
  assert.equal(viewFilterNameCommand('SAVE', 'Coordination'), null);
  assert.equal(viewFilterNameCommand('LIST', 'Coordination'), null);
});

test('filter names and categories normalize like the host validation', () => {
  assert.equal(normalizedViewFilterName('  Plan Level 1  '), 'Plan Level 1');
  assert.equal(normalizedViewFilterName('Plan   Level 1'), 'Plan   Level 1');
  assert.equal(normalizedViewFilterName('As-Built'), 'As-Built');
  assert.equal(
    normalizedViewFilterName('\u56fe'.repeat(VIEW_FILTER_NAME_MAX_CHARS)),
    '\u56fe'.repeat(VIEW_FILTER_NAME_MAX_CHARS),
  );
  assert.equal(
    normalizedViewFilterName('\u56fe'.repeat(VIEW_FILTER_NAME_MAX_CHARS + 1)),
    null,
  );
  assert.equal(
    normalizedViewFilterName('\u{1F600}'.repeat(VIEW_FILTER_NAME_MAX_CHARS)),
    '\u{1F600}'.repeat(VIEW_FILTER_NAME_MAX_CHARS),
  );
  assert.equal(
    normalizedViewFilterName('\u{1F600}'.repeat(VIEW_FILTER_NAME_MAX_CHARS + 1)),
    null,
  );
  assert.equal(normalizedViewFilterName('Plan\tLevel\n1'), null);

  assert.equal(normalizedViewFilterCategory('  Walls  '), 'Walls');
  assert.equal(normalizedViewFilterCategory('*'), '*');
  assert.equal(normalizedViewFilterCategory('myCategory'), 'myCategory');
  assert.equal(
    normalizedViewFilterCategory('\u56fe'.repeat(VIEW_FILTER_CATEGORY_MAX_CHARS)),
    '\u56fe'.repeat(VIEW_FILTER_CATEGORY_MAX_CHARS),
  );
  assert.equal(
    normalizedViewFilterCategory('\u56fe'.repeat(VIEW_FILTER_CATEGORY_MAX_CHARS + 1)),
    null,
  );
  assert.equal(normalizedViewFilterCategory('Wa lls'), null);
  assert.equal(VIEW_FILTER_NAME_MAX_CHARS, 64);
  assert.equal(VIEW_FILTER_CATEGORY_MAX_CHARS, 64);
});

test('the applied view filter projection keeps valid names in host order', () => {
  // Missing, null, non-array and empty projections read as nothing applied.
  assert.deepEqual(normalizedActiveViewFilters(undefined), []);
  assert.deepEqual(normalizedActiveViewFilters(null), []);
  assert.deepEqual(normalizedActiveViewFilters('Alpha'), []);
  assert.deepEqual(normalizedActiveViewFilters(42), []);
  assert.deepEqual(normalizedActiveViewFilters({ Alpha: true }), []);
  assert.deepEqual(normalizedActiveViewFilters([]), []);
  // Host order is preserved and entries normalize like stored names.
  assert.deepEqual(normalizedActiveViewFilters(['Alpha', 'Zeta']), ['Alpha', 'Zeta']);
  assert.deepEqual(
    normalizedActiveViewFilters(['  Alpha  ', ' Plan Level 1 ']),
    ['Alpha', 'Plan Level 1'],
  );
  // Duplicates keep their first occurrence; letter case stays distinct.
  assert.deepEqual(
    normalizedActiveViewFilters(['Alpha', ' Zeta ', 'Alpha', 'zeta', 'Zeta']),
    ['Alpha', 'Zeta', 'zeta'],
  );
  // Non-strings, blanks and unusable names are ignored, never coerced.
  const tooLong = 'a'.repeat(VIEW_FILTER_NAME_MAX_CHARS + 1);
  assert.deepEqual(
    normalizedActiveViewFilters([
      'Alpha',
      7,
      null,
      '',
      '   ',
      'bad\nname',
      'bad\u0000name',
      tooLong,
      'Zeta',
    ]),
    ['Alpha', 'Zeta'],
  );
  // The input array is not mutated and a fresh array is returned.
  const input = ['Alpha', 'Alpha', 3 as unknown];
  const snapshot = [...input];
  const normalized = normalizedActiveViewFilters(input);
  assert.deepEqual(normalized, ['Alpha']);
  assert.deepEqual(input, snapshot);
  assert.notEqual(normalized, input);
});

test('viewFilterIsActive compares stored names exactly against the applied list', () => {
  const active = normalizedActiveViewFilters(['Alpha', 'Plan Level 1']);
  assert.equal(viewFilterIsActive('Alpha', active), true);
  assert.equal(viewFilterIsActive('Plan Level 1', active), true);
  // No trimming or case folding on either side.
  assert.equal(viewFilterIsActive('alpha', active), false);
  assert.equal(viewFilterIsActive(' Alpha ', active), false);
  assert.equal(viewFilterIsActive(' Plan Level 1', active), false);
  assert.equal(viewFilterIsActive('Beta', active), false);
  // Nothing applied: empty list or missing/non-array projection.
  assert.equal(viewFilterIsActive('Alpha', []), false);
  assert.equal(viewFilterIsActive('Alpha', undefined), false);
  assert.equal(viewFilterIsActive('Alpha', null), false);
  assert.equal(viewFilterIsActive('Alpha', 'Alpha' as unknown as readonly string[]), false);
  // A hand-built list is compared verbatim; this helper never re-normalizes.
  assert.equal(viewFilterIsActive(' Alpha ', [' Alpha ']), true);
  assert.equal(viewFilterIsActive('Alpha', [' Alpha ']), false);
});

test('the invalid key is the panel gate', () => {
  assert.equal(viewFilterNameError('Plan Level 1'), null);
  assert.equal(viewFilterNameError('  Plan Level 1  '), null);
  assert.equal(viewFilterNameError(''), VIEW_FILTER_INVALID_KEY);
  assert.equal(viewFilterNameError('   '), VIEW_FILTER_INVALID_KEY);
  assert.equal(viewFilterNameError('bad\nname'), VIEW_FILTER_INVALID_KEY);
  assert.equal(
    viewFilterNameError('a'.repeat(VIEW_FILTER_NAME_MAX_CHARS + 1)),
    VIEW_FILTER_INVALID_KEY,
  );
  assert.equal(viewFilterCategoryError('*'), null);
  assert.equal(viewFilterCategoryError('Walls'), null);
  assert.equal(viewFilterCategoryError(''), VIEW_FILTER_INVALID_KEY);
  assert.equal(viewFilterCategoryError('Wa lls'), VIEW_FILTER_INVALID_KEY);
  assert.equal(viewFilterCategoryError('b'.repeat(VIEW_FILTER_CATEGORY_MAX_CHARS + 1)), VIEW_FILTER_INVALID_KEY);
  assert.equal(viewFilterInputError('Plan Level 1', 'Walls'), null);
  assert.equal(viewFilterInputError('Plan Level 1', '*'), null);
  assert.equal(viewFilterInputError('', 'Walls'), VIEW_FILTER_INVALID_KEY);
  assert.equal(viewFilterInputError('Plan Level 1', ''), VIEW_FILTER_INVALID_KEY);
  assert.equal(viewFilterInputError('', 'Wa lls'), VIEW_FILTER_INVALID_KEY);
  // The optional parameter/value pair gates the ADD action: blank is fine,
  // half-filled or invalid shows the same invalid key.
  assert.equal(viewFilterInputError('Plan Level 1', 'Walls', '', ''), null);
  assert.equal(viewFilterInputError('Plan Level 1', 'Walls', '  ', '  '), null);
  assert.equal(viewFilterInputError('Plan Level 1', 'Walls', 'Level', '1'), null);
  assert.equal(viewFilterInputError('Plan Level 1', 'Walls', 'Level', 'First Floor'), null);
  assert.equal(viewFilterInputError('Plan Level 1', 'Walls', 'Level', ''), VIEW_FILTER_INVALID_KEY);
  assert.equal(viewFilterInputError('Plan Level 1', 'Walls', '', '1'), VIEW_FILTER_INVALID_KEY);
  assert.equal(
    viewFilterInputError('Plan Level 1', 'Walls', 'Bad Param', '1'),
    VIEW_FILTER_INVALID_KEY,
  );
  assert.equal(
    viewFilterInputError('Plan Level 1', 'Walls', 'Level', 'bad\nvalue'),
    VIEW_FILTER_INVALID_KEY,
  );
  assert.equal(VIEW_FILTER_INVALID_KEY, 'bim.viewfilters.invalid');
});

test('the panel dispatches all four commands through useShell with disabled gates', async () => {
  const source = await readModule('domains/bim/BimViewFilters.tsx');
  assert.match(source, /export function BimViewFiltersBody\(\)/);
  assert.match(source, /useI18n\(\)/);
  assert.match(source, /useShell\(\)/);
  // Exactly four command dispatches: add, apply, delete, clear.
  assert.equal((source.match(/shell\.runCommand\(/g) ?? []).length, 4);
  assert.match(source, /viewFilterAddCommand\(name, category, parameter, value\)/);
  assert.match(source, /viewFilterNameCommand\('APPLY', name\)/);
  assert.match(source, /viewFilterNameCommand\('DELETE', name\)/);
  assert.match(source, /viewFilterClearCommand\(\)/);
  assert.match(source, /shell\.runCommand\(addCommand\)/);
  assert.match(source, /shell\.runCommand\(applyCommand\)/);
  assert.match(source, /shell\.runCommand\(deleteCommand\)/);
  assert.match(source, /shell\.runCommand\(clearCommand\)/);
  // ADD needs both fields; APPLY/DELETE need the name; every command also
  // needs an open, loaded document (CLEAR alone has no typed gate).
  assert.match(source, /disabled=\{!hasDocument \|\| addCommand === null\}/);
  assert.match(source, /disabled=\{!hasDocument \|\| applyCommand === null\}/);
  assert.match(source, /disabled=\{!hasDocument \|\| deleteCommand === null\}/);
  assert.match(source, /disabled=\{!hasDocument\}/);
  assert.equal((source.match(/\bdisabled=/g) ?? []).length, 4);
});

test('the panel reads the status filter list and fills the name field from a row', async () => {
  const source = await readModule('domains/bim/BimViewFilters.tsx');
  assert.equal((source.match(/type="text"/g) ?? []).length, 4);
  assert.match(source, /value=\{name\}/);
  assert.match(source, /value=\{category\}/);
  assert.match(source, /value=\{parameter\}/);
  assert.match(source, /value=\{value\}/);
  assert.match(source, /setName\(event\.currentTarget\.value\)/);
  assert.match(source, /setCategory\(event\.currentTarget\.value\)/);
  assert.match(source, /setParameter\(event\.currentTarget\.value\)/);
  assert.match(source, /setValue\(event\.currentTarget\.value\)/);
  assert.match(source, /className="bim-viewfilters__parameter"/);
  assert.match(source, /className="bim-viewfilters__value"/);
  assert.match(source, /aria-label=\{t\('bim\.viewfilters\.parameter'\)\}/);
  assert.match(source, /aria-label=\{t\('bim\.viewfilters\.value'\)\}/);
  assert.match(source, /placeholder="\*"/);
  // The list comes from the host status and is treated as absent/empty when
  // the projection is missing.
  assert.match(source, /shell\.status\?\.viewFilters/);
  assert.match(source, /Array\.isArray\(/);
  assert.match(source, /setName\(filter\)/);
  assert.match(source, /aria-pressed=\{normalizedName === filter\}/);
  assert.match(source, /filters\.length === 0/);
  assert.match(source, /t\('bim\.viewfilters\.empty'\)/);
  // No document / loading are distinct from the empty list and reuse existing
  // shared copy; no new i18n key is added.
  assert.match(source, /const loading = shell\.status\?\.loading === true;/);
  assert.match(source, /const hasDocument = typeof shell\.status\?\.documentLabel === 'string'/);
  assert.match(source, /const blockedKey = loading \? 'field\.loading' : 'bim\.dock\.browser\.no_document';/);
  assert.match(source, /t\(blockedKey\)/);
});

test('the panel marks host-applied filters without disturbing the name selection', async () => {
  const source = await readModule('domains/bim/BimViewFilters.tsx');
  // Applied filters are a read-only host projection normalized through the
  // pure model; the panel keeps no local applied state.
  assert.match(source, /shell\.status\?\.activeViewFilters/);
  assert.match(source, /normalizedActiveViewFilters\(shell\.status\?\.activeViewFilters\)/);
  assert.match(source, /const applied = viewFilterIsActive\(filter, activeFilters\);/);
  // An applied row carries the item class, a data hook and an aria-current
  // marker in addition to (never instead of) the aria-pressed selection.
  assert.match(
    source,
    /applied \? 'bim-viewfilters__item is-active' : 'bim-viewfilters__item'/,
  );
  assert.match(source, /data-applied=\{applied \? 'true' : undefined\}/);
  assert.match(source, /aria-current=\{applied \? 'true' : undefined\}/);
  assert.match(source, /aria-pressed=\{normalizedName === filter\}/);
  assert.equal((source.match(/useState\(/g) ?? []).length, 4);
  assert.doesNotMatch(source, /setActiveFilters|setApplied/);
});

test('the component and model use the eleven panel i18n keys', async () => {
  const source = await readModule('domains/bim/BimViewFilters.tsx');
  const model = await readModule('domains/bim/view-filters-model.ts');
  const keys = [
    'bim.viewfilters.hint',
    'bim.viewfilters.name',
    'bim.viewfilters.category',
    'bim.viewfilters.parameter',
    'bim.viewfilters.value',
    'bim.viewfilters.add',
    'bim.viewfilters.apply',
    'bim.viewfilters.delete',
    'bim.viewfilters.clear',
    'bim.viewfilters.empty',
    'bim.viewfilters.invalid',
  ];
  for (const key of keys.slice(0, 10)) {
    assert.ok(source.includes(`'${key}'`), `component missing i18n key ${key}`);
  }
  assert.ok(model.includes("'bim.viewfilters.invalid'"));
  assert.match(source, /role="alert"/);
  assert.match(source, /\{t\(error\)\}/);
});

test('the panel adds no i18n key for the applied marker', async () => {
  const source = await readModule('domains/bim/BimViewFilters.tsx');
  const known = new Set([
    'bim.viewfilters.hint',
    'bim.viewfilters.name',
    'bim.viewfilters.category',
    'bim.viewfilters.parameter',
    'bim.viewfilters.value',
    'bim.viewfilters.add',
    'bim.viewfilters.apply',
    'bim.viewfilters.delete',
    'bim.viewfilters.clear',
    'bim.viewfilters.empty',
    'bim.viewfilters.invalid',
  ]);
  const literalKeys = [...source.matchAll(/t\('([^']+)'\)/g)].map(match => match[1]);
  assert.ok(literalKeys.length > 0);
  for (const key of literalKeys) {
    assert.ok(known.has(key), `unexpected i18n key ${key}`);
  }
  // The applied marker is text-free: no visible label and no new key.
  assert.ok(source.includes("'bim.viewfilters.apply'"));
});

test('the panel has no hard-coded copy, product name, I/O or status writes', async () => {
  const source = await readModule('domains/bim/BimViewFilters.tsx');
  const model = await readModule('domains/bim/view-filters-model.ts');
  for (const text of [source, model]) {
    assert.doesNotMatch(text, /[\u4e00-\u9fff]/);
    assert.doesNotMatch(text, /revit|autocad|yacr|solidworks|archicad/i);
    assert.doesNotMatch(text, /\bfetch\s*\(|\binvoke\s*\(|XMLHttpRequest|localStorage|sessionStorage/);
    assert.doesNotMatch(text, /@tauri-apps/);
  }
  // The component only reads the status projection; it never writes it and
  // keeps no optimistic local list/filter store.
  assert.match(source, /shell\.status\?\.viewFilters/);
  assert.doesNotMatch(source, /shell\.status\s*=(?!=)/);
  assert.doesNotMatch(source, /shell\.status\.\w+\s*=(?!=)/);
  assert.doesNotMatch(source, /shell\.status\s*\[[^\]]*\]\s*=(?!=)/);
  assert.doesNotMatch(source, /setFilters|useEffect/);
  assert.equal((source.match(/useState\(/g) ?? []).length, 4);
  // The model is pure: no imports, no I/O, no store.
  assert.doesNotMatch(model, /from ['"]|require\s*\(/);
  assert.doesNotMatch(model, /readFile|writeFile|node:fs/);
  assert.doesNotMatch(source, /readFile|writeFile|node:fs/);
});

test('the view filters stylesheet targets only the panel root', async () => {
  const css = await readModule('domains/bim/view-filters.css');
  assert.match(css, /\.bim-viewfilters\b/);
  assert.match(css, /\.bim-viewfilters__name\b/);
  assert.match(css, /\.bim-viewfilters__category\b/);
  assert.match(css, /\.bim-viewfilters__parameter\b/);
  assert.match(css, /\.bim-viewfilters__value\b/);
  assert.match(css, /\.bim-viewfilters__params\b/);
  assert.match(css, /\.bim-viewfilters__list\b/);
  assert.match(css, /\.bim-viewfilters__pick\b/);
  // Applied rows have an item-level style distinct from the pressed
  // selection; both can appear on the same row.
  assert.match(css, /\.bim-viewfilters__item\.is-active\b/);
  assert.match(css, /\.bim-viewfilters__item\.is-active\s+\.bim-viewfilters__pick::before/);
  assert.match(css, /\.bim-viewfilters__pick\[aria-pressed="true"\]/);
  const body = css.replace(/\/\*[\s\S]*?\*\//g, '');
  for (const chunk of body.split('}')) {
    const selector = chunk.split('{')[0].trim();
    if (selector === '') continue;
    for (const part of selector.split(',')) {
      assert.ok(
        part.trim().startsWith('.bim-viewfilters'),
        `unscoped selector: ${part.trim()}`,
      );
    }
  }
});
