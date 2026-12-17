// Alias Editor dialog model + bare ALIASEDIT selector + runtime alias status.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import { parseCadStatus } from '../src/cad/cad-status.ts';
import { runtimeAliasesOf } from '../src/cad/cad-status-shape.ts';
import { localSelectorFor } from '../src/commands/local-selectors.ts';
import {
  ALIAS_MAX_LEN,
  aliasAddCommand,
  aliasEditorRows,
  aliasNameErrorKey,
  aliasRemoveCommand,
  aliasTargetErrorKey,
  isAliasEditorDialogCommand,
} from '../src/cad/alias-editor.ts';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');

const row = { alias: 'QQ', command: 'FIT' };
const baseStatus = {
  documentLabel: 'plan.dwg', entityCount: 1, loading: false, importProgress: null,
  error: null, canOpen: true, canNew: true, gridEnabled: true, snapGridEnabled: false,
  snapSpacing: 10, orthoEnabled: false, iblEnabled: false, canSave: true, canPlot: true, canFit: true,
  backend: null, adapter: null, camera: null, importCount: 0, frameCount: 0,
  cursorWorld: null,
  selection: { count: 0, empty: true, rows: [], mixedKeys: [] },
};

test('bare ALIASEDIT opens the dialog while typed forms stay argument commands', () => {
  assert.equal(isAliasEditorDialogCommand('ALIASEDIT'), true);
  assert.equal(isAliasEditorDialogCommand(' aliasedit '), true);
  assert.equal(isAliasEditorDialogCommand('ALIASEDIT LIST'), false);
  assert.equal(isAliasEditorDialogCommand('ALIASEDIT ADD QQ FIT'), false);
  assert.equal(isAliasEditorDialogCommand('ALIASEDIT REMOVE QQ'), false);
  assert.deepEqual(localSelectorFor('ALIASEDIT', 'desktop'), { kind: 'aliasEditor' });
  assert.deepEqual(localSelectorFor(' aliasedit ', 'mobile'), { kind: 'aliasEditor' });
  assert.equal(localSelectorFor('ALIASEDIT ADD QQ FIT', 'desktop'), null);
  assert.equal(localSelectorFor('ALIASEDIT REMOVE QQ', 'desktop'), null);
});

test('alias validation mirrors the host shape, essential and conflict rules', () => {
  assert.equal(aliasNameErrorKey(''), 'alias_editor.error.alias_required');
  assert.equal(aliasNameErrorKey('  '), 'alias_editor.error.alias_required');
  assert.equal(aliasNameErrorKey('x'.repeat(ALIAS_MAX_LEN + 1)), 'alias_editor.error.alias_too_long');
  assert.equal(aliasNameErrorKey('A B'), 'alias_editor.error.alias_invalid');
  assert.equal(aliasNameErrorKey('A@B'), 'alias_editor.error.alias_invalid');
  assert.equal(aliasNameErrorKey('OPEN'), 'alias_editor.error.alias_essential');
  assert.equal(aliasNameErrorKey('aliasedit'), 'alias_editor.error.alias_essential');
  assert.equal(aliasNameErrorKey('qq', [row]), 'alias_editor.error.duplicate');
  assert.equal(aliasNameErrorKey('l', [], ['L', 'C']), 'alias_editor.error.shipped_conflict');
  assert.equal(aliasNameErrorKey('QA', [row], ['L', 'C']), null);
  assert.equal(aliasTargetErrorKey(''), 'alias_editor.error.target_required');
  assert.equal(aliasTargetErrorKey('FIT\nX'), 'alias_editor.error.target_invalid');
  assert.equal(aliasTargetErrorKey('FIT', ['FIT', 'ZOOM EXTENTS']), null);
  assert.equal(aliasTargetErrorKey('zoom extents', ['FIT', 'ZOOM EXTENTS']), null);
  assert.equal(aliasTargetErrorKey('NOPE', ['FIT', 'ZOOM EXTENTS']), 'alias_editor.error.unknown_target');
  assert.equal(aliasTargetErrorKey('NOPE'), null, 'no vocabulary answer means no guess');
  assert.equal(aliasAddCommand('qa', 'fit'), 'ALIASEDIT ADD QA FIT');
  assert.equal(aliasAddCommand('qa', 'zoom extents'), 'ALIASEDIT ADD QA ZOOM EXTENTS');
  assert.equal(aliasAddCommand('bad alias', 'FIT'), null);
  assert.equal(aliasAddCommand('QA', ''), null);
  assert.equal(aliasRemoveCommand('qa'), 'ALIASEDIT REMOVE QA');
  assert.equal(aliasRemoveCommand('bad alias'), null);
  assert.deepEqual(aliasEditorRows({ runtimeAliases: [row] }), [row]);
  assert.deepEqual(aliasEditorRows(null), []);
});

test('runtimeAliases status parses strictly and is optional for older hosts', () => {
  const status = parseCadStatus({ ...baseStatus, runtimeAliases: [row] });
  assert.equal(runtimeAliasesOf(status).length, 1);
  assert.equal(runtimeAliasesOf(status)[0].alias, 'QQ');
  assert.equal(runtimeAliasesOf(parseCadStatus({ ...baseStatus })).length, 0);
  for (const bad of [
    { ...row, alias: '' },
    { ...row, command: '' },
    { ...row, alias: 1 },
    { ...row, command: null },
  ]) {
    assert.throws(() => parseCadStatus({ ...baseStatus, runtimeAliases: [bad] }), /CAD_STATUS_INVALID/);
  }
});

test('the Alias Editor mounts through the shared chrome surface and keys exist', async () => {
  const dialog = await readModule('components/AliasEditorDialog.tsx');
  assert.ok(dialog.includes('createPortal('));
  assert.ok(dialog.includes('aliasEditorRows(shell.status)'));
  assert.ok(dialog.includes('await shell.submitCommand(line)'));
  assert.ok(dialog.includes("import './alias-editor.css'"));
  assert.equal(/[\u3400-\u9fff\uf900-\ufaff]/.test(dialog), false, 'no hardcoded CJK');
  const surfaces = await readModule('chrome/surfaces.ts');
  assert.ok(surfaces.includes('readonly aliasEditor: boolean'));
  assert.ok(surfaces.includes('export function openAliasEditor()'));
  assert.ok(surfaces.includes('export function closeAliasEditor()'));
  const chrome = await readModule('components/ChromeSurfaces.tsx');
  assert.ok(chrome.includes('{state.aliasEditor ? <AliasEditorDialog onClose={closeAliasEditor} /> : null}'));
  const app = await readModule('App.tsx');
  assert.ok(app.includes('openAliasEditor,'));
  const selectors = await readModule('commands/local-selectors.ts');
  assert.ok(selectors.includes("case 'aliasEditor': openAliasEditor(); break;"));
  for (const catalog of [zh, en]) {
    for (const key of ['alias_editor.title', 'alias_editor.hint', 'alias_editor.no_document',
      'alias_editor.runtime', 'alias_editor.empty', 'alias_editor.new', 'alias_editor.remove',
      'alias_editor.delete_confirm', 'alias_editor.form_title', 'alias_editor.alias',
      'alias_editor.target', 'alias_editor.add', 'alias_editor.selected_section',
      'alias_editor.target_label', 'alias_editor.resolution_section', 'alias_editor.note_runtime',
      'alias_editor.note_removal', 'alias_editor.error.alias_required',
      'alias_editor.error.alias_too_long', 'alias_editor.error.alias_invalid',
      'alias_editor.error.alias_essential', 'alias_editor.error.duplicate',
      'alias_editor.error.shipped_conflict', 'alias_editor.error.target_required',
      'alias_editor.error.target_invalid', 'alias_editor.error.unknown_target',
      'alias_editor.error.failed', 'draw.kind.aliasedit', 'draw.kind.aliasedit.hint']) {
      assert.equal(typeof catalog[key], 'string', key);
      assert.ok(catalog[key].trim().length > 0, key);
    }
  }
  assert.match(en['draw.kind.aliasedit.hint'], /Alias Editor dialog/i);
  assert.match(en['draw.kind.aliasedit.hint'], /never acad\.pgp/i);
  assert.match(en['draw.kind.aliasedit.hint'], /read-only/i);
});
