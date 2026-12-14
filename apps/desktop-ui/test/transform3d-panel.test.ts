// The mechanical 3D Transform surface contract.
//
// The panel sends the already-typed `MIRROR3D <X|Y|Z>` and
// `ROTATE3D <X|Y|Z> <deg>` lines; the builders refuse only an unknown axis or an
// empty/non-finite angle. The tray row and both ribbon entries are chrome-local:
// they open the panel, which owns the axis/angle choice, so none carries a
// router command or a pending sentence.
import test from 'node:test';
import assert from 'node:assert/strict';
import { mirror3dCommand, rotate3dCommand } from '../src/domains/mechanical/transform3d.ts';
import { MECHANICAL_TRAY } from '../src/domains/mechanical/tray.ts';
import { MECHANICAL_RIBBON_TABS } from '../src/domains/mechanical/ribbon.ts';
import { SHELL_ACTIONS } from '../src/ribbon/actions.ts';

const items = MECHANICAL_RIBBON_TABS.flatMap(tab => tab.panels).flatMap(panel => [...panel.items]);

test('the mirror line names exactly one case-insensitive world axis', () => {
  assert.equal(mirror3dCommand('X'), 'MIRROR3D X');
  assert.equal(mirror3dCommand(' z '), 'MIRROR3D Z');
  for (const axis of ['', 'W', 'XY', '1', 'Y Z']) {
    assert.equal(mirror3dCommand(axis), null, JSON.stringify(axis));
  }
});

test('the rotate line names one world axis plus one finite angle', () => {
  assert.equal(rotate3dCommand('Y', 90), 'ROTATE3D Y 90');
  assert.equal(rotate3dCommand('x', '-45.5'), 'ROTATE3D X -45.5');
  assert.equal(rotate3dCommand('z', '30'), 'ROTATE3D Z 30');
  for (const [axis, angle] of [
    ['W', 90],
    ['X', ''],
    ['X', '   '],
    ['X', 'abc'],
    ['X', NaN],
    ['X', Infinity],
  ]) {
    assert.equal(rotate3dCommand(axis, angle), null, `${axis}/${String(angle)}`);
  }
});

test('the transform tray panel is a real transform3d body', () => {
  const panel = MECHANICAL_TRAY.find(entry => entry.id === 'modify.transform3d');
  assert.ok(panel, 'the transform panel is in the mechanical tray');
  assert.equal(panel.kind, 'transform3d');
  assert.equal(panel.titleKey, 'modify.panel.transform3d');
  assert.equal(panel.pendingKey, undefined, 'the panel is a real body, not a pending row');
});

test('the MIRROR3D/ROTATE3D ribbon rows open the tray panel through the shell action', () => {
  const mirror = items.find(entry => entry.id === 'mechanical.sketch_mirror3d');
  const rotate = items.find(entry => entry.id === 'mechanical.sketch_rotate3d');
  assert.ok(mirror, 'the MIRROR3D row exists');
  assert.ok(rotate, 'the ROTATE3D row exists');
  for (const [item, labelKey] of [[mirror, 'draw.kind.mirror3d'], [rotate, 'draw.kind.rotate3d']]) {
    assert.equal(item.action, SHELL_ACTIONS.transform3d);
    assert.equal(item.labelKey, labelKey);
    assert.equal(item.command, undefined, 'the panel owns the typed command');
    assert.equal(item.pendingKey, undefined);
  }
});
