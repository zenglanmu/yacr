// Round-6 BIM registry contracts: the cover setting (`COVER`), face-based
// elements (`WALLBYFACE`/`ROOFBYFACE`) and the work-plane commands
// (`WORKPLANESET`/`WORKPLANESHOW`) are owned by BIM, present in the display
// catalog and the host vocabulary mirror, wired on the ribbon as live rows,
// absent from the pending-tool fixture, mirrored by the AI-agent plugin,
// translated in both catalogs, and covered by the local grammar table. The
// cover ribbon row opens the cover settings tray panel instead of firing a
// bare `COVER`.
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
import { PANEL_ACTIONS } from '../src/chrome/panel-actions.ts';
import { domainStoreSnapshot, resetDomainStore } from '../src/domains/store.ts';
import { AGENT_DOMAIN_COMMANDS } from '../../../plugins/ai-agent/src/domains/command-ownership.ts';

setCommandCatalog(HOST_NAMES);

interface RegistryRow {
  readonly command: string;
  readonly ribbonId: string;
  readonly labelKey: string;
}

const ROWS: readonly RegistryRow[] = [
  { command: 'WALLBYFACE', ribbonId: 'bim.wall_by_face', labelKey: 'bim.item.wall_by_face' },
  { command: 'ROOFBYFACE', ribbonId: 'bim.roof_by_face', labelKey: 'bim.item.roof_by_face' },
  { command: 'WORKPLANESET', ribbonId: 'bim.work_plane_set', labelKey: 'bim.item.work_plane_set' },
  { command: 'WORKPLANESHOW', ribbonId: 'bim.work_plane_show', labelKey: 'bim.item.work_plane_show' },
];

const COVER = {
  command: 'COVER',
  ribbonId: 'bim.cover',
  labelKey: 'bim.item.cover',
} as const;

function allItems() {
  return BIM_RIBBON_TABS.flatMap(tab => tab.panels.flatMap(panel => [...panel.items]));
}

test('round-6 commands are host-admitted, catalogued, BIM-owned and ribbon-live', () => {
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
    assert.equal(DOMAIN_COMMANDS.bim.has(row.command), true, `${row.command} in BIM domain table`);
    assert.equal(AGENT_DOMAIN_COMMANDS.bim.has(row.command), true, `${row.command} plugin mirror`);
    const item = ribbon.find(entry => entry.id === row.ribbonId);
    assert.ok(item, `${row.ribbonId} ribbon row`);
    assert.equal(item.command, row.command, `${row.ribbonId} command`);
    assert.equal(item.pendingKey, undefined, `${row.ribbonId} live`);
    assert.equal(item.labelKey, row.labelKey, `${row.ribbonId} label`);
    assert.ok(ARCHITECTURE_ARGUMENT_COMMANDS[row.command], `${row.command} grammar`);
  }
});

test('the cover command is registered and its ribbon row opens the cover panel', () => {
  assert.ok(HOST_NAMES.includes(COVER.command), 'COVER in the host mirror');
  assert.equal(isSupportedCommand(COVER.command), true, 'COVER admitted');
  const catalog = COMMAND_CATALOG.find(entry => entry.id === COVER.command);
  assert.ok(catalog, 'COVER catalogued');
  assert.equal(catalog.labelKey, COVER.labelKey, 'COVER label');
  assert.ok(commandOwnerDomains(COVER.command).includes('bim'), 'COVER BIM-owned');
  for (const other of ['concept', 'mechanical'] as const) {
    assert.equal(DOMAIN_COMMANDS[other].has(COVER.command), false, `COVER not ${other}`);
  }
  assert.equal(AGENT_DOMAIN_COMMANDS.bim.has(COVER.command), true, 'COVER plugin mirror');
  assert.ok(ARCHITECTURE_ARGUMENT_COMMANDS.COVER, 'COVER grammar');
  const row = allItems().find(entry => entry.id === COVER.ribbonId);
  assert.ok(row, 'bim.cover ribbon row');
  assert.equal(row.action, SHELL_ACTIONS.cover);
  assert.equal(row.command, undefined);
  assert.equal(row.pendingKey, undefined);
  assert.equal(row.labelKey, COVER.labelKey);
  const panel = BIM_TRAY.find(entry => entry.id === COVER.ribbonId);
  assert.ok(panel, 'bim.cover tray panel');
  assert.equal(panel.kind, 'bimCover');
  assert.equal(panel.titleKey, COVER.labelKey);
  assert.equal(panel.pendingKey, undefined);
  resetDomainStore();
  PANEL_ACTIONS.cover();
  assert.equal(domainStoreSnapshot().focusedPanel, 'bim.cover');
  assert.equal(domainStoreSnapshot().trayHidden, false);
  resetDomainStore();
});

test('round-6 rows are absent from the pending-tool fixture and translated', async () => {
  const fixture = JSON.parse(
    await readFile(new URL('./fixtures/revit-2024-bim.json', import.meta.url), 'utf8'),
  ) as { pendingTools: string[]; tray: string[] };
  for (const row of ROWS) {
    assert.equal(fixture.pendingTools.includes(row.ribbonId), false, `${row.ribbonId} not pending`);
  }
  assert.equal(fixture.pendingTools.includes(COVER.ribbonId), false, 'bim.cover not pending');
  assert.ok(fixture.tray.includes('bim.cover'), 'bim.cover in tray fixture');
  for (const locale of ['zh-CN', 'en']) {
    const catalog = await readCatalog(locale);
    for (const row of [...ROWS, COVER]) assert.ok(catalog[row.labelKey], `${locale} ${row.labelKey}`);
    for (const key of [
      'bim.cover.hint',
      'bim.cover.distance',
      'bim.cover.name',
      'bim.cover.apply',
      'bim.cover.invalid',
    ]) {
      assert.equal(typeof catalog[key], 'string', `${locale} ${key}`);
      assert.ok(catalog[key].length > 0, `${locale} ${key}`);
    }
  }
});
