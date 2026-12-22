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

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');

const paper = {
  name: 'A4', width: 210, height: 297, scaleNumerator: 1, scaleDenominator: 1,
  rotation: 0, provenance: 'default',
};
const layout = (name, id, extra = {}) => ({
  id, name, supported: true, reason: null, viewportCount: 0, paper, ...extra,
});
const baseStatus = {
  documentLabel: 'plan.dwg', entityCount: 1, loading: false, importProgress: null,
  error: null, canOpen: true, canNew: true, gridEnabled: true, snapGridEnabled: false,
  snapSpacing: 10, orthoEnabled: false, iblEnabled: false, canSave: true, canPlot: true, canFit: true,
  backend: null, adapter: null, camera: null, importCount: 0, frameCount: 0,
  cursorWorld: null,
  selection: { count: 0, empty: true, rows: [], mixedKeys: [] },
};

test('bare PAGESETUP is the dialog selector while typed forms stay argument commands', () => {
  assert.equal(isPageSetupDialogCommand('PAGESETUP'), true);
  assert.equal(isPageSetupDialogCommand(' pagesetup '), true);
  assert.equal(isPageSetupDialogCommand('PAGESETUP Layout1 A4 210 297'), false);
  assert.equal(isPageSetupDialogCommand('-PAGESETUP'), false);
  assert.deepEqual(localSelectorFor('PAGESETUP', 'desktop'), { kind: 'pageSetup' });
  assert.deepEqual(localSelectorFor(' pagesetup ', 'mobile'), { kind: 'pageSetup' });
  assert.equal(localSelectorFor('PAGESETUP Layout1 A4 210 297', 'desktop'), null);
  assert.equal(ARGUMENT_COMMANDS.PAGESETUP.parse('Layout1 A4 210 297 1:1 90'), true);
  assert.equal(ARGUMENT_COMMANDS.PAGESETUP.parse(''), false);
});

test('page setup model selects the active layout and validates every field', () => {
  const status = {
    layouts: [layout('Layout1', 1), layout('Layout2', 2)],
    activeSpace: { kind: 'paper', id: 2 },
  };
  assert.equal(initialPageSetupLayout(status), 'Layout2');
  assert.equal(initialPageSetupLayout({ layouts: status.layouts, activeSpace: { kind: 'model' } }), 'Layout1');
  assert.equal(initialPageSetupLayout(null), null);
  assert.equal(pageSetupLayouts(status).length, 2);
  assert.equal(formatPageSetupNumber(1), '1');
  assert.equal(formatPageSetupNumber(-0), '0');
  const draft = pageSetupDraft(paper);
  assert.deepEqual(draft, { paperName: 'A4', width: '210', height: '297', scale: '1:1', rotation: '0' });
  assert.deepEqual([...PAGE_SETUP_ROTATIONS], ['0', '90', '180', '270']);
  assert.equal(pageSetupChanged(paper, draft), false);
  assert.equal(pageSetupChanged(paper, { ...draft, paperName: 'A3', width: '420', rotation: '90' }), true);
  assert.equal(pageSetupChanged(paper, { ...draft, scale: '1:0' }), null);
  assert.equal(pageSetupCommand('Layout1', { ...draft, paperName: 'A3', width: '420', rotation: '90', scale: '1:2' }),
    'PAGESETUP Layout1 A3 420 297 1:2 90');
  // A name with spaces is quoted with the host grammar's own name convention,
  // so a drawing whose layout/paper names contain spaces stays writable.
  assert.equal(pageSetupCommand('Layout 1', draft), 'PAGESETUP "Layout 1" A4 210 297 1:1 0');
  assert.equal(
    pageSetupCommand('Layout1', { ...draft, paperName: 'ISO A4 (210.00 x 297.00 MM)' }),
    'PAGESETUP Layout1 "ISO A4 (210.00 x 297.00 MM)" 210 297 1:1 0',
  );
  assert.equal(pageSetupCommand('Layout "1"', draft), null, 'a quote inside a name is not representable');
  assert.equal(pageSetupCommand('Layout1', { ...draft, width: '0' }), null);
  assert.equal(quotePageSetupName('A4'), 'A4');
  assert.equal(quotePageSetupName(' ISO A4 '), '"ISO A4"');
  assert.equal(quotePageSetupName(''), null);
  assert.equal(quotePageSetupName('A"4'), null);
  assert.equal(quotePageSetupName('A\u0001B'), null);
  for (const [field, value, key] of [
    ['paperName', '', 'page_setup.error.paper_name'],
    ['paperName', 'A"4', 'page_setup.error.paper_name'],
    ['width', '0', 'page_setup.error.size'],
    ['height', 'x', 'page_setup.error.size'],
    ['scale', '1', 'page_setup.error.scale'],
    ['scale', '1:0', 'page_setup.error.scale'],
    ['rotation', '45', 'page_setup.error.rotation'],
  ]) {
    assert.equal(pageSetupFieldErrorKey(field, value), key, `${field}=${value}`);
  }
  // A paper name with spaces is a real stored value, not an error.
  assert.equal(pageSetupFieldErrorKey('paperName', 'ISO A4 (210.00 x 297.00 MM)'), null);
  assert.equal(pageSetupLayoutErrorKey('Layout1'), null);
  assert.equal(pageSetupLayoutErrorKey('Layout 1'), null);
  assert.equal(pageSetupLayoutErrorKey('Layout "1"'), 'page_setup.error.layout_name');
  assert.equal(pageSetupLayoutErrorKey(''), 'page_setup.error.layout_name');
});

test('layout paper status parses strictly and remains optional for older hosts', () => {
  const status = parseCadStatus({ ...baseStatus, layouts: [layout('Layout1', 1, { paper })] });
  const row = (status.layouts ?? [])[0];
  assert.equal(row.paper?.name, 'A4');
  assert.equal(row.paper?.rotation, 0);
  const older = parseCadStatus({ ...baseStatus, layouts: [{ id: 1, name: 'Layout1', supported: true, reason: null, viewportCount: 0 }] });
  assert.equal((older.layouts ?? [])[0].paper, undefined);
  for (const bad of [
    { ...paper, provenance: 'guessed' },
    { ...paper, rotation: 45 },
    { ...paper, width: -1 },
    { ...paper, scaleDenominator: 0 },
    { ...paper, name: 7 },
  ]) {
    assert.throws(() => parseCadStatus({
      ...baseStatus,
      layouts: [layout('Layout1', 1, { paper: bad })],
    }), /CAD_STATUS_INVALID/);
  }
});

test('the Page Setup dialog mounts through the shared chrome surface and keys exist', async () => {
  const dialog = await readModule('components/PageSetupDialog.tsx');
  const sections = await readModule('components/PlotLayoutSections.tsx');
  const optionsGroup = await readModule('components/PlotOptionsGroup.tsx');
  assert.ok(dialog.includes('createPortal('));
  assert.ok(dialog.includes('role="dialog"'));
  assert.ok(dialog.includes('aria-modal="true"'));
  assert.ok(dialog.includes('aria-labelledby="page-setup-heading"'));
  assert.ok(dialog.includes('data-testid="page-setup"'));
  assert.ok(dialog.includes('useConfirmDialogFocus('));
  assert.ok(dialog.includes('pageSetupLayouts(shell.status)'));
  assert.ok(dialog.includes('pageSetupCommandWithPlotArea('));
  assert.ok(dialog.includes('selectedLayout.name,'));
  assert.ok(dialog.includes('storedPlotType,'));
  assert.ok(dialog.includes('shownPlotType,'));
  assert.ok(dialog.includes('await shell.submitCommand(line)'));
  assert.ok(dialog.includes("import './plot-dialog.css'"));
  assert.equal(/[\u3400-\u9fff\uf900-\ufaff]/.test(dialog), false, 'no hardcoded CJK');

  // Official Page Setup title (`Page Setup - <setup name>`), Name semantics and
  // footer row. The Name row is a read-only name + sheet icon, never a layout
  // `<select>`; a layout without a name binding shows `<None>`.
  assert.ok(dialog.includes("t('page_setup.title_space', { space: setupDisplayName })"));
  assert.ok(dialog.includes("t('page_setup.name_none')"));
  assert.ok(dialog.includes('setupName'));
  assert.ok(dialog.includes('data-testid="page-setup-name-value"'));
  assert.ok(dialog.includes('<Icon name="drawing" size={28} />'));
  assert.equal(dialog.includes('<select'), false, 'Name is not a layout selector');
  assert.equal(dialog.includes('pageSetupLayouts(shell.status).map'), false);
  assert.ok(dialog.includes("t('page_setup.ok')"));
  assert.ok(dialog.includes("t('page_setup.cancel')"));
  assert.ok(dialog.includes("t('page_setup.help')"));
  assert.ok(dialog.includes("t('page_setup.preview')"));
  assert.ok(
    /<Button size="xs" disabled title=\{t\(PLOT_UNAVAILABLE_KEY\)\}>\s*\{t\('page_setup\.preview'\)\}/.test(dialog),
    'Preview... stays a disabled official control',
  );
  // A new named setup writes the values to the layout and captures them with
  // the existing `PAGESETUP SAVE` form (two sequential submits, no new host
  // command).
  assert.ok(dialog.includes('pageSetupSaveCommand(saveAs, selectedLayout.name)'));
  assert.ok(dialog.includes('await shell.submitCommand(line)'));
  assert.ok(dialog.includes('if (saveLine !== null) await shell.submitCommand(saveLine)'));
  assert.ok(dialog.includes('onSaved?.()'));
  assert.ok(dialog.includes("t('page_setup.error.name')"));

  // The custom layout-list form is gone: the dialog reuses the Plot dialog's
  // official sections and its Plot options group with the five Page Setup rows.
  assert.ok(dialog.includes('PlotPrinterSection'));
  assert.ok(dialog.includes('PlotPaperSizeSection'));
  assert.ok(dialog.includes('PlotPlotAreaSection'));
  assert.ok(dialog.includes('PlotPlotOffsetSection'));
  assert.ok(dialog.includes('PlotScaleSection'));
  assert.ok(dialog.includes('PlotShadedSection'));
  assert.ok(dialog.includes('PlotOrientationSection'));
  assert.ok(dialog.includes('PlotStyleSection'));
  assert.ok(dialog.includes('showDisplayPlotStyles'));
  assert.ok(dialog.includes('rows={PAGE_SETUP_OPTION_ROWS}'));
  assert.ok(dialog.includes("import { PlotStyleSection } from './PlotDialog.tsx';"));
  assert.ok(dialog.includes('idPrefix="page-setup"'));
  assert.ok(optionsGroup.includes('readonly rows?: readonly PlotOptionRow[]'));
  assert.ok(sections.includes('export function PlotPrinterSection'));
  assert.equal(dialog.includes('page-setup__layout'), false, 'no custom layout list');
  assert.equal(dialog.includes('page-setup__badge'), false, 'no custom badges');
  assert.equal(dialog.includes('page_setup.hint'), false, 'no development hint');
  assert.equal(dialog.includes('page_setup.reset'), false, 'no custom Reset button');
  assert.equal(dialog.includes('page_setup.apply'), false, 'no custom Apply button');
  assert.equal(dialog.includes('data-pending'), false, 'no pending tags');
  assert.equal(dialog.includes('dialog.options.close'), false, 'Close is Cancel in the official trio');
  // Real read/write/failure stay: PAGESETUP write, readback and host reason.
  assert.ok(dialog.includes('pageSetupChanged'));
  assert.ok(dialog.includes('pageSetupFieldErrorKey'));
  assert.ok(dialog.includes('setDraft(null)'));
  assert.ok(dialog.includes("t('page_setup.error.failed'"));
  assert.ok(dialog.includes("t('page_setup.applied')"));
  assert.ok(dialog.includes('role="alert"'));
  assert.ok(dialog.includes('role="status"'));
  assert.ok(dialog.includes("t('plot_dialog.unavailable')") || dialog.includes('t(PLOT_UNAVAILABLE_KEY)'));

  const surfaces = await readModule('chrome/surfaces.ts');
  assert.ok(surfaces.includes('readonly pageSetup: boolean'));
  assert.ok(surfaces.includes('export function openPageSetup()'));
  assert.ok(surfaces.includes('export function closePageSetup()'));
  const chrome = await readModule('components/ChromeSurfaces.tsx');
  assert.ok(chrome.includes("import { PageSetupManagerDialog } from './PageSetupManagerDialog.tsx'"));
  assert.ok(chrome.includes('{state.pageSetup ? <PageSetupManagerDialog onClose={closePageSetup} /> : null}'));
  const app = await readModule('App.tsx');
  assert.ok(app.includes('openPageSetup,'));
  const selectors = await readModule('commands/local-selectors.ts');
  assert.ok(selectors.includes("case 'pageSetup': openPageSetup(); break;"));
  for (const catalog of [zh, en]) {
    for (const key of ['page_setup.title_space', 'page_setup.name_none',
      'page_setup.paper_name', 'page_setup.width', 'page_setup.height',
      'page_setup.scale',
      'page_setup.no_paper', 'page_setup.no_document', 'page_setup.empty',
      'page_setup.ok', 'page_setup.cancel', 'page_setup.help',
      'page_setup.preview', 'page_setup.applied', 'page_setup.error.name',
      'page_setup.error.paper_name', 'page_setup.error.size', 'page_setup.error.scale',
      'page_setup.error.rotation', 'page_setup.error.layout_name', 'page_setup.error.failed',
      'draw.kind.pagesetup.hint']) {
      assert.equal(typeof catalog[key], 'string', key);
      assert.ok(catalog[key].trim().length > 0, key);
    }
  }
  // Removed custom-form, provenance/rotation-label and development-tone keys.
  for (const key of [
    'page_setup.hint', 'page_setup.layouts', 'page_setup.active',
    'page_setup.apply', 'page_setup.reset', 'page_setup.title',
    'page_setup.provenance', 'page_setup.provenance.imported',
    'page_setup.provenance.authored', 'page_setup.provenance.default',
    'page_setup.rotation.0', 'page_setup.rotation.90',
    'page_setup.rotation.180', 'page_setup.rotation.270',
  ]) {
    assert.equal(key in zh, false, `zh-CN ${key} removed`);
    assert.equal(key in en, false, `en ${key} removed`);
  }
});

test('Page Setup Manager model projects real layouts, details and real/pending actions', () => {
  const status = {
    documentLabel: 'plan.dwg',
    layouts: [
      layout('Layout1', 1, { paper: null }),
      layout('Layout2', 2, {
        paper: { ...paper, name: 'A3', width: 420, height: 297, scaleNumerator: 1, scaleDenominator: 2, rotation: 90 },
      }),
      layout('Locked', 3, { supported: false }),
    ],
    activeSpace: { kind: 'paper', id: 2 },
  };
  assert.deepEqual(pageSetupManagerCurrentLayout(status), { kind: 'paper', name: 'Layout2' });
  assert.deepEqual(pageSetupManagerCurrentLayout({ ...status, activeSpace: { kind: 'model' } }), { kind: 'model', name: null });
  assert.deepEqual(pageSetupManagerCurrentLayout({ layouts: status.layouts, activeSpace: { kind: 'model' } }), { kind: 'none', name: null });
  assert.equal(pageSetupManagerCurrentLayout({ ...status, activeSpace: { kind: 'paper', id: 99 } }).name, null);

  const rows = pageSetupManagerRows(status);
  assert.deepEqual(rows.map(row => [row.id, row.label, row.current]), [
    [1, '*Layout1*', false],
    [2, '*Layout2*', true],
    [3, '*Locked*', false],
  ]);
  assert.equal(pageSetupPlotSize(rows[1].paper), 'A3 (420 x 297 mm)');
  assert.equal(pageSetupEntryPlotSize({
    name: 'Plot A3',
    paperName: 'ISO A3 (420.00 x 297.00 MM)',
    width: 420, height: 297,
    marginLeft: 5, marginBottom: 5, marginRight: 5, marginTop: 5,
    rotation: 90, scaleNumerator: 1, scaleDenominator: 2,
    plotType: 'extents', paperUnits: 'mm',
  }), 'ISO A3 (420.00 x 297.00 MM) (420 x 297 mm)');
  assert.deepEqual(
    pageSetupManagerItems(status).map(item => [item.key, item.kind, item.label, item.current]),
    [
      ['layout:1', 'layout', '*Layout1*', false],
      ['layout:2', 'layout', '*Layout2*', true],
      ['layout:3', 'layout', '*Locked*', false],
    ],
  );
  assert.equal(initialPageSetupManagerSelection(status), 2);
  assert.equal(initialPageSetupManagerSelection({ ...status, activeSpace: { kind: 'model' } }), 1);
  assert.equal(initialPageSetupManagerSelection(null), null);

  const model = pageSetupManagerModel(status, 1);
  assert.equal(model.selected?.id, 1);
  assert.equal(model.selectedItem?.key, 'layout:1');
  assert.equal(model.selectedItem?.label, '*Layout1*');
  assert.equal(model.captureLayout, 'Layout2');
  assert.deepEqual(model.items.map(item => item.key), ['layout:1', 'layout:2', 'layout:3']);
  assert.equal(model.currentLayout.name, 'Layout2');
  // The layout stores values, never the name of an applied named setup, so the
  // `Current page setup:` line reports `<None>` instead of the paper size or a
  // guessed library entry.
  assert.equal(model.currentPageSetup, null);
  assert.equal(model.buttons.setCurrent.enabled, true);
  assert.equal(model.buttons.setCurrent.command, 'SPACE #1');
  assert.equal(model.buttons.setCurrent.pendingKey, null);
  assert.equal(model.buttons.modify.enabled, true);
  assert.equal(model.buttons.modify.pendingKey, null);
  // `New...` opens the New Page Setup dialog only with the drawing's named
  // library readable (it lists real bases and refuses duplicate names).
  assert.equal(model.buttons.create.enabled, false);
  assert.equal(model.buttons.create.command, null);
  assert.equal(model.buttons.create.pendingKey, 'page_setup_manager.named.unavailable');
  assert.equal(model.buttons.importSetup.enabled, false);
  assert.equal(
    model.buttons.importSetup.pendingKey,
    'page_setup_manager.named.unavailable',
    'without the page-setup read lane Import stays disabled with an honest reason',
  );
  const withLibrary = pageSetupManagerModel(status, 1, { setups: [], cap: 32 });
  assert.equal(withLibrary.buttons.importSetup.enabled, true);
  assert.equal(withLibrary.buttons.importSetup.pendingKey, null);
  assert.equal(withLibrary.buttons.create.enabled, true);
  assert.equal(withLibrary.buttons.create.pendingKey, null);
  assert.equal(model.buttons.help.enabled, false);
  assert.equal(model.buttons.help.pendingKey, 'page_setup_manager.pending.help');
  assert.equal(model.buttons.close.enabled, true);
  assert.equal(model.displayWhenCreatingNewLayout.enabled, false);
  assert.equal(model.displayWhenCreatingNewLayout.pendingKey, 'page_setup_manager.pending.display_new_layout');

  const locked = pageSetupManagerModel(status, 3);
  assert.equal(locked.buttons.setCurrent.enabled, false);
  assert.equal(locked.buttons.setCurrent.command, null);
  assert.equal(locked.buttons.setCurrent.pendingKey, 'page_setup_manager.pending.set_current');
  assert.equal(locked.buttons.modify.enabled, false);
  assert.equal(locked.buttons.modify.pendingKey, 'page_setup_manager.pending.modify');
  const active = pageSetupManagerModel(status, 2);
  assert.equal(active.buttons.setCurrent.enabled, false);
  assert.equal(active.buttons.setCurrent.command, null);
  assert.equal(active.buttons.setCurrent.pendingKey, 'page_setup_manager.pending.set_current_current');
  assert.equal(pageSetupSetCurrentCommand(rows[0]), 'SPACE #1');
  assert.equal(pageSetupSetCurrentCommand(rows[1]), null);
  assert.equal(pageSetupSetCurrentCommand(rows[2]), null);
  assert.equal(pageSetupSetCurrentCommand(null), null);

  const details = pageSetupManagerDetails(rows[1]);
  assert.deepEqual(details.map(detail => detail.id), [
    'device_name', 'plotter', 'paper_size', 'where', 'description',
  ]);
  assert.deepEqual(details.find(detail => detail.id === 'paper_size'), {
    id: 'paper_size',
    labelKey: 'page_setup_manager.detail.paper_size',
    value: 'A3 (420 x 297 mm)',
    valueKey: null,
  });
  for (const [id, valueKey] of [
    ['device_name', 'page_setup_manager.detail_value.none'],
    ['plotter', 'page_setup_manager.detail_value.none'],
    ['where', 'page_setup_manager.detail_value.not_applicable'],
    ['description', 'page_setup_manager.detail_value.description_none'],
  ]) {
    const row = details.find(detail => detail.id === id);
    assert.equal(row?.value, null, id);
    assert.equal(row?.valueKey, valueKey, id);
  }
  // A layout that really stores a plot device name shows it; the description
  // stays empty instead of claiming the no-plotter placeholder.
  const withDevice = pageSetupManagerDetails({
    ...rows[1],
    paper: { ...rows[1].paper, plotDevice: 'DWG To PDF.pc3' },
  });
  assert.equal(withDevice.find(detail => detail.id === 'device_name')?.value, 'DWG To PDF.pc3');
  assert.equal(withDevice.find(detail => detail.id === 'device_name')?.valueKey, null);
  assert.equal(withDevice.find(detail => detail.id === 'description')?.value, '');
  const noPaper = pageSetupManagerDetails(rows[0]);
  assert.equal(noPaper.length, 5);
  assert.equal(noPaper.every(detail => detail.valueKey !== null), true);
  assert.equal(
    noPaper.find(detail => detail.id === 'paper_size')?.valueKey,
    'page_setup_manager.detail_value.none',
  );
  // No name-to-layout binding exists, so the Manager always says `<None>`
  // rather than showing the paper size or inventing an applied setup.
  assert.equal(pageSetupManagerCurrentSetup(status), null);
  assert.equal(pageSetupManagerCurrentSetup({ ...status, activeSpace: { kind: 'model' } }), null);
  assert.equal(
    pageSetupManagerCurrentSetup({ ...status, layouts: [layout('Layout1', 1, { paper: null })], activeSpace: { kind: 'paper', id: 1 } }),
    null,
  );
});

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
  assert.ok(manager.includes('disabled={!setCurrentEnabled}'));
  assert.ok(manager.includes('disabled={!modifyEnabled}'));
  assert.ok(manager.includes('disabled={!model.buttons.importSetup.enabled}'));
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
  assert.ok(manager.includes('disabled={!model.buttons.create.enabled}'));
  assert.ok(manager.includes('onClick={openNewPageSetup}'));
  assert.ok(manager.includes('disabled={!model.buttons.importSetup.enabled}'));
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
  assert.ok(manager.includes("onPointerDown={event => { if (event.target === event.currentTarget) onClose(); }}"));
  assert.equal(/[\u3400-\u9fff\uf900-\ufaff]/.test(manager), false, 'no hardcoded CJK');
});
