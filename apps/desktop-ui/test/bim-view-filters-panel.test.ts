// The BIM view filters panel: pure command construction + component source
// contract.
//
// The host owns the document's view-filter list (`cad_status.viewFilters`) and
// every semantic refusal. These tests pin only the lines the panel emits, the
// name/category gate, the status-driven list read and the source-level facts a
// UI edit could otherwise break.
import test from 'node:test';
import assert from 'node:assert/strict';
import {
  VIEW_FILTER_CATEGORY_MAX_CHARS,
  VIEW_FILTER_INVALID_KEY,
  VIEW_FILTER_NAME_MAX_CHARS,
  normalizedViewFilterCategory,
  normalizedViewFilterName,
  viewFilterAddCommand,
  viewFilterCategoryError,
  viewFilterClearCommand,
  viewFilterInputError,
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
  assert.equal(VIEW_FILTER_INVALID_KEY, 'bim.viewfilters.invalid');
});

test('the panel dispatches all four commands through useShell with disabled gates', async () => {
  const source = await readModule('domains/bim/BimViewFilters.tsx');
  assert.match(source, /export function BimViewFiltersBody\(\)/);
  assert.match(source, /useI18n\(\)/);
  assert.match(source, /useShell\(\)/);
  // Exactly four command dispatches: add, apply, delete, clear.
  assert.equal((source.match(/shell\.runCommand\(/g) ?? []).length, 4);
  assert.match(source, /viewFilterAddCommand\(name, category\)/);
  assert.match(source, /viewFilterNameCommand\('APPLY', name\)/);
  assert.match(source, /viewFilterNameCommand\('DELETE', name\)/);
  assert.match(source, /viewFilterClearCommand\(\)/);
  assert.match(source, /shell\.runCommand\(addCommand\)/);
  assert.match(source, /shell\.runCommand\(applyCommand\)/);
  assert.match(source, /shell\.runCommand\(deleteCommand\)/);
  assert.match(source, /shell\.runCommand\(clearCommand\)/);
  // ADD needs both fields; APPLY/DELETE need the name; CLEAR is always live.
  assert.match(source, /disabled=\{addCommand === null\}/);
  assert.match(source, /disabled=\{applyCommand === null\}/);
  assert.match(source, /disabled=\{deleteCommand === null\}/);
  assert.equal((source.match(/\bdisabled=/g) ?? []).length, 3);
});

test('the panel reads the status filter list and fills the name field from a row', async () => {
  const source = await readModule('domains/bim/BimViewFilters.tsx');
  assert.equal((source.match(/type="text"/g) ?? []).length, 2);
  assert.match(source, /value=\{name\}/);
  assert.match(source, /value=\{category\}/);
  assert.match(source, /setName\(event\.currentTarget\.value\)/);
  assert.match(source, /setCategory\(event\.currentTarget\.value\)/);
  assert.match(source, /placeholder="\*"/);
  // The list comes from the host status and is treated as absent/empty when
  // the projection is missing.
  assert.match(source, /shell\.status\?\.viewFilters/);
  assert.match(source, /Array\.isArray\(/);
  assert.match(source, /setName\(filter\)/);
  assert.match(source, /aria-pressed=\{normalizedName === filter\}/);
  assert.match(source, /filters\.length === 0/);
  assert.match(source, /t\('bim\.viewfilters\.empty'\)/);
});

test('the component and model use the nine panel i18n keys', async () => {
  const source = await readModule('domains/bim/BimViewFilters.tsx');
  const model = await readModule('domains/bim/view-filters-model.ts');
  const keys = [
    'bim.viewfilters.hint',
    'bim.viewfilters.name',
    'bim.viewfilters.category',
    'bim.viewfilters.add',
    'bim.viewfilters.apply',
    'bim.viewfilters.delete',
    'bim.viewfilters.clear',
    'bim.viewfilters.empty',
    'bim.viewfilters.invalid',
  ];
  for (const key of keys.slice(0, 8)) {
    assert.ok(source.includes(`'${key}'`), `component missing i18n key ${key}`);
  }
  assert.ok(model.includes("'bim.viewfilters.invalid'"));
  assert.match(source, /role="alert"/);
  assert.match(source, /\{t\(error\)\}/);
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
  assert.equal((source.match(/useState\(/g) ?? []).length, 2);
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
  assert.match(css, /\.bim-viewfilters__list\b/);
  assert.match(css, /\.bim-viewfilters__pick\b/);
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
