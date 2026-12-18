// Alias Editor dialog model + bare ALIASEDIT selector + runtime alias status.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import { parseCadStatus } from '../src/cad/cad-status.ts';
import { runtimeAliasesOf } from '../src/cad/cad-status-shape.ts';
import { localSelectorFor } from '../src/commands/local-selectors.ts';
import {
  ALIAS_EDITOR_SHELL_FIELDS,
  ALIAS_EDITOR_TABS,
  ALIAS_MAX_LEN,
  aliasAddCommand,
  aliasEditPlan,
  aliasEditorRows,
  aliasEditorTabLabelKey,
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

test('alias edit plans REMOVE then ADD, restores on failure and validates like an add', () => {
  const current = { alias: 'QQ', command: 'FIT' };
  const runtime = [current, { alias: 'WW', command: 'ZOOM' }];
  const known = ['FIT', 'ZOOM', 'SAVE'];
  const same = aliasEditPlan(current, { alias: 'QQ', target: 'FIT' }, runtime, [], known);
  assert.equal(same.changed, false);
  assert.deepEqual(same.lines, []);
  assert.equal(same.errorKey, null);
  assert.equal(same.nextAlias, 'QQ');

  const targetOnly = aliasEditPlan(current, { alias: ' qq ', target: ' zoom ' }, runtime, [], known);
  assert.equal(targetOnly.changed, true);
  assert.deepEqual(targetOnly.lines, ['ALIASEDIT REMOVE QQ', 'ALIASEDIT ADD QQ ZOOM']);
  assert.equal(targetOnly.lines[0].startsWith('ALIASEDIT REMOVE'), true);
  assert.equal(targetOnly.lines[1].startsWith('ALIASEDIT ADD'), true);
  assert.equal(targetOnly.restoreLine, 'ALIASEDIT ADD QQ FIT');
  assert.equal(targetOnly.nextAlias, 'QQ');

  const renamed = aliasEditPlan(current, { alias: 'zz', target: 'FIT' }, runtime, [], known);
  assert.deepEqual(renamed.lines, ['ALIASEDIT REMOVE QQ', 'ALIASEDIT ADD ZZ FIT']);
  assert.equal(renamed.restoreLine, 'ALIASEDIT ADD QQ FIT');
  assert.equal(renamed.nextAlias, 'ZZ');

  const duplicate = aliasEditPlan(current, { alias: 'ww', target: 'FIT' }, runtime, [], known);
  assert.deepEqual(duplicate.lines, []);
  assert.equal(duplicate.errorKey, 'alias_editor.error.duplicate');
  const shipped = aliasEditPlan(current, { alias: 'L', target: 'FIT' }, runtime, ['L', 'C'], known);
  assert.equal(shipped.errorKey, 'alias_editor.error.shipped_conflict');
  const essential = aliasEditPlan(current, { alias: 'OPEN', target: 'FIT' }, runtime, [], known);
  assert.equal(essential.errorKey, 'alias_editor.error.alias_essential');
  const unknown = aliasEditPlan(current, { alias: 'QQ', target: 'NOPE' }, runtime, [], known);
  assert.equal(unknown.errorKey, 'alias_editor.error.unknown_target');
  assert.equal(unknown.restoreLine, 'ALIASEDIT ADD QQ FIT');
  const missingTarget = aliasEditPlan(current, { alias: 'QQ', target: '' }, runtime, [], known);
  assert.equal(missingTarget.errorKey, 'alias_editor.error.target_required');
});

test('the Alias Editor exposes the official two tabs and Shell Commands placeholder fields', () => {
  assert.deepEqual([...ALIAS_EDITOR_TABS], ['command_aliases', 'shell_commands']);
  assert.equal(aliasEditorTabLabelKey('command_aliases'), 'alias_editor.tab.command_aliases');
  assert.equal(aliasEditorTabLabelKey('shell_commands'), 'alias_editor.tab.shell_commands');
  assert.deepEqual(ALIAS_EDITOR_SHELL_FIELDS.map(field => field.id), ['alias', 'command', 'prompt']);
  assert.deepEqual(ALIAS_EDITOR_SHELL_FIELDS.map(field => field.labelKey), [
    'alias_editor.shell.alias', 'alias_editor.shell.command', 'alias_editor.shell.prompt',
  ]);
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
  assert.ok(dialog.includes('ALIAS_EDITOR_TABS'));
  assert.ok(dialog.includes('role="tablist"'));
  assert.ok(dialog.includes('role="tabpanel"'));
  assert.ok(dialog.includes('ALIAS_EDITOR_SHELL_FIELDS'));
  assert.ok(dialog.includes("t('alias_editor.shell_pending')"));
  assert.ok(dialog.includes('data-pending="true"'));
  assert.ok(dialog.includes('aliasEditPlan('));
  assert.ok(dialog.includes('plan.lines[0]'));
  assert.ok(dialog.includes('plan.lines[1]'));
  assert.ok(dialog.includes('plan.restoreLine'));
  assert.ok(dialog.includes('alias_editor.error.edit_rolled_back'));
  assert.ok(dialog.includes('alias_editor.error.edit_partial'));
  assert.ok(dialog.includes("t('alias_editor.edit')"));
  assert.ok(dialog.includes("t('alias_editor.edit_submit')"));
  assert.ok(dialog.includes("t('alias_editor.edit_form_title'"));
  assert.ok(dialog.includes("t('alias_editor.edit_confirm'"));
  assert.ok(dialog.includes('confirmChanges'));
  assert.ok(dialog.includes("t('alias_editor.confirm_changes')"));
  assert.ok(dialog.includes("t('alias_editor.note_immediate')"));
  assert.ok(dialog.includes("t('dialog.options.ok')"));
  assert.ok(dialog.includes("t('dialog.options.apply')"));
  assert.ok(dialog.includes("t('dialog.options.close')"));
  assert.ok(dialog.includes("t('dialog.options.help')"));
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
      'alias_editor.tabs_label', 'alias_editor.tab.command_aliases',
      'alias_editor.tab.shell_commands', 'alias_editor.shell.alias',
      'alias_editor.shell.command', 'alias_editor.shell.prompt',
      'alias_editor.shell_pending', 'alias_editor.not_modelled', 'alias_editor.edit',
      'alias_editor.edit_form_title', 'alias_editor.edit_submit',
      'alias_editor.edit_confirm', 'alias_editor.edit_confirm_action',
      'alias_editor.confirm_changes', 'alias_editor.note_immediate',
      'alias_editor.note_edit', 'alias_editor.error.no_changes',
      'alias_editor.error.edit_missing', 'alias_editor.error.edit_rolled_back',
      'alias_editor.error.edit_partial',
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
