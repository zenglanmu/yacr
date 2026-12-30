// The BIM project information panel: pure model + component source contract +
// tray/ribbon/action/fixture wiring.
//
// The host owns the document's project information block
// (`shell.status.projectInfo`) and every value refusal. These tests pin the
// seven field tokens, the current-value projection, the `PROJECTINFO SET`/
// `CLEAR` lines, the invalid-input gate and the source-level facts a UI edit
// could otherwise break. The i18n catalog keys are registered separately, so
// this suite never asserts catalog key counts.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import {
  PROJECT_INFO_FIELDS,
  PROJECT_INFO_FIELD_LABEL_KEYS,
  PROJECT_INFO_INVALID_KEY,
  PROJECT_INFO_VALUE_MAX_CHARS,
  normalizedProjectInfoValue,
  projectInfoClearCommand,
  projectInfoField,
  projectInfoRows,
  projectInfoSetCommand,
  projectInfoValue,
  projectInfoValueError,
  projectInfoValues,
} from '../src/domains/bim/project-info-model.ts';
import { BIM_TRAY } from '../src/domains/bim/tray.ts';
import { BIM_RIBBON_TABS } from '../src/domains/bim/ribbon.ts';
import { SHELL_ACTIONS } from '../src/ribbon/actions.ts';
import { PANEL_ACTIONS } from '../src/chrome/panel-actions.ts';
import { domainStoreSnapshot, resetDomainStore } from '../src/domains/store.ts';
import { readModule } from './helpers.ts';

const FIXTURE = new URL('./fixtures/revit-2024-bim.json', import.meta.url);

const ALL_KEYS = [
  'bim.projectinfo.title',
  'bim.projectinfo.hint',
  'bim.projectinfo.field',
  'bim.projectinfo.value',
  'bim.projectinfo.apply',
  'bim.projectinfo.clear',
  'bim.projectinfo.invalid',
  'bim.projectinfo.empty',
  'bim.projectinfo.field.name',
  'bim.projectinfo.field.number',
  'bim.projectinfo.field.client',
  'bim.projectinfo.field.address',
  'bim.projectinfo.field.status',
  'bim.projectinfo.field.issue_date',
  'bim.projectinfo.field.author',
];

test('the seven field tokens keep their display order and label keys', () => {
  assert.deepEqual(
    [...PROJECT_INFO_FIELDS],
    ['name', 'number', 'client', 'address', 'status', 'issue_date', 'author'],
  );
  assert.deepEqual(
    PROJECT_INFO_FIELDS.map(field => PROJECT_INFO_FIELD_LABEL_KEYS[field]),
    [
      'bim.projectinfo.field.name',
      'bim.projectinfo.field.number',
      'bim.projectinfo.field.client',
      'bim.projectinfo.field.address',
      'bim.projectinfo.field.status',
      'bim.projectinfo.field.issue_date',
      'bim.projectinfo.field.author',
    ],
  );
  assert.equal(Object.keys(PROJECT_INFO_FIELD_LABEL_KEYS).length, 7);
  assert.equal(PROJECT_INFO_VALUE_MAX_CHARS, 256);
  assert.equal(PROJECT_INFO_INVALID_KEY, 'bim.projectinfo.invalid');
});

test('field tokens normalize case-insensitively and unknown tokens return null', () => {
  assert.equal(projectInfoField('name'), 'name');
  assert.equal(projectInfoField('NAME'), 'name');
  assert.equal(projectInfoField('Client'), 'client');
  assert.equal(projectInfoField('ISSUE_DATE'), 'issue_date');
  assert.equal(projectInfoField('Issue_Date'), 'issue_date');
  assert.equal(projectInfoField('  author  '), 'author');
  for (const bad of ['', '  ', 'bogus', 'issueDate', 'issue-date', 'project_name']) {
    assert.equal(projectInfoField(bad), null, JSON.stringify(bad));
  }
});

test('PROJECTINFO SET sends the canonical lowercase field token and trimmed value', () => {
  assert.equal(
    projectInfoSetCommand('name', 'Sample Tower'),
    'PROJECTINFO SET name Sample Tower',
  );
  assert.equal(
    projectInfoSetCommand('  NAME  ', '  Sample Tower  '),
    'PROJECTINFO SET name Sample Tower',
  );
  assert.equal(
    projectInfoSetCommand('address', '  12  Main   Street  '),
    'PROJECTINFO SET address 12 Main Street',
    'inner whitespace collapses to the host parser token join',
  );
  assert.equal(
    projectInfoSetCommand('CLIENT', 'Acme'),
    'PROJECTINFO SET client Acme',
  );
  assert.equal(
    projectInfoSetCommand('issue_date', '2026-01-02'),
    'PROJECTINFO SET issue_date 2026-01-02',
  );
  const max = 'a'.repeat(PROJECT_INFO_VALUE_MAX_CHARS);
  assert.equal(
    projectInfoSetCommand('status', max),
    `PROJECTINFO SET status ${max}`,
  );
});

test('blank, overlong and control-character values are refused', () => {
  const bad = [
    '',
    '   ',
    '\t\n',
    'a'.repeat(PROJECT_INFO_VALUE_MAX_CHARS + 1),
    'bad\nname',
    'bad\tname',
    'bad\u0000name',
    'bad\u0001name',
    'bad\u001fname',
    'bad\u007fname',
    'bad\u0080name',
    'bad\u009fname',
  ];
  for (const value of bad) {
    assert.equal(normalizedProjectInfoValue(value), null, JSON.stringify(value));
    assert.equal(projectInfoSetCommand('name', value), null, JSON.stringify(value));
    assert.equal(projectInfoValueError(value), PROJECT_INFO_INVALID_KEY, JSON.stringify(value));
  }
  // Unknown field tokens refuse the command even with a usable value.
  assert.equal(projectInfoSetCommand('bogus', 'value'), null);
  assert.equal(projectInfoSetCommand('', 'value'), null);
  // Valid values carry no error and the gate key is the contracted one.
  assert.equal(projectInfoValueError('Sample Tower'), null);
  assert.equal(projectInfoValueError('  Sample Tower  '), null);
  assert.equal(projectInfoValueError('a'.repeat(PROJECT_INFO_VALUE_MAX_CHARS)), null);
});

test('value length counts code points after collapsing inner whitespace and keeps the input case', () => {
  assert.equal(normalizedProjectInfoValue('  Shared - Level 1  '), 'Shared - Level 1');
  assert.equal(normalizedProjectInfoValue('\u56fe'.repeat(PROJECT_INFO_VALUE_MAX_CHARS)), '\u56fe'.repeat(PROJECT_INFO_VALUE_MAX_CHARS));
  assert.equal(normalizedProjectInfoValue('\u56fe'.repeat(PROJECT_INFO_VALUE_MAX_CHARS + 1)), null);
  assert.equal(
    normalizedProjectInfoValue('\u{1F600}'.repeat(PROJECT_INFO_VALUE_MAX_CHARS)),
    '\u{1F600}'.repeat(PROJECT_INFO_VALUE_MAX_CHARS),
  );
  assert.equal(normalizedProjectInfoValue('\u{1F600}'.repeat(PROJECT_INFO_VALUE_MAX_CHARS + 1)), null);
  assert.equal(normalizedProjectInfoValue('  Me  You  '), 'Me You');
  assert.equal(projectInfoSetCommand('name', '  me  you  '), 'PROJECTINFO SET name me you');
  // The host parser collapses whitespace runs before counting, so a raw value
  // longer than 256 that collapses to 256 is accepted, and the reverse bites.
  const spaced = `${'a'.repeat(120)}${' '.repeat(40)}${'b'.repeat(120)}`;
  assert.equal(normalizedProjectInfoValue(spaced), `${'a'.repeat(120)} ${'b'.repeat(120)}`);
  assert.equal(
    projectInfoSetCommand('name', spaced),
    `PROJECTINFO SET name ${'a'.repeat(120)} ${'b'.repeat(120)}`,
  );
  assert.equal(normalizedProjectInfoValue(`${'a'.repeat(128)} ${'b'.repeat(128)}`), null);
});

test('PROJECTINFO CLEAR sends only the canonical field token', () => {
  for (const field of PROJECT_INFO_FIELDS) {
    assert.equal(projectInfoClearCommand(field), `PROJECTINFO CLEAR ${field}`);
  }
  assert.equal(projectInfoClearCommand('ISSUE_DATE'), 'PROJECTINFO CLEAR issue_date');
  assert.equal(projectInfoClearCommand('Author'), 'PROJECTINFO CLEAR author');
  for (const bad of ['', 'bogus', 'issueDate', 'name value']) {
    assert.equal(projectInfoClearCommand(bad), null, JSON.stringify(bad));
  }
});

test('the status projection maps issueDate to issue_date and missing to empty', () => {
  const full = {
    name: 'Sample Tower',
    number: 'P-001',
    client: 'Acme',
    address: '12 Main Street',
    status: 'Active',
    issueDate: '2026-01-02',
    author: 'Dana',
  };
  assert.deepEqual(projectInfoValues(full), {
    name: 'Sample Tower',
    number: 'P-001',
    client: 'Acme',
    address: '12 Main Street',
    status: 'Active',
    issue_date: '2026-01-02',
    author: 'Dana',
  });
  assert.equal(projectInfoValue(full, 'issue_date'), '2026-01-02');
  assert.equal(projectInfoValue(full, 'name'), 'Sample Tower');

  for (const empty of [undefined, null, {}, { name: 42, issueDate: null }]) {
    assert.deepEqual(projectInfoValues(empty), {
      name: '',
      number: '',
      client: '',
      address: '',
      status: '',
      issue_date: '',
      author: '',
    });
    assert.equal(projectInfoValue(empty, 'name'), '');
    assert.equal(projectInfoValue(empty, 'issue_date'), '');
  }

  // The command token `issue_date` never reads a snake_case status key; the
  // host's camelCase `issueDate` is the only source.
  assert.equal(projectInfoValues({ issue_date: 'ignored' }).issue_date, '');
  assert.equal(projectInfoValue({ issueDate: '  spaced  ' }, 'issue_date'), '  spaced  ');
});

test('the current-value rows follow the seven-field order with empty values preserved', () => {
  const rows = projectInfoRows({ name: 'Sample Tower', issueDate: '2026-01-02' });
  assert.deepEqual(
    rows.map(row => row.field),
    ['name', 'number', 'client', 'address', 'status', 'issue_date', 'author'],
  );
  assert.deepEqual(
    rows.map(row => row.labelKey),
    [
      'bim.projectinfo.field.name',
      'bim.projectinfo.field.number',
      'bim.projectinfo.field.client',
      'bim.projectinfo.field.address',
      'bim.projectinfo.field.status',
      'bim.projectinfo.field.issue_date',
      'bim.projectinfo.field.author',
    ],
  );
  assert.deepEqual(
    rows.map(row => row.value),
    ['Sample Tower', '', '', '', '', '2026-01-02', ''],
  );
  assert.deepEqual(
    projectInfoRows(null).map(row => row.value),
    ['', '', '', '', '', '', ''],
  );
});

test('the panel reads the host status and dispatches SET/CLEAR through useShell', async () => {
  const source = await readModule('domains/bim/BimProjectInfo.tsx');
  assert.match(source, /export function BimProjectInfoBody\(\)/);
  assert.match(source, /useI18n\(\)/);
  assert.match(source, /useShell\(\)/);
  assert.match(source, /shell\.status\?\.projectInfo/);
  assert.match(source, /projectInfoSetCommand\(field, draft\)/);
  assert.match(source, /projectInfoClearCommand\(field\)/);
  assert.match(source, /shell\.runCommand\(command\)/);
  assert.match(source, /shell\.runCommand\(clearCommand\)/);
  // Apply requires a usable value; Clear requires a current stored value.
  assert.match(source, /disabled=\{command === null\}/);
  assert.match(source, /disabled=\{current === ''\}/);
  // The next status push is authoritative: no setStatus or optimistic draft
  // write after a dispatch.
  assert.doesNotMatch(source, /setStatus\s*\(/);
  assert.doesNotMatch(source, /runCommand\(command\);\s*setDraft/);
  assert.doesNotMatch(source, /runCommand\(clearCommand\);\s*setDraft/);
});

test('the panel carries the seven-option field select, value input and two actions', async () => {
  const source = await readModule('domains/bim/BimProjectInfo.tsx');
  assert.match(source, /className="bim-projectinfo"/);
  assert.match(source, /<select[\s\S]*?className="bim-projectinfo__field"/);
  assert.match(source, /PROJECT_INFO_FIELDS\.map/);
  assert.match(source, /PROJECT_INFO_FIELD_LABEL_KEYS\[option\]/);
  assert.match(source, /<option key=\{option\} value=\{option\}>/);
  assert.match(source, /value=\{field\}/);
  assert.match(source, /className="bim-schedule__input bim-projectinfo__input"/);
  assert.match(source, /<input[\s\S]*?type="text"/);
  assert.match(source, /value=\{draft\}/);
  assert.match(source, /setDraft\(event\.currentTarget\.value\)/);
  // Field switches seed the local draft and the status push re-seeds it.
  assert.match(source, /setField\(next\)/);
  assert.match(source, /setDraft\(values\[next\]\)/);
  assert.match(source, /useEffect\([\s\S]*?setDraft\(current\)/);
  assert.equal((source.match(/<button\b/g) ?? []).length, 2);
  assert.match(source, /className="concept-panel__action bim-projectinfo__apply"/);
  assert.match(source, /className="concept-panel__action bim-projectinfo__clear"/);
});

test('the panel renders the current-value list, empty placeholder and invalid alert', async () => {
  const source = await readModule('domains/bim/BimProjectInfo.tsx');
  assert.match(source, /projectInfoRows\(shell\.status\?\.projectInfo\)/);
  assert.match(source, /rows\.map\(row =>/);
  assert.match(source, /t\(row\.labelKey\)/);
  assert.match(source, /row\.value === ''/);
  assert.match(source, /t\('bim\.projectinfo\.empty'\)/);
  assert.match(source, /role="alert"/);
  assert.match(source, /t\(error\)/);
  // Every list placeholder is per field (seven rows), not one global "empty".
  assert.doesNotMatch(source, /rows\.length === 0/);
});

test('the component and model reference all contracted i18n keys', async () => {
  const source = await readModule('domains/bim/BimProjectInfo.tsx');
  const model = await readModule('domains/bim/project-info-model.ts');
  const combined = `${source}\n${model}`;
  for (const key of ALL_KEYS) {
    assert.ok(combined.includes(`'${key}'`), `missing i18n key ${key}`);
  }
  for (const key of ALL_KEYS.filter(key => !key.startsWith('bim.projectinfo.field.'))) {
    assert.ok(source.includes(`'${key}'`) || model.includes(`'${key}'`), `missing reference ${key}`);
  }
  assert.ok(source.includes("'bim.projectinfo.title'"));
  assert.ok(source.includes("'bim.projectinfo.hint'"));
  assert.ok(source.includes("'bim.projectinfo.field'"));
  assert.ok(source.includes("'bim.projectinfo.value'"));
  assert.ok(source.includes("'bim.projectinfo.apply'"));
  assert.ok(source.includes("'bim.projectinfo.clear'"));
  assert.ok(source.includes("'bim.projectinfo.empty'"));
  assert.ok(model.includes("'bim.projectinfo.invalid'"));
  for (const field of PROJECT_INFO_FIELDS) {
    assert.ok(model.includes(`'${PROJECT_INFO_FIELD_LABEL_KEYS[field]}'`), `missing label ${field}`);
  }
});

test('the panel and model carry no hard-coded copy, product name, I/O or status writes', async () => {
  const source = await readModule('domains/bim/BimProjectInfo.tsx');
  const model = await readModule('domains/bim/project-info-model.ts');
  for (const text of [source, model]) {
    assert.doesNotMatch(text, /[\u4e00-\u9fff]/);
    assert.doesNotMatch(text, /revit|autocad|autodesk|yacr|solidworks|archicad/i);
    assert.doesNotMatch(text, /\bfetch\s*\(|\binvoke\s*\(|XMLHttpRequest|localStorage|sessionStorage/);
    assert.doesNotMatch(text, /@tauri-apps/);
    assert.doesNotMatch(text, /shell\.status\s*(\?\.)?[\w.]*\s*=[^=]/);
    assert.doesNotMatch(text, /shell\.status\[[^\]]+\]\s*=[^=]/);
    assert.doesNotMatch(text, /Object\.assign\(shell\.status/);
  }
  // The model is pure: no imports, no I/O, no store.
  assert.doesNotMatch(model, /from ['"]|require\s*\(/);
  assert.doesNotMatch(model, /readFile|writeFile|node:fs/);
  assert.doesNotMatch(source, /readFile|writeFile|node:fs/);
});

test('the project information stylesheet stays scoped to the panel root', async () => {
  const css = await readModule('domains/bim/project-info.css');
  const stripped = css.replace(/\/\*[\s\S]*?\*\//g, '');
  const selectors = [];
  for (const chunk of stripped.split('}')) {
    const brace = chunk.indexOf('{');
    if (brace < 0) continue;
    const head = chunk.slice(0, brace).trim();
    if (head === '' || head.startsWith('@')) continue;
    for (const part of head.split(',')) selectors.push(part.trim());
  }
  assert.ok(selectors.length > 0);
  for (const selector of selectors) {
    assert.ok(selector.startsWith('.bim-projectinfo'), `unscoped selector ${selector}`);
  }
  assert.match(stripped, /\.bim-projectinfo__field\b/);
  assert.match(stripped, /\.bim-projectinfo__values\b/);
});

test('the BIM tray registers project information and the fixture follows it', async () => {
  const matches = BIM_TRAY.filter(panel => panel.id === 'bim.project_info');
  assert.equal(matches.length, 1, 'bim.project_info appears once in BIM_TRAY');
  const panel = matches[0];
  assert.equal(panel.kind, 'bimProjectInfo');
  assert.equal(panel.titleKey, 'bim.projectinfo.title');
  assert.equal(panel.pendingKey, undefined);
  const ids = BIM_TRAY.map(entry => entry.id);
  assert.ok(ids.indexOf('bim.phasing') < ids.indexOf('bim.project_info'), 'project_info follows phasing');

  const fixture = JSON.parse(await readFile(FIXTURE, 'utf8'));
  assert.deepEqual(fixture.tray, ids, 'fixture tray follows BIM_TRAY');
  assert.deepEqual(fixture.pendingTools, [], 'fixture pendingTools stays empty');
});

test('the tray kind, registry and body dispatcher accept bimProjectInfo', async () => {
  const body = await readModule('domains/ui/tray-body.tsx');
  assert.ok(body.includes("import { BimProjectInfoBody } from '../bim/BimProjectInfo.tsx';"));
  assert.ok(body.includes("case 'bimProjectInfo': return <BimProjectInfoBody />;"));
  const slots = await readModule('domains/ui/slots.ts');
  assert.ok(slots.includes("'bimProjectInfo'"), 'TrayPanelKind includes bimProjectInfo');
  const registry = await readModule('domains/ui/registry.ts');
  assert.ok(registry.includes("'bimProjectInfo'"), 'registry accepts bimProjectInfo');
});

test('the Manage > Project Settings row follows units and opens the panel through its action', async () => {
  const tab = BIM_RIBBON_TABS.find(entry => entry.id === 'bim.manage');
  assert.ok(tab, 'the Manage tab is registered');
  const settings = tab.panels.find(entry => entry.id === 'bim.project_settings');
  assert.ok(settings, 'bim.manage > bim.project_settings exists');
  const ids = settings.items.map(item => item.id);
  assert.deepEqual(ids.slice(0, 3), ['bim.units', 'bim.project_info', 'bim.phasing']);
  const matches = settings.items.filter(item => item.id === 'bim.project_info');
  assert.equal(matches.length, 1, 'bim.project_info appears once in Project Settings');
  const row = matches[0];
  assert.equal(row.labelKey, 'bim.projectinfo.title');
  assert.equal(row.icon, 'bimParameters');
  assert.ok(row.icon.startsWith('bim'), 'the row keeps a BIM color glyph');
  assert.equal(row.action, SHELL_ACTIONS.projectInfo);
  assert.equal(row.command, undefined, 'the row opens a panel, not a bare command');
  assert.equal(row.pendingKey, undefined, 'the row is live');
  assert.equal(
    BIM_RIBBON_TABS.flatMap(entry => entry.panels)
      .flatMap(panel => panel.items)
      .filter(item => item.id === 'bim.project_info').length,
    1,
    'bim.project_info ribbon row appears once',
  );

  const icons = await readModule('icons.tsx');
  const map = /const P = \{([\s\S]*?)\n\};/.exec(icons);
  assert.ok(map, 'expected the icon name map in icons.tsx');
  assert.match(map[1], /\n  bimParameters:/, 'bimParameters resolves in the icon map');
});

test('SHELL_ACTIONS.projectInfo and PANEL_ACTIONS.projectInfo focus the tray panel', () => {
  assert.equal(SHELL_ACTIONS.projectInfo, 'projectInfo');
  assert.equal(
    Object.values(SHELL_ACTIONS).filter(value => value === 'projectInfo').length,
    1,
    'the projectInfo action token is unique',
  );
  assert.equal(typeof PANEL_ACTIONS.projectInfo, 'function');
  assert.equal(
    PANEL_ACTIONS[SHELL_ACTIONS.projectInfo],
    PANEL_ACTIONS.projectInfo,
    'projectInfo resolves through the action token',
  );
  resetDomainStore();
  try {
    PANEL_ACTIONS.projectInfo();
    const snapshot = domainStoreSnapshot();
    assert.equal(snapshot.focusedPanel, 'bim.project_info');
    assert.equal(snapshot.trayHidden, false);
  } finally {
    resetDomainStore();
  }
});
