// Split out of `design-table.test.ts` (piece 2) to keep both files within the 500-line gate.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { readCatalog, readModule } from './helpers.ts';
import {
  configSetCommand,
  configSuppressCommand,
  configUnsuppressCommand,
  configUnsetCommand,
  formatParamNumber,
  parseParamListAnswer,
  paramKindKey,
  paramStatusKey,
} from '../src/params/params.ts';
import {
  designTableCell,
  designTableCellEditSeed,
  designTableCellEditable,
  designTableCellStatusKey,
  designTableExportCommand,
  formatDesignTableCell,
} from '../src/domains/mechanical/design-table.ts';
import { isDashParametersArgument } from '../src/commands/argument-extras-grammar.ts';


const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');

const COMPONENT_PATH = 'domains/mechanical/DesignTable.tsx';
const MODEL_PATH = 'domains/mechanical/design-table.ts';
const MANAGER_PATH = 'domains/mechanical/ConfigurationManager.tsx';
const CSS_PATH = 'domains/mechanical/mechanical-design-table.css';
const PARAMS_PATH = 'params/params.ts';

const noCjk = /[\u3400-\u4dbf\u4e00-\u9fff]/;

function stripComments(source) {
  return source
    .replace(/\/\*[\s\S]*?\*\//g, '')
    .replace(/(^|[^:])\/\/[^\n]*/g, '$1');
}

function physicalLines(text) {
  return text.endsWith('\n') ? text.slice(0, -1).split('\n').length : text.split('\n').length;
}

function selectorsOf(css) {
  return css
    .replace(/\/\*[\s\S]*?\*\//g, '')
    .split('}')
    .map(block => block.split('{')[0].trim())
    .filter(Boolean);
}

function wireRow(overrides = {}) {
  return {
    seq: 1,
    name: 'r',
    kind: 'length',
    unit: 'mm',
    value: 5,
    base: 5,
    status: 'inherited',
    ...overrides,
  };
}

function configurations() {
  return [
    { name: 'Thin', parent: null, description: '', active: true, overrides: 1, suppressed: 0 },
    { name: 'Wide wall', parent: 'Thin', description: '', active: false, overrides: 1, suppressed: 1 },
  ];
}

// ---------------------------------------------------------------------------
// The wire model.
// ---------------------------------------------------------------------------

test('rows parse configs cells, default a missing field to [] and drop unusable entries', () => {
  const answer = parseParamListAnswer({
    active: 'Thin',
    configurations: configurations(),
    rows: [
      wireRow({
        seq: 1,
        name: 'r',
        configs: [
          { name: 'Thin', value: 6, status: 'overridden' },
          { name: 'Wide wall', value: 7, status: 'suppressed' },
        ],
      }),
      // An older host omits `configs`: the normalised row carries no cells.
      wireRow({ seq: 2, name: 'q', kind: 'number', unit: null, value: 10, base: 10 }),
      // A non-array field is the same as a missing one.
      wireRow({ seq: 3, name: 'n', kind: 'number', unit: null, value: 1, base: 1, configs: 'nope' }),
      wireRow({
        seq: 4,
        name: 's',
        configs: [
          { name: '', value: 1, status: 'inherited' },
          { name: 7, value: 5, status: 'inherited' },
          { name: 'Thin', value: 'bad', status: 'inherited' },
          { name: 'Thin', value: Number.NaN, status: 'inherited' },
          { name: 'Thin', value: Infinity, status: 'inherited' },
          { name: 'Thin', value: 2, status: 'inherited' },
          { name: 'Thin', value: 3, status: 'overridden' },
          { name: 'Other', value: 4 },
          { name: 'Mystery', value: 8, status: 'mystery' },
          'not-an-object',
          null,
        ],
      }),
    ],
    total: 4,
  });
  assert.deepEqual(answer.rows[0].configs, [
    { name: 'Thin', value: 6, status: 'overridden' },
    { name: 'Wide wall', value: 7, status: 'suppressed' },
  ]);
  assert.deepEqual(answer.rows[1].configs, []);
  assert.deepEqual(answer.rows[2].configs, []);
  // Bad names/values are dropped, a repeated name is kept once (the first
  // usable cell), a missing status becomes `unknown`, and an unfamiliar status
  // token is preserved verbatim.
  assert.deepEqual(answer.rows[3].configs, [
    { name: 'Thin', value: 2, status: 'inherited' },
    { name: 'Other', value: 4, status: 'unknown' },
    { name: 'Mystery', value: 8, status: 'mystery' },
  ]);
});

test('the Design Table helpers pick the cell by configuration name and format it honestly', () => {
  const parsed = parseParamListAnswer({
    active: 'Thin',
    configurations: configurations(),
    rows: [
      wireRow({
        configs: [
          { name: 'Wide wall', value: 7, status: 'suppressed' },
          { name: 'Thin', value: 6, status: 'overridden' },
        ],
      }),
      wireRow({ seq: 2, name: 'q', kind: 'number', unit: null, value: 10, base: 10 }),
      wireRow({
        seq: 3,
        name: 's',
        configs: [
          { name: 'Thin', value: 2, status: 'inherited' },
          { name: 'Wide wall', value: 4, status: 'mystery' },
        ],
      }),
    ],
    total: 3,
  });
  const [thin, wide] = parsed.configurations;
  const row = parsed.rows[0];
  const missingRow = parsed.rows[1];
  const inheritedRow = parsed.rows[2];
  const thinCell = designTableCell(row, thin);
  const wideCell = designTableCell(row, wide);
  assert.equal(thinCell.value, 6, 'matched by name, not by array position');
  assert.equal(wideCell.value, 7);
  assert.equal(designTableCell(missingRow, thin), null, 'no cell is not a zero value');
  assert.equal(formatDesignTableCell(thinCell, row), '6 mm');
  assert.equal(formatDesignTableCell(null, row), '\u2014');
  assert.equal(formatDesignTableCell(designTableCell(missingRow, thin), missingRow), '\u2014');
  assert.equal(formatDesignTableCell(designTableCell(inheritedRow, thin), inheritedRow), '2 mm');
  assert.equal(
    formatDesignTableCell(designTableCell(parsed.rows[0], thin), row),
    `${formatParamNumber(6)} mm`,
  );

  assert.equal(designTableCellStatusKey(thinCell), 'parameters.status.overridden');
  assert.equal(designTableCellStatusKey(wideCell), 'parameters.status.suppressed');
  assert.equal(designTableCellStatusKey(designTableCell(inheritedRow, thin)), null);
  assert.equal(designTableCellStatusKey(designTableCell(inheritedRow, wide)), null);
  assert.equal(designTableCellStatusKey(null), null);
  assert.equal(paramStatusKey('mystery'), null);
  assert.equal(paramKindKey('length'), 'parameters.kind.length');
});

test('the inline edit helpers hide suppressed/null cells and seed from the bare number', () => {
  const inherited = { name: 'Thin', value: 2.5, status: 'inherited' };
  const overridden = { name: 'Thin', value: 6, status: 'overridden' };
  const suppressed = { name: 'Thin', value: 7, status: 'suppressed' };
  const unknown = { name: 'Thin', value: 8, status: 'mystery' };

  // Only a suppressed cell is left out of inline editing; a cell the host did
  // not send has no value to seed an edit with either.
  assert.equal(designTableCellEditable(overridden), true);
  assert.equal(designTableCellEditable(inherited), true);
  assert.equal(designTableCellEditable(unknown), true);
  assert.equal(designTableCellEditable(suppressed), false);
  assert.equal(designTableCellEditable(null), false);

  // The seed is the effective number without the row's unit, through the same
  // formatParamNumber rule the matrix uses; a missing cell seeds an empty text.
  assert.equal(designTableCellEditSeed(overridden), formatParamNumber(6));
  assert.equal(designTableCellEditSeed(overridden), '6');
  assert.equal(designTableCellEditSeed(inherited), '2.5');
  assert.equal(designTableCellEditSeed(suppressed), '7');
  assert.equal(designTableCellEditSeed({ name: 'Thin', value: 0, status: 'inherited' }), '0');
  assert.equal(designTableCellEditSeed(null), '');
});

// ---------------------------------------------------------------------------
// The `-PARAMETERS CONFIGSET/CONFIGUNSET` builders.
// ---------------------------------------------------------------------------

test('configSetCommand spells CONFIGSET and refuses unbuildable lines', () => {
  assert.equal(configSetCommand('Thin', 'r', '10'), '-PARAMETERS CONFIGSET Thin r 10');
  assert.equal(configSetCommand('Wide wall', 'My width', 'q * 2'), '-PARAMETERS CONFIGSET "Wide wall" "My width" q * 2');
  // The config name is trimmed like the other configuration builders; the
  // target keeps paramTargetToken's exact-name rule; the tail is the expression.
  assert.equal(configSetCommand('  Thin  ', '2', '  q * 2 + 1  '), '-PARAMETERS CONFIGSET Thin 2 q * 2 + 1');
  assert.equal(configSetCommand('Thin', 'r', '2 * 3'), '-PARAMETERS CONFIGSET Thin r 2 * 3');
  for (const built of [
    configSetCommand('Thin', 'r', '10'),
    configSetCommand('Wide wall', 'My width', 'q * 2'),
    configSetCommand('Thin', '2', 'q * 2 + 1'),
  ]) {
    assert.equal(isDashParametersArgument(built.slice('-PARAMETERS '.length)), true, built);
  }
  // Unbuildable: empty/whitespace names, an empty expression, a double quote
  // the typed grammar cannot carry, or any control character.
  assert.equal(configSetCommand('', 'r', '10'), null);
  assert.equal(configSetCommand('   ', 'r', '10'), null);
  assert.equal(configSetCommand('Thin', '', '10'), null);
  assert.equal(configSetCommand('Thin', '   ', '10'), null);
  assert.equal(configSetCommand('Thin', 'r', ''), null);
  assert.equal(configSetCommand('Thin', 'r', '   '), null);
  assert.equal(configSetCommand('bad"config', 'r', '10'), null);
  assert.equal(configSetCommand('Thin', 'bad"target', '10'), null);
  assert.equal(configSetCommand('Thin', 'r', '10\n20'), null);
  assert.equal(configSetCommand('Thin', 'r', '10\t20'), null);
  assert.equal(configSetCommand('Thin', 'r', '10\u0007'), null);
  assert.equal(configSetCommand('bad\tconfig', 'r', '10'), null);
  assert.equal(configSetCommand('Thin', 'bad\ttarget', '10'), null);
});

test('configUnsetCommand spells CONFIGUNSET and refuses unbuildable lines', () => {
  assert.equal(configUnsetCommand('Thin', 'r'), '-PARAMETERS CONFIGUNSET Thin r');
  assert.equal(configUnsetCommand('Wide wall', 'My width'), '-PARAMETERS CONFIGUNSET "Wide wall" "My width"');
  assert.equal(configUnsetCommand('  Thin  ', '2'), '-PARAMETERS CONFIGUNSET Thin 2');
  for (const built of [
    configUnsetCommand('Thin', 'r'),
    configUnsetCommand('Wide wall', 'My width'),
  ]) {
    assert.equal(isDashParametersArgument(built.slice('-PARAMETERS '.length)), true, built);
  }
  assert.equal(configUnsetCommand('', 'r'), null);
  assert.equal(configUnsetCommand('   ', 'r'), null);
  assert.equal(configUnsetCommand('Thin', ''), null);
  assert.equal(configUnsetCommand('Thin', '   '), null);
  assert.equal(configUnsetCommand('bad"config', 'r'), null);
  assert.equal(configUnsetCommand('Thin', 'bad"target'), null);
  assert.equal(configUnsetCommand('Thin', 'r\nextra'), null);
  assert.equal(configUnsetCommand('bad\tconfig', 'r'), null);
  assert.equal(configUnsetCommand('Thin', 'bad\ttarget'), null);
});

test('configSuppressCommand and configUnsuppressCommand reuse CONFIGSET name/target rules', () => {
  assert.equal(configSuppressCommand('Thin', 'r'), '-PARAMETERS CONFIGSUPPRESS Thin r');
  assert.equal(
    configSuppressCommand('Wide wall', 'My width'),
    '-PARAMETERS CONFIGSUPPRESS "Wide wall" "My width"',
  );
  assert.equal(configSuppressCommand('  Thin  ', '2'), '-PARAMETERS CONFIGSUPPRESS Thin 2');
  assert.equal(configUnsuppressCommand('Thin', 'r'), '-PARAMETERS CONFIGUNSUPPRESS Thin r');
  assert.equal(
    configUnsuppressCommand('Wide wall', 'My width'),
    '-PARAMETERS CONFIGUNSUPPRESS "Wide wall" "My width"',
  );
  assert.equal(configUnsuppressCommand('  Thin  ', '2'), '-PARAMETERS CONFIGUNSUPPRESS Thin 2');

  // The config token follows `configSetCommand` exactly: a whitespace name is
  // quoted the same way for the pair, and the target keeps paramTargetToken's
  // exact-name rule (never trimmed, so an exact stored name is addressed).
  for (const verb of ['CONFIGSUPPRESS', 'CONFIGUNSUPPRESS'] as const) {
    const build = verb === 'CONFIGSUPPRESS' ? configSuppressCommand : configUnsuppressCommand;
    // Same spelling as CONFIGSET's config/target tokens (only the verb and the
    // missing expression differ).
    assert.equal(build('Wide wall', 'My width'), `-PARAMETERS ${verb} "Wide wall" "My width"`);
    assert.equal(build('Thin', ' r '), `-PARAMETERS ${verb} Thin " r "`);
    // A config name with surrounding whitespace is trimmed; the target is not.
    assert.equal(build('  Thin  ', 'r'), `-PARAMETERS ${verb} Thin r`);
    // Unbuildable: empty/whitespace config or target, a double quote the typed
    // grammar cannot carry, or any control character.
    assert.equal(build('', 'r'), null);
    assert.equal(build('   ', 'r'), null);
    assert.equal(build('Thin', ''), null);
    assert.equal(build('Thin', '   '), null);
    assert.equal(build('bad"config', 'r'), null);
    assert.equal(build('Thin', 'bad"target'), null);
    assert.equal(build('Thin', 'r\nextra'), null);
    assert.equal(build('bad\tconfig', 'r'), null);
    assert.equal(build('Thin', 'bad\ttarget'), null);
  }
});

// ---------------------------------------------------------------------------
// The Design Table component.
// ---------------------------------------------------------------------------

test('DesignTable renders the host matrix and writes only through the one command funnel', async () => {
  const component = stripComments(await readModule(COMPONENT_PATH));
  assert.ok(component.includes("import { invoke } from '../../host/invoke.ts';"));
  assert.ok(component.includes("invoke('cad_command', { command })"));
  assert.equal(component.match(/invoke\(/g)?.length, 1, 'one command funnel');
  assert.deepEqual(
    [...new Set([...component.matchAll(/'cad_[a-z_]+'/g)].map(match => match[0]))],
    ["'cad_command'"],
    'only the existing cad_command channel is named',
  );
  assert.equal(component.includes('localStorage'), false);
  assert.equal(component.includes('fetch('), false);
  assert.equal(component.includes('XMLHttpRequest'), false);
  assert.equal(component.includes('@tauri-apps'), false);
  assert.doesNotMatch(component, noCjk);
  assert.doesNotMatch(component, /\b(enum|namespace)\b/);
  for (const match of component.matchAll(/from\s+'(\.[^']+)'/g)) {
    assert.match(match[1], /\.(ts|tsx)$/);
  }
  assert.ok(component.includes("import './mechanical-design-table.css';"));
  assert.ok(component.includes('configSetCommand(configName, paramName, expression)'));
  assert.ok(component.includes('configUnsetCommand(configName, paramName)'));
  assert.ok(component.includes('configSuppressCommand(configName, paramName)'));
  assert.ok(component.includes('configUnsuppressCommand(configName, paramName)'));
  assert.equal(component.includes('configActivationCommand'), false, 'never auto-activates a configuration');

  // The matrix is built from the parent's rows × configurations: cells come
  // from `row.configs` through the helpers, a missing cell stays a placeholder
  // and the host's status token reaches `data-status`.
  assert.ok(component.includes('configurations.map(config =>'));
  assert.ok(component.includes('rows.map(row =>'));
  assert.ok(component.includes('designTableCell(row, config)'));
  assert.ok(component.includes('formatDesignTableCell(cell, row)'));
  assert.ok(component.includes('data-status={cell === null ? undefined : cell.status}'));
  assert.ok(component.includes('design-table__scroll'));
  assert.ok(component.includes("t('configurations.design_table.empty')"));
  assert.ok(component.includes("t('configurations.design_table.empty_rows')"));
  assert.ok(component.includes("t('configurations.design_table.no_document')"));
  assert.ok(component.includes("t('configurations.design_table.active')"));
  assert.ok(component.includes("t('configurations.design_table.column.param')"));
  assert.ok(component.includes("t('configurations.design_table.column.config')"));

  // The override form: two selects, one expression input, set/unset/suppress/
  // unsuppress buttons; no document disables the fieldset and nothing is sent;
  // local invalid and host refusals are shown (the latter verbatim) in a live
  // alert. The second `<input` is the inline cell edit input, the third is the
  // export path input and the fourth is the import path input.
  assert.equal(component.includes('<fieldset className="design-table__form" disabled={formDisabled}>'), true);
  assert.ok(component.includes('const formDisabled = disabled || busy || configName === \'\' || paramName === \'\';'));
  assert.ok(component.includes('if (disabled) return false;'));
  assert.equal((component.match(/<select/g) ?? []).length, 2);
  assert.equal(
    (component.match(/<input/g) ?? []).length,
    4,
    'the form input, the inline edit input, and the export and import path inputs',
  );
  assert.ok(component.includes("t('configurations.design_table.expr')"));
  assert.ok(component.includes("placeholder={t('configurations.design_table.expr_placeholder')}"));
  assert.ok(component.includes("t('configurations.design_table.set')"));
  assert.ok(component.includes("t('configurations.design_table.unset')"));
  assert.ok(component.includes("t('configurations.design_table.suppress')"));
  assert.ok(component.includes("t('configurations.design_table.unsuppress')"));
  assert.ok(component.includes("invalidKey = 'configurations.design_table.invalid'"));
  assert.ok(component.includes("t('configurations.design_table.refused')"));
  assert.ok(component.includes('role="alert"'));
  assert.ok(component.includes('accepted !== true'));
  assert.ok(component.includes('setExpression(\'\');'));
  assert.ok(component.includes('onRefresh();'));
  assert.ok(component.includes('if (command === null)'));

  // The form's write buttons: set, clear, suppress, unsuppress, in that order,
  // each disabled by the same fieldset state and dispatching through `run`.
  assert.equal(
    component.match(/disabled=\{formDisabled\}/g)?.length,
    5,
    'the fieldset and its four buttons share formDisabled',
  );
  const setAt = component.indexOf('void setOverride()');
  const clearAt = component.indexOf('void clearOverride()');
  const suppressAt = component.indexOf('void suppressOverride()');
  const unsuppressAt = component.indexOf('void unsuppressOverride()');
  assert.ok(setAt !== -1 && clearAt !== -1 && suppressAt !== -1 && unsuppressAt !== -1);
  assert.ok(setAt < clearAt && clearAt < suppressAt && suppressAt < unsuppressAt);
  assert.equal((component.match(/className="assembly-mates__apply-button"/g) ?? []).length, 6);
  assert.ok(component.includes('await run(configSuppressCommand(configName, paramName));'));
  assert.ok(component.includes('await run(configUnsuppressCommand(configName, paramName));'));

  // Matrix cell actions: only an overridden cell offers clear, only a
  // suppressed cell offers unsuppress; the handler targets that cell's own
  // configuration and row, and the form's selection setters stay in the selects.
  assert.equal(component.match(/design-table__cell-action/g)?.length, 2, 'one clear and one unsuppress action');
  assert.ok(component.includes("cell !== null && cell.status === 'overridden'"));
  assert.ok(component.includes("cell !== null && cell.status === 'suppressed'"));
  assert.ok(component.includes('onClick={() => void run(configUnsetCommand(config.name, row.name))}'));
  assert.ok(component.includes('onClick={() => void run(configUnsuppressCommand(config.name, row.name))}'));
  assert.ok(component.includes("t('configurations.design_table.cell_clear_label', {"));
  assert.ok(component.includes("t('configurations.design_table.cell_unsuppress_label', {"));
  assert.ok(component.includes('param: row.name,'));
  assert.ok(component.includes('config: config.name,'));
  assert.equal(
    component.match(/disabled=\{disabled \|\| busy\}/g)?.length,
    10,
    'the edit trigger, edit input, apply, cancel, both cell actions and the export/import inputs and buttons disable while busy',
  );
  assert.equal(component.match(/setSelectedConfig\(/g)?.length, 1, 'config selection only changes in the select');
  assert.equal(component.match(/setSelectedParam\(/g)?.length, 1, 'row selection only changes in the select');
  assert.equal(component.match(/invoke\(/g)?.length, 1, 'cell actions reuse the one command funnel');
});
export { COMPONENT_PATH, CSS_PATH, MANAGER_PATH, MODEL_PATH, PARAMS_PATH, configurations, en, noCjk, physicalLines, selectorsOf, stripComments, wireRow, zh };
