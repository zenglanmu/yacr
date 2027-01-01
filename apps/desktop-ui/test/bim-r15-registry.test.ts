// Round-15 BIM registry contracts: `VIEWFILTER`, `ROOMSEPARATOR`,
// `AREABOUNDARY`, `PROPERTYLINE` and `KEYNOTE` are host-admitted, catalogued,
// BIM-owned, covered by the local argument grammars, and keep user-entered
// names/keys' typed case for the host. The view filters panel is wired to the
// tray, ribbon, shell action and fixture, and every new key is translated in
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
  { command: 'VIEWFILTER', labelKey: 'bim.viewfilters.title', icon: 'bimVisualStyle' },
  { command: 'ROOMSEPARATOR', labelKey: 'bim.item.room_separator', icon: 'bimRoom' },
  { command: 'AREABOUNDARY', labelKey: 'bim.item.area_boundary', icon: 'bimArea' },
  { command: 'PROPERTYLINE', labelKey: 'bim.item.property_line', icon: 'bimSection' },
  { command: 'KEYNOTE', labelKey: 'bim.item.keynote', icon: 'bimTag' },
] as const;

const NEW_KEYS = {
  'bim.viewfilters.title': { zh: '视图过滤器', en: 'View Filters' },
  'bim.viewfilters.hint': {
    zh: '按 BIM 类别隐藏图元，或管理视图过滤器。',
    en: 'Hide elements by BIM category or manage view filters.',
  },
  'bim.viewfilters.name': { zh: '过滤器名称', en: 'Filter name' },
  'bim.viewfilters.category': { zh: '类别', en: 'Category' },
  'bim.viewfilters.parameter': { zh: '参数（可选）', en: 'Parameter (optional)' },
  'bim.viewfilters.value': { zh: '值（可选）', en: 'Value (optional)' },
  'bim.viewfilters.add': { zh: '添加/更新', en: 'Add / Update' },
  'bim.viewfilters.apply': { zh: '应用', en: 'Apply' },
  'bim.viewfilters.delete': { zh: '删除', en: 'Delete' },
  'bim.viewfilters.clear': { zh: '清除隐藏', en: 'Clear Hidden' },
  'bim.viewfilters.empty': { zh: '暂无视图过滤器', en: 'No view filters' },
  'bim.viewfilters.invalid': {
    zh: '请输入有效的过滤器名称和类别。',
    en: 'Enter a valid filter name and category.',
  },
  'bim.item.room_separator': { zh: '房间分隔线', en: 'Room Separator' },
  'bim.item.area_boundary': { zh: '面积边界', en: 'Area Boundary' },
  'bim.item.property_line': { zh: '地界线', en: 'Property Line' },
  'bim.item.keynote': { zh: '注释标记', en: 'Keynote' },
} as const;

const ACCEPTED = {
  VIEWFILTER: [
    '',
    '   ',
    'LIST',
    'list',
    'CLEAR',
    'clear',
    'ADD Walls wall',
    'add Door Plan *',
    'ADD   Two   Words   wall',
    'ADD Fire walls IfcWall PARAM FireRating 2h',
    'add Fire walls * param FireRating 2h rated',
    'ADD Walls wall PARAM FireRating 2h',
    'DELETE Door Plan',
    'apply Door Plan',
  ],
  ROOMSEPARATOR: ['1 2 3 4', '-1.5 +2 3.25 4'],
  AREABOUNDARY: ['10 20 30 40', '-0.5 2.5 3 -4'],
  PROPERTYLINE: ['1 2 3 4', '-1.5 +2 3.25 4'],
  KEYNOTE: ['1 2 A1', '-1.5 +2 EW-1', '0 0 1.2', '0 0 A-B_1.2'],
} as const;

const REFUSED = {
  VIEWFILTER: [
    'ADD',
    'ADD Walls',
    'CLEAR extra',
    'LIST Poll',
    'DELETE',
    'APPLY',
    'BOGUS',
    'RENAME Walls',
    'ADD Walls IfcWall PARAM',
    'ADD Walls IfcWall PARAM FireRating',
    'ADD Walls PARAM FireRating 2h',
    'ADD PARAM FireRating 2h',
    'ADD Walls IfcWall PARAM FireRating 2h PARAM Other 1h',
  ],
  ROOMSEPARATOR: ['', '1', '1 2 3', '1 2 3 4 5', '1 2 x 4', '1 2 3 4x', 'NaN 2 3 4'],
  AREABOUNDARY: ['', '1', '1 2 3', '1 2 3 4 5', '1 2 x 4', '1 2 3 4x', 'NaN 2 3 4'],
  PROPERTYLINE: ['', '1', '1 2 3', '1 2 3 4 5', '1 2 x 4', '1 2 3 4x', 'NaN 2 3 4'],
  KEYNOTE: ['', '1', '1 2', '1 2 A1 extra', 'x 2 A1', '1 y A1', 'NaN 2 A1', '1 2x A1', '1 2 K\u0007'],
} as const;

function parse(command: string, argument: string): boolean {
  const spec = ARCHITECTURE_ARGUMENT_COMMANDS[command];
  assert.ok(spec, `${command} is registered in the architecture grammar`);
  return spec.parse(argument);
}

test('the five round-15 commands are host-admitted, catalogued, BIM-owned and in the argument tables', () => {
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
  assert.equal(Object.keys(ARGUMENT_COMMANDS).length, 441, 'the argument table now has 433 entries');
  assert.deepEqual(
    Object.keys(ARGUMENT_COMMANDS).slice(-29, -24),
    ['VIEWFILTER', 'ROOMSEPARATOR', 'AREABOUNDARY', 'PROPERTYLINE', 'KEYNOTE'],
  );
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

test('round-15 typed lines are admitted in the BIM domain only', () => {
  const lines = [
    'VIEWFILTER',
    'VIEWFILTER LIST',
    'VIEWFILTER CLEAR',
    'VIEWFILTER ADD Door Plan wall',
    'VIEWFILTER ADD Fire walls IfcWall PARAM FireRating 2h',
    'VIEWFILTER DELETE Door Plan',
    'VIEWFILTER APPLY Door Plan',
    'ROOMSEPARATOR 1 2 3 4',
    'ROOMSEPARATOR -1.5 +2 3.25 4',
    'AREABOUNDARY 10 20 30 40',
    'PROPERTYLINE 1 2 3 4',
    'KEYNOTE 1 2 A1',
    'KEYNOTE -1.5 +2 EW-1',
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
    'VIEWFILTER ADD',
    'VIEWFILTER ADD Walls',
    'VIEWFILTER ADD Walls IfcWall PARAM',
    'VIEWFILTER ADD Walls IfcWall PARAM FireRating',
    'VIEWFILTER ADD Walls PARAM FireRating 2h',
    'VIEWFILTER ADD Walls IfcWall PARAM FireRating 2h PARAM Other 1h',
    'VIEWFILTER CLEAR extra',
    'VIEWFILTER LIST Poll',
    'VIEWFILTER DELETE',
    'VIEWFILTER BOGUS',
    'ROOMSEPARATOR 1 2 3',
    'ROOMSEPARATOR 1 2 3 x',
    'AREABOUNDARY 1 2 3 4 5',
    'PROPERTYLINE 1 2 3',
    'KEYNOTE 1 2',
    'KEYNOTE 1 2 A B',
    'KEYNOTE x 2 A1',
  ]) {
    const refusal = admitCommandText(bad, { status: loaded, domain: 'bim' });
    assert.equal(refusal.kind, 'unsupported', bad);
    assert.equal(refusal.reasonKey, 'command.unsupported', bad);
  }
});

test('the round-15 grammars match the host line shapes', () => {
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
  // A 65-character key is still a syntactically valid token: the host owns the
  // 1..=64 bound and answers `keynote.key`.
  assert.equal(parse('KEYNOTE', `0 0 ${'K'.repeat(65)}`), true);
  // A 65-character filter name/category is also the host's bound, not the
  // grammar's.
  assert.equal(parse('VIEWFILTER', `ADD ${'N'.repeat(65)} wall`), true);
  // The parameter/value bounds are the host's too: the grammar accepts long
  // tokens and the host answers `viewfilter.parameter`/`viewfilter.value`.
  assert.equal(
    parse('VIEWFILTER', `ADD Walls wall PARAM ${'P'.repeat(65)} ${'V'.repeat(129)}`),
    true,
  );
});

test('VIEWFILTER and KEYNOTE keep the typed case of their user content for the host', () => {
  for (const [typed, expected] of [
    ['viewfilter list', 'VIEWFILTER list'],
    ['viewfilter clear', 'VIEWFILTER clear'],
    ['viewfilter add Door Plan *', 'VIEWFILTER add Door Plan *'],
    ['viewfilter add Door Plan * param FireRating 2h', 'VIEWFILTER add Door Plan * param FireRating 2h'],
    ['viewfilter delete Plan Level 1', 'VIEWFILTER delete Plan Level 1'],
    ['viewfilter apply myFilter', 'VIEWFILTER apply myFilter'],
  ]) {
    assert.equal(commandTextForHost(splitCommandText(typed), typed), expected, typed);
    const admission = admitCommandText(typed, { status: loaded, domain: 'bim' });
    assert.equal(admission.kind, 'admitted', typed);
    assert.equal(admission.command, expected, typed);
  }
  for (const [typed, expected] of [
    ['keynote 1 2 EW-1', 'KEYNOTE 1 2 EW-1'],
    ['keynote -1.5 +2 Aa1', 'KEYNOTE -1.5 +2 Aa1'],
  ]) {
    assert.equal(commandTextForHost(splitCommandText(typed), typed), expected, typed);
    const admission = admitCommandText(typed, { status: loaded, domain: 'bim' });
    assert.equal(admission.kind, 'admitted', typed);
    assert.equal(admission.command, expected, typed);
  }
  // Numeric lines have no user content; only the selector is upper-cased.
  for (const [typed, expected] of [
    ['roomseparator -1.5 +2 3.25 4', 'ROOMSEPARATOR -1.5 +2 3.25 4'],
    ['areaboundary 10 20 30 40', 'AREABOUNDARY 10 20 30 40'],
    ['propertyline 1 2 3 4', 'PROPERTYLINE 1 2 3 4'],
  ]) {
    assert.equal(commandTextForHost(splitCommandText(typed), typed), expected, typed);
  }
});

test('the view filters panel is wired to the tray, body, actions and ribbon row', async () => {
  const matches = BIM_TRAY.filter(panel => panel.id === 'bim.view_filters');
  assert.equal(matches.length, 1, 'bim.view_filters tray panel appears once');
  const panel = matches[0];
  assert.equal(panel.kind, 'bimViewFilters');
  assert.equal(panel.titleKey, 'bim.viewfilters.title');
  assert.equal(panel.pendingKey, undefined, 'the panel is live, not pending');

  const registry = await readModule('domains/ui/registry.ts');
  const slots = await readModule('domains/ui/slots.ts');
  const body = await readModule('domains/ui/tray-body.tsx');
  assert.ok(registry.includes("'bimViewFilters'"), 'registry accepts bimViewFilters');
  assert.ok(slots.includes("'bimViewFilters'"), 'TrayPanelKind includes bimViewFilters');
  assert.ok(
    body.includes("import { BimViewFiltersBody } from '../bim/BimViewFilters.tsx';"),
    'tray body imports the view filters panel',
  );
  assert.match(body, /case 'bimViewFilters': return <BimViewFiltersBody \/>;/, 'tray body dispatches bimViewFilters');

  assert.equal(SHELL_ACTIONS.viewFilters, 'viewFilters');
  assert.equal(Object.values(SHELL_ACTIONS).filter(value => value === 'viewFilters').length, 1);
  assert.equal(typeof PANEL_ACTIONS.viewFilters, 'function');
  assert.equal(
    PANEL_ACTIONS[SHELL_ACTIONS.viewFilters],
    PANEL_ACTIONS.viewFilters,
    'viewFilters resolves through the action token',
  );
  resetDomainStore();
  try {
    PANEL_ACTIONS.viewFilters();
    const snapshot = domainStoreSnapshot();
    assert.equal(snapshot.focusedPanel, 'bim.view_filters');
    assert.equal(snapshot.trayHidden, false);
  } finally {
    resetDomainStore();
  }

  const manage = BIM_RIBBON_TABS.find(tab => tab.id === 'bim.manage');
  const projectSettings = manage?.panels.find(entry => entry.id === 'bim.project_settings');
  assert.ok(projectSettings, 'Manage > Project Settings panel');
  const row = projectSettings.items.find(item => item.id === 'bim.view_filters');
  assert.ok(row, 'bim.view_filters ribbon row');
  assert.equal(row.labelKey, 'bim.viewfilters.title');
  assert.equal(row.icon, 'bimVisualStyle');
  assert.ok(row.icon.startsWith('bim'), 'the row keeps a color glyph');
  assert.equal(row.action, SHELL_ACTIONS.viewFilters);
  assert.equal(row.command, undefined, 'the row opens a panel, not a bare command');
  assert.equal(row.pendingKey, undefined, 'the row is live');
  assert.equal(
    BIM_RIBBON_TABS.flatMap(tab => tab.panels)
      .flatMap(entry => entry.items)
      .filter(item => item.id === 'bim.view_filters').length,
    1,
    'bim.view_filters row appears once',
  );
});

test('the new catalog and ribbon icons resolve in the icon map', async () => {
  const source = await readModule('icons.tsx');
  const map = /const P = \{([\s\S]*?)\n\};/.exec(source);
  assert.ok(map, 'expected the icon name map in icons.tsx');
  const body = map[1];
  for (const icon of ['bimVisualStyle', 'bimRoom', 'bimArea', 'bimSection', 'bimTag']) {
    assert.match(body, new RegExp(`\\n  ${icon}:`), `${icon} must be a key of the Icon map`);
  }
});

test('the fixture keeps the tray order and has no pending BIM tool', async () => {
  const fixture = JSON.parse(
    await readFile(new URL('./fixtures/revit-2024-bim.json', import.meta.url), 'utf8'),
  ) as { tray: string[]; pendingTools: string[] };
  assert.deepEqual(fixture.pendingTools, [], 'fixture pendingTools stays empty');
  assert.deepEqual(fixture.tray, BIM_TRAY.map(entry => entry.id), 'fixture tray follows BIM_TRAY');
  assert.ok(fixture.tray.includes('bim.view_filters'), 'bim.view_filters in fixture tray');
  const pending = [...new Set(
    BIM_RIBBON_TABS.flatMap(tab => tab.panels)
      .flatMap(panel => panel.items)
      .filter(item => typeof item.pendingKey === 'string')
      .map(item => item.id),
  )].sort();
  assert.deepEqual(pending, [], 'no BIM ribbon row is pending');
});

test('the sixteen new keys exist in both catalogs with the exact contracted copy', async () => {
  assert.equal(Object.keys(NEW_KEYS).length, 16, 'the round adds 16 keys (including the two optional filter condition labels)');
  assert.equal(
    Object.keys(NEW_KEYS).filter(key => key.startsWith('bim.viewfilters.')).length,
    12,
    'twelve view filters keys including the title',
  );
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  assert.equal(Object.keys(zh).length, 11553, 'zh-CN key count');
  assert.equal(Object.keys(en).length, 11553, 'en key count');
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

test('the view filters panel and model reference exactly the eleven body keys', async () => {
  const files = [
    'domains/bim/BimViewFilters.tsx',
    'domains/bim/view-filters-model.ts',
  ];
  const referenced = new Set();
  for (const file of files) {
    const source = await readModule(file);
    for (const match of source.matchAll(/bim\.viewfilters\.[a-z0-9_]+/g)) {
      referenced.add(match[0]);
    }
  }
  const expected = Object.keys(NEW_KEYS).filter(key =>
    key.startsWith('bim.viewfilters.') && key !== 'bim.viewfilters.title');
  assert.equal(expected.length, 11, 'eleven body keys excluding the title');
  assert.deepEqual([...referenced].sort(), [...expected].sort());
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  for (const key of referenced) {
    assert.equal(typeof zh[key], 'string', `zh-CN ${key}`);
    assert.equal(typeof en[key], 'string', `en ${key}`);
  }
});
