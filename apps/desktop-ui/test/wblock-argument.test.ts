// `WBLOCK <block-name> <path.dxf|path.dwg>` / `-WBLOCK …`: the typed
// block-definition export grammar. Local admission mirrors the host parser's
// token shape only; semantic refusals (`wblock.unknown_block`,
// `wblock.export_failed`, `wblock.write_failed`, …) stay on the host.
import test from 'node:test';
import assert from 'node:assert/strict';
import { admitCommandText, setCommandCatalog } from '../src/commands/commands.ts';
import { ARGUMENT_COMMANDS } from '../src/commands/gating.ts';
import { queueCadCommand } from '../src/cad/cad-command.ts';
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
  selection: { count: 0 },
};

const ACCEPTED = [
  ['WBLOCK PARTS out/part.dxf', 'WBLOCK PARTS out/part.dxf'],
  ['WBLOCK PARTS /tmp/My Part.DWG', 'WBLOCK PARTS /tmp/My Part.DWG'],
  ['-WBLOCK PARTS C:\\Work\\Part.Dxf', '-WBLOCK PARTS C:\\Work\\Part.Dxf'],
  ['-wblock Parts out/PART.dwg', '-WBLOCK Parts out/PART.dwg'],
];

const REFUSED = [
  'WBLOCK PARTS',
  'WBLOCK PARTS out.stl',
  'WBLOCK PARTS dir/',
  'WBLOCK BAD|NAME out.dxf',
  'WBLOCK PARTS out',
  'WBLOCK PARTS out\u0000.dxf',
];

function recorder() {
  const calls = [];
  const invoke = async (...args) => { calls.push(args); return { accepted: true }; };
  return { calls, invoke };
}

test('WBLOCK and -WBLOCK share the typed block/path grammar', () => {
  assert.equal(ARGUMENT_COMMANDS.WBLOCK.parse, ARGUMENT_COMMANDS['-WBLOCK'].parse);
  for (const [typed, expected] of ACCEPTED) {
    const admission = admitCommandText(typed, { status: loaded });
    assert.equal(admission.kind, 'admitted', typed);
    assert.equal(admission.command, expected, typed);
  }
  for (const typed of REFUSED) {
    const admission = admitCommandText(typed, { status: loaded });
    assert.equal(admission.kind, 'unsupported', typed);
    assert.equal(admission.reasonKey, 'command.unsupported', typed);
  }
});

test('bare WBLOCK and -WBLOCK stay admitted name-only selectors', () => {
  for (const bare of ['WBLOCK', '-WBLOCK']) {
    const admission = admitCommandText(bare, { status: loaded });
    assert.equal(admission.kind, 'admitted', bare);
    assert.equal(admission.command, bare, bare);
  }
});

test('WBLOCK preserves the typed block name and path case on the wire', async () => {
  const { calls, invoke } = recorder();
  const result = await queueCadCommand(invoke, '-wblock Parts /tmp/My Part.DXF', loaded, false);
  assert.deepEqual(result, { kind: 'accepted', command: '-WBLOCK Parts /tmp/My Part.DXF' });
  assert.deepEqual(calls, [['cad_command', { command: '-WBLOCK Parts /tmp/My Part.DXF' }]]);
});
