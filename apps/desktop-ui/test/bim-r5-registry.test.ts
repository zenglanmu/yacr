// Round-5 BIM element registry contracts: the precast concrete commands
// (`PRECASTELEMENT`, `PRECASTREBAR`, `PRECASTCONNECTION`, `PRECASTSEGMENT`)
// and the site surface split (`SITESPLIT`) are owned by BIM, present in the
// display catalog and the host vocabulary mirror, wired on the ribbon as real
// rows, absent from the pending-tool fixture, mirrored by the AI-agent plugin
// and translated in both catalogs. The Add-Ins manifest row opens the Add-Ins
// tray panel instead of staying pending.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { HOST_NAMES, readCatalog } from './helpers.ts';
import { COMMAND_CATALOG } from '../src/commands/catalog.ts';
import { DOMAIN_COMMANDS, commandOwnerDomains } from '../src/commands/command-domains.ts';
import { ARCHITECTURE_ARGUMENT_COMMANDS } from '../src/commands/argument-architecture-grammar.ts';
import { isSupportedCommand, setCommandCatalog } from '../src/commands/command-support.ts';
import { BIM_RIBBON_TABS } from '../src/domains/bim/ribbon.ts';
import { BIM_TRAY } from '../src/domains/bim/tray.ts';
import { SHELL_ACTIONS } from '../src/ribbon/actions.ts';
import { AGENT_DOMAIN_COMMANDS } from '../../../plugins/ai-agent/src/domains/command-ownership.ts';

setCommandCatalog(HOST_NAMES);

interface RegistryRow {
  readonly command: string;
  readonly ribbonId: string;
  readonly labelKey: string;
}

const ROWS: readonly RegistryRow[] = [
  { command: 'PRECASTELEMENT', ribbonId: 'bim.precast_element', labelKey: 'bim.item.precast_element' },
  { command: 'PRECASTREBAR', ribbonId: 'bim.precast_rebar', labelKey: 'bim.item.precast_rebar' },
  { command: 'PRECASTCONNECTION', ribbonId: 'bim.precast_connection', labelKey: 'bim.item.connection' },
  { command: 'PRECASTSEGMENT', ribbonId: 'bim.segmentation', labelKey: 'bim.item.segmentation' },
  { command: 'SITESPLIT', ribbonId: 'bim.site_split', labelKey: 'bim.item.site_split' },
];

function allItems() {
  return BIM_RIBBON_TABS.flatMap(tab => tab.panels.flatMap(panel => [...panel.items]));
}

test('round-5 commands are host-admitted, catalogued, BIM-owned and ribbon-live', () => {
  const ribbon = allItems();
  for (const row of ROWS) {
    assert.ok(HOST_NAMES.includes(row.command), `${row.command} in the host mirror`);
    assert.equal(isSupportedCommand(row.command), true, `${row.command} admitted`);
    const catalog = COMMAND_CATALOG.find(entry => entry.id === row.command);
    assert.ok(catalog, `${row.command} catalogued`);
    assert.equal(catalog.labelKey, row.labelKey, `${row.command} label`);
    assert.equal(commandOwnerDomains(row.command).includes('bim'), true, `${row.command} BIM-owned`);
    for (const other of ['concept', 'mechanical'] as const) {
      assert.equal(DOMAIN_COMMANDS[other].has(row.command), false, `${row.command} not ${other}`);
    }
    assert.equal(AGENT_DOMAIN_COMMANDS.bim.has(row.command), true, `${row.command} plugin mirror`);
    const item = ribbon.find(entry => entry.id === row.ribbonId);
    assert.ok(item, `${row.ribbonId} ribbon row`);
    assert.equal(item.command, row.command, `${row.ribbonId} command`);
    assert.equal(item.pendingKey, undefined, `${row.ribbonId} live`);
    assert.equal(item.labelKey, row.labelKey, `${row.ribbonId} label`);
    assert.ok(ARCHITECTURE_ARGUMENT_COMMANDS[row.command], `${row.command} grammar`);
  }
});

test('round-5 commands are absent from the pending-tool fixture and translated', async () => {
  const fixture = JSON.parse(
    await readFile(new URL('./fixtures/revit-2024-bim.json', import.meta.url), 'utf8'),
  ) as { pendingTools: string[] };
  for (const row of ROWS) {
    assert.equal(fixture.pendingTools.includes(row.ribbonId), false, `${row.ribbonId} not pending`);
  }
  for (const locale of ['zh-CN', 'en']) {
    const catalog = await readCatalog(locale);
    for (const row of ROWS) assert.ok(catalog[row.labelKey], `${locale} ${row.labelKey}`);
  }
});

test('the Add-Ins manifest row opens the Add-Ins tray panel', async () => {
  const row = allItems().find(entry => entry.id === 'bim.addin_manifest');
  assert.ok(row, 'bim.addin_manifest ribbon row');
  assert.equal(row.action, SHELL_ACTIONS.addins);
  assert.equal(row.command, undefined);
  assert.equal(row.pendingKey, undefined);
  assert.equal(row.labelKey, 'bim.item.addin_manifest');
  const panel = BIM_TRAY.find(entry => entry.id === 'bim.addins');
  assert.ok(panel, 'bim.addins tray panel');
  assert.equal(panel.kind, 'bimAddins');
  assert.equal(panel.titleKey, 'bim.item.addin_manifest');
  assert.equal(panel.pendingKey, undefined);
  const fixture = JSON.parse(
    await readFile(new URL('./fixtures/revit-2024-bim.json', import.meta.url), 'utf8'),
  ) as { pendingTools: string[]; tray: string[] };
  assert.equal(fixture.pendingTools.includes('bim.addin_manifest'), false);
  assert.ok(fixture.tray.includes('bim.addins'));
  for (const locale of ['zh-CN', 'en']) {
    const catalog = await readCatalog(locale);
    assert.ok(catalog['bim.item.addin_manifest'], `${locale} add-in row label`);
  }
});
