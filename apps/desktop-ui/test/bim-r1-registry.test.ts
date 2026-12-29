// Round-1 BIM element registry contracts: the 14 new commands are owned by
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
  readonly invalid: string;
}

const ROWS: readonly RegistryRow[] = [
  {
    command: 'RAILING',
    ribbonId: 'bim.railing',
    labelKey: 'bim.item.railing',
    valid: ['0 0 4 0 1 0.1', '0 0 4 0 1 0.1 Railing A'],
    invalid: '0 0 4 0 1',
  },
  {
    command: 'TRUSS',
    ribbonId: 'bim.truss',
    labelKey: 'bim.item.truss',
    valid: ['0 0 4 0 1.5 4', '0 0 4 0 1.5 4 Truss A'],
    invalid: '0 0 4 0 1.5 2.5',
  },
  {
    command: 'WALLFOUNDATION',
    ribbonId: 'bim.wall_foundation',
    labelKey: 'bim.item.wall_foundation',
    valid: ['0 0 8 0 0.6 0.8', '0 0 8 0 0.6 0.8 Wall Foundation A'],
    invalid: '0 0 8 0 0.6',
  },
  {
    command: 'PILEFOUNDATION',
    ribbonId: 'bim.pile_foundation',
    labelKey: 'bim.item.pile_foundation',
    valid: ['1 2 0.8 6', '1 2 0.8 6 Pile A'],
    invalid: '1 2 0.8',
  },
  {
    command: 'REBAR',
    ribbonId: 'bim.rebar',
    labelKey: 'bim.item.rebar',
    valid: ['0 0 0.1 4 0 0.1 0.02', '0 0 0.1 4 0 0.1 0.02 Rebar A'],
    invalid: '0 0 0.1 4 0 0.1',
  },
  {
    command: 'REBARSET',
    ribbonId: 'bim.rebar_set',
    labelKey: 'bim.item.rebar_set',
    valid: ['0 0 4 0 2 0.02 0.15', '0 0 4 0 2 0.02 0.15 Rebar Set A'],
    invalid: '0 0 4 0 2 0.02',
  },
  {
    command: 'MECHANICALEQUIPMENT',
    ribbonId: 'bim.mechanical_equipment',
    labelKey: 'bim.item.mechanical_equipment',
    valid: ['1 2 0.8 0.6 2.1', '1 2 0.8 0.6 2.1 Unit A'],
    invalid: '1 2 0.8 0.6',
  },
  {
    command: 'PLUMBINGFIXTURE',
    ribbonId: 'bim.plumbing_fixture',
    labelKey: 'bim.item.plumbing_fixture',
    valid: ['1 2 0.5 0.4 0.8', '1 2 0.5 0.4 0.8 Fixture A'],
    invalid: '1 2 0.5 0.4',
  },
  {
    command: 'ELECTRICALEQUIPMENT',
    ribbonId: 'bim.electrical_equipment',
    labelKey: 'bim.item.electrical_equipment',
    valid: ['1 2 0.6 0.2 0.9', '1 2 0.6 0.2 0.9 Panel A'],
    invalid: '1 2 0.6 0.2',
  },
  {
    command: 'LIGHTINGFIXTURE',
    ribbonId: 'bim.lighting_fixture',
    labelKey: 'bim.item.lighting_fixture',
    valid: ['1 2 0.3 0.3 0.1', '1 2 0.3 0.3 0.1 Light A'],
    invalid: '1 2 0.3 0.3',
  },
  {
    command: 'DUCTFITTING',
    ribbonId: 'bim.duct_fitting',
    labelKey: 'bim.item.duct_fitting',
    valid: ['0 0 0.5 0.6 0.4 0.3', '0 0 0.5 0.6 0.4 0.3 Fitting A'],
    invalid: '0 0 0.5 0.6 0.4',
  },
  {
    command: 'PIPEFITTING',
    ribbonId: 'bim.pipe_fitting',
    labelKey: 'bim.item.pipe_fitting',
    valid: ['0 0 0.5 0.2 0.3', '0 0 0.5 0.2 0.3 Fitting A'],
    invalid: '0 0 0.5 0.2',
  },
  {
    command: 'TAG',
    ribbonId: 'bim.tag',
    labelKey: 'bim.item.tag',
    valid: ['', '1.5 -2'],
    invalid: '1 2 3',
  },
  {
    command: 'SYMBOL',
    ribbonId: 'bim.symbol',
    labelKey: 'bim.item.symbol',
    valid: ['1 2', '1 2 Exit A'],
    invalid: '1',
  },
];

function allItems(): readonly RibbonItem[] {
  return BIM_RIBBON_TABS.flatMap(tab => [...tab.panels]).flatMap(panel => [...panel.items]);
}

test('the 14 round-1 commands are BIM-owned, catalogued and admitted', () => {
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

test('the 14 round-1 ribbon rows dispatch their real commands', () => {
  const items = allItems();
  for (const row of ROWS) {
    const item = items.find(entry => entry.id === row.ribbonId);
    assert.ok(item, `${row.ribbonId} is present`);
    assert.equal(item.command, row.command, `${row.ribbonId} dispatches ${row.command}`);
    assert.equal(item.labelKey, row.labelKey, `${row.ribbonId} label key`);
    assert.equal(item.pendingKey, undefined, `${row.ribbonId} is not pending`);
  }
});

test('the 14 round-1 commands have a local syntax gate that accepts and refuses', () => {
  for (const row of ROWS) {
    const spec = ARCHITECTURE_ARGUMENT_COMMANDS[row.command];
    assert.ok(spec, `${row.command} has a grammar`);
    for (const argument of row.valid) {
      assert.equal(spec.parse(argument), true, `${row.command} ${argument}`);
    }
    assert.equal(spec.parse(row.invalid), false, `${row.command} refuses ${row.invalid}`);
  }
});

test('the pending-tool fixture no longer lists the 14 landed tools', async () => {
  const fixture = JSON.parse(await readFile(FIXTURE, 'utf8'));
  for (const row of ROWS) {
    assert.equal(fixture.pendingTools.includes(row.ribbonId), false, `${row.ribbonId} is not pending`);
  }
});

test('the AI-agent plugin mirror names the 14 round-1 commands', () => {
  for (const row of ROWS) {
    assert.ok(AGENT_DOMAIN_COMMANDS.bim.has(row.command), `${row.command} in the plugin mirror`);
  }
});

test('the 14 round-1 label keys resolve in both catalogs', async () => {
  for (const locale of ['zh-CN', 'en']) {
    const catalog = await readCatalog(locale);
    for (const row of ROWS) {
      assert.ok(catalog[row.labelKey], `${locale} is missing ${row.labelKey}`);
    }
  }
});
