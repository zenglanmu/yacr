// The mechanical FeatureManager component-row mirror marker.
//
// The host derives `mirrored` from the INSERT placement's 3x3 linear
// determinant (`det < 0`). The wire only carries the field when it is `true`
// and the frontend parser defaults an absent field to `false`; the tree renders
// the marker only on component rows and keeps the row label, selection key and
// shortcut menu unchanged. These checks read the shipped modules and exercise
// the pure parser; no DOM, React or host is needed.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import { parseMechanicalTreeAnswer } from '../src/domains/mechanical/tree.ts';

const TREE = 'domains/mechanical/MechanicalTree.tsx';
const WIRE = 'domains/mechanical/tree.ts';
const MENU = 'domains/mechanical/row-context-menu.ts';
const CSS = 'domains/mechanical/mechanical-manager.css';
const KEY = 'assembly.tree.mirrored';

test('the parser reads only a literal true and defaults an absent marker to false', () => {
  const answer = parseMechanicalTreeAnswer({
    revision: 1,
    rows: [
      { kind: 'component', id: 4, token: 'ordinary', status: 'ready', order: null, inputs: 0, parameters: 0 },
      { kind: 'component', id: 5, token: 'reflected', status: 'ready', order: null, inputs: 0, parameters: 0, mirrored: true },
      { kind: 'component', id: 6, token: 'odd', status: 'ready', order: null, inputs: 0, parameters: 0, mirrored: 'true' },
      { kind: 'component', id: 7, token: 'numeric', status: 'ready', order: null, inputs: 0, parameters: 0, mirrored: 1 },
    ],
    total: 4,
    truncated: false,
  });
  assert.equal(answer.rows.length, 4);
  assert.equal(answer.rows[0].mirrored, false, 'an absent marker is not mirrored');
  assert.equal(answer.rows[1].mirrored, true);
  assert.equal(answer.rows[2].mirrored, false, 'a string is not the boolean marker');
  assert.equal(answer.rows[3].mirrored, false, 'a number is not the boolean marker');
});

test('the parse result keeps the marker on the row beside the existing fields', async () => {
  const wire = await readModule(WIRE);
  assert.match(wire, /readonly mirrored: boolean;/);
  assert.match(wire, /mirrored: fields\.mirrored === true,/);
});

test('only the component row renders the marker and the label stays unchanged', async () => {
  const tree = await readModule(TREE);
  assert.match(tree, /\{row\.mirrored === true \? \(/);
  assert.match(
    tree,
    /className="sw-tree__mirror" title=\{t\('assembly\.tree\.mirrored'\)\}>\{t\('assembly\.tree\.mirrored'\)\}<\/span>/,
  );
  const componentStart = tree.indexOf('{components.map(row => (');
  const matesStart = tree.indexOf('{mates.length > 0 ? (', componentStart);
  assert.ok(componentStart >= 0 && matesStart > componentStart);
  const componentRows = tree.slice(componentStart, matesStart);
  assert.match(
    componentRows,
    /\{row\.token === 'component' \? t\('assembly\.tree\.component'\) : row\.token\}/,
    'the component row label keeps the existing token mapping',
  );
  assert.ok(componentRows.includes('row.mirrored === true'), 'only component rows read the marker');
  assert.equal(
    (tree.match(/row\.mirrored/g) ?? []).length,
    1,
    'no other row group renders the mirror marker',
  );
});

test('the mirror marker adds no new row kind or shortcut-menu branch', async () => {
  const menu = await readModule(MENU);
  assert.doesNotMatch(menu, /mirrored/);
  const tree = await readModule(TREE);
  assert.doesNotMatch(tree, /kind === 'mirrored'|kind: 'mirrored'/);
});

test('the marker label exists in both catalogs and the style is domain-scoped', async () => {
  const [zh, en, css] = await Promise.all([
    readCatalog('zh-CN'),
    readCatalog('en'),
    readModule(CSS),
  ]);
  for (const catalog of [zh, en]) {
    assert.equal(typeof catalog[KEY], 'string', `catalog is missing ${KEY}`);
    assert.ok(catalog[KEY].trim().length > 0, `${KEY} is empty`);
    assert.doesNotMatch(catalog[KEY], /[{}]/, `${KEY} has no placeholders to keep`);
  }
  assert.notEqual(zh[KEY], en[KEY]);
  assert.match(css, /:root\[data-domain="mechanical"\] \.sw-tree__mirror \{/);
});
