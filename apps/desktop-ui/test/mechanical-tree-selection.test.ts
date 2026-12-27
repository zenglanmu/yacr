// The mechanical FeatureManager tree selection projection.
//
// The pure helper maps the real selected entity id from `cad_status.selection`
// onto one tree row key, without letting a feature row that shares a body's
// target id steal the highlight. The component, stylesheet and catalog source
// contracts are pinned by reading the shipped modules; no DOM, React or host is
// involved.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readModule } from './helpers.ts';
import {
  mechanicalRowKey,
  mechanicalRowTargetIds,
  selectedEntityIds,
  selectedTreeRowKey,
} from '../src/domains/mechanical/tree-selection.ts';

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

function body(overrides = {}) {
  return row({
    kind: 'body',
    id: 100,
    token: 'solid',
    status: 'ready',
    order: null,
    value: null,
    ...overrides,
  });
}

function singleSelection(id) {
  return {
    count: 1,
    empty: false,
    rows: [{
      key: 'id',
      value: String(id),
      group: 'identity',
      mixed: false,
      editable: false,
      kind: 'text',
      options: [],
    }],
    mixedKeys: [],
  };
}

const BODY_ID = 100;
const BODY = body({ id: BODY_ID });

function fixtureRows() {
  return [
    row({ id: BODY_ID, order: 0 }),
    row({ id: BODY_ID, order: 1, token: 'fillet' }),
    body({ id: BODY_ID }),
    row({ kind: 'component', id: 5, token: 'component', status: 'ready', order: null, value: null }),
    row({ kind: 'mate', id: 0, token: 'coincident', status: 'ready', order: null, value: null, members: [5, 6] }),
    row({ kind: 'sketch', id: 10, token: 'sketch', status: 'ready', order: null, value: null, members: [123, 124] }),
    row({ kind: 'weldment', id: 200, token: 'gusset', status: 'ready', order: null, value: null }),
    body({ id: 300 }),
  ];
}

test('row keys are stable and match the tree data attributes', () => {
  assert.equal(mechanicalRowKey(row({ kind: 'feature', id: 7, order: 2 })), 'feature:7:2');
  assert.equal(mechanicalRowKey(row({ kind: 'feature', id: 7, order: null })), 'feature:7:0');
  assert.equal(mechanicalRowKey(row({ kind: 'component', id: 5 })), 'component:5');
  assert.equal(mechanicalRowKey(row({ kind: 'mate', id: 0 })), 'mate:0');
  assert.equal(mechanicalRowKey(row({ kind: 'sketch', id: 10 })), 'sketch:10');
  assert.equal(mechanicalRowKey(row({ kind: 'weldment', id: 200, token: 'gusset' })), 'weldment:gusset:200');
  assert.equal(mechanicalRowKey(row({ kind: 'body', id: 100 })), 'body:100');
  assert.equal(mechanicalRowKey(row({ kind: 'cutlist', id: 3 })), 'cutlist:3');
  assert.equal(mechanicalRowKey(row({ kind: 'custom', id: 3 })), 'custom:3');
});

test('row target ids are the row id plus its members, with duplicates and malformed entries removed', () => {
  assert.deepEqual(mechanicalRowTargetIds(row({ id: 10 })), [10]);
  assert.deepEqual(mechanicalRowTargetIds(row({ id: 10, members: [10, 11, 12, 11] })), [10, 11, 12]);
  assert.deepEqual(
    mechanicalRowTargetIds(row({ id: 10, members: [2, -1, 1.5, '3', null, 2] })),
    [10, 2],
    'only non-negative safe integer members count',
  );
});

test('selected entity ids come only from real decimal id rows', () => {
  assert.deepEqual(selectedEntityIds(null), []);
  assert.deepEqual(selectedEntityIds(undefined), []);
  assert.deepEqual(selectedEntityIds({}), []);
  assert.deepEqual(selectedEntityIds({ count: 0, rows: [] }), []);
  assert.deepEqual(selectedEntityIds({ count: 1, rows: 'not-an-array' }), []);
  for (const count of [-1, 1.5, NaN, '1', true]) {
    assert.deepEqual(selectedEntityIds({ count, rows: [{ key: 'id', value: '42' }] }), []);
  }

  assert.deepEqual(selectedEntityIds(singleSelection(42)), [42]);
  assert.deepEqual(selectedEntityIds({ count: 1, rows: [{ key: 'id', value: '0' }] }), [0]);
  for (const value of ['not-a-number', '', '42.5', '-1', ' 42', '42x', null, undefined, 42]) {
    assert.deepEqual(
      selectedEntityIds({ count: 1, rows: [{ key: 'id', value }] }),
      [],
      `id value ${String(value)} is not a real entity id`,
    );
  }
  assert.deepEqual(
    selectedEntityIds({ count: 1, rows: [{ key: 'type', value: 'AcDbLine' }] }),
    [],
  );
  assert.deepEqual(
    selectedEntityIds({ count: 1, rows: [null, 'x', { key: 'id', value: '7' }] }),
    [7],
    'malformed selection rows are ignored without inventing an id',
  );
  assert.deepEqual(
    selectedEntityIds({ count: 1, rows: [{ key: 'id', value: '7' }, { key: 'id', value: '7' }] }),
    [7],
    'duplicate id rows collapse to one id',
  );
  // A real multi selection carries a mixed id row (no value) — no id is guessed.
  assert.deepEqual(
    selectedEntityIds({ count: 2, rows: [{ key: 'id', value: null, mixed: true }] }),
    [],
  );
});

test('no selection or an unmappable selection highlights nothing', () => {
  const rows = fixtureRows();
  assert.equal(selectedTreeRowKey(rows, null), null);
  assert.equal(selectedTreeRowKey(rows, undefined), null);
  assert.equal(selectedTreeRowKey(rows, { count: 0, rows: [] }), null);
  assert.equal(selectedTreeRowKey(rows, { count: 1, rows: [{ key: 'id', value: 'nope' }] }), null);
  assert.equal(selectedTreeRowKey(rows, singleSelection(9999)), null);
  assert.equal(selectedTreeRowKey([], singleSelection(BODY_ID)), null);
  assert.equal(selectedTreeRowKey(rows, { count: 2, rows: [] }), null);
});

test('selecting a body never matches the feature rows sharing its target id', () => {
  const rows = fixtureRows();
  assert.equal(selectedTreeRowKey(rows, singleSelection(BODY_ID)), 'body:100');
  for (const localKey of [null, 'missing:1']) {
    const key = selectedTreeRowKey(rows, singleSelection(BODY_ID), localKey);
    assert.equal(key, 'body:100');
    assert.ok(!String(key).startsWith('feature:'), 'no applied feature is highlighted for a body');
  }

  // With no body row and only feature rows sharing the id, a feature is still
  // not guessed from the shared target id.
  const featuresOnly = [row({ id: BODY_ID, order: 0 }), row({ id: BODY_ID, order: 1, token: 'fillet' })];
  assert.equal(selectedTreeRowKey(featuresOnly, singleSelection(BODY_ID)), null);
  assert.equal(selectedTreeRowKey(featuresOnly, singleSelection(BODY_ID), 'feature:100:0'), 'feature:100:0');
});

test('reliable kinds match in component, body, sketch, mate, weldment order', () => {
  const rows = fixtureRows();
  assert.equal(selectedTreeRowKey(rows, singleSelection(5)), 'component:5');

  const componentAndBody = [
    body({ id: 50 }),
    row({ kind: 'component', id: 50, token: 'component', status: 'ready', order: null, value: null }),
  ];
  assert.equal(selectedTreeRowKey(componentAndBody, singleSelection(50)), 'component:50');
  assert.equal(selectedTreeRowKey(componentAndBody.slice(0, 1), singleSelection(50)), 'body:50');

  assert.equal(selectedTreeRowKey(rows, singleSelection(6)), 'mate:0', 'mate members map to the mate row');
  assert.equal(selectedTreeRowKey(rows, singleSelection(123)), 'sketch:10', 'sketch members map to the sketch row');
  assert.equal(selectedTreeRowKey(rows, singleSelection(124)), 'sketch:10');
  assert.equal(selectedTreeRowKey(rows, singleSelection(200)), 'weldment:gusset:200');
  assert.equal(selectedTreeRowKey(rows, singleSelection(300)), 'body:300');

  // A sketch wins over a feature that also projects the same target id.
  const sketchAndFeature = [
    row({ id: 77, order: 0 }),
    row({ kind: 'sketch', id: 77, token: 'sketch', status: 'ready', order: null, value: null, members: [77] }),
  ];
  assert.equal(selectedTreeRowKey(sketchAndFeature, singleSelection(77)), 'sketch:77');
});

test('a local row key is kept only while its target still belongs to the selection', () => {
  const rows = fixtureRows();
  assert.equal(
    selectedTreeRowKey(rows, singleSelection(BODY_ID), 'feature:100:0'),
    'feature:100:0',
    'a clicked feature row stays highlighted despite the body sharing its id',
  );
  assert.equal(
    selectedTreeRowKey(rows, singleSelection(BODY_ID), 'feature:100:1'),
    'feature:100:1',
  );
  assert.equal(
    selectedTreeRowKey(rows, singleSelection(BODY_ID), 'body:300'),
    'body:100',
    'a local key with no shared target id falls back to the real selection',
  );
  assert.equal(
    selectedTreeRowKey(rows, singleSelection(BODY_ID), 'feature:999:0'),
    'body:100',
    'a removed local row cannot stay selected',
  );
  assert.equal(
    selectedTreeRowKey(rows, singleSelection(6), 'component:5'),
    'mate:0',
    'the component does not intersect id 6, so the mate row wins',
  );
  assert.equal(selectedTreeRowKey(rows, singleSelection(BODY_ID), ''), 'body:100');
});

test('multi selections never fabricate an id and still follow the explicit rule', () => {
  const rows = fixtureRows();
  assert.equal(
    selectedTreeRowKey(rows, { count: 2, rows: [{ key: 'id', value: null, mixed: true }] }),
    null,
  );
  assert.equal(
    selectedTreeRowKey(rows, { count: 2, rows: [{ key: 'type', value: 'AcDbLine' }] }),
    null,
  );
  // If an explicit id value is present, the helper uses it without inventing a
  // second id; the ordinary kind priority still decides the row.
  assert.equal(
    selectedTreeRowKey(rows, { count: 2, rows: [{ key: 'id', value: '5' }] }),
    'component:5',
  );
});

test('unknown kinds, missing ids and malformed lists produce no row', () => {
  const unknown = [row({ kind: 'annotation', id: 100 })];
  assert.equal(selectedTreeRowKey(unknown, singleSelection(100)), null);
  const noId = [{ kind: 'body', id: null, token: 'solid', status: 'ready', order: null, inputs: 0, parameters: 0, value: null, members: [] }];
  assert.equal(selectedTreeRowKey(noId, singleSelection(100)), null);
  assert.equal(selectedTreeRowKey(undefined, singleSelection(100)), null);
  assert.deepEqual(selectedEntityIds({ count: 1, rows: [{ key: 'id', value: '100' }] }), [100]);
});

test('the helper and component never mutate their inputs', () => {
  const rows = fixtureRows();
  const selection = singleSelection(BODY_ID);
  const rowsSnapshot = JSON.stringify(rows);
  const selectionSnapshot = JSON.stringify(selection);

  mechanicalRowKey(rows[0]);
  mechanicalRowTargetIds(rows[2]);
  selectedEntityIds(selection);
  selectedTreeRowKey(rows, selection, 'feature:100:0');
  selectedTreeRowKey(rows, selection);
  selectedTreeRowKey(rows, { count: 2, rows: [{ key: 'id', value: null, mixed: true }] });

  assert.equal(JSON.stringify(rows), rowsSnapshot);
  assert.equal(JSON.stringify(selection), selectionSnapshot);
  assert.equal(rows[2].id, BODY.id);
});

test('the selection module is pure: no DOM, IPC, storage or catalog text', async () => {
  const source = await readModule('domains/mechanical/tree-selection.ts');
  const clean = source.replace(/\/\*[\s\S]*?\*\//g, '').replace(/\/\/[^\n]*/g, '');

  assert.doesNotMatch(clean, /\b(invoke|fetch|navigator|globalThis)\b/);
  assert.doesNotMatch(clean, /\b(window|document|localStorage|sessionStorage|indexedDB)\s*[.[]/);
  assert.doesNotMatch(clean, /'cad_[a-z_]+'/);
  assert.ok(!clean.includes('XMLHttpRequest'));
  assert.doesNotMatch(clean, /from ['"]react['"]|from ['"][^'"]+\.tsx['"]/);
  assert.doesNotMatch(clean, /[\u3400-\u4dbf\u4e00-\u9fff]/);
  assert.ok(clean.includes("import type { MechanicalRow } from './tree.ts';"));
});

test('MechanicalTree keeps a local row key and derives the effective key from helpers', async () => {
  const tree = await readModule('domains/mechanical/MechanicalTree.tsx');

  assert.match(
    tree,
    /import \{\s*mechanicalRowKey,\s*selectedEntityIds,\s*selectedTreeRowKey,\s*\} from '\.\/tree-selection\.ts';/,
  );
  assert.match(tree, /const \[localSelectedKey, setLocalSelectedKey\] = useState<string \| null>\(null\);/);
  assert.match(tree, /const selection = shell\.status\?\.selection;/);
  assert.match(tree, /const selectedKey = selectedTreeRowKey\(rows, selection, localSelectedKey\);/);
  assert.ok(tree.includes('const selectionSignature = typeof hostSelectionKey === \'string\' && hostSelectionKey !== \'\''));
  assert.ok(tree.includes('selectedEntityIds(selection).join(\',\')'));

  // Document switch/reset clears the local row choice with the filter reset.
  const resetStart = tree.indexOf("const [query, setQuery] = useState('');");
  const resetEnd = tree.indexOf('}, [documentLabel]);', resetStart);
  assert.ok(resetStart > 0 && resetEnd > resetStart);
  assert.ok(tree.slice(resetStart, resetEnd).includes('setLocalSelectedKey(null);'));

  // A stale local key is cleared when the selection or the row set changes.
  assert.ok(tree.includes('selectedTreeRowKey(rows, selection, current) === current'));
  assert.ok(tree.includes('setLocalSelectedKey(current => ('));
  assert.ok(tree.includes('rows.some(row => mechanicalRowKey(row) === localSelectedKey)'));
});

test('MechanicalTree marks every interactive row with a stable key and the selected class', async () => {
  const tree = await readModule('domains/mechanical/MechanicalTree.tsx');

  const directRowKeys = (tree.match(/data-row-key=\{mechanicalRowKey\(row\)\}/g) ?? []).length;
  const featureRowKeys = (tree.match(/data-row-key=\{rowKey\}/g) ?? []).length;
  assert.ok(directRowKeys >= 5, 'component/mate/sketch/weldment/body rows each carry their key');
  assert.equal(featureRowKeys, 1, 'the feature row carries its local stable key once');
  assert.ok(directRowKeys + featureRowKeys >= 6, 'all interactive row groups carry a data-row-key');
  assert.ok(tree.includes('data-row-key={rowKey}'));
  assert.ok(tree.includes("const rowKey = mechanicalRowKey(row);"));
  assert.ok(tree.includes("const selectedClass = selectedKey === rowKey ? ' is-selected' : '';"));
  assert.ok(tree.includes("${targetClass}${selectedClass}`"));
  assert.ok(tree.includes("className={`sw-tree__row${selectedKey === mechanicalRowKey(row) ? ' is-selected' : ''}`}"));

  // Click/keyboard capture only remembers the local row key; all existing row
  // selection, edit, drag and context-menu handlers keep their behaviour.
  assert.ok(tree.includes('onClickCapture={event => rememberRowKey(event.target)}'));
  assert.ok(tree.includes("if (event.key !== 'Enter' && event.key !== ' ') return;"));
  assert.ok(tree.includes('rememberRowKey(event.target);'));
  assert.ok(tree.includes("const holder = target.closest('[data-row-key]');"));
  assert.ok(tree.includes('onClick={() => void selectRow([row.id])}'));
  assert.ok(tree.includes('onClick={() => void selectRow(row.members)}'));
  assert.ok(tree.includes('onDoubleClick={() => loadFeatureIntoEdit(row)}'));
  assert.ok(tree.includes('onContextMenu={event => {'));
  assert.ok(tree.includes('onDragStart={event => event.preventDefault()}'));
});

test('the selected row scrolls into view without stealing focus', async () => {
  const tree = await readModule('domains/mechanical/MechanicalTree.tsx');
  const start = tree.indexOf('Bring the effective selected row into view');
  const end = tree.indexOf('const rememberRowKey', start);
  assert.ok(start > 0 && end > start, 'the reveal effect is present');
  const reveal = tree.slice(start, end);

  assert.ok(reveal.includes("list.querySelectorAll<HTMLElement>('[data-row-key]')"));
  assert.ok(reveal.includes("node.scrollIntoView({ block: 'nearest' });"));
  assert.ok(reveal.includes("if (typeof node.scrollIntoView !== 'function') break;"));
  assert.ok(reveal.includes('if (selectedKey === null) return;'));
  assert.ok(reveal.includes('if (list === null) return;'));
  assert.ok(!reveal.includes('.focus('), 'revealing a row never focuses it');
  assert.ok(!reveal.includes('autoFocus'));
});

test('selection adds no command, IPC, storage or new translation key', async () => {
  const tree = await readModule('domains/mechanical/MechanicalTree.tsx');
  const module = await readModule('domains/mechanical/tree-selection.ts');

  const commands = [...new Set([...tree.matchAll(/invoke\('([^']+)'/g)].map(match => match[1]))].sort();
  assert.deepEqual(commands, ['cad_command', 'cad_select_entities']);
  assert.doesNotMatch(tree, /localStorage|sessionStorage|indexedDB|fetch\(|@tauri-apps/);
  assert.doesNotMatch(module, /invoke\(|'cad_[a-z_]+'|localStorage|sessionStorage|indexedDB|fetch\(/);
  assert.doesNotMatch(module, /\bt\(/);
});

test('the selected-row stylesheet is mechanical-scoped and self-contained', async () => {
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
  assert.match(stripped, /\.sw-tree__row\.is-selected\s*\{/);
  assert.ok(stripped.includes('--mech-tree-selected-bg: #b7cede;'));
  assert.ok(stripped.includes('border-left: 2px solid var(--mech-tree-selected-edge);'));
  assert.match(stripped, /\.sw-tree__row\.is-selected:hover/);
  assert.match(stripped, /\.sw-tree__row\.is-selected:focus-visible/);
  assert.match(stripped, /\.sw-tree__row\.is-selected \.sw-tree__name/);
  assert.match(stripped, /\.sw-tree__row\.is-selected\.is-suppressed/);
  assert.match(stripped, /\.sw-tree__row\.is-selected\.is-rolled-back/);
  assert.doesNotMatch(css, /solidworks|sketchup|revit|autocad|dassault|3ds/i);
  assert.doesNotMatch(css, /https?:\/\/|@import|url\(/i);
  assert.doesNotMatch(css, /未实现|pending|宿主|host/i);
});

test('the touched selection files stay under the code-file ceiling', async () => {
  const files = [
    ['domains/mechanical/tree-selection.ts', await readModule('domains/mechanical/tree-selection.ts')],
    ['domains/mechanical/MechanicalTree.tsx', await readModule('domains/mechanical/MechanicalTree.tsx')],
    ['domains/mechanical/mechanical-manager.css', await readModule('domains/mechanical/mechanical-manager.css')],
  ];
  for (const [name, text] of files) {
    const lines = text.endsWith('\n') ? text.slice(0, -1).split('\n').length : text.split('\n').length;
    assert.ok(lines > 0 && lines <= 1000, `${name} is ${lines} lines`);
  }
});
