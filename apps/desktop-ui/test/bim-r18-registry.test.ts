// Round-18 BIM registry contracts: `KEYNOTEKEY`, `SETTYPE` and
// `SPOTCOORDINATE` are host-admitted, catalogued, BIM-owned, covered by the
// local argument grammars, and preserve user-entered key/text/family/type case
// for the host. The keynote library panel is wired to the tray, ribbon, shell
// actions and fixture, `SETTYPE` admits the lines the properties Type Selector
// emits, and every new key is translated in both catalogs.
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
import { typeSelectorCommand } from '../src/domains/bim/type-selector-model.ts';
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
  { command: 'KEYNOTEKEY', labelKey: 'bim.keynotelib.title', icon: 'bimTag' },
  { command: 'SETTYPE', labelKey: 'bim.item.set_type', icon: 'bimBlock' },
  { command: 'SPOTCOORDINATE', labelKey: 'bim.item.spot_coordinate', icon: 'bimMeasureDistance' },
] as const;

const NEW_KEYS = {
  'bim.keynotelib.title': { zh: '注释标记库', en: 'Keynote Library' },
  'bim.keynotelib.hint': {
    zh: '管理注释标记的键与显示文本。',
    en: 'Manage keynote keys and their display text.',
  },
  'bim.keynotelib.key': { zh: '键', en: 'Key' },
  'bim.keynotelib.text': { zh: '文本', en: 'Text' },
  'bim.keynotelib.add': { zh: '添加/更新', en: 'Add / Update' },
  'bim.keynotelib.delete': { zh: '删除', en: 'Delete' },
  'bim.keynotelib.empty': { zh: '暂无注释标记键', en: 'No keynote keys' },
  'bim.keynotelib.invalid': {
    zh: '请输入有效的键和文本。',
    en: 'Enter a valid key and text.',
  },
  'bim.item.set_type': { zh: '更改类型', en: 'Change Type' },
  'bim.item.spot_coordinate': { zh: '坐标符号', en: 'Spot Coordinate' },
} as const;

const ACCEPTED = {
  KEYNOTEKEY: [
    '',
    'LIST',
    'list',
    'ADD Wall Exterior wall',
    'add A-1 a   b',
    'ADD K Single',
    'DELETE Wall',
    'delete Wall',
    `ADD ${'K'.repeat(64)} ${'T'.repeat(128)}`,
  ],
  SETTYPE: [
    'FamilyA TypeA',
    '"Family A" "Type A"',
    '"Fam \\"A\\"" "Ty\\\\pe"',
    '"Fam: A" "Type: 1"',
    '" Back\\\\slash " " a\\"b "',
    'Fam"ily TypeA',
    '"A\\nB" TypeA',
  ],
  SPOTCOORDINATE: ['1 2', '-1.5 +2', '0 0', '1000000 -1000000'],
} as const;

const REFUSED = {
  KEYNOTEKEY: [
    'ADD',
    'ADD Wall',
    'DELETE',
    'DELETE Wall extra',
    'LIST Wall',
    'BOGUS',
    'UPDATE Wall text',
    'ADD A\u0007B text',
    'ADD Wall a\u0007b',
    `ADD ${'K'.repeat(65)} text`,
    `ADD K ${'T'.repeat(129)}`,
  ],
  SETTYPE: [
    '',
    '   ',
    'FamilyA',
    'FamilyA TypeA extra',
    '"Family A TypeA',
    '"Family A"TypeA',
    '"" ""',
    '"   " TypeA',
    'FamilyA ""',
    'Fam\u0007ily TypeA',
    `${'F'.repeat(65)} TypeA`,
    `FamilyA ${'T'.repeat(65)}`,
  ],
  SPOTCOORDINATE: ['', '1', '1 2 3', 'x 2', '1 y', 'NaN 2', '1 2x', '1.5.2 3'],
} as const;

function parse(command: string, argument: string): boolean {
  const spec = ARCHITECTURE_ARGUMENT_COMMANDS[command];
  assert.ok(spec, `${command} is registered in the architecture grammar`);
  return spec.parse(argument);
}

test('the three round-18 commands are host-admitted, catalogued, BIM-owned and in the argument tables', () => {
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

test('round-18 typed lines are admitted in the BIM domain only', () => {
  const lines = [
    'KEYNOTEKEY',
    'KEYNOTEKEY LIST',
    'KEYNOTEKEY ADD Wall Exterior wall',
    'KEYNOTEKEY add A-1 a b',
    'KEYNOTEKEY DELETE Wall',
    'SETTYPE FamilyA TypeA',
    'SETTYPE "Family A" "Type A"',
    'SPOTCOORDINATE 1 2',
    'SPOTCOORDINATE -1.5 +2',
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
    'KEYNOTEKEY ADD',
    'KEYNOTEKEY ADD Wall',
    'KEYNOTEKEY DELETE',
    'KEYNOTEKEY DELETE Wall extra',
    'KEYNOTEKEY LIST Wall',
    'KEYNOTEKEY BOGUS',
    'SETTYPE',
    'SETTYPE FamilyA',
    'SETTYPE FamilyA TypeA extra',
    'SETTYPE "Family A TypeA',
    'SPOTCOORDINATE',
    'SPOTCOORDINATE 1',
    'SPOTCOORDINATE 1 2 3',
    'SPOTCOORDINATE x 2',
  ]) {
    const refusal = admitCommandText(bad, { status: loaded, domain: 'bim' });
    assert.equal(refusal.kind, 'unsupported', bad);
    assert.equal(refusal.reasonKey, 'command.unsupported', bad);
  }
});

test('the round-18 grammars match the host line shapes', () => {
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

test('KEYNOTEKEY and SETTYPE keep the typed case of their content tail; SPOTCOORDINATE upper-cases only the selector', () => {
  for (const [typed, expected] of [
    ['keynotekey add Wall Exterior Wall', 'KEYNOTEKEY add Wall Exterior Wall'],
    ['KEYNOTEKEY ADD A-1 Exterior Wall', 'KEYNOTEKEY ADD A-1 Exterior Wall'],
    ['keynotekey delete Wall', 'KEYNOTEKEY delete Wall'],
    ['settype "Family A" "Type A"', 'SETTYPE "Family A" "Type A"'],
    ['SETTYPE FamilyA TypeA', 'SETTYPE FamilyA TypeA'],
    ['spotcoordinate -1.5 +2', 'SPOTCOORDINATE -1.5 +2'],
    ['spotcoordinate 10 20', 'SPOTCOORDINATE 10 20'],
  ]) {
    assert.equal(commandTextForHost(splitCommandText(typed), typed), expected, typed);
  }
});

test('SETTYPE admits every line the Type Selector emits, including quoted names', () => {
  const cases = [
    ['Family A', 'Type A'],
    ['FamilyA', 'TypeA'],
    ['Fam: A', 'Type: 1'],
    ['Fam', 'A:B'],
    ['Fam "A"', 'Ty\\pe'],
    ['Fam\\', '"Type"'],
    [' Back\\slash ', ' a"b '],
  ];
  for (const [familyName, typeName] of cases) {
    const command = typeSelectorCommand(familyName, typeName);
    assert.ok(command !== null, JSON.stringify([familyName, typeName]));
    const admission = admitCommandText(command, { status: loaded, domain: 'bim' });
    assert.equal(admission.kind, 'admitted', command);
    assert.equal(admission.reasonKey, null, command);
  }
  const quoted = admitCommandText('SETTYPE "Family A" "Type A"', { status: loaded, domain: 'bim' });
  assert.equal(quoted.kind, 'admitted');
});

test('the keynote library panel is wired to the tray, body, actions, ribbon and fixture', async () => {
  const registry = await readModule('domains/ui/registry.ts');
  const slots = await readModule('domains/ui/slots.ts');
  const body = await readModule('domains/ui/tray-body.tsx');
  const matches = BIM_TRAY.filter(panel => panel.id === 'bim.keynote_library');
  assert.equal(matches.length, 1, 'bim.keynote_library tray panel appears once');
  const panel = matches[0];
  assert.equal(panel.kind, 'bimKeynoteLibrary');
  assert.equal(panel.titleKey, 'bim.keynotelib.title');
  assert.equal(panel.pendingKey, undefined, 'the panel is live');
  assert.ok(registry.includes("'bimKeynoteLibrary'"), 'registry accepts bimKeynoteLibrary');
  assert.ok(slots.includes("'bimKeynoteLibrary'"), 'TrayPanelKind includes bimKeynoteLibrary');
  assert.ok(
    body.includes("import { BimKeynoteLibraryBody } from '../bim/BimKeynoteLibrary.tsx';"),
    'keynote library body import',
  );
  assert.match(body, /case 'bimKeynoteLibrary': return <BimKeynoteLibraryBody \/>;/);

  assert.equal(SHELL_ACTIONS.keynoteLibrary, 'keynoteLibrary');
  assert.equal(
    Object.values(SHELL_ACTIONS).filter(value => value === 'keynoteLibrary').length,
    1,
    'keynoteLibrary action token is unique',
  );
  assert.equal(typeof PANEL_ACTIONS.keynoteLibrary, 'function');
  assert.equal(
    PANEL_ACTIONS[SHELL_ACTIONS.keynoteLibrary],
    PANEL_ACTIONS.keynoteLibrary,
    'keynoteLibrary resolves through the action token',
  );
  resetDomainStore();
  try {
    PANEL_ACTIONS.keynoteLibrary();
    const snapshot = domainStoreSnapshot();
    assert.equal(snapshot.focusedPanel, 'bim.keynote_library');
    assert.equal(snapshot.trayHidden, false);
  } finally {
    resetDomainStore();
  }

  const tab = BIM_RIBBON_TABS.find(entry => entry.id === 'bim.annotate');
  assert.ok(tab, 'bim.annotate tab');
  const ribbonPanel = tab.panels.find(entry => entry.id === 'bim.tag');
  assert.ok(ribbonPanel, 'bim.tag panel');
  const row = ribbonPanel.items.find(item => item.id === 'bim.keynote_library');
  assert.ok(row, 'bim.keynote_library ribbon row');
  assert.equal(row.labelKey, 'bim.keynotelib.title');
  assert.equal(row.icon, 'bimTag');
  assert.ok(row.icon.startsWith('bim'), 'the row keeps a color glyph');
  assert.equal(row.action, SHELL_ACTIONS.keynoteLibrary);
  assert.equal(row.command, undefined, 'the row opens a panel, not a bare command');
  assert.equal(row.pendingKey, undefined, 'the row is live');
  assert.equal(
    BIM_RIBBON_TABS.flatMap(entry => entry.panels)
      .flatMap(entry => entry.items)
      .filter(item => item.id === 'bim.keynote_library').length,
    1,
    'bim.keynote_library row appears once',
  );

  const fixture = JSON.parse(
    await readFile(new URL('./fixtures/revit-2024-bim.json', import.meta.url), 'utf8'),
  ) as { tray: string[]; pendingTools: string[] };
  assert.deepEqual(fixture.pendingTools, [], 'fixture pendingTools stays empty');
  assert.deepEqual(fixture.tray, BIM_TRAY.map(entry => entry.id), 'fixture tray follows BIM_TRAY');
  assert.ok(fixture.tray.includes('bim.keynote_library'), 'bim.keynote_library in fixture tray');
});

test('the new catalog and ribbon icons resolve in the icon map', async () => {
  const source = await readModule('icons.tsx');
  const map = /const P = \{([\s\S]*?)\n\};/.exec(source);
  assert.ok(map, 'expected the icon name map in icons.tsx');
  const body = map[1];
  for (const icon of ['bimTag', 'bimBlock', 'bimMeasureDistance']) {
    assert.match(body, new RegExp(`\\n  ${icon}:`), `${icon} must be a key of the Icon map`);
  }
});

test('the 10 new keys exist in both catalogs with the exact contracted copy', async () => {
  assert.equal(Object.keys(NEW_KEYS).length, 10, 'the round adds exactly 10 keys');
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
