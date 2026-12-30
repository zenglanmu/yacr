// Plot / Export PDF / PDF Options / Plot Style Table dialog audit.
//
// These dialogs stay on the existing channels: `PLOT` and `PAGESETUP` (plus
// named page-setup library reads/writes), `EXPORTPDF <path.pdf>`,
// `cad_settings`/`cad_set_setting` and `cad_plot_style_table`. This suite pins
// the modal mechanics (initial focus, Tab trap, Escape/backdrop close, focus
// restore, busy close-blocking), the nested/sibling stacking rules, role and
// described-by wiring, validation/disabled states, catalog-key closure (no new
// keys), source hygiene and scoped CSS (touch targets, narrow-window scroll).
// It is a source/pure-model audit: no DOM mount and no compile/test command is
// run by the suite.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import {
  exportPdfCommand,
  exportPdfPathValid,
  isExportPdfDialogCommand,
} from '../src/cad/exportpdf-dialog.ts';
import {
  isPlotDialogCommand,
  plotApplyCommand,
  plotDialogControls,
  plotDialogDraft,
  plotDialogModel,
  plotDraftChanged,
  plotDraftError,
  plotOkAllowed,
} from '../src/cad/plot-dialog.ts';
import {
  PDF_OPTIONS_MODEL,
  PDF_OPTIONS_STATE_KEYS,
  pdfOptionsEntry,
} from '../src/cad/pdf-options.ts';
import {
  isPlotStyleTableDialogCommand,
  plotStylePathErrorKey,
  PLOT_STYLE_TABLE_COLUMNS,
  PLOT_STYLE_TABLE_TABS,
} from '../src/cad/plot-style-table.ts';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');

const CJK = /[\u3400-\u4dbf\u4e00-\u9fff\u3000-\u303f\uff00-\uffef]/;
const PRODUCT = /\b(?:AutoCAD|Revit|YACR|SolidWorks|ArchiCAD|2024)\b/i;
const DEV_NOTE = /\b(?:TODO|FIXME|XXX)\b/;
const DIRECT_IO = /\b(?:fetch|XMLHttpRequest|localStorage|sessionStorage|indexedDB|WebSocket)\b|@tauri-apps|node:fs|\breadFile\b|\bwriteFile\b/;
const STATUS_WRITE = /shell\.status(?:\.[A-Za-z0-9_]+)?\s*(?:=(?!=)|\+\+|--)/;

function stripComments(source) {
  return source
    .replace(/\/\*[\s\S]*?\*\//g, '')
    .replace(/^\s*\/\/.*$/gm, '');
}

function literalKeys(source) {
  return [...new Set(
    [...source.matchAll(/\bt\(\s*'([^']+)'/g)].map(match => match[1]),
  )].sort();
}

function selectorsOf(css) {
  const code = css.replace(/\/\*[\s\S]*?\*\//g, '');
  const out = [];
  const pattern = /([^{}]+)\{/g;
  let match;
  while ((match = pattern.exec(code)) !== null) {
    for (const part of match[1].split(',')) {
      const selector = part.replace(/\s+/g, ' ').trim();
      if (selector !== '' && !selector.startsWith('@')) out.push(selector);
    }
  }
  return out;
}

function declarationsFor(css, selector) {
  const code = css.replace(/\/\*[\s\S]*?\*\//g, '');
  const out = {};
  const pattern = /([^{}]+)\{([^{}]*)\}/g;
  let match;
  while ((match = pattern.exec(code)) !== null) {
    const selectors = match[1].split(',').map(part => part.replace(/\s+/g, ' ').trim());
    if (!selectors.includes(selector)) continue;
    for (const part of match[2].split(';')) {
      const colon = part.indexOf(':');
      if (colon < 0) continue;
      out[part.slice(0, colon).trim()] = part.slice(colon + 1).trim();
    }
  }
  return out;
}

function px(value) {
  const match = /^(-?[\d.]+)px$/.exec(value ?? '');
  return match === null ? Number.NaN : Number(match[1]);
}

function block(source, startNeedle, endNeedle) {
  const start = source.indexOf(startNeedle);
  assert.ok(start >= 0, `missing ${startNeedle}`);
  const end = source.indexOf(endNeedle, start + startNeedle.length);
  assert.ok(end > start, `missing ${endNeedle} after ${startNeedle}`);
  return source.slice(start, end);
}

const PAPER = {
  name: 'ISO A4', width: 210, height: 297,
  scaleNumerator: 1, scaleDenominator: 1, rotation: 0, provenance: 'default',
  plotType: 'layout',
};
const LAYOUT = {
  id: 1, name: 'Layout1', supported: true, reason: null, viewportCount: 1, paper: PAPER,
};
const DOC_STATUS = {
  documentLabel: 'fixture.dwg',
  loading: false,
  layouts: [LAYOUT],
  activeSpace: { kind: 'paper', id: 1 },
};

test('plot/export models keep the existing command grammar and validation', () => {
  const model = plotDialogModel(DOC_STATUS);
  const draft = plotDialogDraft(model);
  assert.ok(draft);
  assert.equal(draft.paperName, 'ISO A4');
  assert.equal(plotApplyCommand(model, draft), 'PAGESETUP Layout1 "ISO A4" 210 297 1:1 0');
  assert.equal(
    plotApplyCommand(model, { ...draft, width: '220' }, 'extents'),
    'PAGESETUP Layout1 "ISO A4" 220 297 1:1 0 AREA extents',
  );
  assert.equal(plotDraftChanged(model, draft), false);
  assert.equal(plotDraftChanged(model, { ...draft, width: '220' }), true);
  assert.equal(plotDraftError(model, draft), null);
  assert.equal(plotDraftError(model, { ...draft, width: '0' }), 'page_setup.error.size');
  assert.equal(plotDraftError(model, { ...draft, scale: '1:0' }), 'page_setup.error.scale');
  assert.equal(plotDraftError(model, { ...draft, rotation: '45' }), 'page_setup.error.rotation');
  assert.equal(plotApplyCommand(model, { ...draft, width: '0' }), null);
  assert.deepEqual(plotDialogControls(model).paperSize, { enabled: true, pendingKey: null });
  assert.equal(plotOkAllowed(DOC_STATUS, false), true);
  assert.equal(plotOkAllowed(DOC_STATUS, true), false);
  assert.equal(plotOkAllowed({ documentLabel: null, loading: false }, false), false);
  const bare = plotDialogModel({
    documentLabel: null, loading: false, layouts: [], activeSpace: { kind: 'model' },
  });
  assert.equal(bare.editable, false);
  assert.equal(plotDialogDraft(bare), null);
  assert.equal(isPlotDialogCommand('PLOT'), true);
  assert.equal(isPlotDialogCommand('PLOT 1'), false);

  assert.equal(isExportPdfDialogCommand(' exportpdf '), true);
  assert.equal(isExportPdfDialogCommand('EXPORTPDF a.pdf'), false);
  assert.equal(exportPdfPathValid(' /tmp/My Plan.PDF '), true);
  assert.equal(exportPdfPathValid('plan.txt'), false);
  assert.equal(exportPdfPathValid(''), false);
  assert.equal(exportPdfPathValid('a.pdf\u0007'), false);
  assert.equal(exportPdfCommand(' /tmp/My Plan.PDF '), 'EXPORTPDF /tmp/My Plan.PDF');
  assert.equal(exportPdfCommand('plan.txt'), null);

  assert.equal(isPlotStyleTableDialogCommand(' stylesmanager '), true);
  assert.equal(isPlotStyleTableDialogCommand('STYLESMANAGER foo'), false);
  assert.equal(plotStylePathErrorKey('  '), 'plot_style_table.path_required');
  assert.equal(plotStylePathErrorKey('/tmp/a.ctb'), null);

  assert.deepEqual(pdfOptionsEntry({ hasDocument: true }), {
    visible: true, enabled: true, pendingKey: null,
  });
  assert.deepEqual(pdfOptionsEntry({ hasDocument: false }), {
    visible: true, enabled: false, pendingKey: 'pdf_options.entry.no_document',
  });
  assert.equal(PDF_OPTIONS_MODEL.titleKey, 'pdf_options.title');
});

test('dialog sources stay host-driven, read-free of direct I/O and free of hardcoded copy', async () => {
  const files = [
    'components/PlotDialog.tsx',
    'components/PlotLayoutSections.tsx',
    'components/PlotOptionsGroup.tsx',
    'components/paper-view.tsx',
    'components/ExportPdfDialog.tsx',
    'components/PdfOptionsDialog.tsx',
    'components/PlotStyleTableDialog.tsx',
    'components/plot-dialog.css',
    'components/PlotStyleTable.css',
  ];
  for (const file of files) {
    const source = await readModule(file);
    assert.equal(CJK.test(source), false, `${file}: hardcoded CJK`);
    assert.equal(PRODUCT.test(stripComments(source)), false, `${file}: product name in shipped copy`);
    assert.equal(DEV_NOTE.test(source), false, `${file}: development note marker`);
    if (file.endsWith('.tsx')) {
      assert.equal(DIRECT_IO.test(source), false, `${file}: direct I/O or storage`);
      assert.equal(STATUS_WRITE.test(source), false, `${file}: shell.status write`);
      assert.equal(source.includes('setShell'), false, `${file}: shell store mutation`);
    }
  }
});

test('each dialog keeps its real host command/setting channel and validation', async () => {
  const plot = await readModule('components/PlotDialog.tsx');
  assert.ok(plot.includes("invoke('cad_command', { command: 'PLOT' })"));
  assert.ok(plot.includes('if (busy || !canOk) return;'));
  assert.ok(plot.includes('if (firstErrorKey !== null) {'));
  assert.ok(plot.includes('setError(t(firstErrorKey));'));
  assert.ok(plot.includes('await writePageSetup();'));
  assert.ok(plot.includes('await shell.submitCommand(applyCommand)'));
  assert.ok(plot.includes('plotApplyCommand(model, values, shownPlotType)'));
  assert.ok(plot.includes('plotDraftChanged(model, values)'));
  assert.ok(plot.includes('plotDraftError(model, values)'));
  assert.ok(plot.includes('plotDialogDraft(model)'));
  assert.ok(plot.includes('readPageSetupLibrary(invoke)'));
  assert.ok(plot.includes("invoke('cad_command', { command: line })"));
  assert.ok(plot.includes('plotPageSetupSaveCommand(model, typed)'));
  assert.ok(plot.includes('plotPageSetupModel(model, library, selectedSetup)'));
  assert.ok(plot.includes('pageSetupLibraryNameToken(typed)'));
  assert.ok(plot.includes('plotOkAllowed(shell.status, shellBusy)'));
  assert.ok(plot.includes('const [openWithOk] = useState(() => plotOkAllowed(shell.status, shell.pending));'));

  const pdf = await readModule('components/ExportPdfDialog.tsx');
  assert.ok(pdf.includes('exportPdfCommand(pathDraft)'));
  assert.ok(pdf.includes('if (!shell.canCommand(line))'));
  assert.ok(pdf.includes('await shell.submitCommand(line)'));
  assert.ok(pdf.includes('setSubmittedPath(pathDraft.trim())'));
  assert.ok(pdf.includes('const shellBusy = busy || shell.pending;'));
  assert.ok(pdf.includes('const canExport = line !== null && !shellBusy;'));
  assert.ok(pdf.includes('disabled={!canExport}'));
  assert.ok(pdf.includes("t('exportpdf_dialog.failed', { reason: reasonText(reason) })"));

  const options = await readModule('components/PdfOptionsDialog.tsx');
  assert.ok(options.includes("import { invoke } from '../host/invoke.ts'"));
  assert.ok(options.includes('readPdfLayersPreference(invoke)'));
  assert.ok(options.includes('writePdfLayersPreference(invoke, next)'));
  assert.ok(options.includes('if (result.kind === \'confirmed\')'));
  assert.ok(options.includes("setLayersError({ reasonKey: result.reasonKey, reason: result.reason })"));
  assert.ok(options.includes('if (!mountedRef.current) return;'));
  assert.ok(options.includes('disabled={!editable.known || editable.busy}'));

  const inspector = await readModule('components/PlotStyleTableDialog.tsx');
  assert.ok(inspector.includes('if (loading) return;'));
  assert.ok(inspector.includes('plotStylePathErrorKey(trimmed)'));
  assert.ok(inspector.includes('readPlotStyleTable(invoke, trimmed)'));
  assert.ok(inspector.includes('if (!mountedRef.current) return;'));
  assert.ok(inspector.includes('setPhase(\'error\')'));
  assert.equal(inspector.includes('plot_style_table.apply'), false);
  assert.equal(inspector.includes('plot_style_table.save'), false);
  assert.equal(inspector.includes('plot_style_table.edit'), false);
});

test('dialogs trap Tab, close on Escape/backdrop, restore focus and block close while busy', async () => {
  const plot = await readModule('components/PlotDialog.tsx');
  assert.ok(plot.includes('role="dialog"'));
  assert.ok(plot.includes('aria-modal="true"'));
  assert.ok(plot.includes('aria-labelledby="plot-dialog-heading"'));
  assert.ok(plot.includes('aria-describedby={describedBy.length > 0 ? describedBy : undefined}'));
  assert.ok(plot.includes('id="plot-dialog-heading"'));
  assert.ok(plot.includes('data-testid="plot-dialog"'));
  assert.ok(plot.includes('tabIndex={-1}'));
  assert.ok(plot.includes('useConfirmDialogFocus({ dialog: dialogRef, initial: initialRef }, requestClose)'));
  assert.ok(plot.includes('ref={openWithOk ? initialRef : undefined}'));
  assert.ok(plot.includes('ref={openWithOk ? undefined : initialRef}'));
  assert.ok(plot.includes('const requestClose = useCallback(() => {'));
  assert.ok(plot.includes('if (busy) return;'));
  assert.ok(plot.includes('onPointerDown={event => { if (event.target === event.currentTarget) requestClose(); }}'));
  assert.ok((plot.match(/disabled=\{busy\}/g) ?? []).length >= 2, 'close icon and Cancel disabled while busy');
  assert.ok((plot.match(/onClick=\{requestClose\}/g) ?? []).length >= 2);
  assert.ok(plot.includes('aria-busy={busy || undefined}'));
  // Busy also freezes every editable field/selector so a submit cannot be
  // composed from values that changed while it was in flight.
  assert.ok(plot.includes('const fieldsEnabled = controls.paperSize.enabled && !busy;'));
  assert.ok(plot.includes('if (!fieldsEnabled) return;'));
  assert.ok(plot.includes('disabled={!pageSetup.selectEnabled || busy}'));
  assert.ok(plot.includes('enabled={controls.plotArea.enabled && !busy}'));
  assert.ok(plot.includes('enabled: pdfEntry.enabled && !busy'));
  assert.equal((plot.match(/enabled: fieldsEnabled/g) ?? []).length, 2);
  assert.ok(plot.includes('enabled={fieldsEnabled}'));
  // Validation/feedback roles and ids are wired to the dialog.
  assert.ok(plot.includes('id="plot-dialog-error"'));
  assert.ok(plot.includes('id="plot-dialog-status"'));
  assert.ok(plot.includes('role="alert"'));
  assert.ok(plot.includes('role="status"'));
  assert.ok(plot.includes('const describedBy = ['));
  // The inline Add form closes itself on Escape without closing the dialog.
  const addForm = block(plot, 'data-testid="plot-dialog-page-setup-new"', '</form>');
  assert.ok(addForm.includes("if (event.key !== 'Escape') return;"));
  assert.ok(addForm.includes('event.preventDefault();'));
  assert.ok(addForm.includes('setAddingName(null);'));

  const pdf = await readModule('components/ExportPdfDialog.tsx');
  assert.ok(pdf.includes('role="dialog"'));
  assert.ok(pdf.includes('aria-modal="true"'));
  assert.ok(pdf.includes('aria-labelledby="export-pdf-dialog-heading"'));
  assert.ok(pdf.includes('aria-describedby={describedBy}'));
  assert.ok(pdf.includes('tabIndex={-1}'));
  assert.ok(pdf.includes('useConfirmDialogFocus({ dialog: dialogRef, initial: initialRef }, requestClose)'));
  assert.ok(pdf.includes('ref={initialRef}'));
  assert.ok(pdf.includes('const requestClose = useCallback(() => {'));
  assert.ok(pdf.includes('if (busy) return;'));
  assert.ok(pdf.includes('onPointerDown={event => { if (event.target === event.currentTarget) requestClose(); }}'));
  assert.ok((pdf.match(/disabled=\{busy\}/g) ?? []).length >= 2, 'close icon and Cancel disabled while busy');
  assert.ok((pdf.match(/onClick=\{requestClose\}/g) ?? []).length >= 2);
  assert.ok(pdf.includes('aria-busy={busy || undefined}'));
  assert.ok(pdf.includes('disabled={shellBusy}'));
  assert.ok(pdf.includes('id="export-pdf-dialog-note"'));
  assert.ok(pdf.includes('id="export-pdf-dialog-path-error"'));
  assert.ok(pdf.includes('id="export-pdf-dialog-status"'));
  assert.ok(pdf.includes('id="export-pdf-dialog-status-error"'));
  assert.ok(pdf.includes('const pathInvalid = pathDraft.trim() !== \'\' && !exportPdfPathValid(pathDraft);'));
  assert.ok(pdf.includes('aria-invalid={pathInvalid}'));
  assert.ok(pdf.includes('aria-describedby={pathInvalid ? \'export-pdf-dialog-path-error\' : undefined}'));
  assert.ok(pdf.includes("t('exportpdf_dialog.path_invalid')"));

  const options = await readModule('components/PdfOptionsDialog.tsx');
  assert.ok(options.includes('role="dialog"'));
  assert.ok(options.includes('aria-modal="true"'));
  assert.ok(options.includes('aria-labelledby="pdf-options-heading"'));
  assert.ok(options.includes('aria-describedby="pdf-options-context-note pdf-options-read-only-note"'));
  assert.ok(options.includes('tabIndex={-1}'));
  assert.ok(options.includes('closeRef.current?.focus({ preventScroll: true })'));
  assert.ok(options.includes('previousFocusRef.current'));
  assert.ok(options.includes('target.isConnected !== false'));
  assert.ok(options.includes('window.addEventListener(\'keydown\', onKeyDown, true)'));
  assert.ok(options.includes('event.key !== \'Tab\''));
  assert.ok(options.includes('first.focus()') && options.includes('last.focus()'));
  assert.ok(options.includes('node.focus()'));
  assert.ok(options.includes('if (event.isComposing || event.keyCode === 229) return;'));
  assert.ok(options.includes('event.stopPropagation();'));
  assert.ok(options.includes('event.preventDefault();'));
  assert.ok(options.includes('if (!layersBusy) onClose();'));
  assert.ok(options.includes('event.target === event.currentTarget && !layersBusy'));
  assert.ok((options.match(/disabled=\{layersBusy\}/g) ?? []).length >= 2);
  assert.ok(options.includes('aria-busy={layersBusy || undefined}'));
  assert.ok(options.includes('id="pdf-options-context-note"'));
  assert.ok(options.includes('id="pdf-options-read-only-note"'));
  assert.ok(options.includes('aria-describedby={reasonId}'));
  assert.ok(options.includes('id={reasonId}'));

  const inspector = await readModule('components/PlotStyleTableDialog.tsx');
  assert.ok(inspector.includes('role="dialog"'));
  assert.ok(inspector.includes('aria-modal="true"'));
  assert.ok(inspector.includes('aria-labelledby="plot-style-table-heading"'));
  assert.ok(inspector.includes('aria-describedby={describedBy}'));
  assert.ok(inspector.includes('tabIndex={-1}'));
  assert.ok(inspector.includes('(pathRef.current ?? dialogRef.current)?.focus({ preventScroll: true })'));
  assert.ok(inspector.includes('document.activeElement instanceof HTMLElement'));
  assert.ok(inspector.includes('document.contains(target)'));
  assert.ok(inspector.includes('target.focus({ preventScroll: true })'));
  assert.ok(inspector.includes('window.addEventListener(\'keydown\', onKeyDown, true)'));
  assert.ok(inspector.includes('event.key !== \'Tab\''));
  assert.ok(inspector.includes('first.focus()') && inspector.includes('last.focus()'));
  assert.ok(inspector.includes('node.focus()'));
  assert.ok(inspector.includes('event.stopPropagation();'));
  assert.ok(inspector.includes('if (!loading) onClose();'));
  assert.ok(inspector.includes('event.target === event.currentTarget && !loading'));
  assert.ok(inspector.includes('const loading = phase === \'loading\';'));
  assert.ok((inspector.match(/disabled=\{loading\}/g) ?? []).length >= 3,
    'path, Inspect, close icon and Close footer disable while loading');
  assert.ok(inspector.includes('aria-busy={loading || undefined}'));
  assert.ok(inspector.includes('id="plot-style-table-read-only-note"'));
  assert.ok(inspector.includes('id="plot-style-table-input-error"'));
  assert.ok(inspector.includes('id="plot-style-table-error"'));
  assert.ok(inspector.includes("role=\"alert\""));
  assert.ok(inspector.includes("role=\"tablist\""));
  assert.ok(inspector.includes("role=\"tabpanel\""));
  assert.ok(inspector.includes('aria-selected={tab === item.id}'));
  // The inspector claims Escape/Tab in capture phase, before the Plot dialog's
  // window listener, so a close never closes the dialog behind it and Tab never
  // jumps back into the covered Plot dialog.
  assert.ok(inspector.includes('window.addEventListener(\'keydown\', onKeyDown, true)'));
  assert.ok(inspector.includes('if (event.key === \'Escape\')'));

  // The shared Plot/Page Setup sections and Plot options group keep labelled
  // regions and disabled/read-only truth rows (no fabricated controls).
  const sections = await readModule('components/PlotLayoutSections.tsx');
  assert.ok(sections.includes('aria-labelledby={`${idPrefix}-plot-scale-heading`}'));
  assert.ok(sections.includes('aria-labelledby={`${idPrefix}-orientation-heading`}'));
  assert.ok(sections.includes('disabled={!enabled}'));
  assert.ok(sections.includes('PLOT_ORIENTATION_ROWS.map(row =>'));
  assert.ok(sections.includes('checked={orientation === row.id}'));
  assert.ok(sections.includes('checked={upsideDown}'));
  const group = await readModule('components/PlotOptionsGroup.tsx');
  assert.ok(group.includes('aria-labelledby={`${idPrefix}-plot-options-heading`}'));
  assert.ok(group.includes('title={t(row.reasonKey)}'));
  assert.ok(group.includes('readOnly'));
  assert.ok(group.includes('disabled'));
  assert.equal(group.includes('onClick'), false);
  assert.equal(group.includes('onChange'), false);
});

test('every catalog key used by these dialogs exists in both locales without a new namespace', async () => {
  const plot = stripComments(await readModule('components/PlotDialog.tsx'));
  const sections = stripComments(await readModule('components/PlotLayoutSections.tsx'));
  const options = stripComments(await readModule('components/PlotOptionsGroup.tsx'));
  const paper = stripComments(await readModule('components/paper-view.tsx'));
  const pdf = stripComments(await readModule('components/ExportPdfDialog.tsx'));
  const pdfOptions = stripComments(await readModule('components/PdfOptionsDialog.tsx'));
  const inspector = stripComments(await readModule('components/PlotStyleTableDialog.tsx'));

  const keys = new Set([
    ...literalKeys(plot),
    ...literalKeys(sections),
    ...literalKeys(options),
    ...literalKeys(paper),
    ...literalKeys(pdf),
    ...literalKeys(pdfOptions),
    ...literalKeys(inspector),
    'plot_dialog.unavailable',
  ]);
  // Keys reached through the pinned models rather than a literal `t('…')`.
  for (const group of PDF_OPTIONS_MODEL.groups) {
    if (group.titleKey !== null) keys.add(group.titleKey);
    for (const row of group.rows) {
      keys.add(row.labelKey);
      keys.add(row.reasonKey);
      if (row.valueKey !== null) keys.add(row.valueKey);
    }
  }
  for (const key of [
    PDF_OPTIONS_MODEL.titleKey, PDF_OPTIONS_MODEL.contextNoteKey,
    PDF_OPTIONS_MODEL.readOnlyNoteKey, PDF_OPTIONS_MODEL.closeKey,
    ...Object.values(PDF_OPTIONS_STATE_KEYS),
  ]) keys.add(key);
  for (const tab of PLOT_STYLE_TABLE_TABS) keys.add(tab.labelKey);
  for (const column of PLOT_STYLE_TABLE_COLUMNS) keys.add(column.labelKey);
  for (const key of [
    'plot_style_table.type.ctb', 'plot_style_table.type.stb',
    'plot_style_table.value.none', 'plot_style_table.value.yes', 'plot_style_table.value.no',
    'plot_style_table.value.object_color', 'plot_style_table.value.object_lineweight',
    'plot_style_table.path_required', 'plot_style_table.loading',
  ]) keys.add(key);
  for (const key of [
    'plot_dialog.loading', 'plot_dialog.no_document', 'linux.busy',
    'plot_dialog.page_setup.unavailable', 'plot_dialog.page_setup.empty',
    'plot_dialog.pending.no_page_setup', 'plot_dialog.page_setup.add_pending',
    'plot_dialog.page_setup.save_failed',
    'page_setup.error.size', 'page_setup.error.scale', 'page_setup.error.rotation',
    'page_setup.error.paper_name', 'page_setup.error.layout_name',
    'pdf_options.reason.layers_unavailable', 'pdf_options.error.not_saved',
    'pdf_options.error.not_reported',
  ]) keys.add(key);

  assert.ok(keys.size > 0);
  const allowed = [
    'plot_dialog.', 'page_setup.', 'page_setup_manager.named.', 'layout.tab.',
    'exportpdf_dialog.', 'pdf_options.', 'plot_style_table.', 'linux.', 'tool.',
  ];
  for (const key of keys) {
    assert.ok(allowed.some(prefix => key.startsWith(prefix)), `unexpected key namespace ${key}`);
    for (const catalog of [zh, en]) {
      assert.equal(typeof catalog[key], 'string', `missing catalog key ${key}`);
      assert.ok(catalog[key].trim().length > 0, `empty catalog key ${key}`);
    }
  }
});

test('dialog stylesheets stay scoped, scroll on narrow windows and keep touch targets >=22px', async () => {
  const plotCss = await readModule('components/plot-dialog.css');
  const styleCss = await readModule('components/PlotStyleTable.css');

  for (const selector of selectorsOf(plotCss)) {
    assert.ok(
      selector.startsWith('.plot-dialog') || selector.startsWith('.page-setup__name')
        || selector.startsWith('.pdf-options'),
      `plot-dialog.css selector is out of scope: ${selector}`,
    );
  }
  for (const selector of selectorsOf(styleCss)) {
    assert.ok(
      selector.startsWith('.plot-style-table'),
      `PlotStyleTable.css selector is out of scope: ${selector}`,
    );
  }

  const card = declarationsFor(plotCss, '.plot-dialog');
  assert.equal(card.width, 'min(745px, calc(100vw - 32px))');
  assert.ok(plotCss.includes('max-height: min(557px, calc(100vh - 32px));'));
  assert.ok(plotCss.includes('max-height: min(557px, calc(100dvh - 32px));'));
  assert.equal(card['min-height'], '0');
  assert.equal(card.overflow, 'hidden');
  const body = declarationsFor(plotCss, '.plot-dialog__body');
  assert.equal(body.flex, '1 1 auto');
  assert.equal(body['min-height'], '0');
  assert.equal(body['overflow-y'], 'auto');
  assert.equal(body['overscroll-behavior'], 'contain');
  assert.ok(plotCss.includes('grid-template-columns: minmax(0, 1.08fr) minmax(0, .92fr);'));
  assert.ok(plotCss.includes('@media (max-width: 680px)'));
  assert.ok(plotCss.includes('.plot-dialog__columns { grid-template-columns: minmax(0, 1fr); }'));
  assert.ok(plotCss.includes('.plot-dialog__printer-grid { grid-template-columns: minmax(0, 1fr); }'));
  assert.equal(declarationsFor(plotCss, '.plot-dialog__footer')['flex-wrap'], 'wrap');
  assert.ok(plotCss.includes('.plot-dialog__feedback { flex: 1 1 100%; max-width: 100%; text-align: left; }'));
  assert.equal(declarationsFor(plotCss, '.pdf-options').width, 'min(560px, calc(100vw - 32px))');

  const touch = [
    [plotCss, '.plot-dialog__head .ui-icon-button', 'min-height'],
    [plotCss, '.plot-dialog__head .ui-icon-button', 'min-width'],
    [plotCss, '.plot-dialog__footer .ui-button', 'min-height'],
    [plotCss, '.plot-dialog__check', 'min-height'],
    [plotCss, '.plot-dialog__radio', 'min-height'],
    [plotCss, '.plot-dialog__control', 'min-height'],
  ];
  for (const [css, selector, property] of touch) {
    const value = px(declarationsFor(css, selector)[property]);
    assert.ok(value >= 22, `${selector} ${property} >= 22px, got ${value}`);
  }

  const inspectorCard = declarationsFor(styleCss, '.plot-style-table');
  assert.equal(inspectorCard.width, 'min(880px, calc(100vw - 32px))');
  assert.ok(styleCss.includes('max-height: calc(100vh - 32px);'));
  assert.ok(styleCss.includes('max-height: calc(100dvh - 32px);'));
  assert.equal(inspectorCard['min-height'], '0');
  assert.equal(inspectorCard.overflow, 'hidden');
  const inspectorBody = declarationsFor(styleCss, '.plot-style-table__body');
  assert.equal(inspectorBody.flex, '1 1 auto');
  assert.equal(inspectorBody['min-height'], '0');
  assert.equal(inspectorBody['overflow-y'], 'auto');
  assert.equal(inspectorBody['overscroll-behavior'], 'contain');
  assert.equal(declarationsFor(styleCss, '.plot-style-table__tabs')['overflow-x'], 'auto');
  assert.equal(declarationsFor(styleCss, '.plot-style-table__grid-wrap').overflow, 'auto');
  assert.equal(declarationsFor(styleCss, '.plot-style-table__footer')['flex-wrap'], 'wrap');

  const styleTouch = [
    [styleCss, '.plot-style-table__head .ui-icon-button', 'min-height'],
    [styleCss, '.plot-style-table__head .ui-icon-button', 'min-width'],
    [styleCss, '.plot-style-table__footer .ui-button', 'min-height'],
    [styleCss, '.plot-style-table__path .ui-button', 'min-height'],
    [styleCss, '.plot-style-table__path input', 'min-height'],
    [styleCss, '.plot-style-table__tabs button', 'min-height'],
  ];
  for (const [css, selector, property] of styleTouch) {
    const value = px(declarationsFor(css, selector)[property]);
    assert.ok(value >= 22, `${selector} ${property} >= 22px, got ${value}`);
  }
});
