// Round-20 BIM registry contracts: `AREATAG` and `SPACETAG` are host-admitted,
// catalogued, BIM-owned, covered by the local argument grammar and preserve
// the typed case/spaces of the annotation name. The datum-and-scope panel is
// wired to the tray, ribbon, shell actions and fixture, and every new key is
// translated in both catalogs.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { HOST_NAMES, readCatalog, readModule } from './helpers.ts';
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

const ROWS = [
  { command: 'AREATAG', labelKey: 'bim.item.area_tag', icon: 'bimArea' },
  { command: 'SPACETAG', labelKey: 'bim.item.space_tag', icon: 'bimSpace' },
] as const;

const NEW_KEYS = {
  'bim.datumtools.title': { zh: '基准与范围', en: 'Datums and Scope' },
  'bim.datumtools.hint': {
    zh: '设置项目基点、测量点、范围框、剖面框，或将范围框应用为视图裁剪。',
    en: 'Set the project base point, survey point, scope box, section box, or crop a view to a scope box.',
  },
  'bim.datumtools.name': { zh: '范围框名称（可选）', en: 'Scope box name (optional)' },
  'bim.datumtools.crop_name': {
    zh: '要裁剪到的范围框名称',
    en: 'Scope box name for crop',
  },
  'bim.datumtools.z1': { zh: '起点 Z', en: 'Start Z' },
  'bim.datumtools.z2': { zh: '终点 Z', en: 'End Z' },
  'bim.datumtools.invalid': {
    zh: '请输入有效的数值与名称。',
    en: 'Enter valid numbers and names.',
  },
  'bim.dock.properties.type_value_invalid': {
    zh: '请输入有效的参数值。',
    en: 'Enter a valid parameter value.',
  },
  'bim.item.area_tag': { zh: '面积标记', en: 'Area Tag' },
  'bim.item.space_tag': { zh: '空间标记', en: 'Space Tag' },
} as const;

const ACCEPTED = [
  '1 2 Kitchen',
  '-1.5 +2.25 Open Office',
  '0 0 Kitchen & Dining',
  '1000000 -1000000 Aa-9_2 Zone',
  '1 2 A   B',
  `1 2 ${'N'.repeat(64)}`,
] as const;

const REFUSED = [
  '',
  '   ',
  '1',
  '1 2',
  'x 2 Kitchen',
  '1 y Kitchen',
  '1.2.3 2 Kitchen',
  '1e3 2 Kitchen',
  '.5 2 Kitchen',
  '1. 2 Kitchen',
  'NaN 2 Kitchen',
  '1 2 A\u0007B',
  '1 2 A\u007fB',
  `1 2 ${'N'.repeat(65)}`,
] as const;

function parse(command: string, argument: string): boolean {
  const spec = ARCHITECTURE_ARGUMENT_COMMANDS[command];
  assert.ok(spec, `${command} is registered in the architecture grammar`);
  return spec.parse(argument);
}

test('the two round-20 commands are host-admitted, catalogued, BIM-owned and in the argument tables', () => {
  for (const row of ROWS) {
    assert.ok(HOST_NAMES.includes(row.command), `${row.command} in the host mirror`);
    assert.equal(isSupportedCommand(row.command), true, `${row.command} admitted`);
    assert.equal(
      COMMAND_CATALOG.filter(entry => entry.id === row.command).length,
      1,
      `${row.command} appears exactly once`,
    );
    assert.deepEqual(
      { ...COMMAND_CATALOG.find(entry => entry.id === row.command) },
      { id: row.command, labelKey: row.labelKey, icon: row.icon, group: 'draw' },
      `${row.command} catalog row`,
    );
    assert.deepEqual(commandOwnerDomains(row.command), ['bim'], `${row.command} BIM-owned`);
    assert.equal(commandAllowedInDomain(row.command, 'bim'), true, `${row.command} allowed in bim`);
    for (const other of ['cad2d', 'concept', 'mechanical']) {
      assert.equal(commandAllowedInDomain(row.command, other), false, `${row.command} not ${other}`);
    }
    assert.ok(AGENT_DOMAIN_COMMANDS.bim.has(row.command), `${row.command} plugin mirror`);
    assert.ok(ARGUMENT_COMMANDS[row.command], `${row.command} in ARGUMENT_COMMANDS`);
    assert.equal(ARGUMENT_COMMANDS[row.command].requiresArgument, true, `${row.command} requires an argument`);
    assert.ok(ARCHITECTURE_ARGUMENT_COMMANDS[row.command], `${row.command} architecture grammar`);
  }
  assert.equal(Object.keys(ARGUMENT_COMMANDS).length, 436, 'the argument table now has 433 entries');
  assert.deepEqual(
    Object.keys(ARGUMENT_COMMANDS).slice(-15, -14),
    ['DETAIL'],
  );
  assert.deepEqual(
    Object.keys(ARGUMENT_COMMANDS).slice(-14, -12),
    ['AREATAG', 'SPACETAG'],
  );
  assert.deepEqual(
    Object.keys(ARGUMENT_COMMANDS).slice(-12, -11),
    ['SCHEDULEREFRESH'],
  );
  assert.deepEqual(
    Object.keys(ARGUMENT_COMMANDS).slice(-11, -10),
    ['LEGENDREFRESH'],
  );
  assert.deepEqual(
    Object.keys(ARGUMENT_COMMANDS).slice(-10, -9),
    ['FAMILYTYPE'],
  );
  assert.deepEqual(
    Object.keys(ARGUMENT_COMMANDS).slice(-9, -8),
    ['PROJECTINFO'],
  );
  assert.deepEqual(
    Object.keys(ARGUMENT_COMMANDS).slice(-8, -7),
    ['ASSEMBLY'],
  );
});

test('round-20 typed lines are admitted in the BIM domain only', () => {
  for (const typed of [
    'AREATAG 1 2 Kitchen',
    'AREATAG -1.5 +2 Open Office',
    'SPACETAG 1 2 Room 101',
    'SPACETAG 0 0 Stair A',
    `AREATAG 1 2 ${'N'.repeat(64)}`,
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
    'AREATAG',
    'AREATAG 1',
    'AREATAG 1 2',
    'AREATAG x 2 Kitchen',
    'SPACETAG',
    'SPACETAG 1 2',
    'SPACETAG 1 y Room',
    `SPACETAG 1 2 ${'S'.repeat(65)}`,
  ]) {
    const refusal = admitCommandText(bad, { status: loaded, domain: 'bim' });
    assert.equal(refusal.kind, 'unsupported', bad);
    assert.equal(refusal.reasonKey, 'command.unsupported', bad);
  }
});

test('the round-20 grammars match the host line shapes', () => {
  for (const command of ['AREATAG', 'SPACETAG']) {
    for (const argument of ACCEPTED) {
      assert.equal(parse(command, argument), true, `${command} ${JSON.stringify(argument)}`);
    }
    for (const argument of REFUSED) {
      assert.equal(parse(command, argument), false, `${command} ${JSON.stringify(argument)}`);
    }
  }
});

test('AREATAG and SPACETAG keep the typed case and spaces of the name', () => {
  for (const [typed, expected] of [
    ['areatag 1 2 Kitchen & Dining', 'AREATAG 1 2 Kitchen & Dining'],
    ['AREATAG 1 2 Open Office', 'AREATAG 1 2 Open Office'],
    ['spacetag -1.5 +2 Room 101', 'SPACETAG -1.5 +2 Room 101'],
    ['SPACETAG 0 0 Stair A', 'SPACETAG 0 0 Stair A'],
  ]) {
    assert.equal(commandTextForHost(splitCommandText(typed), typed), expected, typed);
  }
});

test('the datum-and-scope panel is wired to the tray, body, actions, ribbon and fixture', async () => {
  const registry = await readModule('domains/ui/registry.ts');
  const slots = await readModule('domains/ui/slots.ts');
  const body = await readModule('domains/ui/tray-body.tsx');
  const matches = BIM_TRAY.filter(panel => panel.id === 'bim.datum_tools');
  assert.equal(matches.length, 1, 'bim.datum_tools tray panel appears once');
  const panel = matches[0];
  assert.equal(panel.kind, 'bimDatumTools');
  assert.equal(panel.titleKey, 'bim.datumtools.title');
  assert.equal(panel.pendingKey, undefined, 'the panel is live');
  assert.ok(registry.includes("'bimDatumTools'"), 'registry accepts bimDatumTools');
  assert.ok(slots.includes("'bimDatumTools'"), 'TrayPanelKind includes bimDatumTools');
  assert.ok(
    body.includes("import { BimDatumToolsBody } from '../bim/BimDatumTools.tsx';"),
    'datum tools body import',
  );
  assert.match(body, /case 'bimDatumTools': return <BimDatumToolsBody \/>;/);

  assert.equal(SHELL_ACTIONS.datumTools, 'datumTools');
  assert.equal(
    Object.values(SHELL_ACTIONS).filter(value => value === 'datumTools').length,
    1,
    'datumTools action token is unique',
  );
  assert.equal(typeof PANEL_ACTIONS.datumTools, 'function');
  assert.equal(
    PANEL_ACTIONS[SHELL_ACTIONS.datumTools],
    PANEL_ACTIONS.datumTools,
    'datumTools resolves through the action token',
  );
  resetDomainStore();
  try {
    PANEL_ACTIONS.datumTools();
    const snapshot = domainStoreSnapshot();
    assert.equal(snapshot.focusedPanel, 'bim.datum_tools');
    assert.equal(snapshot.trayHidden, false);
  } finally {
    resetDomainStore();
  }

  const tab = BIM_RIBBON_TABS.find(entry => entry.id === 'bim.manage');
  assert.ok(tab, 'bim.manage tab');
  const ribbonPanel = tab.panels.find(entry => entry.id === 'bim.project_settings');
  assert.ok(ribbonPanel, 'bim.project_settings panel');
  const row = ribbonPanel.items.find(item => item.id === 'bim.datum_tools');
  assert.ok(row, 'bim.datum_tools ribbon row');
  assert.equal(row.labelKey, 'bim.datumtools.title');
  assert.equal(row.icon, 'bimReferencePlane');
  assert.ok(row.icon.startsWith('bim'), 'the row keeps a color glyph');
  assert.equal(row.action, SHELL_ACTIONS.datumTools);
  assert.equal(row.command, undefined, 'the row opens a panel, not a bare command');
  assert.equal(row.pendingKey, undefined, 'the row is live');
  assert.equal(
    BIM_RIBBON_TABS.flatMap(entry => entry.panels)
      .flatMap(entry => entry.items)
      .filter(item => item.id === 'bim.datum_tools').length,
    1,
    'bim.datum_tools row appears once',
  );

  const fixture = JSON.parse(
    await readFile(new URL('./fixtures/revit-2024-bim.json', import.meta.url), 'utf8'),
  ) as { tray: string[]; pendingTools: string[] };
  assert.deepEqual(fixture.pendingTools, [], 'fixture pendingTools stays empty');
  assert.deepEqual(fixture.tray, BIM_TRAY.map(entry => entry.id), 'fixture tray follows BIM_TRAY');
  assert.ok(fixture.tray.includes('bim.datum_tools'), 'bim.datum_tools in fixture tray');
});

test('the new catalog, ribbon and panel icons resolve in the icon map', async () => {
  const source = await readModule('icons.tsx');
  const map = /const P = \{([\s\S]*?)\n\};/.exec(source);
  assert.ok(map, 'expected the icon name map in icons.tsx');
  const body = map[1];
  for (const icon of ['bimArea', 'bimSpace', 'bimReferencePlane']) {
    assert.match(body, new RegExp(`\\n  ${icon}:`), `${icon} must be a key of the Icon map`);
  }
});

test('the 10 new keys exist in both catalogs with the exact contracted copy', async () => {
  assert.equal(Object.keys(NEW_KEYS).length, 10, 'the round adds exactly 10 keys');
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  assert.equal(Object.keys(zh).length, 11547, 'zh-CN key count');
  assert.equal(Object.keys(en).length, 11547, 'en key count');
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

test('every key referenced by the datum panel, its model and the type parameter editor is in both catalogs', async () => {
  const component = await readModule('domains/bim/BimDatumTools.tsx');
  const model = await readModule('domains/bim/datum-tools-model.ts');
  const propertiesModel = await readModule('domains/bim/properties-type-model.ts');
  const keys = new Set<string>();
  for (const match of component.matchAll(/\bt\('([^']+)'\)/g)) keys.add(match[1]);
  for (const match of model.matchAll(/=\s*'([^']+)'/g)) {
    if (match[1].startsWith('bim.')) keys.add(match[1]);
  }
  assert.ok(keys.has('bim.datumtools.title'), 'component references the panel title');
  assert.ok(keys.has('bim.datumtools.invalid'), 'model references the invalid-input key');
  assert.ok(keys.has('bim.item.project_base_point'), 'component references the base-point label');
  assert.ok(keys.has('bim.item.scope_crop'), 'component references the crop label');
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  for (const key of keys) {
    assert.equal(typeof zh[key], 'string', `zh-CN has ${key}`);
    assert.equal(typeof en[key], 'string', `en has ${key}`);
    assert.ok(zh[key].trim().length > 0, `zh-CN ${key} is not empty`);
    assert.ok(en[key].trim().length > 0, `en ${key} is not empty`);
  }
  assert.ok(
    propertiesModel.includes("'bim.dock.properties.type_value_invalid'"),
    'type parameter model references the new invalid-value key',
  );
});
