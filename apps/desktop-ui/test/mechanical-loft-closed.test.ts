// Round 125: the mechanical ribbon and menu expose the closed loft.
//
// `LOFT CLOSED` is the argument form of the existing shared-base `LOFT`
// command (three or more closed sections, no end caps). It adds no command id
// and no catalog row; the host still owns `loft.closed_sections` and the rest
// of the selected-profile rules.
import test from 'node:test';
import assert from 'node:assert/strict';
import { HOST_NAMES, readCatalog, readModule } from './helpers.ts';
import { MECHANICAL_RIBBON_TABS } from '../src/domains/mechanical/ribbon.ts';
import { MECHANICAL_MENU } from '../src/domains/mechanical/menu.ts';
import { COMMAND_CATALOG } from '../src/commands/catalog.ts';
import { commandAllowedInDomain, commandOwnerDomains } from '../src/commands/command-domains.ts';
import { admitCommandText, setCommandCatalog } from '../src/commands/commands.ts';
import { ARGUMENT_COMMANDS } from '../src/commands/gating.ts';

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

function featurePanelItems() {
  const features = MECHANICAL_RIBBON_TABS.find(tab => tab.id === 'mechanical.features');
  assert.ok(features, 'the Features tab exists');
  const panel = features.panels.find(entry => entry.id === 'mechanical.feature.base');
  assert.ok(panel, 'the feature base panel exists');
  return panel.items;
}

function insertFeatureItems() {
  const insert = MECHANICAL_MENU.find(tab => tab.id === 'mechanical.menu.insert');
  assert.ok(insert, 'the Insert menu exists');
  const panel = insert.panels.find(entry => entry.id === 'mechanical.menu.insert_feature');
  assert.ok(panel, 'the Insert > Feature panel exists');
  return panel.items;
}

test('the Features ribbon places Closed Loft directly after Loft', () => {
  const items = featurePanelItems();
  const index = items.findIndex(entry => entry.id === 'mechanical.loft');
  assert.ok(index >= 0, 'the open Loft row exists');
  const item = items[index + 1];
  assert.ok(item, 'a row follows Loft');
  assert.equal(item.id, 'mechanical.loft_closed');
  assert.equal(item.labelKey, 'mechanical.item.loft_closed');
  assert.equal(item.icon, 'polyline', 'the closed loft keeps the group glyph');
  assert.equal(item.command, 'LOFT CLOSED');
  assert.equal(item.hintKey, 'draw.kind.loft.hint');
  assert.equal(item.pendingKey, undefined, 'the row is wired, not pending');
  assert.equal(item.action, undefined, 'the row dispatches a command, not a shell action');
  assert.ok(!item.large, 'the row is small like its neighbours');
  assert.equal(
    items.filter(entry => entry.command === 'LOFT CLOSED').length,
    1,
    'the ribbon carries one closed-loft row',
  );
});

test('the Insert > Feature menu mirrors Closed Loft after Loft', () => {
  const items = insertFeatureItems();
  const index = items.findIndex(entry => entry.id === 'mechanical.menu.loft');
  assert.ok(index >= 0, 'the open Loft menu row exists');
  const item = items[index + 1];
  assert.ok(item, 'a row follows Loft in the menu');
  assert.equal(item.id, 'mechanical.menu.loft_closed');
  assert.equal(item.labelKey, 'mechanical.item.loft_closed');
  assert.equal(item.icon, 'polyline');
  assert.equal(item.command, 'LOFT CLOSED');
  assert.equal(item.hintKey, 'draw.kind.loft.hint');
  assert.equal(item.pendingKey, undefined);
  assert.equal(
    items.filter(entry => entry.command === 'LOFT CLOSED').length,
    1,
    'the menu carries one closed-loft row',
  );
});

test('Closed Loft is still the shared-base LOFT argument form, with no new command id', () => {
  assert.deepEqual(
    [...commandOwnerDomains('LOFT CLOSED')],
    [],
    'LOFT stays shared base, so the mechanical domain admits the argument form',
  );
  assert.equal(commandAllowedInDomain('LOFT CLOSED', 'mechanical'), true);
  assert.equal(commandAllowedInDomain('LOFT CLOSED', 'bim'), true);
  assert.equal(
    COMMAND_CATALOG.filter(entry => entry.id.startsWith('LOFT')).map(entry => entry.id).join(','),
    'LOFT',
    'the catalog keeps only the base LOFT row',
  );
  const spec = ARGUMENT_COMMANDS.LOFT;
  assert.ok(spec, 'LOFT has the shared argument grammar');
  assert.equal(spec.parse('CLOSED'), true);
  assert.equal(spec.parse('CLOSED X'), false, 'malformed arguments never reach the host');
});

test('the row command is admitted as LOFT CLOSED and forwarded unchanged by runItem', async () => {
  const admission = admitCommandText('LOFT CLOSED', { status: loaded, domain: 'mechanical' });
  assert.equal(admission.kind, 'admitted');
  assert.equal(admission.command, 'LOFT CLOSED');
  const source = await readModule('components/Ribbon.tsx');
  assert.ok(
    source.includes('if (item.command) return shell.runCommand(item.command);'),
    'the shared row path forwards the full command string, spaces included',
  );
});

test('Closed Loft copy resolves in both catalogs without hard-coded source Chinese', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  assert.equal(zh['mechanical.item.loft_closed'], '闭合放样');
  assert.equal(en['mechanical.item.loft_closed'], 'Closed Loft');
  assert.match(zh['draw.kind.loft.hint'], /LOFT CLOSED/);
  assert.match(en['draw.kind.loft.hint'], /LOFT CLOSED/);
  for (const locale of ['zh-CN', 'en']) {
    const catalog = locale === 'zh-CN' ? zh : en;
    for (const key of [
      'mechanical.item.loft_closed',
      'mechanical.item.loft',
      'mechanical.item.loft.hint',
      'draw.kind.loft.hint',
    ]) {
      assert.equal(typeof catalog[key], 'string', `${locale} is missing ${key}`);
      assert.ok(catalog[key].trim().length > 0, `${locale} ${key} is empty`);
    }
  }
  for (const path of ['domains/mechanical/ribbon.ts', 'domains/mechanical/menu.ts']) {
    const source = await readModule(path);
    assert.doesNotMatch(source, /[\u4e00-\u9fff]/, `${path} carries no hard-coded Chinese`);
  }
});
