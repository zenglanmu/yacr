// Round 276: `BALLOON ... [SIZE TIGHT|<mm>]`.
//
// The pure builder and the command-line predicate are executed; the panel JSX
// is read as text (no JSX loader in the Node runner). The optional size adds
// exactly one catalog key (`drawing.symbols.balloon_size`), taking the
// catalogs from 11122 to 11123 keys.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import { balloonCommand } from '../src/domains/drawing/symbols.ts';
import { ARGUMENT_COMMANDS } from '../src/commands/gating.ts';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');
const SYMBOLS_PATH = 'domains/drawing/symbols.ts';
const PANEL_PATH = 'domains/drawing/SymbolsPanel.tsx';
const GRAMMAR_PATH = 'commands/argument-extras-grammar.ts';

function physicalLines(text: string): number {
  return text.endsWith('\n') ? text.slice(0, -1).split('\n').length : text.split('\n').length;
}

test('balloonCommand emits the optional size after the leader and shape', () => {
  assert.equal(balloonCommand(1, 35, 200, '', '', 'CIRCLE', 'TIGHT'), 'BALLOON 1 35 200 SIZE TIGHT');
  assert.equal(balloonCommand(1, 35, 200, '', '', 'CIRCLE', ' tight '), 'BALLOON 1 35 200 SIZE TIGHT');
  assert.equal(balloonCommand(1, 35, 200, '', '', 'CIRCLE', 'TiGhT'), 'BALLOON 1 35 200 SIZE TIGHT');
  assert.equal(balloonCommand(1, 35, 200, '', '', 'CIRCLE', '10'), 'BALLOON 1 35 200 SIZE 10');
  assert.equal(balloonCommand(1, 35, 200, '', '', 'CIRCLE', 12.5), 'BALLOON 1 35 200 SIZE 12.5');
  assert.equal(balloonCommand(1, 35, 200, '', '', 'CIRCLE', '0.5'), 'BALLOON 1 35 200 SIZE 0.5');
  assert.equal(balloonCommand(1, 35, 200, '', '', 'CIRCLE', '1000'), 'BALLOON 1 35 200 SIZE 1000');
  assert.equal(balloonCommand('7', '35', '200', ' 80.5 ', '-12.25', 'box', ' 12.5 '), 'BALLOON 7 35 200 LEADER 80.5 -12.25 SHAPE BOX SIZE 12.5');
  assert.equal(balloonCommand(7, 35, 200, 80, 220, 'UNDERLINE', 'tight'), 'BALLOON 7 35 200 LEADER 80 220 SHAPE UNDERLINE SIZE TIGHT');
  assert.equal(balloonCommand(7, 35, 200, '', '', 'NONE', '50'), 'BALLOON 7 35 200 SHAPE NONE SIZE 50');
  assert.equal(balloonCommand(7, 35, 200, 80, 220, 'CIRCLE', '8'), 'BALLOON 7 35 200 LEADER 80 220 SIZE 8');
});

test('balloonCommand keeps every legacy output verbatim when size is empty or blank', () => {
  for (const size of ['', '   ', undefined] as const) {
    assert.equal(balloonCommand(1, 35, 200, '', '', 'CIRCLE', size), 'BALLOON 1 35 200');
    assert.equal(balloonCommand(1, 35, 200, '', '', 'SQUARE', size), 'BALLOON 1 35 200 SHAPE SQUARE');
    assert.equal(balloonCommand(7, 35, 200, 80, 220, 'BOX', size), 'BALLOON 7 35 200 LEADER 80 220 SHAPE BOX');
    assert.equal(balloonCommand(7, 35, 200, 80, 220, 'CIRCLE', size), 'BALLOON 7 35 200 LEADER 80 220');
  }
});

test('balloonCommand refuses an out-of-range, non-finite or non-numeric size', () => {
  for (const size of [0, -1, 1000.0001, 1001, NaN, Infinity, -Infinity, '0', '-0.5', '1000.1', 'NaN', 'inf', 'x', 'TIGHTX', '10mm', '0x10'] as const) {
    assert.equal(
      balloonCommand(1, 35, 200, '', '', 'CIRCLE', size),
      null,
      `size ${String(size)}`,
    );
  }
});

test('isBalloonArgument admits SIZE tails in any order and refuses malformed ones', () => {
  for (const argument of [
    '3 35 200 SIZE TIGHT',
    '3 35 200 size tight',
    '3 35 200 Size TiGhT',
    '3 35 200 SIZE 10',
    '3 35 200 size 0.5',
    '3 35 200 SIZE 12.5',
    '3 35 200 SIZE 1000',
    '3 35 200 SIZE TIGHT LEADER 80 220',
    '3 35 200 LEADER 80 220 SIZE TIGHT',
    '3 35 200 SHAPE BOX SIZE 12.5',
    '3 35 200 SIZE 12.5 SHAPE BOX',
    '3 35 200 LEADER 80 220 SHAPE NONE SIZE 7',
    '3 35 200 SIZE 7 SHAPE CIRCLE LEADER 80 220',
  ]) {
    assert.equal(ARGUMENT_COMMANDS.BALLOON.parse(argument), true, argument);
  }
  for (const argument of [
    '3 35 200 SIZE',
    '3 35 200 SIZE 0',
    '3 35 200 SIZE -1',
    '3 35 200 SIZE 1000.1',
    '3 35 200 SIZE NaN',
    '3 35 200 SIZE inf',
    '3 35 200 SIZE abc',
    '3 35 200 SIZE 0x10',
    '3 35 200 SIZE TIGHT SIZE TIGHT',
    '3 35 200 SIZE 10 SIZE 20',
    '3 35 200 SIZE TIGHT SIZE',
    '3 35 200 SIZE SHAPE BOX',
    '3 35 200 SIZE TIGHT EXTRA',
  ]) {
    assert.equal(ARGUMENT_COMMANDS.BALLOON.parse(argument), false, argument);
  }
  for (const argument of ['3 35 200', '3 35 200 LEADER 80 220 SHAPE BOX']) {
    assert.equal(ARGUMENT_COMMANDS.BALLOON.parse(argument), true, argument);
  }
});

test('the balloon panel exposes the optional size input and forwards it', async () => {
  const source = await readModule(PANEL_PATH);
  assert.match(source, /const \[balloonSize, setBalloonSize\] = useState\(''\);/);
  assert.match(source, /t\('drawing\.symbols\.balloon_size'\)/);
  assert.match(
    source,
    /balloonCommand\(item, x, y, balloonLeaderX, balloonLeaderY, balloonShape, balloonSize\)/,
  );
  assert.match(source, /<input\s+type="text"\s+value=\{balloonSize\}/);
  assert.match(source, /setBalloonSize\(event\.currentTarget\.value\)/);
  assert.equal(
    source.match(/invoke\('cad_command'/g)?.length,
    1,
    'the panel dispatches through one funnel',
  );
});

test('the catalogs add exactly one balloon-size key and keep both catalogs paired', () => {
  assert.deepEqual(Object.keys(zh).sort(), Object.keys(en).sort());
  assert.equal(Object.keys(zh).length, 11123);
  assert.equal(Object.keys(en).length, 11123);
  assert.equal(zh['drawing.symbols.balloon_size'], '气泡大小（TIGHT 或 mm，可选）');
  assert.equal(en['drawing.symbols.balloon_size'], 'Balloon size (TIGHT or mm, optional)');
});

test('the balloon size sources stay small and free of hardcoded Chinese', async () => {
  for (const [name, path] of [
    ['symbols.ts', SYMBOLS_PATH],
    ['SymbolsPanel.tsx', PANEL_PATH],
    ['argument-extras-grammar.ts', GRAMMAR_PATH],
  ]) {
    const source = await readModule(path);
    assert.ok(physicalLines(source) <= 1000, `${name} is ${physicalLines(source)} lines`);
    assert.ok(!/[\u4e00-\u9fff]/.test(source), `${name} has no hardcoded Chinese`);
  }
});
