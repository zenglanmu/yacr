// Round-4 BIM read-only report contract: `MATERIALTAKEOFF` is BIM-owned,
// catalogued, admitted by the host vocabulary mirror, wired on the Analyze >
// Schedules ribbon as a real command (no longer pending), absent from the
// pending-tool fixture, mirrored by the AI-agent plugin and translated through
// the existing `bim.item.material_takeoff` row.
import test from 'node:test';
import assert from 'node:assert/strict';
import { HOST_NAMES, readCatalog } from './helpers.ts';
import { COMMAND_CATALOG } from '../src/commands/catalog.ts';
import { DOMAIN_COMMANDS, commandOwnerDomains } from '../src/commands/command-domains.ts';
import { ARCHITECTURE_ARGUMENT_COMMANDS } from '../src/commands/argument-architecture-grammar.ts';
import { isSupportedCommand, setCommandCatalog } from '../src/commands/command-support.ts';
import { BIM_RIBBON_TABS } from '../src/domains/bim/ribbon.ts';
import { AGENT_DOMAIN_COMMANDS } from '../../../plugins/ai-agent/src/domains/command-ownership.ts';

setCommandCatalog(HOST_NAMES);

test('MATERIALTAKEOFF is host-admitted, catalogued, BIM-owned, ribbon-live and plugin-mirrored', () => {
  const command = 'MATERIALTAKEOFF';
  const labelKey = 'bim.item.material_takeoff';
  assert.ok(HOST_NAMES.includes(command), 'MATERIALTAKEOFF in the host mirror');
  assert.equal(isSupportedCommand(command), true, 'MATERIALTAKEOFF admitted');
  const catalog = COMMAND_CATALOG.find(entry => entry.id === command);
  assert.ok(catalog, 'MATERIALTAKEOFF catalogued');
  assert.equal(catalog.labelKey, labelKey);
  assert.equal(catalog.icon, 'properties');
  assert.equal(catalog.group, 'draw');
  assert.equal(commandOwnerDomains(command).includes('bim'), true, 'BIM-owned');
  for (const other of ['concept', 'mechanical'] as const) {
    assert.equal(DOMAIN_COMMANDS[other].has(command), false, `not ${other}`);
  }
  assert.equal(AGENT_DOMAIN_COMMANDS.bim.has(command), true, 'plugin ownership mirror');
  assert.equal(
    ARCHITECTURE_ARGUMENT_COMMANDS[command],
    undefined,
    'MATERIALTAKEOFF takes no typed arguments',
  );

  const analyze = BIM_RIBBON_TABS.find(tab => tab.id === 'bim.analyze');
  const schedules = analyze?.panels.find(panel => panel.id === 'bim.schedules');
  const item = schedules?.items.find(entry => entry.id === 'bim.material_takeoff');
  assert.ok(item, 'bim.material_takeoff ribbon row');
  assert.equal(item.command, command, 'the row dispatches MATERIALTAKEOFF');
  assert.equal(item.pendingKey, undefined, 'the row is live, not pending');
  assert.equal(item.labelKey, labelKey);
  assert.equal(item.icon, 'bimMaterialTakeoff');
});

test('bim.material_takeoff is absent from the pending-tool fixture and translated', async () => {
  const fixture = JSON.parse(
    await (await import('node:fs/promises')).readFile(
      new URL('./fixtures/revit-2024-bim.json', import.meta.url),
      'utf8',
    ),
  ) as { pendingTools: string[] };
  assert.equal(
    fixture.pendingTools.includes('bim.material_takeoff'),
    false,
    'bim.material_takeoff is no longer pending',
  );
  for (const locale of ['zh-CN', 'en']) {
    const catalog = await readCatalog(locale);
    assert.ok(catalog['bim.item.material_takeoff'], `${locale} label exists`);
  }
});
