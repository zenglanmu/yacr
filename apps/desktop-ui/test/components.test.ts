// The Components panel's four actions: all are the ordinary typed selectors,
// with the block name supplied up front where the command takes one.

import assert from 'node:assert/strict';
import test from 'node:test';

import {
  componentDefineCommand,
  componentInsertCommand,
  componentMakeUniqueCommand,
  componentReplaceCommand,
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
  const source = await readModule('domains/ui/tray-bodies.tsx');
  // The Replace button per block definition uses the typed builder and the
  // shared chrome admission check.
  assert.match(source, /componentReplaceCommand\(block\.name\)/);
  assert.match(source, /shell\.canCommand\('REPLACECOMPONENT'\)/);
  assert.match(source, /selectionCount\(shell\.status\?\.selection\)/);
  assert.match(source, /selected > 0/);
  assert.match(source, /disabled=\{replaceCommand === null \|\| !canReplace\}/);
  assert.match(source, /concept\.components\.replace_no_selection/);
  assert.match(source, /concept\.components\.replace_invalid/);
  assert.match(source, /t\('concept\.components\.replace'\)/);
  // It calls the real cad_command and displays the host's own refusal sentence.
  assert.match(source, /invoke\('cad_command', \{ command \}\)/);
  assert.match(source, /refusalText\(answer, command\)/);
  assert.match(source, /role="alert"/);
});

test('the replace copy is bilingual, names no reference product and states the boundary', async () => {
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
  assert.match(en['concept.components.replace_hint'], /REPLACECOMPONENT/);
  assert.match(en['concept.components.replace_hint'], /External-file replacement, a block gallery and replacing every reference by block name are not modelled/);
  assert.match(zh['concept.components.replace_hint'], /REPLACECOMPONENT/);
  assert.match(zh['concept.components.replace_hint'], /外部文件替换、块画廊以及按块名替换全图引用尚未建模/);
});

test('the Components panel dispatches its three builders through the shared funnel', async () => {
  const source = await readModule('domains/ui/tray-bodies.tsx');
  // The three typed builders are what the panel may dispatch.
  assert.match(source, /componentInsertCommand\(block\.name\)/);
  assert.match(source, /componentDefineCommand\(name\)/);
  assert.match(source, /componentMakeUniqueCommand\(\)/);
  // Each action first asks the shared admission gate.
  assert.match(source, /shell\.canCommand\('BLOCK'\)/);
  assert.match(source, /shell\.canCommand\('INSERT'\)/);
  assert.match(source, /shell\.canCommand\('MAKEUNIQUE'\)/);
  // Each dispatch goes through the shell funnel, never a local write.
  assert.match(source, /shell\.runCommand\(command\)/);
  assert.match(source, /shell\.runCommand\(defineCommand\)/);
  assert.match(source, /shell\.runCommand\(componentMakeUniqueCommand\(\)\)/);
  // A successful create clears the name input after dispatch.
  assert.match(source, /setName\(''\)/);
});
