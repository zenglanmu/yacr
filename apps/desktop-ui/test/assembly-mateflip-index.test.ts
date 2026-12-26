// `MATEFLIP [<index>]`: bare flips the last session mate; the typed form takes
// one 1-based positive integer mate index. This is local admission only; the
// host owns the mate table, the range refusal (`mateflip.unknown_mate`), the
// empty-session refusal (`mateflip.no_mate`) and every placement update.
import test from 'node:test';
import assert from 'node:assert/strict';
import { ARGUMENT_COMMANDS } from '../src/commands/gating.ts';
import { admitCommandText, setCommandCatalog } from '../src/commands/commands.ts';
import { commandAllowedInDomain } from '../src/commands/command-domains.ts';
import { HOST_NAMES } from './helpers.ts';

setCommandCatalog(HOST_NAMES);

const loaded = {
  documentLabel: 'fixture.dwg',
  entityCount: 3,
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
  selection: { count: 2 },
};

test('MATEFLIP accepts one optional 1-based positive mate index', () => {
  const spec = ARGUMENT_COMMANDS.MATEFLIP;
  assert.ok(spec, 'MATEFLIP has an argument row');
  assert.equal(
    spec.requiresArgument,
    undefined,
    'bare MATEFLIP keeps its name-only command path',
  );
  for (const token of ['1', '2', ' 10 ', '01']) {
    assert.equal(spec.parse(token), true, `MATEFLIP ${token}`);
  }
  for (const argument of ['', '0', '-1', '+1', '1.5', 'abc', '1 2', '4294967296']) {
    assert.equal(spec.parse(argument), false, `MATEFLIP ${JSON.stringify(argument)}`);
  }
});

test('MATEFLIP <n> is admitted in mechanical and malformed lines stop before IPC', () => {
  assert.equal(commandAllowedInDomain('MATEFLIP', 'mechanical'), true);
  assert.equal(commandAllowedInDomain('MATEFLIP', 'cad2d'), false);

  const bare = admitCommandText('MATEFLIP', { status: loaded, domain: 'mechanical' });
  assert.equal(bare.kind, 'admitted');
  assert.equal(bare.command, 'MATEFLIP');

  for (const [typed, expected] of [
    ['MATEFLIP 1', 'MATEFLIP 1'],
    ['mateflip 2', 'MATEFLIP 2'],
    ['  MATEFLIP 12  ', 'MATEFLIP 12'],
  ]) {
    const admission = admitCommandText(typed, { status: loaded, domain: 'mechanical' });
    assert.equal(admission.kind, 'admitted', typed);
    assert.equal(admission.command, expected, typed);
  }
  for (const typed of ['MATEFLIP 0', 'MATEFLIP -1', 'MATEFLIP abc', 'MATEFLIP 1 2']) {
    const admission = admitCommandText(typed, { status: loaded, domain: 'mechanical' });
    assert.equal(admission.kind, 'unsupported', typed);
    assert.equal(admission.reasonKey, 'command.unsupported', typed);
  }
});
