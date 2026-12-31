// Round-7 BIM registry contracts: phasing (`PHASING`), curtain systems by
// face (`CURTAINBYFACE`) and the steel end modifiers (`SHORTEN`/`MITER`) are
// owned by BIM, present in the display catalog and the host vocabulary mirror,
// wired on the ribbon as live rows, absent from the pending-tool fixture,
// mirrored by the AI-agent plugin, translated in both catalogs, and covered by
// the local grammar table. The phasing ribbon row opens the phasing tray panel
// instead of firing a bare `PHASING`.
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
import { commandTextForHost, splitCommandText } from '../src/commands/command-text.ts';
import { AGENT_DOMAIN_COMMANDS } from '../../../plugins/ai-agent/src/domains/command-ownership.ts';

setCommandCatalog(HOST_NAMES);

interface RegistryRow {
  readonly command: string;
  readonly ribbonId: string;
  readonly labelKey: string;
}

const ROWS: readonly RegistryRow[] = [
  { command: 'PHASING', ribbonId: 'bim.phasing', labelKey: 'bim.item.phasing' },
  { command: 'CURTAINBYFACE', ribbonId: 'bim.curtain_by_face', labelKey: 'bim.item.curtain_by_face' },
  { command: 'SHORTEN', ribbonId: 'bim.shorten', labelKey: 'bim.item.shorten' },
  { command: 'MITER', ribbonId: 'bim.miter', labelKey: 'bim.item.miter' },
];

const LIVE_COMMANDS = new Set(['SHORTEN', 'MITER']);

function allItems() {
  return BIM_RIBBON_TABS.flatMap(tab => tab.panels.flatMap(panel => [...panel.items]));
}

test('round-7 commands are host-admitted, catalogued, BIM-owned and ribbon-live', () => {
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
    assert.ok(ARCHITECTURE_ARGUMENT_COMMANDS[row.command], `${row.command} grammar`);
    const item = ribbon.find(entry => entry.id === row.ribbonId);
    assert.ok(item, `${row.ribbonId} ribbon row`);
    assert.equal(item.labelKey, row.labelKey, `${row.ribbonId} label`);
    assert.equal(item.pendingKey, undefined, `${row.ribbonId} live`);
    if (LIVE_COMMANDS.has(row.command)) {
      assert.equal(item.command, row.command, `${row.ribbonId} command`);
    }
  }
});

test('the phasing row opens the live phasing panel and the tray carries it', () => {
  const row = allItems().find(entry => entry.id === 'bim.phasing');
  assert.ok(row, 'bim.phasing ribbon row');
  assert.equal(row.action, SHELL_ACTIONS.phasing);
  assert.equal(row.command, undefined);
  assert.equal(row.pendingKey, undefined);
  const panel = BIM_TRAY.find(entry => entry.id === 'bim.phasing');
  assert.ok(panel, 'bim.phasing tray panel');
  assert.equal(panel.kind, 'bimPhasing');
  assert.equal(panel.titleKey, 'bim.item.phasing');
  assert.equal(panel.pendingKey, undefined);
  resetDomainStore();
  PANEL_ACTIONS.phasing();
  assert.equal(domainStoreSnapshot().focusedPanel, 'bim.phasing');
  assert.equal(domainStoreSnapshot().trayHidden, false);
  resetDomainStore();
});

test('the curtain-by-face row opens the live curtain-by-face panel and the tray carries it', () => {
  const row = allItems().find(entry => entry.id === 'bim.curtain_by_face');
  assert.ok(row, 'bim.curtain_by_face ribbon row');
  assert.equal(row.labelKey, 'bim.item.curtain_by_face');
  assert.equal(row.icon, 'bimCurtainByFace');
  assert.equal(row.action, SHELL_ACTIONS.curtainByFace);
  assert.equal(row.command, undefined, 'the row opens a panel, not the bare command');
  assert.equal(row.pendingKey, undefined, 'the row is live');
  const panel = BIM_TRAY.find(entry => entry.id === 'bim.curtainbyface');
  assert.ok(panel, 'bim.curtainbyface tray panel');
  assert.equal(panel.kind, 'bimCurtainByFace');
  assert.equal(panel.titleKey, 'bim.curtainbyface.title');
  assert.equal(panel.pendingKey, undefined);
  resetDomainStore();
  PANEL_ACTIONS.curtainByFace();
  assert.equal(domainStoreSnapshot().focusedPanel, 'bim.curtainbyface');
  assert.equal(domainStoreSnapshot().trayHidden, false);
  resetDomainStore();
});

test('round-7 rows are absent from the pending-tool fixture and translated', async () => {
  const fixture = JSON.parse(
    await readFile(new URL('./fixtures/revit-2024-bim.json', import.meta.url), 'utf8'),
  ) as { pendingTools: string[]; tray: string[] };
  for (const row of ROWS) {
    assert.equal(fixture.pendingTools.includes(row.ribbonId), false, `${row.ribbonId} not pending`);
  }
  assert.ok(fixture.tray.includes('bim.phasing'), 'bim.phasing in tray fixture');
  assert.ok(fixture.tray.includes('bim.curtainbyface'), 'bim.curtainbyface in tray fixture');
  for (const locale of ['zh-CN', 'en']) {
    const catalog = await readCatalog(locale);
    for (const row of ROWS) assert.ok(catalog[row.labelKey], `${locale} ${row.labelKey}`);
    for (const key of [
      'bim.phasing.hint',
      'bim.phasing.name',
      'bim.phasing.apply',
      'bim.phasing.invalid',
    ]) {
      assert.equal(typeof catalog[key], 'string', `${locale} ${key}`);
      assert.ok(catalog[key].length > 0, `${locale} ${key}`);
    }
  }
});

test('the typed phasing line forwards the phase name with its typed spelling', () => {
  assert.equal(
    commandTextForHost(splitCommandText('PHASING Existing'), 'PHASING Existing'),
    'PHASING Existing',
  );
  assert.equal(
    commandTextForHost(splitCommandText('phasing New Construction'), 'phasing New Construction'),
    'PHASING New Construction',
  );
  assert.equal(
    commandTextForHost(splitCommandText('PHASING   As-Built'), 'PHASING   As-Built'),
    'PHASING   As-Built',
  );
});
