// The BIM global parameters panel: pure validation/command construction +
// component source contract.
//
// The host owns global-parameter storage and every semantic refusal. These
// tests pin only the command lines the panel emits, the identifier/formula
// gates, the status list read and the source-level facts a UI edit could
// otherwise break.
import test from 'node:test';
import assert from 'node:assert/strict';
import {
  GLOBAL_PARAMS_INVALID_KEY,
  GLOBAL_PARAM_FORMULA_MAX_CHARS,
  GLOBAL_PARAM_NAME_MAX_CHARS,
  globalParamCommand,
  globalParamEntryName,
  globalParamFormulaError,
  globalParamInputError,
  globalParamNameError,
  normalizedGlobalParamFormula,
  normalizedGlobalParamName,
} from '../src/domains/bim/global-parameters-model.ts';
import { readModule } from './helpers.ts';

test('parameter names are identifiers of 1..=64 characters', () => {
  assert.equal(GLOBAL_PARAM_NAME_MAX_CHARS, 64);
  assert.equal(normalizedGlobalParamName('Width'), 'Width');
  assert.equal(normalizedGlobalParamName('  Width  '), 'Width');
  assert.equal(normalizedGlobalParamName('_x1'), '_x1');
  assert.equal(normalizedGlobalParamName('_'), '_');
  assert.equal(normalizedGlobalParamName('A1_b'), 'A1_b');
  // Input case is preserved, not normalized to a canonical spelling.
  assert.equal(normalizedGlobalParamName('width'), 'width');
  assert.equal(
    normalizedGlobalParamName('A'.repeat(GLOBAL_PARAM_NAME_MAX_CHARS)),
    'A'.repeat(GLOBAL_PARAM_NAME_MAX_CHARS),
  );
  const bad = [
    '',
    '   ',
    '\t\n',
    '1abc',
    'a-b',
    'a b',
    'a.b',
    'a$b',
    'a/b',
    'a=b',
    'a+b',
    '\u56fe',
    'a\u00e9',
    'A'.repeat(GLOBAL_PARAM_NAME_MAX_CHARS + 1),
    'bad\nname',
    'bad\tname',
    'bad\u0000name',
    'bad\u0001name',
    'bad\u001fname',
    'bad\u007fname',
    'bad\u0080name',
    'bad\u009fname',
  ];
  for (const name of bad) {
    assert.equal(normalizedGlobalParamName(name), null, JSON.stringify(name));
  }
});

test('formulas trim, keep inner spaces and cap at 256 chars', () => {
  assert.equal(GLOBAL_PARAM_FORMULA_MAX_CHARS, 256);
  assert.equal(normalizedGlobalParamFormula('12.5'), '12.5');
  assert.equal(normalizedGlobalParamFormula('  Width * 2  '), 'Width * 2');
  // Inner spaces are kept verbatim; the host joins the remainder tokens.
  assert.equal(normalizedGlobalParamFormula('a   +   b'), 'a   +   b');
  assert.equal(normalizedGlobalParamFormula('if(Width > 10, 1, 0)'), 'if(Width > 10, 1, 0)');
  // Inner spaces are kept, references survive verbatim.
  assert.equal(normalizedGlobalParamFormula('Width * Height + 1'), 'Width * Height + 1');
  assert.equal(
    normalizedGlobalParamFormula('x'.repeat(GLOBAL_PARAM_FORMULA_MAX_CHARS)),
    'x'.repeat(GLOBAL_PARAM_FORMULA_MAX_CHARS),
  );
  // Length is counted in characters, not UTF-16 code units.
  assert.equal(
    normalizedGlobalParamFormula('\u56fe'.repeat(GLOBAL_PARAM_FORMULA_MAX_CHARS)),
    '\u56fe'.repeat(GLOBAL_PARAM_FORMULA_MAX_CHARS),
  );
  const bad = [
    '',
    '   ',
    '\t\n',
    'x'.repeat(GLOBAL_PARAM_FORMULA_MAX_CHARS + 1),
    '\u56fe'.repeat(GLOBAL_PARAM_FORMULA_MAX_CHARS + 1),
    'bad\nformula',
    'bad\tformula',
    'bad\rformula',
    'bad\u0000formula',
    'bad\u0001formula',
    'bad\u001fformula',
    'bad\u007fformula',
    'bad\u0080formula',
    'bad\u009fformula',
  ];
  for (const formula of bad) {
    assert.equal(normalizedGlobalParamFormula(formula), null, JSON.stringify(formula));
  }
});

test('GLOBALPARAM ADD/SET <name> <formula...> joins the remainder tokens', () => {
  assert.equal(globalParamCommand('ADD', 'Width', '12.5'), 'GLOBALPARAM ADD Width 12.5');
  assert.equal(
    globalParamCommand('ADD', '  Width ', '  a + b  '),
    'GLOBALPARAM ADD Width a + b',
  );
  assert.equal(
    globalParamCommand('ADD', 'Area', 'Width * Height'),
    'GLOBALPARAM ADD Area Width * Height',
  );
  // Inner spaces stay part of the formula argument (no quoting added).
  assert.equal(
    globalParamCommand('ADD', 'Total', 'Width   +   Height'),
    'GLOBALPARAM ADD Total Width   +   Height',
  );
  assert.equal(globalParamCommand('SET', 'Width', '12.5'), 'GLOBALPARAM SET Width 12.5');
  assert.equal(
    globalParamCommand('SET', '  Area  ', '  Width * Height  '),
    'GLOBALPARAM SET Area Width * Height',
  );
  assert.equal(
    globalParamCommand('ADD', 'X', 'x'.repeat(GLOBAL_PARAM_FORMULA_MAX_CHARS)),
    `GLOBALPARAM ADD X ${'x'.repeat(GLOBAL_PARAM_FORMULA_MAX_CHARS)}`,
  );
  // Invalid name or formula yields no command.
  for (const name of ['', '   ', '1bad', 'bad-name', 'bad name', 'A'.repeat(65)]) {
    assert.equal(globalParamCommand('ADD', name, '12.5'), null, JSON.stringify(name));
    assert.equal(globalParamCommand('SET', name, '12.5'), null, JSON.stringify(name));
  }
  for (const formula of ['', '   ', 'x'.repeat(257), 'bad\nformula', 'bad\tformula', 'bad\u0000']) {
    assert.equal(globalParamCommand('ADD', 'Width', formula), null, JSON.stringify(formula));
    assert.equal(globalParamCommand('SET', 'Width', formula), null, JSON.stringify(formula));
  }
});

test('GLOBALPARAM DELETE <name> gates on the name alone', () => {
  assert.equal(globalParamCommand('DELETE', 'Width'), 'GLOBALPARAM DELETE Width');
  assert.equal(globalParamCommand('DELETE', '  Width  '), 'GLOBALPARAM DELETE Width');
  // The formula is ignored for DELETE.
  assert.equal(globalParamCommand('DELETE', 'Width', '12.5'), 'GLOBALPARAM DELETE Width');
  assert.equal(globalParamCommand('DELETE', 'Width', 'not\nvalid'), 'GLOBALPARAM DELETE Width');
  for (const name of ['', '   ', '1bad', 'bad-name', 'bad name', 'A'.repeat(65)]) {
    assert.equal(globalParamCommand('DELETE', name), null, JSON.stringify(name));
  }
  // Unknown actions yield no command.
  assert.equal(globalParamCommand('LIST', 'Width'), null);
  assert.equal(globalParamCommand('ADD ', 'Width', '1'), null);
});

test('the invalid key is the panel gate for name, formula and both', () => {
  assert.equal(GLOBAL_PARAMS_INVALID_KEY, 'bim.globalparams.invalid');
  assert.equal(globalParamNameError('Width'), null);
  assert.equal(globalParamNameError(''), GLOBAL_PARAMS_INVALID_KEY);
  assert.equal(globalParamNameError('1bad'), GLOBAL_PARAMS_INVALID_KEY);
  assert.equal(globalParamFormulaError('Width * 2'), null);
  assert.equal(globalParamFormulaError(''), GLOBAL_PARAMS_INVALID_KEY);
  assert.equal(globalParamFormulaError('bad\nformula'), GLOBAL_PARAMS_INVALID_KEY);
  assert.equal(globalParamInputError('Width', '12.5'), null);
  assert.equal(globalParamInputError('', '12.5'), GLOBAL_PARAMS_INVALID_KEY);
  assert.equal(globalParamInputError('Width', ''), GLOBAL_PARAMS_INVALID_KEY);
  assert.equal(globalParamInputError('1bad', 'bad\nformula'), GLOBAL_PARAMS_INVALID_KEY);
});

test('list entries yield the name before = for pick-to-fill', () => {
  assert.equal(globalParamEntryName('Width = 12.5'), 'Width');
  assert.equal(globalParamEntryName('  Width  = 12.5'), 'Width');
  assert.equal(globalParamEntryName('Width=12.5'), 'Width');
  assert.equal(globalParamEntryName('Area = Width * Height'), 'Area');
  // Only the first = separates the name.
  assert.equal(globalParamEntryName('Flag = 1 == 1'), 'Flag');
  // Without = the whole trimmed entry is read as a name.
  assert.equal(globalParamEntryName('Width'), 'Width');
  // Unusable extracted names yield no pick.
  for (const entry of ['', '   ', ' = 12.5', 'bad-name = 12.5', '1bad = 2', 'a b = 3']) {
    assert.equal(globalParamEntryName(entry), null, JSON.stringify(entry));
  }
});

test('the panel dispatches three commands through useShell', async () => {
  const source = await readModule('domains/bim/BimGlobalParameters.tsx');
  assert.match(source, /export function BimGlobalParametersBody\(\)/);
  assert.match(source, /useI18n\(\)/);
  assert.match(source, /useShell\(\)/);
  // Exactly three dispatches: add, set and delete.
  assert.equal((source.match(/shell\.runCommand\(/g) ?? []).length, 3);
  assert.match(source, /globalParamCommand\('ADD',\s*name,\s*formula\)/);
  assert.match(source, /globalParamCommand\('SET',\s*name,\s*formula\)/);
  assert.match(source, /globalParamCommand\('DELETE',\s*name\)/);
  assert.match(source, /if \(addCommand !== null\) shell\.runCommand\(addCommand\)/);
  assert.match(source, /if \(setCommand !== null\) shell\.runCommand\(setCommand\)/);
  assert.match(source, /if \(deleteCommand !== null\) shell\.runCommand\(deleteCommand\)/);
});

test('the panel has name and formula fields and three gated action buttons', async () => {
  const source = await readModule('domains/bim/BimGlobalParameters.tsx');
  // Two text fields: name and formula.
  assert.equal((source.match(/type="text"/g) ?? []).length, 2);
  assert.match(source, /value=\{name\}/);
  assert.match(source, /setName\(event\.currentTarget\.value\)/);
  assert.match(source, /value=\{formula\}/);
  assert.match(source, /setFormula\(event\.currentTarget\.value\)/);
  assert.match(source, /t\('bim\.globalparams\.name'\)/);
  assert.match(source, /t\('bim\.globalparams\.formula'\)/);
  // Four literal buttons: the list-row pick plus add/set/delete.
  assert.equal((source.match(/<button\b/g) ?? []).length, 4);
  assert.match(source, /className="bim-globalparams__pick"/);
  assert.match(source, /className="concept-panel__action bim-globalparams__add"/);
  assert.match(source, /className="concept-panel__action bim-globalparams__set"/);
  assert.match(source, /className="concept-panel__action bim-globalparams__delete"/);
  // Each action button is disabled until its command is constructible.
  assert.equal((source.match(/\bdisabled=/g) ?? []).length, 3);
  assert.match(source, /disabled=\{addCommand === null\}/);
  assert.match(source, /disabled=\{setCommand === null\}/);
  assert.match(source, /disabled=\{deleteCommand === null\}/);
  assert.match(source, /t\('bim\.globalparams\.add'\)/);
  assert.match(source, /t\('bim\.globalparams\.set'\)/);
  assert.match(source, /t\('bim\.globalparams\.delete'\)/);
});

test('the panel reads the host list, fills the name and never writes status', async () => {
  const source = await readModule('domains/bim/BimGlobalParameters.tsx');
  // Host projection: the parameter list only.
  assert.match(source, /shell\.status\?\.globalParameters/);
  assert.match(source, /Array\.isArray\(rawParameters\)/);
  // The entry is displayed verbatim (title + text), never rewritten.
  assert.match(source, /title=\{entry\}/);
  assert.match(source, /\{entry\}/);
  // Clicking a row fills the name with the part before =; no dispatch, no mutation.
  assert.match(source, /globalParamEntryName\(entry\)/);
  assert.match(source, /if \(picked !== null\) setName\(picked\)/);
  assert.match(source, /onClick=\{\(\) => \{/);
  // Empty list renders the empty hint instead of an invented list.
  assert.match(source, /parameters\.length === 0/);
  assert.match(source, /t\('bim\.globalparams\.empty'\)/);
  // No local copy of the list, no optimistic status write, no local success.
  assert.doesNotMatch(source, /setStatus\s*\(|setParameters\s*\(|setGlobalParameters\s*\(/);
  assert.doesNotMatch(source, /shell\.status\s*(\?\.)?[\w.]*\s*=[^=]/);
  assert.doesNotMatch(source, /shell\.status\[[^\]]+\]\s*=[^=]/);
  assert.doesNotMatch(source, /Object\.assign\(shell\.status/);
  // No LIST command is dispatched from the panel; status carries the list.
  assert.doesNotMatch(source, /globalParamCommand\('LIST'/);
  assert.doesNotMatch(source, /GLOBALPARAM LIST/);
});

test('the component and model use the nine contracted i18n keys', async () => {
  const source = await readModule('domains/bim/BimGlobalParameters.tsx');
  const model = await readModule('domains/bim/global-parameters-model.ts');
  const keys = [
    'bim.globalparams.title',
    'bim.globalparams.hint',
    'bim.globalparams.name',
    'bim.globalparams.formula',
    'bim.globalparams.add',
    'bim.globalparams.set',
    'bim.globalparams.delete',
    'bim.globalparams.empty',
    'bim.globalparams.invalid',
  ];
  const combined = `${source}\n${model}`;
  for (const key of keys) {
    assert.ok(combined.includes(`'${key}'`), `missing i18n key ${key}`);
  }
  for (const key of keys.slice(0, 8)) {
    assert.ok(source.includes(`'${key}'`), `component missing i18n key ${key}`);
  }
  assert.ok(model.includes("'bim.globalparams.invalid'"));
  assert.match(source, /role="alert"/);
  assert.match(source, /\{t\(error\)\}/);
  assert.match(source, /aria-label=\{t\('bim\.globalparams\.title'\)\}/);
});

test('the panel has no hard-coded copy, product name, I/O or local list state', async () => {
  const source = await readModule('domains/bim/BimGlobalParameters.tsx');
  const model = await readModule('domains/bim/global-parameters-model.ts');
  for (const text of [source, model]) {
    assert.doesNotMatch(text, /[\u4e00-\u9fff]/);
    assert.doesNotMatch(text, /revit|autocad|yacr|solidworks|archicad/i);
    assert.doesNotMatch(text, /\bfetch\s*\(|\binvoke\s*\(|XMLHttpRequest|localStorage|sessionStorage/);
    assert.doesNotMatch(text, /@tauri-apps/);
  }
  // The model is pure: no imports, no I/O, no store.
  assert.doesNotMatch(model, /from ['"]|require\s*\(/);
  assert.doesNotMatch(model, /readFile|writeFile|node:fs/);
  assert.doesNotMatch(model, /document\.|window\./);
  // The component carries no persisted/local parameter state and no fake success.
  assert.doesNotMatch(source, /readFile|writeFile|node:fs|useEffect/);
  assert.doesNotMatch(source, /useState<[^>]*\[\]>/);
});

test('the global parameters stylesheet stays scoped to the panel root', async () => {
  const css = await readModule('domains/bim/global-parameters.css');
  const stripped = css.replace(/\/\*[\s\S]*?\*\//g, '');
  const selectors = [];
  for (const chunk of stripped.split('}')) {
    const brace = chunk.indexOf('{');
    if (brace < 0) continue;
    const head = chunk.slice(0, brace).trim();
    if (head === '' || head.startsWith('@')) continue;
    for (const part of head.split(',')) selectors.push(part.trim());
  }
  assert.ok(selectors.length > 0);
  for (const selector of selectors) {
    assert.ok(
      selector.startsWith('.bim-globalparams'),
      `unscoped selector ${selector}`,
    );
  }
  assert.match(stripped, /\.bim-globalparams__pick/);
  assert.match(stripped, /\.bim-globalparams__error/);
});
