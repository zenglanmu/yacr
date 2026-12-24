// The mechanical FeatureManager design-tree row icon tones.
//
// Round 13 extends the feature-row colour hierarchy to every real tree row
// kind without redrawing glyphs or adding a command. These checks pin the pure
// kind-to-tone mapping, the row class contract, the component wiring, the
// mechanical-scoped stylesheet and the untouched interactions. No DOM, React
// or host is needed.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readModule } from './helpers.ts';
import {
  TREE_ROW_ICON_CLASS,
  treeRowTone,
  treeRowToneClass,
} from '../src/domains/mechanical/tree-row-tone.ts';
import {
  TREE_FEATURE_ICON_CLASS,
  treeFeatureTone,
  treeFeatureToneClass,
} from '../src/domains/mechanical/tree-feature-tone.ts';

const ROW_TONE = 'domains/mechanical/tree-row-tone.ts';
const FEATURE_TONE = 'domains/mechanical/tree-feature-tone.ts';
const TREE = 'domains/mechanical/MechanicalTree.tsx';
const CSS = 'domains/mechanical/mechanical-manager.css';

/** Every real non-feature row kind and the tone it claims. */
const ROW_TONES = {
  component: 'component',
  mate: 'mate',
  sketch: 'sketch',
  weldment: 'weldment',
  cutlist: 'cutlist',
  body: 'body',
};

/** The real feature tokens and their unchanged operation family. */
const FEATURE_TONES = {
  extrude: 'add',
  revolve: 'add',
  loft: 'add',
  sweep: 'add',
  boolean_union: 'add',
  boolean_subtract: 'remove',
  boolean_intersect: 'remove',
  hole: 'remove',
  fillet: 'modify',
  shell: 'modify',
  pattern: 'pattern',
};

/** The row-icon tone variables and their stable colours. */
const ROW_TONE_COLOURS = {
  component: '#0d5f8a',
  mate: '#7a2e7a',
  sketch: '#0b4f9e',
  weldment: '#8a4b0f',
  cutlist: '#3f4a55',
  body: '#6f5300',
};

function physicalLines(text) {
  return text.endsWith('\n') ? text.slice(0, -1).split('\n').length : text.split('\n').length;
}

test('every real row kind maps to its own tone family', () => {
  for (const [kind, tone] of Object.entries(ROW_TONES)) {
    assert.equal(treeRowTone({ kind, token: kind }), tone, `${kind} has the ${tone} tone`);
    assert.equal(
      treeRowTone({ kind, token: 'not-a-real-token' }),
      tone,
      `${kind} decides by kind, not by its token`,
    );
  }
});

test('feature rows keep the existing operation tone mapping', () => {
  for (const [token, tone] of Object.entries(FEATURE_TONES)) {
    assert.equal(
      treeRowTone({ kind: 'feature', token }),
      tone,
      `${token} keeps the ${tone} feature tone`,
    );
    assert.equal(
      treeRowTone({ kind: 'feature', token }),
      treeFeatureTone(token),
      `${token} delegates to the existing feature mapping`,
    );
  }
  assert.equal(treeFeatureTone('sketch'), 'sketch');
  assert.equal(treeRowTone({ kind: 'feature', token: 'sketch' }), 'sketch');
});

test('unknown or fabricated kinds stay neutral and invent no family', () => {
  const unknown = [
    '',
    ' ',
    'unknown',
    'folder',
    'root',
    'Component',
    'Mate',
    'SKETCH',
    'body2',
    'feature2',
    'solidworks',
    'x" onclick="alert(1)',
  ];
  for (const kind of unknown) {
    assert.equal(
      treeRowTone({ kind, token: 'extrude' }),
      'neutral',
      `${JSON.stringify(kind)} is not a real row kind`,
    );
    assert.equal(
      treeRowTone({ kind, token: 'component' }),
      'neutral',
      `${JSON.stringify(kind)} does not borrow the component family`,
    );
  }
  assert.equal(
    treeRowTone({ kind: 'feature', token: 'component' }),
    'neutral',
    'a feature row does not claim the component family',
  );
  assert.equal(
    treeRowTone({ kind: 'component', token: 'extrude' }),
    'component',
    'a component row does not claim a feature operation',
  );
});

test('the row tone class is a fixed base plus the tone modifier', () => {
  assert.equal(TREE_ROW_ICON_CLASS, 'sw-tree__row-icon');
  for (const [kind, tone] of Object.entries(ROW_TONES)) {
    assert.equal(
      treeRowToneClass({ kind, token: 'any' }),
      `sw-tree__row-icon sw-tree__row-icon--${tone}`,
      `${kind} uses its row tone modifier`,
    );
  }
  assert.equal(TREE_FEATURE_ICON_CLASS, 'sw-tree__feature-icon');
  assert.equal(
    treeRowToneClass({ kind: 'feature', token: 'extrude' }),
    treeFeatureToneClass('extrude'),
    'a feature row keeps the existing feature class',
  );
  assert.equal(
    treeRowToneClass({ kind: 'feature', token: 'extrude' }),
    'sw-tree__feature-icon sw-tree__feature-icon--add',
  );
  assert.equal(
    treeRowToneClass({ kind: 'feature', token: 'not-a-feature' }),
    'sw-tree__feature-icon sw-tree__feature-icon--neutral',
  );
  assert.equal(
    treeRowToneClass({ kind: 'folder', token: 'extrude' }),
    'sw-tree__row-icon sw-tree__row-icon--neutral',
  );
  assert.equal(
    treeFeatureToneClass('fillet'),
    treeFeatureToneClass('shell'),
    'the same tone produces the same feature class',
  );
  const hostile = treeRowToneClass({ kind: 'x" onclick="alert(1)', token: 'extrude' });
  assert.equal(hostile, 'sw-tree__row-icon sw-tree__row-icon--neutral');
  assert.doesNotMatch(hostile, /x|onclick|alert/);
});

test('the row tone helper is pure and adds no IPC, storage or React', async () => {
  const source = await readModule(ROW_TONE);

  assert.doesNotMatch(source, /invoke\(|cad_[a-z_]+|localStorage|sessionStorage|indexedDB|fetch\(/);
  assert.doesNotMatch(source, /@tauri-apps/);
  assert.doesNotMatch(source, /from 'react'|document\.|window\./);
  assert.doesNotMatch(source, /\benum\b|\bnamespace\b/, 'only strippable TypeScript syntax is used');
});

test('MechanicalTree colours every real row icon and leaves folders/chrome plain', async () => {
  const tree = await readModule(TREE);

  assert.ok(
    tree.includes("import { treeRowToneClass } from './tree-row-tone.ts';"),
    'the tree imports the pure row tone helper',
  );
  assert.match(
    tree,
    /<Icon\s+name=\{featureIcon\(row\.token\)\}\s+size=\{13\}\s+className=\{treeFeatureToneClass\(row\.token\)\}\s*\/>/,
    'the feature row icon keeps size 13 and its existing tone class',
  );
  assert.equal(
    (tree.match(/treeRowToneClass\(row\)/g) ?? []).length,
    6,
    'component/mate/sketch/weldment/cutlist/body each call the row helper once',
  );
  assert.equal(
    (tree.match(/treeFeatureToneClass\(row\.token\)/g) ?? []).length,
    1,
    'the feature row keeps its single existing tone call',
  );

  const placements = [
    ['{components.map(row => (', '{mates.length > 0 ? (', 'copy'],
    ['{mates.map(row => (', '{sketches.map(row => (', 'align'],
    ['{sketches.map(row => (', '{features.map((row, index) => {', 'polyline'],
    ['{weldments.map(row => (', '{cutlists.length > 0 ? (', 'offset'],
    ['{cutlists.map(row => (', '{bodies.length > 0 ? (', 'grid'],
    ['{bodies.map(row => {', '</ul>', 'view'],
  ];
  for (const [startMarker, endMarker, iconName] of placements) {
    const start = tree.indexOf(startMarker);
    const end = tree.indexOf(endMarker, start);
    assert.ok(start > 0 && end > start, `${iconName} row group is present`);
    assert.match(
      tree.slice(start, end),
      new RegExp(`<Icon name="${iconName}" size=\\{13\\} className=\\{treeRowToneClass\\(row\\)\\} />`),
      `${iconName} carries its row tone inside the real row group`,
    );
  }

  const icons = [...tree.matchAll(/<Icon\b[\s\S]*?\/>/g)].map(match => match[0]);
  const toned = icons.filter(icon => /\bclassName=/.test(icon));
  assert.equal(
    toned.length,
    7,
    'only the seven component/mate/sketch/feature/weldment/cutlist/body row icons are toned',
  );
  for (const icon of toned) {
    assert.match(
      icon,
      /className=\{(?:treeRowToneClass\(row\)|treeFeatureToneClass\(row\.token\))\}/,
      'every toned icon gets its class from a helper',
    );
  }

  for (const icon of [
    '<Icon name="app" size={13} />',
    '<Icon name="open" size={13} />',
    '<Icon name="offset" size={13} />',
    '<Icon name="grid" size={13} />',
    '<Icon name="filter" size={12} />',
    '<Icon name="close" size={11} />',
    '<Icon name="refresh" size={13} />',
  ]) {
    assert.ok(tree.includes(icon), `${icon} keeps its plain folder or toolbar icon`);
  }
  for (const icon of [
    '<Icon name="copy" size={13} />',
    '<Icon name="align" size={13} />',
    '<Icon name="polyline" size={13} />',
    '<Icon name="view" size={13} />',
  ]) {
    assert.ok(!tree.includes(icon), `${icon} is no longer an untoned row icon`);
  }
  assert.ok(
    !tree.includes('className="sw-tree__feature-icon'),
    'the feature tone class comes from the helper, not a hand-written row class',
  );
  assert.ok(
    !tree.includes('className="sw-tree__row-icon'),
    'the row tone class comes from the helper, not a hand-written row class',
  );
});

test('the row tone extension leaves interactions, filter and rollback untouched', async () => {
  const tree = await readModule(TREE);

  assert.ok(tree.includes('onClick={() => void selectRow([row.id])}'));
  assert.ok(tree.includes('onClick={() => void selectRow(row.members)}'));
  assert.ok(tree.includes('onDoubleClick={() => loadFeatureIntoEdit(row)}'));
  assert.ok(tree.includes('onContextMenu={event => {'));
  assert.ok(tree.includes("const selectedClass = selectedKey === rowKey ? ' is-selected' : '';"));
  assert.ok(tree.includes('const filteredRows = filterMechanicalRows(rows, query, row => rowFilterLabel(row, t));'));
  assert.ok(tree.includes('{index === rollbackIndex ? rollbackBar : null}'));
  assert.ok(tree.includes('data-feature-index={index}'));
  assert.ok(
    tree.includes('<li key={`cutlist:${row.id}`} className="sw-tree__row" title={row.token}>'),
    'the cutlist row keeps its non-interactive markup',
  );

  const commands = [...new Set([...tree.matchAll(/invoke\('([^']+)'/g)].map(match => match[1]))].sort();
  assert.deepEqual(commands, ['cad_command', 'cad_select_entities']);
  assert.doesNotMatch(tree, /localStorage|sessionStorage|indexedDB|fetch\(|@tauri-apps/);
});

test('the row tone stylesheet is mechanical-scoped, self-contained and only recolours', async () => {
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
  assert.deepEqual(
    selectors.filter(selector => selector.split(',').some(part => part.trim() === '.icon')),
    [],
    'the global .icon rule is not touched',
  );

  for (const [tone, colour] of Object.entries(ROW_TONE_COLOURS)) {
    assert.ok(
      stripped.includes(`--mech-tree-row-${tone}: ${colour};`),
      `${tone} has its stable row colour`,
    );
    assert.match(
      stripped,
      new RegExp(
        `\\.sw-tree__row-icon--${tone}\\s*\\{\\s*color:\\s*var\\(--mech-tree-row-${tone}\\);\\s*\\}`,
      ),
      `${tone} colours the row icon through its tone variable`,
    );
  }
  assert.equal(
    new Set(Object.values(ROW_TONE_COLOURS)).size,
    Object.values(ROW_TONE_COLOURS).length,
    'every row tone has its own hue',
  );
  assert.match(
    stripped,
    /\.sw-tree__row-icon--neutral\s*\{\s*color:\s*inherit;\s*\}/,
    'a neutral row keeps the current ink',
  );
  assert.doesNotMatch(
    stripped,
    /\.sw-tree__row-icon(?:--[a-z]+)?\s*\{[^}]*\b(opacity|background|display|padding|margin|border)\b/,
    'the row tone rules only set colour and never override row state or layout',
  );

  // The existing feature tone contract stays in place.
  for (const tone of ['sketch', 'add', 'remove', 'modify', 'pattern', 'reference']) {
    assert.ok(
      stripped.includes(`--mech-tree-feature-${tone}:`),
      `${tone} keeps its feature tone variable`,
    );
    assert.match(
      stripped,
      new RegExp(`\\.sw-tree__feature-icon--${tone}\\s*\\{\\s*color:`),
      `${tone} keeps its feature tone rule`,
    );
  }
  assert.match(stripped, /\.sw-tree__row\.is-selected\s*\{/);
  assert.match(stripped, /\.sw-tree__row\.is-selected\.is-suppressed/);
  assert.match(stripped, /\.sw-tree__row\.is-selected\.is-rolled-back/);

  assert.doesNotMatch(css, /solidworks|sketchup|revit|autocad|dassault|https?:\/\/|@import|url\(/i);
  assert.doesNotMatch(css, /未实现|pending|宿主|host/i);
});

test('the touched row-tone files stay under the code-file ceiling', async () => {
  const files = [
    [TREE, await readModule(TREE)],
    [CSS, await readModule(CSS)],
    [ROW_TONE, await readModule(ROW_TONE)],
    [FEATURE_TONE, await readModule(FEATURE_TONE)],
  ];
  for (const [name, text] of files) {
    const lines = physicalLines(text);
    assert.ok(lines > 0 && lines <= 1000, `${name} is ${lines} lines`);
  }
});
