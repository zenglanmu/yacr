// The mechanical FeatureManager design-tree structure.
//
// Round 7 removes the pseudo Boss/Base folder: the real host feature rows sit
// directly in the tree, while the bodies folder carries its real row count in
// the folder label. These checks read the shipped component text and exercise
// the pure projection/filter/rollback helpers; no DOM, React or host is needed.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import { parseMechanicalTreeAnswer } from '../src/domains/mechanical/tree.ts';
import { filterMechanicalRows } from '../src/domains/mechanical/tree-filter.ts';
import {
  rollbackBarAfter,
  rollbackBarVisibleIndex,
} from '../src/domains/mechanical/rollback-bar.ts';

const TREE = 'domains/mechanical/MechanicalTree.tsx';
const CSS = 'domains/mechanical/mechanical-manager.css';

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

function feature(overrides = {}) {
  return row(overrides);
}

function body(overrides = {}) {
  return row({
    kind: 'body',
    id: 100,
    token: 'solid',
    status: 'ready',
    order: null,
    ...overrides,
  });
}

function answer(rows, overrides = {}) {
  return {
    revision: 1,
    rows,
    total: rows.length,
    truncated: false,
    ...overrides,
  };
}

function physicalLines(text) {
  return text.endsWith('\n') ? text.slice(0, -1).split('\n').length : text.split('\n').length;
}

test('feature rows render directly without a Boss/Base pseudo folder', async () => {
  const tree = await readModule(TREE);

  assert.ok(
    !tree.includes('mechanical.panel.feature_base'),
    'the tree no longer renders the Boss/Base pseudo folder',
  );
  assert.doesNotMatch(
    tree,
    /\{features\.length > 0 \? \(\s*<li className="sw-tree__folder">/,
    'no folder row is generated from the feature count',
  );

  const folders = [...tree.matchAll(/<li className="sw-tree__folder">([\s\S]*?)<\/li>/g)]
    .map(match => match[1]);
  assert.deepEqual(
    folders.map(block => [...block.matchAll(/t\('([^']+)'\)/g)].map(found => found[1])),
    [
      ['assembly.tree.mates'],
      ['mechanical.weldment.folder'],
      ['mechanical.weldment.cutlist'],
      ['mechanical.panel.body_folder'],
    ],
    'only the real mates/weldment/cutlist/bodies groups remain folder rows',
  );
});

test('feature rows keep host order directly after sketches and before weldments', async () => {
  const tree = await readModule(TREE);
  const markers = [
    'className="sw-tree__folder sw-tree__root"',
    '{components.map(row => (',
    "{t('assembly.tree.mates')}",
    '{mates.map(row => (',
    '{sketches.map(row => (',
    '{features.map((row, index) => {',
    '{rollbackIndex === features.length ? rollbackBar : null}',
    "{t('mechanical.weldment.folder')}",
    '{weldments.map(row => (',
    "{t('mechanical.weldment.cutlist')}",
    '{cutlists.map(row => (',
    "t('mechanical.panel.body_folder')",
    '{bodies.map(row => {',
  ];

  let previous = -1;
  for (const marker of markers) {
    const at = tree.indexOf(marker);
    assert.ok(at > previous, `${marker} appears after the previous group`);
    previous = at;
  }

  const sketchesAt = tree.indexOf('{sketches.map(row => (');
  const featuresAt = tree.indexOf('{features.map((row, index) => {');
  assert.ok(sketchesAt >= 0 && featuresAt > sketchesAt);
  const between = tree.slice(sketchesAt, featuresAt);
  assert.ok(
    !between.includes('sw-tree__folder'),
    'nothing wraps the feature rows between sketches and the feature map',
  );
  assert.doesNotMatch(tree, /\.(sort|reverse)\(/, 'the component never reorders rows');

  const host = parseMechanicalTreeAnswer(answer([
    feature({ id: 1, order: 0 }),
    feature({ id: 2, token: 'boolean_subtract', order: 1 }),
    body({ id: 10 }),
  ]));
  assert.deepEqual(host.rows.map(entry => entry.kind), ['feature', 'feature', 'body']);
  const visible = filterMechanicalRows(host.rows, '')
    .filter(entry => entry.kind === 'feature')
    .map(entry => entry.order);
  assert.deepEqual(visible, [0, 1], 'filtering preserves the host evaluation order');
});

test('the rollback bar still inserts at the feature index without the folder', async () => {
  const tree = await readModule(TREE);
  const mapAt = tree.indexOf('{features.map((row, index) => {');
  const startAt = tree.indexOf('{index === rollbackIndex ? rollbackBar : null}');
  const rowAt = tree.indexOf('className={`sw-tree__row${row.status', startAt);
  const endAt = tree.indexOf('{rollbackIndex === features.length ? rollbackBar : null}');

  assert.ok(mapAt > 0, 'the feature map is rendered');
  assert.ok(startAt > mapAt, 'an in-list bar position lives inside the feature map');
  assert.ok(rowAt > startAt, 'the bar renders before the feature row at its index');
  assert.ok(endAt > rowAt, 'the end position renders after the last feature row');
  assert.ok(tree.includes('data-feature-index={index}'), 'drag targets keep their feature index');
  assert.ok(
    tree.includes('list.querySelector(`[data-feature-index="${index}"]`)'),
    'drag measurements still read the real feature row rectangles',
  );

  const features = [
    feature({ id: 1, order: 0 }),
    feature({ id: 2, order: 1 }),
    feature({ id: 3, order: 2, status: 'rolled_back' }),
  ];
  assert.equal(rollbackBarAfter(features), 2);
  assert.equal(rollbackBarVisibleIndex(features, features.slice(), 2), 2);
  assert.equal(
    rollbackBarAfter([feature({ id: 1, order: 0 })]),
    1,
    'the end position is after the last feature row',
  );
  assert.equal(
    rollbackBarAfter([feature({ id: 1, order: 0, status: 'rolled_back' })]),
    0,
    'the start position is before the first feature row',
  );
});

test('the bodies folder carries its real row count in the folder name', async () => {
  const tree = await readModule(TREE);

  assert.match(tree, /const bodies = filteredRows\.filter\(row => row\.kind === 'body'\);/);
  assert.match(
    tree,
    /<span className="sw-tree__name">\s*\{`\$\{t\('mechanical\.panel\.body_folder'\)\} \(\$\{bodies\.length\}\)`\}\s*<\/span>/,
    'the bodies folder shows the translated name followed by its real count',
  );
  assert.ok(
    !tree.includes('<span className="sw-tree__meta">{bodies.length}</span>'),
    'the count is no longer a separate meta field',
  );
  assert.ok(tree.includes('{bodies.length > 0 ? ('), 'the folder only appears with real body rows');
  assert.ok(tree.includes('{bodies.map(row => {'), 'every body row still maps one-to-one');
  assert.ok(tree.includes('key={`body:${row.id}`}'), 'body rows keep their real entity ids');

  const rows = [
    body({ id: 10, token: 'solid' }),
    feature({ id: 1, order: 0 }),
    body({ id: 11, token: 'sheet' }),
  ];
  assert.deepEqual(
    filterMechanicalRows(rows, '').filter(entry => entry.kind === 'body').map(entry => entry.id),
    [10, 11],
    'the unfiltered count comes from the real body rows',
  );
  assert.deepEqual(
    filterMechanicalRows(rows, 'sheet').filter(entry => entry.kind === 'body').map(entry => entry.id),
    [11],
    'a filtered view counts only the body rows it shows',
  );

  const [zh, en] = await Promise.all([readCatalog('zh-CN'), readCatalog('en')]);
  const key = 'mechanical.panel.body_folder';
  for (const catalog of [zh, en]) {
    assert.equal(typeof catalog[key], 'string', `catalog is missing ${key}`);
    assert.ok(catalog[key].length > 0, `${key} is empty`);
  }
});

test('filter, empty and truncated semantics stay on the real rows', async () => {
  const tree = await readModule(TREE);

  assert.match(tree, /const rows = state\.tree\?\.rows \?\? \[\];/);
  assert.match(
    tree,
    /const filteredRows = filterMechanicalRows\(rows, query, row => rowFilterLabel\(row, t\)\);/,
  );
  assert.match(
    tree,
    /shown: filteredRows\.length, total: state\.tree\?\.total \?\? rows\.length/,
  );
  assert.match(tree, /rows\.length === 0/);
  assert.match(tree, /rows\.length > 0 && filteredRows\.length === 0/);
  assert.match(
    tree,
    /const rollbackAfter = state\.tree\?\.truncated === true \? null : rollbackBarAfter\(allFeatures\);/,
  );
  assert.ok(tree.includes('if (state.tree?.truncated === true) return null;'));

  const truncated = parseMechanicalTreeAnswer(answer([feature({ id: 1, order: 0 })], {
    total: 40,
    truncated: true,
  }));
  assert.equal(truncated.rows.length, 1);
  assert.equal(truncated.total, 40, 'the host total stays authoritative on a bounded page');
  assert.equal(truncated.truncated, true);

  const rows = [
    body({ id: 10 }),
    feature({ id: 1, order: 0 }),
    feature({ id: 2, token: 'revolve', order: 1 }),
  ];
  assert.equal(filterMechanicalRows(rows, '').length, rows.length);
  assert.equal(filterMechanicalRows(rows, 'not-a-real-token').length, 0);
});

test('the structure change adds no command, IPC or storage', async () => {
  const tree = await readModule(TREE);
  const filter = await readModule('domains/mechanical/tree-filter.ts');

  const commands = [...new Set([...tree.matchAll(/invoke\('([^']+)'/g)].map(match => match[1]))].sort();
  assert.deepEqual(commands, ['cad_command', 'cad_select_entities']);
  assert.doesNotMatch(tree, /localStorage|sessionStorage|indexedDB|fetch\(|@tauri-apps/);
  assert.doesNotMatch(filter, /invoke\(|cad_[a-z_]+|localStorage|sessionStorage|indexedDB|fetch\(/);
});

test('the tree imports the mechanical-scoped manager stylesheet', async () => {
  const tree = await readModule(TREE);
  const css = await readModule(CSS);
  const stripped = css.replace(/\/\*[\s\S]*?\*\//g, '');
  const selectors = stripped
    .split('}')
    .map(block => block.split('{')[0].trim())
    .filter(Boolean);

  assert.match(tree, /import '\.\/mechanical-manager\.css';/);
  assert.ok(selectors.length > 0, 'the stylesheet has rules');
  for (const selector of selectors) {
    for (const part of selector.split(',')) {
      assert.ok(
        part.trim().startsWith(':root[data-domain="mechanical"]'),
        `${part.trim()} is not scoped to the mechanical domain`,
      );
    }
  }
  assert.doesNotMatch(css, /solidworks|sketchup|revit|autocad|https?:\/\/|@import|url\(/i);
  assert.doesNotMatch(css, /未实现|pending|宿主|host/i);
});

test('the touched tree-structure files stay under the code-file ceiling', async () => {
  const files = [
    [TREE, await readModule(TREE)],
    [CSS, await readModule(CSS)],
    ['domains/mechanical/tree-filter.ts', await readModule('domains/mechanical/tree-filter.ts')],
    ['domains/mechanical/tree.ts', await readModule('domains/mechanical/tree.ts')],
    ['domains/mechanical/rollback-bar.ts', await readModule('domains/mechanical/rollback-bar.ts')],
  ];
  for (const [name, text] of files) {
    const lines = physicalLines(text);
    assert.ok(lines > 0 && lines <= 1000, `${name} is ${lines} lines`);
  }
});
