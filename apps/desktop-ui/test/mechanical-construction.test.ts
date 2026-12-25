// Mechanical Sketch tab: the real "Construction Geometry" toggle row and its
// bare CONSTRUCTION command.
//
// The row is not a pending tool: it dispatches the admitted bare command to the
// host, where the command toggles `render_attributes.construction` on the
// selected sketch curves/points.

import test from 'node:test';
import assert from 'node:assert/strict';
import { MECHANICAL_RIBBON_TABS } from '../src/domains/mechanical/ribbon.ts';
import { COMMAND_CATALOG } from '../src/commands/catalog.ts';
import { commandOwnerDomains } from '../src/commands/command-domains.ts';
import { admitCommandText, setCommandCatalog } from '../src/commands/commands.ts';
import { HOST_NAMES, readCatalog, readModule } from './helpers.ts';

setCommandCatalog(HOST_NAMES);

const LOADED = {
  documentLabel: 'fixture.dwg',
  entityCount: 4,
  loading: false,
  canOpen: true,
  canNew: true,
  canSave: true,
  canPlot: true,
  canFit: true,
  selection: { count: 1, empty: false, rows: [], mixedKeys: [] },
};

test('the Sketch Modify panel carries a real construction-geometry row', () => {
  const tab = MECHANICAL_RIBBON_TABS.find(entry => entry.id === 'mechanical.sketch');
  assert.ok(tab);
  const panel = tab.panels.find(entry => entry.id === 'mechanical.sketch.modify');
  assert.ok(panel);
  const row = panel.items.find(item => item.id === 'mechanical.construction');
  assert.ok(row, 'the Sketch Modify panel has the construction row');
  assert.equal(row.labelKey, 'draw.kind.construction');
  assert.equal(row.command, 'CONSTRUCTION');
  assert.equal(row.icon, 'line');
  assert.equal(row.pendingKey, undefined);
});

test('the catalog names CONSTRUCTION once and the mechanical domain owns it', () => {
  const rows = COMMAND_CATALOG.filter(command => command.id === 'CONSTRUCTION');
  assert.equal(rows.length, 1);
  assert.equal(rows[0].labelKey, 'draw.kind.construction');
  assert.equal(rows[0].icon, 'line');
  assert.equal(rows[0].group, 'modify');
  assert.deepEqual(commandOwnerDomains('CONSTRUCTION'), ['mechanical']);
});

test('both catalogs carry the construction label with matching keys', async () => {
  const en = await readCatalog('en');
  const zh = await readCatalog('zh-CN');
  assert.equal(zh['draw.kind.construction'], '构造几何线');
  assert.equal(en['draw.kind.construction'], 'Construction Geometry');
  const zhKeys = Object.keys(zh).filter(key => key.startsWith('draw.kind.')).sort();
  const enKeys = Object.keys(en).filter(key => key.startsWith('draw.kind.')).sort();
  assert.deepEqual(zhKeys, enKeys);
});

test('CONSTRUCTION is admitted bare in the mechanical domain and takes no argument', () => {
  assert.deepEqual(admitCommandText('CONSTRUCTION', { status: LOADED, domain: 'mechanical' }), {
    kind: 'admitted',
    command: 'CONSTRUCTION',
    reasonKey: null,
  });
  const withArgument = admitCommandText('CONSTRUCTION 2', { status: LOADED, domain: 'mechanical' });
  assert.equal(withArgument.kind, 'unsupported');
  assert.equal(withArgument.reasonKey, 'command.unsupported');
  const elsewhere = admitCommandText('CONSTRUCTION', { status: LOADED, domain: 'cad2d' });
  assert.equal(elsewhere.kind, 'unsupported');
  assert.equal(elsewhere.reasonKey, 'command.domain');
});

test('the command is registered as a real host vocabulary entry', () => {
  assert.ok(HOST_NAMES.includes('CONSTRUCTION'), 'HOST_NAMES mirrors the host vocabulary');
});

test('the construction row is source-wired and stays inside the file-size gate', async () => {
  const ribbon = await readModule('domains/mechanical/ribbon.ts');
  assert.match(ribbon, /id: 'mechanical\.construction'[^\n]*command: 'CONSTRUCTION'/);
  assert.ok(ribbon.split('\n').length <= 1000, 'ribbon.ts stays at or below 1000 lines');
});
