// Round-21 BIM registry contracts: `SCHEDULEREFRESH` is host-admitted,
// catalogued, BIM-owned, covered by the local argument grammar and preserves
// the typed case/spaces of the schedule name. The placement-tables and
// annotation-tools panels reference the four new keys, and the BIM tray and
// ribbon expose the shared sheet and title-field panels.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { HOST_NAMES, readCatalog, readModule } from './helpers.ts';
import { admitCommandText, filterCommandSuggestions, setCommandCatalog } from '../src/commands/commands.ts';
import { ARGUMENT_COMMANDS } from '../src/commands/gating.ts';
import { COMMAND_CATALOG } from '../src/commands/catalog.ts';
import { commandAllowedInDomain, commandOwnerDomains } from '../src/commands/command-domains.ts';
import { ARCHITECTURE_ARGUMENT_COMMANDS } from '../src/commands/argument-architecture-grammar.ts';
import { isSupportedCommand } from '../src/commands/command-support.ts';
import { commandTextForHost, splitCommandText } from '../src/commands/command-text.ts';
import { BIM_RIBBON_TABS } from '../src/domains/bim/ribbon.ts';
import { BIM_TRAY } from '../src/domains/bim/tray.ts';
import { SHELL_ACTIONS } from '../src/ribbon/actions.ts';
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

const ROW = {
  command: 'SCHEDULEREFRESH',
  labelKey: 'bim.placement.tables.refresh',
  icon: 'bimSchedule',
} as const;

const NEW_KEYS = {
  'bim.placement.tables.refresh_name': { zh: '明细表名称', en: 'Schedule name' },
  'bim.placement.tables.refresh': { zh: '刷新明细表', en: 'Refresh Schedule' },
  'bim.placement.tables.refresh_invalid': {
    zh: '请输入有效的明细表名称。',
    en: 'Enter a valid schedule name.',
  },
  'bim.annotationtools.name': { zh: '名称', en: 'Name' },
} as const;

const ACCEPTED = [
  'Level 1',
  '  Level 1  ',
  'Schedule 1',
  'Wall   Schedule',
  'mySchedule',
  'Room Summary & Counts',
  'N'.repeat(64),
  '明细表 1',
] as const;

const REFUSED = [
  '',
  '   ',
  'A\u0007B',
  'A\u007fB',
  'N'.repeat(65),
] as const;

function parse(argument: string): boolean {
  const spec = ARCHITECTURE_ARGUMENT_COMMANDS.SCHEDULEREFRESH;
  assert.ok(spec, 'SCHEDULEREFRESH is registered in the architecture grammar');
  return spec.parse(argument);
}

test('the round-21 command is host-admitted, catalogued, BIM-owned and in the argument tables', () => {
  assert.ok(HOST_NAMES.includes(ROW.command), `${ROW.command} in the host mirror`);
  assert.equal(isSupportedCommand(ROW.command), true, `${ROW.command} admitted`);
  assert.equal(
    COMMAND_CATALOG.filter(entry => entry.id === ROW.command).length,
    1,
    `${ROW.command} appears exactly once`,
  );
  assert.deepEqual(
    { ...COMMAND_CATALOG.find(entry => entry.id === ROW.command) },
    { id: ROW.command, labelKey: ROW.labelKey, icon: ROW.icon, group: 'draw' },
    `${ROW.command} catalog row`,
  );
  assert.deepEqual(commandOwnerDomains(ROW.command), ['bim'], `${ROW.command} BIM-owned`);
  assert.equal(commandAllowedInDomain(ROW.command, 'bim'), true, `${ROW.command} allowed in bim`);
  for (const other of ['cad2d', 'concept', 'mechanical']) {
    assert.equal(commandAllowedInDomain(ROW.command, other), false, `${ROW.command} not ${other}`);
  }
  assert.ok(AGENT_DOMAIN_COMMANDS.bim.has(ROW.command), `${ROW.command} plugin mirror`);
  assert.ok(ARGUMENT_COMMANDS[ROW.command], `${ROW.command} in ARGUMENT_COMMANDS`);
  assert.equal(ARGUMENT_COMMANDS[ROW.command].requiresArgument, true, `${ROW.command} requires an argument`);
  assert.ok(ARCHITECTURE_ARGUMENT_COMMANDS[ROW.command], `${ROW.command} architecture grammar`);
  assert.equal(Object.keys(ARGUMENT_COMMANDS).length, 430, 'the argument table now has 430 entries');
  assert.equal(Object.keys(ARGUMENT_COMMANDS).at(-9), 'PROJECTINFO');
  assert.equal(Object.keys(ARGUMENT_COMMANDS).at(-8), 'ASSEMBLY');
  assert.equal(Object.keys(ARGUMENT_COMMANDS).at(-11), 'LEGENDREFRESH');
  assert.equal(Object.keys(ARGUMENT_COMMANDS).at(-10), 'FAMILYTYPE');
  assert.equal(Object.keys(ARGUMENT_COMMANDS).at(-12), 'SCHEDULEREFRESH');
  assert.equal(Object.keys(ARGUMENT_COMMANDS).at(-13), 'SPACETAG');
});

test('round-21 typed lines are admitted in the BIM domain only', () => {
  for (const typed of [
    'SCHEDULEREFRESH Schedule 1',
    'schedulerefresh Level 1',
    'SCHEDULEREFRESH Wall   Schedule',
    `SCHEDULEREFRESH ${'N'.repeat(64)}`,
  ]) {
    const admission = admitCommandText(typed, { status: loaded, domain: 'bim' });
    assert.equal(admission.kind, 'admitted', typed);
    assert.equal(admission.reasonKey, null, typed);
    for (const other of ['cad2d', 'concept', 'mechanical']) {
      const refusal = admitCommandText(typed, { status: loaded, domain: other });
      assert.equal(refusal.kind, 'unsupported', `${typed} ${other}`);
      assert.equal(refusal.reasonKey, 'command.domain', `${typed} ${other}`);
    }
  }
  for (const bad of [
    'SCHEDULEREFRESH',
    'SCHEDULEREFRESH   ',
    'SCHEDULEREFRESH A\u0007B',
    'SCHEDULEREFRESH A\u007fB',
    `SCHEDULEREFRESH ${'N'.repeat(65)}`,
  ]) {
    const refusal = admitCommandText(bad, { status: loaded, domain: 'bim' });
    assert.equal(refusal.kind, 'unsupported', bad);
    assert.equal(refusal.reasonKey, 'command.unsupported', bad);
  }
});

test('the round-21 grammar matches the host name shape', () => {
  for (const argument of ACCEPTED) {
    assert.equal(parse(argument), true, JSON.stringify(argument));
  }
  for (const argument of REFUSED) {
    assert.equal(parse(argument), false, JSON.stringify(argument));
  }
});

test('SCHEDULEREFRESH keeps the typed case and spaces of the schedule name', () => {
  for (const [typed, expected] of [
    ['schedulerefresh Level 1', 'SCHEDULEREFRESH Level 1'],
    ['SCHEDULEREFRESH Schedule 1', 'SCHEDULEREFRESH Schedule 1'],
    ['schedulerefresh mySchedule', 'SCHEDULEREFRESH mySchedule'],
    ['SCHEDULEREFRESH Wall   Schedule', 'SCHEDULEREFRESH Wall   Schedule'],
  ]) {
    assert.equal(commandTextForHost(splitCommandText(typed), typed), expected, typed);
  }
});

test('SCHEDULEREFRESH is suggested by prefix and marked supported', () => {
  for (const query of ['SCHEDULEREFRESH', 'SCHEDUL', 'SCH']) {
    const rows = filterCommandSuggestions(query, { limit: 64 });
    const row = rows.find(suggestion => suggestion.id === 'SCHEDULEREFRESH');
    assert.ok(row, `SCHEDULEREFRESH is suggested for ${query}`);
    assert.equal(row.supported, true, `SCHEDULEREFRESH is supported for ${query}`);
  }
});

test('the four round-21 keys exist in both catalogs with the exact contracted copy', async () => {
  assert.equal(Object.keys(NEW_KEYS).length, 4, 'the round adds exactly four new keys');
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  assert.equal(Object.keys(zh).length, 11526, 'zh-CN key count');
  assert.equal(Object.keys(en).length, 11526, 'en key count');
  assert.deepEqual(Object.keys(zh).sort(), Object.keys(en).sort(), 'catalogs stay in step');
  const product = /revit|autocad|autodesk|solidworks|sketchup|archicad|yacr/i;
  const dev = /尚未实现|未实现|未建模|未接线|宿主|本构建|本宿主|本版本|待定|占位|\bpending\b|not implemented|not modeled|not modelled|not wired|\bhost\b|\bADR\b|this build|this host|placeholder/i;
  for (const [key, copy] of Object.entries(NEW_KEYS)) {
    assert.equal(zh[key], copy.zh, `zh-CN ${key}`);
    assert.equal(en[key], copy.en, `en ${key}`);
    assert.doesNotMatch(copy.zh, product, `zh-CN ${key} names no product`);
    assert.doesNotMatch(copy.en, product, `en ${key} names no product`);
    assert.doesNotMatch(copy.zh, dev, `zh-CN ${key} uses no development wording`);
    assert.doesNotMatch(copy.en, dev, `en ${key} uses no development wording`);
  }
});

test('the placement-tables and annotation-tools panels reference keys that all exist', async () => {
  const files = [
    'domains/bim/BimPlacementTables.tsx',
    'domains/bim/placement-tables-model.ts',
    'domains/bim/BimAnnotationTools.tsx',
    'domains/bim/annotation-tools-model.ts',
  ];
  const referenced = new Set<string>();
  for (const file of files) {
    const source = await readModule(file);
    for (const match of source.matchAll(/bim\.(?:placement\.tables|annotationtools)\.[a-z0-9_]+/g)) {
      referenced.add(match[0]);
    }
  }
  for (const key of Object.keys(NEW_KEYS)) {
    assert.ok(referenced.has(key), `${key} is referenced by the panels`);
  }
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  for (const key of referenced) {
    assert.equal(typeof zh[key], 'string', `zh-CN ${key}`);
    assert.equal(typeof en[key], 'string', `en ${key}`);
    assert.ok(zh[key].trim().length > 0, `zh-CN ${key} is not empty`);
    assert.ok(en[key].trim().length > 0, `en ${key} is not empty`);
    assert.doesNotMatch(zh[key], /revit|autocad|autodesk|solidworks|sketchup|archicad|yacr/i, `zh-CN ${key}`);
    assert.doesNotMatch(en[key], /revit|autocad|autodesk|solidworks|sketchup|archicad|yacr/i, `en ${key}`);
  }
});

test('the BIM tray and ribbon expose the shared sheet and title-field panels', async () => {
  const expected = await fixture();
  const trayPanels = [
    ['bim.sheets', 'drawingSheets', 'drawing.panel.sheets'],
    ['bim.title_fields', 'drawingFields', 'drawing.panel.fields'],
  ] as const;
  for (const [id, kind, titleKey] of trayPanels) {
    const matches = BIM_TRAY.filter(panel => panel.id === id);
    assert.equal(matches.length, 1, `${id} appears once in BIM_TRAY`);
    const panel = matches[0];
    assert.equal(panel.kind, kind, `${id} kind`);
    assert.equal(panel.titleKey, titleKey, `${id} titleKey`);
    assert.equal(panel.pendingKey, undefined, `${id} is live`);
  }
  assert.deepEqual(expected.tray, BIM_TRAY.map(panel => panel.id), 'fixture tray follows BIM_TRAY');
  assert.deepEqual(expected.pendingTools, [], 'fixture pendingTools stays empty');
  assert.ok(BIM_TRAY.some(panel => panel.id === 'bim.sheets'), 'bim.sheets in tray');
  assert.ok(BIM_TRAY.some(panel => panel.id === 'bim.title_fields'), 'bim.title_fields in tray');

  const manage = BIM_RIBBON_TABS.find(tab => tab.id === 'bim.manage');
  const settings = manage?.panels.find(panel => panel.id === 'bim.project_settings');
  assert.ok(settings, 'bim.manage > bim.project_settings exists');
  const ribbonRows = [
    ['bim.sheets', 'drawing.panel.sheets', 'bimViewports', SHELL_ACTIONS.sheets],
    ['bim.title_fields', 'drawing.panel.fields', 'bimBlockList', SHELL_ACTIONS.titleFields],
  ] as const;
  for (const [id, labelKey, icon, action] of ribbonRows) {
    const matches = settings.items.filter(item => item.id === id);
    assert.equal(matches.length, 1, `${id} appears once in Project Settings`);
    const row = matches[0];
    assert.equal(row.labelKey, labelKey, `${id} labelKey`);
    assert.equal(row.icon, icon, `${id} icon`);
    assert.equal(row.action, action, `${id} action`);
    assert.equal(row.command, undefined, `${id} opens a panel`);
    assert.equal(row.pendingKey, undefined, `${id} is live`);
    assert.equal(
      BIM_RIBBON_TABS.flatMap(tab => tab.panels)
        .flatMap(panel => panel.items)
        .filter(item => item.id === id).length,
      1,
      `${id} ribbon row appears once`,
    );
  }
  assert.equal(SHELL_ACTIONS.sheets, 'sheets');
  assert.equal(SHELL_ACTIONS.titleFields, 'titleFields');
  const pending = [...new Set(
    BIM_RIBBON_TABS.flatMap(tab => tab.panels)
      .flatMap(panel => panel.items)
      .filter(item => typeof item.pendingKey === 'string')
      .map(item => item.id),
  )].sort();
  assert.deepEqual(pending, [], 'no BIM ribbon row is pending');
});

async function fixture(): Promise<{ tray: string[]; pendingTools: string[] }> {
  return JSON.parse(
    await readFile(new URL('./fixtures/revit-2024-bim.json', import.meta.url), 'utf8'),
  );
}
