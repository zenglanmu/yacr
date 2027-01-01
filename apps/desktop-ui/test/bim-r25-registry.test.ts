// Round-25 BIM registry contracts: `PROJECTINFO LIST|SET|CLEAR` is
// host-admitted, catalogued, BIM-owned, covered by the local argument grammar
// and keeps the typed case, spaces and literal quotes of the value. The
// project information panel, tray entry and Manage row reference the fifteen
// new keys; all are translated in both catalogs with the contracted copy, and
// the fixture keeps no pending tool.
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
import { BIM_TRAY } from '../src/domains/bim/tray.ts';
import { BIM_RIBBON_TABS } from '../src/domains/bim/ribbon.ts';
import {
  PROJECT_INFO_FIELD_LABEL_KEYS,
  PROJECT_INFO_FIELDS,
} from '../src/domains/bim/project-info-model.ts';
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
  command: 'PROJECTINFO',
  labelKey: 'bim.projectinfo.title',
  icon: 'bimParameters',
} as const;

const NEW_KEYS = {
  'bim.projectinfo.title': { zh: '项目信息', en: 'Project Information' },
  'bim.projectinfo.hint': {
    zh: '选择字段并输入值以设置项目信息；清除会移除该字段。',
    en: 'Choose a field and enter a value to set project information; Clear removes that field.',
  },
  'bim.projectinfo.field': { zh: '字段', en: 'Field' },
  'bim.projectinfo.value': { zh: '值', en: 'Value' },
  'bim.projectinfo.apply': { zh: '应用', en: 'Apply' },
  'bim.projectinfo.clear': { zh: '清除', en: 'Clear' },
  'bim.projectinfo.invalid': {
    zh: '请输入有效的项目信息值。',
    en: 'Enter a valid project information value.',
  },
  'bim.projectinfo.empty': { zh: '尚未设置', en: 'Not set' },
  'bim.projectinfo.field.name': { zh: '项目名称', en: 'Project Name' },
  'bim.projectinfo.field.number': { zh: '项目编号', en: 'Project Number' },
  'bim.projectinfo.field.client': { zh: '客户名称', en: 'Client Name' },
  'bim.projectinfo.field.address': { zh: '项目地址', en: 'Project Address' },
  'bim.projectinfo.field.status': { zh: '项目状态', en: 'Project Status' },
  'bim.projectinfo.field.issue_date': { zh: '发布日期', en: 'Issue Date' },
  'bim.projectinfo.field.author': { zh: '作者', en: 'Author' },
} as const;

const ACCEPTED = [
  'LIST',
  'list',
  'LIST  ',
  'SET name My Project',
  'set Name My Project',
  'SET  NAME   Acme  Tower  ',
  'SET issue_date 2026-12-30',
  'SET client "Acme" "Corp"',
  'SET address 12  Main   Street',
  'SET name 项目名称',
  `SET author ${'v'.repeat(256)}`,
  'CLEAR name',
  'clear ISSUE_DATE',
  'CLEAR issue_date',
] as const;

const REFUSED = [
  '',
  '   ',
  'BOGUS name X',
  'LIST extra',
  'SET',
  'SET name',
  'SET name   ',
  'SET nickname Team',
  'CLEAR',
  'CLEAR name extra',
  'CLEAR nickname',
  `SET name ${'v'.repeat(257)}`,
  'SET name A\u0000B',
  'SET name A\u0007B',
  'SET name A\u007fB',
  'SET\tname X',
] as const;

function parse(argument: string): boolean {
  const spec = ARCHITECTURE_ARGUMENT_COMMANDS.PROJECTINFO;
  assert.ok(spec, 'PROJECTINFO is registered in the architecture grammar');
  return spec.parse(argument);
}

test('the round-25 command is host-admitted, catalogued, BIM-owned and in the argument tables', async () => {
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
  assert.equal(
    ARGUMENT_COMMANDS[ROW.command],
    ARCHITECTURE_ARGUMENT_COMMANDS[ROW.command],
    `${ROW.command} shares the architecture grammar row`,
  );
  assert.equal(Object.keys(ARGUMENT_COMMANDS).length, 439, 'the argument table now has 433 entries');
  assert.equal(Object.keys(ARGUMENT_COMMANDS).at(-9), 'PROJECTINFO');
  assert.equal(Object.keys(ARGUMENT_COMMANDS).at(-8), 'ASSEMBLY');
  assert.equal(Object.keys(ARGUMENT_COMMANDS).at(-10), 'FAMILYTYPE');
  assert.equal(Object.keys(ARGUMENT_COMMANDS).at(-11), 'LEGENDREFRESH');
  const icons = await readModule('icons.tsx');
  assert.ok(icons.includes(`${ROW.icon}:`), `${ROW.icon} is an existing colored icon`);
});

test('round-25 typed lines are admitted in the BIM domain only', () => {
  for (const typed of [
    'PROJECTINFO LIST',
    'projectinfo set Name My Project',
    'PROJECTINFO SET issue_date 2026-12-30',
    'PROJECTINFO CLEAR address',
    `PROJECTINFO SET author ${'v'.repeat(256)}`,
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
    'PROJECTINFO',
    'PROJECTINFO BOGUS name X',
    'PROJECTINFO LIST extra',
    'PROJECTINFO SET',
    'PROJECTINFO SET name',
    'PROJECTINFO SET nickname Team',
    'PROJECTINFO CLEAR',
    'PROJECTINFO CLEAR name extra',
    'PROJECTINFO CLEAR nickname',
    `PROJECTINFO SET name ${'v'.repeat(257)}`,
    'PROJECTINFO SET name A\u0000B',
  ]) {
    const refusal = admitCommandText(bad, { status: loaded, domain: 'bim' });
    assert.equal(refusal.kind, 'unsupported', bad);
    assert.equal(refusal.reasonKey, 'command.unsupported', bad);
  }
});

test('the round-25 grammar matches the host LIST/SET/CLEAR shape', () => {
  for (const argument of ACCEPTED) {
    assert.equal(parse(argument), true, JSON.stringify(argument));
  }
  for (const argument of REFUSED) {
    assert.equal(parse(argument), false, JSON.stringify(argument));
  }
});

test('PROJECTINFO keeps the typed case, spaces and literal quotes of its value', () => {
  for (const [typed, expected] of [
    ['projectinfo list', 'PROJECTINFO list'],
    ['PROJECTINFO SET name My Project', 'PROJECTINFO SET name My Project'],
    ['projectinfo set Name Acme Tower', 'PROJECTINFO set Name Acme Tower'],
    ['projectinfo clear ISSUE_DATE', 'PROJECTINFO clear ISSUE_DATE'],
    ['PROJECTINFO SET address 12  Main   Street', 'PROJECTINFO SET address 12  Main   Street'],
    ['PROJECTINFO SET client "Acme" "Corp"', 'PROJECTINFO SET client "Acme" "Corp"'],
  ]) {
    assert.equal(commandTextForHost(splitCommandText(typed), typed), expected, typed);
  }
});

test('PROJECTINFO is suggested by prefix and marked supported', () => {
  for (const query of ['PROJECTINFO', 'PROJECTINF', 'PRO', 'PROJECT']) {
    const rows = filterCommandSuggestions(query, { limit: 64 });
    const row = rows.find(suggestion => suggestion.id === 'PROJECTINFO');
    assert.ok(row, `PROJECTINFO is suggested for ${query}`);
    assert.equal(row.supported, true, `PROJECTINFO is supported for ${query}`);
  }
});

test('the fifteen round-25 keys exist in both catalogs with the exact contracted copy', async () => {
  assert.equal(Object.keys(NEW_KEYS).length, 15, 'the round adds exactly fifteen new keys');
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  assert.equal(Object.keys(zh).length, 11549, 'zh-CN key count');
  assert.equal(Object.keys(en).length, 11549, 'en key count');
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

test('the project information panel, tray entry and Manage row reference the fifteen new keys', async () => {
  const files = [
    'domains/bim/BimProjectInfo.tsx',
    'domains/bim/project-info-model.ts',
    'domains/bim/bim-tabs.ts',
  ];
  const referenced = new Set();
  let dynamicFieldTemplate = false;
  for (const file of files) {
    const source = await readModule(file);
    // Keys may have several dotted segments (`bim.projectinfo.field.name`),
    // and the panel may build a field key from a template literal such as
    // `bim.projectinfo.field.${field}`; record the fixed prefix in that case
    // and let the exported field table below assert the seven concrete keys.
    if (/bim\.projectinfo\.field\.\$\{/.test(source)) dynamicFieldTemplate = true;
    for (const match of source.matchAll(/bim\.projectinfo\.[a-z0-9_]+(?:\.[a-z0-9_]+)*/g)) {
      referenced.add(match[0]);
    }
  }
  const fieldKeys = PROJECT_INFO_FIELDS.map(field => `bim.projectinfo.field.${field}`);
  const fixedKeys = Object.keys(NEW_KEYS).filter(key => !fieldKeys.includes(key));
  assert.equal(fieldKeys.length, 7, 'seven field label keys');
  assert.equal(fixedKeys.length, 8, 'eight fixed project information keys');
  for (const key of fixedKeys) {
    assert.ok(referenced.has(key), `${key} is referenced by the panel or tray/Manage row`);
  }
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  assert.deepEqual(
    [...PROJECT_INFO_FIELDS],
    ['name', 'number', 'client', 'address', 'status', 'issue_date', 'author'],
    'the seven field tokens stay in order',
  );
  for (const field of PROJECT_INFO_FIELDS) {
    const key = PROJECT_INFO_FIELD_LABEL_KEYS[field];
    assert.equal(key, `bim.projectinfo.field.${field}`, `field ${field} label key`);
    assert.ok(
      referenced.has(key) || dynamicFieldTemplate,
      `${key} is referenced by the panel's field table or dynamic field template`,
    );
    assert.equal(typeof zh[key], 'string', `zh-CN ${key}`);
    assert.equal(typeof en[key], 'string', `en ${key}`);
    assert.ok(zh[key].trim().length > 0, `zh-CN ${key} is not empty`);
    assert.ok(en[key].trim().length > 0, `en ${key} is not empty`);
  }
  for (const key of referenced) {
    assert.equal(typeof zh[key], 'string', `zh-CN ${key}`);
    assert.equal(typeof en[key], 'string', `en ${key}`);
    assert.ok(zh[key].trim().length > 0, `zh-CN ${key} is not empty`);
    assert.ok(en[key].trim().length > 0, `en ${key} is not empty`);
  }
  const panel = BIM_TRAY.filter(entry => entry.id === 'bim.project_info');
  assert.equal(panel.length, 1, 'one project information tray entry');
  assert.equal(panel[0].titleKey, 'bim.projectinfo.title', 'tray entry title key');
  assert.equal(panel[0].kind, 'bimProjectInfo', 'tray entry body kind');
  assert.equal(panel[0].pendingKey, undefined, 'the panel is live, not pending');
  const row = BIM_RIBBON_TABS.flatMap(tab => tab.panels)
    .flatMap(ribbonPanel => ribbonPanel.items)
    .filter(item => item.id === 'bim.project_info');
  assert.equal(row.length, 1, 'one Manage ribbon row');
  assert.equal(row[0].labelKey, 'bim.projectinfo.title', 'Manage row label key');
  assert.equal(row[0].icon, 'bimParameters', 'Manage row icon');
  assert.equal(row[0].command, undefined, 'the row opens the panel, not a bare command');
});

test('the BIM tray fixture keeps no pending tool', async () => {
  const fixture = JSON.parse(
    await readFile(new URL('./fixtures/revit-2024-bim.json', import.meta.url), 'utf8'),
  ) as { tray: string[]; pendingTools: string[] };
  assert.deepEqual(fixture.pendingTools, [], 'fixture pendingTools stays empty');
  assert.deepEqual(fixture.tray, BIM_TRAY.map(panel => panel.id), 'fixture tray follows BIM_TRAY');
});
