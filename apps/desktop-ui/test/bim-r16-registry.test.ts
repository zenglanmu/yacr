// Round-16 BIM registry contracts: `GLOBALPARAM`, `SECTIONBOX`, `SCOPECROP`
// and `ROOMTAG` are host-admitted, catalogued, BIM-owned, covered by the local
// argument grammars, and keep user-entered names/formulas' typed case for the
// host. The global-parameters and annotation-tools panels are wired to the
// tray, ribbon, shell actions and fixture, and every new key is translated in
// both catalogs.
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
  { command: 'GLOBALPARAM', labelKey: 'bim.globalparams.title', icon: 'bimParameters' },
  { command: 'SECTIONBOX', labelKey: 'bim.item.section_box', icon: 'bimSection' },
  { command: 'SCOPECROP', labelKey: 'bim.item.scope_crop', icon: 'bimViewports' },
  { command: 'ROOMTAG', labelKey: 'bim.item.room_tag', icon: 'bimTag' },
] as const;

const NEW_KEYS = {
  'bim.globalparams.title': { zh: '全局参数', en: 'Global Parameters' },
  'bim.globalparams.hint': {
    zh: '定义或更新全局参数公式，或删除已有参数。',
    en: 'Define or update a global parameter formula, or delete an existing parameter.',
  },
  'bim.globalparams.name': { zh: '参数名称', en: 'Parameter name' },
  'bim.globalparams.formula': { zh: '公式', en: 'Formula' },
  'bim.globalparams.add': { zh: '添加参数', en: 'Add Parameter' },
  'bim.globalparams.set': { zh: '更新公式', en: 'Update Formula' },
  'bim.globalparams.delete': { zh: '删除', en: 'Delete' },
  'bim.globalparams.empty': { zh: '暂无全局参数', en: 'No global parameters' },
  'bim.globalparams.invalid': {
    zh: '请输入有效的参数名称和公式。',
    en: 'Enter a valid parameter name and formula.',
  },
  'bim.annotationtools.title': { zh: '注释工具', en: 'Annotation Tools' },
  'bim.annotationtools.hint': {
    zh: '创建房间分隔线、面积边界、地界线或注释标记。',
    en: 'Create room separators, area boundaries, property lines or keynotes.',
  },
  'bim.annotationtools.roomseparator': { zh: '房间分隔线', en: 'Room Separator' },
  'bim.annotationtools.areaboundary': { zh: '面积边界', en: 'Area Boundary' },
  'bim.annotationtools.propertyline': { zh: '地界线', en: 'Property Line' },
  'bim.annotationtools.keynote': { zh: '注释标记', en: 'Keynote' },
  'bim.annotationtools.x1': { zh: '起点 X', en: 'Start X' },
  'bim.annotationtools.y1': { zh: '起点 Y', en: 'Start Y' },
  'bim.annotationtools.x2': { zh: '终点 X', en: 'End X' },
  'bim.annotationtools.y2': { zh: '终点 Y', en: 'End Y' },
  'bim.annotationtools.x': { zh: 'X', en: 'X' },
  'bim.annotationtools.y': { zh: 'Y', en: 'Y' },
  'bim.annotationtools.dx': { zh: '偏移 X', en: 'Offset X' },
  'bim.annotationtools.dy': { zh: '偏移 Y', en: 'Offset Y' },
  'bim.annotationtools.width': { zh: '宽度', en: 'Width' },
  'bim.annotationtools.height': { zh: '高度', en: 'Height' },
  'bim.annotationtools.key': { zh: '键', en: 'Key' },
  'bim.annotationtools.apply': { zh: '应用', en: 'Apply' },
  'bim.annotationtools.invalid': {
    zh: '请输入有效的数值/键。',
    en: 'Enter valid numbers or key.',
  },
  'bim.annotationtools.name': { zh: '名称', en: 'Name' },
  'bim.item.section_box': { zh: '剖面框', en: 'Section Box' },
  'bim.item.scope_crop': { zh: '范围框裁剪', en: 'Scope Box Crop' },
  'bim.item.room_tag': { zh: '房间标记', en: 'Room Tag' },
} as const;

const ACCEPTED = {
  GLOBALPARAM: [
    '',
    '   ',
    'LIST',
    'list',
    'ADD Width 12.5',
    'add Area Width * Height',
    'ADD Total Width   +   Height',
    'SET Width 12.5',
    'set Area Width * Height',
    'DELETE Width',
    'delete Width',
  ],
  SECTIONBOX: ['1 2 3 4 5 6', '-1.5 +2 0 -3.25 +4.5 0.5'],
  SCOPECROP: ['Box A', '  Two  Spaces  ', 'Box_1-2.3'],
  ROOMTAG: ['1 2 Room 101', '-1.5 +2 Conference Room A', '0 0 Lobby'],
} as const;

const REFUSED = {
  GLOBALPARAM: ['BOGUS', 'RENAME Width 1', 'LIST Width', 'DELETE', 'DELETE Width extra', 'ADD Width', 'SET Width', 'ADD'],
  SECTIONBOX: ['', '1 2 3', '1 2 3 4 5', '1 2 3 4 5 6 7', '1 2 x 4 5 6', 'NaN 2 3 4 5 6'],
  SCOPECROP: ['', '   '],
  ROOMTAG: ['', '1', '1 2', 'x 2 Room', '1 y Room', 'NaN 2 Room'],
} as const;

function parse(command: string, argument: string): boolean {
  const spec = ARCHITECTURE_ARGUMENT_COMMANDS[command];
  assert.ok(spec, `${command} is registered in the architecture grammar`);
  return spec.parse(argument);
}

test('the four round-16 commands are host-admitted, catalogued, BIM-owned and in the argument tables', () => {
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
    assert.ok(ARCHITECTURE_ARGUMENT_COMMANDS[row.command], `${row.command} architecture grammar`);
  }
  assert.equal(Object.keys(ARGUMENT_COMMANDS).length, 444, 'the argument table now has 433 entries');
  assert.deepEqual(
    Object.keys(ARGUMENT_COMMANDS).slice(-24, -20),
    ['GLOBALPARAM', 'SECTIONBOX', 'SCOPECROP', 'ROOMTAG'],
  );
  assert.deepEqual(
    Object.keys(ARGUMENT_COMMANDS).slice(-20, -18),
    ['KEYNOTELEADER', 'SPOTELEVATION'],
  );
  assert.deepEqual(
    Object.keys(ARGUMENT_COMMANDS).slice(-18, -15),
    ['KEYNOTEKEY', 'SETTYPE', 'SPOTCOORDINATE'],
  );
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

test('round-16 typed lines are admitted in the BIM domain only', () => {
  const lines = [
    'GLOBALPARAM',
    'GLOBALPARAM LIST',
    'GLOBALPARAM ADD Width 12.5',
    'GLOBALPARAM SET Area Width * Height',
    'GLOBALPARAM DELETE Width',
    'SECTIONBOX 1 2 3 4 5 6',
    'SECTIONBOX -1.5 +2 0 -3.25 +4.5 0.5',
    'SCOPECROP Box A',
    'ROOMTAG 1 2 Room 101',
  ];
  for (const typed of lines) {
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
    'GLOBALPARAM BOGUS',
    'GLOBALPARAM LIST Width',
    'GLOBALPARAM DELETE',
    'GLOBALPARAM ADD Width',
    'SECTIONBOX 1 2 3',
    'SECTIONBOX 1 2 3 x 5 6',
    'ROOMTAG 1 2',
    'ROOMTAG x 2 Room',
  ]) {
    const refusal = admitCommandText(bad, { status: loaded, domain: 'bim' });
    assert.equal(refusal.kind, 'unsupported', bad);
    assert.equal(refusal.reasonKey, 'command.unsupported', bad);
  }
});

test('the round-16 grammars match the host line shapes', () => {
  for (const [command, cases] of Object.entries(ACCEPTED)) {
    for (const argument of cases) {
      assert.equal(parse(command, argument), true, `${command} ${JSON.stringify(argument)}`);
    }
  }
  for (const [command, cases] of Object.entries(REFUSED)) {
    for (const argument of cases) {
      assert.equal(parse(command, argument), false, `${command} ${JSON.stringify(argument)}`);
    }
  }
});

test('GLOBALPARAM, SCOPECROP and ROOMTAG keep the typed case of user content', () => {
  for (const [typed, expected] of [
    ['globalparam add Width W * 2', 'GLOBALPARAM add Width W * 2'],
    ['globalparam set Area Width * Height', 'GLOBALPARAM set Area Width * Height'],
    ['scopecrop Box A', 'SCOPECROP Box A'],
    ['roomtag 1 2 Room 101', 'ROOMTAG 1 2 Room 101'],
  ]) {
    assert.equal(commandTextForHost(splitCommandText(typed), typed), expected, typed);
    const admission = admitCommandText(typed, { status: loaded, domain: 'bim' });
    assert.equal(admission.kind, 'admitted', typed);
    assert.equal(admission.command, expected, typed);
  }
  // Pure numeric lines have no user content; only the selector is upper-cased.
  assert.equal(
    commandTextForHost(splitCommandText('sectionbox -1.5 +2 0 -3 +4 5.25'), 'sectionbox -1.5 +2 0 -3 +4 5.25'),
    'SECTIONBOX -1.5 +2 0 -3 +4 5.25',
  );
});

test('the global parameters and annotation tools panels are wired to the tray, body, actions and ribbon', async () => {
  const panels = [
    {
      id: 'bim.global_parameters',
      kind: 'bimGlobalParameters',
      titleKey: 'bim.globalparams.title',
      action: 'globalParameters',
      bodyImport: "import { BimGlobalParametersBody } from '../bim/BimGlobalParameters.tsx';",
      bodyCase: /case 'bimGlobalParameters': return <BimGlobalParametersBody \/>;/,
      tab: 'bim.manage',
      ribbonPanel: 'bim.project_settings',
      icon: 'bimParameters',
    },
    {
      id: 'bim.annotation_tools',
      kind: 'bimAnnotationTools',
      titleKey: 'bim.annotationtools.title',
      action: 'annotationTools',
      bodyImport: "import { BimAnnotationToolsBody } from '../bim/BimAnnotationTools.tsx';",
      bodyCase: /case 'bimAnnotationTools': return <BimAnnotationToolsBody \/>;/,
      tab: 'bim.annotate',
      ribbonPanel: 'bim.tag',
      icon: 'bimTag',
    },
  ] as const;
  const registry = await readModule('domains/ui/registry.ts');
  const slots = await readModule('domains/ui/slots.ts');
  const body = await readModule('domains/ui/tray-body.tsx');
  for (const expected of panels) {
    const matches = BIM_TRAY.filter(panel => panel.id === expected.id);
    assert.equal(matches.length, 1, `${expected.id} tray panel appears once`);
    const panel = matches[0];
    assert.equal(panel.kind, expected.kind);
    assert.equal(panel.titleKey, expected.titleKey);
    assert.equal(panel.pendingKey, undefined, `${expected.id} panel is live`);
    assert.ok(registry.includes(`'${expected.kind}'`), `registry accepts ${expected.kind}`);
    assert.ok(slots.includes(`'${expected.kind}'`), `TrayPanelKind includes ${expected.kind}`);
    assert.ok(body.includes(expected.bodyImport), `${expected.id} body import`);
    assert.match(body, expected.bodyCase, `${expected.id} body dispatch`);

    assert.equal(SHELL_ACTIONS[expected.action], expected.action);
    assert.equal(
      Object.values(SHELL_ACTIONS).filter(value => value === expected.action).length,
      1,
      `${expected.action} action token is unique`,
    );
    assert.equal(typeof PANEL_ACTIONS[expected.action], 'function');
    assert.equal(
      PANEL_ACTIONS[SHELL_ACTIONS[expected.action]],
      PANEL_ACTIONS[expected.action],
      `${expected.action} resolves through the action token`,
    );
    resetDomainStore();
    try {
      PANEL_ACTIONS[expected.action]();
      const snapshot = domainStoreSnapshot();
      assert.equal(snapshot.focusedPanel, expected.id);
      assert.equal(snapshot.trayHidden, false);
    } finally {
      resetDomainStore();
    }

    const tab = BIM_RIBBON_TABS.find(entry => entry.id === expected.tab);
    assert.ok(tab, `${expected.tab} tab`);
    const ribbonPanel = tab.panels.find(entry => entry.id === expected.ribbonPanel);
    assert.ok(ribbonPanel, `${expected.ribbonPanel} panel`);
    const row = ribbonPanel.items.find(item => item.id === expected.id);
    assert.ok(row, `${expected.id} ribbon row`);
    assert.equal(row.labelKey, expected.titleKey);
    assert.equal(row.icon, expected.icon);
    assert.ok(row.icon.startsWith('bim'), 'the row keeps a color glyph');
    assert.equal(row.action, SHELL_ACTIONS[expected.action]);
    assert.equal(row.command, undefined, 'the row opens a panel, not a bare command');
    assert.equal(row.pendingKey, undefined, 'the row is live');
    assert.equal(
      BIM_RIBBON_TABS.flatMap(entry => entry.panels)
        .flatMap(entry => entry.items)
        .filter(item => item.id === expected.id).length,
      1,
      `${expected.id} row appears once`,
    );
  }
});

test('the new catalog and ribbon icons resolve in the icon map', async () => {
  const source = await readModule('icons.tsx');
  const map = /const P = \{([\s\S]*?)\n\};/.exec(source);
  assert.ok(map, 'expected the icon name map in icons.tsx');
  const body = map[1];
  for (const icon of ['bimParameters', 'bimSection', 'bimViewports', 'bimTag']) {
    assert.match(body, new RegExp(`\\n  ${icon}:`), `${icon} must be a key of the Icon map`);
  }
});

test('the fixture keeps the tray order and has no pending BIM tool', async () => {
  const fixture = JSON.parse(
    await readFile(new URL('./fixtures/revit-2024-bim.json', import.meta.url), 'utf8'),
  ) as { tray: string[]; pendingTools: string[] };
  assert.deepEqual(fixture.pendingTools, [], 'fixture pendingTools stays empty');
  assert.deepEqual(fixture.tray, BIM_TRAY.map(entry => entry.id), 'fixture tray follows BIM_TRAY');
  assert.ok(fixture.tray.includes('bim.global_parameters'), 'bim.global_parameters in fixture tray');
  assert.ok(fixture.tray.includes('bim.annotation_tools'), 'bim.annotation_tools in fixture tray');
  const pending = [...new Set(
    BIM_RIBBON_TABS.flatMap(tab => tab.panels)
      .flatMap(panel => panel.items)
      .filter(item => typeof item.pendingKey === 'string')
      .map(item => item.id),
  )].sort();
  assert.deepEqual(pending, [], 'no BIM ribbon row is pending');
});

test('the 32 keys exist in both catalogs with the exact contracted copy', async () => {
  assert.equal(
    Object.keys(NEW_KEYS).length,
    32,
    'the round-16 keys plus the round-19 annotation offsets are pinned',
  );
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  assert.equal(Object.keys(zh).length, 11550, 'zh-CN key count');
  assert.equal(Object.keys(en).length, 11550, 'en key count');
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
  assert.equal(typeof zh['bim.pending.kernel'], 'string', 'the existing pending sentence remains');
  assert.equal(typeof en['bim.pending.kernel'], 'string', 'the existing pending sentence remains');
});

test('the two panels reference keys that all exist in both catalogs', async () => {
  const files = [
    'domains/bim/BimGlobalParameters.tsx',
    'domains/bim/global-parameters-model.ts',
    'domains/bim/BimAnnotationTools.tsx',
    'domains/bim/annotation-tools-model.ts',
  ];
  const referenced = new Set();
  for (const file of files) {
    const source = await readModule(file);
    for (const match of source.matchAll(/bim\.(?:globalparams|annotationtools)\.[a-z0-9_]+/g)) {
      referenced.add(match[0]);
    }
  }
  const expected = Object.keys(NEW_KEYS).filter(key =>
    key.startsWith('bim.globalparams.') || key.startsWith('bim.annotationtools.'));
  assert.deepEqual([...referenced].sort(), [...expected].sort());
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  for (const key of referenced) {
    assert.equal(typeof zh[key], 'string', `zh-CN ${key}`);
    assert.equal(typeof en[key], 'string', `en ${key}`);
  }
  for (const key of ['bim.item.section_box', 'bim.item.scope_crop', 'bim.item.room_tag']) {
    assert.equal(typeof zh[key], 'string', `zh-CN ${key}`);
    assert.equal(typeof en[key], 'string', `en ${key}`);
  }
});
