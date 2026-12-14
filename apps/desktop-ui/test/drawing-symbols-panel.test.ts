// Drawing-symbols panel contracts: the three typed write lines and the tray row.
//
// The builders are the only thing the panel adds; the commands already exist on
// the host. These cases pin the exact spelling the host grammar accepts and the
// `null` (report-before-IPC) set for unusable inputs.
import test from 'node:test';
import assert from 'node:assert/strict';
import { MECHANICAL_TRAY } from '../src/domains/mechanical/tray.ts';
import {
  balloonCommand,
  datumFeatureCommand,
  geomTolCommand,
} from '../src/domains/drawing/symbols.ts';

test('a balloon line names a positive item and finite paper coordinates', () => {
  assert.equal(balloonCommand(1, 35, 200), 'BALLOON 1 35 200');
  assert.equal(balloonCommand('7', '10.5', '-2'), 'BALLOON 7 10.5 -2');
  assert.equal(balloonCommand(' 12 ', 0, 0), 'BALLOON 12 0 0');
});

test('a balloon item must be a positive integer', () => {
  for (const item of [0, -1, 1.5, '0', '-1', '1.5', 'x', ''] as const) {
    assert.equal(balloonCommand(item, 35, 200), null, `item ${String(item)}`);
  }
});

test('a datum-feature line trims a 1-2 character uppercase label', () => {
  assert.equal(datumFeatureCommand('A', 35, 200), 'DATUMFEATURE A 35 200');
  assert.equal(datumFeatureCommand(' Z9 ', '12', '34.5'), 'DATUMFEATURE Z9 12 34.5');
  assert.equal(datumFeatureCommand('12', 0, 0), 'DATUMFEATURE 12 0 0');
});

test('a datum label rejects lowercase, overlong, non-ASCII and empty letters', () => {
  for (const letter of ['', '  ', 'a', 'ab', 'abc', 'A-', 'A1B', 'Ä'] as const) {
    assert.equal(datumFeatureCommand(letter, 35, 200), null, `letter ${JSON.stringify(letter)}`);
  }
});

test('a tolerance line carries trimmed free text after finite coordinates', () => {
  assert.equal(geomTolCommand(35, 200, 'Flatness 0.05'), 'GEOMTOL 35 200 Flatness 0.05');
  assert.equal(geomTolCommand('35', '200', '  Profile 0.1  '), 'GEOMTOL 35 200 Profile 0.1');
  assert.equal(geomTolCommand(0, 0, 'a'.repeat(128)), `GEOMTOL 0 0 ${'a'.repeat(128)}`);
  assert.equal(geomTolCommand(0, 0, 'é'.repeat(64)), `GEOMTOL 0 0 ${'é'.repeat(64)}`);
});

test('a tolerance text rejects empty, control and over-budget text', () => {
  for (const text of ['', '   ', 'a\nb', 'a\tb', 'a\u007fb'] as const) {
    assert.equal(geomTolCommand(35, 200, text), null, `text ${JSON.stringify(text)}`);
  }
  assert.equal(geomTolCommand(35, 200, 'a'.repeat(129)), null, 'over 128 ASCII bytes');
  assert.equal(geomTolCommand(35, 200, 'é'.repeat(65)), null, 'over 128 encoded bytes');
});

test('every symbol builder refuses non-finite coordinates', () => {
  for (const [x, y] of [[Infinity, 0], [0, -Infinity], [NaN, 0], [0, NaN], ['x', 'y']] as const) {
    assert.equal(balloonCommand(1, x, y), null, `balloon ${String(x)}/${String(y)}`);
    assert.equal(datumFeatureCommand('A', x, y), null, `datum ${String(x)}/${String(y)}`);
    assert.equal(geomTolCommand(x, y, 'ok'), null, `geomtol ${String(x)}/${String(y)}`);
  }
});

test('the drawing symbols tray panel is a live drawingSymbols body', () => {
  const panel = MECHANICAL_TRAY.find(entry => entry.id === 'drawing.symbols');
  assert.ok(panel, 'the symbols panel is in the mechanical tray');
  assert.equal(panel.kind, 'drawingSymbols');
  assert.equal(panel.titleKey, 'drawing.panel.symbols');
  assert.equal(panel.pendingKey, undefined);
});
