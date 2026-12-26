// ConfigurationManager Design Table contracts (rounds 110-112, 123).
//
// The pure pieces are imported and executed: `parseParamListAnswer` normalises
// the host's `rows[].configs` cells, the `-PARAMETERS CONFIGSET/CONFIGUNSET/
// CONFIGSUPPRESS/CONFIGUNSUPPRESS` builders, and the DOM-free cell/format
// helpers plus the `DESIGNTABLEEXPORT` path builder. The component, its manager
// host, its stylesheet and the two catalogs are read as text (the Node runner
// has no JSX loader). Cell values are edited inline (or cleared/unsuppressed)
// and the table is exported only through the one `cad_command` funnel; the
// matrix itself still comes from the parent's host read.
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

test('DesignTable edits one non-suppressed cell inline through the same CONFIGSET funnel', async () => {
  const component = stripComments(await readModule(COMPONENT_PATH));

  // `run` reports whether the write was accepted (boolean), so inline editing
  // closes only on a real accepted command and keeps the input on refusal.
  assert.ok(component.includes('const run = async ('));
  assert.ok(component.includes('command: string | null,'));
  assert.ok(component.includes("invalidKey = 'configurations.design_table.invalid',"));
  assert.ok(component.includes('): Promise<boolean> => {'));
  assert.ok(component.includes('if (disabled) return false;'));
  assert.ok(component.includes('setError(t(invalidKey));'));
  assert.equal(component.match(/return true;/g)?.length, 1, 'only the accepted branch returns true');
  assert.ok(component.includes('return false;'));
  assert.ok(component.includes('setExpression(\'\');'), 'success still clears the form expression');
  assert.ok(component.includes('onRefresh();'), 'success still asks the parent to re-read');

  // Inline editing owns its own state and never changes the form's selection.
  assert.ok(component.includes(
    'const [editing, setEditing] = useState<{ config: string; param: string } | null>(null);',
  ));
  assert.ok(component.includes("const [editText, setEditText] = useState('');"));
  assert.equal(component.match(/setSelectedConfig\(/g)?.length, 1, 'config selection only changes in the select');
  assert.equal(component.match(/setSelectedParam\(/g)?.length, 1, 'row selection only changes in the select');

  // The edit trigger is offered on a cell that exists and is not suppressed
  // (inherited/overridden), uses the {param}/{config} label, and switches the
  // single editing target while re-seeding the text.
  assert.ok(component.includes('const editable = designTableCellEditable(cell);'));
  assert.ok(component.includes('const editingThis = editing !== null'));
  assert.ok(component.includes('&& editing.config === config.name'));
  assert.ok(component.includes('&& editing.param === row.name;'));
  assert.ok(component.includes('{editable && !editingThis ? ('));
  assert.ok(component.includes('className="design-table__cell-edit"'));
  assert.ok(component.includes("{t('configurations.design_table.edit')}"));
  assert.ok(component.includes('setEditing({ config: config.name, param: row.name });'));
  assert.ok(component.includes('setEditText(designTableCellEditSeed(cell));'));

  // The editing cell renders one input plus Apply/Cancel; both the label on the
  // trigger and the input carry the same translated placeholder.
  assert.ok(component.includes('{editingThis ? ('));
  assert.ok(component.includes('className="design-table__edit-actions"'));
  assert.ok(component.includes('className="design-table__edit-input"'));
  assert.ok(component.includes('value={editText}'));
  assert.ok(component.includes('onChange={event => setEditText(event.currentTarget.value)}'));
  assert.ok(component.includes("{t('configurations.design_table.edit_apply')}"));
  assert.ok(component.includes("{t('configurations.design_table.edit_cancel')}"));
  assert.equal(
    component.match(/t\('configurations\.design_table\.cell_edit_label', \{/g)?.length,
    2,
    'edit trigger and edit input both name the cell',
  );
  assert.ok(component.includes('param: row.name,'));
  assert.ok(component.includes('config: config.name,'));

  // Enter applies, Escape cancels without bubbling; both prevent the default.
  assert.equal(component.match(/if \(event\.key === 'Enter'\)/g)?.length, 2, 'form input and edit input apply on Enter');
  assert.ok(component.includes("} else if (event.key === 'Escape') {"));
  assert.ok(component.includes('event.stopPropagation();'));
  assert.equal(component.match(/event\.preventDefault\(\);/g)?.length, 3, 'Enter twice and Escape once');
  assert.ok(component.includes('void applyEdit();'));
  assert.ok(component.includes('cancelEdit();'));

  // Apply builds CONFIGSET for the editing cell (not the form selection), goes
  // through `run`, and clears editing only when accepted. Cancel never runs.
  assert.ok(component.includes('const applyEdit = async (): Promise<void> => {'));
  assert.ok(component.includes('const command = configSetCommand(editing.config, editing.param, editText);'));
  assert.ok(component.includes('const accepted = await run(command);'));
  assert.ok(component.includes('if (accepted) setEditing(null);'));
  assert.ok(component.includes('const cancelEdit = (): void => {'));
  const cancelMatch = component.match(/const cancelEdit = \(\): void => \{[\s\S]*?\n  \};/);
  assert.ok(cancelMatch, 'the cancel handler is present');
  assert.ok(cancelMatch[0].includes('setEditing(null);'));
  assert.equal(cancelMatch[0].includes('run('), false, 'cancel never dispatches');
  assert.equal(cancelMatch[0].includes('configSetCommand'), false, 'cancel never builds a command');

  // Disabled/busy guard: trigger, input, apply and cancel all disable, and the
  // suppressed cell keeps only its unsuppress action (no edit trigger).
  assert.equal(
    component.match(/disabled=\{disabled \|\| busy\}/g)?.length,
    10,
    'edit trigger, edit input, apply, cancel, both cell actions and the export/import inputs and buttons disable while busy',
  );
  assert.ok(component.includes("cell !== null && cell.status === 'suppressed'"));
  assert.ok(component.includes("t('configurations.design_table.unsuppress')"));

  // One funnel, no storage, no network, no hard-coded copy.
  assert.equal(component.match(/invoke\(/g)?.length, 1, 'inline editing reuses the one command funnel');
  assert.equal(component.includes('localStorage'), false);
  assert.equal(component.includes('sessionStorage'), false);
  assert.equal(component.includes('fetch('), false);
  assert.equal(component.includes('XMLHttpRequest'), false);
  assert.doesNotMatch(component, noCjk);
});

test('designTableExportCommand builds one whitespace-free DESIGNTABLEEXPORT path token', () => {
  assert.equal(designTableExportCommand('out.csv'), 'DESIGNTABLEEXPORT out.csv');
  assert.equal(
    designTableExportCommand('  /tmp/out.csv  '),
    'DESIGNTABLEEXPORT /tmp/out.csv',
    'leading and trailing whitespace is trimmed',
  );
  assert.equal(
    designTableExportCommand('MyTable.CSV'),
    'DESIGNTABLEEXPORT MyTable.CSV',
    'the typed spelling and case are preserved',
  );
  // The host argument parser admits one non-empty token with no whitespace;
  // empty, multi-token and control-character paths are refused locally.
  for (const path of [
    '',
    '   ',
    'out.csv extra',
    ' out csv ',
    'a\tb.csv',
    'a\nb.csv',
    'a\rb.csv',
    'a\u0000b.csv',
    'a\u0007b.csv',
    'a\u007fb.csv',
    'a\u0085b.csv',
    'a\u00a0b.csv',
  ]) {
    assert.equal(designTableExportCommand(path), null, JSON.stringify(path));
  }
});

test('DesignTable adds an export row that dispatches DESIGNTABLEEXPORT through the same funnel', async () => {
  const component = stripComments(await readModule(COMPONENT_PATH));

  // The helper and the one shared funnel: local invalid paths become null and
  // are shown with the export-specific key; accepted lines still go through the
  // single `invoke('cad_command', …)` call in `run`.
  assert.ok(component.includes('designTableExportCommand,'));
  assert.ok(component.includes("const [exportPath, setExportPath] = useState('');"));
  assert.ok(component.includes('const exportTable = async (): Promise<void> => {'));
  const handler = component.match(/const exportTable = async \(\): Promise<void> => \{[\s\S]*?\n  \};/);
  assert.ok(handler, 'the export handler is present');
  assert.ok(handler[0].includes('const command = designTableExportCommand(exportPath);'));
  assert.ok(handler[0].includes("await run(command, 'configurations.design_table.export_invalid');"));
  assert.equal(handler[0].includes('onRefresh'), false, 'the shared funnel refreshes on success');
  assert.equal(handler[0].includes('invoke('), false, 'the export handler reuses the one funnel');
  assert.equal(component.match(/invoke\(/g)?.length, 1, 'export reuses the one command funnel');
  assert.equal(
    component.match(/await run\(command, 'configurations\.design_table\.export_invalid'\)/g)?.length,
    1,
  );
  assert.equal(component.match(/setExportPath\(/g)?.length, 1, 'the path only changes in the input');
  assert.equal(component.includes("setExportPath('')"), false, 'a successful export keeps the typed path');
  assert.equal(component.includes('localStorage'), false);
  assert.equal(component.includes('fetch('), false);
  assert.doesNotMatch(component, noCjk);

  // The export row sits below the form and above the shared error alert: one
  // labelled text input (placeholder, no spell check) plus one export button.
  const exportStart = component.indexOf('<div className="design-table__export">');
  assert.ok(exportStart !== -1, 'the export row exists');
  assert.ok(exportStart > component.indexOf('</fieldset>'), 'the export row follows the override form');
  assert.ok(exportStart < component.indexOf('role="alert"'), 'the export row precedes the error alert');
  const exportEnd = component.indexOf('</div>', exportStart);
  const exportBlock = component.slice(exportStart, exportEnd);
  assert.equal((exportBlock.match(/<input/g) ?? []).length, 1);
  assert.ok(exportBlock.includes('type="text"'));
  assert.ok(exportBlock.includes("placeholder={t('configurations.design_table.export_placeholder')}"));
  assert.ok(exportBlock.includes("aria-label={t('configurations.design_table.export_label')}"));
  assert.ok(exportBlock.includes('spellCheck={false}'));
  assert.ok(exportBlock.includes('value={exportPath}'));
  assert.ok(exportBlock.includes('onChange={event => setExportPath(event.currentTarget.value)}'));
  assert.equal(
    (exportBlock.match(/disabled=\{disabled \|\| busy\}/g) ?? []).length,
    2,
    'the export input and button disable with disabled || busy',
  );
  assert.ok(exportBlock.includes('className="assembly-mates__apply-button"'));
  assert.ok(exportBlock.includes('onClick={() => void exportTable()}'));
  assert.ok(exportBlock.includes("{t('configurations.design_table.export_button')}"));
  assert.equal(
    component.match(/t\('configurations\.design_table\.export_label'\)/g)?.length,
    2,
    'the label span and the input aria-label name the export file',
  );
  assert.equal(
    component.match(/t\('configurations\.design_table\.export_button'\)/g)?.length,
    1,
  );
});

test('the Design Table model is DOM-free, translation-free and formats with formatParamNumber', async () => {
  const model = stripComments(await readModule(MODEL_PATH));
  assert.ok(model.includes('export function designTableCell('));
  assert.ok(model.includes('export function formatDesignTableCell('));
  assert.ok(model.includes('export function designTableCellStatusKey('));
  assert.ok(model.includes('export function designTableCellEditable('));
  assert.ok(model.includes('export function designTableCellEditSeed('));
  assert.ok(model.includes('export function designTableExportCommand('));
  assert.ok(model.includes('formatParamNumber(value)'));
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
    '.design-table__cell-action',
    '.design-table__cell-edit',
    '.design-table__edit-actions',
    '.design-table__edit-input',
    '.design-table__form:disabled',
    '.design-table__field select',
    '.design-table__field input',
    '.design-table__export',
    '.design-table__import',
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
      '行为参数，列为命名配置；单元格是该配置下的有效值。未抑制的单元格可点击“编辑”就地修改并写回该配置的覆盖；已覆盖或已抑制的单元格带有标记，并可直接在单元格内清除覆盖或取消抑制。在下方表单中写入或清除覆盖、抑制或取消抑制（经 -PARAMETERS CONFIGSET / CONFIGUNSET / CONFIGSUPPRESS / CONFIGUNSUPPRESS）。面板底部的导出行可把设计表导出为 CSV 文件（路径为不含空格的单个文件名）。导入行可把 CSV 文件导入为设计表（路径为不含空格的单个文件名）。',
      'Rows are parameters and columns are named configurations; a cell is the effective value under that configuration. A non-suppressed cell can be edited inline with the Edit button, which writes an override for that configuration; overridden or suppressed cells carry a marker and an inline action to clear the override or unsuppress. Use the form below to write or clear an override, or to suppress or unsuppress (through -PARAMETERS CONFIGSET / CONFIGUNSET / CONFIGSUPPRESS / CONFIGUNSUPPRESS). The export row at the bottom exports the design table to a CSV file (the path is a single file name without spaces). The import row imports a CSV file as the design table (the path is a single file name without spaces).',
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
    'configurations.design_table.base_column': ['基值', 'Base'],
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
    'configurations.design_table.suppress': ['抑制', 'Suppress'],
    'configurations.design_table.unsuppress': ['取消抑制', 'Unsuppress'],
    'configurations.design_table.cell_clear_label': [
      '清除 {param} 在 {config} 的覆盖',
      'Clear the override of {param} in {config}',
    ],
    'configurations.design_table.cell_unsuppress_label': [
      '取消抑制 {param} 在 {config}',
      'Unsuppress {param} in {config}',
    ],
    'configurations.design_table.edit': ['编辑', 'Edit'],
    'configurations.design_table.edit_apply': ['应用', 'Apply'],
    'configurations.design_table.edit_cancel': ['取消', 'Cancel'],
    'configurations.design_table.cell_edit_label': [
      '编辑 {param} 在 {config} 的值',
      'Edit {param} in {config}',
    ],
    'configurations.design_table.export_label': ['导出文件', 'Export file'],
    'configurations.design_table.export_placeholder': ['文件名.csv', 'file.csv'],
    'configurations.design_table.export_button': ['导出设计表（CSV）', 'Export design table (CSV)'],
    'configurations.design_table.export_invalid': [
      '导出路径无效：请输入不含空格的文件名。',
      'The export path is invalid: enter a file name without spaces.',
    ],
    'configurations.design_table.import_label': ['导入文件', 'Import file'],
    'configurations.design_table.import_placeholder': ['文件名.csv', 'file.csv'],
    'configurations.design_table.import_button': ['导入设计表（CSV）', 'Import design table (CSV)'],
    'configurations.design_table.import_invalid': [
      '导入路径无效：请输入不含空格的文件名。',
      'The import path is invalid: enter a file name without spaces.',
    ],
  };
  assert.equal(Object.keys(expected).length, 32, '32 Design Table keys');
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
