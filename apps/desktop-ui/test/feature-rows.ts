// Split out of `mechanical-rollback-bar.test.ts` (piece 2) to keep both files within the 500-line gate.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import {
  ROLLBACK_BAR_MENU_ITEMS,
  ROLLBACK_BAR_MENU_SECTION,
  buildRollbackBarMenu,
  rollbackBarAfter,
  rollbackBarCommand,
  rollbackBarMenuCommand,
  rollbackBarMoveCommand,
  rollbackBarTargetAfter,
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

test('moving the bar to a target position uses the target feature order or ROLLFORWARD', () => {
  const rows = list([4, 7, 9, 12]);

  assert.equal(rollbackBarMoveCommand(rows, 1, 2), 'ROLLBACK 7');
  assert.equal(rollbackBarMoveCommand(rows, 2, 1), 'ROLLBACK 4');
  assert.equal(rollbackBarMoveCommand(rows, 2, 4), 'ROLLFORWARD');
  assert.equal(rollbackBarMoveCommand(rows, 0, 1), 'ROLLBACK 4');
  assert.equal(rollbackBarMoveCommand(rows, 4, 1), 'ROLLBACK 4');
});

test('moving to the current position or an unusable target returns no command', () => {
  const rows = list([0, 1, 2]);

  for (const target of [1, 2, 3]) {
    assert.equal(rollbackBarMoveCommand(rows, target, target), null, `target ${target} is current`);
  }
  for (const target of [0, -1, 4, 1.5, NaN, Infinity]) {
    assert.equal(rollbackBarMoveCommand(rows, 2, target), null, `target ${String(target)}`);
  }
  for (const current of [-1, 4, 1.5, NaN, Infinity]) {
    assert.equal(rollbackBarMoveCommand(rows, current, 2), null, `current ${String(current)}`);
  }
  assert.equal(rollbackBarMoveCommand([], 0, 0), null);
  assert.equal(rollbackBarMoveCommand([], 0, 1), null);

  for (const badOrder of [null, -1, 2.5, NaN, 9007199254740992]) {
    const bad = [feature({ id: 1, order: 0 }), feature({ id: 2, order: badOrder })];
    assert.equal(rollbackBarMoveCommand(bad, 1, 2), null, `target with order ${String(badOrder)}`);
  }
});

test('the arrow helpers are the same target helper one step away', () => {
  const rows = list([4, 7, 9, 12]);

  assert.equal(rollbackBarCommand(rows, 2, 'up'), rollbackBarMoveCommand(rows, 2, 1));
  assert.equal(rollbackBarCommand(rows, 2, 'down'), rollbackBarMoveCommand(rows, 2, 3));
  assert.equal(rollbackBarCommand(rows, 4, 'down'), null);
  assert.equal(rollbackBarCommand(rows, 0, 'up'), null);
});

test('a pointer y over the feature row bands maps to an insertion target', () => {
  const bands = [
    { top: 10, bottom: 20 },
    { top: 20, bottom: 30 },
    { top: 30, bottom: 40 },
  ];

  assert.equal(rollbackBarTargetAfter(5, bands), 1, 'above the first row keeps the base feature');
  assert.equal(rollbackBarTargetAfter(14, bands), 1);
  assert.equal(rollbackBarTargetAfter(16, bands), 1);
  assert.equal(rollbackBarTargetAfter(25, bands), 1, 'a center belongs to the row above it');
  assert.equal(rollbackBarTargetAfter(26, bands), 2);
  assert.equal(rollbackBarTargetAfter(35, bands), 2);
  assert.equal(rollbackBarTargetAfter(36, bands), 3);
  assert.equal(rollbackBarTargetAfter(100, bands), 3, 'below the last row is the end');
});

test('missing or invalid row bands refuse a drag target', () => {
  assert.equal(rollbackBarTargetAfter(10, []), null);
  assert.equal(rollbackBarTargetAfter(NaN, [{ top: 0, bottom: 10 }]), null);
  for (const bands of [
    [{ top: NaN, bottom: 10 }],
    [{ top: 0, bottom: Infinity }],
    [{ top: 10, bottom: 10 }],
    [{ top: 20, bottom: 10 }],
    [{ top: 0, bottom: 10 }, { top: 0, bottom: 10 }],
    [{ top: 20, bottom: 30 }, { top: 0, bottom: 10 }],
  ]) {
    assert.equal(rollbackBarTargetAfter(5, bands), null, JSON.stringify(bands));
  }
});

test('the rollback bar menu offers real rollback, roll-forward and roll-to-end actions', () => {
  const rows = list([4, 7, 9, 12]);
  const menu = buildRollbackBarMenu(rows, 2);

  assert.equal(menu.sections.length, 1);
  assert.equal(menu.sections[0].id, ROLLBACK_BAR_MENU_SECTION);
  assert.deepEqual(menu.sections[0].items.map(item => item.id), [
    ROLLBACK_BAR_MENU_ITEMS.rollback,
    ROLLBACK_BAR_MENU_ITEMS.rollforward,
    ROLLBACK_BAR_MENU_ITEMS.rollforwardEnd,
  ]);
  assert.deepEqual(menu.sections[0].items.map(item => item.key), [
    'mechanical.tree.rollback',
    'mechanical.tree.rollforward',
    'mechanical.tree.rollforward_end',
  ]);
  const byId = new Map(menu.sections[0].items.map(item => [item.id, item]));
  assert.equal(byId.get(ROLLBACK_BAR_MENU_ITEMS.rollback).command, 'ROLLBACK 4');
  assert.equal(byId.get(ROLLBACK_BAR_MENU_ITEMS.rollback).enabled, true);
  assert.equal(byId.get(ROLLBACK_BAR_MENU_ITEMS.rollforward).command, 'ROLLBACK 9');
  assert.equal(byId.get(ROLLBACK_BAR_MENU_ITEMS.rollforward).enabled, true);
  assert.equal(byId.get(ROLLBACK_BAR_MENU_ITEMS.rollforwardEnd).command, 'ROLLFORWARD');
  assert.equal(byId.get(ROLLBACK_BAR_MENU_ITEMS.rollforwardEnd).enabled, true);
  assert.equal(rollbackBarMenuCommand(ROLLBACK_BAR_MENU_ITEMS.rollback, rows, 2), 'ROLLBACK 4');
  assert.equal(rollbackBarMenuCommand(ROLLBACK_BAR_MENU_ITEMS.rollforwardEnd, rows, 2), 'ROLLFORWARD');
  assert.equal(rollbackBarMenuCommand('unknown', rows, 2), null);
});

test('rollback bar menu items are disabled when the move is unavailable', () => {
  const rows = list([0, 1, 2]);
  const atBase = buildRollbackBarMenu(rows, 1).sections[0].items;
  assert.deepEqual(atBase.map(item => item.enabled), [false, true, true]);
  assert.equal(atBase[0].command, null);
  assert.equal(rollbackBarMenuCommand(ROLLBACK_BAR_MENU_ITEMS.rollback, rows, 1), null);
  assert.equal(atBase[1].command, 'ROLLBACK 1');
  assert.equal(atBase[2].command, 'ROLLFORWARD');

  const atEnd = buildRollbackBarMenu(rows, 3).sections[0].items;
  assert.deepEqual(atEnd.map(item => item.enabled), [true, false, false]);
  assert.equal(rollbackBarMenuCommand(ROLLBACK_BAR_MENU_ITEMS.rollforward, rows, 3), null);
  assert.equal(rollbackBarMenuCommand(ROLLBACK_BAR_MENU_ITEMS.rollforwardEnd, rows, 3), null);
  assert.equal(atEnd[0].command, 'ROLLBACK 1');

  const one = buildRollbackBarMenu(list([0]), 1).sections[0].items;
  assert.deepEqual(
    one.map(item => item.enabled),
    [false, false, false],
    'one feature leaves every move unavailable',
  );

  const invalid = buildRollbackBarMenu(rows, null).sections[0].items;
  assert.deepEqual(invalid.map(item => item.enabled), [false, false, false]);
  assert.deepEqual(invalid.map(item => item.command), [null, null, null]);

  const badOrder = [feature({ id: 1, order: 0 }), feature({ id: 2, order: null })];
  const invalidRows = buildRollbackBarMenu(badOrder, 1).sections[0].items;
  assert.deepEqual(invalidRows.map(item => item.enabled), [false, false, false]);
});

test('the helpers never mutate the input rows', () => {
  const rows = list([0, 1, 2], ['applied', 'applied', 'rolled_back']);
  const snapshot = JSON.stringify(rows);

  rollbackBarAfter(rows);
  rollbackBarCommand(rows, 2, 'up');
  rollbackBarCommand(rows, 2, 'down');
  rollbackBarMoveCommand(rows, 2, 1);
  rollbackBarTargetAfter(5, [{ top: 0, bottom: 10 }, { top: 10, bottom: 20 }, { top: 20, bottom: 30 }]);
  buildRollbackBarMenu(rows, 2);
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
  assert.ok(
    clean.includes('rollbackBarMoveCommand(features, barAfter, barAfter - 1)')
      && clean.includes('rollbackBarMoveCommand(features, barAfter, barAfter + 1)'),
    'ArrowUp/ArrowDown delegate to the one target helper',
  );
});

test('MechanicalTree derives the bar from the complete feature rows', async () => {
  const tree = await readModule('domains/mechanical/MechanicalTree.tsx');

  assert.match(
    tree,
    /import \{\s*buildRollbackBarMenu,\s*rollbackBarAfter,\s*rollbackBarMenuCommand,\s*rollbackBarMoveCommand,\s*rollbackBarTargetAfter,\s*rollbackBarVisibleIndex,\s*\} from '\.\/rollback-bar\.ts';/,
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
    "className={`sw-tree__rollback${rollbackDrag?.moved === true ? ' is-dragging' : ''}`}",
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
    'onPointerDown={beginRollbackDrag}',
    'onPointerMove={moveRollbackDrag}',
    'onPointerUp={event => endRollbackDrag(event, false)}',
    'onPointerCancel={event => endRollbackDrag(event, true)}',
    'onLostPointerCapture={event => {',
    'onContextMenu={event => {',
  ]) {
    assert.ok(bar.includes(attribute), `the bar carries ${attribute}`);
  }

  assert.ok(bar.includes('if (rollbackDragRef.current !== null || barMenu !== null) return;'));
  assert.ok(bar.includes("event.key !== 'ArrowUp' && event.key !== 'ArrowDown'"));
  assert.ok(bar.includes('event.preventDefault();'));
  assert.ok(bar.includes("void moveRollbackBar(event.key === 'ArrowUp' ? 'up' : 'down');"));
  assert.ok(bar.indexOf('onMouseDown') < bar.indexOf('onKeyDown'));
  assert.ok(bar.indexOf('onPointerDown') < bar.indexOf('onPointerUp'));
  assert.ok(bar.indexOf('onContextMenu') < bar.indexOf('onKeyDown'));
});

test('the bar dispatches real rollback commands through cad_command and refreshes the tree', async () => {
  const tree = await readModule('domains/mechanical/MechanicalTree.tsx');
  const dispatchStart = tree.indexOf('const dispatchRollbackCommand = async');
  const moveStart = tree.indexOf('const moveRollbackBarTo = async', dispatchStart);
  const targetStart = tree.indexOf('const rollbackTargetAt =', moveStart);
  assert.ok(dispatchStart > 0 && moveStart > dispatchStart && targetStart > moveStart);
  const dispatch = tree.slice(dispatchStart, moveStart);
  const move = tree.slice(moveStart, targetStart);

  assert.ok(dispatch.includes('if (rollbackBusyRef.current) return;'));
  assert.ok(dispatch.includes("const answer = await invoke('cad_command', { command });"));
  assert.ok(dispatch.includes('accepted !== true'));
  assert.ok(dispatch.includes('throw new Error(command);'));
  assert.ok(dispatch.includes('setNonce(current => current + 1);'));
  assert.ok(dispatch.includes("setEditError(reason instanceof Error ? reason.message : String(reason));"));
  assert.ok(dispatch.includes('finally {'));
  assert.ok(dispatch.includes('rollbackBusyRef.current = false;'));
  assert.ok(dispatch.includes('setRollbackBusy(false);'));
  assert.ok(
    dispatch.indexOf('rollbackBusyRef.current = true;') < dispatch.indexOf("await invoke('cad_command'"),
    'the guard closes before the dispatch settles',
  );
  assert.doesNotMatch(dispatch, /['"](ROLLBACK|ROLLFORWARD)/, 'no hand-written command literal');

  assert.ok(move.includes('if (rollbackBusyRef.current) return;'));
  assert.ok(move.includes('if (rollbackAfter === null) return;'));
  assert.ok(
    move.includes('const command = rollbackBarMoveCommand(allFeatures, rollbackAfter, targetAfter);'),
    'the target mover uses the complete feature list helper',
  );
  assert.ok(move.includes('if (command === null) return;'));
  assert.ok(move.includes('await dispatchRollbackCommand(command);'));
  assert.ok(
    move.indexOf('if (command === null) return;') < move.indexOf('await dispatchRollbackCommand(command);'),
  );
});

test('ArrowUp/ArrowDown use the same target helper as pointer drags and the menu', async () => {
  const tree = await readModule('domains/mechanical/MechanicalTree.tsx');
  const moveStart = tree.indexOf('const moveRollbackBar = async');
  const moveEnd = tree.indexOf('const rollbackBar =', moveStart);
  assert.ok(moveStart > 0 && moveEnd > moveStart, 'the arrow handler is present');
  const move = tree.slice(moveStart, moveEnd);
  assert.ok(move.includes("const targetAfter = direction === 'up' ? rollbackAfter - 1 : rollbackAfter + 1;"));
  assert.ok(move.includes('await moveRollbackBarTo(targetAfter);'));
  assert.ok(tree.includes("void moveRollbackBar(event.key === 'ArrowUp' ? 'up' : 'down');"));
  assert.ok(tree.includes('const command = rollbackBarMoveCommand(allFeatures, rollbackAfter, targetAfter);'));

  const helper = await readModule('domains/mechanical/rollback-bar.ts');
  assert.match(helper, /rollbackBarMoveCommand\(features, barAfter, barAfter - 1\)/);
  assert.match(helper, /rollbackBarMoveCommand\(features, barAfter, barAfter \+ 1\)/);
});

test('drag uses pointer capture and real row rectangles, committing only on release', async () => {
  const tree = await readModule('domains/mechanical/MechanicalTree.tsx');
  const targetStart = tree.indexOf('const rollbackTargetAt =');
  const dragStart = tree.indexOf('const beginRollbackDrag =', targetStart);
  assert.ok(targetStart > 0 && dragStart > targetStart, 'the target calculation is present');
  const target = tree.slice(targetStart, dragStart);
  assert.ok(target.includes('if (state.tree?.truncated === true) return null;'));
  assert.ok(target.includes('if (rollbackAfter === null || rollbackIndex === null) return null;'));
  assert.ok(target.includes('if (features.length !== allFeatures.length) return null;'));
  assert.ok(target.includes('list.querySelector(`[data-feature-index="${index}"]`)'));
  assert.ok(target.includes('node.getBoundingClientRect()'));
  assert.ok(target.includes('return rollbackBarTargetAfter(clientY, bands);'));

  const menuStart = tree.indexOf('const runRollbackMenu = async', dragStart);
  assert.ok(menuStart > dragStart);
  const drag = tree.slice(dragStart, menuStart);
  assert.ok(drag.includes('if (event.button !== 0) return;'));
  assert.ok(drag.includes('event.preventDefault();'));
  assert.ok(drag.includes('event.stopPropagation();'));
  assert.ok(drag.includes('event.currentTarget.focus();'));
  assert.ok(drag.includes('event.currentTarget.setPointerCapture?.(event.pointerId);'));
  assert.ok(drag.includes('startY: event.clientY,'));
  assert.ok(drag.includes('targetAfter: rollbackAfter,'));
  assert.ok(drag.includes('Math.abs(event.clientY - drag.startY) >= ROLLBACK_DRAG_THRESHOLD'));
  assert.ok(drag.includes('const targetAfter = rollbackTargetAt(event.clientY);'));
  assert.ok(drag.includes('cancelled || !drag.moved ? null : rollbackTargetAt(event.clientY)'));
  assert.ok(drag.includes('event.currentTarget.hasPointerCapture?.(event.pointerId)'));
  assert.ok(drag.includes('event.currentTarget.releasePointerCapture(event.pointerId);'));
  assert.ok(drag.includes('if (cancelled || targetAfter === null || rollbackAfter === null) return;'));
  assert.ok(drag.includes('void moveRollbackBarTo(targetAfter);'));
  assert.ok(
    drag.indexOf('if (cancelled || targetAfter === null || rollbackAfter === null) return;')
      < drag.indexOf('void moveRollbackBarTo(targetAfter);'),
    'a cancelled or invalid drag never dispatches',
  );
  assert.doesNotMatch(drag, /['"](ROLLBACK|ROLLFORWARD)/, 'no hand-written command literal');
});
export { feature, list, physicalLines, placeholders };
