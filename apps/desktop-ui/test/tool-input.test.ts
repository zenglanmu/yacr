import assert from 'node:assert/strict';
import test from 'node:test';
import { toolInputFor } from '../src/commands/tool-input.ts';

const line = (points: number) => ({ tool: { key: 'draw.line', points } });
const circle = (points: number) => ({ tool: { key: 'draw.circle', points } });
const hatchPick = (points: number) => ({ tool: { key: 'draw.hatchpick', points } });

test('typed coordinates are exact at the first point and relative after it', () => {
  assert.deepEqual(toolInputFor(line(0), '#4.0,6.75'), {
    kind: 'point', x: 4, y: 6.75, z: 0, relative: false,
  });
  assert.deepEqual(toolInputFor(line(1), '2,1'), {
    kind: 'point', x: 2, y: 1, z: 0, relative: true,
  });
  assert.deepEqual(toolInputFor(line(0), '4.0,6.75'), {
    kind: 'point', x: 4, y: 6.75, z: 0, relative: false,
  });
  assert.deepEqual(toolInputFor(line(1), '@2,1'), {
    kind: 'point', x: 2, y: 1, z: 0, relative: true,
  });
  assert.deepEqual(toolInputFor(line(1), '1,2,3'), {
    kind: 'point', x: 1, y: 2, z: 3, relative: true,
  });
});

test('LINE Close/Undo are options only while the LINE capture is live', () => {
  for (const text of ['C', 'c', 'Close', ' CLOSE ']) {
    assert.deepEqual(toolInputFor(line(2), text), { kind: 'option', option: 'close' }, text);
  }
  for (const text of ['U', 'u', 'Undo']) {
    assert.deepEqual(toolInputFor(line(2), text), { kind: 'option', option: 'undo' }, text);
  }
  assert.equal(toolInputFor(circle(2), 'C'), null);
  assert.equal(toolInputFor(null, 'C'), null);
});

test("HATCH Pick points' Undo drops the last internal point on the option lane", () => {
  // The official `-HATCH` prompt is
  // `Pick internal point or [Select objects/Undo/settings]`, so `U`/`Undo` is the
  // real keyword — not a Backspace invented by the chrome.
  for (const text of ['U', 'u', 'Undo', ' undo ']) {
    assert.deepEqual(toolInputFor(hatchPick(3), text), { kind: 'option', option: 'undo' }, text);
  }
  // The option is still the prompt's keyword before the first point: the host
  // owns the capture and refuses an empty undo by name, so the chrome routes it
  // instead of silently reinterpreting it as the global UNDO command.
  assert.deepEqual(toolInputFor(hatchPick(0), 'U'), { kind: 'option', option: 'undo' });
  // HATCH has no chain to close, and the other tools keep their own routing.
  assert.equal(toolInputFor(hatchPick(2), 'C'), null);
  assert.equal(toolInputFor(circle(2), 'U'), null);
  assert.deepEqual(toolInputFor(line(2), 'U'), { kind: 'option', option: 'undo' },
    'LINE keeps its own undo option');
});

test('a typed CIRCLE radius and Ttr method use their dedicated lanes', () => {
  assert.deepEqual(toolInputFor(circle(1), '2.5'), {
    kind: 'value', number: 2.5,
  });
  assert.deepEqual(toolInputFor(circle(0), 'Ttr'), { kind: 'method', command: 'CIRCLE TTR' });
  assert.deepEqual(toolInputFor(circle(0), 't'), { kind: 'method', command: 'CIRCLE TTR' });
  // A radius only makes sense after the centre pick; a bare circle command is
  // still a command name, not tool input.
  assert.equal(toolInputFor(circle(0), '2.5'), null);
  assert.equal(toolInputFor(circle(1), '-2.5'), null);
});

test('ordinary command lines and tool names are never captured as input', () => {
  assert.equal(toolInputFor(line(0), 'LINE'), null);
  assert.equal(toolInputFor(line(0), '1'), null);
  assert.equal(toolInputFor(line(0), '1,2,3,4'), null);
  assert.equal(toolInputFor(line(0), ''), null);
  assert.equal(toolInputFor({ tool: null }, '1,2'), null);
});
