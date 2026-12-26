// ConfigurationManager Design Table contracts (round 110).
//
// The pure pieces are imported and executed: `parseParamListAnswer` normalises
// the host's `rows[].configs` cells, the two `-PARAMETERS CONFIGSET/CONFIGUNSET`
// builders, and the DOM-free cell/format helpers. The component, its manager
// host, its stylesheet and the two catalogs are read as text (the Node runner
// has no JSX loader). The matrix is read-only; overrides are written only by
// the form through the one `cad_command` funnel.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { readCatalog, readModule } from './helpers.ts';
import {
  configSetCommand,
  configUnsetCommand,
  formatParamNumber,
  parseParamListAnswer,
  paramKindKey,
  paramStatusKey,
} from '../src/params/params.ts';
import {
  designTableCell,
  designTableCellStatusKey,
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
      wireRow({ seq: 2, name: 'q', kind: 'number', unit: null, value: 10 }),
      // A non-array field is the same as a missing one.
      wireRow({ seq: 3, name: 'n', kind: 'number', unit: null, value: 1, configs: 'nope' }),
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
      wireRow({ seq: 2, name: 'q', kind: 'number', unit: null, value: 10 }),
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

// ---------------------------------------------------------------------------
// The Design Table component.
// ---------------------------------------------------------------------------

test('DesignTable renders the host matrix read-only and writes only through the form', async () => {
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

  // The override form: two selects, one expression input, set/unset buttons;
  // no document disables the fieldset and nothing is sent; local invalid and
  // host refusals are shown (the latter verbatim) in a live alert.
  assert.equal(component.includes('<fieldset className="design-table__form" disabled={formDisabled}>'), true);
  assert.ok(component.includes('const formDisabled = disabled || busy || configName === \'\' || paramName === \'\';'));
  assert.ok(component.includes('if (disabled) return;'));
  assert.equal((component.match(/<select/g) ?? []).length, 2);
  assert.equal((component.match(/<input/g) ?? []).length, 1);
  assert.ok(component.includes("t('configurations.design_table.expr')"));
  assert.ok(component.includes("placeholder={t('configurations.design_table.expr_placeholder')}"));
  assert.ok(component.includes("t('configurations.design_table.set')"));
  assert.ok(component.includes("t('configurations.design_table.unset')"));
  assert.ok(component.includes("t('configurations.design_table.invalid')"));
  assert.ok(component.includes("t('configurations.design_table.refused')"));
  assert.ok(component.includes('role="alert"'));
  assert.ok(component.includes('accepted !== true'));
  assert.ok(component.includes('setExpression(\'\');'));
  assert.ok(component.includes('onRefresh();'));
  assert.ok(component.includes('if (command === null)'));
});

test('the Design Table model is DOM-free, translation-free and formats with formatParamNumber', async () => {
  const model = stripComments(await readModule(MODEL_PATH));
  assert.ok(model.includes('export function designTableCell('));
  assert.ok(model.includes('export function formatDesignTableCell('));
  assert.ok(model.includes('export function designTableCellStatusKey('));
  assert.ok(model.includes('formatParamNumber(cell.value)'));
  assert.ok(model.includes('paramStatusKey(cell.status)'));
  for (const banned of [
    'document', 'window', 'localStorage', 'sessionStorage', 'indexedDB', 'React', 'useState',
    'invoke', '@tauri-apps', 'fetch(', 'XMLHttpRequest', 'runCommand', 'cad_command', 'localeCompare',
  ]) {
    assert.equal(model.includes(banned), false, `model must not reference ${banned}`);
  }
  assert.doesNotMatch(model, noCjk);
  assert.doesNotMatch(model, /\b(enum|namespace)\b/);
  for (const match of model.matchAll(/from\s+'(\.[^']+)'/g)) {
    assert.match(match[1], /\.(ts|tsx)$/);
  }
});

test('ConfigurationManager passes its one host read into DesignTable below the configuration list', async () => {
  const manager = stripComments(await readModule(MANAGER_PATH));
  assert.ok(manager.includes("import { DesignTable } from './DesignTable.tsx';"));
  assert.ok(manager.includes("import type { ParamConfigRow, ParamRow } from '../../params/params.ts';"));
  assert.ok(manager.includes('const [rows, setRows] = useState<readonly ParamRow[]>([]);'));
  assert.ok(manager.includes('setRows(parsed.rows);'));
  assert.ok(manager.includes('setRows([]);'));
  assert.ok(manager.includes('<DesignTable'));
  assert.ok(manager.includes('configurations={configs}'));
  assert.ok(manager.includes('rows={rows}'));
  assert.ok(manager.includes('active={active}'));
  assert.ok(manager.includes('disabled={documentLabel === null}'));
  assert.ok(manager.includes('onRefresh={() => void load()}'));
  assert.ok(
    manager.indexOf('<DesignTable') > manager.indexOf('</ul>'),
    'the Design Table sits below the configuration list',
  );
  assert.ok(manager.indexOf('<DesignTable') < manager.indexOf("t('configurations.runtime_only')"));
  // The manager keeps its one read and one command funnel; rows are not a
  // second read loop.
  assert.deepEqual(
    [...new Set([...manager.matchAll(/'cad_[a-z_]+'/g)].map(match => match[0]))],
    ["'cad_command'"],
  );
  assert.equal(manager.match(/invoke\(PARAM_LIST_COMMAND\)/g)?.length, 2, 'one initial read and one refresh read');
});

test('the Design Table stylesheet is mechanical-scoped and bounded', async () => {
  const component = stripComments(await readModule(COMPONENT_PATH));
  const css = await readModule(CSS_PATH);
  assert.ok(component.includes("import './mechanical-design-table.css';"));
  const clean = css.replace(/\/\*[\s\S]*?\*\//g, '');
  const selectors = selectorsOf(css);
  assert.ok(selectors.length >= 8);
  for (const selector of selectors) {
    for (const part of selector.split(',')) {
      assert.ok(
        part.trim().startsWith(':root[data-domain="mechanical"]'),
        `unscoped selector: ${part.trim()}`,
      );
    }
  }
  for (const className of [
    '.design-table__scroll',
    '.design-table__matrix',
    '.design-table__cell.is-overridden',
    '.design-table__cell.is-suppressed',
    '.design-table__form:disabled',
    '.design-table__field select',
    '.design-table__field input',
  ]) {
    assert.ok(clean.includes(className), `stylesheet styles ${className}`);
  }
  assert.match(clean, /max-height:\s*\d+px/);
  assert.match(clean, /overflow:\s*auto/);
  assert.doesNotMatch(
    clean,
    /SolidWorks|SOLIDWORKS|Dassault|3DS|help\.solidworks\.com|url\(|data:image|@import|未实现|尚未实现|not implemented|\bpending\b|\bADR\b|\bcontract\b|\bstub\b|\bTODO\b|\bplaceholder\b|2026|2027/i,
  );
  assert.doesNotMatch(clean, /https?:|@media|@font-face|@keyframes|\b(cad_|runCommand|addEventListener|onclick)\b/);
});

// ---------------------------------------------------------------------------
// The catalogs.
// ---------------------------------------------------------------------------

test('both catalogs carry the same Design Table keys with the requested copy', () => {
  assert.deepEqual(Object.keys(zh).sort(), Object.keys(en).sort());
  const expected = {
    'configurations.design_table.heading': ['设计表', 'Design Table'],
    'configurations.design_table.hint': [
      '行为参数，列为命名配置；单元格是该配置下的有效值。已覆盖或已抑制的单元格带有标记。在下方表单中写入或清除覆盖（经 -PARAMETERS CONFIGSET / CONFIGUNSET）。',
      'Rows are parameters and columns are named configurations; a cell is the effective value under that configuration. Overridden or suppressed cells carry a marker. Write or clear an override in the form below (through -PARAMETERS CONFIGSET / CONFIGUNSET).',
    ],
    'configurations.design_table.empty': [
      '还没有配置；先创建配置后再编辑覆盖。',
      'No configurations yet; create a configuration before editing overrides.',
    ],
    'configurations.design_table.empty_rows': [
      '还没有参数；先创建参数后再填写覆盖。',
      'No parameters yet; create a parameter before filling in overrides.',
    ],
    'configurations.design_table.no_document': [
      '没有打开的文档，设计表不可用。',
      'No document is open, so the Design Table is unavailable.',
    ],
    'configurations.design_table.matrix': [
      '参数与配置的有效值矩阵',
      'Effective values of parameters in configurations',
    ],
    'configurations.design_table.column.param': ['参数', 'Parameter'],
    'configurations.design_table.column.config': ['配置', 'Configuration'],
    'configurations.design_table.active': ['（活动）', '(active)'],
    'configurations.design_table.expr': ['表达式', 'Expression'],
    'configurations.design_table.expr_placeholder': ['例如 25 或 r * 2 + 1', 'e.g. 25 or r * 2 + 1'],
    'configurations.design_table.invalid': [
      '请选择配置和参数，并输入表达式。',
      'Choose a configuration and a parameter, and enter an expression.',
    ],
    'configurations.design_table.set': ['设置覆盖', 'Set override'],
    'configurations.design_table.unset': ['清除覆盖', 'Clear override'],
    'configurations.design_table.refused': ['参数覆盖被拒绝。', 'The parameter override was refused.'],
  };
  for (const [key, [zhCopy, enCopy]] of Object.entries(expected)) {
    assert.equal(zh[key], zhCopy, `zh-CN ${key}`);
    assert.equal(en[key], enCopy, `en ${key}`);
  }
  for (const catalog of [zh, en]) {
    assert.deepEqual(
      Object.keys(catalog).filter(key => key.startsWith('configurations.design_table.')).sort(),
      Object.keys(expected).sort(),
      'exactly these Design Table keys exist',
    );
  }
});

test('the Design Table files stay within the code-file size gate', async () => {
  for (const [name, text] of [
    ['DesignTable.tsx', await readModule(COMPONENT_PATH)],
    ['design-table.ts', await readModule(MODEL_PATH)],
    ['ConfigurationManager.tsx', await readModule(MANAGER_PATH)],
    ['params.ts', await readModule(PARAMS_PATH)],
    ['mechanical-design-table.css', await readModule(CSS_PATH)],
    ['design-table.test.ts', await readFile(new URL('./design-table.test.ts', import.meta.url), 'utf8')],
  ]) {
    assert.ok(physicalLines(text) <= 1000, `${name} is ${physicalLines(text)} lines`);
  }
});
