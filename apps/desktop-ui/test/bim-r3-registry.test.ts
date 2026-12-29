// Round-3 BIM element registry contracts: the steel fabrication elements
// (`PLATE`, `BOLTS`, `WELDS`) and the read-only MEP reports
// (`CHECKSYSTEMS`, `SYSTEMBROWSER`) are owned by BIM, present in the display
// catalog and the host vocabulary mirror, wired on the ribbon as real rows,
// absent from the pending-tool fixture, mirrored by the AI-agent plugin and
// translated in both catalogs.
import test from 'node:test';
import assert from 'node:assert/strict';
import { HOST_NAMES, readCatalog } from './helpers.ts';
import { COMMAND_CATALOG } from '../src/commands/catalog.ts';
import { DOMAIN_COMMANDS, commandOwnerDomains } from '../src/commands/command-domains.ts';
import { ARCHITECTURE_ARGUMENT_COMMANDS } from '../src/commands/argument-architecture-grammar.ts';
import { isSupportedCommand, setCommandCatalog } from '../src/commands/command-support.ts';
import { BIM_RIBBON_TABS } from '../src/domains/bim/ribbon.ts';
import { AGENT_DOMAIN_COMMANDS } from '../../../plugins/ai-agent/src/domains/command-ownership.ts';
import type { RibbonItem } from '../src/ribbon/ribbon-model.ts';

setCommandCatalog(HOST_NAMES);

interface RegistryRow {
  readonly command: string;
  readonly ribbonId: string;
  readonly labelKey: string;
  readonly typed: boolean;
  readonly action?: string;
}

const ROWS: readonly RegistryRow[] = [
  { command: 'PLATE', ribbonId: 'bim.plate', labelKey: 'bim.item.plate', typed: true },
  { command: 'BOLTS', ribbonId: 'bim.bolts', labelKey: 'bim.item.bolts', typed: true },
  { command: 'WELDS', ribbonId: 'bim.welds', labelKey: 'bim.item.welds', typed: true },
  { command: 'CHECKSYSTEMS', ribbonId: 'bim.check_systems', labelKey: 'bim.item.check_systems', typed: false },
  { command: 'SYSTEMBROWSER', ribbonId: 'bim.system_browser', labelKey: 'bim.item.system_browser', typed: false, action: 'systemBrowser' },
];

function allItems() {
  return BIM_RIBBON_TABS.flatMap(tab => tab.panels.flatMap(panel => [...panel.items]));
}

test('round-3 commands are host-admitted, catalogued, BIM-owned and ribbon-live', () => {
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
    if (row.action !== undefined) assert.equal(item.action, row.action, `${row.ribbonId} action`);
    else assert.equal(item.command, row.command, `${row.ribbonId} command`);
    assert.equal(item.pendingKey, undefined, `${row.ribbonId} live`);
    assert.equal(item.labelKey, row.labelKey, `${row.ribbonId} label`);
    if (row.typed) {
      assert.ok(ARCHITECTURE_ARGUMENT_COMMANDS[row.command], `${row.command} grammar`);
    } else {
      assert.equal(ARCHITECTURE_ARGUMENT_COMMANDS[row.command], undefined, `${row.command} bare`);
    }
  }
});

test('round-3 commands are absent from the pending-tool fixture and translated', async () => {
  const fixture = JSON.parse(
    await (await import('node:fs/promises')).readFile(
      new URL('./fixtures/revit-2024-bim.json', import.meta.url), 'utf8',
    ),
  ) as { pendingTools: string[] };
  for (const row of ROWS) {
    assert.equal(fixture.pendingTools.includes(row.ribbonId), false, `${row.ribbonId} not pending`);
  }
  for (const locale of ['zh-CN', 'en']) {
    const catalog = await readCatalog(locale);
    for (const row of ROWS) assert.ok(catalog[row.labelKey], `${locale} ${row.labelKey}`);
  }
});

test('BOLTS grammar accepts one positive count token and refuses a negative one', () => {
  const parse = ARCHITECTURE_ARGUMENT_COMMANDS.BOLTS.parse;
  assert.equal(parse('0 0 4 0 1 0.5 1 3'), true);
  assert.equal(parse('0 0 4 0 1 0.5 1 0'), true, 'host refuses zero with its named marker');
  assert.equal(parse('0 0 4 0 1 0.5 1 -1'), false);
});
