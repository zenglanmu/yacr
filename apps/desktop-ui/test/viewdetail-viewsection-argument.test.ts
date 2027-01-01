// `VIEWDETAIL <x> <y> <radius> [SCALE <factor>] [HIDDEN]` and
// `VIEWSECTION <x1> <y1> <x2> <y2> [ANGLE <deg>] [SCALE <factor>] [HIDDEN]`
// typed grammar. Local admission mirrors the host tokenizer
// (`parse_viewdetail_argument` / `parse_viewsection_argument`) only; the
// parent-view lookup, the radius/cut-line range, the empty/budget refusals and
// the layer allocation stay on the host (`cad-ui-core::session` +
// `cad-app::app_drawing_viewbase::derived`).
import test from 'node:test';
import assert from 'node:assert/strict';
import { admitCommandText, setCommandCatalog } from '../src/commands/commands.ts';
import { ARGUMENT_COMMANDS } from '../src/commands/gating.ts';
import { HOST_NAMES } from './helpers.ts';

setCommandCatalog(HOST_NAMES);

const loaded = {
  documentLabel: 'fixture.dwg',
  entityCount: 1,
  loading: false,
  canOpen: true,
  canNew: true,
  gridEnabled: true,
  snapGridEnabled: false,
  snapSpacing: 10,
  orthoEnabled: false,
  canSave: true,
  canPlot: true,
  canFit: true,
  selection: { count: 1 },
};

test('the argument table has the two detail/section rows between DETAILVIEW and VIEWBASE', () => {
  assert.equal(Object.keys(ARGUMENT_COMMANDS).length, 446);
  assert.ok(ARGUMENT_COMMANDS.VIEWDETAIL, 'VIEWDETAIL grammar row');
  assert.ok(ARGUMENT_COMMANDS.VIEWSECTION, 'VIEWSECTION grammar row');
  assert.equal(ARGUMENT_COMMANDS.VIEWDETAIL.requiresArgument, undefined);
  assert.equal(ARGUMENT_COMMANDS.VIEWSECTION.requiresArgument, undefined);
  const keys = Object.keys(ARGUMENT_COMMANDS);
  const detail = keys.indexOf('DETAILVIEW');
  assert.equal(keys[detail + 1], 'VIEWDETAIL');
  assert.equal(keys[detail + 2], 'VIEWSECTION');
  assert.equal(keys[detail + 3], 'VIEWBASE');
  assert.equal(keys[detail + 4], 'VIEWPROJ');
  assert.equal(keys[detail + 5], 'DRAWNOTE');
});

test('VIEWDETAIL accepts three coordinates plus SCALE and HIDDEN in any order', () => {
  const spec = ARGUMENT_COMMANDS.VIEWDETAIL;
  for (const argument of [
    '0 0 5',
    '-2.5 3.25 1.5',
    '0 0 5 SCALE 2',
    '0 0 5 scale 0.5 hidden',
    '1 2 3 HIDDEN SCALE 1',
    '0 0 5 HIDDEN SCALE 1e3',
    '0 0 5 SCALE 1000',
  ]) {
    assert.equal(spec.parse(argument), true, `VIEWDETAIL ${JSON.stringify(argument)}`);
  }
  for (const argument of [
    '', '0 0', '0 0 five', '0 0 5 EXTRA', '0 0 5 2', '5',
    '0 0 5 SCALE', '0 0 5 SCALE 0', '0 0 5 SCALE -1', '0 0 5 SCALE 1000.1',
    '0 0 5 SCALE abc', '0 0 5 SCALE 1e4', '0 0 5 SCALE 2 SCALE 3',
    '0 0 5 HIDDEN HIDDEN', '0 0 5 HIDDEN 2', '0 0 5 ANGLE 30',
    '0 0 5 ROTATE 30', '0 0 nan',
  ]) {
    assert.equal(spec.parse(argument), false, `VIEWDETAIL ${JSON.stringify(argument)}`);
  }
});

test('VIEWSECTION accepts four coordinates plus ANGLE, SCALE and HIDDEN in any order', () => {
  const spec = ARGUMENT_COMMANDS.VIEWSECTION;
  for (const argument of [
    '0 0 10 0',
    '-2.5 3.25 1.5 7',
    '0 0 10 0 ANGLE 30',
    '0 0 10 0 angle -45 scale 2 hidden',
    '0 0 10 0 HIDDEN ANGLE 720 SCALE 0.5',
    '0 0 10 0 SCALE 1000 HIDDEN',
    '0 0 10 0 ANGLE 0',
  ]) {
    assert.equal(spec.parse(argument), true, `VIEWSECTION ${JSON.stringify(argument)}`);
  }
  for (const argument of [
    '', '0 0 10', '0 0 10 zero', '0 0 10 0 EXTRA', '0 0 10 0 5',
    '0 0 10 0 ANGLE', '0 0 10 0 ANGLE 30 ANGLE 40', '0 0 10 0 ANGLE abc',
    '0 0 10 0 SCALE', '0 0 10 0 SCALE 0', '0 0 10 0 SCALE -1',
    '0 0 10 0 SCALE 1000.1', '0 0 10 0 SCALE 2 SCALE 3',
    '0 0 10 0 HIDDEN HIDDEN', '0 0 10 0 HIDDEN 2', '0 0 10 0 PATTERN ANSI31',
    '0 0 10 0 ROTATE 30',
  ]) {
    assert.equal(spec.parse(argument), false, `VIEWSECTION ${JSON.stringify(argument)}`);
  }
});

test('typed VIEWDETAIL/VIEWSECTION lines are admitted; malformed lines stop locally', () => {
  for (const [typed, expected] of [
    ['VIEWDETAIL 0 0 5', 'VIEWDETAIL 0 0 5'],
    ['viewdetail -2.5 3.25 1.5 scale 2 hidden', 'VIEWDETAIL -2.5 3.25 1.5 SCALE 2 HIDDEN'],
    ['  VIEWDETAIL  1  2  3  HIDDEN  SCALE  0.5 ', 'VIEWDETAIL  1  2  3  HIDDEN  SCALE  0.5'],
    ['VIEWSECTION 0 0 10 0', 'VIEWSECTION 0 0 10 0'],
    ['viewsection 0 0 10 0 angle 30 scale 2 hidden', 'VIEWSECTION 0 0 10 0 ANGLE 30 SCALE 2 HIDDEN'],
  ]) {
    const admission = admitCommandText(typed, { status: loaded, domain: 'mechanical' });
    assert.equal(admission.kind, 'admitted', typed);
    assert.equal(admission.command, expected, typed);
  }
  for (const typed of [
    'VIEWDETAIL 0 0', 'VIEWDETAIL 0 0 five', 'VIEWDETAIL 0 0 5 SCALE 0',
    'VIEWDETAIL 0 0 5 SCALE abc', 'VIEWDETAIL 0 0 5 HIDDEN HIDDEN',
    'VIEWSECTION 0 0 10', 'VIEWSECTION 0 0 10 0 ANGLE abc',
    'VIEWSECTION 0 0 10 0 PATTERN ANSI31', 'VIEWSECTION 0 0 10 0 SCALE 0',
  ]) {
    const admission = admitCommandText(typed, { status: loaded, domain: 'mechanical' });
    assert.equal(admission.kind, 'unsupported', typed);
  }
  // A bare name is admitted (the chrome does not invent an argument); the
  // host refuses the missing payload by name.
  for (const typed of ['VIEWDETAIL', 'VIEWSECTION']) {
    const admission = admitCommandText(typed, { status: loaded, domain: 'mechanical' });
    assert.equal(admission.kind, 'admitted', typed);
    assert.equal(admission.command, typed);
  }
});
