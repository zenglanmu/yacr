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

test('`*` is the WCS absolute form and the three prefixes are independent of the point count', () => {
  // `*x,y` resolves as an absolute coordinate (the typed lane carries no UCS flag,
  // so the active UCS is applied — the documented P0 boundary).
  assert.deepEqual(toolInputFor(line(1), '*4.5,6'), {
    kind: 'point', x: 4.5, y: 6, z: 0, relative: false,
  });
  assert.deepEqual(toolInputFor(line(0), '*1,2,3'), {
    kind: 'point', x: 1, y: 2, z: 3, relative: false,
  });
  // `#` stays absolute even after the first point and `@` stays relative before it.
  assert.deepEqual(toolInputFor(line(1), '#1,2'), {
    kind: 'point', x: 1, y: 2, z: 0, relative: false,
  });
  assert.deepEqual(toolInputFor(line(0), '@1,2'), {
    kind: 'point', x: 1, y: 2, z: 0, relative: true,
  });
});

test('`d<a` is the polar form, submitted on the relative-point lane', () => {
  const polar = toolInputFor(line(1), '2<90');
  assert.equal(polar?.kind, 'point');
  assert.equal(polar?.relative, true);
  // cos(90°) is 6.1e-17 in floating point: the contract is the exact trig identity,
  // not a rounded re-derivation of a coordinate the host resolves.
  assert.ok(Math.abs((polar as { x: number }).x) < 1e-12);
  assert.ok(Math.abs((polar as { y: number }).y - 2) < 1e-12);
  const sixty = toolInputFor(line(1), '@1.25<60') as { x: number; y: number; relative: boolean };
  assert.equal(sixty.relative, true);
  // 1.25·cos60 = 0.625 and 1.25·sin60 = 1.0825317547…: asserted numerically,
  // because the chrome deliberately does not round a coordinate it does not own.
  assert.ok(Math.abs(sixty.x - 0.625) < 1e-12);
  assert.ok(Math.abs(sixty.y - 1.0825317547305486) < 1e-12);
  // A negative distance is the documented opposite ray.
  assert.deepEqual(toolInputFor(line(1), '-1<0'), {
    kind: 'point', x: -1, y: 0, z: 0, relative: true,
  });
  // Absolute polar is not a form the point lane can carry: the line falls through
  // to command admission instead of a silently re-read relative point.
  assert.equal(toolInputFor(line(1), '#2<45'), null);
  assert.equal(toolInputFor(line(1), '*2<45'), null);
});

test('a bare number is a direct distance only where the host projects one', () => {
  // The host's `dynamicInput` block is the authority: a free-point field with a
  // base point. Without it (an older host) the number stays a command name.
  const withBase = {
    tool: { key: 'draw.line', points: 1 },
    dynamicInput: { fields: ['x', 'y'], base: [0, 0, 0], delta: null, pickOnly: false },
  };
  assert.deepEqual(toolInputFor(withBase, '25'), { kind: 'value', number: 25 });
  assert.deepEqual(toolInputFor(withBase, ' 2.5 '), { kind: 'value', number: 2.5 });
  // No base (a first point), an entity pick and a zero/negative length are not
  // direct distances.
  const noBase = { ...withBase, dynamicInput: { ...withBase.dynamicInput, base: null } };
  assert.equal(toolInputFor(noBase, '25'), null);
  const picking = { ...withBase, dynamicInput: { ...withBase.dynamicInput, pickOnly: true } };
  assert.equal(toolInputFor(picking, '25'), null);
  const distanceOnly = {
    tool: { key: 'draw.line', points: 1 },
    dynamicInput: { fields: ['distance'], base: null, delta: null, pickOnly: false },
  };
  assert.equal(toolInputFor(distanceOnly, '25'), null);
  assert.equal(toolInputFor(withBase, '0'), null);
  assert.equal(toolInputFor(withBase, '-2'), null);
  // Without the additive block there is no direct distance at all.
  assert.equal(toolInputFor(line(1), '25'), null);
  // CIRCLE's radius keeps its own lane ahead of the direct distance.
  assert.deepEqual(toolInputFor(circle(1), '2.5'), { kind: 'value', number: 2.5 });
});

test('the dimensional [distance, angle] pair is not rejected by the direct-distance gate', () => {
  const dimensional = {
    tool: { key: 'draw.line', points: 1 },
    dynamicInput: { fields: ['distance', 'angle'], base: [0, 0, 0], delta: null, pickOnly: false },
  };
  // A bare length is still the direct distance on the value lane.
  assert.deepEqual(toolInputFor(dimensional, '25'), { kind: 'value', number: 25 });
  assert.deepEqual(toolInputFor(dimensional, ' 2.5 '), { kind: 'value', number: 2.5 });
  // The dimensional pair's typed form is the polar relative-point lane.
  const polar = toolInputFor(dimensional, '5<45');
  assert.equal(polar?.kind, 'point');
  assert.equal(polar?.relative, true);
  assert.ok(Math.abs((polar as { x: number }).x - 5 * Math.cos(Math.PI / 4)) < 1e-12);
  assert.ok(Math.abs((polar as { y: number }).y - 5 * Math.sin(Math.PI / 4)) < 1e-12);
  // No base / a pick / the radius-only prompt still decline a late bare length.
  assert.equal(toolInputFor({
    ...dimensional,
    dynamicInput: { ...dimensional.dynamicInput, base: null },
  }, '25'), null);
  assert.equal(toolInputFor({
    ...dimensional,
    dynamicInput: { ...dimensional.dynamicInput, pickOnly: true },
  }, '25'), null);
  assert.equal(toolInputFor({
    tool: { key: 'draw.line', points: 1 },
    dynamicInput: { fields: ['distance'], base: null, delta: null, pickOnly: false },
  }, '25'), null);
});

test('SLICE plane options ride the existing option lane with the official keywords', () => {
  const slice = (points: number) => ({ tool: { key: 'draw.slice', points } });
  const cases: ReadonlyArray<readonly [string, string]> = [
    ['3', '3points'],
    ['3p', '3points'],
    ['3points', '3points'],
    ['XY', 'xy'],
    ['yz', 'yz'],
    ['ZX', 'zx'],
    ['Z', 'zaxis'],
    ['zaxis', 'zaxis'],
    ['V', 'view'],
    ['View', 'view'],
    ['O', 'object'],
    ['Object', 'object'],
    ['S', 'surface'],
    ['Surface', 'surface'],
  ];
  for (const [text, option] of cases) {
    assert.deepEqual(toolInputFor(slice(0), text), { kind: 'option', option }, text);
  }
  // The keywords still reach the host after a point: the host's named refusal
  // (`slice.option`) is what the user sees, never a local reinterpretation.
  assert.deepEqual(toolInputFor(slice(1), 'XY'), { kind: 'option', option: 'xy' });
  // A bare `3` after a point is not the option alias: it stays ordinary
  // numeric input (here declined without a direct-distance prompt).
  assert.equal(toolInputFor(slice(1), '3'), null);
  assert.deepEqual(toolInputFor(slice(1), '3points'), { kind: 'option', option: '3points' });
  // Coordinates keep using the point lane (one typed 3D coordinate for XY/YZ/ZX).
  assert.deepEqual(toolInputFor(slice(0), '0,0,5'), {
    kind: 'point', x: 0, y: 0, z: 5, relative: false,
  });
  // Other tools never get the SLICE keywords.
  assert.equal(toolInputFor(line(0), 'XY'), null);
  assert.equal(toolInputFor(circle(0), 'View'), null);
});
