// `EXTRUDECUT [<depth> | SYMMETRIC <total>]`: bare keeps the through-all cut;
// the typed depth form takes one plain positive decimal depth (finite, at most
// 1,000,000) for a blind cut from the profile plane; `SYMMETRIC <total>` (the
// keyword is case-insensitive) takes one such total width for a centred blind
// cut. Local admission only; the selection split, profile plane, target side
// and kernel transaction stay the host's.
import test from 'node:test';
import assert from 'node:assert/strict';
import { HOST_NAMES } from './helpers.ts';
import { admitCommandText, setCommandCatalog } from '../src/commands/commands.ts';
import { ARGUMENT_COMMANDS } from '../src/commands/gating.ts';
import { commandAllowedInDomain, commandOwnerDomains } from '../src/commands/command-domains.ts';

setCommandCatalog(HOST_NAMES);

const loaded = {
  documentLabel: 'fixture.sldprt',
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
};

test('EXTRUDECUT has one plain positive decimal depth grammar', () => {
  const spec = ARGUMENT_COMMANDS.EXTRUDECUT;
  assert.ok(spec, 'EXTRUDECUT has an argument row');
  assert.equal(
    spec.requiresArgument,
    undefined,
    'bare EXTRUDECUT keeps its name-only command path',
  );
  for (const argument of ['5', '2.5', '+0.5', ' 1000000 ', '0.5', '007']) {
    assert.equal(spec.parse(argument), true, `EXTRUDECUT ${JSON.stringify(argument)}`);
  }
  for (const argument of [
    'SYMMETRIC 10', 'symmetric 2.5', ' Symmetric +0.5 ', 'SYMMETRIC 1000000',
  ]) {
    assert.equal(spec.parse(argument), true, `EXTRUDECUT ${JSON.stringify(argument)}`);
  }
  for (const argument of [
    '', '0', '-1', 'NaN', 'inf', '-inf', 'abc', '5 6', '5,6',
    '1e3', '.5', '5.', '1000000.1', '1000001',
    'SYMMETRIC', 'SYMMETRIC 0', 'SYMMETRIC -1', 'SYMMETRIC NaN', 'SYMMETRIC inf',
    'SYMMETRIC abc', 'SYMMETRIC 5 6', 'SYMMETRIC 1e3', 'SYMMETRIC 1000000.1',
    'MIDPLANE 5',
  ]) {
    assert.equal(spec.parse(argument), false, `EXTRUDECUT ${JSON.stringify(argument)}`);
  }
});

test('EXTRUDECUT is admitted bare and with a valid depth, and bad depths stop before IPC', () => {
  const bare = admitCommandText('EXTRUDECUT', { status: loaded, domain: 'mechanical' });
  assert.equal(bare.kind, 'admitted');
  assert.equal(bare.command, 'EXTRUDECUT');
  for (const [typed, expected] of [
    ['EXTRUDECUT 5', 'EXTRUDECUT 5'],
    ['extrudecut 5', 'EXTRUDECUT 5'],
    ['  EXTRUDECUT 2.5  ', 'EXTRUDECUT 2.5'],
    ['EXTRUDECUT +0.5', 'EXTRUDECUT +0.5'],
    ['EXTRUDECUT 1000000', 'EXTRUDECUT 1000000'],
    ['EXTRUDECUT SYMMETRIC 10', 'EXTRUDECUT SYMMETRIC 10'],
    ['extrudecut symmetric 10', 'EXTRUDECUT SYMMETRIC 10'],
    ['  EXTRUDECUT   Symmetric  2.5  ', 'EXTRUDECUT   SYMMETRIC  2.5'],
  ]) {
    const admission = admitCommandText(typed, { status: loaded, domain: 'mechanical' });
    assert.equal(admission.kind, 'admitted', typed);
    assert.equal(admission.command, expected, typed);
  }
  for (const typed of [
    'EXTRUDECUT abc',
    'EXTRUDECUT 0',
    'EXTRUDECUT -1',
    'EXTRUDECUT 1e3',
    'EXTRUDECUT 5 6',
    'EXTRUDECUT 5,6',
    'EXTRUDECUT 1000000.1',
    'EXTRUDECUT SYMMETRIC',
    'EXTRUDECUT SYMMETRIC 0',
    'EXTRUDECUT SYMMETRIC 5 6',
    'EXTRUDECUT SYMMETRIC abc',
    'EXTRUDECUT MIDPLANE 5',
  ]) {
    const admission = admitCommandText(typed, { status: loaded, domain: 'mechanical' });
    assert.equal(admission.kind, 'unsupported', typed);
    assert.equal(admission.reasonKey, 'command.unsupported', typed);
  }
});

test('EXTRUDECUT stays mechanical-only in the domain table', () => {
  assert.deepEqual(commandOwnerDomains('EXTRUDECUT'), ['mechanical']);
  assert.equal(commandAllowedInDomain('EXTRUDECUT', 'mechanical'), true);
  assert.equal(commandAllowedInDomain('extrudecut', 'mechanical'), true, 'case-insensitive');
  for (const other of ['cad2d', 'bim', 'concept']) {
    assert.equal(commandAllowedInDomain('EXTRUDECUT', other), false, other);
    const refusal = admitCommandText('EXTRUDECUT 5', { status: loaded, domain: other });
    assert.equal(refusal.kind, 'unsupported', other);
    assert.equal(refusal.reasonKey, 'command.domain', other);
  }
});
