// `VIEWBASE <DIRECTION> [SCALE <factor>] [HIDDEN]` and
// `VIEWPROJ <DIRECTION> [SCALE <factor>] [HIDDEN]` typed grammar. Local
// admission mirrors the host tokenizer (`parse_source_view_argument`) only; the
// selection, layout, exact-body, parent-view and budget refusals stay on the
// host (`cad-ui-core::session` + `cad-app::app_drawing_viewbase`). `VIEWUPDATE`
// is payload-free and therefore has no argument row.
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

const DIRECTIONS = [
  'FRONT', 'BACK', 'LEFT', 'RIGHT', 'TOP', 'BOTTOM', 'ISO', 'DIMETRIC', 'TRIMETRIC',
];

test('the argument table has the two new source-view rows and no VIEWUPDATE row', () => {
  assert.equal(Object.keys(ARGUMENT_COMMANDS).length, 441);
  assert.ok(ARGUMENT_COMMANDS.VIEWBASE, 'VIEWBASE grammar row');
  assert.ok(ARGUMENT_COMMANDS.VIEWPROJ, 'VIEWPROJ grammar row');
  assert.equal(ARGUMENT_COMMANDS.VIEWUPDATE, undefined, 'VIEWUPDATE is payload-free');
  assert.equal(ARGUMENT_COMMANDS.VIEWBASE.requiresArgument, undefined);
  assert.equal(ARGUMENT_COMMANDS.VIEWPROJ.requiresArgument, undefined);
  const keys = Object.keys(ARGUMENT_COMMANDS);
  const detail = keys.indexOf('DETAILVIEW');
  assert.equal(keys[detail + 1], 'VIEWDETAIL');
  assert.equal(keys[detail + 2], 'VIEWSECTION');
  assert.equal(keys[detail + 3], 'VIEWBASE');
  assert.equal(keys[detail + 4], 'VIEWPROJ');
  assert.equal(keys[detail + 5], 'DRAWNOTE');
});

test('VIEWBASE/VIEWPROJ accept the nine directions, SCALE and HIDDEN in any order', () => {
  for (const name of ['VIEWBASE', 'VIEWPROJ']) {
    const spec = ARGUMENT_COMMANDS[name];
    for (const direction of DIRECTIONS) {
      assert.equal(spec.parse(direction), true, `${name} ${direction}`);
      assert.equal(spec.parse(`${direction.toLowerCase()} scale 2 hidden`), true, `${name} ${direction} SCALE 2 HIDDEN`);
      assert.equal(spec.parse(`HIDDEN ${direction} SCALE 0.5`), true, `${name} hidden ${direction}`);
      assert.equal(spec.parse(`${direction} SCALE 1e3`), true, `${name} ${direction} SCALE 1e3`);
      assert.equal(spec.parse(`${direction} SCALE 1000`), true, `${name} ${direction} SCALE 1000`);
    }
    for (const argument of [
      '', 'STANDARD', 'SIDE', 'FRONT STANDARD', 'FRONT SCALE', 'FRONT SCALE 0',
      'FRONT SCALE -1', 'FRONT SCALE 1000.1', 'FRONT SCALE abc', 'FRONT SCALE 1e4',
      'FRONT ROTATE 30', 'FRONT HIDDEN HIDDEN', 'FRONT SCALE 2 SCALE 3',
      'FRONT HIDDEN 2', 'FRONT 2', 'FRONT SCALE 2 ROTATE 30',
    ]) {
      assert.equal(spec.parse(argument), false, `${name} ${JSON.stringify(argument)}`);
    }
  }
});

test('typed VIEWBASE/VIEWPROJ lines are admitted; malformed or bare-argument lines stop locally', () => {
  for (const [typed, expected] of [
    ['VIEWBASE FRONT', 'VIEWBASE FRONT'],
    ['viewbase front', 'VIEWBASE FRONT'],
    ['  VIEWBASE  top  scale  2  hidden ', 'VIEWBASE  TOP  SCALE  2  HIDDEN'],
    ['VIEWPROJ ISO SCALE 0.5', 'VIEWPROJ ISO SCALE 0.5'],
    ['viewproj dimetric hidden', 'VIEWPROJ DIMETRIC HIDDEN'],
  ]) {
    const admission = admitCommandText(typed, { status: loaded, domain: 'mechanical' });
    assert.equal(admission.kind, 'admitted', typed);
    assert.equal(admission.command, expected, typed);
  }
  for (const typed of [
    'VIEWBASE SIDE', 'VIEWBASE FRONT SCALE 0', 'VIEWBASE FRONT SCALE abc',
    'VIEWPROJ FRONT HIDDEN HIDDEN', 'VIEWUPDATE FRONT',
  ]) {
    const admission = admitCommandText(typed, { status: loaded, domain: 'mechanical' });
    assert.equal(admission.kind, 'unsupported', typed);
  }
  // Bare VIEWBASE/VIEWPROJ reach the host (which refuses the missing payload);
  // the chrome does not invent an argument it was not given.
  for (const typed of ['VIEWBASE', 'VIEWPROJ']) {
    const admission = admitCommandText(typed, { status: loaded, domain: 'mechanical' });
    assert.equal(admission.kind, 'admitted', typed);
    assert.equal(admission.command, typed);
  }
  const bare = admitCommandText('VIEWUPDATE', { status: loaded, domain: 'mechanical' });
  assert.equal(bare.kind, 'admitted', 'bare VIEWUPDATE is payload-free');
  assert.equal(bare.command, 'VIEWUPDATE');
});
