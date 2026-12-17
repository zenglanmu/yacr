// Text Style Manager model + bare STYLE selector contract.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import { parseCadStatus } from '../src/cad/cad-status.ts';
import { textStylesOf } from '../src/cad/cad-status-shape.ts';
import { localSelectorFor } from '../src/commands/local-selectors.ts';
import { ARGUMENT_COMMANDS } from '../src/commands/argument-commands.ts';
import { commandTextForHost, splitCommandText } from '../src/commands/command-text.ts';
import {
  isTextStyleDialogCommand,
  normalizeTextStyleKeys,
  textStyleDeleteCommand,
  textStyleKeyErrorKey,
  textStyleKeysCommand,
  textStyleModifyPlan,
  textStyleNameErrorKey,
  textStyleNewCommand,
  textStyleRenameCommand,
  textStyleRows,
} from '../src/properties/text-style.ts';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');

const styleRow = { name: 'Standard', resourceKeys: [] };
const titled = { name: 'Title', resourceKeys: ['fonts/noto-sans.ttf', 'fonts/noto-bold.ttf'] };

const baseStatus = {
  documentLabel: 'plan.dwg', entityCount: 1, loading: false, importProgress: null,
  error: null, canOpen: true, canNew: true, gridEnabled: true, snapGridEnabled: false,
  snapSpacing: 10, orthoEnabled: false, iblEnabled: false, canSave: true, canPlot: true, canFit: true,
  backend: null, adapter: null, camera: null, importCount: 0, frameCount: 0,
  cursorWorld: null,
  selection: { count: 0, empty: true, rows: [], mixedKeys: [] },
};

test('bare STYLE is the dialog selector while typed forms stay argument commands', () => {
  assert.equal(isTextStyleDialogCommand('STYLE'), true);
  assert.equal(isTextStyleDialogCommand(' style '), true);
  assert.equal(isTextStyleDialogCommand('STYLE NEW Title Standard'), false);
  assert.equal(isTextStyleDialogCommand('-STYLE'), false);
  assert.deepEqual(localSelectorFor('STYLE', 'desktop'), { kind: 'textStyle' });
  assert.deepEqual(localSelectorFor(' style ', 'mobile'), { kind: 'textStyle' });
  assert.equal(localSelectorFor('STYLE NEW Title', 'desktop'), null);
  assert.equal(localSelectorFor('-STYLE', 'desktop'), null);
  for (const argument of [
    '?', 'LIST', 'NEW Title', 'NEW Title Standard', 'RENAME Title Heading',
    'DELETE Title', 'SET Title FONT fonts/a.ttf', 'SET Title KEYS fonts/a.ttf,fonts/b.ttf',
    'MODIFY Title ADDKEY fonts/a.ttf',
  ]) {
    assert.equal(ARGUMENT_COMMANDS.STYLE.parse(argument), true, argument);
    assert.equal(ARGUMENT_COMMANDS['-STYLE'].parse(argument), true, argument);
  }
  assert.equal(ARGUMENT_COMMANDS.STYLE.parse(''), false);
  assert.equal(ARGUMENT_COMMANDS.STYLE.parse('NEW'), false);
  assert.equal(ARGUMENT_COMMANDS.STYLE.parse('SET Title FONT'), false);
  const typed = 'STYLE NEW Title Standard';
  assert.equal(commandTextForHost(splitCommandText(typed), typed), typed, 'style names keep typed case');
});

test('text style name validation and command builders mirror the host grammar', () => {
  assert.equal(textStyleNameErrorKey('', []), 'text_style.error.required');
  assert.equal(textStyleNameErrorKey('a"b', []), 'text_style.error.invalid_name');
  assert.equal(textStyleNameErrorKey('standard', ['Standard']), 'text_style.error.duplicate');
  assert.equal(textStyleNameErrorKey('Standard', ['Standard'], 'Standard'), null);
  assert.equal(textStyleNewCommand('Title', 'Standard'), 'STYLE NEW Title Standard');
  assert.equal(textStyleNewCommand('My Style', 'Standard'), 'STYLE NEW "My Style" Standard');
  assert.equal(textStyleNewCommand('Title'), 'STYLE NEW Title');
  assert.equal(textStyleRenameCommand('Title', 'Heading'), 'STYLE RENAME Title Heading');
  assert.equal(textStyleRenameCommand('My Style', 'Dash Copy'), 'STYLE RENAME "My Style" "Dash Copy"');
  assert.equal(textStyleDeleteCommand('Title'), 'STYLE DELETE Title');
  assert.equal(textStyleDeleteCommand('a"b'), null);
});

test('text style key editing validates tokens and builds one KEYS command', () => {
  assert.equal(textStyleKeyErrorKey(''), 'text_style.error.key_required');
  assert.equal(textStyleKeyErrorKey('fonts/a b.ttf'), 'text_style.error.key_invalid');
  assert.equal(textStyleKeyErrorKey('fonts/a,b.ttf'), 'text_style.error.key_invalid');
  assert.equal(textStyleKeyErrorKey('fonts/a\n.ttf'), 'text_style.error.key_invalid');
  assert.equal(textStyleKeyErrorKey('fonts/noto-sans.ttf'), null);
  assert.deepEqual(normalizeTextStyleKeys([' a ', 'b', 'a', '']), ['a', 'b']);
  const same = textStyleModifyPlan(titled, ['fonts/noto-sans.ttf', 'fonts/noto-bold.ttf']);
  assert.equal(same.changed, false);
  const added = textStyleModifyPlan(titled, ['fonts/noto-sans.ttf', 'fonts/noto-bold.ttf', 'fonts/extra.ttf']);
  assert.equal(added.changed, true);
  assert.equal(added.errorKey, null);
  assert.deepEqual(added.keys, ['fonts/noto-sans.ttf', 'fonts/noto-bold.ttf', 'fonts/extra.ttf']);
  assert.equal(textStyleKeysCommand('Title', added.keys),
    'STYLE SET Title KEYS fonts/noto-sans.ttf,fonts/noto-bold.ttf,fonts/extra.ttf');
  assert.equal(textStyleKeysCommand('Title', []), 'STYLE SET Title KEYS ""');
  assert.equal(textStyleKeysCommand('My Style', ['fonts/a.ttf']), 'STYLE SET "My Style" KEYS fonts/a.ttf');
  assert.equal(textStyleKeysCommand('Title', ['fonts/a b.ttf']), null);
  const invalid = textStyleModifyPlan(titled, ['fonts/noto-sans.ttf', 'bad key']);
  assert.equal(invalid.errorKey, 'text_style.error.key_invalid');
  assert.equal(invalid.changed, false);
});

test('textStyles status rows parse strictly and tolerate older hosts', () => {
  const status = parseCadStatus({ ...baseStatus, textStyles: [styleRow, titled] });
  assert.equal(textStylesOf(status).length, 2);
  assert.deepEqual(textStylesOf(status)[1].resourceKeys, ['fonts/noto-sans.ttf', 'fonts/noto-bold.ttf']);
  assert.equal(textStyleRows({ textStyles: [styleRow] }).length, 1);
  assert.equal(textStyleRows(null).length, 0);
  assert.equal(textStylesOf(parseCadStatus({ ...baseStatus })).length, 0);
  for (const bad of [
    { ...styleRow, name: '' },
    { ...styleRow, resourceKeys: 'fonts/a.ttf' },
    { ...styleRow, resourceKeys: [''] },
    { ...styleRow, resourceKeys: [7] },
  ]) {
    assert.throws(() => parseCadStatus({ ...baseStatus, textStyles: [bad] }), /CAD_STATUS_INVALID/);
  }
});

test('the Text Style Manager mounts through the shared chrome surface and keys exist', async () => {
  const dialog = await readModule('components/TextStyleDialog.tsx');
  assert.ok(dialog.includes('createPortal('));
  assert.ok(dialog.includes('textStyleRows(shell.status)'));
  assert.ok(dialog.includes('textStyleModifyPlan(selectedStyle, keys)'));
  assert.ok(dialog.includes('await shell.submitCommand(line)'));
  assert.ok(dialog.includes("import './text-style.css'"));
  assert.equal(/[\u3400-\u9fff\uf900-\ufaff]/.test(dialog), false, 'no hardcoded CJK');
  const surfaces = await readModule('chrome/surfaces.ts');
  assert.ok(surfaces.includes('readonly textStyle: boolean'));
  assert.ok(surfaces.includes('export function openTextStyle()'));
  assert.ok(surfaces.includes('export function closeTextStyle()'));
  const chrome = await readModule('components/ChromeSurfaces.tsx');
  assert.ok(chrome.includes('{state.textStyle ? <TextStyleDialog onClose={closeTextStyle} /> : null}'));
  const app = await readModule('App.tsx');
  assert.ok(app.includes('openTextStyle,'));
  const selectors = await readModule('commands/local-selectors.ts');
  assert.ok(selectors.includes("case 'textStyle': openTextStyle(); break;"));
  for (const catalog of [zh, en]) {
    for (const key of ['text_style.title', 'text_style.hint', 'text_style.styles',
      'text_style.key_count', 'text_style.new', 'text_style.rename', 'text_style.delete',
      'text_style.delete_confirm', 'text_style.new_name', 'text_style.base_style',
      'text_style.create', 'text_style.rename_name', 'text_style.apply_rename',
      'text_style.resource_keys', 'text_style.keys_empty', 'text_style.key_placeholder',
      'text_style.add_key', 'text_style.remove_key', 'text_style.apply', 'text_style.reset',
      'text_style.no_document', 'text_style.empty', 'text_style.error.required',
      'text_style.error.invalid_name', 'text_style.error.duplicate',
      'text_style.error.key_required', 'text_style.error.key_invalid',
      'text_style.error.key_duplicate', 'text_style.error.failed',
      'draw.kind.style.hint', 'draw.kind.dashstyle.hint']) {
      assert.equal(typeof catalog[key], 'string', key);
      assert.ok(catalog[key].trim().length > 0, key);
    }
  }
});
