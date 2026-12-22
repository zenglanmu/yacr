// Contract tests for QuickCalc's added History, Units Conversion, Variables,
// extra scientific functions and the number-pad √ key.
//
// Like the other frontend tests this file is `.ts` by name only: Node's type
// stripping runs it and `tsc` never checks it. Cover:
//   * the extended evaluator (new functions, variables, `10^`, errors);
//   * History (pure list + session store; newest first, cap 50, recall);
//   * Variables (validation, CRUD, expression references, pending samples);
//   * Units (exact factors for length/area/volume/angle, invalid input);
//   * source/i18n contracts (panel order, official labels, no CJK, both keys).
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import {
  INITIAL_CALC_STATE,
  appendCalcToken,
  applyCalcUnary,
  calcCopyText,
  calcPreview,
  evaluateCalc,
  evaluateExpression,
  memoryAddCalc,
  memoryStoreCalc,
  setCalcExpression,
  submitCalc,
} from '../src/properties/quickcalc-engine.ts';
import {
  CALC_HISTORY_LIMIT,
  calcHistorySnapshot,
  clearCalcHistory,
  clearCalcHistoryEntries,
  pushCalcHistory,
  recallCalcHistory,
  recordCalcHistory,
} from '../src/properties/quickcalc-history.ts';
import {
  DEFAULT_CALC_VARIABLES,
  PENDING_SAMPLE_VARIABLES,
  RESERVED_VARIABLE_NAMES,
  addSessionVariable,
  createCalcVariable,
  deleteCalcVariable,
  deleteSessionVariable,
  editCalcVariable,
  subscribeVariables,
  validateVariableName,
  variableBindings,
  variablesSnapshot,
} from '../src/properties/quickcalc-variables.ts';
import {
  UNIT_CATEGORIES,
  convertUnit,
  convertUnitText,
  defaultUnitForCategory,
  formatUnitValue,
  parseUnitInput,
  unitsForCategory,
} from '../src/properties/quickcalc-units.ts';

const TOL = 1e-9;

function close(actual, expected, tolerance = TOL, message = '') {
  assert.ok(
    typeof actual === 'number' && Math.abs(actual - expected) <= tolerance,
    `${message} expected ~${expected}, got ${String(actual)}`,
  );
}

// --- Extended evaluator --------------------------------------------------

test('new scientific functions are real and domain-checked', () => {
  close(evaluateExpression('log10(1000)'), 3, 1e-12);
  assert.equal(evaluateExpression('log(1000)'), 3, 'the existing log stays base 10');
  close(evaluateExpression('exp(1)'), Math.E, 1e-12);
  close(evaluateExpression('10^(3)'), 1000, 1e-12);
  close(evaluateExpression('r2d(pi)'), 180, 1e-9);
  close(evaluateExpression('d2r(180)'), Math.PI, 1e-12);
  assert.equal(evaluateExpression('rnd(2.4)'), 2);
  assert.equal(evaluateExpression('rnd(2.6)'), 3);
  assert.equal(evaluateExpression('trunc(2.9)'), 2);
  assert.equal(evaluateExpression('trunc(-2.9)'), -2);
  assert.equal(evaluateExpression('sqrt(16)'), 4);
  close(evaluateExpression('sin(30)'), 0.5, 1e-12);
  close(evaluateExpression('ln(e)'), 1, 1e-12);
  for (const source of ['ln(0)', 'log10(0)', 'log10(-1)', 'sqrt(-1)', 'exp(1000)', 'r2d(1/0)']) {
    assert.equal(evaluateExpression(source), null, `${source} has no finite value`);
  }
});

test('variables resolve by name case-insensitively and with the optional $ prefix', () => {
  const bindings = variableBindings([{ name: 'Phi', value: Math.PI }, { name: 'width', value: 4 }]);
  close(evaluateExpression('Phi*2', 'deg', bindings), Math.PI * 2, 1e-12);
  close(evaluateExpression('phi + $WIDTH', 'deg', bindings), Math.PI + 4, 1e-12);
  assert.equal(evaluateExpression('missing+1', 'deg', bindings), null);
  assert.equal(evaluateExpression('Phi(2)', 'deg', bindings), null, 'a variable is never callable');
});

test('keypad tokens accept the new function heads and the input keeps $ and _', () => {
  for (const token of ['log10(', 'exp(', 'r2d(', 'd2r(', 'rnd(', 'trunc(', '10^(']) {
    assert.equal(appendCalcToken(INITIAL_CALC_STATE, token).expression, token);
  }
  assert.equal(appendCalcToken(INITIAL_CALC_STATE, 'pow(').expression, '');
  assert.equal(setCalcExpression(INITIAL_CALC_STATE, '$my_var + Phi$').expression, '$my_var + Phi$');
  assert.equal(setCalcExpression(INITIAL_CALC_STATE, 'sin(30)$%').expression, 'sin(30)$');
  // Fresh-start rules: `10^(` begins a new expression after `=`.
  const done = evaluateCalc({ ...INITIAL_CALC_STATE, expression: '2+3' });
  assert.equal(done.value, '5');
  assert.equal(appendCalcToken(done, '10^(').expression, '10^(');
  assert.equal(appendCalcToken(done, 'log10(').expression, 'log10(');
  assert.equal(appendCalcToken(done, '+').expression, '5+');
});

test('preview, copy, memory and submit are variable-aware and history-friendly', () => {
  const bindings = variableBindings([{ name: 'Phi', value: 3 }]);
  const state = setCalcExpression(INITIAL_CALC_STATE, 'Phi*2');
  assert.equal(calcPreview(state, bindings), '6');
  assert.equal(calcCopyText(state, bindings), '6');
  assert.equal(memoryAddCalc(state, bindings).memory, 6);
  assert.equal(evaluateCalc(state, bindings).value, '6');

  const ok = submitCalc(state, bindings);
  assert.deepEqual(ok.entry, { expression: 'Phi*2', result: '6' });
  assert.equal(ok.state.value, '6');
  assert.equal(ok.state.expression, '');
  assert.equal(ok.state.error, false);

  const bad = submitCalc(setCalcExpression(INITIAL_CALC_STATE, 'ln(0)'), bindings);
  assert.equal(bad.entry, null);
  assert.equal(bad.state.error, true);
  assert.equal(bad.state.expression, 'ln(0)');

  const empty = submitCalc(INITIAL_CALC_STATE, bindings);
  assert.equal(empty.entry, null);
  assert.equal(empty.state.error, true);
});

test('the cube key and memory store are real transitions', () => {
  const typed = setCalcExpression(INITIAL_CALC_STATE, '3');
  assert.equal(applyCalcUnary(typed, 'cube').expression, '3^3');
  assert.equal(evaluateCalc(applyCalcUnary(typed, 'cube')).value, '27');
  assert.equal(applyCalcUnary(INITIAL_CALC_STATE, 'cube'), INITIAL_CALC_STATE);
  assert.equal(memoryStoreCalc(typed).memory, 3);
  assert.equal(memoryStoreCalc(INITIAL_CALC_STATE).memory, 0, 'no current number is a no-op');
  assert.equal(memoryStoreCalc(setCalcExpression(INITIAL_CALC_STATE, 'Phi*2'),
    variableBindings([{ name: 'Phi', value: 3 }])).memory, 6);
});

// --- History -------------------------------------------------------------

test('history prepends rows, ignores blanks and caps at the session limit', () => {
  let entries = [];
  entries = recordCalcHistory(entries, '1+1', '2');
  entries = recordCalcHistory(entries, '2*3', '6');
  assert.deepEqual(entries, [
    { expression: '2*3', result: '6' },
    { expression: '1+1', result: '2' },
  ]);
  assert.equal(recordCalcHistory(entries, '   ', '1'), entries);
  assert.equal(recordCalcHistory(entries, '1+1', ' '), entries);

  let long = [];
  for (let i = 1; i <= CALC_HISTORY_LIMIT + 5; i += 1) {
    long = recordCalcHistory(long, `${i}+0`, String(i));
  }
  assert.equal(long.length, CALC_HISTORY_LIMIT);
  assert.equal(long[0].result, String(CALC_HISTORY_LIMIT + 5), 'newest first');
  assert.equal(long[long.length - 1].result, '6', 'the oldest rows fall off');
  assert.deepEqual(clearCalcHistoryEntries(), []);
  assert.equal(recallCalcHistory({ expression: '2+2', result: '4' }), '2+2');
});

test('the history store keeps calculations across dialog close/reopen', () => {
  clearCalcHistory();
  pushCalcHistory('1+2', '3');
  pushCalcHistory('4+5', '9');
  assert.deepEqual(calcHistorySnapshot(), [
    { expression: '4+5', result: '9' },
    { expression: '1+2', result: '3' },
  ]);
  clearCalcHistory();
  assert.deepEqual(calcHistorySnapshot(), []);
});

// --- Variables -----------------------------------------------------------

test('default variables and pending sample geometry functions are explicit', () => {
  assert.equal(DEFAULT_CALC_VARIABLES.length, 1);
  assert.equal(DEFAULT_CALC_VARIABLES[0].name, 'Phi');
  close(DEFAULT_CALC_VARIABLES[0].value, Math.PI, 1e-12);
  assert.deepEqual([...PENDING_SAMPLE_VARIABLES], ['dee', 'ille', 'mee', 'nee', 'rad', 'vee', 'vee1']);
  for (const name of ['pi', 'e', 'sin', 'log10', 'exp', 'r2d', 'd2r', 'rnd', 'trunc']) {
    assert.ok(RESERVED_VARIABLE_NAMES.has(name), `${name} is reserved`);
  }
});

test('variable names are validated, unique and never shadow built-ins', () => {
  const vars = [{ name: 'Phi', value: Math.PI }];
  assert.equal(validateVariableName('', vars), 'name_invalid');
  assert.equal(validateVariableName('1abc', vars), 'name_invalid');
  assert.equal(validateVariableName('a-b', vars), 'name_invalid');
  assert.equal(validateVariableName('a b', vars), 'name_invalid');
  assert.equal(validateVariableName('PI', vars), 'name_reserved');
  assert.equal(validateVariableName('Log10', vars), 'name_reserved');
  assert.equal(validateVariableName('phi', vars), 'name_duplicate');
  assert.equal(validateVariableName('psi', vars), null);
  assert.equal(validateVariableName('Phi', vars, 'Phi'), null, 'an edit may keep its own name');
});

test('variable CRUD evaluates finite values against the existing variables', () => {
  let vars = [{ name: 'Phi', value: Math.PI }];
  const created = createCalcVariable(vars, 'width', '2+2');
  assert.equal(created.error, null);
  vars = created.variables;
  assert.deepEqual(vars[1], { name: 'width', value: 4 });

  const chained = createCalcVariable(vars, 'area', 'width*10');
  assert.equal(chained.error, null);
  assert.equal(chained.variables[2].value, 40);

  assert.equal(createCalcVariable(vars, 'bad', 'ln(0)').error, 'value_invalid');
  assert.equal(createCalcVariable(vars, 'bad', 'missing+1').error, 'value_invalid');
  assert.equal(createCalcVariable(vars, 'WIDTH', '1').error, 'name_duplicate');
  assert.equal(createCalcVariable(vars, 'pi', '1').error, 'name_reserved');

  const edited = editCalcVariable(vars, 'width', 'span', '5^2');
  assert.equal(edited.error, null);
  assert.deepEqual(edited.variables[1], { name: 'span', value: 25 });
  assert.equal(editCalcVariable(vars, 'width', 'span', 'not-an-ident+').error, 'value_invalid');
  assert.equal(editCalcVariable(vars, 'nope', 'x', '1').error, 'missing');
  assert.equal(editCalcVariable(vars, 'width', 'Phi', '1').error, 'name_duplicate');

  const afterDelete = deleteCalcVariable(edited.variables, 'SPAN');
  assert.deepEqual(afterDelete.map(v => v.name), ['Phi']);
  assert.equal(deleteCalcVariable(afterDelete, 'missing'), afterDelete);
});

test('the session variable store notifies and keeps CRUD changes', () => {
  let notified = 0;
  const unsubscribe = subscribeVariables(() => { notified += 1; });
  assert.equal(addSessionVariable('temp', '2+3'), null);
  assert.equal(notified, 1);
  assert.ok(variablesSnapshot().some(v => v.name === 'temp' && v.value === 5));
  assert.equal(addSessionVariable('pi', '1'), 'name_reserved');
  assert.equal(notified, 1, 'a rejected change does not notify');
  assert.equal(editCalcVariable(variablesSnapshot(), 'temp', 'temp', '9').error, null);
  deleteSessionVariable('temp');
  assert.ok(!variablesSnapshot().some(v => v.name === 'temp'));
  unsubscribe();
  assert.ok(variableBindings(variablesSnapshot()).has('phi'));
});

// --- Units Conversion ----------------------------------------------------

test('length conversions use exact definitions and round-trip', () => {
  close(convertUnit('length', 'in', 'mm', 1), 25.4, 1e-12);
  close(convertUnit('length', 'mm', 'in', 25.4), 1, 1e-12);
  close(convertUnit('length', 'ft', 'in', 1), 12, 1e-12);
  close(convertUnit('length', 'yd', 'ft', 1), 3, 1e-12);
  close(convertUnit('length', 'mi', 'm', 1), 1609.344, 1e-12);
  close(convertUnit('length', 'km', 'm', 1.5), 1500, 1e-12);
  close(convertUnit('length', 'cm', 'mm', 2.5), 25, 1e-12);
  assert.equal(convertUnit('length', 'm', 'm', 0), 0);
  assert.equal(formatUnitValue(convertUnit('length', 'in', 'mm', 1)), '25.4');
});

test('area, volume and angle conversions are real', () => {
  close(convertUnit('area', 'm2', 'cm2', 1), 10000, 1e-9);
  close(convertUnit('area', 'ft2', 'in2', 1), 144, 1e-9);
  close(convertUnit('area', 'ha', 'm2', 1), 10000, 1e-9);
  close(convertUnit('area', 'acre', 'm2', 1), 4046.8564224, 1e-9);
  close(convertUnit('volume', 'm3', 'l', 1), 1000, 1e-9);
  close(convertUnit('volume', 'l', 'cm3', 1), 1000, 1e-9);
  close(convertUnit('volume', 'cm3', 'mm3', 1), 1000, 1e-9);
  close(convertUnit('volume', 'ft3', 'in3', 1), 1728, 1e-9);
  close(convertUnit('angle', 'deg', 'rad', 180), Math.PI, 1e-12);
  close(convertUnit('angle', 'rad', 'deg', Math.PI), 180, 1e-9);
  close(convertUnit('angle', 'grad', 'deg', 200), 180, 1e-12);
  close(convertUnit('angle', 'arcmin', 'deg', 60), 1, 1e-12);
  close(convertUnit('angle', 'arcsec', 'deg', 3600), 1, 1e-12);
});

test('unit input validation and unsupported selections return null', () => {
  assert.equal(parseUnitInput('42'), 42);
  assert.equal(parseUnitInput(' -2.5 '), -2.5);
  assert.equal(parseUnitInput('.5'), 0.5);
  assert.equal(parseUnitInput('1e3'), 1000);
  for (const bad of ['', '  ', 'abc', '1,5', '1 2', '--1', 'NaN', 'Infinity', '0x10']) {
    assert.equal(parseUnitInput(bad), null, `${JSON.stringify(bad)} is not a number`);
  }
  assert.equal(convertUnit('length', 'm', 'kg', 1), null);
  assert.equal(convertUnit('length', 'm', 'mm', Number.NaN), null);
  assert.equal(convertUnit('length', 'm', 'mm', Number.POSITIVE_INFINITY), null);
  assert.equal(convertUnit('temperature', 'm', 'mm', 1), null);
  assert.deepEqual(unitsForCategory('nope'), []);
  assert.equal(defaultUnitForCategory('angle'), 'deg');
  assert.equal(convertUnitText('length', 'in', 'mm', '2'), '50.8');
  assert.equal(convertUnitText('length', 'in', 'mm', 'bad'), null);
  assert.equal(UNIT_CATEGORIES.length, 4);
  assert.deepEqual(UNIT_CATEGORIES.map(c => c.id), ['length', 'area', 'volume', 'angle']);
});

// --- Source and catalogue contracts -------------------------------------

const NEW_KEYS = [
  'quickcalc.basic_mode', 'quickcalc.memory_store',
  'quickcalc.panel.collapse', 'quickcalc.panel.expand', 'quickcalc.panel.more_less',
  'quickcalc.panel.number_pad', 'quickcalc.panel.scientific',
  'quickcalc.paste_command_line',
  'quickcalc.tool.angle', 'quickcalc.tool.distance', 'quickcalc.tool.get_coordinates',
  'quickcalc.tool.help', 'quickcalc.tool.intersection', 'quickcalc.unavailable',
  'quickcalc.history.title', 'quickcalc.history.clear', 'quickcalc.history.empty',
  'quickcalc.units.title', 'quickcalc.units.type', 'quickcalc.units.from', 'quickcalc.units.to',
  'quickcalc.units.value', 'quickcalc.units.result', 'quickcalc.units.invalid',
  'quickcalc.units.category.length', 'quickcalc.units.category.area',
  'quickcalc.units.category.volume', 'quickcalc.units.category.angle',
  'quickcalc.variables.title', 'quickcalc.variables.name', 'quickcalc.variables.value',
  'quickcalc.variables.add', 'quickcalc.variables.edit', 'quickcalc.variables.delete',
  'quickcalc.variables.save', 'quickcalc.variables.cancel', 'quickcalc.variables.pending',
  'quickcalc.variables.organize', 'quickcalc.variables.retrieve',
  'quickcalc.variables.error.name_invalid', 'quickcalc.variables.error.name_reserved',
  'quickcalc.variables.error.name_duplicate', 'quickcalc.variables.error.value_invalid',
  'quickcalc.variables.error.missing',
  'quickcalc.sci.log10', 'quickcalc.sci.ten_pow', 'quickcalc.sci.exp',
  'quickcalc.sci.r2d', 'quickcalc.sci.d2r', 'quickcalc.sci.rnd', 'quickcalc.sci.trunc',
  'quickcalc.sci.cube',
];

test('the dialog orders History above the input and Units/Variables below the keypad', async () => {
  const source = await readModule('components/QuickCalcDialog.tsx');
  const history = source.indexOf('<QuickCalcHistoryPanel');
  const display = source.indexOf('quickcalc__display');
  const modebar = source.indexOf('quickcalc__modebar');
  const keys = source.indexOf('quickcalc__keys');
  const funcs = source.indexOf('quickcalc__funcs');
  const units = source.indexOf('<QuickCalcUnitsPanel');
  const variables = source.indexOf('<QuickCalcVariablesPanel');
  assert.ok(history >= 0 && history < display, 'History is above the input box');
  assert.ok(display < modebar && modebar < keys && keys < funcs,
    'the mode bar, Number Pad and Scientific area keep the official order');
  assert.ok(funcs < units && units < variables, 'Units Conversion is above Variables');
  // Function keys and the number-pad keys are wired to real engine tokens.
  for (const line of [
    "fnKey('log', 'quickcalc.sci.log', 'log(')",
    "fnKey('10^', 'quickcalc.sci.ten_pow', '10^(')",
    "fnKey('e^x', 'quickcalc.sci.exp', 'exp(')",
    "fnKey('r2d', 'quickcalc.sci.r2d', 'r2d(')",
    "fnKey('d2r', 'quickcalc.sci.d2r', 'd2r(')",
    "fnKey('rnd', 'quickcalc.sci.rnd', 'rnd(')",
    "fnKey('trunc', 'quickcalc.sci.trunc', 'trunc(')",
    "tokenKey('√', 'quickcalc.sci.sqrt', 'sqrt(', 'action')",
    "unaryKey('x³', 'quickcalc.sci.cube', 'cube')",
    "fnKey('x^y', 'quickcalc.sci.power', '^')",
  ]) {
    assert.ok(source.includes(line), `missing key wiring: ${line}`);
  }
  // The submission path records valid history and the variables panel is real.
  assert.ok(source.includes('submitCalc(calc, bindings)'));
  assert.ok(source.includes('pushCalcHistory(submission.entry.expression, submission.entry.result)'));
  assert.ok(source.includes('QuickCalcHistoryPanel'));
  assert.ok(source.includes('onClick={clearCalcHistory}'));
  assert.ok(source.includes('shell.setCommand(calcCopyText(calc, bindings))'));
  assert.ok(source.includes('shell.setCommandLineOpen(true)'));
  assert.equal(/autocad|2024/i.test(source), false, 'no product name in the dialog');
});

test('the panels expose the official labels and mark pending operations honestly', async () => {
  const panels = await readModule('components/quickcalc-panels.tsx');
  const dialog = await readModule('components/QuickCalcDialog.tsx');
  for (const keyName of [
    'quickcalc.history.title',
    'quickcalc.units.title', 'quickcalc.units.type', 'quickcalc.units.from',
    'quickcalc.units.to', 'quickcalc.units.value', 'quickcalc.units.result',
    'quickcalc.variables.title', 'quickcalc.variables.add',
    'quickcalc.variables.organize_pending', 'quickcalc.variables.retrieve_pending',
    'quickcalc.variables.pending_hint',
  ]) {
    assert.ok(panels.includes(`t('${keyName}')`), `panel uses ${keyName}`);
  }
  assert.ok(panels.includes('quickcalc.panel.collapse'));
  assert.ok(panels.includes('quickcalc.panel.expand'));
  assert.ok(dialog.includes("t('quickcalc.history.clear')"));
  assert.ok(panels.includes('className="quickcalc__section-toggle"'));
  // Organize / retrieve are disabled pending controls, not fake buttons.
  assert.match(panels, /disabled\s*\n\s*title=\{t\('quickcalc\.variables\.organize_pending'\)\}/);
  assert.match(panels, /disabled\s*\n\s*title=\{t\('quickcalc\.variables\.retrieve_pending'\)\}/);
  // No hardcoded CJK in any touched source module.
  const cjk = /[\u3400-\u4dbf\u4e00-\u9fff\u3000-\u303f\uff00-\uffef]/;
  for (const file of [
    'components/QuickCalcDialog.tsx',
    'components/quickcalc-panels.tsx',
    'properties/quickcalc-engine.ts',
    'properties/quickcalc-history.ts',
    'properties/quickcalc-variables.ts',
    'properties/quickcalc-units.ts',
  ]) {
    const text = await readModule(file);
    assert.ok(!cjk.test(text), `${file} has no hardcoded CJK copy`);
    assert.equal(/autocad|2024/i.test(text), false, `${file} has no product name`);
  }
});

test('the QuickCalc labels match the official toolbar and panel names', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  assert.equal(en['quickcalc.basic_mode'], 'Basic Calculator Mode');
  assert.equal(en['quickcalc.panel.number_pad'], 'Number Pad');
  assert.equal(en['quickcalc.panel.scientific'], 'Scientific');
  assert.equal(en['quickcalc.units.title'], 'Units Conversion');
  assert.equal(en['quickcalc.variables.title'], 'Variables');
  assert.equal(en['quickcalc.paste_command_line'], 'Paste value to command line');
  assert.equal(en['quickcalc.tool.get_coordinates'], 'Get Coordinates');
  assert.equal(en['quickcalc.tool.distance'], 'Distance Between Two Points');
  assert.equal(en['quickcalc.tool.angle'], 'Angle of Line Defined By Two Points');
  assert.equal(en['quickcalc.tool.intersection'], 'Two Lines Defined By Four Points');
  assert.equal(en['quickcalc.unavailable'], 'Unavailable');
  assert.equal(zh['quickcalc.basic_mode'], '基本计算器模式');
  assert.equal(zh['quickcalc.panel.number_pad'], '数字键区');
  assert.equal(zh['quickcalc.panel.scientific'], '科学');
  assert.equal(zh['quickcalc.unavailable'], '当前不可用');
});

test('every new QuickCalc key exists in both catalogs with non-empty text', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  for (const key of NEW_KEYS) {
    assert.equal(typeof zh[key], 'string', `zh-CN missing ${key}`);
    assert.equal(typeof en[key], 'string', `en missing ${key}`);
    assert.ok(zh[key].trim().length > 0, `zh-CN ${key} is empty`);
    assert.ok(en[key].trim().length > 0, `en ${key} is empty`);
  }
});

test('QuickCalc copy carries no development wording or long body notes', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  const DEV = /not modelled|not modeled|this build|reference implementation|pending|本构建|未建模|参考实现|尚未实现/i;
  for (const [locale, catalog] of [['en', en], ['zh-CN', zh]]) {
    for (const [key, value] of Object.entries(catalog)) {
      if (!key.startsWith('quickcalc.')) continue;
      assert.equal(DEV.test(value), false, `${locale} ${key}: ${value}`);
      assert.ok(value.length <= 80, `${locale} ${key} is short: ${value}`);
    }
  }
  assert.equal(en['quickcalc.variables.pending'], 'Geometry functions (unavailable)');
  assert.equal(zh['quickcalc.variables.pending'], '几何函数（当前不可用）');
  assert.equal(en['quickcalc.variables.pending_hint'], 'Unavailable');
  assert.equal(zh['quickcalc.variables.pending_hint'], '当前不可用');
});
