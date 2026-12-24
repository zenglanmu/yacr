// The mechanical FeatureManager rollback bar.
//
// Pure placement/movement helpers are exercised directly; the component,
// stylesheet and catalogs are pinned by reading the shipped source. No DOM,
// React or host is involved.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import {
  rollbackBarAfter,
  rollbackBarCommand,
  rollbackBarVisibleIndex,
} from '../src/domains/mechanical/rollback-bar.ts';

/** Build one feature row, defaulting to an applied EXTRUDE at order 0. */
function feature(overrides = {}) {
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
    ...overrides,
  };
}

/** Build an ascending feature list with distinct ids. */
function list(orders, statuses = []) {
  return orders.map((order, index) => feature({
    id: index + 1,
    order,
    status: statuses[index] ?? 'applied',
  }));
}

function physicalLines(text) {
  return text.endsWith('\n') ? text.slice(0, -1).split('\n').length : text.split('\n').length;
}

function placeholders(text) {
  return [...text.matchAll(/\{([A-Za-z_][A-Za-z0-9_]*)\}/g)].map(match => match[1]).sort();
}

test('no feature rows means no rollback bar', () => {
  assert.equal(rollbackBarAfter([]), null);
  assert.equal(rollbackBarVisibleIndex([], [], 0), null);
  assert.equal(rollbackBarCommand([], 0, 'up'), null);
  assert.equal(rollbackBarCommand([], 0, 'down'), null);
});

test('with no rolled-back feature the bar sits after every feature', () => {
  assert.equal(rollbackBarAfter(list([0, 1, 2])), 3);
  assert.equal(
    rollbackBarAfter(list([0, 1, 2], ['applied', 'suppressed', 'schema_only'])),
    3,
    'suppressed and schema-only rows are not rolled back',
  );
});

test('a rolled-back suffix puts the bar before its first rolled-back feature', () => {
  assert.equal(
    rollbackBarAfter(list([0, 1, 2, 3], ['applied', 'applied', 'rolled_back', 'rolled_back'])),
    2,
  );
  assert.equal(rollbackBarAfter(list([5, 8, 11], ['applied', 'rolled_back', 'rolled_back'])), 1);
  assert.equal(rollbackBarAfter(list([0, 1], ['rolled_back', 'rolled_back'])), 0);
});

test('a non-rolled-back row after a rolled-back one is refused', () => {
  assert.equal(
    rollbackBarAfter(list([0, 1, 2], ['applied', 'rolled_back', 'applied'])),
    null,
  );
});

test('placement validates the real order, including the host order assumption', () => {
  for (const order of [null, undefined, -1, 2.5, NaN, Infinity, 9007199254740992, '1']) {
    assert.equal(
      rollbackBarAfter([feature({ id: 1, order: 0 }), feature({ id: 2, order })]),
      null,
      `order ${String(order)} must refuse placement`,
    );
  }
  assert.equal(rollbackBarAfter(list([2, 1, 0])), null, 'descending host order is refused');
  assert.equal(rollbackBarAfter(list([0, 0])), null, 'duplicate orders are refused');
  assert.equal(rollbackBarAfter(list([3, 7, 9])), 3, 'gaps are fine in evaluation order');
});

test('up rolls back one more feature and keeps the base feature', () => {
  const rows = list([0, 1, 2]);

  assert.equal(rollbackBarCommand(rows, 0, 'up'), null);
  assert.equal(rollbackBarCommand(rows, 1, 'up'), null, 'the base feature stays applied');
  assert.equal(rollbackBarCommand(rows, 2, 'up'), 'ROLLBACK 0');
  assert.equal(rollbackBarCommand(rows, 3, 'up'), 'ROLLBACK 1');
});

test('down rolls forward one feature and clears the marker at the end', () => {
  const rows = list([0, 1, 2]);

  assert.equal(rollbackBarCommand(rows, 3, 'down'), null, 'already at the end');
  assert.equal(rollbackBarCommand(rows, 2, 'down'), 'ROLLFORWARD');
  assert.equal(rollbackBarCommand(rows, 1, 'down'), 'ROLLBACK 1');
  assert.equal(rollbackBarCommand(rows, 0, 'down'), 'ROLLBACK 0');
});

test('move commands use the target feature order rather than its index', () => {
  const rows = list([4, 7, 9, 12]);

  assert.equal(rollbackBarCommand(rows, 2, 'up'), 'ROLLBACK 4');
  assert.equal(rollbackBarCommand(rows, 3, 'up'), 'ROLLBACK 7');
  assert.equal(rollbackBarCommand(rows, 2, 'down'), 'ROLLBACK 9');
  assert.equal(rollbackBarCommand(rows, 3, 'down'), 'ROLLFORWARD');
});

test('an unusable bar index, order or direction returns no command', () => {
  const rows = list([0, 1, 2]);

  for (const barAfter of [-1, 4, 1.5, NaN, Infinity]) {
    assert.equal(rollbackBarCommand(rows, barAfter, 'up'), null, `up at ${String(barAfter)}`);
    assert.equal(rollbackBarCommand(rows, barAfter, 'down'), null, `down at ${String(barAfter)}`);
  }
  assert.equal(rollbackBarCommand(rows, 2, 'sideways'), null);

  for (const badOrder of [null, -1, 2.5, NaN, 9007199254740992]) {
    const bad = [feature({ id: 1, order: 0 }), feature({ id: 2, order: badOrder })];
    assert.equal(rollbackBarCommand(bad, 2, 'up'), null, `up with order ${String(badOrder)}`);
    assert.equal(
      rollbackBarCommand(bad, 1, 'down'),
      null,
      `down/ROLLFORWARD with order ${String(badOrder)}`,
    );
  }
});

test('the helpers never mutate the input rows', () => {
  const rows = list([0, 1, 2], ['applied', 'applied', 'rolled_back']);
  const snapshot = JSON.stringify(rows);

  rollbackBarAfter(rows);
  rollbackBarCommand(rows, 2, 'up');
  rollbackBarCommand(rows, 2, 'down');
  rollbackBarVisibleIndex(rows, rows, 2);

  assert.equal(JSON.stringify(rows), snapshot);
  assert.equal(rows[0].id, 1);
});

test('the bar only renders when the filtered list still shows every feature', () => {
  const rows = list([0, 1, 2], ['applied', 'applied', 'rolled_back']);
  const sameRows = rows.slice();

  assert.equal(rollbackBarVisibleIndex(rows, sameRows, 2), 2, 'a shallow copy of the same rows is fine');
  assert.equal(
    rollbackBarVisibleIndex(rows, rows.filter(row => row.status !== 'rolled_back'), 2),
    null,
    'hiding the first rolled-back row hides the bar',
  );
  assert.equal(
    rollbackBarVisibleIndex(rows, rows.filter(row => row.id !== 2), 2),
    null,
    'hiding any feature hides the bar',
  );
  assert.equal(rollbackBarVisibleIndex(rows, [rows[1], rows[0], rows[2]], 2), null);
  assert.equal(rollbackBarVisibleIndex(rows, [], 2), null);
  assert.equal(rollbackBarVisibleIndex(rows, rows, 4), null);
  assert.equal(rollbackBarVisibleIndex(rows, rows, -1), null);
});

test('the rollback helper module is pure: no DOM, IPC or storage', async () => {
  const source = await readModule('domains/mechanical/rollback-bar.ts');
  const clean = source.replace(/\/\*[\s\S]*?\*\//g, '').replace(/\/\/[^\n]*/g, '');

  assert.doesNotMatch(clean, /\b(invoke|fetch|navigator|globalThis)\b/);
  assert.doesNotMatch(clean, /\b(window|document|localStorage|sessionStorage|indexedDB)\s*[.[]/);
  assert.doesNotMatch(clean, /'cad_[a-z_]+'/);
  assert.match(clean, /import \{ featureRollbackCommand, featureRollforwardCommand \} from '\.\/tree\.ts';/);
  assert.ok(clean.includes('featureRollbackCommand(order)'), 'ROLLBACK is built by the existing builder');
  assert.ok(clean.includes('featureRollforwardCommand()'), 'ROLLFORWARD is the existing builder');
  assert.doesNotMatch(clean, /`ROLLBACK \$\{/, 'the command text is never hand-assembled');
});

test('MechanicalTree derives the bar from the complete feature rows', async () => {
  const tree = await readModule('domains/mechanical/MechanicalTree.tsx');

  assert.match(
    tree,
    /import \{\s*rollbackBarAfter,\s*rollbackBarCommand,\s*rollbackBarVisibleIndex,\s*\} from '\.\/rollback-bar\.ts';/,
  );
  assert.match(tree, /const allFeatures = rows\.filter\(row => row\.kind === 'feature'\);/);
  assert.match(tree, /const features = filteredRows\.filter\(row => row\.kind === 'feature'\);/);
  assert.match(
    tree,
    /const rollbackAfter = state\.tree\?\.truncated === true \? null : rollbackBarAfter\(allFeatures\);/,
    'the bar position is computed from every feature row, and not from a truncated page',
  );
  assert.match(
    tree,
    /const rollbackIndex = rollbackAfter === null\s*\? null\s*: rollbackBarVisibleIndex\(allFeatures, features, rollbackAfter\);/,
    'a filter that hides any feature hides the bar',
  );
});

test('the bar node is a focusable separator rendered inside the feature list', async () => {
  const tree = await readModule('domains/mechanical/MechanicalTree.tsx');

  assert.match(tree, /\{features\.map\(\(row, index\) => \{/);
  assert.ok(tree.includes('{index === rollbackIndex ? rollbackBar : null}'));
  assert.ok(tree.includes('{rollbackIndex === features.length ? rollbackBar : null}'));

  const barAt = tree.indexOf('{index === rollbackIndex ? rollbackBar : null}');
  const rowAfter = tree.indexOf('className={`sw-tree__row${row.status', barAt);
  assert.ok(barAt > 0, 'the bar is inserted in the feature list');
  assert.ok(rowAfter > barAt, 'the bar is rendered before the feature row at its index');
  assert.ok(
    tree.indexOf('{rollbackIndex === features.length ? rollbackBar : null}') > rowAfter,
    'the end position renders after the last feature row',
  );

  const start = tree.indexOf('const rollbackBar =');
  const end = tree.indexOf('return (', start);
  assert.ok(start > 0 && end > start, 'the bar JSX is present');
  const bar = tree.slice(start, end);

  for (const attribute of [
    'className="sw-tree__rollback"',
    'role="separator"',
    'aria-orientation="horizontal"',
    "aria-label={t('mechanical.tree.rollback_bar')}",
    "title={t('mechanical.tree.rollback_bar')}",
    'tabIndex={0}',
    'aria-valuemin={1}',
    'aria-valuemax={allFeatures.length}',
    'aria-valuenow={rollbackAfter}',
    'aria-busy={rollbackBusy}',
    'onMouseDown={event => event.currentTarget.focus()}',
  ]) {
    assert.ok(bar.includes(attribute), `the bar carries ${attribute}`);
  }

  assert.ok(bar.includes("event.key !== 'ArrowUp' && event.key !== 'ArrowDown'"));
  assert.ok(bar.includes('event.preventDefault();'));
  assert.ok(bar.includes("void moveRollbackBar(event.key === 'ArrowUp' ? 'up' : 'down');"));
  assert.ok(bar.indexOf('onMouseDown') < bar.indexOf('onKeyDown'));
});

test('the bar dispatches real rollback commands through cad_command and refreshes the tree', async () => {
  const tree = await readModule('domains/mechanical/MechanicalTree.tsx');
  const start = tree.indexOf('const moveRollbackBar = async');
  const end = tree.indexOf('const rollbackBar =');
  assert.ok(start > 0 && end > start, 'the move handler is present');
  const move = tree.slice(start, end);

  assert.ok(move.includes('if (rollbackBusyRef.current) return;'));
  assert.ok(move.includes('if (rollbackAfter === null) return;'));
  assert.ok(
    move.includes('const command = rollbackBarCommand(allFeatures, rollbackAfter, direction);'),
    'the handler uses the complete feature list helper',
  );
  assert.ok(move.includes('if (command === null) return;'));
  assert.ok(move.includes("const answer = await invoke('cad_command', { command });"));
  assert.ok(move.includes('accepted !== true'));
  assert.ok(move.includes('throw new Error(command);'));
  assert.ok(move.includes('setNonce(current => current + 1);'));
  assert.ok(move.includes("setEditError(reason instanceof Error ? reason.message : String(reason));"));
  assert.ok(move.includes('finally {'));
  assert.ok(move.includes('rollbackBusyRef.current = false;'));
  assert.ok(move.includes('setRollbackBusy(false);'));
  assert.ok(
    move.indexOf('rollbackBusyRef.current = true;') < move.indexOf("await invoke('cad_command'"),
    'the guard closes before the dispatch settles',
  );
  assert.ok(move.indexOf('rollbackBusyRef.current = true;') > move.indexOf('if (command === null) return;'));
  assert.doesNotMatch(move, /['"](ROLLBACK|ROLLFORWARD)/, 'no hand-written command literal');
});

test('the bar wiring leaves the existing feature actions and command set intact', async () => {
  const tree = await readModule('domains/mechanical/MechanicalTree.tsx');

  assert.match(tree, /onClick=\{\(\) => void selectRow\(\[row\.id\]\)\}/);
  assert.match(tree, /onDoubleClick=\{\(\) => loadFeatureIntoEdit\(row\)\}/);
  assert.match(tree, /onContextMenu=\{event => \{/);
  assert.match(tree, /title=\{statusKey === null \? row\.status : t\(statusKey\)\}/);
  assert.match(tree, /if \(item\.id === FEATURE_MENU_ITEMS\.edit\) \{/);

  const commands = [...new Set([...tree.matchAll(/invoke\('([^']+)'/g)].map(match => match[1]))].sort();
  assert.deepEqual(commands, ['cad_command', 'cad_select_entities']);
  assert.doesNotMatch(tree, /localStorage|sessionStorage|indexedDB|fetch\(/);
  assert.doesNotMatch(tree, /@tauri-apps/);
});

test('the rollback bar stylesheet stays mechanical-scoped and self-contained', async () => {
  const css = await readModule('domains/mechanical/mechanical-manager.css');
  const shared = await readModule('style.css');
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
  assert.ok(stripped.includes('.sw-tree__rollback'), 'the bar class is styled');
  assert.match(stripped, /--mech-rollback-bar:\s*#368dc3;/i);
  assert.match(stripped, /--mech-rollback-bar-hover:\s*#7ccef7;/i);
  const rollbackRules = stripped.slice(stripped.indexOf('.sw-tree__rollback'));
  assert.match(rollbackRules, /background:\s*var\(--mech-rollback-bar\);/);
  assert.match(rollbackRules, /background:\s*var\(--mech-rollback-bar-hover\);/);
  assert.doesNotMatch(
    rollbackRules,
    /var\(--accent\b/,
    'the bar no longer uses the red accent',
  );
  assert.match(stripped, /\.sw-tree__rollback:focus-visible/);
  assert.match(stripped, /\.sw-tree__rollback:focus-visible::before/);
  assert.match(stripped, /\.sw-tree__rollback\[aria-busy="true"\]/);
  assert.match(stripped, /cursor:\s*ns-resize;/);
  assert.doesNotMatch(css, /solidworks|sketchup|revit|autocad|https?:\/\/|@import|url\(/i);
  assert.doesNotMatch(css, /未实现|pending|宿主|host/i);
  assert.ok(!shared.includes('sw-tree__rollback'), 'the shared stylesheet is untouched');
});

test('both catalogs carry the rollback-bar key and keep neutral copy', async () => {
  const [zh, en] = await Promise.all([readCatalog('zh-CN'), readCatalog('en')]);
  const key = 'mechanical.tree.rollback_bar';

  assert.deepEqual(Object.keys(zh).sort(), Object.keys(en).sort());
  assert.equal(typeof zh[key], 'string', `zh-CN is missing ${key}`);
  assert.equal(typeof en[key], 'string', `en is missing ${key}`);
  assert.ok(zh[key].length > 0 && en[key].length > 0, `${key} is empty`);
  assert.deepEqual(placeholders(zh[key]), placeholders(en[key]), `${key} placeholders differ`);
  assert.match(zh[key], /回滚/);
  assert.match(en[key], /rollback/i);
  for (const value of [zh[key], en[key]]) {
    assert.doesNotMatch(value, /solidworks|sketchup|revit|autocad/i);
    assert.doesNotMatch(value, /未实现|pending|宿主|host|not implemented/i);
  }
});

test('the touched rollback-bar files stay under the code-file ceiling', async () => {
  const files = [
    ['domains/mechanical/rollback-bar.ts', await readModule('domains/mechanical/rollback-bar.ts')],
    ['domains/mechanical/MechanicalTree.tsx', await readModule('domains/mechanical/MechanicalTree.tsx')],
    ['domains/mechanical/mechanical-manager.css', await readModule('domains/mechanical/mechanical-manager.css')],
  ];
  for (const [name, text] of files) {
    const lines = physicalLines(text);
    assert.ok(lines > 0 && lines <= 1000, `${name} is ${lines} lines`);
  }
});
