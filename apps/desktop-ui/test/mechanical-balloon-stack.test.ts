// Round 303: `BALLOONSTACK <x> <y> <item> ...` — the stacked balloon form of
// `BALLOON`. This suite pins the frontend grammar, the catalog/domain rows and
// the new `draw.kind.balloonstack` catalog key. The host owns every semantic
// refusal (sheet, layer 0, geometry, leader rim).
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog } from './helpers.ts';
import { ARGUMENT_COMMANDS } from '../src/commands/gating.ts';
import { COMMAND_CATALOG } from '../src/commands/catalog.ts';
import { commandAllowedInDomain, commandOwnerDomains } from '../src/commands/command-domains.ts';
import { HOST_NAMES } from './helpers.ts';

test('BALLOONSTACK grammar admits default and keyword tails in any order', () => {
  const stack = (text: string) => ARGUMENT_COMMANDS.BALLOONSTACK.parse(text);
  for (const argument of [
    '10 20 1',
    '10 20 1 2 3',
    '10 20 1 1',
    '10.5 -20 1 2',
    '10 20 1 DIRECTION UP',
    '10 20 1 direction down',
    '10 20 1 Direction Left',
    '10 20 1 DIRECTION RIGHT',
    '10 20 1 SPACING 0',
    '10 20 1 SPACING 2.5',
    '10 20 1 spacing 1000',
    '10 20 1 SHAPE CIRCLE',
    '10 20 1 shape square',
    '10 20 1 SHAPE TRIANGLE',
    '10 20 1 SHAPE HEXAGON',
    '10 20 1 SHAPE DIAMOND',
    '10 20 1 SHAPE FLAG',
    '10 20 1 SHAPE PENTAGON',
    '10 20 1 SHAPE FLAG_TRIANGLE',
    '10 20 1 SHAPE CIRCULAR_SPLIT_LINE',
    '10 20 1 SHAPE BOX',
    '10 20 1 SHAPE SQUARE_SPLIT_LINE',
    '10 20 1 SHAPE NONE',
    '10 20 1 SHAPE UNDERLINE',
    '10 20 1 SHAPE SQUARE_CIRCLE_INSPECTION',
    '10 20 1 SIZE TIGHT',
    '10 20 1 size 10',
    '10 20 1 SIZE 0.5',
    '10 20 1 LEADER 80 220',
    '10 20 1 2 LEADER 80 220 90 230',
    '10 20 1 2 3 DIRECTION RIGHT SPACING 3 SHAPE BOX SIZE TIGHT LEADER 50 60 70 80 90 100',
    '10 20 1 LEADER 80 220 SHAPE SQUARE',
    '10 20 1 SHAPE SQUARE LEADER 80 220',
    '10 20 1 DIRECTION DOWN SHAPE NONE SIZE 7 SPACING 1',
  ]) {
    assert.equal(stack(argument), true, argument);
  }
  const sixtyFour = Array.from({ length: 64 }, () => '1').join(' ');
  assert.equal(stack(`10 20 ${sixtyFour}`), true, '64 items are admitted');
});

test('BALLOONSTACK grammar refuses malformed items, keywords and leader counts', () => {
  const stack = (text: string) => ARGUMENT_COMMANDS.BALLOONSTACK.parse(text);
  const sixtyFive = Array.from({ length: 65 }, () => '1').join(' ');
  for (const argument of [
    '',
    '10 20',
    '10 20 DIRECTION UP',
    '10 20 x',
    '10 20 0',
    '10 20 -1',
    '10 20 1.5',
    '10 NaN 1',
    '10 20 1 TRAILER',
    `10 20 ${sixtyFive}`,
    '10 20 1 DIRECTION',
    '10 20 1 DIRECTION SIDEWAYS',
    '10 20 1 DIRECTION UP DIRECTION DOWN',
    '10 20 1 SPACING',
    '10 20 1 SPACING -1',
    '10 20 1 SPACING 1000.1',
    '10 20 1 SPACING NaN',
    '10 20 1 SPACING inf',
    '10 20 1 SPACING 2 SPACING 3',
    '10 20 1 SHAPE',
    '10 20 1 SHAPE NOPE',
    '10 20 1 SHAPE BOX SHAPE CIRCLE',
    '10 20 1 SIZE',
    '10 20 1 SIZE 0',
    '10 20 1 SIZE 1000.1',
    '10 20 1 SIZE NaN',
    '10 20 1 SIZE LEADER 1 2',
    '10 20 1 SIZE TIGHT SIZE TIGHT',
    '10 20 1 LEADER',
    '10 20 1 LEADER 80',
    '10 20 1 2 LEADER 1 2 3',
    '10 20 1 2 LEADER 1 2 3 4 5',
    '10 20 1 LEADER 80 NaN',
    '10 20 1 LEADER 80 inf',
    '10 20 1 LEADER 80 90 LEADER 1 2',
  ]) {
    assert.equal(stack(argument), false, argument);
  }
});

test('BALLOONSTACK is catalogued, mechanical-owned and in the host vocabulary', () => {
  const row = COMMAND_CATALOG.find(command => command.id === 'BALLOONSTACK');
  assert.ok(row, 'BALLOONSTACK is catalogued');
  assert.equal(row.labelKey, 'draw.kind.balloonstack');
  assert.equal(row.icon, 'circle');
  assert.equal(row.group, 'annotate');
  assert.deepEqual(commandOwnerDomains('BALLOONSTACK'), ['mechanical']);
  assert.equal(commandAllowedInDomain('BALLOONSTACK', 'mechanical'), true);
  for (const other of ['cad2d', 'bim', 'concept']) {
    assert.equal(commandAllowedInDomain('BALLOONSTACK', other), false, other);
  }
  assert.ok(HOST_NAMES.includes('BALLOONSTACK'), 'the host vocabulary mirror carries the selector');
});

test('both catalogs carry draw.kind.balloonstack with the exact bilingual copy', async () => {
  const zh = await readCatalog('zh-CN') as Record<string, string>;
  const en = await readCatalog('en') as Record<string, string>;
  assert.deepEqual(Object.keys(zh).sort(), Object.keys(en).sort());
  assert.equal(Object.keys(zh).length, 11546);
  assert.equal(Object.keys(en).length, 11546);
  assert.equal(zh['draw.kind.balloonstack'], '成组序号');
  assert.equal(en['draw.kind.balloonstack'], 'Stacked Balloons');
  assert.equal(zh['draw.kind.balloonstack.hint'], undefined, 'no hint key is added');
  assert.equal(en['draw.kind.balloonstack.hint'], undefined, 'no hint key is added');
});
