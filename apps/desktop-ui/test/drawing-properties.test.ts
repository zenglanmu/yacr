// Drawing Properties dialog model + DWGPROPS argument grammar contract.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import { admitCommandText, setCommandCatalog } from '../src/commands/commands.ts';
import { localSelectorFor } from '../src/commands/local-selectors.ts';
import { ARGUMENT_COMMANDS } from '../src/commands/argument-commands.ts';
import { isDwgPropsArgument, splitQuotedTokens } from '../src/commands/argument-drawing-properties-grammar.ts';
import {
  customPropertyCommand,
  customPropertyNameErrorKey,
  drawingPropertiesPlan,
  drawingPropertiesSnapshot,
  drawingPropertyCommand,
  isDrawingPropertiesDialogCommand,
} from '../src/properties/drawing-properties.ts';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');

test('bare DWGPROPS is the dialog selector while typed forms are admitted argument commands', () => {
  assert.equal(isDrawingPropertiesDialogCommand('DWGPROPS'), true);
  assert.equal(isDrawingPropertiesDialogCommand(' dwgprops '), true);
  assert.equal(isDrawingPropertiesDialogCommand('DWGPROPS TITLE A'), false);
  assert.equal(ARGUMENT_COMMANDS.DWGPROPS.parse('TITLE Plan A'), true);
  assert.equal(ARGUMENT_COMMANDS.DWGPROPS.parse('TITLE ""'), true);
  assert.equal(ARGUMENT_COMMANDS.DWGPROPS.parse('AUTHOR A. Drafter'), true);
  assert.equal(ARGUMENT_COMMANDS.DWGPROPS.parse('CUSTOM "Project Name" North'), true);
  assert.equal(ARGUMENT_COMMANDS.DWGPROPS.parse('CUSTOM Name ""'), true);
  assert.equal(ARGUMENT_COMMANDS.DWGPROPS.parse(''), false);
  assert.equal(ARGUMENT_COMMANDS.DWGPROPS.parse('TITLE'), false);
  assert.equal(ARGUMENT_COMMANDS.DWGPROPS.parse('UNKNOWN value'), false);
  assert.equal(ARGUMENT_COMMANDS.DWGPROPS.parse('CUSTOM'), false);
  assert.equal(ARGUMENT_COMMANDS.DWGPROPS.parse('CUSTOM Name'), false);
  assert.equal(ARGUMENT_COMMANDS.DWGPROPS.parse('CUSTOM "" Value'), false);
  assert.equal(ARGUMENT_COMMANDS.DWGPROPS.parse('TITLE "unbalanced'), false);
  assert.deepEqual(splitQuotedTokens('TITLE "Plan A"'), ['TITLE', 'Plan A']);
  assert.deepEqual(localSelectorFor('DWGPROPS', 'desktop'), { kind: 'drawingProperties' });
  assert.deepEqual(localSelectorFor(' dwgprops ', 'mobile'), { kind: 'drawingProperties' });
  assert.equal(localSelectorFor('DWGPROPS TITLE Plan A', 'desktop'), null);
  setCommandCatalog(['DWGPROPS']);
  const status = {
    documentLabel: 'x', loading: false, canOpen: true, canSave: true, canPlot: true, canFit: true,
    canNew: true, selection: { count: 0, empty: true, rows: [], mixedKeys: [], text: null, text_multiline: false },
  };
  const admitted = admitCommandText('DWGPROPS TITLE Plan A', { status });
  assert.equal(admitted.kind, 'admitted');
  assert.equal(admitted.command, 'DWGPROPS TITLE Plan A', 'the metadata text keeps its case');
  assert.equal(admitCommandText('DWGPROPS BAD x', { status }).kind, 'unsupported');
});

test('drawing properties commands quote names and refuse quote/control values', () => {
  assert.equal(drawingPropertyCommand('title', ' Plan A '), 'DWGPROPS TITLE Plan A');
  assert.equal(drawingPropertyCommand('comments', ''), 'DWGPROPS COMMENTS ""');
  assert.equal(drawingPropertyCommand('author', 'a"b'), null);
  assert.equal(drawingPropertyCommand('subject', 'a\nb'), null);
  assert.equal(customPropertyCommand('Project', 'North'), 'DWGPROPS CUSTOM Project North');
  assert.equal(customPropertyCommand('Project Name', ' North '), 'DWGPROPS CUSTOM "Project Name" North');
  assert.equal(customPropertyCommand('Project', ''), 'DWGPROPS CUSTOM Project ""');
  assert.equal(customPropertyCommand('', 'x'), null);
  assert.equal(customPropertyCommand('a"b', 'x'), null);
  assert.equal(customPropertyCommand('Project', 'a"b'), null);
  assert.equal(customPropertyNameErrorKey('', []), 'drawing_properties.error.name_required');
  assert.equal(customPropertyNameErrorKey('a"b', []), 'drawing_properties.error.name_invalid');
  assert.equal(customPropertyNameErrorKey('project', ['Project']), 'drawing_properties.error.duplicate');
  assert.equal(customPropertyNameErrorKey('Owner', ['Project']), null);
});

test('the dialog snapshot normalizes status metadata and plans changed lines only', () => {
  const empty = drawingPropertiesSnapshot(null);
  assert.deepEqual(empty.fields, { title: '', author: '', subject: '', keywords: '', comments: '' });
  assert.deepEqual(empty.custom, []);
  const current = drawingPropertiesSnapshot({
    documentProperties: {
      title: 'Plan A', author: null, subject: 'Stage 2', keywords: null, comments: null,
      custom: [{ name: 'Project', value: 'North' }, { name: 'Bad', value: 7 }, { name: '', value: 'x' }],
    },
  });
  assert.equal(current.fields.title, 'Plan A');
  assert.equal(current.fields.author, '');
  assert.deepEqual(current.custom, [{ name: 'Project', value: 'North' }]);
  const plan = drawingPropertiesPlan(current, {
    fields: { ...current.fields, title: 'Plan B', author: 'A. Drafter', comments: 'Check' },
    customValues: { Project: 'South' },
    added: [{ name: 'Client', value: 'ACME' }],
    removed: [],
  });
  assert.deepEqual(plan.lines, [
    'DWGPROPS TITLE Plan B',
    'DWGPROPS AUTHOR A. Drafter',
    'DWGPROPS COMMENTS Check',
    'DWGPROPS CUSTOM Project South',
    'DWGPROPS CUSTOM Client ACME',
  ]);
  assert.equal(plan.errorKey, null);
  const clearing = drawingPropertiesPlan(current, {
    fields: { ...current.fields, title: '' },
    customValues: {}, added: [], removed: ['Project'],
  });
  assert.deepEqual(clearing.lines, ['DWGPROPS TITLE ""', 'DWGPROPS CUSTOM Project ""']);
  const bad = drawingPropertiesPlan(current, {
    fields: { ...current.fields, title: 'Bad "quote"' }, customValues: {}, added: [], removed: [],
  });
  assert.deepEqual(bad.lines, []);
  assert.equal(bad.errorKey, 'drawing_properties.error.quotes');
  for (const catalog of [zh, en]) {
    for (const key of ['drawing_properties.title', 'drawing_properties.summary',
      'drawing_properties.field.title', 'drawing_properties.field.author',
      'drawing_properties.field.subject', 'drawing_properties.field.keywords',
      'drawing_properties.field.comments', 'drawing_properties.custom.empty',
      'drawing_properties.error.name_required', 'drawing_properties.error.name_invalid',
      'drawing_properties.error.quotes', 'drawing_properties.error.duplicate',
      'drawing_properties.error.failed']) {
      assert.equal(typeof catalog[key], 'string', key);
      assert.ok(catalog[key].trim().length > 0, key);
    }
  }
});

test('the Drawing Properties dialog mounts through the shared chrome surface', async () => {
  const dialog = await readModule('components/DrawingPropertiesDialog.tsx');
  assert.ok(dialog.includes('createPortal('));
  assert.ok(dialog.includes('document.body'));
  assert.ok(dialog.includes('drawingPropertiesSnapshot(shell.status)'));
  assert.ok(dialog.includes('drawingPropertiesPlan(current'));
  assert.ok(dialog.includes('await shell.submitCommand(line)'));
  assert.ok(dialog.includes('customPropertyNameErrorKey(newName, existing)'));
  assert.equal(/[\u3400-\u9fff\uf900-\ufaff]/.test(dialog), false, 'no hardcoded CJK');
  const surfaces = await readModule('components/ChromeSurfaces.tsx');
  assert.ok(surfaces.includes('{state.drawingProperties ? <DrawingPropertiesDialog onClose={closeDrawingProperties} /> : null}'));
  const app = await readModule('App.tsx');
  assert.ok(app.includes('openDrawingProperties,'));
  const selectors = await readModule('commands/local-selectors.ts');
  assert.ok(selectors.includes("case 'drawingProperties': openDrawingProperties(); break;"));
});
