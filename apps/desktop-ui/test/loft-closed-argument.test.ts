// `LOFT [CLOSED]`: bare keeps the open zero-point tool; the typed form takes one
// case-insensitive `CLOSED` token. Local admission only; the host owns the
// selected-profile rules and the three-section minimum (`loft.closed_sections`).
import test from 'node:test';
import assert from 'node:assert/strict';
import { admitCommandText, setCommandCatalog } from '../src/commands/commands.ts';
import { ARGUMENT_COMMANDS } from '../src/commands/gating.ts';
import { HOST_NAMES, readCatalog } from './helpers.ts';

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
  selection: { count: 3 },
};

test('LOFT accepts only the optional CLOSED token', () => {
  const spec = ARGUMENT_COMMANDS.LOFT;
  assert.ok(spec, 'LOFT has an argument row');
  assert.equal(
    spec.requiresArgument,
    undefined,
    'bare LOFT keeps its name-only command path',
  );
  for (const argument of ['CLOSED', 'closed', 'Closed', '  closed  ']) {
    assert.equal(spec.parse(argument), true, `LOFT ${argument}`);
  }
  for (const argument of ['', 'OPEN', 'CLOSED X', 'X', 'CLOSED CLOSED', 'CLOSEDX']) {
    assert.equal(spec.parse(argument), false, `LOFT ${JSON.stringify(argument)}`);
  }
});

test('LOFT CLOSED is admitted and malformed lines stop before IPC', () => {
  const bare = admitCommandText('LOFT', { status: loaded });
  assert.equal(bare.kind, 'admitted');
  assert.equal(bare.command, 'LOFT');
  for (const [typed, expected] of [
    ['LOFT CLOSED', 'LOFT CLOSED'],
    ['loft closed', 'LOFT CLOSED'],
    ['  LOFT CLOSED  ', 'LOFT CLOSED'],
  ]) {
    const admission = admitCommandText(typed, { status: loaded });
    assert.equal(admission.kind, 'admitted', typed);
    assert.equal(admission.command, expected, typed);
  }
  for (const typed of ['LOFT OPEN', 'LOFT CLOSED X', 'LOFT FOO']) {
    const admission = admitCommandText(typed, { status: loaded });
    assert.equal(admission.kind, 'unsupported', typed);
    assert.equal(admission.reasonKey, 'command.unsupported', typed);
  }
});

test('the LOFT hint explains the closed form in both catalogs', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  for (const [name, catalog] of [['zh-CN', zh], ['en', en]] as const) {
    const hint = catalog['draw.kind.loft.hint'];
    assert.equal(typeof hint, 'string', `${name} draw.kind.loft.hint`);
    assert.match(hint, /LOFT CLOSED/, `${name} names LOFT CLOSED`);
    assert.match(hint, /loft\.closed_sections/, `${name} names loft.closed_sections`);
  }
});
