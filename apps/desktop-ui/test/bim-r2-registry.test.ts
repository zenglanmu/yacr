// Round-2 BIM element registry contracts: the 9 new commands are owned by
// BIM, present in the display catalog, wired on the ribbon as real rows, have a
// typed argument grammar, are absent from the pending-tool fixture, mirrored by
// the AI-agent plugin and translated in both catalogs.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { HOST_NAMES, readCatalog } from './helpers.ts';
import { COMMAND_CATALOG } from '../src/commands/catalog.ts';
import { DOMAIN_COMMANDS, commandOwnerDomains } from '../src/commands/command-domains.ts';
import { ARCHITECTURE_ARGUMENT_COMMANDS } from '../src/commands/argument-architecture-grammar.ts';
import { isSupportedCommand, setCommandCatalog } from '../src/commands/command-support.ts';
import { BIM_RIBBON_TABS } from '../src/domains/bim/ribbon.ts';
import { AGENT_DOMAIN_COMMANDS } from '../../../plugins/ai-agent/src/domains/command-ownership.ts';
import type { RibbonItem } from '../src/ribbon/ribbon-model.ts';

setCommandCatalog(HOST_NAMES);

const FIXTURE = new URL('./fixtures/revit-2024-bim.json', import.meta.url);

interface RegistryRow {
  readonly command: string;
  readonly ribbonId: string;
  readonly labelKey: string;
  readonly valid: readonly string[];
  readonly invalid: string | null;
}

const ROWS: readonly RegistryRow[] = [
  {
    command: 'CALLOUT',
    ribbonId: 'bim.callout',
    labelKey: 'bim.item.callout',
    valid: ['0 0 4 2', '0 0 4 2 Callout A'],
    invalid: '0 0 4',
  },
  {
    command: 'DUPLICATEVIEW',
    ribbonId: 'bim.duplicate_view',
    labelKey: 'bim.item.duplicate_view',
    valid: ['Level1 Copy1', 'Level 1'],
    invalid: 'Level1',
  },
  {
    command: 'TOPOSURFACE',
    ribbonId: 'bim.toposurface',
    labelKey: 'bim.item.toposurface',
    valid: ['', 'Site Surface A'],
    invalid: null,
  },
  {
    command: 'BUILDINGPAD',
    ribbonId: 'bim.building_pad',
    labelKey: 'bim.item.building_pad',
    valid: ['0 0 8 6 0.5', '0 0 8 6 0.5 Pad A'],
    invalid: '0 0 8 6',
  },
  {
    command: 'BIMZONE',
    ribbonId: 'bim.zone',
    labelKey: 'bim.item.zone',
    valid: ['Zone A'],
    invalid: '',
  },
  {
    command: 'HVACZONE',
    ribbonId: 'bim.hvac_zone',
    labelKey: 'bim.item.hvac_zone',
    valid: ['HVAC Zone A'],
    invalid: '',
  },
  {
    command: 'MASSINSITU',
    ribbonId: 'bim.mass_insitu',
    labelKey: 'bim.item.mass_insitu',
    valid: ['12.5', '12.5 Mass A'],
    invalid: '',
  },
  {
    command: 'MATERIALTAG',
    ribbonId: 'bim.material_tag',
    labelKey: 'bim.item.material_tag',
    valid: ['', '1.5 -2'],
    invalid: '1 2 3',
  },
  {
    command: 'COLORFILLLEGEND',
    ribbonId: 'bim.color_fill_legend',
    labelKey: 'bim.item.color_fill_legend',
    valid: ['0 0', '0 0 Legend A'],
    invalid: '0',
  },
];

function allItems(): readonly RibbonItem[] {
  return BIM_RIBBON_TABS.flatMap(tab => [...tab.panels]).flatMap(panel => [...panel.items]);
}

test('the 9 round-2 commands are BIM-owned, catalogued and admitted', () => {
  for (const row of ROWS) {
    assert.ok(DOMAIN_COMMANDS.bim.has(row.command), `${row.command} is BIM-owned`);
    assert.deepEqual(commandOwnerDomains(row.command), ['bim'], row.command);
    const catalog = COMMAND_CATALOG.find(entry => entry.id === row.command);
    assert.ok(catalog, `${row.command} is in the display catalog`);
    assert.equal(catalog.labelKey, row.labelKey, `${row.command} label key`);
    assert.equal(catalog.group, 'draw', `${row.command} group`);
    assert.ok(isSupportedCommand(row.command), `${row.command} is admitted by the host vocabulary`);
  }
});

test('the 9 round-2 ribbon rows dispatch their real commands', () => {
  const items = allItems();
  for (const row of ROWS) {
    const item = items.find(entry => entry.id === row.ribbonId);
    assert.ok(item, `${row.ribbonId} is present`);
    assert.equal(item.command, row.command, `${row.ribbonId} dispatches ${row.command}`);
    assert.equal(item.labelKey, row.labelKey, `${row.ribbonId} label key`);
    assert.equal(item.pendingKey, undefined, `${row.ribbonId} is not pending`);
  }
});

test('the 9 round-2 commands have a local syntax gate that accepts and refuses', () => {
  for (const row of ROWS) {
    const spec = ARCHITECTURE_ARGUMENT_COMMANDS[row.command];
    assert.ok(spec, `${row.command} has a grammar`);
    for (const argument of row.valid) {
      assert.equal(spec.parse(argument), true, `${row.command} ${argument}`);
    }
    if (row.invalid !== null) {
      assert.equal(spec.parse(row.invalid), false, `${row.command} refuses ${row.invalid}`);
    }
  }
});

test('the pending-tool fixture no longer lists the 9 landed tools', async () => {
  const fixture = JSON.parse(await readFile(FIXTURE, 'utf8'));
  for (const row of ROWS) {
    assert.equal(fixture.pendingTools.includes(row.ribbonId), false, `${row.ribbonId} is not pending`);
  }
});

test('the AI-agent plugin mirror names the 9 round-2 commands', () => {
  for (const row of ROWS) {
    assert.ok(AGENT_DOMAIN_COMMANDS.bim.has(row.command), `${row.command} in the plugin mirror`);
  }
});

test('the 9 round-2 label keys resolve in both catalogs', async () => {
  for (const locale of ['zh-CN', 'en']) {
    const catalog = await readCatalog(locale);
    for (const row of ROWS) {
      assert.ok(catalog[row.labelKey], `${locale} is missing ${row.labelKey}`);
    }
  }
});
