// The concept domain's typed-argument grammar, tested directly.
//
// The host parsers are the semantic authority; these predicates are the local
// admission gate that stops a malformed line before it becomes an IPC call. The
// reference for the accepted shapes is the SketchUp Help set the concept UI
// transcribes (Scenes, Shadows, Fog, Soften Edges, Make2D) plus the typed block
// name form the Components panel builds.
//
// The bug class this suite guards is the one that produced
// `concept-argument-grammar.ts` in the first place: the host parser existed, the
// panel built a line, but the chrome had no local predicate, so the button
// answered `command.unsupported` and never dispatched. A per-shape unit test is
// stronger than the panel-level round trip because it pins the exact boundary
// token by token.

import test from 'node:test';
import assert from 'node:assert/strict';

import {
  CONCEPT_ARGUMENT_COMMANDS,
  isBlockNameArgument,
  isFogArgument,
  isMake2dArgument,
  isSceneArgument,
  isShadowsArgument,
  isSoftenEdgesArgument,
} from '../src/commands/argument-concept-grammar.ts';
import { ARGUMENT_COMMANDS } from '../src/commands/gating.ts';
import { admitCommandText, setCommandCatalog } from '../src/commands/commands.ts';
import { HOST_NAMES } from './helpers.ts';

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

function admitted(line) {
  const answer = admitCommandText(line, { status: LOADED });
  assert.equal(answer.kind, 'admitted', `${line}: ${answer.reasonKey}`);
  assert.equal(answer.reasonKey, null, line);
  // The base selector survives normalization; a case-preserving tail is a
  // separate concern (SCENE/INSERT/BLOCK keep it, MAKE2D uppercases its tokens).
  assert.match(answer.command, /^MAKE2D|^SCENE|^SHADOWS|^FOG|^SOFTENEDGES|^INSERT|^BLOCK/);
  return answer;
}

function refused(line) {
  const answer = admitCommandText(line, { status: LOADED });
  assert.equal(answer.kind, 'unsupported', line);
  assert.equal(answer.reasonKey, 'command.unsupported', line);
}

// `SCENE SAVE|RESTORE|DELETE <name>` and `SCENE LIST`.
test('SCENE takes one keyword and a free-form name, or LIST alone', () => {
  for (const line of [
    'SCENE LIST',
    'SCENE SAVE Overview',
    'SCENE SAVE My Scene',
    'SCENE RESTORE My Scene',
    'SCENE DELETE My Scene',
    'scene save lower',
    'SCENE RENAME A B',
    'scene rename "Old Name" "New Name"',
    'SCENE RENAME "Wall \\"A\\"" "Wall \\\\ B"',
  ]) {
    admitted(line);
  }
  // A bare `SCENE` keeps the name-only funnel (the host answers it); only a
  // malformed *tail* is refused here.
  admitted('SCENE');
  for (const line of [
    'SCENE SAVE',
    'SCENE RESTORE',
    'SCENE DELETE',
    'SCENE LIST X',
    'SCENE OPEN Overview',
    'SCENE RENAME',
    'SCENE RENAME A',
    'SCENE RENAME A B C',
    'SCENE RENAME "A B"',
    'SCENE RENAME "A B" "C',
    'SCENE RENAME "" B',
    'SCENE RENAME A\nB',
    'SCENE RENAME "A\\nB" C',
    // The host splits the keyword on space/tab only, so a newline is part of the
    // keyword and the line is not a valid option; the local gate must agree.
    'SCENE SAVE\nA',
  ]) {
    refused(line);
  }
  // Direct predicates: the keyword is case-insensitive, the name is the trimmed
  // remainder (spaces kept), and LIST carries no tail.
  assert.equal(isSceneArgument('save A B'), true);
  assert.equal(isSceneArgument('  LIST  '), true);
  assert.equal(isSceneArgument('LIST A'), false);
  assert.equal(isSceneArgument('RENAME A B'), true);
  assert.equal(isSceneArgument('RENAME "A B" "C D"'), true);
  assert.equal(isSceneArgument('RENAME A'), false);
  assert.equal(isSceneArgument('RENAME A B C'), false);
  assert.equal(isSceneArgument('RENAME "A B" "C'), false);
  assert.equal(isSceneArgument('SAVE\nA'), false);
  assert.equal(isSceneArgument(''), false);
});

// `SHADOWS ON|OFF|CAST ON|OFF|SUN <azimuth> <elevation>`.
test('SHADOWS covers the on/off switch, the cast toggle and two sun angles', () => {
  for (const line of [
    'SHADOWS ON',
    'SHADOWS OFF',
    'shadows on',
    'SHADOWS CAST ON',
    'SHADOWS CAST OFF',
    'shadows cast on',
    'SHADOWS SUN 90 45',
    'SHADOWS SUN -10.5 0',
  ]) {
    admitted(line);
  }
  admitted('SHADOWS');
  for (const line of [
    'SHADOWS ON OFF',
    'SHADOWS CAST',
    'SHADOWS CAST MAYBE',
    'SHADOWS SUN 90',
    'SHADOWS SUN a b',
    'SHADOWS SUN 90 45 1',
  ]) {
    refused(line);
  }
  assert.equal(isShadowsArgument('SUN 1 2'), true);
  assert.equal(isShadowsArgument('SUN 1'), false);
  assert.equal(isShadowsArgument('CAST'), false);
});

// `FOG ON|OFF|RANGE <start> <end>|COLOR|COLOUR <r> <g> <b>`.
test('FOG covers the switch, the range and both colour spellings', () => {
  for (const line of [
    'FOG ON',
    'FOG OFF',
    'FOG RANGE 0 100',
    'FOG RANGE -5 5',
    'FOG COLOR 0 0 0',
    'FOG COLOUR 255 255 255',
    'fog colour 1 2 3',
  ]) {
    admitted(line);
  }
  admitted('FOG');
  for (const line of [
    'FOG RANGE 1',
    'FOG RANGE a b',
    'FOG COLOR 0 0',
    'FOG COLOR 0 0 256',
    'FOG COLOR 0 0 1.5',
    'FOG COLOR -1 0 0',
    'FOG DENSITY 5',
  ]) {
    refused(line);
  }
  // A channel is an unsigned 8-bit integer, not a rounded float.
  assert.equal(isFogArgument('COLOR 0 128 255'), true);
  assert.equal(isFogArgument('COLOR 0 128 256'), false);
});

// `SOFTENEDGES <angle>`: one finite angle in degrees, 0..=180.
test('SOFTENEDGES takes exactly one finite angle in the documented range', () => {
  for (const line of ['SOFTENEDGES 0', 'SOFTENEDGES 30', 'SOFTENEDGES 180', ' softenedges 45 ']) {
    admitted(line);
  }
  admitted('SOFTENEDGES');
  for (const line of ['SOFTENEDGES -1', 'SOFTENEDGES 180.1', 'SOFTENEDGES NaN', 'SOFTENEDGES 45 60']) {
    refused(line);
  }
  assert.equal(isSoftenEdgesArgument('180'), true);
  assert.equal(isSoftenEdgesArgument('181'), false);
});

// `MAKE2D [<direction>] [CUT <coordinate>] [VISIBLE|HIDDEN|BOTH]`, order-insensitive.
test('MAKE2D is an order-insensitive set of directions, a cut and a line visibility', () => {
  for (const line of [
    'MAKE2D TOP',
    'MAKE2D top VISIBLE',
    'MAKE2D BACK HIDDEN',
    'MAKE2D CUT 5',
    'MAKE2D FRONT CUT -2.5 BOTH',
    'MAKE2D TOP BOTTOM',
    'MAKE2D VISIBLE CUT 0 LEFT',
  ]) {
    admitted(line);
  }
  // A bare `MAKE2D` is the payload-defaulted form, so only malformed *tails* are
  // refused here; a directionless line with a valid tail stays admitted.
  admitted('MAKE2D CUT 5');
  for (const line of ['MAKE2D SIDE', 'MAKE2D CUT', 'MAKE2D CUT x', 'MAKE2D TOP EXTRA']) {
    refused(line);
  }
  // A later token overrides an earlier one; the predicate only checks the shapes.
  assert.equal(isMake2dArgument('TOP BOTTOM'), true);
  assert.equal(isMake2dArgument('CUT 1 CUT 2'), true);
  assert.equal(isMake2dArgument('CUT NaN'), false);
});

// `INSERT <name>` / `BLOCK <name>`: one trimmed, non-empty, single-line name.
test('INSERT and BLOCK take a single-line, non-empty block name', () => {
  for (const line of ['INSERT Widget', 'BLOCK Cabin 2', 'INSERT  A  ']) {
    admitted(line);
  }
  for (const line of ['INSERT A\nB', 'BLOCK A\rB']) {
    refused(line);
  }
  assert.equal(isBlockNameArgument('  Cabin  '), true);
  assert.equal(isBlockNameArgument('   '), false);
  assert.equal(isBlockNameArgument('A\nB'), false);
});

test('every concept grammar row is wired into the one argument table', () => {
  const expected = {
    SCENE: isSceneArgument,
    SHADOWS: isShadowsArgument,
    FOG: isFogArgument,
    SOFTENEDGES: isSoftenEdgesArgument,
    MAKE2D: isMake2dArgument,
    INSERT: isBlockNameArgument,
    BLOCK: isBlockNameArgument,
  };
  for (const [command, parse] of Object.entries(expected)) {
    const spec = CONCEPT_ARGUMENT_COMMANDS[command];
    assert.ok(spec, `${command} missing from CONCEPT_ARGUMENT_COMMANDS`);
    assert.equal(spec.parse, parse, `${command} uses a different predicate`);
    assert.equal(ARGUMENT_COMMANDS[command]?.parse, parse, `${command} is not spread into ARGUMENT_COMMANDS`);
  }
});
