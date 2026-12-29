// Split out of `plot-dialog.test.ts` (piece 3) to keep both files within the 500-line gate.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import { parseCadStatus } from '../src/cad/cad-status.ts';
import { localSelectorFor } from '../src/commands/local-selectors.ts';
import { admitCommandText, setCommandCatalog } from '../src/commands/commands.ts';
import { LOCAL_CHROME_COMMANDS } from '../src/commands/gating.ts';
import {
  PLOT_GROUP_ORDER,
  PLOT_OPTION_MUTUAL_EXCLUSIONS,
  PLOT_OPTION_ROWS,
  PLOT_ORIENTATION_ROWS,
  PLOT_SCALE_PRESETS,
  PLOT_UNAVAILABLE_KEY,
  formatPlotDimension,
  formatPlotPreviewNumber,
  formatPlotScaleNumber,
  isPlotDialogCommand,
  plotApplyCommand,
  plotDialogControls,
  plotDialogDraft,
  plotDialogHasDocument,
  plotDialogModel,
  plotDialogSpace,
  plotDialogTarget,
  plotDraftChanged,
  plotDraftError,
  plotOkAllowed,
  plotOrientation,
  plotOrientationRotation,
  plotUpsideDown,
  plotUpsideDownRotation,
  plotOptionsRespectExclusions,
  plotPaperLabel,
  plotScaleSelection,
} from '../src/cad/plot-dialog.ts';
import {
  chromeSurfaceSnapshot,
  closePlot,
  openLayerWalk,
  openPlot,
  resetChromeSurfaces,
} from '../src/chrome/surfaces.ts';

import { CJK, DEV_TONE, LAYOUT_A3, LAYOUT_A4, PAPER_A3, PAPER_A4, en, slice, status, zh } from "./bare-print.ts";


test('Printer/plotter and plot style show stored names read-only and never fabricate a device', async () => {
  const dialog = await readModule('components/PlotDialog.tsx');
  const sections = await readModule('components/PlotLayoutSections.tsx');
  // The long pending notes and "not applied" tags are gone from the catalog.
  for (const key of [
    'plot_dialog.printer.not_modelled',
    'plot_dialog.device.not_applied',
    'plot_dialog.pending.note',
    'plot_dialog.pending.tag',
  ]) {
    assert.equal(key in en, false, `en ${key} removed`);
    assert.equal(key in zh, false, `zh-CN ${key} removed`);
  }

  // Default state: no stored name -> localized None, never a fabricated
  // .pc3/.ctb value.
  const bare = plotDialogModel(status());
  assert.equal(bare.plotDevice, null);
  assert.equal(bare.plotStyle, null);
  assert.ok(dialog.includes('device={model.plotDevice}'));
  assert.ok(sections.includes("device ?? t('plot_dialog.value.none')"));
  assert.ok(dialog.includes("model.plotStyle ?? t('plot_dialog.value.none')"));

  // Real names travel from the layout's stored page setup verbatim.
  const namedPaper = {
    ...PAPER_A4, plotDevice: 'DWG To PDF.pc3', plotStyle: 'monochrome.ctb',
  };
  const named = plotDialogModel(status({
    layouts: [{ ...LAYOUT_A4, paper: namedPaper }],
  }));
  assert.equal(named.plotDevice, 'DWG To PDF.pc3');
  assert.equal(named.plotStyle, 'monochrome.ctb');

  // The official Printer/plotter rows are present and read-only; the stored
  // device name is shown verbatim in the Name combobox and Plotter row.
  assert.ok(sections.includes('plot_dialog.field.name'));
  assert.ok(sections.includes('plot_dialog.field.properties'));
  assert.ok(sections.includes('plot_dialog.field.plotter'));
  assert.ok(sections.includes('plot_dialog.field.where'));
  assert.ok(sections.includes('plot_dialog.field.description'));
  assert.ok(sections.includes('plot_dialog.value.printer_description'));
  assert.ok(sections.includes('plot_dialog.value.not_applicable'));
  assert.ok(sections.includes('plot-dialog__printer-grid'));
  // The stored style name is read-only; the table icon opens the inspector only
  // when a stored table name exists, with a neutral tooltip.
  assert.ok(dialog.includes('icon="table"'));
  assert.equal(dialog.includes('icon="pencil"'), false, 'the pencil icon is gone');
  assert.ok(dialog.includes('disabled={model.plotStyle === null}'));
  assert.ok(dialog.includes('openPlotStyleTableFromPlot(model.plotStyle)'));
  assert.equal(en['plot_dialog.field.plot_style_edit'], 'Plot style table');
  assert.equal(en['plot_dialog.style.inspect_hint'], 'Plot style table');
  assert.equal(zh['plot_dialog.field.plot_style_edit'], '打印样式表');
  assert.equal(zh['plot_dialog.style.inspect_hint'], '打印样式表');
  // No fabricated values in the copy, and no reference-product name.
  for (const [key, text] of Object.entries({
    'printer.description': en['plot_dialog.value.printer_description'],
    'style.note': en['plot_dialog.style.read_only_note'],
    'zh printer.description': zh['plot_dialog.value.printer_description'],
  })) {
    assert.equal(/\.pc3\s*\./i.test(text), false, `${key}: no fabricated PC3 file name`);
    assert.equal(/AutoCAD|2024/i.test(text), false, `${key}: no product name`);
  }
  assert.match(en['plot_dialog.value.printer_description'], /new plotter configuration name/i);
});

test('layout paper plotDevice/plotStyle are optional but strictly parsed', () => {
  const base = {
    documentLabel: 'plan.dwg', entityCount: 0, loading: false, importProgress: null,
    error: null, canOpen: true, canNew: true, gridEnabled: true, snapGridEnabled: false,
    snapSpacing: 10, orthoEnabled: false, iblEnabled: false, canSave: true, canPlot: true, canFit: true,
    backend: null, adapter: null, camera: null, importCount: 0, frameCount: 0,
    cursorWorld: null,
    selection: { count: 0, empty: true, rows: [], mixedKeys: [] },
    activeSpace: { kind: 'paper', id: 1 },
  };
  const layout = (paper) => ({
    id: 1, name: 'Sheet1', supported: true, reason: null, viewportCount: 0,
    paper: {
      ...PAPER_A4, ...paper,
    },
  });

  // Absent keys (an older host) keep parsing; null is "not reported".
  const absent = parseCadStatus({ ...base, layouts: [layout({})] });
  assert.equal(absent.layouts[0].paper.plotDevice, undefined);
  assert.equal(absent.layouts[0].paper.plotStyle, undefined);
  const nulled = parseCadStatus({
    ...base, layouts: [layout({ plotDevice: null, plotStyle: null })],
  });
  assert.equal(nulled.layouts[0].paper.plotDevice, null);
  assert.equal(nulled.layouts[0].paper.plotStyle, null);

  // Present names are carried verbatim from the wire.
  const named = parseCadStatus({
    ...base,
    layouts: [layout({ plotDevice: 'DWG To PDF.pc3', plotStyle: 'monochrome.ctb' })],
  });
  assert.equal(named.layouts[0].paper.plotDevice, 'DWG To PDF.pc3');
  assert.equal(named.layouts[0].paper.plotStyle, 'monochrome.ctb');
  const model = plotDialogModel(named);
  assert.equal(model.plotDevice, 'DWG To PDF.pc3');
  assert.equal(model.plotStyle, 'monochrome.ctb');

  // A malformed present name is a parse refusal, never a fabricated value.
  for (const paper of [
    { plotDevice: '' }, { plotDevice: '   ' }, { plotDevice: 42 },
    { plotDevice: true }, { plotDevice: [] }, { plotDevice: {} },
    { plotStyle: '' }, { plotStyle: '   ' }, { plotStyle: 42 },
    { plotStyle: false }, { plotStyle: [] },
  ]) {
    assert.throws(
      () => parseCadStatus({ ...base, layouts: [layout(paper)] }),
      /CAD_STATUS_INVALID/,
      JSON.stringify(paper),
    );
  }
});

test('the chrome surface store opens and closes plot idempotently', () => {
  resetChromeSurfaces();
  assert.equal(chromeSurfaceSnapshot().plot, false);
  openPlot();
  assert.equal(chromeSurfaceSnapshot().plot, true);
  // One chrome float at a time: opening another surface closes this dialog.
  openLayerWalk();
  assert.equal(chromeSurfaceSnapshot().plot, false);
  openPlot();
  closePlot();
  assert.equal(chromeSurfaceSnapshot().plot, false);
  closePlot();
  assert.equal(chromeSurfaceSnapshot().plot, false, 'a repeat close is a success');
  resetChromeSurfaces();
});

test('the dialog mounts through the shared surface with portal, modal and focus conventions', async () => {
  const dialog = await readModule('components/PlotDialog.tsx');
  const sections = await readModule('components/PlotLayoutSections.tsx');
  const optionsGroup = await readModule('components/PlotOptionsGroup.tsx');
  assert.ok(dialog.includes('createPortal('));
  assert.ok(dialog.includes('role="dialog"'));
  assert.ok(dialog.includes('aria-modal="true"'));
  assert.ok(dialog.includes('aria-labelledby="plot-dialog-heading"'));
  assert.ok(dialog.includes('data-testid="plot-dialog"'));
  assert.ok(dialog.includes('useConfirmDialogFocus('));
  assert.ok(dialog.includes('onPointerDown={event => { if (event.target === event.currentTarget) onClose(); }}'));
  assert.ok(dialog.includes("import './plot-dialog.css'"));
  assert.ok(dialog.includes("import { invoke } from '../host/invoke.ts'"));
  assert.equal(CJK.test(dialog), false, 'no hardcoded CJK');
  assert.equal(CJK.test(sections), false, 'no hardcoded CJK in shared sections');
  assert.equal(CJK.test(optionsGroup), false, 'no hardcoded CJK in PlotOptionsGroup');

  // Real data comes from the model projection, not from literals.
  assert.ok(dialog.includes('plotDialogModel(shell.status)'));
  assert.ok(dialog.includes('plotOkAllowed(shell.status, shellBusy)'));
  assert.ok(sections.includes('paper.label'));
  assert.ok(dialog.includes('scaleLabel={model.scaleLabel}'));
  assert.ok(dialog.includes('String(model.copies)'));
  assert.ok(dialog.includes("t('plot_dialog.value.page_setup_none')"));
  assert.ok(dialog.includes('orientation={shownOrientation}'));
  assert.ok(sections.includes('checked={orientation === row.id}'));
  assert.ok(sections.includes('plotOrientationRotation(row.id, upsideDown)'));
  assert.ok(sections.includes('checked={upsideDown}'));
  assert.ok(sections.includes('plotUpsideDownRotation(rotation ?? 0, event.target.checked)'));
  assert.ok(sections.includes('PLOT_ORIENTATION_ROWS.map(row =>'));
  assert.ok(dialog.includes('model.hasDocument'));
  assert.ok(dialog.includes('plot_dialog.no_document'));
  assert.ok(dialog.includes('plot_dialog.loading'));
  assert.ok(sections.includes('plot_dialog.paper_none'));
  assert.ok(sections.includes('plot_dialog.orientation_none'));

  // Official section order: left column then right column, with the shared
  // official groups in place.
  const order = [
    'data-testid="plot-dialog-page-setup"',
    '<PlotPrinterSection',
    '<PlotPaperSizeSection',
    'data-testid="plot-dialog-copies"',
    '<PlotPlotAreaSection',
    '<PlotPlotOffsetSection',
    '<PlotScaleSection',
    '<PlotStyleSection',
    '<PlotShadedSection',
    '<PlotOptionsGroup',
    '<PlotOrientationSection',
  ];
  let at = -1;
  for (const marker of order) {
    const index = dialog.indexOf(marker);
    assert.ok(index > at, `${marker} appears in official order`);
    at = index;
  }

  // Disabled controls carry the short neutral title; no pending tag, no long
  // pending note, no development note remains in the dialog or its sections.
  assert.ok(dialog.includes('t(PLOT_UNAVAILABLE_KEY)'));
  assert.ok(sections.includes('t(PLOT_UNAVAILABLE_KEY)'));
  for (const source of [dialog, sections, optionsGroup]) {
    assert.equal(source.includes('plot-dialog-pending-note'), false);
    assert.equal(source.includes('plot_dialog.pending.note'), false);
    assert.equal(source.includes('plot_dialog.pending.tag'), false);
    assert.equal(source.includes('plot_dialog.pending.hint'), false);
    assert.equal(source.includes('plot_dialog.edit.hint'), false);
    assert.equal(source.includes('plot_dialog.real.hint'), false);
    assert.equal(source.includes('data-pending'), false);
  }

  // Number of copies is a self-drawn disabled spinbox (value 1 + disabled
  // up/down arrow buttons) with its accessible name kept.
  const copies = slice(dialog, 'data-testid="plot-dialog-copies"', '<PlotPlotAreaSection');
  assert.ok(copies.includes('plot-dialog__spin'));
  assert.ok(copies.includes('name="chevronUp"'));
  assert.ok(copies.includes('name="chevronDown"'));
  assert.ok(copies.includes('disabled'));
  assert.ok(copies.includes('readOnly'));
  assert.ok(copies.includes('value={String(model.copies)}'));
  assert.ok(copies.includes("aria-label={t('plot_dialog.group.number_of_copies')}"));
  assert.equal(copies.includes('onClick'), false, 'spin arrows are disabled, not editable');

  // Paper size is a real catalog select; unknown/current and Custom... keep the
  // three editable fields, and every edit still goes through the draft binding.
  const paperSize = slice(sections, 'export function PlotPaperSizeSection', 'export interface PlotPlotAreaSectionProps');
  assert.ok(paperSize.includes('plotPaperSelectState('));
  assert.ok(paperSize.includes('PLOT_PAPER_CUSTOM_VALUE'));
  assert.ok(paperSize.includes('PLOT_PAPER_STORED_VALUE'));
  assert.ok(paperSize.includes('<select'));
  assert.ok(paperSize.includes('data-testid={`${idPrefix}-paper-select`}'));
  assert.ok(paperSize.includes("onChange('paperName'"));
  assert.ok(paperSize.includes("onChange('width'"));
  assert.ok(paperSize.includes("onChange('height'"));
  assert.ok(paperSize.includes("t('plot_dialog.value.custom_paper')"));
  assert.ok(paperSize.includes('disabled={!enabled}'));
  assert.ok(paperSize.includes("id={`${idPrefix}-paper-name`}"));
  assert.ok(paperSize.includes("id={`${idPrefix}-paper-width`}"));
  assert.ok(paperSize.includes("id={`${idPrefix}-paper-height`}"));

  // Paper preview is an aspect-correct inline SVG with dimension arrows; the
  // red printable boundary only appears from real inset data.
  const preview = slice(sections, 'function PaperPreview', 'export function PlotPrinterSection');
  assert.ok(sections.includes('plotPaperPreviewGeometry('));
  assert.ok(sections.includes(
    'plotPaperPreviewGeometry(previewWidth, previewHeight, paper.printableInset ?? null)',
  ));
  assert.ok(preview.includes('<svg'));
  assert.ok(preview.includes('viewBox="0 0 96 88"'));
  assert.ok(preview.includes('aria-hidden="true"'));
  assert.ok(preview.includes('plot-dialog__paper-sheet'));
  assert.ok(preview.includes('plot-dialog__paper-printable'));
  assert.ok(preview.includes('plot-dialog__paper-dim-label'));
  assert.ok(preview.includes('data-testid={`${idPrefix}-paper-preview`}'));
  assert.ok(preview.includes('geometry.printArea !== null'));

  // OK runs the host command directly and reports the host's verdict honestly.
  assert.ok(dialog.includes("invoke('cad_command', { command: 'PLOT' })"));
  assert.ok(dialog.includes('if (busy || !canOk) return;'));
  assert.ok(dialog.includes('setBusy(true)'));
  assert.ok(dialog.includes('setBusy(false)'));
  assert.ok(dialog.includes('setSubmitted(true)'));
  assert.ok(dialog.includes("t('plot_dialog.error.failed'"));
  assert.ok(dialog.includes('plot_dialog.error.refused'));
  assert.ok(dialog.includes('plot_dialog.submitted'));
  assert.ok(dialog.includes('role="alert"'));
  assert.ok(dialog.includes('role="status"'));
  // Feedback moved out of the body: success/submitted and errors render as one
  // line in the footer, never as the extra body message block.
  const footer = slice(dialog, '<footer className="plot-dialog__footer">', '</footer>');
  assert.ok(footer.includes('role="alert"'));
  assert.ok(footer.includes('role="status"'));
  assert.ok(footer.includes('{alertText}'));
  assert.ok(footer.includes('{statusText}'));
  assert.equal(dialog.includes('plot-dialog__messages'), false, 'no extra body message block');
  assert.equal(dialog.includes('plot-dialog__submitted'), false);
  // PLOT itself still goes straight to the host command (the bare word is
  // claimed by the local selector), while the page-setup write goes through the
  // shared command funnel exactly like the Page Setup form.
  assert.ok(dialog.includes('await shell.submitCommand(applyCommand)'));
  assert.ok(dialog.includes('plotApplyCommand(model, values, shownPlotType)'));
  assert.ok(dialog.includes('plotDraftChanged(model, values)'));
  assert.ok(dialog.includes('plotDraftError(model, values)'));
  assert.ok(dialog.includes('plotDialogDraft(model)'));
  assert.ok(dialog.includes('plotDialogControls(model)'));
  assert.ok(dialog.includes("t('plot_dialog.error.apply_failed'"));
  assert.ok(dialog.includes("t('plot_dialog.applied')"));

  // The editable page-setup fields exist in the shared Paper size / Plot scale
  // groups and only stay writable when the binding says so.
  assert.ok(sections.includes('${idPrefix}-paper-name'));
  assert.ok(sections.includes('${idPrefix}-paper-width'));
  assert.ok(sections.includes('${idPrefix}-paper-height'));
  assert.ok(sections.includes('${idPrefix}-scale-select'));
  assert.ok(sections.includes('PLOT_SCALE_PRESETS.map(preset =>'));
  assert.ok(dialog.includes('enabled: controls.paperSize.enabled'));
  assert.ok(dialog.includes('enabled: controls.scale.enabled'));
  assert.ok(dialog.includes('enabled={controls.orientation.enabled}'));
  assert.ok(sections.includes('disabled={!enabled}'));

  // Cancel closes; Preview/Help/More Options are disabled placeholders; Apply
  // to Layout is real and says why it is idle.
  assert.ok(dialog.includes('onClick={onClose}'));
  assert.ok(dialog.includes('disabled={!canApply}'));
  assert.ok(dialog.includes("t('plot_dialog.apply.unchanged')"));
  assert.ok(dialog.includes("t('plot_dialog.preview')"));
  assert.ok(dialog.includes("t('plot_dialog.help')"));
  assert.ok(dialog.includes("label={t('plot_dialog.more_options')}"));

  // The Plot options group moved to its own component and its checkboxes are
  // read-only truth/pending rows with a short title and no note/tag.
  assert.ok(dialog.includes("import { PlotOptionsGroup } from './PlotOptionsGroup.tsx'"));
  assert.ok(dialog.includes('<PlotOptionsGroup />'));
  assert.ok(optionsGroup.includes('rows = PLOT_OPTION_ROWS'));
  assert.ok(optionsGroup.includes('rows.map(row =>'));
  assert.ok(optionsGroup.includes('t(row.labelKey)'));
  assert.ok(optionsGroup.includes('t(row.reasonKey)'));
  assert.ok(optionsGroup.includes('checked={row.checked === true}'));
  assert.ok(optionsGroup.includes('readOnly'));
  assert.ok(optionsGroup.includes('disabled'));
  assert.ok(optionsGroup.includes('data-testid={`plot-option-${row.id}`}'));
  assert.equal(optionsGroup.includes('onClick'), false);
  assert.equal(optionsGroup.includes('onChange'), false);
  assert.equal(optionsGroup.includes('defaultChecked'), false);
  assert.equal(optionsGroup.includes('plot_dialog.option.note'), false);
  assert.equal(optionsGroup.includes('plot_dialog.pending.tag'), false);

  // The PDF Options entry follows the real file output capability (a ready
  // drawing), not the official Plot-to-file checkbox, and opens the independent
  // PDF Options dialog; the Plot dialog itself stays open.
  assert.ok(dialog.includes("import { PdfOptionsDialog } from './PdfOptionsDialog.tsx'"));
  assert.ok(dialog.includes("import { pdfOptionsEntry } from '../cad/pdf-options.ts'"));
  assert.ok(dialog.includes('const [pdfOptionsOpen, setPdfOptionsOpen] = useState(false);'));
  assert.ok(dialog.includes('pdfOptionsEntry({ hasDocument: model.hasDocument })'));
  assert.ok(dialog.includes('hasDocument: model.hasDocument'));
  assert.equal(dialog.includes('plotToFile: controls.plotToFile.checked'), false,
    'PDF Options no longer depends on the Plot-to-file checkbox state');
  assert.ok(dialog.includes('setPdfOptionsOpen(true)'));
  assert.ok(sections.includes('data-testid={`${idPrefix}-pdf-options`}'));
  assert.ok(sections.includes("t('plot_dialog.pdf_options')"));
  assert.ok(sections.includes("t('plot_dialog.pdf_options_hint')"));
  assert.ok(dialog.includes('{pdfOptionsOpen ? ('));
  assert.ok(dialog.includes('<PdfOptionsDialog onClose={() => setPdfOptionsOpen(false)} />'));

  // The Printer/plotter group has disabled fields, real read-only device values
  // and exactly one handler: the PDF Options button.
  const printer = slice(sections, 'export function PlotPrinterSection', 'export interface PlotPaperSizeSectionProps');
  assert.ok(printer.includes('disabled'));
  assert.ok(printer.includes("t('plot_dialog.value.printer_description')"));
  assert.ok(printer.includes("t(plotToFile.pendingKey)"));
  assert.ok(printer.includes('checked={plotToFile.checked}'));
  assert.equal((printer.match(/onClick=/g) ?? []).length, 1,
    'only the PDF Options button is clickable in the printer group');
  assert.equal(printer.includes('onChange'), false);
  assert.equal(printer.includes('defaultChecked'), false);

  // Plot offset and Shaded viewport options remain disabled controls with no
  // handlers; Plot area now edits the real stored `plot_type`.
  const plotArea = slice(sections, 'export function PlotPlotAreaSection', 'export interface PlotPlotOffsetSectionProps');
  const plotOffset = slice(sections, 'export function PlotPlotOffsetSection', 'export interface PlotScaleSectionProps');
  const shaded = slice(sections, 'export function PlotShadedSection', 'export interface PlotOrientationSectionProps');
  for (const [name, block] of [['plot offset', plotOffset], ['shaded', shaded]]) {
    assert.ok(block.length > 0, name);
    assert.ok(block.includes('disabled'), `${name} has disabled controls`);
    assert.equal(block.includes('onClick'), false, `${name} has no clickable pending control`);
    assert.equal(block.includes('onChange'), false, `${name} has no writable pending control`);
    assert.equal(block.includes('defaultChecked'), false, `${name} has no fake checked default`);
  }
  assert.ok(plotArea.includes('PLOT_AREA_OPTIONS.map'));
  assert.ok(plotArea.includes('plotAreaFromToken'));
  assert.ok(plotArea.includes('plotAreaOptionEnabled'));
  assert.ok(plotArea.includes('disabled={disabled}'));
  assert.ok(plotArea.includes('disabled={!option.enabled}'));
  assert.ok(plotArea.includes('onChange={event =>'));
  assert.ok(plotArea.includes('data-testid={`${idPrefix}-what-to-plot`}'));
  assert.ok(plotArea.includes("t(option.labelKey)"));
  assert.ok(dialog.includes('plotType={shownPlotType}'));
  assert.ok(dialog.includes('enabled={controls.plotArea.enabled}'));
  assert.ok(dialog.includes('setAreaDraft(kind)'));
  assert.ok(dialog.includes('printableInset: model.printableInset'));
  assert.ok(dialog.includes('paper={paperView}'));

  const css = await readModule('components/plot-dialog.css');
  assert.ok(css.includes('.plot-dialog__backdrop'));
  assert.ok(css.includes('.plot-dialog__columns'));
  assert.ok(css.includes('.plot-dialog__footer'));
  assert.ok(css.includes('.plot-dialog__printer-grid'));
  assert.ok(css.includes('.plot-dialog__control[disabled]'));
  assert.ok(css.includes('min(745px'));
  assert.ok(css.includes('.plot-dialog--page-setup'));
  assert.ok(css.includes('min(700px'));
  assert.ok(css.includes('.plot-dialog__paper-preview-svg'));
  assert.ok(css.includes('.plot-dialog__paper-printable'));
  assert.ok(css.includes('.plot-dialog__spin'));
  assert.ok(css.includes('.plot-dialog__feedback'));
  assert.equal(CJK.test(css), false, 'no hardcoded CJK in the stylesheet');
});

test('the surface, App, ChromeSurfaces and selector table wire bare PLOT/PRINT to the dialog', async () => {
  const surfaces = await readModule('chrome/surfaces.ts');
  assert.ok(surfaces.includes('readonly plot: boolean'));
  assert.ok(surfaces.includes('plot: false,'));
  assert.ok(surfaces.includes('export function openPlot()'));
  assert.ok(surfaces.includes('export function closePlot()'));

  const chrome = await readModule('components/ChromeSurfaces.tsx');
  assert.ok(chrome.includes("import { PlotDialog } from './PlotDialog.tsx'"));
  assert.ok(chrome.includes('{state.plot ? <PlotDialog onClose={closePlot} /> : null}'));

  const app = await readModule('App.tsx');
  assert.ok(app.includes('openPlot,'));

  const selectors = await readModule('commands/local-selectors.ts');
  assert.ok(selectors.includes("import { isPlotDialogCommand } from '../cad/plot-dialog.ts'"));
  assert.ok(selectors.includes('readonly openPlot: () => void;'));
  assert.ok(selectors.includes("if (isPlotDialogCommand(text)) return { kind: 'plot' };"));
  assert.ok(selectors.includes("case 'plot': openPlot(); break;"));
});
