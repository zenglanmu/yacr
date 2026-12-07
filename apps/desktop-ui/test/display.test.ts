// The Shadows/Fog tray wire: only the documented record shape is accepted, and
// a missing scalar falls back to the host's documented default instead of
// inventing a new one. The panels dispatch `SHADOWS`/`FOG`; the read never
// writes.

import assert from 'node:assert/strict';
import test from 'node:test';

import { DISPLAY_COMMAND, parseDisplayAnswer, readDisplay } from '../src/domains/concept/display.ts';
import { admitCommandText, setCommandCatalog } from '../src/commands/commands.ts';
import { HOST_NAMES, readModule } from './helpers.ts';

setCommandCatalog(HOST_NAMES);
const LOADED = {
  documentLabel: 'fixture.dwg',
  entityCount: 3,
  loading: false,
  canOpen: true,
  canNew: true,
  canSave: true,
  canPlot: true,
  canFit: true,
  selection: { count: 3, empty: false, rows: [], mixedKeys: [] },
};

test('a full display answer keeps the host values verbatim', () => {
  const answer = parseDisplayAnswer({
    shadows: { enabled: true, cast: true, azimuth: 90, elevation: 22.5 },
    fog: { enabled: true, start: 5, end: 50, color: [9, 8, 7] },
  });
  assert.deepEqual(answer, {
    shadows: { enabled: true, cast: true, azimuth: 90, elevation: 22.5 },
    fog: { enabled: true, start: 5, end: 50, color: [9, 8, 7] },
  });
});

test('a sparse answer falls back to the documented defaults', () => {
  const answer = parseDisplayAnswer({ shadows: {}, fog: {} });
  assert.deepEqual(answer, {
    shadows: { enabled: false, cast: false, azimuth: 135, elevation: 45 },
    fog: { enabled: false, start: 100, end: 1000, color: [200, 210, 220] },
  });
});

test('non-numeric and out-of-range channels are normalised, not trusted', () => {
  const answer = parseDisplayAnswer({
    shadows: { enabled: 'yes', azimuth: '90', elevation: null },
    fog: { enabled: true, start: -5, end: 12, color: [999, NaN, 3.7] },
  });
  assert.equal(answer.shadows.enabled, false);
  assert.equal(answer.shadows.cast, false);
  assert.equal(answer.shadows.azimuth, 135);
  assert.equal(answer.shadows.elevation, 45);
  assert.equal(answer.fog.start, -5);
  assert.deepEqual(answer.fog.color, [255, 210, 4]);
});

test('a non-object answer is a named transport fault', () => {
  assert.throws(() => parseDisplayAnswer(null), /display\.invalid_answer/);
  assert.throws(() => parseDisplayAnswer([1, 2]), /display\.invalid_answer/);
});

test('the read goes through the one frozen command', async () => {
  const seen: string[] = [];
  const answer = await readDisplay(async (command: string) => {
    seen.push(command);
    return { shadows: { enabled: true }, fog: { enabled: false, start: 1, end: 2 } };
  });
  assert.deepEqual(seen, [DISPLAY_COMMAND]);
  assert.equal(answer.shadows.enabled, true);
  assert.equal(answer.fog.end, 2);
});

test('the Shadows and Fog panels dispatch admitted lines verbatim', () => {
  for (const line of [
    'SHADOWS ON',
    'SHADOWS OFF',
    'SHADOWS CAST ON',
    'SHADOWS CAST OFF',
    'SHADOWS SUN 90 45',
    'FOG ON',
    'FOG OFF',
    'FOG RANGE 100 1000',
    'FOG COLOR 200 210 220',
    'FOG COLOUR 1 2 3',
  ]) {
    assert.deepEqual(admitCommandText(line, { status: LOADED }), {
      kind: 'admitted',
      command: line,
      reasonKey: null,
    });
  }
  for (const malformed of [
    'SHADOWS CAST MAYBE',
    'SHADOWS SUN 90',
    'SHADOWS SUN a b',
    'FOG RANGE 100',
    'FOG RANGE a b',
    'FOG COLOR 1 2 256',
    'FOG COLOR 1 2',
  ]) {
    const admission = admitCommandText(malformed, { status: LOADED });
    assert.equal(admission.kind, 'unsupported', malformed);
    assert.equal(admission.reasonKey, 'command.unsupported', malformed);
  }
});

test('the Shadows and Fog bodies dispatch only through the command funnel', async () => {
  const source = await readModule('domains/ui/tray-display-bodies.tsx');
  // The exact emitted templates, with the source's own spacing and quoting.
  assert.match(source, /shell\.runCommand\(`SHADOWS \$\{event\.currentTarget\.checked \? 'ON' : 'OFF'\}`\)/);
  assert.match(source, /shell\.runCommand\(`SHADOWS CAST \$\{event\.currentTarget\.checked \? 'ON' : 'OFF'\}`\)/);
  assert.match(source, /shell\.runCommand\(`SHADOWS SUN \$\{azimuthValue\} \$\{elevationValue\}`\)/);
  assert.match(source, /shell\.runCommand\(`FOG \$\{event\.currentTarget\.checked \? 'ON' : 'OFF'\}`\)/);
  assert.match(source, /shell\.runCommand\(`FOG RANGE \$\{startValue\} \$\{endValue\}`\)/);
  assert.match(source, /shell\.runCommand\(`FOG COLOR \$\{channels\.join\(' '\)\}`\)/);
  // Both panels ask the shared gates before allowing a click.
  assert.match(source, /shell\.canCommand\('SHADOWS'\)/);
  assert.match(source, /shell\.canCommand\('FOG'\)/);
  // The cast toggle is native-only: hidden/disabled on the dom-canvas carrier.
  assert.match(source, /surfaceModeFromShell\(\{ status: shell\.status \}\) !== SURFACE_MODE_DOM_CANVAS/);
  assert.match(source, /disabled=\{!castAvailable\}/);
  // The document record is only ever read, never written by the panel.
  assert.match(source, /readDisplay\(invoke\)/);
  assert.doesNotMatch(source, /runCommand\('SHADOWS'\)/);
  assert.doesNotMatch(source, /runCommand\('FOG'\)/);
});

test('the Shadows/Fog forms disable an out-of-range apply before dispatch', async () => {
  const source = await readModule('domains/ui/tray-display-bodies.tsx');
  // The panel may only be a convenience gate; the ranges mirror the host's
  // documented grammar so a meaningless click never sends a line.
  assert.match(source, /azimuthValue >= 0 && azimuthValue < 360/);
  assert.match(source, /elevationValue >= 0 && elevationValue <= 90/);
  assert.match(source, /endValue > startValue/);
  assert.match(source, /disabled=\{!valid \|\| !available\}/);
  assert.match(source, /role="alert"/);
});
