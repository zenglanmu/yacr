// Page Setup dialog model + bare PAGESETUP selector + layout paper status.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import { parseCadStatus } from '../src/cad/cad-status.ts';
import { localSelectorFor } from '../src/commands/local-selectors.ts';
import { ARGUMENT_COMMANDS } from '../src/commands/argument-commands.ts';
import {
  PAGE_SETUP_ROTATIONS,
  defaultNewPageSetupName,
  formatPageSetupNumber,
  initialPageSetupLayout,
  initialPageSetupManagerSelection,
  isPageSetupDialogCommand,
  pageSetupChanged,
  pageSetupCommand,
  pageSetupDraft,
  pageSetupFieldErrorKey,
  pageSetupLayoutErrorKey,
  pageSetupLayouts,
  pageSetupEntryPlotSize,
  pageSetupManagerCurrentLayout,
  pageSetupManagerCurrentSetup,
  pageSetupManagerDetails,
  pageSetupManagerItems,
  pageSetupManagerModel,
  pageSetupManagerRows,
  pageSetupPlotSize,
  pageSetupSetCurrentCommand,
  newPageSetupInitialDraft,
  newPageSetupModel,
  quotePageSetupName,
} from '../src/cad/page-setup.ts';
import { baseStatus, en, layout, paper, zh } from "./bare-dialog-selector-typed-forms.ts";

test('Page Setup Manager dialog contract: official layout, real actions and short neutral reasons', async () => {
  const manager = await readModule('components/PageSetupManagerDialog.tsx');
  const dialog = await readModule('components/PageSetupDialog.tsx');
  assert.ok(manager.includes('createPortal('));
  assert.ok(manager.includes('role="dialog"'));
  assert.ok(manager.includes('aria-modal="true"'));
  assert.ok(manager.includes('data-testid="page-setup-manager"'));
  assert.ok(manager.includes('pageSetupManagerModel(shell.status, selectedId, library, selectedSetup)'));
  assert.ok(manager.includes('shell.runCommand(setCurrentCommand)'));
  assert.ok(manager.includes('<PageSetupDialog'));
  assert.ok(manager.includes('initialLayout={editing.layout}'));
  assert.ok(manager.includes('setupName={editing.setupName}'));
  assert.ok(manager.includes('initialDraft={editing.initialDraft}'));
  assert.ok(manager.includes("saveAs={editing.kind === 'new' ? editing.setupName : null}"));
  assert.ok(manager.includes('<NewPageSetupDialog'));
  assert.ok(manager.includes('library={library}'));
  assert.ok(manager.includes('targetLayout={model.captureLayout}'));
  assert.ok(manager.includes('onCreate={createNamedSetup}'));
  assert.ok(manager.includes('newPageSetupInitialDraft(shell.status, library, base, targetLayout)'));
  assert.ok(manager.includes("import { NewPageSetupDialog } from './NewPageSetupDialog.tsx'"));
  assert.ok(manager.includes("event.key !== 'Escape'"));
  assert.ok(manager.includes('previousFocusRef'));
  assert.ok(manager.includes('sectionRef.current?.focus?.({ preventScroll: true })'));
  assert.ok(manager.includes('data-pending="true"'));
  assert.ok(manager.includes('disabled={!setCurrentEnabled || busy}'));
  assert.ok(manager.includes('disabled={!modifyEnabled || busy}'));
  assert.ok(manager.includes('disabled={!model.buttons.importSetup.enabled || busy}'));
  assert.ok(manager.includes('disabled={!model.buttons.help.enabled}'));
  assert.ok(manager.includes('onContextMenu={event => { openRowMenu(item, event); }}'));
  assert.ok(manager.includes('<ContextMenu'));
  assert.ok(manager.includes("import { ContextMenu } from './ContextMenu.tsx'"));
  assert.ok(manager.includes("import './page-setup.css'"));
  assert.equal(/[\u3400-\u9fff\uf900-\ufaff]/.test(manager), false, 'no hardcoded CJK');
  // Official structure: Current layout, Page setups, Selected page setup
  // details, the bottom checkbox and Close/Help.
  assert.ok(manager.includes("t('page_setup_manager.current_layout')"));
  assert.ok(manager.includes("t('page_setup_manager.page_setups')"));
  assert.ok(manager.includes("t('page_setup_manager.current_page_setup')"));
  assert.ok(manager.includes("t('page_setup_manager.details')"));
  assert.ok(manager.includes("t('page_setup_manager.display_new_layout')"));
  const labels = [
    'page_setup_manager.set_current',
    'page_setup_manager.new',
    'page_setup_manager.modify',
    'page_setup_manager.import',
  ];
  let at = -1;
  for (const key of labels) {
    const index = manager.indexOf(`t('${key}')`);
    assert.ok(index > at, `${key} appears in official button order`);
    at = index;
  }
  assert.ok(manager.indexOf("t('page_setup_manager.close')") < manager.indexOf("t('page_setup_manager.help')"));
  // No pending note, pending badge, extra named section or developer wording.
  for (const forbidden of [
    'page_setup_manager.pending.note',
    'page_setup_manager.pending_badge',
    'page_setup_manager.pending.not_modeled',
    'page_setup_manager.named.hint',
    'data-testid="page-setup-manager-named"',
    'page_setup_manager.detail.provenance',
  ]) {
    assert.equal(manager.includes(forbidden), false, forbidden);
  }
  assert.ok(dialog.includes('readonly initialLayout?: string | null'));
  assert.ok(dialog.includes('initialLayout = null'));
  assert.ok(dialog.includes('layouts.some(layout => layout.name === initialLayout)'));
  assert.ok(dialog.includes('useConfirmDialogFocus('));
  assert.ok(dialog.includes('dialogRef'));
  assert.ok(dialog.includes('initialRef'));
  for (const catalog of [zh, en]) {
    for (const key of [
      'layout.menu.page_setup_manager', 'page_setup_manager.title',
      'page_setup_manager.current_layout', 'page_setup_manager.current_layout_none',
      'page_setup_manager.page_setups', 'page_setup_manager.current_page_setup',
      'page_setup_manager.none',
      'page_setup_manager.set_current', 'page_setup_manager.new',
      'page_setup_manager.modify', 'page_setup_manager.import',
      'page_setup_manager.close', 'page_setup_manager.help',
      'page_setup_manager.details', 'page_setup_manager.no_selection',
      'page_setup_manager.empty', 'page_setup_manager.display_new_layout',
      'page_setup_manager.pending.new', 'page_setup_manager.pending.import',
      'page_setup_manager.pending.help', 'page_setup_manager.pending.display_new_layout',
      'page_setup_manager.pending.no_selection', 'page_setup_manager.pending.set_current',
      'page_setup_manager.pending.set_current_current',
      'page_setup_manager.pending.set_current_no_layout',
      'page_setup_manager.pending.modify', 'page_setup_manager.pending.modify_named',
      'page_setup_manager.pending.rename_layout', 'page_setup_manager.pending.delete_layout',
      'page_setup_manager.detail.device_name', 'page_setup_manager.detail.plotter',
      'page_setup_manager.detail.paper_size', 'page_setup_manager.detail.where',
      'page_setup_manager.detail.description',
      'page_setup_manager.detail_value.none',
      'page_setup_manager.detail_value.not_applicable',
      'page_setup_manager.detail_value.description_none',
    ]) {
      assert.equal(typeof catalog[key], 'string', key);
      assert.ok(catalog[key].trim().length > 0, key);
    }
    for (const [key, value] of Object.entries(catalog)) {
      if (!key.startsWith('page_setup_manager.')) continue;
      assert.equal(/autocad|2024/i.test(value), false, `${key} has forbidden copy`);
      assert.doesNotMatch(
        value,
        /not (?:modeled|modelled)|this build|this host|reference placeholder|本构建|未建模|参考占位/i,
        `${key} keeps developer wording`,
      );
    }
  }
  for (const catalog of [zh, en]) {
    for (const key of [
      'page_setup_manager.current',
      'page_setup_manager.pending_badge',
      'page_setup_manager.pending.not_modeled',
      'page_setup_manager.pending.note',
      'page_setup_manager.named',
      'page_setup_manager.named.hint',
      'page_setup_manager.detail.plot_style_table',
      'page_setup_manager.detail.paper_name',
      'page_setup_manager.detail.width',
      'page_setup_manager.detail.height',
      'page_setup_manager.detail.scale',
      'page_setup_manager.detail.rotation',
      'page_setup_manager.detail.plot_area',
      'page_setup_manager.detail.provenance',
    ]) {
      assert.equal(key in catalog, false, `removed ${key}`);
    }
  }
});

test('New Page Setup model lists real bases and prefills the selected one', () => {
  const entry = {
    name: 'Setup1',
    paperName: 'A4', width: 210, height: 297,
    marginLeft: 5, marginBottom: 5, marginRight: 5, marginTop: 5,
    rotation: 0, scaleNumerator: 1, scaleDenominator: 1,
    plotType: 'layout', paperUnits: 'mm',
  };
  const library = {
    setups: [entry, { ...entry, name: 'Plot A3', paperName: 'A3', width: 420, height: 297, rotation: 90 }],
    cap: 32,
  };
  const status = {
    documentLabel: 'plan.dwg',
    layouts: [layout('Layout1', 1), layout('Layout2', 2)],
    activeSpace: { kind: 'paper', id: 1 },
  };
  assert.equal(defaultNewPageSetupName(null), 'Setup1');
  assert.equal(defaultNewPageSetupName({ setups: [], cap: 32 }), 'Setup1');
  assert.equal(defaultNewPageSetupName(library), 'Setup2');

  const model = newPageSetupModel(status, library, 'Layout1');
  assert.equal(model.titleKey, 'new_page_setup.title');
  assert.equal(model.nameLabelKey, 'new_page_setup.name');
  assert.equal(model.baseLabelKey, 'new_page_setup.base_setup');
  assert.deepEqual(
    model.options.map(option => [option.id, option.labelKey, option.label, option.pendingKey]),
    [
      ['none', 'new_page_setup.option.none', null, null],
      ['default_output_device', 'new_page_setup.option.default_output_device', null, 'new_page_setup.unavailable'],
      ['previous_plot', 'new_page_setup.option.previous_plot', null, 'new_page_setup.unavailable'],
      ['layout', null, '*Layout1*', null],
      ['named:Setup1', null, 'Setup1', null],
      ['named:Plot A3', null, 'Plot A3', null],
    ],
  );
  assert.equal(model.defaultBaseId, 'layout');
  assert.equal(model.defaultName, 'Setup2');
  assert.equal(model.nameInvalidKey, 'new_page_setup.name_invalid');
  assert.equal(model.nameExistsKey, 'new_page_setup.name_exists');
  assert.equal(model.helpPendingKey, 'new_page_setup.pending.help');
  const target = newPageSetupModel(status, library, 'Layout2');
  assert.equal(target.options.find(option => option.id === 'layout')?.label, '*Layout2*');

  const namedOption = model.options.find(option => option.id === 'named:Plot A3');
  assert.deepEqual(namedOption.base, { kind: 'named', entryName: 'Plot A3' });
  const expectedBase = {
    paperName: 'A3', width: '420', height: '297', scale: '1:1', rotation: '90',
  };
  assert.deepEqual(newPageSetupInitialDraft(status, library, namedOption.base, 'Layout1'), expectedBase);
  const layoutOption = model.options.find(option => option.id === 'layout');
  assert.deepEqual(newPageSetupInitialDraft(status, library, layoutOption.base, 'Layout1'), {
    paperName: 'A4', width: '210', height: '297', scale: '1:1', rotation: '0',
  });
  assert.deepEqual(newPageSetupInitialDraft(status, library, { kind: 'none' }, 'Layout1'), {
    paperName: 'A4', width: '210', height: '297', scale: '1:1', rotation: '0',
  });
  assert.equal(
    newPageSetupInitialDraft(
      { ...status, layouts: [layout('Layout1', 1, { paper: null })] },
      library,
      { kind: 'none' },
      'Layout1',
    ),
    null,
  );
  // The real options never invent named entries or a layout row that is absent.
  const noPaperLayout = newPageSetupModel({ ...status, layouts: [layout('Layout1', 1, { paper: null })] }, null, 'Layout1');
  assert.deepEqual(noPaperLayout.options.map(option => option.id), [
    'none', 'default_output_device', 'previous_plot', 'layout',
  ]);
});

test('New Page Setup dialog is mounted and hands a real name and base to the Page Setup dialog', async () => {
  const dialog = await readModule('components/NewPageSetupDialog.tsx');
  assert.ok(dialog.includes('createPortal('));
  assert.ok(dialog.includes('role="dialog"'));
  assert.ok(dialog.includes('aria-modal="true"'));
  assert.ok(dialog.includes('data-testid="new-page-setup"'));
  assert.ok(dialog.includes('newPageSetupModel(shell.status, library, targetLayout)'));
  assert.ok(dialog.includes("import './page-setup.css'"));
  assert.ok(dialog.includes('t(model.titleKey)'));
  assert.ok(dialog.includes('t(model.nameLabelKey)'));
  assert.ok(dialog.includes('t(model.baseLabelKey)'));
  assert.ok(dialog.includes('pageSetupLibraryNameToken(typed)'));
  assert.ok(dialog.includes('pageSetupLibraryEntry(library, typed)'));
  assert.ok(dialog.includes('t(model.nameInvalidKey)'));
  assert.ok(dialog.includes('t(model.nameExistsKey)'));
  assert.ok(dialog.includes('useConfirmDialogFocus('));
  assert.ok(dialog.includes('page-setup__backdrop--nested'));
  assert.ok(dialog.includes('data-testid="new-page-setup-name"'));
  assert.ok(dialog.includes('data-testid="new-page-setup-base"'));
  assert.ok(dialog.includes('role="listbox"'));
  assert.ok(dialog.includes('role="option"'));
  assert.ok(dialog.includes('disabled={disabled}'));
  assert.ok(dialog.includes('const base: NewPageSetupBase = chosen?.base ?? { kind: \'none\' };'));
  assert.ok(dialog.includes('onCreate(typed, base)'));
  assert.ok(dialog.includes('onClick={onClose}'));
  assert.ok(dialog.includes('disabled title={t(model.helpPendingKey)}'));
  assert.equal(dialog.includes('data-pending="true"'), false, 'no pending tags');
  assert.equal(dialog.includes('readOnly'), false, 'name input is editable');
  assert.equal(dialog.includes('<select'), false, 'Start with is a list, not a dropdown');
  assert.equal(dialog.includes('name_placeholder'), false, 'no placeholder copy');
  assert.equal(/[\u3400-\u9fff\uf900-\ufaff]/.test(dialog), false, 'no hardcoded CJK');
  for (const catalog of [zh, en]) {
    for (const key of [
      'new_page_setup.title', 'new_page_setup.name', 'new_page_setup.base_setup',
      'new_page_setup.option.none', 'new_page_setup.option.default_output_device',
      'new_page_setup.option.previous_plot', 'new_page_setup.name_exists',
      'new_page_setup.name_invalid', 'new_page_setup.ok', 'new_page_setup.cancel',
      'new_page_setup.help', 'new_page_setup.unavailable', 'new_page_setup.pending.help',
    ]) {
      assert.equal(typeof catalog[key], 'string', key);
      assert.ok(catalog[key].trim().length > 0, key);
    }
    for (const [key, value] of Object.entries(catalog)) {
      if (!key.startsWith('new_page_setup.')) continue;
      assert.equal(/autocad|2024/i.test(value), false, `${key} has forbidden copy`);
      assert.doesNotMatch(
        value,
        /unmounted|legacy|delivered|not (?:modeled|modelled)|this build|this host|本构建|未建模/i,
        `${key} keeps developer wording`,
      );
    }
  }
  assert.equal(en['new_page_setup.title'], 'New Page Setup');
  assert.equal(en['new_page_setup.name'], 'New page setup name:');
  assert.equal(en['new_page_setup.base_setup'], 'Start with:');
  assert.equal(en['new_page_setup.option.none'], '<None>');
  assert.equal(en['new_page_setup.option.default_output_device'], '<Default output device>');
  assert.equal(en['new_page_setup.option.previous_plot'], '<Previous Plot>');
  assert.equal(typeof zh['new_page_setup.title'], 'string');
  // The old unmounted-dialog copy and its pending keys are gone.
  for (const key of [
    'new_page_setup.name_placeholder', 'new_page_setup.pending.notice',
    'new_page_setup.pending.name', 'new_page_setup.pending.base_setup',
    'new_page_setup.pending.ok',
  ]) {
    assert.equal(key in zh, false, `zh-CN ${key} removed`);
    assert.equal(key in en, false, `en ${key} removed`);
  }
});

test('Page Setup Manager keeps the real New/Import entries and the official layout', async () => {
  const manager = await readModule('components/PageSetupManagerDialog.tsx');
  // `New...` opens the New Page Setup dialog and `Import...` opens the
  // source/name form (`page-setup-import.test.ts`); both stay gated by the host
  // model. The inline New name form is gone.
  assert.ok(manager.includes('disabled={!model.buttons.create.enabled || busy}'));
  assert.ok(manager.includes('onClick={openNewPageSetup}'));
  assert.ok(manager.includes('disabled={!model.buttons.importSetup.enabled || busy}'));
  assert.ok(manager.includes("import { NewPageSetupDialog } from './NewPageSetupDialog.tsx'"));
  assert.ok(manager.includes('newPageSetupInitialDraft(shell.status, library, base, targetLayout)'));
  assert.equal(manager.includes('pageSetupSaveCommand'), false, 'the save belongs to the Page Setup dialog');
  assert.equal(manager.includes('startPrompt(\'create\')'), false, 'no inline create prompt');
  assert.equal(manager.includes("t('page_setup_manager.pending.note')"), false);
  assert.equal(manager.includes('data-testid="page-setup-manager-named"'), false);
  assert.equal(manager.includes('const [creating, setCreating]'), false);
  // `Current page setup:` never shows the paper size; without a name binding it
  // renders `<None>`.
  assert.ok(manager.includes('data-testid="page-setup-manager-current-setup"'));
  assert.ok(manager.includes("currentSetupName ?? t('page_setup_manager.none')"));
  assert.equal(manager.includes('model.currentPageSetup.paper'), false);
  assert.ok(manager.includes('t(detail.valueKey)'));
  assert.ok(manager.includes('detail.value'));
  assert.ok(manager.includes("if (event.key !== 'Escape' || event.isComposing) return;"));
  assert.ok(manager.includes("onPointerDown={event => { if (event.target === event.currentTarget) requestClose(); }}"));
  assert.equal(/[\u3400-\u9fff\uf900-\ufaff]/.test(manager), false, 'no hardcoded CJK');
});
