// The mechanical FeatureManager design-tree filter.
//
// The filter is a pure, chrome-local narrowing of the already-read tree
// projection. This suite exercises the pure function and pins the component,
// stylesheet and catalog wiring by reading the source. No DOM, React or host is
// needed, and filtering never reaches the host.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import {
  filterMechanicalRows,
  normaliseMechanicalQuery,
} from '../src/domains/mechanical/tree-filter.ts';

/** Build one mechanical row, defaulting to an applied EXTRUDE at order 0. */
function row(overrides = {}) {
  return {
    kind: 'feature',
    id: 1,
    token: 'extrude',
    status: 'applied',
    order: 0,
    inputs: 1,
    parameters: 1,
    value: 10,
    members: [],
    mirrored: false,
    ...overrides,
  };
}

function ids(rows) {
  return rows.map(entry => entry.id);
}

function placeholders(text) {
  return [...text.matchAll(/\{([A-Za-z_][A-Za-z0-9_]*)\}/g)].map(match => match[1]).sort();
}

function physicalLines(text) {
  return text.endsWith('\n') ? text.slice(0, -1).split('\n').length : text.split('\n').length;
}

const FILTER_KEYS = [
  'mechanical.tree.filter_label',
  'mechanical.tree.filter_placeholder',
  'mechanical.tree.filter_clear',
  'mechanical.tree.filter_no_match',
];

test('an empty or whitespace-only query keeps every row in its original order', () => {
  const rows = [
    row({ id: 9, token: 'solid', kind: 'body', status: 'ready' }),
    row({ id: 1, token: 'extrude' }),
    row({ id: 4, token: 'revolve' }),
  ];

  assert.deepEqual(filterMechanicalRows(rows, ''), rows);
  assert.deepEqual(filterMechanicalRows(rows, '   '), rows);
  assert.notEqual(filterMechanicalRows(rows, ''), rows, 'the result is a fresh array');
  assert.deepEqual(ids(rows), [9, 1, 4], 'the input array is unchanged');
});

test('the query is trimmed and matched case-insensitively', () => {
  const rows = [
    row({ id: 1, token: 'extrude' }),
    row({ id: 2, token: 'revolve' }),
    row({ id: 3, token: 'solid', kind: 'body', status: 'ready' }),
  ];

  assert.deepEqual(ids(filterMechanicalRows(rows, '  EXTR  ')), [1]);
  assert.deepEqual(ids(filterMechanicalRows(rows, 'ReVoLvE')), [2]);
  assert.deepEqual(ids(filterMechanicalRows(rows, '  SoLiD  ')), [3]);
  assert.equal(normaliseMechanicalQuery('  AbC  '), 'abc');
});

test('matching covers kind, token and status as well as the displayed label', () => {
  const rows = [
    row({ id: 1, kind: 'body', token: 'solid', status: 'ready' }),
    row({ id: 2, status: 'suppressed' }),
    row({ id: 3, token: 'sketch', kind: 'sketch', status: 'ready' }),
  ];

  assert.deepEqual(ids(filterMechanicalRows(rows, 'body')), [1]);
  assert.deepEqual(ids(filterMechanicalRows(rows, 'suppressed')), [2]);
  assert.deepEqual(ids(filterMechanicalRows(rows, 'SKETCH')), [3]);
});

test('the displayed label can be searched in another locale', () => {
  const rows = [
    row({ id: 1, token: 'extrude' }),
    row({ id: 2, token: 'revolve' }),
  ];
  const labels = { extrude: '拉伸', revolve: '旋转' };
  const labelOf = entry => labels[entry.token];

  assert.deepEqual(ids(filterMechanicalRows(rows, '拉伸', labelOf)), [1]);
  assert.deepEqual(ids(filterMechanicalRows(rows, ' 旋转 ', labelOf)), [2]);
  assert.deepEqual(
    filterMechanicalRows(rows, '拉伸'),
    [],
    'without the translated label the Chinese query matches no machine token',
  );
});

test('a query with no matching row returns an empty list', () => {
  const rows = [row({ id: 1 }), row({ id: 2, token: 'revolve' })];
  assert.deepEqual(filterMechanicalRows(rows, 'does-not-exist'), []);
  assert.deepEqual(filterMechanicalRows(rows, '不存在的名称', entry => entry.token), []);
});

test('filtering preserves order and duplicates and never mutates the input', () => {
  const rows = [
    row({ id: 9, token: 'extrude' }),
    row({ id: 4, token: 'revolve' }),
    row({ id: 2, token: 'extrude' }),
  ];
  const snapshot = JSON.stringify(rows);

  assert.deepEqual(ids(filterMechanicalRows(rows, 'extrude')), [9, 2]);
  assert.equal(JSON.stringify(rows), snapshot, 'input rows are untouched');

  const shared = rows[0];
  const duplicated = [shared, shared];
  assert.deepEqual(ids(filterMechanicalRows(duplicated, 'extrude')), [9, 9]);
});

test('MechanicalTree wires local query state, the filter input and a clear control', async () => {
  const source = await readModule('domains/mechanical/MechanicalTree.tsx');

  assert.match(source, /const \[query, setQuery\] = useState\(''\);/);
  assert.match(source, /<Icon name="filter" size=\{12\} \/>/);
  assert.match(source, /className="sw-tree__filter-input"/);
  assert.match(source, /value=\{query\}/);
  assert.match(source, /placeholder=\{t\('mechanical\.tree\.filter_placeholder'\)\}/);
  assert.match(source, /aria-label=\{t\('mechanical\.tree\.filter_label'\)\}/);
  assert.match(source, /onChange=\{event => setQuery\(event\.currentTarget\.value\)\}/);
  assert.match(source, /className="sw-tree__filter-clear"/);
  assert.match(source, /disabled=\{query === ''\}/);
  assert.match(source, /title=\{t\('mechanical\.tree\.filter_clear'\)\}/);
  assert.match(source, /onClick=\{\(\) => setQuery\(''\)\}/);
  assert.match(source, /event\.key === 'Escape'[\s\S]{0,120}setQuery\(''\);/);
  assert.match(source, /import '\.\/mechanical-manager\.css';/);
});

test('MechanicalTree filters the derived groups but keeps original rows for emptiness', async () => {
  const source = await readModule('domains/mechanical/MechanicalTree.tsx');

  assert.match(source, /const rows = state\.tree\?\.rows \?\? \[\];/);
  assert.match(source, /const filteredRows = filterMechanicalRows\(rows, query/);
  assert.match(source, /const components = filteredRows\.filter\(/);
  assert.equal(
    (source.match(/\brows\.filter\(/g) ?? []).length,
    1,
    'only the rollback bar reads the complete rows; render groups use the filtered rows',
  );
  assert.match(
    source,
    /const allFeatures = rows\.filter\(row => row\.kind === 'feature'\);/,
    'the rollback position uses the complete host feature rows',
  );
  assert.match(source, /shown: filteredRows\.length/);
  assert.match(source, /rows\.length === 0/);
  assert.match(source, /rows\.length > 0 && filteredRows\.length === 0/);
  assert.match(source, /t\('mechanical\.tree\.filter_no_match'\)/);
  assert.match(source, /t\('mechanical\.tree\.no_rows'\)/);
});

test('switching documents resets the query after the existing hooks', async () => {
  const source = await readModule('domains/mechanical/MechanicalTree.tsx');
  const readEffectEnd = source.indexOf('}, [documentLabel, entityCount, commandCount, nonce]);');
  const resetEffectEnd = source.indexOf('}, [documentLabel]);');
  const resetEffectStart = source.lastIndexOf('useEffect', resetEffectEnd);

  assert.ok(readEffectEnd > 0, 'the existing read effect is intact');
  assert.ok(resetEffectEnd > readEffectEnd, 'the reset effect follows the existing hooks');
  assert.ok(resetEffectStart > readEffectEnd);
  assert.match(source.slice(resetEffectStart, resetEffectEnd), /setQuery\(''\);/);
  assert.ok(
    source.indexOf('const [query, setQuery] = useState') < resetEffectStart,
    'query state is declared with the other hooks',
  );
  assert.ok(
    resetEffectEnd < source.indexOf('const rows = state.tree?.rows ?? [];'),
    'the reset effect runs before the rows are derived',
  );
});

test('filtering adds no IPC command and no persistent storage', async () => {
  const source = await readModule('domains/mechanical/MechanicalTree.tsx');
  const filterModule = await readModule('domains/mechanical/tree-filter.ts');

  const commands = [...source.matchAll(/invoke\('([^']+)'/g)].map(match => match[1]);
  assert.deepEqual([...new Set(commands)].sort(), ['cad_command', 'cad_select_entities']);
  assert.doesNotMatch(source, /localStorage|sessionStorage|indexedDB/);
  assert.doesNotMatch(filterModule, /invoke\(|cad_[a-z_]+|localStorage|sessionStorage|indexedDB|fetch\(/);
});

test('both catalogs carry the filter keys with matching placeholders and neutral copy', async () => {
  const [zh, en] = await Promise.all([readCatalog('zh-CN'), readCatalog('en')]);

  assert.deepEqual(Object.keys(zh).sort(), Object.keys(en).sort());
  for (const key of FILTER_KEYS) {
    assert.equal(typeof zh[key], 'string', `zh-CN is missing ${key}`);
    assert.equal(typeof en[key], 'string', `en is missing ${key}`);
    assert.ok(zh[key].length > 0 && en[key].length > 0, `${key} is empty`);
    assert.deepEqual(placeholders(zh[key]), placeholders(en[key]), `${key} placeholders differ`);
    for (const value of [zh[key], en[key]]) {
      assert.doesNotMatch(value, /solidworks|sketchup|revit|autocad/i);
      assert.doesNotMatch(value, /未实现|pending|宿主|host|not implemented/i);
    }
  }
});

test('the filter stylesheet is mechanical-scoped and imported by the tree', async () => {
  const css = await readModule('domains/mechanical/mechanical-manager.css');
  const stripped = css.replace(/\/\*[\s\S]*?\*\//g, '');
  const selectors = stripped
    .split('}')
    .map(block => block.split('{')[0].trim())
    .filter(Boolean);

  assert.ok(selectors.length > 0, 'the stylesheet has rules');
  for (const selector of selectors) {
    for (const part of selector.split(',')) {
      assert.ok(
        part.trim().startsWith(':root[data-domain="mechanical"]'),
        `${part.trim()} is not scoped to the mechanical domain`,
      );
    }
  }
  assert.match(stripped, /\.sw-tree__filter\b/);
  assert.match(stripped, /\.sw-tree__filter-input\b/);
  assert.match(stripped, /\.sw-tree__filter-clear\b/);
  assert.match(stripped, /\.sw-tray__tab\b/);
  assert.doesNotMatch(css, /solidworks|sketchup|revit|autocad|https?:\/\//i);
  assert.doesNotMatch(css, /未实现|pending|宿主|host/i);
});

test('the existing manager tabs and command entrypoints remain reachable', async () => {
  const traySource = await readModule('domains/ui/DomainTray.tsx');
  const managerTabs = await readModule('domains/mechanical/manager-tabs.ts');
  for (const id of [
    'mechanical.tree',
    'mechanical.properties',
    'mechanical.configurations',
    'mechanical.display',
  ]) {
    assert.ok(managerTabs.includes(`id: '${id}'`), `the ${id} manager tab is still present in the shared data`);
  }
  for (const id of ['mechanical.mates', '__drawing']) {
    assert.ok(traySource.includes(`id: '${id}'`), `the ${id} secondary manager tab is still present`);
  }
});

test('the touched mechanical files stay under the code-file ceiling', async () => {
  const files = [
    ['domains/mechanical/MechanicalTree.tsx', await readModule('domains/mechanical/MechanicalTree.tsx')],
    ['domains/mechanical/tree-filter.ts', await readModule('domains/mechanical/tree-filter.ts')],
    ['domains/mechanical/tree.ts', await readModule('domains/mechanical/tree.ts')],
    ['domains/mechanical/mechanical-manager.css', await readModule('domains/mechanical/mechanical-manager.css')],
    ['domains/ui/DomainTray.tsx', await readModule('domains/ui/DomainTray.tsx')],
  ];
  for (const [name, text] of files) {
    const lines = physicalLines(text);
    assert.ok(lines > 0 && lines <= 1000, `${name} is ${lines} lines`);
  }
});
