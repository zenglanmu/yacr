// ConfigurationManager Design Table base-column contracts (round 127).
//
// The matrix carries a read-only base value column between the parameter label
// and the named configuration columns. The pure column/format helpers are
// imported and executed; the component, its stylesheet and the two catalogs are
// read as text (the Node runner has no JSX loader).
import test from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { readCatalog, readModule } from './helpers.ts';
import { formatParamNumber, parseParamListAnswer } from '../src/params/params.ts';
import {
  designTableColumns,
  formatDesignTableBase,
  formatDesignTableCell,
  formatDesignTableNumber,
} from '../src/domains/mechanical/design-table.ts';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');

const COMPONENT_PATH = 'domains/mechanical/DesignTable.tsx';
const MODEL_PATH = 'domains/mechanical/design-table.ts';
const CSS_PATH = 'domains/mechanical/mechanical-design-table.css';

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

function configurations() {
  return [
    { name: 'Thin', parent: null, description: '', active: true, overrides: 1, suppressed: 0 },
    { name: 'Wide wall', parent: 'Thin', description: '', active: false, overrides: 1, suppressed: 1 },
  ];
}

function row(base, unit = 'mm') {
  return {
    seq: 1,
    name: 'r',
    kind: 'length',
    unit,
    value: 5,
    base,
    status: 'inherited',
    configs: [],
  };
}

test('designTableColumns places the parameter, base and configuration columns in order', () => {
  const [thin, wide] = configurations();
  const kinds = designTableColumns([thin, wide]).map(column => (
    column.kind === 'config' ? `config:${column.config.name}` : column.kind
  ));
  assert.deepEqual(kinds, ['param', 'base', 'config:Thin', 'config:Wide wall']);
  assert.deepEqual(
    designTableColumns([]).map(column => column.kind),
    ['param', 'base'],
    'without named configurations the matrix keeps the parameter and base columns',
  );
  // The configuration column carries the host row itself, so the header can
  // render the active marker without re-looking it up by name.
  const configColumns = designTableColumns([thin])
    .flatMap(column => (column.kind === 'config' ? [column.config] : []));
  assert.equal(configColumns.length, 1);
  assert.equal(configColumns[0].active, true);
});

test('formatDesignTableBase mirrors the configuration cell formatting', () => {
  assert.equal(formatDesignTableBase(row(20)), '20 mm');
  assert.equal(formatDesignTableBase(row(2.5)), '2.5 mm');
  assert.equal(formatDesignTableBase(row(0)), '0 mm');
  assert.equal(formatDesignTableBase(row(-0)), '0 mm');
  assert.equal(formatDesignTableBase(row(-3.25)), '-3.25 mm');
  assert.equal(formatDesignTableBase(row(10, null)), '10');
  assert.equal(formatDesignTableBase(row(6.0, null)), '6');
  assert.equal(formatDesignTableBase(row(1e21, null)), formatParamNumber(1e21));
  // A non-finite base is the same `—` placeholder the configuration cell uses,
  // without the unit suffix.
  assert.equal(formatDesignTableBase(row(Number.NaN)), '\u2014');
  assert.equal(formatDesignTableBase(row(Number.POSITIVE_INFINITY)), '\u2014');
  assert.equal(formatDesignTableBase(row(Number.NEGATIVE_INFINITY, null)), '\u2014');
  // No invented precision: the base and a configuration cell with the same
  // value and unit read identically.
  assert.equal(
    formatDesignTableBase(row(6.0)),
    formatDesignTableCell({ name: 'Thin', value: 6.0, status: 'inherited' }, row(0)),
  );
  assert.equal(formatDesignTableNumber(NaN, row(0)), '\u2014');
});

test('parsed rows keep the base value and fall back to zero when the wire omits it', () => {
  const parsed = parseParamListAnswer({
    active: null,
    configurations: [],
    rows: [
      { seq: 1, name: 'r', kind: 'length', unit: 'mm', value: 5, base: 20, status: 'inherited' },
      { seq: 2, name: 'q', kind: 'number', unit: null, value: 1, base: Number.NaN, status: 'inherited' },
      { seq: 3, name: 's', kind: 'number', unit: null, value: 1, status: 'inherited' },
    ],
    total: 3,
  });
  assert.equal(parsed.rows[0].base, 20);
  assert.equal(formatDesignTableBase(parsed.rows[0]), '20 mm');
  assert.equal(parsed.rows[1].base, 0);
  assert.equal(parsed.rows[2].base, 0);
});

test('DesignTable renders the read-only base column between parameters and configurations', async () => {
  const component = stripComments(await readModule(COMPONENT_PATH));
  const model = stripComments(await readModule(MODEL_PATH));

  // Helpers live in the DOM-free model.
  assert.ok(model.includes('export function designTableColumns('));
  assert.ok(model.includes('export function formatDesignTableBase('));
  assert.ok(model.includes('export function formatDesignTableNumber('));
  assert.ok(component.includes('designTableColumns,'));
  assert.ok(component.includes('formatDesignTableBase,'));

  // The header column order: parameter label, base header, then configurations.
  const thead = component.slice(component.indexOf('<thead>'), component.indexOf('</thead>'));
  assert.ok(thead.includes('designTableColumns(configurations)'));
  const paramBranchAt = thead.indexOf("column.kind === 'param'");
  const baseBranchAt = thead.indexOf("column.kind === 'base'");
  const configBranchAt = thead.indexOf('const config = column.config;');
  assert.ok(paramBranchAt !== -1 && baseBranchAt !== -1 && configBranchAt !== -1);
  assert.ok(paramBranchAt < baseBranchAt && baseBranchAt < configBranchAt);
  const paramBranch = thead.slice(paramBranchAt, baseBranchAt);
  const baseBranch = thead.slice(baseBranchAt, configBranchAt);
  assert.ok(paramBranch.includes("t('configurations.design_table.column.param')"));
  assert.ok(baseBranch.includes("t('configurations.design_table.base_column')"));
  assert.ok(baseBranch.includes('className="design-table__base-head"'));
  assert.ok(baseBranch.includes('scope="col"'));
  assert.equal(baseBranch.includes('<input'), false, 'the base header has no edit control');

  // The body: parameter label, one base `<td>`, then the configuration cells.
  const tbody = component.slice(component.indexOf('<tbody>'), component.indexOf('</tbody>'));
  const paramCellAt = tbody.indexOf('<th scope="row" className="design-table__param">');
  const baseCellAt = tbody.indexOf('<td className="design-table__base-cell">');
  const configCellsAt = tbody.indexOf('configurations.map(config =>');
  assert.ok(paramCellAt !== -1 && baseCellAt !== -1 && configCellsAt !== -1);
  assert.ok(paramCellAt < baseCellAt && baseCellAt < configCellsAt);
  const baseCell = tbody.slice(baseCellAt, configCellsAt);
  assert.ok(baseCell.includes('{formatDesignTableBase(row)}'));
  assert.ok(baseCell.includes('design-table__value'));
  for (const banned of ['<input', '<button', 'onChange', 'onClick', 'onKeyDown', 'disabled', 'editable']) {
    assert.equal(baseCell.includes(banned), false, `the base cell is read-only (${banned})`);
  }

  // One base header and one base cell per row template; no new edit inputs.
  assert.equal(component.match(/design-table__base-head/g)?.length, 1);
  assert.equal(component.match(/design-table__base-cell/g)?.length, 1);
  assert.equal((component.match(/<input/g) ?? []).length, 4);
  assert.equal(component.match(/disabled=\{disabled \|\| busy\}/g)?.length, 10);

  // With no named configurations the empty hint stays, and the matrix still
  // renders the parameter and base columns (the configuration map is empty).
  assert.ok(component.includes('{configurations.length === 0 ? ('));
  assert.ok(component.includes("t('configurations.design_table.empty')"));
  assert.ok(
    component.indexOf('{configurations.length === 0 ? (')
      < component.indexOf('<div className="design-table__scroll">'),
  );
  assert.ok(component.includes('rows.length === 0 ?'));
  assert.ok(component.includes("t('configurations.design_table.empty_rows')"));

  assert.doesNotMatch(component, noCjk);
  assert.doesNotMatch(component, /\b(enum|namespace)\b/);
  for (const match of component.matchAll(/from\s+'(\.[^']+)'/g)) {
    assert.match(match[1], /\.(ts|tsx)$/);
  }
});

test('the stylesheet keeps the base column classes mechanical-scoped', async () => {
  const css = await readModule(CSS_PATH);
  const clean = css.replace(/\/\*[\s\S]*?\*\//g, '');
  assert.ok(clean.includes('.design-table__base-head'));
  assert.ok(clean.includes('.design-table__base-cell'));
  for (const selector of selectorsOf(css)) {
    for (const part of selector.split(',')) {
      assert.ok(
        part.trim().startsWith(':root[data-domain="mechanical"]'),
        `unscoped selector: ${part.trim()}`,
      );
    }
  }
});

test('both catalogs carry the base column key with the requested copy', () => {
  assert.deepEqual(Object.keys(zh).sort(), Object.keys(en).sort());
  assert.equal(zh['configurations.design_table.base_column'], '基值');
  assert.equal(en['configurations.design_table.base_column'], 'Base');
  assert.notEqual(zh['configurations.design_table.base_column'], en['configurations.design_table.base_column']);
  for (const catalog of [zh, en]) {
    const keys = Object.keys(catalog).filter(key => key.startsWith('configurations.design_table.')).sort();
    assert.equal(keys.length, 32, '32 Design Table keys, including the base column');
    assert.ok(keys.includes('configurations.design_table.base_column'));
  }
});

test('the Design Table base-column files stay within the code-file size gate', async () => {
  for (const [name, text] of [
    ['DesignTable.tsx', await readModule(COMPONENT_PATH)],
    ['design-table.ts', await readModule(MODEL_PATH)],
    ['mechanical-design-table.css', await readModule(CSS_PATH)],
    [
      'design-table-base-column.test.ts',
      await readFile(new URL('./design-table-base-column.test.ts', import.meta.url), 'utf8'),
    ],
  ]) {
    assert.ok(physicalLines(text) <= 1000, `${name} is ${physicalLines(text)} lines`);
  }
});
