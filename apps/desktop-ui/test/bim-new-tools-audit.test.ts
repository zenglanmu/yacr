// Audit for the newer BIM tool panels: project information, assembly tools
// and mullion tools.
//
// All three panels are thin collectors over host-owned typed lines. The audit
// locks the host-aligned validation (ProjectInfo whitespace join, assembly
// create/delete token join, verbatim view name and quoted rename fields, code-point limits,
// C0/C1 control refusal, mullion extents/positive sizes and multi-space
// collapse), command construction, status projections, stable list keys,
// accessible names/tooltips/invalid states, honest disabled gates, no
// shell.status writes or I/O, no invented catalog keys, and the CSS scope /
// 22px targets / narrow-tray wrap rules.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import {
  PROJECT_INFO_FIELDS,
  PROJECT_INFO_INVALID_KEY,
  PROJECT_INFO_VALUE_MAX_CHARS,
  normalizedProjectInfoValue,
  projectInfoClearCommand,
  projectInfoField,
  projectInfoRows,
  projectInfoSetCommand,
  projectInfoValueError,
  projectInfoValues,
} from '../src/domains/bim/project-info-model.ts';
import {
  ASSEMBLY_INVALID_KEY,
  ASSEMBLY_NAME_MAX_CHARS,
  assemblyCommand,
  assemblyDeleteCommand,
  assemblyInputError,
  assemblyRenameCommand,
  assemblyRenameInputError,
  assemblyRowKey,
  assemblyRows,
  assemblyViewCommand,
  normalizedAssemblyName,
  quoteAssemblyRenameField,
} from '../src/domains/bim/assembly-tools-model.ts';
import {
  MULLION_NAME_MAX_CHARS,
  MULLION_ORIENTATIONS,
  MULLION_TOOLS_INVALID_KEY,
  MULLION_TOOLS_MAX_EXTENT,
  isMullionCoordinate,
  isMullionPositiveLength,
  mullionCommand,
  mullionDimensionsFor,
  mullionInputError,
  mullionName,
} from '../src/domains/bim/mullion-tools-model.ts';

const CJK = /[\u3400-\u4dbf\u4e00-\u9fff\u3000-\u303f\uff00-\uffef]/;
const PRODUCT = /revit|autocad|autodesk|solidworks|archicad|sketchup|yacr/i;
const IO = /\bfetch\s*\(|\binvoke\s*\(|XMLHttpRequest|localStorage|sessionStorage|@tauri-apps|readFile|writeFile|node:fs|pickFile/;
const CONTROL = /[\u0000-\u001f\u007f-\u009f]/;

const PANELS = {
  projectInfo: {
    component: 'domains/bim/BimProjectInfo.tsx',
    model: 'domains/bim/project-info-model.ts',
    css: 'domains/bim/project-info.css',
    root: '.bim-projectinfo',
    keyPrefix: 'bim.projectinfo.',
    buttons: 2,
    disabled: 2,
    inputs: 1,
    selects: 1,
    alerts: 1,
    runCommands: 2,
    invalidKey: PROJECT_INFO_INVALID_KEY,
    allowed: [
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
    ],
  },
  assembly: {
    component: 'domains/bim/BimAssemblyTools.tsx',
    model: 'domains/bim/assembly-tools-model.ts',
    css: 'domains/bim/assembly-tools.css',
    root: '.bim-assembly',
    keyPrefix: 'bim.assembly.',
    buttons: 6,
    disabled: 4,
    inputs: 2,
    selects: 0,
    alerts: 2,
    runCommands: 4,
    invalidKey: ASSEMBLY_INVALID_KEY,
    allowed: [
      'bim.assembly.title',
      'bim.assembly.hint',
      'bim.assembly.name',
      'bim.assembly.create',
      'bim.assembly.invalid',
      'bim.assembly.delete',
      'bim.assembly.view',
      'bim.assembly.empty',
      'bim.assembly.members',
      'bim.assembly.rename',
      'bim.assembly.rename_apply',
    ],
  },
  mullion: {
    component: 'domains/bim/BimMullionTools.tsx',
    model: 'domains/bim/mullion-tools-model.ts',
    css: 'domains/bim/mullion-tools.css',
    root: '.bim-mullion',
    keyPrefix: 'bim.mullion.',
    buttons: 1,
    disabled: 1,
    inputs: 1,
    selects: 1,
    alerts: 1,
    runCommands: 1,
    invalidKey: MULLION_TOOLS_INVALID_KEY,
    allowed: [
      'bim.mullion.title',
      'bim.mullion.hint',
      'bim.mullion.x',
      'bim.mullion.y',
      'bim.mullion.z',
      'bim.mullion.orientation',
      'bim.mullion.vertical',
      'bim.mullion.horizontal',
      'bim.mullion.height',
      'bim.mullion.width',
      'bim.mullion.length',
      'bim.mullion.depth',
      'bim.mullion.name',
      'bim.mullion.create',
      'bim.mullion.invalid',
    ],
  },
};

const MULLION_BASE = {
  x: '1',
  y: '-2',
  z: '3.5',
  height: '4',
  width: '+5',
  depth: '6',
  name: '',
};

function stripCodeComments(source) {
  return source
    .replace(/\/\*[\s\S]*?\*\//g, '')
    .replace(/^\s*\/\/.*$/gm, '');
}

function stripCssComments(css) {
  return css.replace(/\/\*[\s\S]*?\*\//g, '');
}

function cssRules(css) {
  const out = [];
  for (const chunk of stripCssComments(css).split('}')) {
    const open = chunk.indexOf('{');
    if (open < 0) continue;
    const selector = chunk.slice(0, open).replace(/\s+/g, ' ').trim();
    if (selector === '' || selector.startsWith('@')) continue;
    out.push({ selector, body: chunk.slice(open + 1) });
  }
  return out;
}

/** Merged declarations of every rule whose selector list contains `target`. */
function declarations(css, target) {
  const out = {};
  for (const entry of cssRules(css)) {
    const parts = entry.selector.split(',').map(part => part.trim());
    if (!parts.includes(target)) continue;
    for (const part of entry.body.split(';')) {
      const colon = part.indexOf(':');
      if (colon < 0) continue;
      out[part.slice(0, colon).trim()] = part.slice(colon + 1).replace(/\s+/g, ' ').trim();
    }
  }
  return out;
}

function px(value, selector, property) {
  const number = Number.parseFloat(value ?? '');
  assert.ok(Number.isFinite(number), `${selector} has no numeric ${property} (got ${value})`);
  return number;
}

function tags(source, name) {
  return source.match(new RegExp(`<${name}\\b[^>]*>`, 'g')) ?? [];
}

test('project info SET aligns with the host parser whitespace join and code-point limit', () => {
  assert.equal(PROJECT_INFO_VALUE_MAX_CHARS, 256);
  assert.equal(normalizedProjectInfoValue('  A   B  '), 'A B');
  assert.equal(normalizedProjectInfoValue('A\u00a0\u3000B'), 'A B');
  assert.equal(normalizedProjectInfoValue('"Quoted"   value'), '"Quoted" value');
  assert.equal(projectInfoSetCommand(' ISSUE_DATE ', '  2026   01  02 '), 'PROJECTINFO SET issue_date 2026 01 02');
  assert.equal(projectInfoSetCommand('issueDate', '2026'), null);
  assert.equal(projectInfoClearCommand(' ISsue_Date '), 'PROJECTINFO CLEAR issue_date');
  // The host parser collapses before counting, so raw >256 can still fit.
  const collapsedMax = `${'a'.repeat(200)}${' '.repeat(20)}${'b'.repeat(55)}`;
  assert.equal(normalizedProjectInfoValue(collapsedMax), `${'a'.repeat(200)} ${'b'.repeat(55)}`);
  assert.equal(
    projectInfoSetCommand('name', collapsedMax),
    `PROJECTINFO SET name ${'a'.repeat(200)} ${'b'.repeat(55)}`,
  );
  assert.equal(normalizedProjectInfoValue('a'.repeat(PROJECT_INFO_VALUE_MAX_CHARS + 1)), null);
  assert.equal(normalizedProjectInfoValue('\u{1F600}'.repeat(PROJECT_INFO_VALUE_MAX_CHARS)), '\u{1F600}'.repeat(PROJECT_INFO_VALUE_MAX_CHARS));
  assert.equal(normalizedProjectInfoValue('\u{1F600}'.repeat(PROJECT_INFO_VALUE_MAX_CHARS + 1)), null);
  for (const value of ['', '   ', '\u0000', 'A\u001fB', 'A\u007fB', 'A\u0080B', 'A\tB', 'A\nB', 'A\rB', 'A\u009fB']) {
    assert.ok(CONTROL.test(value) || value.trim() === '', JSON.stringify(value));
    assert.equal(normalizedProjectInfoValue(value), null, JSON.stringify(value));
  }
  assert.equal(projectInfoValueError('   '), PROJECT_INFO_INVALID_KEY);
  assert.equal(projectInfoValueError('A   B'), null);
  for (const field of PROJECT_INFO_FIELDS) {
    assert.equal(projectInfoField(field.toUpperCase()), field);
    assert.equal(projectInfoClearCommand(field), `PROJECTINFO CLEAR ${field}`);
  }
  assert.equal(projectInfoField('issueDate'), null);
});

test('project info status maps issueDate and tolerates missing blocks', () => {
  assert.equal(projectInfoValues({ issueDate: '2026-01-02' }).issue_date, '2026-01-02');
  assert.equal(projectInfoValues({ issue_date: 'ignored' }).issue_date, '');
  for (const info of [undefined, null, {}, { name: 42, issueDate: null }, []]) {
    const values = projectInfoValues(info);
    assert.deepEqual(Object.keys(values), [...PROJECT_INFO_FIELDS]);
    assert.ok(Object.values(values).every(value => value === ''));
  }
  const rows = projectInfoRows({ name: 'Tower', author: 'Dana' });
  assert.deepEqual(rows.map(row => row.field), [...PROJECT_INFO_FIELDS]);
  assert.equal(rows.find(row => row.field === 'name').value, 'Tower');
  assert.equal(rows.find(row => row.field === 'author').value, 'Dana');
});

test('assembly create/delete/view/rename commands match the host token join and quoted grammar', () => {
  assert.equal(ASSEMBLY_NAME_MAX_CHARS, 64);
  assert.equal(assemblyCommand('  Tower    A  '), 'ASSEMBLY Tower A');
  assert.equal(assemblyCommand('"Tower A"'), 'ASSEMBLY "Tower A"');
  assert.equal(assemblyCommand('a'.repeat(ASSEMBLY_NAME_MAX_CHARS)), `ASSEMBLY ${'a'.repeat(ASSEMBLY_NAME_MAX_CHARS)}`);
  assert.equal(assemblyCommand('a'.repeat(ASSEMBLY_NAME_MAX_CHARS + 1)), null);
  assert.equal(normalizedAssemblyName('\u{1F600}'.repeat(ASSEMBLY_NAME_MAX_CHARS)), '\u{1F600}'.repeat(ASSEMBLY_NAME_MAX_CHARS));
  assert.equal(normalizedAssemblyName('\u{1F600}'.repeat(ASSEMBLY_NAME_MAX_CHARS + 1)), null);
  assert.equal(assemblyDeleteCommand('  Tower A  '), 'ASSEMBLYDELETE Tower A');
  // The typed delete parser collapses runs: a stored multi-space name must
  // not be rewritten into another assembly's name.
  assert.equal(assemblyDeleteCommand('Tower  A'), null);
  assert.equal(assemblyDeleteCommand('Tower\tA'), null);
  // ASSEMBLYVIEW keeps the stored name verbatim (trimmed, unquoted, inner
  // spacing preserved) and lets the host's rest-join parser match it.
  assert.equal(assemblyViewCommand('  Tower A  '), 'ASSEMBLYVIEW Tower A');
  assert.equal(assemblyViewCommand('Tower  A'), 'ASSEMBLYVIEW Tower  A');
  assert.equal(assemblyViewCommand('A"B'), 'ASSEMBLYVIEW A"B');
  assert.equal(assemblyViewCommand(''), null);
  assert.equal(assemblyViewCommand('   '), null);
  assert.equal(assemblyViewCommand('a'.repeat(ASSEMBLY_NAME_MAX_CHARS + 1)), null);
  assert.equal(assemblyRenameCommand(' Tower  A ', ' New  Name '), 'ASSEMBLYRENAME "Tower  A" "New  Name"');
  assert.equal(assemblyRenameCommand('Old', 'Old'), null);
  assert.equal(assemblyRenameCommand('  Old  ', 'Old'), null);
  assert.equal(assemblyRenameInputError('Old', 'Old'), ASSEMBLY_INVALID_KEY);
  assert.equal(assemblyRenameInputError('Old', 'New'), null);
  assert.equal(quoteAssemblyRenameField('A"B\\C D'), '"A\\"B\\\\C D"');
  assert.equal(quoteAssemblyRenameField(''), '""');
  for (const bad of ['', '   ', 'bad\nname', 'bad\tname', 'bad\u0000name', 'bad\u007fname', 'bad\u0085name', 'bad\u009fname']) {
    assert.ok(CONTROL.test(bad) || bad.trim() === '', JSON.stringify(bad));
    assert.equal(assemblyCommand(bad), null, JSON.stringify(bad));
    assert.equal(assemblyDeleteCommand(bad), null, JSON.stringify(bad));
    assert.equal(assemblyViewCommand(bad), null, JSON.stringify(bad));
    assert.equal(assemblyRenameCommand('Old', bad), null, JSON.stringify(bad));
    assert.equal(assemblyInputError(bad), ASSEMBLY_INVALID_KEY, JSON.stringify(bad));
  }
});

test('assembly rows preserve stored spacing, sanitize counts and keep stable keys', () => {
  const rows = assemblyRows([
    { name: '  Tower  A  ', memberCount: 2 },
    { name: 'Tower  B', memberCount: 1.5 },
    { name: 'A"B\\C', memberCount: 3 },
    { name: 'Huge', memberCount: Number.MAX_SAFE_INTEGER + 1 },
    { name: '  ', memberCount: 4 },
    { name: 'bad\nname', memberCount: 5 },
    { name: 12, memberCount: 6 },
    null,
    [],
  ]);
  assert.deepEqual(rows, [
    { name: 'Tower  A', memberCount: 2 },
    { name: 'Tower  B', memberCount: 0 },
    { name: 'A"B\\C', memberCount: 3 },
    { name: 'Huge', memberCount: 0 },
  ]);
  for (const raw of [undefined, null, 'assemblies', 42, {}, { length: 1 }]) {
    assert.deepEqual(assemblyRows(raw), [], JSON.stringify(raw));
  }
  assert.equal(assemblyRowKey(rows, 0), '0:Tower  A');
  assert.equal(assemblyRowKey(rows, 1), '0:Tower  B');
  assert.equal(assemblyRowKey([], 0), '');
  const duplicate = [
    { name: 'Tower', memberCount: 1 },
    { name: 'Tower', memberCount: 2 },
    { name: '1:Tower', memberCount: 0 },
  ];
  assert.equal(assemblyRowKey(duplicate, 0), '0:Tower');
  assert.equal(assemblyRowKey(duplicate, 1), '1:Tower');
  assert.equal(assemblyRowKey(duplicate, 2), '0:1:Tower');
  assert.notEqual(assemblyRowKey(duplicate, 0), assemblyRowKey(duplicate, 2));
  // Deleting an unrelated earlier row keeps the remaining key stable.
  assert.equal(assemblyRowKey([duplicate[0], duplicate[2]], 1), '0:1:Tower');
  // A multi-space stored row can still be renamed through the quoted grammar,
  // but its delete action stays disabled instead of targeting "Tower A".
  assert.equal(assemblyDeleteCommand(rows[0].name), null);
  assert.equal(assemblyRenameCommand(rows[0].name, 'Tower A'), 'ASSEMBLYRENAME "Tower  A" "Tower A"');
});

test('mullion validation matches the host extents, decimal grammar and name join', () => {
  assert.equal(MULLION_TOOLS_MAX_EXTENT, 1_000_000);
  assert.equal(MULLION_NAME_MAX_CHARS, 64);
  assert.deepEqual([...MULLION_ORIENTATIONS], ['vertical', 'horizontal']);
  assert.deepEqual(
    mullionDimensionsFor('vertical').map(field => field.key),
    ['height', 'width', 'depth'],
  );
  assert.deepEqual(
    mullionDimensionsFor('horizontal').map(field => field.key),
    ['length', 'height', 'depth'],
  );
  assert.deepEqual(
    mullionDimensionsFor('vertical').map(field => field.labelKey),
    ['bim.mullion.height', 'bim.mullion.width', 'bim.mullion.depth'],
  );
  assert.deepEqual(
    mullionDimensionsFor('horizontal').map(field => field.labelKey),
    ['bim.mullion.length', 'bim.mullion.height', 'bim.mullion.depth'],
  );
  assert.equal(mullionCommand(MULLION_BASE), 'MULLION 1 -2 3.5 4 +5 6');
  assert.equal(
    mullionCommand({ ...MULLION_BASE, orientation: 'vertical' }),
    'MULLION 1 -2 3.5 4 +5 6',
  );
  assert.equal(
    mullionCommand({
      x: '1',
      y: '-2',
      z: '3.5',
      orientation: 'horizontal',
      length: '7',
      height: '4',
      depth: '6',
      name: '',
    }),
    'MULLIONH 1 -2 3.5 7 4 6',
  );
  // Each orientation reads only its own dimension set; the other key is ignored.
  assert.equal(
    mullionCommand({ ...MULLION_BASE, length: '999' }),
    'MULLION 1 -2 3.5 4 +5 6',
  );
  assert.equal(
    mullionCommand({
      ...MULLION_BASE,
      orientation: 'horizontal',
      length: '7',
      height: '4',
      depth: '6',
      width: '999',
    }),
    'MULLIONH 1 -2 3.5 7 4 6',
  );
  assert.equal(mullionCommand({ ...MULLION_BASE, orientation: 'diagonal' }), null);
  assert.equal(
    mullionInputError({ ...MULLION_BASE, orientation: 'horizontal', length: '0' }),
    MULLION_TOOLS_INVALID_KEY,
  );
  assert.equal(
    mullionInputError({
      x: '', y: '', z: '', orientation: 'horizontal',
      length: '', height: '', width: '', depth: '', name: '',
    }),
    null,
  );
  assert.equal(
    mullionCommand({ ...MULLION_BASE, name: '  Corner   Post  ' }),
    'MULLION 1 -2 3.5 4 +5 6 Corner Post',
  );
  assert.equal(
    mullionCommand({ ...MULLION_BASE, name: 'Corner\u00a0Post' }),
    'MULLION 1 -2 3.5 4 +5 6 Corner Post',
  );
  assert.equal(
    mullionCommand({ ...MULLION_BASE, name: '"Corner  Post"' }),
    'MULLION 1 -2 3.5 4 +5 6 "Corner Post"',
  );
  assert.equal(mullionName('\u{1F600}'.repeat(MULLION_NAME_MAX_CHARS)), '\u{1F600}'.repeat(MULLION_NAME_MAX_CHARS));
  assert.equal(mullionName('\u{1F600}'.repeat(MULLION_NAME_MAX_CHARS + 1)), null);
  for (const bad of ['', '   ', 'A\u0000B', 'A\tB', 'A\nB', 'A\u007fB', 'A\u0080B', 'A\u009fB']) {
    assert.ok(CONTROL.test(bad) || bad.trim() === '', JSON.stringify(bad));
    assert.equal(mullionName(bad), null, JSON.stringify(bad));
  }
  assert.equal(mullionCommand({ ...MULLION_BASE, name: 'A\u0000B' }), null);
  assert.equal(mullionCommand({ ...MULLION_BASE, name: 'a'.repeat(MULLION_NAME_MAX_CHARS + 1) }), null);
  assert.equal(isMullionCoordinate('1000000'), true);
  assert.equal(isMullionCoordinate('-1000000'), true);
  assert.equal(isMullionCoordinate('1000000.0001'), false);
  assert.equal(isMullionCoordinate('-1000000.0001'), false);
  assert.equal(isMullionCoordinate('1e3'), false);
  assert.equal(isMullionCoordinate('.5'), false);
  assert.equal(isMullionCoordinate('1.'), false);
  assert.equal(isMullionCoordinate(' 1 '), true);
  for (const bad of ['NaN', 'Infinity', '-Infinity', '+', '-', '1 2', '0x10', '1,5', '1_000', '9'.repeat(400)]) {
    assert.equal(isMullionCoordinate(bad), false, JSON.stringify(bad));
  }
  assert.equal(isMullionPositiveLength('0.0001'), true);
  assert.equal(isMullionPositiveLength('1000000'), true);
  assert.equal(isMullionPositiveLength('1000000.0001'), false);
  for (const bad of ['0', '-0', '+0', '-1', 'NaN', 'Infinity', '1e3', '']) {
    assert.equal(isMullionPositiveLength(bad), false, JSON.stringify(bad));
  }
  for (const field of ['x', 'y', 'z']) {
    assert.equal(mullionCommand({ ...MULLION_BASE, [field]: '1000000.0001' }), null, field);
  }
  for (const field of ['height', 'width', 'depth']) {
    for (const bad of ['0', '-0', '-1', '1000000.0001']) {
      assert.equal(mullionCommand({ ...MULLION_BASE, [field]: bad }), null, `${field}=${bad}`);
    }
  }
  const empty = { x: '', y: '', z: '', height: '', width: '', depth: '', name: '' };
  assert.equal(mullionInputError(empty), null);
  assert.equal(mullionInputError({ ...empty, name: '   ' }), null);
  assert.equal(mullionInputError({ ...empty, name: 'Post' }), MULLION_TOOLS_INVALID_KEY);
  assert.equal(mullionInputError({ ...empty, x: '1' }), MULLION_TOOLS_INVALID_KEY);
  assert.equal(mullionInputError({ ...MULLION_BASE, name: 'Post' }), null);
  assert.equal(mullionInputError({ ...MULLION_BASE, name: 'a'.repeat(65) }), MULLION_TOOLS_INVALID_KEY);
});

test('every input, select and button exposes a name, tooltip, invalid state and honest gate', async () => {
  for (const [name, panel] of Object.entries(PANELS)) {
    const source = await readModule(panel.component);
    const buttons = tags(source, 'button');
    assert.equal(buttons.length, panel.buttons, `${name} button count`);
    for (const button of buttons) {
      assert.match(button, /type="button"/, `${name}: button must not submit`);
      assert.match(button, /aria-label=/, `${name}: button lacks aria-label`);
      assert.match(button, /title=/, `${name}: button lacks title`);
    }
    assert.equal((source.match(/disabled=/g) ?? []).length, panel.disabled, `${name} disabled gate count`);
    const inputs = tags(source, 'input');
    assert.equal(inputs.length, panel.inputs, `${name} input count`);
    for (const input of inputs) {
      assert.match(input, /type="text"/, `${name}: input type`);
      assert.match(input, /title=/, `${name}: input lacks title`);
      assert.match(input, /aria-label=/, `${name}: input lacks aria-label`);
      assert.match(input, /aria-invalid=/, `${name}: input lacks aria-invalid`);
    }
    const selects = tags(source, 'select');
    assert.equal(selects.length, panel.selects, `${name} select count`);
    for (const select of selects) {
      assert.match(select, /title=/, `${name}: select lacks title`);
      assert.match(select, /aria-label=/, `${name}: select lacks aria-label`);
    }
    assert.equal((source.match(/role="alert"/g) ?? []).length, panel.alerts, `${name} alert count`);
    assert.equal((source.match(/shell\.runCommand\(/g) ?? []).length, panel.runCommands, name);
    assert.ok(source.includes(`t('${panel.invalidKey}')`), `${name} gates use the invalid key`);
    assert.equal((source.match(/aria-invalid=/g) ?? []).length, panel.inputs, `${name} aria-invalid count`);
    assert.match(source, /disabled=\{command === null\}/, `${name}: create/apply gate`);
  }
});

test('project info component stays quiet until edited and anchors its select, rows and actions', async () => {
  const source = await readModule('domains/bim/BimProjectInfo.tsx');
  assert.match(source, /const showError = error !== null && draft !== current/);
  assert.match(source, /aria-invalid=\{showError \? true : undefined\}/);
  assert.match(source, /\{error !== null && draft !== current \? \(/);
  assert.match(source, /title=\{command === null \? t\('bim\.projectinfo\.invalid'\) : t\('bim\.projectinfo\.apply'\)\}/);
  assert.match(source, /aria-label=\{t\('bim\.projectinfo\.apply'\)\}/);
  assert.match(source, /disabled=\{command === null\}/);
  assert.match(source, /title=\{t\('bim\.projectinfo\.clear'\)\}/);
  assert.match(source, /aria-label=\{t\('bim\.projectinfo\.clear'\)\}/);
  assert.match(source, /disabled=\{current === ''\}/);
  assert.match(source, /projectInfoSetCommand\(field, draft\)/);
  assert.match(source, /projectInfoClearCommand\(field\)/);
  assert.match(source, /shell\.runCommand\(command\)/);
  assert.match(source, /shell\.runCommand\(clearCommand\)/);
  assert.match(source, /projectInfoRows\(shell\.status\?\.projectInfo\)/);
  assert.match(source, /<option key=\{option\} value=\{option\}>/);
  assert.match(source, /key=\{row\.field\}/);
  assert.match(source, /aria-label=\{t\('bim\.projectinfo\.title'\)\}/);
  // No optimistic draft write after a dispatch.
  assert.doesNotMatch(source, /runCommand\((?:command|clearCommand)\);\s*setDraft/);
});

test('assembly component keys rows stably, edits inline and keeps rename quiet until changed', async () => {
  const source = await readModule('domains/bim/BimAssemblyTools.tsx');
  assert.match(source, /const showError = error !== null && name !== ''/);
  assert.match(source, /aria-invalid=\{showError \? true : undefined\}/);
  assert.match(source, /const rowKey = assemblyRowKey\(rows, index\)/);
  assert.match(source, /const editing = renameTarget === rowKey/);
  assert.match(source, /<li className="bim-assembly__item" key=\{rowKey\}>/);
  assert.doesNotMatch(source, /key=\{[^}]*index/);
  assert.match(source, /setRenameTarget\(rowKey\)/);
  assert.match(source, /setRenameDraft\(row\.name\)/);
  assert.match(source, /assemblyDeleteCommand\(row\.name\)/);
  assert.match(source, /disabled=\{deleteCommand === null\}/);
  assert.match(source, /const viewCommand = assemblyViewCommand\(row\.name\)/);
  assert.match(source, /className="bim-assembly__view"/);
  assert.match(source, /title=\{t\('bim\.assembly\.view'\)\}/);
  assert.match(source, /aria-label=\{t\('bim\.assembly\.view'\)\}/);
  assert.match(source, /disabled=\{viewCommand === null\}/);
  assert.match(source, /if \(viewCommand !== null\) shell\.runCommand\(viewCommand\)/);
  assert.match(source, /assemblyRenameCommand\(row\.name, renameDraft\)/);
  assert.match(source, /disabled=\{renameCommand === null\}/);
  assert.match(source, /const renameShowError = renameError !== null && renameDraft\.trim\(\) !== row\.name/);
  assert.match(source, /aria-invalid=\{renameShowError \? true : undefined\}/);
  assert.match(source, /renameError !== null && renameDraft\.trim\(\) !== row\.name \? \(/);
  assert.match(source, /event\.key === 'Enter'/);
  assert.match(source, /event\.key === 'Escape'/);
  assert.match(source, /autoFocus/);
  assert.match(source, /title=\{t\('bim\.assembly\.delete'\)\}/);
  assert.match(source, /aria-label=\{t\('bim\.assembly\.delete'\)\}/);
  assert.match(source, /title=\{t\('bim\.assembly\.rename_apply'\)\}/);
  assert.match(source, /aria-label=\{t\('bim\.assembly\.rename_apply'\)\}/);
  assert.match(source, /title=\{t\('tool\.cancel'\)\}/);
  assert.match(source, /aria-label=\{t\('tool\.cancel'\)\}/);
  assert.match(source, /rows\.length === 0/);
  assert.match(source, /className="concept-panel__hint bim-assembly__empty"/);
  assert.match(source, /setName\(event\.currentTarget\.value\)/);
  assert.match(source, /setRenameDraft\(event\.currentTarget\.value\)/);
  assert.doesNotMatch(source, /setRows|setAssemblies|setSelection/);
});

test('mullion component selects orientation, renders dynamic dimensions and gates create', async () => {
  const source = await readModule('domains/bim/BimMullionTools.tsx');
  // Shared field helper keeps title/aria-label/aria-invalid and decimal input.
  assert.match(source, /aria-invalid=\{invalid \? true : undefined\}/);
  assert.match(source, /title=\{label\}/);
  assert.match(source, /aria-label=\{label\}/);
  assert.match(source, /inputMode=\{inputMode \?\? 'decimal'\}/);
  // Orientation state defaults to vertical and drives the dimension table.
  assert.match(source, /const \[orientation, setOrientation\] = useState<MullionOrientation>\('vertical'\)/);
  assert.match(source, /const \[dimensions, setDimensions\] = useState<Record<MullionDimensionKey, string>>\(\{/);
  assert.match(source, /height: '',\s*width: '',\s*length: '',\s*depth: ''/);
  assert.match(source, /const dimensionFields = mullionDimensionsFor\(orientation\)/);
  assert.match(source, /const input = \{ x, y, z, orientation, \.\.\.dimensions, name \}/);
  assert.match(source, /const command = mullionCommand\(input\)/);
  assert.match(source, /const error = mullionInputError\(input\)/);
  // Orientation select: vertical/horizontal options and the switching handler.
  assert.match(source, /<select/);
  assert.match(source, /className="bim-mullion__orientation"/);
  assert.match(source, /value=\{orientation\}/);
  assert.match(source, /title=\{t\('bim\.mullion\.orientation'\)\}/);
  assert.match(source, /aria-label=\{t\('bim\.mullion\.orientation'\)\}/);
  assert.match(source, /<option value="vertical">\{t\('bim\.mullion\.vertical'\)\}<\/option>/);
  assert.match(source, /<option value="horizontal">\{t\('bim\.mullion\.horizontal'\)\}<\/option>/);
  assert.match(source, /onChange=\{event => changeOrientation\(event\.currentTarget\.value as MullionOrientation\)\}/);
  const switchBlock = /const changeOrientation = [\s\S]*?\n  \};/.exec(source)?.[0] ?? '';
  assert.match(switchBlock, /setOrientation\(next\)/, 'orientation switch updates state');
  assert.match(
    switchBlock,
    /setDimensions\(\{ height: '', width: '', length: '', depth: '' \}\)/,
    'orientation switch clears orientation-specific sizes',
  );
  assert.doesNotMatch(
    switchBlock,
    /setX\(|setY\(|setZ\(|setName\(/,
    'orientation switch keeps the position and name drafts',
  );
  // Dynamic dimension fields: labels/values/invalid/onChange come from the
  // orientation table instead of fixed height/width/depth fields.
  assert.match(source, /\{dimensionFields\.map\(field => \(/);
  assert.match(source, /key=\{field\.key\}/);
  assert.match(source, /label=\{t\(field\.labelKey\)\}/);
  assert.match(source, /value=\{dimensions\[field\.key\]\}/);
  assert.match(
    source,
    /onChange=\{value => setDimensions\(previous => \(\{ \.\.\.previous, \[field\.key\]: value \}\)\)\}/,
  );
  assert.match(source, /invalid=\{typed && !isMullionPositiveLength\(dimensions\[field\.key\]\)\}/);
  assert.doesNotMatch(source, /isMullionPositiveLength\(height\)/);
  assert.doesNotMatch(source, /isMullionPositiveLength\(width\)/);
  assert.doesNotMatch(source, /isMullionPositiveLength\(depth\)/);
  // Fixed coordinates, typed detection, optional name and name validation.
  for (const axis of ['x', 'y', 'z']) {
    assert.match(source, new RegExp(`invalid=\\{typed && !isMullionCoordinate\\(${axis}\\)\\}`), axis);
  }
  assert.match(
    source,
    /const typed = anyTyped\(\s*x,\s*y,\s*z,\s*\.\.\.dimensionFields\.map\(field => dimensions\[field\.key\]\),\s*name,\s*\)/,
  );
  assert.match(source, /const nameInvalid = name\.trim\(\) !== '' && mullionName\(name\) === null/);
  assert.match(source, /inputMode="text"/);
  assert.match(source, /name\s+invalid=\{nameInvalid\}/);
  // Create gate, single dispatch and the retained alert.
  assert.match(source, /title=\{command === null[\s\S]*?t\('bim\.mullion\.invalid'\)[\s\S]*?t\('bim\.mullion\.create'\)\}/);
  assert.match(source, /aria-label=\{t\('bim\.mullion\.create'\)\}/);
  assert.match(source, /disabled=\{command === null\}/);
  assert.match(source, /if \(command !== null\) shell\.runCommand\(command\)/);
  assert.match(source, /role="alert"/);
  assert.match(source, /t\(error\)/);
  assert.doesNotMatch(source, /<form\b|onSubmit=|onKeyDown=|<ul\b|<li\b/);
  assert.equal((source.match(/role="alert"/g) ?? []).length, 1);
  assert.equal((source.match(/<input\b/g) ?? []).length, 1);
  assert.equal((source.match(/<button\b/g) ?? []).length, 1);
  assert.equal((source.match(/<select\b/g) ?? []).length, 1);
  assert.equal((source.match(/<option\b/g) ?? []).length, 2);
});

test('panels stay pure, status-free, product-free and add no catalog keys', async () => {
  const catalogs = {
    'zh-CN': await readCatalog('zh-CN'),
    en: await readCatalog('en'),
  };
  for (const [name, panel] of Object.entries(PANELS)) {
    const source = await readModule(panel.component);
    const model = await readModule(panel.model);
    for (const text of [source, model]) {
      assert.doesNotMatch(text, IO, `${name} reaches I/O`);
      assert.doesNotMatch(text, CJK, `${name} carries hard-coded CJK`);
      assert.doesNotMatch(text, PRODUCT, `${name} names a product`);
      assert.doesNotMatch(text, /\bTODO\b|\bFIXME\b|\bHACK\b|\bXXX\b/, `${name} has a developer note`);
      assert.doesNotMatch(
        text,
        /shell\.status\s*=(?!=)|shell\.status\.\w+\s*=(?!=)|shell\.status\s*\[[^\]]*\]\s*=(?!=)|Object\.assign\(shell\.status/,
        `${name} writes shell.status`,
      );
      assert.doesNotMatch(text, /\bsetStatus\s*\(/, `${name} writes status`);
    }
    assert.doesNotMatch(model, /from ['"]|require\s*\(/, `${name} model imports something`);
    assert.doesNotMatch(source, /\bsetError\s*\(|\bsetSuccess\s*\(/, `${name} owns the error channel`);

    const text = `${stripCodeComments(source)}\n${stripCodeComments(model)}`;
    const referenced = new Set(
      [...text.matchAll(/\bbim\.[a-z0-9_]+\.[a-z0-9_]+(?:\.[a-z0-9_]+)?\b/g)].map(match => match[0]),
    );
    assert.ok(referenced.size > 0, `${name} references no key`);
    const allowed = new Set(panel.allowed);
    for (const key of referenced) {
      assert.ok(key.startsWith(panel.keyPrefix), `${name} borrowed another panel's key: ${key}`);
      assert.ok(allowed.has(key), `${name} invented a key: ${key}`);
      for (const locale of ['zh-CN', 'en']) {
        const copy = catalogs[locale][key];
        assert.equal(typeof copy, 'string', `${name} ${locale} missing key ${key}`);
        assert.ok(copy.trim().length > 0, `${name} ${locale} empty key ${key}`);
      }
    }
    // Every allowed key is registered in both catalogs (no new keys, no
    // hard-coded catalog totals).
    for (const key of panel.allowed) {
      for (const locale of ['zh-CN', 'en']) {
        assert.equal(typeof catalogs[locale][key], 'string', `${name} ${locale} missing ${key}`);
        assert.ok(catalogs[locale][key].trim().length > 0, `${name} ${locale} empty ${key}`);
      }
    }
  }
});

test('stylesheets stay scoped, wrap in a narrow tray and keep 22px targets', async () => {
  for (const [name, panel] of Object.entries(PANELS)) {
    const css = await readModule(panel.css);
    const entries = cssRules(css);
    assert.ok(entries.length > 0, `${name} has no rules`);
    for (const entry of entries) {
      for (const part of entry.selector.split(',')) {
        assert.ok(
          part.trim().startsWith(panel.root),
          `${name} selector escaped ${panel.root}: ${part.trim()}`,
        );
      }
    }
    const root = declarations(css, panel.root);
    assert.equal(root['min-width'], '0', `${name} root min-width`);
    assert.equal(root['max-width'], '100%', `${name} root max-width`);
    const fields = declarations(css, `${panel.root}__fields`);
    assert.equal(fields['flex-wrap'], 'wrap', `${name} fields wrap`);
    assert.equal(fields['min-width'], '0', `${name} fields min-width`);
    assert.equal(fields['max-width'], '100%', `${name} fields max-width`);
    const field = declarations(css, `${panel.root}__field`);
    assert.equal(field['min-width'], '0', `${name} field min-width`);
    assert.equal(field['max-width'], '100%', `${name} field max-width`);
    const error = declarations(css, `${panel.root}__error`);
    assert.equal(error['overflow-wrap'], 'anywhere', `${name} error wraps`);
  }

  const projectCss = await readModule(PANELS.projectInfo.css);
  for (const selector of ['.bim-projectinfo__field', '.bim-projectinfo__input']) {
    const decl = declarations(projectCss, selector);
    assert.ok(px(decl.height, selector, 'height') >= 22, `${selector} height >= 22px`);
    assert.equal(decl['max-width'], '100%', `${selector} max-width`);
    assert.equal(decl['min-width'], '0', `${selector} min-width`);
    assert.equal(decl['box-sizing'], 'border-box', `${selector} box-sizing`);
  }
  for (const selector of ['.bim-projectinfo__field-wrap', '.bim-projectinfo__input-wrap', '.bim-projectinfo__actions', '.bim-projectinfo__values']) {
    const decl = declarations(projectCss, selector);
    assert.equal(decl['min-width'], '0', `${selector} min-width`);
    assert.equal(decl['max-width'], '100%', `${selector} max-width`);
  }
  assert.equal(declarations(projectCss, '.bim-projectinfo__actions')['flex-wrap'], 'wrap');

  const assemblyCss = await readModule(PANELS.assembly.css);
  const assemblyInput = declarations(assemblyCss, '.bim-assembly__field .bim-assembly__name');
  assert.ok(px(assemblyInput.height, '.bim-assembly__field .bim-assembly__name', 'height') >= 22, 'assembly name input height >= 22px');
  assert.equal(assemblyInput['max-width'], '100%');
  assert.equal(assemblyInput['min-width'], '0');
  const list = declarations(assemblyCss, '.bim-assembly__list');
  assert.equal(list['min-width'], '0');
  assert.equal(list['max-width'], '100%');
  const item = declarations(assemblyCss, '.bim-assembly__item');
  assert.equal(item['min-width'], '0');
  assert.equal(item['flex-wrap'], 'wrap');
  assert.ok(px(item['min-height'], '.bim-assembly__item', 'min-height') >= 22);
  for (const selector of ['.bim-assembly__delete', '.bim-assembly__view', '.bim-assembly__rename', '.bim-assembly__rename-apply', '.bim-assembly__rename-cancel']) {
    const decl = declarations(assemblyCss, selector);
    assert.ok(px(decl['min-width'], selector, 'min-width') >= 22, `${selector} min-width >= 22px`);
    assert.ok(px(decl['min-height'], selector, 'min-height') >= 22, `${selector} min-height >= 22px`);
  }
  const viewButton = declarations(assemblyCss, '.bim-assembly__view');
  assert.equal(viewButton['max-width'], '100%');
  assert.equal(viewButton['overflow-wrap'], 'anywhere');
  const renameInput = declarations(assemblyCss, '.bim-assembly__rename-input');
  assert.equal(renameInput['min-width'], '0');
  assert.equal(renameInput['max-width'], '100%');
  assert.ok(px(renameInput['min-height'], '.bim-assembly__rename-input', 'min-height') >= 22);
  assert.equal(declarations(assemblyCss, '.bim-assembly__rename-editor')['flex-wrap'], 'wrap');
  assert.equal(declarations(assemblyCss, '.bim-assembly__empty')['overflow-wrap'], 'anywhere');

  const mullionCss = await readModule(PANELS.mullion.css);
  const numeric = declarations(mullionCss, '.bim-mullion__field .bim-mullion__input');
  assert.ok(px(numeric.height, '.bim-mullion__field .bim-mullion__input', 'height') >= 22);
  assert.equal(numeric['max-width'], '100%');
  assert.equal(numeric['min-width'], '0');
  const nameInput = declarations(mullionCss, '.bim-mullion__field--name .bim-mullion__input');
  assert.equal(nameInput['max-width'], '100%');
  assert.equal(nameInput['min-width'], '0');
  assert.ok(
    Number.parseFloat(nameInput.width) > Number.parseFloat(numeric.width),
    'mullion name input is wider than a numeric input',
  );

  // Shared dock action buttons already keep a 24px minimum hit target; the
  // panel stylesheets never shrink them.
  const dockCss = await readModule('domains/bim/dock.css');
  const action = declarations(dockCss, '.bim-dock .concept-panel__action');
  assert.ok(px(action['min-height'], '.bim-dock .concept-panel__action', 'min-height') >= 24);
});
