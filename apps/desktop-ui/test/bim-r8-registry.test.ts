// Round-8 BIM registry contracts: the area color scheme (`COLORSCHEME`),
// steel/structural connections (`CONNECTION`/`MODIFYCONNECTION`/
// `STRUCTURALCONNECTION`), steel automation (`STEELAUTOMATION`), the steel end
// cuts (`CORNERCUT`/`COPE`), copy/monitor (`COPYMONITOR`) and the read-only
// coordination review (`COORDINATIONREVIEW`) are owned by BIM, present in the
// display catalog and the host vocabulary mirror, wired on the ribbon as live
// rows, absent from the pending-tool fixture, mirrored by the AI-agent plugin,
// translated in both catalogs, and covered by the local grammar table. The
// color-scheme ribbon row opens the color-scheme tray panel instead of firing a
// bare `COLORSCHEME`.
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
  readonly action?: string;
}

const ROWS: readonly RegistryRow[] = [
  { command: 'COLORSCHEME', ribbonId: 'bim.color_scheme', labelKey: 'bim.item.color_scheme', action: 'colorScheme' },
  { command: 'CONNECTION', ribbonId: 'bim.connection', labelKey: 'bim.item.connection' },
  { command: 'MODIFYCONNECTION', ribbonId: 'bim.modify_connection', labelKey: 'bim.item.modify_connection' },
  { command: 'STRUCTURALCONNECTION', ribbonId: 'bim.structural_connection', labelKey: 'bim.item.structural_connection' },
  { command: 'STEELAUTOMATION', ribbonId: 'bim.steel_automation', labelKey: 'bim.item.steel_automation' },
  { command: 'CORNERCUT', ribbonId: 'bim.corner_cut', labelKey: 'bim.item.corner_cut' },
  { command: 'COPE', ribbonId: 'bim.cope', labelKey: 'bim.item.cope' },
  { command: 'COPYMONITOR', ribbonId: 'bim.copy_monitor', labelKey: 'bim.item.copy_monitor' },
  { command: 'COORDINATIONREVIEW', ribbonId: 'bim.coordination_review', labelKey: 'bim.item.coordination_review' },
];

// Round 9 registered the last seven pending tools (the four link rows and
// worksets/sync/reload latest), so the fixture's pending set is empty.
const REMAINING_PENDING: string[] = [];

const COLOR_SCHEME_KEYS = [
  'bim.colorscheme.hint',
  'bim.colorscheme.label',
  'bim.colorscheme.min',
  'bim.colorscheme.max',
  'bim.colorscheme.color',
  'bim.colorscheme.apply',
  'bim.colorscheme.invalid',
] as const;

function allItems() {
  return BIM_RIBBON_TABS.flatMap(tab => tab.panels.flatMap(panel => [...panel.items]));
}

test('round-8 commands are host-admitted, catalogued, BIM-owned and ribbon-live', () => {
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
    if (row.action !== undefined) {
      assert.equal(item.action, SHELL_ACTIONS[row.action], `${row.ribbonId} action`);
      assert.equal(item.command, undefined, `${row.ribbonId} action, not the bare command`);
    } else {
      assert.equal(item.command, row.command, `${row.ribbonId} command`);
    }
  }
});

test('the color scheme row opens the live color-scheme panel and the tray carries it', () => {
  const row = allItems().find(entry => entry.id === 'bim.color_scheme');
  assert.ok(row, 'bim.color_scheme ribbon row');
  assert.equal(row.action, SHELL_ACTIONS.colorScheme);
  assert.equal(row.command, undefined);
  assert.equal(row.pendingKey, undefined);
  const panel = BIM_TRAY.find(entry => entry.id === 'bim.color_scheme');
  assert.ok(panel, 'bim.color_scheme tray panel');
  assert.equal(panel.kind, 'bimColorScheme');
  assert.equal(panel.titleKey, 'bim.item.color_scheme');
  assert.equal(panel.pendingKey, undefined);
  resetDomainStore();
  PANEL_ACTIONS.colorScheme();
  assert.equal(domainStoreSnapshot().focusedPanel, 'bim.color_scheme');
  assert.equal(domainStoreSnapshot().trayHidden, false);
  resetDomainStore();
});

test('round-8 rows are absent from the pending-tool fixture and translated', async () => {
  const fixture = JSON.parse(
    await readFile(new URL('./fixtures/revit-2024-bim.json', import.meta.url), 'utf8'),
  ) as { pendingTools: string[]; tray: string[] };
  assert.deepEqual([...fixture.pendingTools].sort(), [...REMAINING_PENDING].sort());
  assert.equal(fixture.pendingTools.length, 0);
  for (const row of ROWS) {
    assert.equal(fixture.pendingTools.includes(row.ribbonId), false, `${row.ribbonId} not pending`);
  }
  assert.ok(fixture.tray.includes('bim.color_scheme'), 'bim.color_scheme in tray fixture');
  for (const locale of ['zh-CN', 'en']) {
    const catalog = await readCatalog(locale);
    for (const row of ROWS) assert.ok(catalog[row.labelKey], `${locale} ${row.labelKey}`);
    for (const key of COLOR_SCHEME_KEYS) {
      assert.equal(typeof catalog[key], 'string', `${locale} ${key}`);
      assert.ok(catalog[key].length > 0, `${locale} ${key}`);
    }
  }
});

test('the typed round-8 lines forward their content tails with the typed spelling', () => {
  assert.equal(
    commandTextForHost(
      splitCommandText('COLORSCHEME Small Room 0 10 #3c6e9a'),
      'COLORSCHEME Small Room 0 10 #3c6e9a',
    ),
    'COLORSCHEME Small Room 0 10 #3c6e9a',
  );
  assert.equal(
    commandTextForHost(
      splitCommandText('colorscheme Small Room 0 10 #3c6e9a'),
      'colorscheme Small Room 0 10 #3c6e9a',
    ),
    'COLORSCHEME Small Room 0 10 #3c6e9a',
  );
  assert.equal(
    commandTextForHost(
      splitCommandText('connection End Plate 0.2 0.4 0.05 Base Plate'),
      'connection End Plate 0.2 0.4 0.05 Base Plate',
    ),
    'CONNECTION End Plate 0.2 0.4 0.05 Base Plate',
  );
  assert.equal(
    commandTextForHost(
      splitCommandText('structuralconnection Moment Frame 1'),
      'structuralconnection Moment Frame 1',
    ),
    'STRUCTURALCONNECTION Moment Frame 1',
  );
  for (const typed of [
    'CORNERCUT END 0.1',
    'COPE START 0.1 0.5',
    'MODIFYCONNECTION 0.3 0.6 0.04',
    'STEELAUTOMATION 0.6 0.3 0.05 0.001',
    'COPYMONITOR 1 -2 0.5',
  ]) {
    assert.equal(commandTextForHost(splitCommandText(typed), typed), typed, typed);
  }
  assert.equal(
    commandTextForHost(splitCommandText('coordinationreview'), 'coordinationreview'),
    'COORDINATIONREVIEW',
  );
});
