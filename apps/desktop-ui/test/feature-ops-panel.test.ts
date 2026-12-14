// The mechanical Feature Ops surface contract.
//
// The panel sends the already-typed `FEATUREDELETE <order>` and
// `FEATUREREORDER <order> <new_order>` lines; the builders refuse only a
// negative/non-integer order and a reorder to the same order. The tray row and
// both ribbon entries are chrome-local: they open the panel, which owns the
// order inputs, so none carries a router command or a pending sentence.
import test from 'node:test';
import assert from 'node:assert/strict';
import { featureDeleteCommand, featureReorderCommand } from '../src/domains/mechanical/feature-ops.ts';
import { MECHANICAL_TRAY } from '../src/domains/mechanical/tray.ts';
import { MECHANICAL_RIBBON_TABS } from '../src/domains/mechanical/ribbon.ts';
import { SHELL_ACTIONS } from '../src/ribbon/actions.ts';
import { ARGUMENT_COMMANDS } from '../src/commands/gating.ts';

const items = MECHANICAL_RIBBON_TABS.flatMap(tab => tab.panels).flatMap(panel => [...panel.items]);

test('the delete line names exactly one non-negative feature order', () => {
  assert.equal(featureDeleteCommand(0), 'FEATUREDELETE 0');
  assert.equal(featureDeleteCommand(7), 'FEATUREDELETE 7');
  assert.equal(featureDeleteCommand(' 12 '), 'FEATUREDELETE 12');
});

test('the delete builder refuses negative, fractional, non-numeric and non-finite orders', () => {
  for (const value of [-1, 1.5, '', '   ', '1.5', '-2', 'x', NaN, Infinity, -Infinity]) {
    assert.equal(featureDeleteCommand(value), null, String(value));
  }
});

test('the reorder line names two distinct non-negative feature orders', () => {
  assert.equal(featureReorderCommand(0, 1), 'FEATUREREORDER 0 1');
  assert.equal(featureReorderCommand('2', '3'), 'FEATUREREORDER 2 3');
  assert.equal(featureReorderCommand(10, 4), 'FEATUREREORDER 10 4');
});

test('the reorder builder refuses equal orders and unusable orders', () => {
  assert.equal(featureReorderCommand(1, 1), null, 'equal orders are not a reorder');
  assert.equal(featureReorderCommand('01', '1'), null, 'equal numeric orders are not a reorder');
  for (const [from, to] of [
    [-1, 2],
    [1, -1],
    [1.5, 2],
    [1, 2.5],
    ['', 1],
    [1, ''],
    ['x', 1],
    [1, 'y'],
    [NaN, 1],
    [1, Infinity],
  ]) {
    assert.equal(featureReorderCommand(from, to), null, `${String(from)} -> ${String(to)}`);
  }
});

test('the command line admits one order for delete and two distinct orders for reorder', () => {
  assert.equal(ARGUMENT_COMMANDS.FEATUREDELETE.parse('3'), true);
  for (const text of ['', '-1', '3.5', 'x', '3 4']) {
    assert.equal(ARGUMENT_COMMANDS.FEATUREDELETE.parse(text), false, JSON.stringify(text));
  }
  for (const text of ['0 1', '01 2', '4 10']) {
    assert.equal(ARGUMENT_COMMANDS.FEATUREREORDER.parse(text), true, text);
  }
  for (const text of ['', '1', '1 1', '01 1', '1 2 3', '-1 2', '1.5 2', 'x 2']) {
    assert.equal(ARGUMENT_COMMANDS.FEATUREREORDER.parse(text), false, JSON.stringify(text));
  }
});

test('the feature-ops tray panel is a real featureOps body', () => {
  const panel = MECHANICAL_TRAY.find(entry => entry.id === 'feature.ops');
  assert.ok(panel, 'the feature-ops panel is in the mechanical tray');
  assert.equal(panel.kind, 'featureOps');
  assert.equal(panel.titleKey, 'feature.panel.ops');
  assert.equal(panel.pendingKey, undefined, 'the panel is a real body, not a pending row');
});

test('the FEATUREDELETE/FEATUREREORDER ribbon rows open the tray panel through the shell action', () => {
  const remove = items.find(entry => entry.id === 'mechanical.feature_delete');
  const reorder = items.find(entry => entry.id === 'mechanical.feature_reorder');
  assert.ok(remove, 'the feature delete row exists');
  assert.ok(reorder, 'the feature reorder row exists');
  for (const [item, labelKey] of [
    [remove, 'draw.kind.featuredelete'],
    [reorder, 'draw.kind.featurereorder'],
  ]) {
    assert.equal(item.action, SHELL_ACTIONS.featureOps);
    assert.equal(item.labelKey, labelKey);
    assert.equal(item.command, undefined, 'the panel owns the typed command');
    assert.equal(item.pendingKey, undefined);
  }
});
