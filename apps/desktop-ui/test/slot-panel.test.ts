// The mechanical Sketch Slot surface contract.
//
// `SLOT <x1> <y1> <x2> <y2> <width>` is the already-typed host command; the
// builder only refuses inputs the grammar cannot carry (non-finite endpoints, a
// non-positive width, coincident endpoints). The tray row and the ribbon entry
// are chrome-local: both open the panel, which owns the five typed values, so
// neither carries a router command or a pending sentence.
import test from 'node:test';
import assert from 'node:assert/strict';
import { slotCommand } from '../src/domains/mechanical/slot.ts';
import { MECHANICAL_TRAY } from '../src/domains/mechanical/tray.ts';
import { MECHANICAL_RIBBON_TABS } from '../src/domains/mechanical/ribbon.ts';
import { MECHANICAL_MENU } from '../src/domains/mechanical/menu.ts';
import { SHELL_ACTIONS } from '../src/ribbon/actions.ts';

const items = MECHANICAL_RIBBON_TABS.flatMap(tab => tab.panels).flatMap(panel => [...panel.items]);
const menuItems = MECHANICAL_MENU.flatMap(tab => tab.panels).flatMap(panel => [...panel.items]);

test('the slot line is the exact five-value typed form', () => {
  assert.equal(slotCommand(0, 0, 50, 0, 10), 'SLOT 0 0 50 0 10');
  assert.equal(slotCommand('0', '0', '12.5', '-3', '2.5'), 'SLOT 0 0 12.5 -3 2.5');
  assert.equal(slotCommand(-10, 4, 30, 4, 6), 'SLOT -10 4 30 4 6');
});

test('the slot builder refuses non-finite endpoints, a non-positive width and coincident points', () => {
  for (const [x1, y1, x2, y2, width] of [
    [NaN, 0, 50, 0, 10],
    [0, Infinity, 50, 0, 10],
    [0, 0, 'x', 0, 10],
    [0, 0, 50, 0, 0],
    [0, 0, 50, 0, -1],
    [0, 0, 50, 0, 'x'],
    [0, 0, 50, 0, ''],
    [0, 0, 0, 0, 10],
    ['', 0, 50, 0, 10],
  ]) {
    assert.equal(slotCommand(x1, y1, x2, y2, width), null, `${String(x1)},${String(y1)} -> ${String(x2)},${String(y2)} w ${String(width)}`);
  }
});

test('the slot tray panel is a real sketchSlot body', () => {
  const panel = MECHANICAL_TRAY.find(entry => entry.id === 'sketch.slot');
  assert.ok(panel, 'the slot panel is in the mechanical tray');
  assert.equal(panel.kind, 'sketchSlot');
  assert.equal(panel.titleKey, 'mechanical.panel.slot');
  assert.equal(panel.pendingKey, undefined, 'the panel is a real body, not a pending row');
});

test('the slot ribbon row opens the tray panel through the shell action', () => {
  const item = items.find(entry => entry.id === 'mechanical.slot');
  assert.ok(item, 'the Slot row exists');
  assert.equal(item.action, SHELL_ACTIONS.slot);
  assert.equal(item.labelKey, 'draw.kind.slot');
  assert.equal(item.icon, 'rectang');
  assert.equal(item.command, undefined, 'the panel owns the typed command');
  assert.equal(item.pendingKey, undefined);
});

test('the Insert menu Slot row opens the same tray panel instead of staying pending', () => {
  const item = menuItems.find(entry => entry.id === 'mechanical.menu.slot');
  assert.ok(item, 'the Insert menu Slot row exists');
  assert.equal(item.action, SHELL_ACTIONS.slot);
  assert.equal(item.labelKey, 'mechanical.item.slot');
  assert.equal(item.icon, 'rectang');
  assert.equal(item.command, undefined, 'the panel owns the typed command');
  assert.equal(item.pendingKey, undefined, 'the menu row is no longer a pending placeholder');
});
