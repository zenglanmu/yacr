// Local syntax admission for the UCS family (`UCS`, `UCSMAN`, `PLAN`,
// `UCSICON`). The host stays the authority for semantics; these tests pin the
// typed forms the chrome admits before IPC and the shapes it refuses locally.
import test from 'node:test';
import assert from 'node:assert/strict';
import {
  isPlanArgument,
  isUcsArgument,
  isUcsIconArgument,
  isUcsmanArgument,
} from '../src/commands/argument-ucs-grammar.ts';
import { admitCommandText, setCommandCatalog } from '../src/commands/commands.ts';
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
};

test('UCS admits the documented option forms and rejects malformed tails', () => {
  for (const accepted of [
    'WORLD', 'world', 'W', 'w',
    'ORIGIN 1 2', 'O -1.5 +2.5', 'ORIGIN 1 2 3', 'o 0 0 -4',
    '3POINT 0 0 0 1 0 0 0 1 0', '3 -1 -2 -3 0 0 0 0 0 1',
    'X 90', 'y -45.5', 'Z +30',
    'SAVE MyUCS', 'S My UCS', 'RESTORE Wall', 'R Wall 2',
    'DELETE foo', 'D bar', 'DEL baz',
    'LIST', '?', 'PREVIOUS', 'P',
  ]) {
    assert.equal(isUcsArgument(accepted), true, accepted);
  }
  for (const refused of [
    '', 'WORLD extra', 'W 1', 'ORIGIN', 'ORIGIN 1', 'ORIGIN 1 2 3 4',
    'ORIGIN 1 2 foo', '3POINT', '3POINT 1 2 3 4 5 6 7 8',
    '3 1 2 3 4 5 6 7 8', 'X', 'X 1 2', 'X abc', 'Y NaN',
    'SAVE', 'S   ', 'S', 'RESTORE', 'R', 'DELETE', 'D', 'DEL',
    'BOGUS', 'O 1e3 2', 'O .5 2', 'LIST 1', '? extra', 'PREVIOUS 1',
  ]) {
    assert.equal(isUcsArgument(refused), false, refused);
  }
});

test('UCSMAN admits only LIST/?/RESTORE/DELETE and their short forms', () => {
  for (const accepted of [
    'LIST', '?', 'list',
    'RESTORE Wall', 'R Wall 2',
    'DELETE foo', 'D foo', 'DEL foo',
  ]) {
    assert.equal(isUcsmanArgument(accepted), true, accepted);
  }
  for (const refused of [
    '', 'WORLD', 'W', 'ORIGIN 1 2', 'SAVE x',
    'LIST x', '? x', 'RESTORE', 'R', 'DELETE', 'D', 'DEL',
  ]) {
    assert.equal(isUcsmanArgument(refused), false, refused);
  }
});

test('PLAN admits one plan orientation word', () => {
  for (const accepted of ['CURRENT', 'c', 'UCS', 'u', 'WORLD', 'w']) {
    assert.equal(isPlanArgument(accepted), true, accepted);
  }
  for (const refused of ['', 'WORLD X', 'WORLD WORLD', 'TOP', 'W CS', 'CURRENT 1']) {
    assert.equal(isPlanArgument(refused), false, refused);
  }
});

test('UCSICON admits ON/OFF/TOGGLE/T', () => {
  for (const accepted of ['ON', 'off', 'TOGGLE', 't']) {
    assert.equal(isUcsIconArgument(accepted), true, accepted);
  }
  for (const refused of ['', 'ON OFF', 'YES', 'TOGGLE 1', 'OFF 0']) {
    assert.equal(isUcsIconArgument(refused), false, refused);
  }
});

test('the command line admits typed UCS-family lines once the host catalog has them', () => {
  const admitted = [
    'UCS', 'UCS WORLD', 'ucs w', 'UCS ORIGIN 1 2', 'UCS O 1 2 3',
    'UCS 3POINT 0 0 0 1 0 0 0 1 0', 'UCS 3 0 0 0 1 0 0 0 1 0',
    'UCS X 90', 'UCS Y -45', 'UCS Z 30', 'UCS SAVE Wall', 'UCS S My UCS',
    'UCS RESTORE Wall', 'UCS R Wall', 'UCS DELETE Wall', 'UCS D Wall',
    'UCS DEL Wall', 'UCS LIST', 'UCS ?', 'UCS PREVIOUS', 'UCS P',
    'UCSMAN', 'UCSMAN LIST', 'UCSMAN ?', 'UCSMAN RESTORE Wall',
    'UCSMAN R Wall 2', 'UCSMAN DELETE Wall', 'UCSMAN D Wall', 'UCSMAN DEL Wall',
    'PLAN', 'PLAN CURRENT', 'PLAN C', 'PLAN UCS', 'PLAN U', 'PLAN WORLD', 'PLAN W',
    'UCSICON', 'UCSICON ON', 'UCSICON OFF', 'UCSICON TOGGLE', 'UCSICON T',
  ];
  for (const line of admitted) {
    assert.equal(admitCommandText(line, { status: loaded }).kind, 'admitted', line);
  }
  const world = admitCommandText('plan world', { status: loaded });
  assert.equal(world.kind, 'admitted');
  assert.equal(world.command, 'PLAN WORLD');

  for (const refused of [
    'UCS BOGUS', 'UCS ORIGIN 1', 'UCS 3POINT 1 2 3', 'UCS X',
    'UCS SAVE', 'UCSMAN WORLD', 'UCSMAN RESTORE', 'PLAN TOP',
    'PLAN WORLD EXTRA', 'UCSICON MAYBE', 'UCSICON ON OFF',
  ]) {
    const result = admitCommandText(refused, { status: loaded });
    assert.equal(result.kind, 'unsupported', refused);
    assert.equal(result.reasonKey, 'command.unsupported', refused);
  }
});

test('other typed selectors keep their existing admission', () => {
  assert.equal(admitCommandText('ZOOM 2', { status: loaded }).kind, 'admitted');
  assert.equal(admitCommandText('ZOOM 0', { status: loaded }).kind, 'unsupported');
  assert.equal(admitCommandText('LINE 2', { status: loaded }).kind, 'unsupported');
});
