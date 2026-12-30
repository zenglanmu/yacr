// Round-9 BIM registry contracts: the four link-model commands
// (`LINKIFC`/`LINKIFCMODEL`/`LINKREVIT`/`LINKREVITMODEL`) and the three
// worksharing commands (`WORKSETS`/`SYNC`/`RELOADLATEST`) are host-admitted,
// catalogued, BIM-owned, wired on the ribbon and tray, translated in both
// catalogs and covered by the local argument grammar. The four link rows open
// the link-model panel; the worksets row opens the worksets panel while sync
// and reload latest dispatch their bare commands. The fixture has no pending
// BIM tool left.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { HOST_NAMES, readCatalog } from './helpers.ts';
import { admitCommandText, setCommandCatalog } from '../src/commands/commands.ts';
import { ARGUMENT_COMMANDS } from '../src/commands/gating.ts';
import { COMMAND_CATALOG } from '../src/commands/catalog.ts';
import { commandAllowedInDomain, commandOwnerDomains } from '../src/commands/command-domains.ts';
import { ARCHITECTURE_ARGUMENT_COMMANDS } from '../src/commands/argument-architecture-grammar.ts';
import { isSupportedCommand } from '../src/commands/command-support.ts';
import { commandTextForHost, splitCommandText } from '../src/commands/command-text.ts';
import { BIM_RIBBON_TABS } from '../src/domains/bim/ribbon.ts';
import { BIM_TRAY } from '../src/domains/bim/tray.ts';
import { SHELL_ACTIONS } from '../src/ribbon/actions.ts';
import { PANEL_ACTIONS } from '../src/chrome/panel-actions.ts';
import { domainStoreSnapshot, resetDomainStore } from '../src/domains/store.ts';
import { AGENT_DOMAIN_COMMANDS } from '../../../plugins/ai-agent/src/domains/command-ownership.ts';

setCommandCatalog(HOST_NAMES);

const loaded = {
  documentLabel: 'fixture.ymodel',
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
};

interface RegistryRow {
  readonly command: string;
  readonly ribbonId: string;
  readonly labelKey: string;
  readonly icon: string;
  readonly ribbonIcon?: string;
  readonly action?: string;
  readonly architectureGrammar?: boolean;
}

// The command catalog keeps the shared line glyphs; the BIM ribbon rows carry
// their own colored glyph where one exists, so `ribbonIcon` overrides `icon`
// for the ribbon assertion only.
const ROWS: readonly RegistryRow[] = [
  { command: 'LINKIFC', ribbonId: 'bim.link_ifc', labelKey: 'bim.item.link_ifc', icon: 'bim', ribbonIcon: 'bimLinkIfc', action: 'linkModel' },
  { command: 'LINKIFCMODEL', ribbonId: 'bim.link_ifc_model', labelKey: 'bim.item.link_ifc_model', icon: 'bim', ribbonIcon: 'bimLinkIfcModel', action: 'linkModel' },
  { command: 'LINKREVIT', ribbonId: 'bim.link_revit', labelKey: 'bim.item.link_revit', icon: 'reference', ribbonIcon: 'bimLinkRevit', action: 'linkModel' },
  { command: 'LINKREVITMODEL', ribbonId: 'bim.link_revit_model', labelKey: 'bim.item.link_revit_model', icon: 'reference', ribbonIcon: 'bimLinkRevitModel', action: 'linkModel' },
  { command: 'WORKSETS', ribbonId: 'bim.worksets', labelKey: 'bim.item.worksets', icon: 'layers', ribbonIcon: 'bimWorksets', action: 'worksets', architectureGrammar: true },
  { command: 'SYNC', ribbonId: 'bim.sync', labelKey: 'bim.item.sync', icon: 'refresh', ribbonIcon: 'bimSync', architectureGrammar: true },
  { command: 'RELOADLATEST', ribbonId: 'bim.reload_latest', labelKey: 'bim.item.reload_latest', icon: 'open', ribbonIcon: 'bimReloadLatest', architectureGrammar: true },
];

const NEW_KEYS = [
  'bim.link.hint',
  'bim.link.path',
  'bim.link.ifc',
  'bim.link.rvt',
  'bim.link.invalid',
  'bim.link.title',
  'bim.worksets.hint',
  'bim.worksets.name',
  'bim.worksets.assign',
  'bim.worksets.apply',
  'bim.worksets.sync',
  'bim.worksets.reload',
  'bim.worksets.invalid',
] as const;

function allItems() {
  return BIM_RIBBON_TABS.flatMap(tab => tab.panels.flatMap(panel => [...panel.items]));
}

test('round-9 commands are host-admitted, catalogued, BIM-owned and ribbon-live', () => {
  const ribbon = allItems();
  for (const row of ROWS) {
    assert.ok(HOST_NAMES.includes(row.command), `${row.command} in the host mirror`);
    assert.equal(isSupportedCommand(row.command), true, `${row.command} admitted`);
    assert.deepEqual(
      { ...COMMAND_CATALOG.find(entry => entry.id === row.command) },
      { id: row.command, labelKey: row.labelKey, icon: row.icon, group: 'draw' },
      `${row.command} catalog row`,
    );
    assert.equal(
      COMMAND_CATALOG.filter(entry => entry.id === row.command).length,
      1,
      `${row.command} appears exactly once`,
    );
    assert.deepEqual(commandOwnerDomains(row.command), ['bim'], `${row.command} BIM-owned`);
    assert.equal(commandAllowedInDomain(row.command, 'bim'), true, `${row.command} allowed in bim`);
    for (const other of ['cad2d', 'concept', 'mechanical']) {
      assert.equal(commandAllowedInDomain(row.command, other), false, `${row.command} not ${other}`);
    }
    assert.ok(AGENT_DOMAIN_COMMANDS.bim.has(row.command), `${row.command} plugin mirror`);
    assert.ok(ARGUMENT_COMMANDS[row.command], `${row.command} in ARGUMENT_COMMANDS`);
    if (row.architectureGrammar) {
      assert.ok(ARCHITECTURE_ARGUMENT_COMMANDS[row.command], `${row.command} architecture grammar`);
    }
    const item = ribbon.find(entry => entry.id === row.ribbonId);
    assert.ok(item, `${row.ribbonId} ribbon row`);
    assert.equal(item.labelKey, row.labelKey, `${row.ribbonId} label`);
    assert.equal(item.icon, row.ribbonIcon ?? row.icon, `${row.ribbonId} icon`);
    assert.equal(item.pendingKey, undefined, `${row.ribbonId} live`);
    if (row.action !== undefined) {
      assert.equal(item.action, SHELL_ACTIONS[row.action], `${row.ribbonId} action`);
      assert.equal(item.command, undefined, `${row.ribbonId} action, not the bare command`);
    } else {
      assert.equal(item.command, row.command, `${row.ribbonId} command`);
      assert.equal(item.action, undefined, `${row.ribbonId} bare command, not an action`);
    }
  }
});

test('the link and worksets rows open their tray panels and the panels are registered', () => {
  const link = BIM_TRAY.find(panel => panel.id === 'bim.link');
  assert.ok(link, 'bim.link tray panel');
  assert.equal(link.kind, 'bimLink');
  assert.equal(link.titleKey, 'bim.link.title');
  const worksets = BIM_TRAY.find(panel => panel.id === 'bim.worksets');
  assert.ok(worksets, 'bim.worksets tray panel');
  assert.equal(worksets.kind, 'bimWorksets');
  assert.equal(worksets.titleKey, 'bim.item.worksets');

  for (const action of ['linkModel', 'worksets'] as const) {
    resetDomainStore();
    assert.equal(typeof PANEL_ACTIONS[action], 'function', `${action} panel action`);
    PANEL_ACTIONS[action]();
    assert.equal(domainStoreSnapshot().focusedPanel, action === 'linkModel' ? 'bim.link' : 'bim.worksets');
    assert.equal(domainStoreSnapshot().trayHidden, false);
    resetDomainStore();
  }
});

test('the fixture has no pending BIM tool left and carries both new tray panels', async () => {
  const fixture = JSON.parse(
    await readFile(new URL('./fixtures/revit-2024-bim.json', import.meta.url), 'utf8'),
  ) as { pendingTools: string[]; tray: string[] };
  assert.deepEqual(fixture.pendingTools, []);
  assert.equal(fixture.tray.includes('bim.link'), true, 'bim.link in tray fixture');
  assert.equal(fixture.tray.includes('bim.worksets'), true, 'bim.worksets in tray fixture');
  assert.deepEqual(fixture.tray, BIM_TRAY.map(panel => panel.id));
  const pending = [...new Set(allItems()
    .filter(item => typeof item.pendingKey === 'string')
    .map(item => item.id))].sort();
  assert.deepEqual(pending, []);
});

test('the thirteen new keys are translated in both catalogs and the product names are gone', async () => {
  for (const locale of ['zh-CN', 'en']) {
    const catalog = await readCatalog(locale);
    for (const key of NEW_KEYS) {
      assert.equal(typeof catalog[key], 'string', `${locale} ${key}`);
      assert.ok(catalog[key].length > 0, `${locale} ${key}`);
    }
  }
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  assert.equal(zh['bim.link.title'], '链接模型');
  assert.equal(en['bim.link.title'], 'Link Model');
  // The link command labels, the connector name and the open notice use the
  // format token instead of a product name.
  for (const key of ['bim.item.link_revit', 'bim.item.link_revit_model', 'connector.rvt.name', 'open.notice.detail.rvt']) {
    assert.doesNotMatch(zh[key], /Revit/i, `zh-CN ${key}`);
    assert.doesNotMatch(en[key], /Revit/i, `en ${key}`);
  }
});

test('the WORKSETS grammar accepts a spaced name and an optional trailing ASSIGN', () => {
  const parse = ARGUMENT_COMMANDS['WORKSETS'].parse;
  for (const ok of [
    'Architecture',
    'Team A',
    '  Team A  ',
    'Structural Team ASSIGN',
    'Structural Team assign',
    'a ASSIGN',
    'mep',
  ]) {
    assert.equal(parse(ok), true, JSON.stringify(ok));
  }
  for (const bad of ['', '   ', 'ASSIGN', 'assign', '\t']) {
    assert.equal(parse(bad), false, JSON.stringify(bad));
  }
  const sync = ARGUMENT_COMMANDS['SYNC'].parse;
  const reload = ARGUMENT_COMMANDS['RELOADLATEST'].parse;
  for (const parseEmpty of [sync, reload]) {
    assert.equal(parseEmpty(''), true);
    assert.equal(parseEmpty('   '), true);
    for (const bad of ['extra', '1', 'NOW']) {
      assert.equal(parseEmpty(bad), false, JSON.stringify(bad));
    }
  }
});

test('a worksharing line is admitted in the BIM domain and preserves the workset name', () => {
  for (const typed of ['WORKSETS Team A', 'WORKSETS Team A ASSIGN', 'SYNC', 'RELOADLATEST']) {
    const admission = admitCommandText(typed, { status: loaded, domain: 'bim' });
    assert.equal(admission.kind, 'admitted', typed);
    assert.equal(admission.reasonKey, null, typed);
    assert.equal(admission.command, typed, typed);
    for (const other of ['cad2d', 'concept', 'mechanical']) {
      const refusal = admitCommandText(typed, { status: loaded, domain: other });
      assert.equal(refusal.kind, 'unsupported', `${typed} ${other}`);
      assert.equal(refusal.reasonKey, 'command.domain', `${typed} ${other}`);
    }
  }
  const typed = 'WORKSETS Team A ASSIGN';
  const lower = 'worksets Team A ASSIGN';
  assert.equal(
    commandTextForHost(splitCommandText(lower), lower),
    typed,
    'the selector is uppercased but the workset name keeps its typed case',
  );
  // A malformed trailing ASSIGN is refused locally before any host call.
  const bad = admitCommandText('WORKSETS ASSIGN', { status: loaded, domain: 'bim' });
  assert.notEqual(bad.kind, 'admitted', 'WORKSETS ASSIGN has no name');
});
