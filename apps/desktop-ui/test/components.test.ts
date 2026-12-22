// The Components panel's five actions: all are the ordinary typed selectors,
// with the block name supplied up front where the command takes one.

import assert from 'node:assert/strict';
import test from 'node:test';

import {
  componentDefineCommand,
  componentExplodeCommand,
  componentInsertCommand,
  componentMakeUniqueCommand,
  componentReplaceCommand,
  componentRowInsertCommand,
} from '../src/domains/concept/components.ts';
import { admitCommandText, setCommandCatalog } from '../src/commands/commands.ts';
import { commandTextForHost, splitCommandText } from '../src/commands/command-text.ts';
import { HOST_NAMES, readCatalog, readModule } from './helpers.ts';

setCommandCatalog(HOST_NAMES);

const LOADED = {
  documentLabel: 'fixture.dwg',
  entityCount: 3,
  loading: false,
  canOpen: true,
  canNew: true,
  canSave: true,
  canPlot: true,
  canFit: true,
  selection: { count: 3, empty: false, rows: [], mixedKeys: [] },
};

test('a listed block inserts through the typed INSERT selector', () => {
  assert.equal(componentInsertCommand('Widget'), 'INSERT Widget');
  assert.equal(componentInsertCommand('  Cabin  '), 'INSERT Cabin');
  assert.equal(componentInsertCommand(''), null);
  assert.equal(componentInsertCommand('A\nB'), null);
  assert.equal(componentInsertCommand(null), null);
});

test('a row inserts only when named, admitted and not loading', () => {
  const ready = { insertCommandAvailable: true, loading: false };
  assert.equal(componentRowInsertCommand('Widget', ready), 'INSERT Widget');
  assert.equal(componentRowInsertCommand('  Cabin Two  ', ready), 'INSERT Cabin Two');
  for (const name of ['', '   ', 'A\nB', 'A\rB', null, undefined, 7]) {
    assert.equal(componentRowInsertCommand(name, ready), null, JSON.stringify(name));
  }
  assert.equal(
    componentRowInsertCommand('Widget', { insertCommandAvailable: false, loading: false }),
    null,
  );
  assert.equal(
    componentRowInsertCommand('Widget', { insertCommandAvailable: true, loading: true }),
    null,
  );
  assert.equal(
    componentRowInsertCommand('Widget', { insertCommandAvailable: false, loading: true }),
    null,
  );
  assert.equal(componentRowInsertCommand('Widget', { insertCommandAvailable: true }), 'INSERT Widget');
});

test('creating a component uses the typed BLOCK selector', () => {
  assert.equal(componentDefineCommand('Cabin'), 'BLOCK Cabin');
  assert.equal(componentDefineCommand('  A  '), 'BLOCK A');
  assert.equal(componentDefineCommand('   '), null);
  assert.equal(componentDefineCommand(undefined), null);
});

test('make unique dispatches the bare MAKEUNIQUE selector', () => {
  // The command reads the one selected INSERT; multi-selection and nested
  // editing are not modelled, so the panel never appends a name or an id.
  assert.equal(componentMakeUniqueCommand(), 'MAKEUNIQUE');
});

test('explode dispatches the bare EXPLODE selector for the selected instances', () => {
  // The host decomposes the current selection one level (INSERT -> direct
  // members, placement baked in); the panel never appends a block name or an id.
  assert.equal(componentExplodeCommand(), 'EXPLODE');
});

test('replace selected dispatches the typed REPLACECOMPONENT selector', () => {
  assert.equal(componentReplaceCommand('Widget'), 'REPLACECOMPONENT Widget');
  assert.equal(componentReplaceCommand('  Cabin  '), 'REPLACECOMPONENT Cabin');
  // Spaces inside the block name are legal: the host takes the trimmed tail.
  assert.equal(componentReplaceCommand('Cabin Two'), 'REPLACECOMPONENT Cabin Two');
  for (const value of ['', '   ', 'A\nB', 'A\rB', null, undefined]) {
    assert.equal(componentReplaceCommand(value), null, JSON.stringify(value));
  }
});

test('the command text keeps the REPLACECOMPONENT block-name tail as typed', () => {
  for (const [typed, expected] of [
    ['REPLACECOMPONENT Widget', 'REPLACECOMPONENT Widget'],
    ['REPLACECOMPONENT Cabin Two', 'REPLACECOMPONENT Cabin Two'],
    ['replacecomponent Mixed Case', 'REPLACECOMPONENT Mixed Case'],
    ['REPLACECOMPONENT 4xM6 Bolt', 'REPLACECOMPONENT 4xM6 Bolt'],
  ]) {
    assert.equal(commandTextForHost(splitCommandText(typed), typed), expected, typed);
  }
});

test('the component actions pass chrome admission verbatim', () => {
  for (const line of [
    componentInsertCommand('Widget'),
    componentInsertCommand('Cabin Two'),
    componentDefineCommand('Cabin'),
    componentDefineCommand('My Block'),
    componentMakeUniqueCommand(),
    componentExplodeCommand(),
    componentReplaceCommand('Widget'),
    componentReplaceCommand('Cabin Two'),
  ]) {
    assert.ok(line);
    assert.deepEqual(admitCommandText(line, { status: LOADED, domain: 'concept' }), {
      kind: 'admitted',
      command: line,
      reasonKey: null,
    });
  }
});

test('the Components panel exposes Replace selected and shows the host refusal verbatim', async () => {
  const source = await readModule('domains/concept/ComponentsPanel.tsx');
  // The Replace button per block definition uses the typed builder and the
  // shared chrome admission check.
  assert.match(source, /componentReplaceCommand\(block\.name\)/);
  assert.match(source, /shell\.canCommand\('REPLACECOMPONENT'\)/);
  assert.match(source, /selectionCount\(shell\.status\?\.selection\)/);
  assert.match(source, /componentActionGates\(/);
  assert.match(source, /disabled=\{replaceDisabled\}/);
  assert.match(source, /concept\.components\.replace_no_selection/);
  assert.match(source, /concept\.components\.replace_invalid/);
  assert.match(source, /t\('concept\.components\.replace'\)/);
  // It calls the real cad_command and displays the host's own refusal sentence.
  assert.match(source, /invoke\('cad_command', \{ command \}\)/);
  assert.match(source, /refusalText\(answer, command\)/);
  assert.match(source, /role="alert"/);
});

test('the replace copy is bilingual, names no reference product and states the action', async () => {
  const keys = [
    'concept.components.replace',
    'concept.components.replace_hint',
    'concept.components.replace_no_selection',
    'concept.components.replace_invalid',
  ];
  for (const locale of ['zh-CN', 'en']) {
    const catalog = await readCatalog(locale);
    for (const key of keys) {
      assert.equal(typeof catalog[key], 'string', `${locale} is missing ${key}`);
      assert.ok(catalog[key].trim().length > 0, `${locale} ${key} is empty`);
      assert.doesNotMatch(catalog[key], /AutoCAD|2024|SolidWorks|SketchUp|Revit/i, `${locale} ${key} names a product`);
    }
  }
  const en = await readCatalog('en');
  const zh = await readCatalog('zh-CN');
  assert.match(en['concept.components.replace_hint'], /replace it with another component/i);
  assert.match(en['concept.components.replace_hint'], /attributes are kept/i);
  assert.match(zh['concept.components.replace_hint'], /替换为列表中的其他组件/);
  assert.match(zh['concept.components.replace_hint'], /原有位置与属性保持不变/);
});

test('the Components panel dispatches its three builders through the shared funnel', async () => {
  const source = await readModule('domains/concept/ComponentsPanel.tsx');
  // The three typed builders are what the panel may dispatch.
  assert.match(source, /componentRowInsertCommand\(block\.name/);
  assert.match(source, /componentDefineCommand\(name\)/);
  assert.match(source, /componentMakeUniqueCommand\(\)/);
  // Each action first asks the shared admission gate.
  assert.match(source, /shell\.canCommand\('BLOCK'\)/);
  assert.match(source, /shell\.canCommand\('INSERT'\)/);
  assert.match(source, /shell\.canCommand\('MAKEUNIQUE'\)/);
  // Each dispatch goes through the shell funnel, never a local write. The
  // Insert button, row double-click and Enter/Space share one handler, and
  // that handler is the only place the panel submits the INSERT command.
  assert.match(source, /const insertComponent = \(command: string \| null\) => \{/);
  assert.match(source, /void shell\.submitCommand\(command\)\.catch/);
  assert.equal(
    (source.match(/shell\.submitCommand\(command\)/g) ?? []).length,
    1,
    'one shared Insert submission path',
  );
  assert.equal(
    (source.match(/insertComponent\(insertCommand\)/g) ?? []).length,
    3,
    'the Insert button, double-click and Enter/Space call the same handler',
  );
  assert.match(source, /onClick=\{\(\) => insertComponent\(insertCommand\)\}/);
  assert.match(source, /onDoubleClick=\{event => \{[\s\S]*?insertComponent\(insertCommand\);/);
  assert.match(source, /onKeyDown=\{event => \{[\s\S]*?insertComponent\(insertCommand\);/);
  assert.match(source, /shell\.runCommand\(defineCommand\)/);
  assert.match(source, /shell\.runCommand\(componentMakeUniqueCommand\(\)\)/);
  // A successful create clears the name input after dispatch.
  assert.match(source, /setName\(''\)/);
});

test('the Components panel wires Explode through the shared funnel, never a direct invoke', async () => {
  const source = await readModule('domains/concept/ComponentsPanel.tsx');
  // Real gate: shared admission plus a positive host selection.
  assert.match(source, /explodeCommandAvailable: shell\.canCommand\('EXPLODE'\)/);
  assert.match(source, /shell\.canCommand\('EXPLODE'\)/);
  assert.match(source, /componentExplodeCommand\(\)/);
  assert.match(source, /shell\.submitCommand\(componentExplodeCommand\(\)\)/);
  assert.match(source, /disabled=\{!gates\.canExplode\}/);
  assert.match(source, /title=\{explodeHint\}/);
  assert.match(source, /concept\.components\.explode_no_selection/);
  assert.match(source, /concept\.components\.unavailable/);
  // Failure keeps the host's own words (a rejected funnel) and never claims success.
  assert.match(source, /const explodeSelected = \(\) => \{[\s\S]*?if \(!gates\.canExplode\) return;[\s\S]*?setExplodeError\(''\);[\s\S]*?submitCommand\(componentExplodeCommand\(\)\)\.catch/);
  assert.match(source, /concept\.components\.explode_failed/);
  assert.match(source, /role="alert"/);
  // Only the historical Replace path calls cad_command directly; Explode does not.
  assert.equal((source.match(/invoke\('cad_command'/g) ?? []).length, 1);
});

test('the explode copy is bilingual, neutral and states the action', async () => {
  const keys = [
    'concept.components.explode',
    'concept.components.explode_hint',
    'concept.components.explode_no_selection',
    'concept.components.explode_failed',
  ];
  const devCopy = /SketchUp|Trimble|AutoCAD|SolidWorks|Revit|2026|2027|未建模|尚未实现|not modelled|not modeled|not implemented|\bADR\b|\bcontract\b|\bpending\b|宿主|\bhost\b/i;
  for (const locale of ['zh-CN', 'en']) {
    const catalog = await readCatalog(locale);
    for (const key of keys) {
      assert.equal(typeof catalog[key], 'string', `${locale} is missing ${key}`);
      assert.ok(catalog[key].trim().length > 0, `${locale} ${key} is empty`);
      assert.doesNotMatch(catalog[key], devCopy, `${locale} ${key}`);
    }
  }
  const en = await readCatalog('en');
  const zh = await readCatalog('zh-CN');
  assert.equal(zh['concept.components.explode'], '分解');
  assert.equal(en['concept.components.explode'], 'Explode');
  assert.match(en['concept.components.explode_failed'], /\{reason\}/);
  assert.match(zh['concept.components.explode_failed'], /\{reason\}/);
});
