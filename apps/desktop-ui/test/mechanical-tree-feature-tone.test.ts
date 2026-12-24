// The mechanical FeatureManager feature-row icon tones.
//
// Round 12 gives the real feature rows a colour hierarchy without redrawing
// the glyphs or adding a command. Round 13 keeps that feature mapping and
// extends the row icons through `tree-row-tone.ts`. These checks pin the pure
// feature token mapping, the feature-row class, the mechanical-scoped
// stylesheet and the untouched row interactions/filters/rollback bar. The
// non-feature row kinds have their own contract in `mechanical-tree-row-tone`.
// No DOM, React or host is needed.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readModule } from './helpers.ts';
import {
  TREE_FEATURE_ICON_CLASS,
  treeFeatureTone,
  treeFeatureToneClass,
} from '../src/domains/mechanical/tree-feature-tone.ts';
import { featureOperationKey } from '../src/domains/mechanical/tree.ts';

const TONE = 'domains/mechanical/tree-feature-tone.ts';
const TREE = 'domains/mechanical/MechanicalTree.tsx';
const CSS = 'domains/mechanical/mechanical-manager.css';

/** The real feature tokens the machine feature table can report. */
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

/** The tone variables the stylesheet defines and their stable colours. */
const TONE_COLOURS = {
  sketch: '#0b4f9e',
  add: '#0f6238',
  remove: '#a2350f',
  modify: '#6a3fa0',
  pattern: '#0b606c',
  reference: '#4f5a68',
};

function physicalLines(text) {
  return text.endsWith('\n') ? text.slice(0, -1).split('\n').length : text.split('\n').length;
}

test('every real feature token maps to its operation family', () => {
  for (const [token, tone] of Object.entries(FEATURE_TONES)) {
    assert.equal(
      typeof featureOperationKey(token),
      'string',
      `${token} is a real feature token in the catalog`,
    );
    assert.equal(treeFeatureTone(token), tone, `${token} has the ${tone} tone`);
  }

  assert.deepEqual(
    Object.keys(FEATURE_TONES).sort(),
    Object.keys(FEATURE_TONES).filter(token => featureOperationKey(token) !== null).sort(),
    'the tone mapping names the same feature operations as the catalog',
  );
  assert.equal(treeFeatureTone('sketch'), 'sketch', 'the aggregate sketch row keeps its own tone');
});

test('unknown tokens stay neutral and no operation is fabricated', () => {
  const unknown = [
    '',
    ' ',
    'unknown',
    'reference',
    'datum',
    'plane',
    'axis',
    'origin',
    'cut',
    'boss',
    'extrude_cut',
    'fillet2',
    'pattern_circular',
    'structural_member',
    'Extrude',
    ' extrude',
    'sketch ',
  ];
  for (const token of unknown) {
    assert.equal(
      treeFeatureTone(token),
      'neutral',
      `${JSON.stringify(token)} is not a real feature operation`,
    );
  }
});

test('the tone class is a fixed base plus the tone modifier', () => {
  assert.equal(TREE_FEATURE_ICON_CLASS, 'sw-tree__feature-icon');

  const classes = {
    extrude: 'add',
    boolean_subtract: 'remove',
    fillet: 'modify',
    pattern: 'pattern',
    sketch: 'sketch',
  };
  for (const [token, tone] of Object.entries(classes)) {
    assert.equal(
      treeFeatureToneClass(token),
      `sw-tree__feature-icon sw-tree__feature-icon--${tone}`,
    );
  }
  assert.equal(
    treeFeatureToneClass('not-a-feature'),
    'sw-tree__feature-icon sw-tree__feature-icon--neutral',
  );
  assert.equal(
    treeFeatureToneClass('fillet'),
    treeFeatureToneClass('shell'),
    'the same tone produces the same class',
  );
  assert.doesNotMatch(
    treeFeatureToneClass('x" onclick="alert(1)'),
    /x|onclick|alert/,
    'a raw token is never interpolated into the class',
  );
});

test('the tone helper is pure and adds no IPC, storage or React', async () => {
  const source = await readModule(TONE);

  assert.doesNotMatch(source, /invoke\(|cad_[a-z_]+|localStorage|sessionStorage|indexedDB|fetch\(/);
  assert.doesNotMatch(source, /@tauri-apps/);
  assert.doesNotMatch(source, /from 'react'|document\.|window\./);
  assert.doesNotMatch(source, /\benum\b|\bnamespace\b/, 'only strippable TypeScript syntax is used');
});

test('MechanicalTree keeps the feature tone class and leaves chrome icons plain', async () => {
  const tree = await readModule(TREE);

  assert.ok(
    tree.includes("import { treeFeatureToneClass } from './tree-feature-tone.ts';"),
    'the tree imports the pure tone helper',
  );
  assert.ok(
    tree.includes("import { treeRowToneClass } from './tree-row-tone.ts';"),
    'the tree imports the row tone helper',
  );
  assert.match(
    tree,
    /<Icon\s+name=\{featureIcon\(row\.token\)\}\s+size=\{13\}\s+className=\{treeFeatureToneClass\(row\.token\)\}\s*\/>/,
    'the feature row icon keeps size 13 and its existing tone class',
  );

  const featureStart = tree.indexOf('{features.map((row, index) => {');
  const featureEnd = tree.indexOf('{rollbackIndex === features.length ? rollbackBar : null}', featureStart);
  assert.ok(featureStart > 0 && featureEnd > featureStart, 'the feature map is present');
  const featureMap = tree.slice(featureStart, featureEnd);
  assert.equal(
    (featureMap.match(/treeFeatureToneClass\(/g) ?? []).length,
    1,
    'the tone class is applied once, to the feature icon',
  );
  assert.equal((featureMap.match(/featureIcon\(/g) ?? []).length, 1);

  for (const icon of [
    '<Icon name="app" size={13} />',
    '<Icon name="open" size={13} />',
    '<Icon name="offset" size={13} />',
    '<Icon name="grid" size={13} />',
    '<Icon name="filter" size={12} />',
    '<Icon name="close" size={11} />',
    '<Icon name="refresh" size={13} />',
  ]) {
    assert.ok(tree.includes(icon), `${icon} keeps its plain folder/toolbar icon`);
  }
  assert.ok(
    !tree.includes('className="sw-tree__feature-icon'),
    'the tone class comes from the helper, not a hand-written row class',
  );
  assert.ok(
    !tree.includes('className="sw-tree__row-icon'),
    'the row tone class comes from the helper, not a hand-written row class',
  );
});

test('the feature row interactions and tree logic are unchanged', async () => {
  const tree = await readModule(TREE);

  assert.ok(tree.includes('onClick={() => void selectRow([row.id])}'));
  assert.ok(tree.includes('onDoubleClick={() => loadFeatureIntoEdit(row)}'));
  assert.ok(tree.includes('onContextMenu={event => {'));
  assert.ok(tree.includes("const selectedClass = selectedKey === rowKey ? ' is-selected' : '';"));
  assert.ok(tree.includes('const filteredRows = filterMechanicalRows(rows, query, row => rowFilterLabel(row, t));'));
  assert.ok(tree.includes('{index === rollbackIndex ? rollbackBar : null}'));
  assert.ok(tree.includes('data-feature-index={index}'));

  const commands = [...new Set([...tree.matchAll(/invoke\('([^']+)'/g)].map(match => match[1]))].sort();
  assert.deepEqual(commands, ['cad_command', 'cad_select_entities']);
  assert.doesNotMatch(tree, /localStorage|sessionStorage|indexedDB|fetch\(|@tauri-apps/);
});

test('the tone stylesheet is mechanical-scoped, self-contained and only recolours', async () => {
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

  for (const [tone, colour] of Object.entries(TONE_COLOURS)) {
    assert.ok(
      stripped.includes(`--mech-tree-feature-${tone}: ${colour};`),
      `${tone} has its stable colour`,
    );
    assert.match(
      stripped,
      new RegExp(
        `\\.sw-tree__feature-icon--${tone}\\s*\\{\\s*color:\\s*var\\(--mech-tree-feature-${tone}\\);\\s*\\}`,
      ),
      `${tone} colours the feature icon through its tone variable`,
    );
  }
  assert.equal(
    new Set(Object.values(TONE_COLOURS)).size,
    Object.values(TONE_COLOURS).length,
    'every tone has its own hue',
  );
  assert.match(
    stripped,
    /\.sw-tree__feature-icon--neutral\s*\{\s*color:\s*inherit;\s*\}/,
    'neutral keeps the row current ink',
  );
  assert.doesNotMatch(
    stripped,
    /\.sw-tree__feature-icon(?:--[a-z]+)?\s*\{[^}]*\b(opacity|background|display|padding|margin|border)\b/,
    'the tone rules only set colour and never override row state or layout',
  );

  // The selected/suppressed/rolled-back row cues keep their own rules; the
  // tone colours sit on top of the inherited ink and stay distinguishable.
  assert.match(stripped, /\.sw-tree__row\.is-selected\s*\{/);
  assert.match(stripped, /\.sw-tree__row\.is-selected\.is-suppressed/);
  assert.match(stripped, /\.sw-tree__row\.is-selected\.is-rolled-back/);

  assert.doesNotMatch(css, /solidworks|sketchup|revit|autocad|dassault|https?:\/\/|@import|url\(/i);
  assert.doesNotMatch(css, /未实现|pending|宿主|host/i);
});

test('the touched tree-tone files stay under the code-file ceiling', async () => {
  const files = [
    [TREE, await readModule(TREE)],
    [CSS, await readModule(CSS)],
    [TONE, await readModule(TONE)],
  ];
  for (const [name, text] of files) {
    const lines = physicalLines(text);
    assert.ok(lines > 0 && lines <= 1000, `${name} is ${lines} lines`);
  }
});
