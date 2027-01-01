// `FLATSHOT REPLACE` / `FLATSHOT EXPORT <path.dxf>` typed grammar (Round 63).
//
// The predicate mirrors the host tokenizer (`cad_app::parse_flatshot_argument`)
// only; selection, projection, exact-curve classification, budget, DXF bytes
// and every named refusal stay on the host. `FLATSHOT EXPORT` paths keep their
// typed case through `CASE_PRESERVING_ARGUMENTS`.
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

test('the argument table has the FLATSHOT row in the middle and 445 entries', () => {
  assert.equal(Object.keys(ARGUMENT_COMMANDS).length, 445);
  const spec = ARGUMENT_COMMANDS.FLATSHOT;
  assert.ok(spec, 'FLATSHOT grammar row');
  assert.equal(spec.requiresArgument, undefined, 'bare FLATSHOT stays the base command');
  const keys = Object.keys(ARGUMENT_COMMANDS);
  const hatch = keys.indexOf('HATCHEDIT');
  assert.equal(keys[hatch + 1], 'FLATSHOT', 'inserted right after HATCHEDIT');
  // No shipped row moved: the DETAILVIEW/VIEW* block and the tail keep their
  // order.
  const detail = keys.indexOf('DETAILVIEW');
  assert.equal(keys[detail + 1], 'VIEWDETAIL');
  assert.equal(keys[detail + 2], 'VIEWSECTION');
  assert.equal(keys[detail + 3], 'VIEWBASE');
  assert.equal(keys[detail + 4], 'VIEWPROJ');
  assert.equal(keys[detail + 5], 'DRAWNOTE');
  assert.equal(keys[keys.length - 1], 'ASSEMBLYVIEW');
});

test('FLATSHOT accepts REPLACE alone or EXPORT with a .dxf destination', () => {
  const parse = ARGUMENT_COMMANDS.FLATSHOT.parse;
  for (const argument of [
    'REPLACE', 'replace', '  Replace  ',
    'EXPORT out.dxf', 'export C:\\tmp\\my view.DXF', 'EXPORT dir/out.dxf',
  ]) {
    assert.equal(parse(argument), true, argument);
  }
  for (const argument of [
    '', 'FOO', 'REPLACE REPLACE', 'REPLACE EXPORT out.dxf',
    'EXPORT', 'EXPORT out.txt', 'EXPORT out.dxf extra', 'EXPORT dir/',
    'EXPORT out.dxf\u0000',
  ]) {
    assert.equal(parse(argument), false, JSON.stringify(argument));
  }
});

test('typed FLATSHOT lines are admitted with the option tail case preserved', () => {
  for (const [typed, expected] of [
    ['FLATSHOT REPLACE', 'FLATSHOT REPLACE'],
    ['flatshot replace', 'FLATSHOT replace'],
    ['FLATSHOT EXPORT out.dxf', 'FLATSHOT EXPORT out.dxf'],
    ['flatshot export C:\\tmp\\MyView.dxf', 'FLATSHOT export C:\\tmp\\MyView.dxf'],
  ]) {
    const admission = admitCommandText(typed, { status: loaded, domain: 'mechanical' });
    assert.equal(admission.kind, 'admitted', typed);
    assert.equal(admission.command, expected, typed);
  }
  for (const typed of [
    'FLATSHOT FOO', 'FLATSHOT REPLACE EXPORT out.dxf', 'FLATSHOT EXPORT out.txt',
    'FLATSHOT EXPORT',
  ]) {
    const admission = admitCommandText(typed, { status: loaded, domain: 'mechanical' });
    assert.equal(admission.kind, 'unsupported', typed);
  }
  // Bare FLATSHOT stays a real command (the base name path).
  const bare = admitCommandText('FLATSHOT', { status: loaded, domain: 'mechanical' });
  assert.equal(bare.kind, 'admitted');
  assert.equal(bare.command, 'FLATSHOT');
});
