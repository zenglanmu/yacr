// The drawing's named page-setup library: the `cad_page_setups` read, the
// `PAGESETUP SAVE|RENAME|DELETE` writers and the Manager's named projection.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import {
  PAGE_SETUPS_COMMAND,
  PAGESETUP_COMMAND,
  pageSetupDeleteCommand,
  pageSetupLibraryDraft,
  pageSetupLibraryEntry,
  pageSetupLibraryLabel,
  pageSetupLibraryNameToken,
  pageSetupLibraryRows,
  pageSetupManagerModel,
  pageSetupOptions,
  pageSetupRenameCommand,
  pageSetupSaveCommand,
  parsePageSetupLibrary,
} from '../src/cad/page-setup.ts';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');

const entry = {
  name: 'Plot A3',
  paperName: 'ISO A3 (420.00 x 297.00 MM)',
  width: 420,
  height: 297,
  marginLeft: 5,
  marginBottom: 5,
  marginRight: 5,
  marginTop: 5,
  rotation: 90,
  scaleNumerator: 1,
  scaleDenominator: 2,
  plotType: 'extents',
  paperUnits: 'mm',
};
const library = { setups: [entry], cap: 32 };

test('the library read normalises the wire answer and drops rows it cannot render', () => {
  assert.equal(PAGE_SETUPS_COMMAND, 'cad_page_setups');
  assert.equal(PAGESETUP_COMMAND, 'PAGESETUP');
  const parsed = parsePageSetupLibrary({
    setups: [
      entry,
      { ...entry, name: '  duplicate  ' },
      { ...entry, name: 'plot a3' },
      { ...entry, name: 'Zero', width: 0 },
      { ...entry, name: 'NaN', height: Number.NaN },
      { ...entry, name: 'Scale', scaleDenominator: 0 },
      { ...entry, name: 'Margin', marginLeft: -1 },
      { ...entry, name: 'Turn', rotation: 45 },
      { ...entry, name: 'Area', plotType: 'everything' },
      { ...entry, name: 'Unit', paperUnits: 'furlongs' },
      { ...entry, name: '' },
      null,
    ],
    cap: 32,
  });
  assert.equal(parsed.cap, 32);
  // A trimmed name is a real (different) entry; the case-insensitive duplicate
  // of `Plot A3` is the row this build cannot render unambiguously.
  assert.deepEqual(parsed.setups.map(row => row.name), ['Plot A3', 'duplicate']);
  // A missing/refused answer is an empty library with no cap, never invented rows.
  assert.deepEqual(parsePageSetupLibrary(undefined), { setups: [], cap: 0 });
  assert.deepEqual(parsePageSetupLibrary({}), { setups: [], cap: 0 });
});

test('the writers build the named-library forms of the one PAGESETUP selector', () => {
  assert.equal(pageSetupSaveCommand('Plot A3', 'Sheet1'), 'PAGESETUP SAVE "Plot A3" Sheet1');
  assert.equal(pageSetupSaveCommand('Plot', 'Sheet One'), 'PAGESETUP SAVE Plot "Sheet One"');
  assert.equal(pageSetupRenameCommand('First', 'Second'), 'PAGESETUP RENAME First Second');
  assert.equal(pageSetupDeleteCommand('Plot A3'), 'PAGESETUP DELETE "Plot A3"');
  // Names the grammar cannot carry are refused locally instead of silently dropped.
  for (const bad of ['', '   ', 'A"3', 'A\u0001B']) {
    assert.equal(pageSetupLibraryNameToken(bad), null, bad);
    assert.equal(pageSetupSaveCommand(bad, 'Sheet1'), null, bad);
    assert.equal(pageSetupDeleteCommand(bad), null, bad);
    assert.equal(pageSetupRenameCommand('First', bad), null, bad);
  }
  assert.equal(pageSetupSaveCommand('Plot', null), null);
  assert.equal(pageSetupRenameCommand('Same', 'Same'), null, 'a no-op rename is not sent');
});

test('a library entry becomes a real page-setup draft and label', () => {
  assert.deepEqual(pageSetupLibraryDraft(entry), {
    paperName: 'ISO A3 (420.00 x 297.00 MM)',
    width: '420',
    height: '297',
    scale: '1:2',
    rotation: '90',
  });
  assert.equal(
    pageSetupLibraryLabel(entry),
    'ISO A3 (420.00 x 297.00 MM) (420 x 297 mm) 1:2 90°',
  );
  const rows = pageSetupLibraryRows(library);
  assert.equal(rows.length, 1);
  assert.equal(rows[0].name, 'Plot A3');
  assert.equal(pageSetupLibraryEntry(library, 'plot a3')?.name, 'Plot A3');
  assert.equal(pageSetupLibraryEntry(library, 'missing'), null);
  assert.equal(pageSetupLibraryEntry(null, 'Plot A3'), null);
  assert.equal(pageSetupLibraryRows(null).length, 0);
  assert.deepEqual(
    pageSetupOptions(library).map(option => [option.value, option.labelKey, option.label]),
    [
      ['', 'plot_dialog.value.page_setup_none', null],
      ['Plot A3', null, 'Plot A3'],
    ],
  );
});

test('the Manager shows the named library beside the layout rows', () => {
  const paper = {
    name: 'A4', width: 210, height: 297, scaleNumerator: 1, scaleDenominator: 1,
    rotation: 0, provenance: 'default',
  };
  const status = {
    documentLabel: 'plan.dwg',
    layouts: [{ id: 1, name: 'Sheet1', supported: true, reason: null, viewportCount: 0, paper }],
    activeSpace: { kind: 'paper', id: 1 },
  };
  // Before the read answers, the library actions are disabled with a reason and
  // never enabled against an empty list.
  const pending = pageSetupManagerModel(status, 1);
  assert.equal(pending.named.available, false);
  assert.equal(pending.named.pendingKey, 'page_setup_manager.named.unavailable');
  assert.equal(pending.named.rows.length, 0);
  assert.equal(pending.named.buttons.rename.enabled, false);
  assert.equal(pending.named.buttons.delete.enabled, false);

  const loaded = pageSetupManagerModel(status, 1, library, 'Plot A3');
  assert.equal(loaded.named.available, true);
  assert.equal(loaded.named.pendingKey, null);
  assert.equal(loaded.named.rows.length, 1);
  assert.equal(loaded.named.selected?.name, 'Plot A3');
  assert.equal(loaded.named.buttons.rename.enabled, true);
  assert.equal(loaded.named.buttons.delete.enabled, true);
  // One list: layouts (`*Sheet1*`) first, then the named library entries.
  assert.deepEqual(loaded.items.map(item => [item.key, item.kind, item.label]), [
    ['layout:1', 'layout', '*Sheet1*'],
    ['named:Plot A3', 'named', 'Plot A3'],
  ]);
  assert.equal(loaded.selectedItem?.key, 'named:Plot A3');
  // A named entry's real stored paper drives the details Plot size; the
  // unmodelled output-device fields stay official placeholders.
  assert.equal(
    loaded.details.find(detail => detail.id === 'paper_size')?.value,
    'ISO A3 (420.00 x 297.00 MM) (420 x 297 mm)',
  );
  assert.equal(loaded.details.find(detail => detail.id === 'device_name')?.valueKey,
    'page_setup_manager.detail_value.none');
  // Set Current applies the named entry to the current layout with the real
  // PAGESETUP record write; Modify cannot edit a named entry in this build.
  assert.equal(loaded.buttons.setCurrent.enabled, true);
  assert.equal(
    loaded.buttons.setCurrent.command,
    'PAGESETUP Sheet1 "ISO A3 (420.00 x 297.00 MM)" 420 297 1:2 90',
  );
  assert.equal(loaded.buttons.setCurrent.pendingKey, null);
  assert.equal(loaded.buttons.modify.enabled, false);
  assert.equal(loaded.buttons.modify.pendingKey, 'page_setup_manager.pending.modify_named');
  assert.equal(loaded.captureLayout, 'Sheet1');
  // The layout rows and their details are unchanged by the library.
  assert.equal(loaded.rows[0].name, 'Sheet1');
  assert.equal(loaded.buttons.create.enabled, true);

  const noSelection = pageSetupManagerModel(status, 1, library, 'missing');
  assert.equal(noSelection.named.selected, null);
  assert.equal(noSelection.named.buttons.rename.enabled, false);
  assert.equal(noSelection.named.buttons.delete.enabled, false);
  assert.equal(noSelection.selectedItem?.key, 'layout:1');
  // Model space has no current paper layout: applying a named entry is disabled
  // with a short neutral reason instead of sending an impossible write.
  const modelSpace = pageSetupManagerModel(
    { ...status, activeSpace: { kind: 'model' } },
    1,
    library,
    'Plot A3',
  );
  assert.equal(modelSpace.buttons.setCurrent.enabled, false);
  assert.equal(modelSpace.buttons.setCurrent.command, null);
  assert.equal(
    modelSpace.buttons.setCurrent.pendingKey,
    'page_setup_manager.pending.set_current_no_layout',
  );

  // No document: no library action is enabled, and `New...` names its gap.
  const empty = pageSetupManagerModel(null, null, library, 'Plot A3');
  assert.equal(empty.buttons.create.enabled, false);
  assert.equal(empty.buttons.create.pendingKey, 'page_setup_manager.pending.new');
  assert.equal(empty.items.length, 0);
  assert.equal(empty.selectedItem, null);
});

test('the named-library catalog keys exist in both languages', async () => {
  for (const catalog of [zh, en]) {
    for (const key of [
      'page_setup_manager.named.empty',
      'page_setup_manager.named.unavailable', 'page_setup_manager.named.rename',
      'page_setup_manager.named.delete', 'page_setup_manager.named.new_name',
      'page_setup_manager.named.rename_to', 'page_setup_manager.named.confirm',
      'page_setup_manager.named.cancel', 'page_setup_manager.named.delete_confirm',
      'page_setup_manager.named.name_invalid',
    ]) {
      assert.equal(typeof catalog[key], 'string', key);
      assert.ok(catalog[key].trim().length > 0, key);
    }
  }
  const manager = await readModule('components/PageSetupManagerDialog.tsx');
  const dialog = await readModule('components/PageSetupDialog.tsx');
  assert.ok(manager.includes('readPageSetupBindingState(invoke)'));
  assert.ok(manager.includes("invoke('cad_command', { command: line })"));
  assert.ok(manager.includes('newPageSetupInitialDraft(shell.status, library, base, targetLayout)'));
  assert.ok(manager.includes('pageSetupRenameCommand(prompt.from, typed)'));
  assert.ok(manager.includes('pageSetupDeleteCommand(prompt.from)'));
  // The new named setup is captured by the Page Setup dialog after the values
  // are written to the target layout, with the same `PAGESETUP SAVE` form.
  assert.ok(dialog.includes('pageSetupSaveCommand(saveAs, selectedLayout.name)'));
  assert.ok(dialog.includes('await shell.submitCommand(saveLine)'));
  assert.equal(/[\u3400-\u9fff\uf900-\ufaff]/.test(manager), false, 'no hardcoded CJK');
});
