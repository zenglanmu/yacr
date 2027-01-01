// Round-14 BIM registry contracts: `DESIGNOPTIONS`, `PROJECTBASEPOINT`,
// `SURVEYPOINT` and `SCOPEBOX` are host-admitted, catalogued, BIM-owned,
// covered by the local argument grammars, and keep user-entered names' typed
// case for the host. The design options panel is wired to the tray, ribbon,
// shell action and fixture, and every new key is translated in both catalogs.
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
  { command: 'DESIGNOPTIONS', labelKey: 'bim.designoptions.title', icon: 'bimDomainTray' },
  { command: 'PROJECTBASEPOINT', labelKey: 'bim.item.project_base_point', icon: 'bimLevel' },
  { command: 'SURVEYPOINT', labelKey: 'bim.item.survey_point', icon: 'bimGrid' },
  { command: 'SCOPEBOX', labelKey: 'bim.item.scope_box', icon: 'bimSection' },
] as const;

const NEW_KEYS = {
  'bim.designoptions.title': { zh: '设计选项', en: 'Design Options' },
  'bim.designoptions.hint': {
    zh: '输入设计选项名称，设为当前选项或将所选图元分配给该选项。',
    en: 'Enter a design option name to make it current or assign selected elements to it.',
  },
  'bim.designoptions.name': { zh: '选项名称', en: 'Option name' },
  'bim.designoptions.assign': { zh: '分配给所选', en: 'Assign to selection' },
  'bim.designoptions.apply': { zh: '应用', en: 'Apply' },
  'bim.designoptions.empty': { zh: '暂无设计选项', en: 'No design options' },
  'bim.designoptions.invalid': { zh: '请输入有效的设计选项名称。', en: 'Enter a valid design option name.' },
  'bim.item.project_base_point': { zh: '项目基点', en: 'Project Base Point' },
  'bim.item.survey_point': { zh: '测量点', en: 'Survey Point' },
  'bim.item.scope_box': { zh: '范围框', en: 'Scope Box' },
} as const;

const ACCEPTED = {
  DESIGNOPTIONS: [
    'Option A', 'Option A ASSIGN', 'Option A assign', 'Option A aSsIgN',
    'myASSIGN', '  Two  Spaces  ', 'A B C ASSIGN',
  ],
  PROJECTBASEPOINT: ['1 2 3', '-1.5 +2 0.25', ' 1\t2 3 '],
  SURVEYPOINT: ['10 20 30', '-0.5 2.5 3', ' 1\t2 3 '],
  SCOPEBOX: ['1 2 3 4', '1 2 3 4 Box A', '-1.5 +2 3.25 4 Two Box'],
} as const;

const REFUSED = {
  DESIGNOPTIONS: ['', '   ', 'ASSIGN', 'assign', '  Assign  '],
  PROJECTBASEPOINT: ['', '1 2', '1 2 3 4', '1 x 3', 'NaN 2 3'],
  SURVEYPOINT: ['', '1 2', '1 2 3 4', '1 x 3', 'NaN 2 3'],
  SCOPEBOX: ['', '1 2 3', '1 2 x 4', '1 2 3 4x', 'NaN 2 3 4'],
} as const;

test('the four round-14 commands are host-admitted, catalogued, BIM-owned and in the argument tables', () => {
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
});

test('round-14 typed lines are admitted in the BIM domain only', () => {
  const lines = [
    'DESIGNOPTIONS Option A',
    'DESIGNOPTIONS Option A ASSIGN',
    'PROJECTBASEPOINT 1 2 3',
    'SURVEYPOINT -1.5 +2 0.25',
    'SCOPEBOX 1 2 3 4',
    'SCOPEBOX 1 2 3 4 Box A',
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
    'DESIGNOPTIONS ASSIGN',
    'PROJECTBASEPOINT 1 2',
    'PROJECTBASEPOINT 1 2 3 4',
    'SURVEYPOINT 1 x 3',
    'SCOPEBOX 1 2 3',
    'SCOPEBOX 1 2 3 x Box',
  ]) {
    const refusal = admitCommandText(bad, { status: loaded, domain: 'bim' });
    assert.equal(refusal.kind, 'unsupported', bad);
    assert.equal(refusal.reasonKey, 'command.unsupported', bad);
  }
});

test('the grammar arity mirrors the host parsers', () => {
  for (const command of Object.keys(ACCEPTED) as (keyof typeof ACCEPTED)[]) {
    const parse = ARCHITECTURE_ARGUMENT_COMMANDS[command].parse;
    for (const argument of ACCEPTED[command]) {
      assert.equal(parse(argument), true, `${command} accepts ${JSON.stringify(argument)}`);
    }
    for (const argument of REFUSED[command]) {
      assert.equal(parse(argument), false, `${command} refuses ${JSON.stringify(argument)}`);
    }
  }
});

test('DESIGNOPTIONS and SCOPEBOX keep the typed case of their names for the host', () => {
  for (const [typed, expected] of [
    ['designoptions Option A', 'DESIGNOPTIONS Option A'],
    ['designoptions Option A ASSIGN', 'DESIGNOPTIONS Option A ASSIGN'],
    ['designoptions option a assign', 'DESIGNOPTIONS option a assign'],
    ['scopebox 1 2 3 4 Box A', 'SCOPEBOX 1 2 3 4 Box A'],
    ['scopebox -1.5 +2 3.25 4 Two Box', 'SCOPEBOX -1.5 +2 3.25 4 Two Box'],
  ]) {
    assert.equal(commandTextForHost(splitCommandText(typed), typed), expected, typed);
    const admission = admitCommandText(typed, { status: loaded, domain: 'bim' });
    assert.equal(admission.kind, 'admitted', typed);
    assert.equal(admission.command, expected, typed);
  }
  // Numeric datum lines have no name; the selector is still upper-cased.
  for (const [typed, expected] of [
    ['projectbasepoint 1 2 3', 'PROJECTBASEPOINT 1 2 3'],
    ['surveypoint -1.5 +2 0.25', 'SURVEYPOINT -1.5 +2 0.25'],
  ]) {
    assert.equal(commandTextForHost(splitCommandText(typed), typed), expected, typed);
  }
});

test('the design options panel is wired to the tray, body, actions and ribbon row', async () => {
  const matches = BIM_TRAY.filter(panel => panel.id === 'bim.design_options');
  assert.equal(matches.length, 1, 'bim.design_options tray panel appears once');
  const panel = matches[0];
  assert.equal(panel.kind, 'bimDesignOptions');
  assert.equal(panel.titleKey, 'bim.designoptions.title');
  assert.equal(panel.pendingKey, undefined, 'the panel is live, not pending');

  const registry = await readModule('domains/ui/registry.ts');
  const slots = await readModule('domains/ui/slots.ts');
  const body = await readModule('domains/ui/tray-body.tsx');
  assert.ok(registry.includes("'bimDesignOptions'"), 'registry accepts bimDesignOptions');
  assert.ok(slots.includes("'bimDesignOptions'"), 'TrayPanelKind includes bimDesignOptions');
  assert.ok(
    body.includes("import { BimDesignOptionsBody } from '../bim/BimDesignOptions.tsx';"),
    'tray body imports the design options panel',
  );
  assert.match(body, /case 'bimDesignOptions': return <BimDesignOptionsBody \/>;/, 'tray body dispatches bimDesignOptions');

  assert.equal(SHELL_ACTIONS.designOptions, 'designOptions');
  assert.equal(Object.values(SHELL_ACTIONS).filter(value => value === 'designOptions').length, 1);
  assert.equal(typeof PANEL_ACTIONS.designOptions, 'function');
  assert.equal(
    PANEL_ACTIONS[SHELL_ACTIONS.designOptions],
    PANEL_ACTIONS.designOptions,
    'designOptions resolves through the action token',
  );
  resetDomainStore();
  try {
    PANEL_ACTIONS.designOptions();
    const snapshot = domainStoreSnapshot();
    assert.equal(snapshot.focusedPanel, 'bim.design_options');
    assert.equal(snapshot.trayHidden, false);
  } finally {
    resetDomainStore();
  }

  const manage = BIM_RIBBON_TABS.find(tab => tab.id === 'bim.manage');
  const projectSettings = manage?.panels.find(entry => entry.id === 'bim.project_settings');
  assert.ok(projectSettings, 'Manage > Project Settings panel');
  const row = projectSettings.items.find(item => item.id === 'bim.design_options');
  assert.ok(row, 'bim.design_options ribbon row');
  assert.equal(row.labelKey, 'bim.designoptions.title');
  assert.equal(row.icon, 'bimDomainTray');
  assert.ok(row.icon.startsWith('bim'), 'the row keeps a color glyph');
  assert.equal(row.action, SHELL_ACTIONS.designOptions);
  assert.equal(row.command, undefined, 'the row opens a panel, not a bare command');
  assert.equal(row.pendingKey, undefined, 'the row is live');
  assert.equal(
    BIM_RIBBON_TABS.flatMap(tab => tab.panels)
      .flatMap(entry => entry.items)
      .filter(item => item.id === 'bim.design_options').length,
    1,
    'bim.design_options row appears once',
  );
});

test('the new catalog and ribbon icons resolve in the icon map', async () => {
  const source = await readModule('icons.tsx');
  const map = /const P = \{([\s\S]*?)\n\};/.exec(source);
  assert.ok(map, 'expected the icon name map in icons.tsx');
  const body = map[1];
  for (const icon of ['bimDomainTray', 'bimLevel', 'bimGrid', 'bimSection']) {
    assert.match(body, new RegExp(`\\n  ${icon}:`), `${icon} must be a key of the Icon map`);
  }
});

test('the fixture keeps the tray order and has no pending BIM tool', async () => {
  const fixture = JSON.parse(
    await readFile(new URL('./fixtures/revit-2024-bim.json', import.meta.url), 'utf8'),
  ) as { tray: string[]; pendingTools: string[] };
  assert.deepEqual(fixture.pendingTools, [], 'fixture pendingTools stays empty');
  assert.deepEqual(fixture.tray, BIM_TRAY.map(entry => entry.id), 'fixture tray follows BIM_TRAY');
  assert.ok(fixture.tray.includes('bim.design_options'), 'bim.design_options in fixture tray');
  const pending = [...new Set(
    BIM_RIBBON_TABS.flatMap(tab => tab.panels)
      .flatMap(panel => panel.items)
      .filter(item => typeof item.pendingKey === 'string')
      .map(item => item.id),
  )].sort();
  assert.deepEqual(pending, [], 'no BIM ribbon row is pending');
});

test('the ten new keys exist in both catalogs with the exact contracted copy', async () => {
  assert.equal(Object.keys(NEW_KEYS).length, 10, 'the round adds exactly 10 keys');
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  assert.equal(Object.keys(zh).length, 11554, 'zh-CN key count');
  assert.equal(Object.keys(en).length, 11554, 'en key count');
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

test('the design options panel and model reference exactly the seven design-option keys', async () => {
  const files = [
    'domains/bim/BimDesignOptions.tsx',
    'domains/bim/design-options-model.ts',
  ];
  const referenced = new Set();
  for (const file of files) {
    const source = await readModule(file);
    for (const match of source.matchAll(/bim\.designoptions\.[a-z0-9_]+/g)) {
      referenced.add(match[0]);
    }
  }
  const expected = Object.keys(NEW_KEYS).filter(key => key.startsWith('bim.designoptions.'));
  assert.deepEqual([...referenced].sort(), [...expected].sort());
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  for (const key of referenced) {
    assert.equal(typeof zh[key], 'string', `zh-CN ${key}`);
    assert.equal(typeof en[key], 'string', `en ${key}`);
  }
});
