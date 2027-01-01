// CONVTOMESH (Round 62) graduated from a Wave 17-24 named refusal to a real
// bare, selection-driven conversion command. It is a Work-only drawing write,
// so the chrome gates it on a non-empty selection (a drawing alone is not the
// whole requirement) and the catalog carries a real hint instead of the shared
// unavailable sentence.
import test from 'node:test';
import assert from 'node:assert/strict';
import { COMMAND_CATALOG } from '../src/commands/catalog.ts';
import { REFUSAL_COMMAND_CATALOG } from '../src/commands/catalog-refusals.ts';
import {
  admitCommandText,
  isSupportedCommand,
  NO_DOCUMENT_KEY,
  setCommandCatalog,
} from '../src/commands/commands.ts';
import { DOCUMENT_SCOPED_COMMANDS, SELECTION_REQUIREMENTS } from '../src/commands/gating.ts';
import { HOST_NAMES, readCatalog } from './helpers.ts';

setCommandCatalog(HOST_NAMES);
const DOC = { documentLabel: 'drawing.dwg', loading: false };
const NO_DOC = { documentLabel: null, loading: false };
const SEL1 = { ...DOC, selection: { count: 1 } };
const SEL2 = { ...DOC, selection: { count: 2 } };
const UNAVAILABLE_ZH = '此功能在当前版本中不可用。';
const UNAVAILABLE_EN = 'This feature is not available in this version.';

test('CONVTOMESH is catalogued once as a real command, not a named refusal', async()=>{
  const rows = COMMAND_CATALOG.filter(row => row.id === 'CONVTOMESH');
  assert.equal(rows.length, 1);
  assert.equal(rows[0].labelKey, 'draw.kind.convtomesh');
  assert.equal(rows[0].group, 'modify');
  assert.equal(REFUSAL_COMMAND_CATALOG.some(row => row.id === 'CONVTOMESH'), false);
  assert.equal(HOST_NAMES.includes('CONVTOMESH'), true);
  assert.equal(isSupportedCommand('CONVTOMESH'), true);
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  for (const catalog of [zh, en]) {
    assert.equal(typeof catalog['draw.kind.convtomesh'], 'string');
    assert.equal(typeof catalog['draw.kind.convtomesh.hint'], 'string');
  }
  // The hint states the real bounded conversion instead of the generic
  // unavailable sentence (the two old catalogs shared that exact value).
  assert.notEqual(zh['draw.kind.convtomesh.hint'], UNAVAILABLE_ZH);
  assert.notEqual(en['draw.kind.convtomesh.hint'], UNAVAILABLE_EN);
  assert.match(en['draw.kind.convtomesh.hint'], /mesh/i);
  assert.match(en['draw.kind.convtomesh.hint'], /exact B-Rep/i);
  assert.match(zh['draw.kind.convtomesh.hint'], /网格/);
});

test('CONVTOMESH is selection-gated, not document-scoped, and admits the bare line', ()=>{
  assert.deepEqual({ ...SELECTION_REQUIREMENTS.CONVTOMESH }, {
    count: 1,
    reasonKey: 'draw.kind.convtomesh.hint',
  });
  assert.equal(DOCUMENT_SCOPED_COMMANDS.includes('CONVTOMESH'), false);
  assert.equal(SELECTION_REQUIREMENTS.CONVTOMESH.count, 1, 'multi-object conversion is allowed; the host decides the rest');
  for (const status of [SEL1, SEL2]) {
    assert.deepEqual(admitCommandText('CONVTOMESH', { status }), {
      kind: 'admitted',
      command: 'CONVTOMESH',
      reasonKey: null,
    });
  }
  const emptySel = admitCommandText('CONVTOMESH', { status: DOC });
  assert.equal(emptySel.kind, 'unavailable');
  assert.equal(emptySel.reasonKey, 'draw.kind.convtomesh.hint');
  const noDoc = admitCommandText('CONVTOMESH', { status: NO_DOC });
  assert.equal(noDoc.kind, 'unavailable');
  assert.equal(noDoc.reasonKey, NO_DOCUMENT_KEY);
});

test('the two sibling conversion names stay named refusals', ()=>{
  for (const id of ['CONVTONURBS', 'CONVTOSOLID']) {
    assert.equal(REFUSAL_COMMAND_CATALOG.some(row => row.id === id), true, id);
    assert.equal(COMMAND_CATALOG.some(row => row.id === id), true, id);
  }
});
