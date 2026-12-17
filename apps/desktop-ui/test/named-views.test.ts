// Named Views manager contract (bare VIEW dialog + host command builders).
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import {
  isNamedViewsDialogCommand,
  namedViewDeleteCommand,
  namedViewNameErrorKey,
  namedViewRestoreCommand,
  namedViewSaveCommand,
  namedViewSpaceKey,
} from '../src/cad/named-views.ts';
import { localSelectorFor } from '../src/commands/local-selectors.ts';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');

test('bare VIEW is the dialog selector while VIEW <args> stays an argument command', () => {
  assert.equal(isNamedViewsDialogCommand('VIEW'), true);
  assert.equal(isNamedViewsDialogCommand(' view '), true);
  assert.equal(isNamedViewsDialogCommand('VIEW SAVE A'), false);
  assert.equal(isNamedViewsDialogCommand('VIEWER'), false);
  assert.deepEqual(localSelectorFor('VIEW', 'desktop'), { kind: 'namedViews' });
  assert.deepEqual(localSelectorFor('view', 'mobile'), { kind: 'namedViews' });
  assert.equal(localSelectorFor('VIEW SAVE Front', 'desktop'), null);
  assert.equal(localSelectorFor('VIEW RESTORE Front', 'desktop'), null);
});

test('named view command builders validate local names and keep the host grammar', () => {
  assert.equal(namedViewNameErrorKey(''), 'named_views.error.name_required');
  assert.equal(namedViewNameErrorKey('   '), 'named_views.error.name_required');
  assert.equal(namedViewNameErrorKey('a\nb'), 'named_views.error.name_invalid');
  assert.equal(namedViewNameErrorKey('WINDOW'), 'named_views.error.name_reserved');
  assert.equal(namedViewNameErrorKey('Window frame'), 'named_views.error.name_reserved');
  assert.equal(namedViewNameErrorKey('window seat'), 'named_views.error.name_reserved');
  assert.equal(namedViewNameErrorKey('Windowed'), null);
  assert.equal(namedViewSaveCommand(' Plan A '), 'NEWVIEW Plan A');
  assert.equal(namedViewSaveCommand(''), null);
  assert.equal(namedViewSaveCommand('a\tb'), null);
  assert.equal(namedViewRestoreCommand('Front'), 'VIEW RESTORE Front');
  assert.equal(namedViewRestoreCommand('  Level 1  '), 'VIEW RESTORE Level 1');
  assert.equal(namedViewRestoreCommand(''), null);
  assert.equal(namedViewDeleteCommand('Front'), 'VIEW DELETE Front');
  assert.equal(namedViewDeleteCommand('a\nb'), null);
  assert.equal(namedViewSpaceKey('model'), 'named_views.space.model');
  assert.equal(namedViewSpaceKey('paper'), 'named_views.space.paper');
  assert.equal(namedViewSpaceKey('block'), 'named_views.space.block');
  assert.equal(namedViewSpaceKey('other'), 'named_views.space.model');
});

test('the Named Views dialog reads status.views and dispatches real host commands', async () => {
  const dialog = await readModule('components/NamedViewsDialog.tsx');
  assert.ok(dialog.includes('viewsOf(shell.status)'));
  assert.ok(dialog.includes("await shell.submitCommand(line)"));
  assert.ok(dialog.includes("namedViewSaveCommand(draft)"));
  assert.ok(dialog.includes('namedViewRestoreCommand(view.name)'));
  assert.ok(dialog.includes('namedViewDeleteCommand(target)'));
  assert.ok(dialog.includes("t('named_views.delete_confirm', { name: confirmDelete })"));
  assert.equal(/[\u3400-\u9fff\uf900-\ufaff]/.test(dialog), false, 'no hardcoded CJK');
  const surfaces = await readModule('components/ChromeSurfaces.tsx');
  assert.ok(surfaces.includes("import { NamedViewsDialog } from './NamedViewsDialog.tsx'"));
  assert.ok(surfaces.includes('{state.namedViews ? <NamedViewsDialog onClose={closeNamedViews} /> : null}'));
  const app = await readModule('App.tsx');
  assert.ok(app.includes('openNamedViews,'));
  assert.ok(app.includes('openQuickSelect,'));
  assert.ok(app.includes('openResources:'));
  for (const catalog of [zh, en]) {
    for (const key of ['draw.kind.view', 'named_views.hint', 'named_views.save',
      'named_views.restore', 'named_views.delete', 'named_views.delete_confirm',
      'named_views.empty', 'named_views.kind.2d', 'named_views.kind.3d',
      'named_views.space.model', 'named_views.space.paper', 'named_views.space.block',
      'named_views.error.name_required', 'named_views.error.name_invalid',
      'named_views.error.name_reserved', 'named_views.error.failed']) {
      assert.equal(typeof catalog[key], 'string', key);
      assert.ok(catalog[key].trim().length > 0, key);
    }
  }
});
