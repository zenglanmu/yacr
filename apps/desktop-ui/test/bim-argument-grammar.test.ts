// The BIM architecture/framing typed-command grammars.
//
// These predicates are the chrome's local **syntax** gate only; the host owns
// every semantic refusal. The contracts pin the shapes so a typed `WALL …` /
// `BEAM …` / `COLUMN …` line is not refused locally before it can reach the
// router, while a malformed line still stops in the chrome.
import test from 'node:test';
import assert from 'node:assert/strict';
import { ARCHITECTURE_ARGUMENT_COMMANDS } from '../src/commands/argument-architecture-grammar.ts';

function parse(selector: string, argument: string): boolean {
  const spec = ARCHITECTURE_ARGUMENT_COMMANDS[selector];
  assert.ok(spec, `${selector} is registered`);
  return spec.parse(argument);
}

test('WALL takes six decimals and an optional name', () => {
  assert.equal(parse('WALL', '0 0 10 0 0.2 3'), true);
  assert.equal(parse('WALL', '0 0 10 0 0.2 3 Wall A'), true);
  assert.equal(parse('WALL', '-1.5 +2 3 4 0.5 2.5'), true);
  assert.equal(parse('WALL', '0 0 10 0 0.2'), false);
  assert.equal(parse('WALL', '0 0 10 0 0.2 nope'), false);
});

test('FLOOR/ROOF take at most one thickness', () => {
  for (const selector of ['FLOOR', 'ROOF']) {
    assert.equal(parse(selector, '0.2'), true);
    assert.equal(parse(selector, ''), false);
    assert.equal(parse(selector, '0.2 extra'), false);
  }
});

test('DOOR/WINDOW keep their exact arity', () => {
  assert.equal(parse('DOOR', '0.5 0.9 2.1'), true);
  assert.equal(parse('DOOR', '0.5 0.9'), false);
  assert.equal(parse('WINDOW', '0.5 1.2 1.5 0.9'), true);
  assert.equal(parse('WINDOW', '0.5 1.2 1.5'), false);
});

test('LEVEL/GRIDLINE take a numeric prefix and an optional name', () => {
  assert.equal(parse('LEVEL', '3'), true);
  assert.equal(parse('LEVEL', '3 Level 1'), true);
  assert.equal(parse('LEVEL', 'nope'), false);
  assert.equal(parse('GRIDLINE', '0 0 10 0'), true);
  assert.equal(parse('GRIDLINE', '0 0 10 0 A'), true);
  assert.equal(parse('GRIDLINE', '0 0 10'), false);
});

test('ROOM needs a name and ELEVATION needs a known direction', () => {
  assert.equal(parse('ROOM', 'Office 101'), true);
  assert.equal(parse('ROOM', '   '), false);
  assert.equal(parse('ELEVATION', 'North FRONT'), true);
  assert.equal(parse('ELEVATION', 'North front'), true);
  assert.equal(parse('ELEVATION', 'North SIDE'), false);
  assert.equal(parse('ELEVATION', 'North'), false);
});

test('BEAM/BRACE take eight decimals and COLUMN a height', () => {
  for (const selector of ['BEAM', 'BRACE']) {
    assert.equal(parse(selector, '0 0 2 6 0 2 0.2 0.4'), true);
    assert.equal(parse(selector, '0 0 2 6 0 2 0.2 0.4 Beam A'), true);
    assert.equal(parse(selector, '0 0 2 6 0 2 0.2'), false);
    assert.equal(parse(selector, '0 0 2 6 0 2 0.2 nope'), false);
  }
  assert.equal(parse('COLUMN', '3'), true);
  assert.equal(parse('COLUMN', '3 Column A'), true);
  assert.equal(parse('COLUMN', 'tall'), false);
});
