// The BOM extra-column clear form: a blank input builds the two-token
// `BOMSET <item> <KEY>` line (the host trims the value and removes the
// override), while a non-blank value keeps the three-token line. The panel
// keeps its single `cad_command` funnel and never pre-filters the blank.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readModule } from './helpers.ts';
import { bomSetValueCommand } from '../src/domains/drawing/bom.ts';

test('a blank extra-column value sends the two-token BOMSET clear line', () => {
  assert.equal(bomSetValueCommand(3, 'MATERIAL', ''), 'BOMSET 3 MATERIAL');
  assert.equal(bomSetValueCommand(3, 'MATERIAL', '   '), 'BOMSET 3 MATERIAL');
  assert.equal(bomSetValueCommand(3, 'MATERIAL', '\t \n'), 'BOMSET 3 MATERIAL');
  assert.equal(bomSetValueCommand(3, 'A1', ''), 'BOMSET 3 A1');
  assert.equal(
    bomSetValueCommand(3, 'ABCDEFGHIJKLMNOP', ''),
    'BOMSET 3 ABCDEFGHIJKLMNOP',
  );
});

test('a non-blank extra-column value keeps the three-token BOMSET line', () => {
  assert.equal(bomSetValueCommand(3, 'MATERIAL', ' AL 6061 '), 'BOMSET 3 MATERIAL AL 6061');
  assert.equal(
    bomSetValueCommand(3, 'MATERIAL', 'stainless steel'),
    'BOMSET 3 MATERIAL stainless steel',
  );
  assert.equal(
    bomSetValueCommand(3, 'MATERIAL', 'a'.repeat(128)),
    `BOMSET 3 MATERIAL ${'a'.repeat(128)}`,
  );
});

test('the clear form still refuses invalid item, key and over-budget text', () => {
  for (const item of [0, -1, 1.5, NaN] as const) {
    assert.equal(bomSetValueCommand(item, 'MATERIAL', ''), null, `item ${String(item)}`);
  }
  for (const key of ['', 'material', 'BAD-KEY', 'A.B', 'ABCDEFGHIJKLMNOPQ', '1MATERIAL', '_X'] as const) {
    assert.equal(bomSetValueCommand(1, key, ''), null, `key ${JSON.stringify(key)}`);
  }
  assert.equal(bomSetValueCommand(1, 'MATERIAL', 'a'.repeat(129)), null, 'over 128 bytes');
  assert.equal(bomSetValueCommand(1, 'MATERIAL', 'A\u0001B'), null, 'control character');
});

test('the BOM panel forwards blank extra-column inputs to the clear builder', async () => {
  const source = await readModule('domains/drawing/BomPanel.tsx');
  assert.match(source, /bomSetValueCommand\(row\.item, column\.key, value\)/);
  assert.match(source, /const value = extra\[`\$\{row\.item\}:\$\{column\.key\}`\] \?\? '';/);
  assert.match(source, /Empty input builds the two-token `BOMSET <item> <KEY>` clear line/);
  assert.doesNotMatch(source, /if \(value\.trim\(\) === ''\)/);
  assert.match(source, /invoke\('cad_command', \{ command \}\)/);
  assert.equal((source.match(/invoke\(/g) ?? []).length, 1, 'one cad_command funnel only');
  assert.match(source, /role="alert"/);
});
