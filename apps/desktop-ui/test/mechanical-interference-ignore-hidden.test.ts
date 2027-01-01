// `INTERFERENCECHECK [IGNOREHIDDEN]`: bare keeps the name-only command; the
// typed form takes one case-insensitive IGNOREHIDDEN token. Local admission
// only; the host owns the hidden definition and the filtered 2..=8 limit
// (`interference.selection`).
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

test('INTERFERENCECHECK accepts only the optional IGNOREHIDDEN token', () => {
  const spec = ARGUMENT_COMMANDS.INTERFERENCECHECK;
  assert.ok(spec, 'INTERFERENCECHECK has an argument row');
  assert.equal(
    spec.requiresArgument,
    undefined,
    'bare INTERFERENCECHECK keeps its name-only command path',
  );
  for (const argument of ['IGNOREHIDDEN', 'ignorehidden', 'IgnoreHidden', '  ignorehidden  ']) {
    assert.equal(spec.parse(argument), true, `INTERFERENCECHECK ${argument}`);
  }
  for (const argument of [
    '',
    'X',
    'SHOWHIDDEN',
    'IGNOREHIDDEN X',
    'IGNOREHIDDEN IGNOREHIDDEN',
    'IGNOREHIDDENX',
  ]) {
    assert.equal(spec.parse(argument), false, `INTERFERENCECHECK ${JSON.stringify(argument)}`);
  }
});

test('INTERFERENCECHECK IGNOREHIDDEN is admitted and malformed lines stop before IPC', () => {
  const bare = admitCommandText('INTERFERENCECHECK', { status: loaded });
  assert.equal(bare.kind, 'admitted');
  assert.equal(bare.command, 'INTERFERENCECHECK');
  for (const [typed, expected] of [
    ['INTERFERENCECHECK IGNOREHIDDEN', 'INTERFERENCECHECK IGNOREHIDDEN'],
    ['interferencECHECK ignorehidden', 'INTERFERENCECHECK IGNOREHIDDEN'],
    ['  INTERFERENCECHECK IGNOREHIDDEN  ', 'INTERFERENCECHECK IGNOREHIDDEN'],
  ]) {
    const admission = admitCommandText(typed, { status: loaded });
    assert.equal(admission.kind, 'admitted', typed);
    assert.equal(admission.command, expected, typed);
  }
  for (const typed of [
    'INTERFERENCECHECK FOO',
    'INTERFERENCECHECK IGNOREHIDDEN X',
    'INTERFERENCECHECK IGNOREHIDDEN IGNOREHIDDEN',
    'INTERFERENCECHECK 1',
  ]) {
    const admission = admitCommandText(typed, { status: loaded });
    assert.equal(admission.kind, 'unsupported', typed);
    assert.equal(admission.reasonKey, 'command.unsupported', typed);
  }
});

test('the INTERFERENCECHECK hint explains IGNOREHIDDEN in both catalogs', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  assert.equal(Object.keys(zh).length, 11559);
  assert.equal(Object.keys(en).length, 11559);
  for (const [name, catalog] of [['zh-CN', zh], ['en', en]] as const) {
    const hint = catalog['mechanical.item.interference.hint'];
    assert.equal(typeof hint, 'string', `${name} mechanical.item.interference.hint`);
    assert.match(hint, /IGNOREHIDDEN/, `${name} names IGNOREHIDDEN`);
    assert.match(hint, /hidden_entities/, `${name} names hidden_entities`);
    assert.match(hint, /interference\.selection/, `${name} names interference.selection`);
    assert.match(hint, /INTERFERENCECHECK/, `${name} names INTERFERENCECHECK`);
  }
  assert.match(zh['mechanical.item.interference.hint'], /层不可见/);
  assert.match(zh['mechanical.item.interference.hint'], /旧行为不变/);
  assert.match(en['mechanical.item.interference.hint'], /layer is not visible/i);
  assert.match(en['mechanical.item.interference.hint'], /keeps its old behavior/i);
});
