// AutoCAD 2024 Plot dialog contract (bare `PLOT` / `PRINT`): the selector route,
// the pure model (title/space, real paper label, plot scale, orientation, OK
// availability), the official 2024 layout groups/pending rows, the chrome
// surface wiring and the direct host `PLOT` execution path.
//
// The Rust `PLOT` command remains the authority for the output and every
// refusal; this suite pins the frontend's dialog and its bilingual catalog.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import { localSelectorFor } from '../src/commands/local-selectors.ts';
import { admitCommandText, setCommandCatalog } from '../src/commands/commands.ts';
import { LOCAL_CHROME_COMMANDS } from '../src/commands/gating.ts';
import {
  PLOT_GROUP_ORDER,
  PLOT_OPTION_ROWS,
  PLOT_ORIENTATION_ROWS,
  PLOT_PENDING_HINT_KEY,
  PLOT_PENDING_NOTE_KEY,
  PLOT_REAL_HINT_KEY,
  formatPlotDimension,
  formatPlotPreviewNumber,
  formatPlotScaleNumber,
  isPlotDialogCommand,
  plotDialogHasDocument,
  plotDialogModel,
  plotDialogSpace,
  plotOkAllowed,
  plotOrientation,
  plotPaperLabel,
} from '../src/cad/plot-dialog.ts';
import {
  chromeSurfaceSnapshot,
  closePlot,
  openLayerWalk,
  openPlot,
  resetChromeSurfaces,
} from '../src/chrome/surfaces.ts';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');
const CJK = /[\u3400-\u4dbf\u4e00-\u9fff\u3000-\u303f\uff00-\uffef]/;

const PAPER_A4 = {
  name: 'ISO A4', width: 210, height: 297,
  scaleNumerator: 1, scaleDenominator: 1, rotation: 0, provenance: 'default',
};
const PAPER_A3 = {
  name: 'ISO A3', width: 420, height: 297,
  scaleNumerator: 1, scaleDenominator: 2, rotation: 90, provenance: 'authored',
};
const LAYOUT_A4 = { id: 1, name: 'Layout1', supported: true, reason: null, viewportCount: 1, paper: PAPER_A4 };
const LAYOUT_A3 = { id: 2, name: 'Layout2', supported: true, reason: null, viewportCount: 2, paper: PAPER_A3 };

function status(overrides = {}) {
  return {
    documentLabel: 'fixture.dwg', loading: false,
    layouts: [LAYOUT_A4], activeSpace: { kind: 'model' }, ...overrides,
  };
}

test('bare PLOT and PRINT open the Plot dialog while argument and dashed forms stay router lines', () => {
  for (const text of ['PLOT', 'plot', ' Print ', 'PRINT', '\tploT\n']) {
    assert.equal(isPlotDialogCommand(text), true, JSON.stringify(text));
  }
  for (const text of ['-PLOT', '-PRINT', 'PLOT A3', 'PLOT A3 PDF', 'PRINT A3', 'PLOTA', 'PLOT2', 'PRINTS', '']) {
    assert.equal(isPlotDialogCommand(text), false, JSON.stringify(text));
  }
  assert.deepEqual(localSelectorFor('PLOT', 'desktop'), { kind: 'plot' });
  assert.deepEqual(localSelectorFor(' print ', 'mobile'), { kind: 'plot' });
  assert.equal(localSelectorFor('PLOT A3', 'desktop'), null);
  assert.equal(localSelectorFor('PRINT A3', 'desktop'), null);
  assert.equal(localSelectorFor('-PLOT', 'desktop'), null);
  assert.equal(localSelectorFor('-PRINT', 'desktop'), null);

  // The bare word is a chrome-local selector, never a router-local chrome
  // command: PLOT/PRINT stay in the host vocabulary and admission is untouched.
  setCommandCatalog(['OPEN', 'NEW', 'SAVE', 'SAVEAS', 'QSAVE', 'PLOT', 'EXPORT', 'PRINT', 'CLOSE', 'FIT', 'LINE']);
  const loaded = {
    documentLabel: 'fixture.dwg', entityCount: 3, loading: false,
    canOpen: true, canNew: true, gridEnabled: true, snapGridEnabled: false,
    snapSpacing: 10, orthoEnabled: false, canSave: true, canPlot: true, canFit: true,
  };
  assert.deepEqual(admitCommandText('PLOT', { status: loaded }), {
    kind: 'admitted', command: 'PLOT', reasonKey: null,
  });
  assert.deepEqual(admitCommandText('PRINT', { status: loaded }), {
    kind: 'admitted', command: 'PRINT', reasonKey: null,
  });
  assert.equal(LOCAL_CHROME_COMMANDS.includes('PLOT'), false);
  assert.equal(LOCAL_CHROME_COMMANDS.includes('PRINT'), false);
});

test('the model derives the title space, paper label, plot scale and orientation from real status', () => {
  assert.equal(formatPlotDimension(210), '210.00');
  assert.equal(formatPlotDimension(Number.NaN), '');
  assert.equal(formatPlotPreviewNumber(210), '210');
  assert.equal(formatPlotScaleNumber(1), '1');
  assert.equal(formatPlotScaleNumber(-0), '0');
  assert.equal(plotPaperLabel(PAPER_A4), 'ISO A4 (210.00 x 297.00 MM)');

  // No document: plain title (space null), no paper, copies still 1, real empty
  // page setup name.
  const none = plotDialogModel({ ...status(), documentLabel: null, layouts: [] });
  assert.equal(none.hasDocument, false);
  assert.equal(none.space, null);
  assert.equal(none.paper, null);
  assert.equal(none.scaleLabel, null);
  assert.equal(none.orientation, null);
  assert.equal(none.copies, 1);
  assert.equal(none.pageSetupName, null);
  assert.equal(plotDialogSpace(null), null);
  assert.equal(plotDialogHasDocument(status()), true);
  assert.equal(plotDialogHasDocument(status({ loading: true })), false);

  // Model space: space is Model, paper falls back to the first stored layout
  // paper instead of inventing one.
  const model = plotDialogModel(status());
  assert.equal(model.hasDocument, true);
  assert.deepEqual(model.space, { kind: 'model', name: null });
  assert.equal(model.paper.name, 'ISO A4');
  assert.equal(model.paper.width, 210);
  assert.equal(model.paper.height, 297);
  assert.equal(model.paper.label, 'ISO A4 (210.00 x 297.00 MM)');
  assert.equal(model.scaleLabel, '1:1');
  assert.equal(model.orientation, 'portrait');
  assert.equal(model.copies, 1);
  assert.equal(model.pageSetupName, null);

  // Paper space uses the active layout's own name and its own paper (never the
  // first layout's): A3, 1:2, rotated 90 degrees -> Landscape.
  const paper = plotDialogModel(status({
    layouts: [LAYOUT_A4, LAYOUT_A3], activeSpace: { kind: 'paper', id: 2 },
  }));
  assert.deepEqual(paper.space, { kind: 'paper', name: 'Layout2' });
  assert.equal(paper.paper.label, 'ISO A3 (420.00 x 297.00 MM)');
  assert.equal(paper.scaleLabel, '1:2');
  assert.equal(paper.orientation, 'landscape');

  // Model space with no stored paper reports no paper data instead of guessing.
  const bare = plotDialogModel(status({
    layouts: [{ ...LAYOUT_A4, paper: null }], activeSpace: { kind: 'model' },
  }));
  assert.equal(bare.paper, null);
  assert.equal(bare.scaleLabel, null);
  assert.equal(bare.orientation, null);

  // Orientation mapping: only the four quarter turns are modelled.
  assert.equal(plotOrientation(0), 'portrait');
  assert.equal(plotOrientation(180), 'portrait');
  assert.equal(plotOrientation(90), 'landscape');
  assert.equal(plotOrientation(270), 'landscape');
  assert.equal(plotOrientation(-90), 'landscape');
  assert.equal(plotOrientation(360), 'portrait');
  assert.equal(plotOrientation(45), null);
  assert.equal(plotOrientation(Number.NaN), null);
});

test('OK is allowed only with a ready document and an idle shell', () => {
  assert.equal(plotOkAllowed(status(), false), true);
  assert.equal(plotOkAllowed(status(), true), false, 'busy blocks re-entry');
  assert.equal(plotOkAllowed(status({ loading: true }), false), false, 'loading is not ready');
  assert.equal(plotOkAllowed({ ...status(), documentLabel: null }, false), false, 'needs a document');
  assert.equal(plotOkAllowed(null, false), false);
  assert.equal(plotOkAllowed(undefined, false), false);
  // A source status without the loading flag still counts as a ready document.
  assert.equal(plotOkAllowed({ documentLabel: 'fixture.dwg' }, false), true);
});

test('the official 2024 group order and pending rows are pinned', () => {
  assert.deepEqual(PLOT_GROUP_ORDER, [
    'plot_dialog.group.page_setup', 'plot_dialog.group.printer_plotter',
    'plot_dialog.group.paper_size', 'plot_dialog.group.number_of_copies',
    'plot_dialog.group.plot_area', 'plot_dialog.group.plot_offset',
    'plot_dialog.group.plot_scale', 'plot_dialog.preview',
    'plot_dialog.apply_to_layout', 'plot_dialog.more_options',
    'plot_dialog.group.plot_style_table', 'plot_dialog.group.shaded_viewport_options',
    'plot_dialog.group.plot_options', 'plot_dialog.group.drawing_orientation',
  ]);
  assert.deepEqual(PLOT_OPTION_ROWS.map(row => row.id), [
    'plot_in_background', 'plot_object_lineweights', 'plot_transparency',
    'plot_with_plot_styles', 'plot_paperspace_last', 'hide_paperspace_objects',
    'plot_stamp_on', 'save_changes_to_layout',
  ]);
  assert.deepEqual(PLOT_OPTION_ROWS.map(row => row.labelKey), [
    'plot_dialog.option.plot_in_background', 'plot_dialog.option.plot_object_lineweights',
    'plot_dialog.option.plot_transparency', 'plot_dialog.option.plot_with_plot_styles',
    'plot_dialog.option.plot_paperspace_last', 'plot_dialog.option.hide_paperspace_objects',
    'plot_dialog.option.plot_stamp_on', 'plot_dialog.option.save_changes_to_layout',
  ]);
  assert.deepEqual(PLOT_ORIENTATION_ROWS.map(row => row.id), ['portrait', 'landscape']);
  assert.deepEqual(PLOT_ORIENTATION_ROWS.map(row => row.labelKey), [
    'plot_dialog.orientation.portrait', 'plot_dialog.orientation.landscape',
  ]);
  assert.equal(PLOT_PENDING_NOTE_KEY, 'plot_dialog.pending.note');
  assert.equal(PLOT_PENDING_HINT_KEY, 'plot_dialog.pending.hint');
  assert.equal(PLOT_REAL_HINT_KEY, 'plot_dialog.real.hint');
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
  assert.ok(dialog.includes('createPortal('));
  assert.ok(dialog.includes('role="dialog"'));
  assert.ok(dialog.includes('aria-modal="true"'));
  assert.ok(dialog.includes('aria-labelledby="plot-dialog-heading"'));
  assert.ok(dialog.includes('useConfirmDialogFocus('));
  assert.ok(dialog.includes('onPointerDown={event => { if (event.target === event.currentTarget) onClose(); }}'));
  assert.ok(dialog.includes("import './plot-dialog.css'"));
  assert.ok(dialog.includes("import { invoke } from '../host/invoke.ts'"));
  assert.equal(CJK.test(dialog), false, 'no hardcoded CJK');

  // Real data comes from the model projection, not from literals.
  assert.ok(dialog.includes('plotDialogModel(shell.status)'));
  assert.ok(dialog.includes('plotOkAllowed(shell.status, shellBusy)'));
  assert.ok(dialog.includes('model.paper.label'));
  assert.ok(dialog.includes('model.scaleLabel'));
  assert.ok(dialog.includes('String(model.copies)'));
  assert.ok(dialog.includes("t('plot_dialog.value.page_setup_none')"));
  assert.ok(dialog.includes('checked={model.orientation === row.id}'));
  assert.ok(dialog.includes('PLOT_OPTION_ROWS.map(row =>'));
  assert.ok(dialog.includes('PLOT_ORIENTATION_ROWS.map(row =>'));
  assert.ok(dialog.includes('model.hasDocument'));
  assert.ok(dialog.includes('plot_dialog.no_document'));
  assert.ok(dialog.includes('plot_dialog.loading'));
  assert.ok(dialog.includes('plot_dialog.paper_none'));
  assert.ok(dialog.includes('plot_dialog.orientation_none'));

  // Visible pending note + pending titles; real fields are read-only outputs.
  assert.ok(dialog.includes('plot-dialog-pending-note'));
  assert.ok(dialog.includes('t(PLOT_PENDING_NOTE_KEY)'));
  assert.ok(dialog.includes('t(PLOT_PENDING_HINT_KEY)'));
  assert.ok(dialog.includes('t(PLOT_REAL_HINT_KEY)'));
  assert.ok(dialog.includes('data-real="true"'));
  assert.ok(dialog.includes('plot_dialog.pending.tag'));
  assert.equal(dialog.includes('defaultChecked'), false, 'no defaultChecked fake-editable checkbox');

  // OK runs the host command directly and reports the host's verdict honestly.
  assert.ok(dialog.includes("invoke('cad_command', { command: 'PLOT' })"));
  assert.ok(dialog.includes('if (busy || !canOk) return;'));
  assert.ok(dialog.includes('setBusy(true)'));
  assert.ok(dialog.includes('setBusy(false)'));
  assert.ok(dialog.includes('setSubmitted(true)'));
  assert.ok(dialog.includes('setError(t(\'plot_dialog.error.failed\''));
  assert.ok(dialog.includes('plot_dialog.error.refused'));
  assert.ok(dialog.includes('plot_dialog.submitted'));
  assert.ok(dialog.includes('plot_dialog.submitted_hint'));
  assert.ok(dialog.includes('role="alert"'));
  assert.ok(dialog.includes('role="status"'));
  assert.equal(dialog.includes('submitCommand'), false, 'OK does not route through the typed selector again');

  // Cancel closes, and Help / Apply to Layout / More Options are disabled.
  assert.ok(dialog.includes('onClick={onClose}'));
  assert.match(dialog, /disabled\s+title=\{pendingTitle\}[^>]*>\s*\{t\('plot_dialog\.apply_to_layout'\)\}/);
  assert.match(dialog, /disabled\s+title=\{pendingTitle\}[^>]*>\s*\{t\('plot_dialog\.help'\)\}/);
  assert.ok(dialog.includes("label={t('plot_dialog.more_options')}"));

  // Every unmodelled group renders disabled controls with no handlers at all.
  const blocks = [
    ['data-testid="plot-dialog-printer"', 'data-testid="plot-dialog-paper-size"'],
    ['data-testid="plot-dialog-plot-area"', 'data-testid="plot-dialog-plot-offset"'],
    ['data-testid="plot-dialog-plot-offset"', 'data-testid="plot-dialog-plot-scale"'],
    ['data-testid="plot-dialog-plot-style"', 'data-testid="plot-dialog-shaded"'],
    ['data-testid="plot-dialog-shaded"', 'data-testid="plot-dialog-plot-options"'],
    ['data-testid="plot-dialog-plot-options"', 'data-testid="plot-dialog-orientation"'],
  ];
  for (const [start, end] of blocks) {
    const block = dialog.slice(dialog.indexOf(start), dialog.indexOf(end));
    assert.ok(block.length > 0, start);
    assert.ok(block.includes('disabled'), `${start} has disabled controls`);
    assert.equal(block.includes('onClick'), false, `${start} has no clickable pending control`);
    assert.equal(block.includes('onChange'), false, `${start} has no writable pending control`);
    assert.equal(block.includes('defaultChecked'), false, `${start} has no fake checked default`);
  }

  const css = await readModule('components/plot-dialog.css');
  assert.ok(css.includes('.plot-dialog__backdrop'));
  assert.ok(css.includes('.plot-dialog__columns'));
  assert.ok(css.includes('.plot-dialog__footer'));
  assert.ok(css.includes('.plot-dialog__control[disabled]'));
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

test('the Plot dialog catalog keys exist in both languages with matching placeholders', () => {
  const keys = [
    'plot_dialog.title', 'plot_dialog.title_space', 'plot_dialog.pending.note',
    'plot_dialog.pending.hint', 'plot_dialog.pending.tag', 'plot_dialog.real.hint',
    'plot_dialog.no_document', 'plot_dialog.loading', 'plot_dialog.paper_none',
    'plot_dialog.orientation_none', 'plot_dialog.page_setup_none_hint',
    'plot_dialog.copies_hint', 'plot_dialog.submitted', 'plot_dialog.submitted_hint',
    'plot_dialog.error.failed', 'plot_dialog.error.refused',
    'plot_dialog.group.page_setup', 'plot_dialog.group.printer_plotter',
    'plot_dialog.group.paper_size', 'plot_dialog.group.number_of_copies',
    'plot_dialog.group.plot_area', 'plot_dialog.group.plot_offset',
    'plot_dialog.group.plot_scale', 'plot_dialog.group.plot_style_table',
    'plot_dialog.group.shaded_viewport_options', 'plot_dialog.group.plot_options',
    'plot_dialog.group.drawing_orientation',
    'plot_dialog.field.name', 'plot_dialog.field.add', 'plot_dialog.field.properties',
    'plot_dialog.field.plotter', 'plot_dialog.field.where', 'plot_dialog.field.description',
    'plot_dialog.field.plot_to_file', 'plot_dialog.field.what_to_plot',
    'plot_dialog.field.offset_x', 'plot_dialog.field.offset_y',
    'plot_dialog.field.center_plot', 'plot_dialog.field.fit_to_paper',
    'plot_dialog.field.scale', 'plot_dialog.field.scale_lineweights',
    'plot_dialog.field.shade_plot', 'plot_dialog.field.quality', 'plot_dialog.field.dpi',
    'plot_dialog.field.upside_down', 'plot_dialog.field.plot_style_edit',
    'plot_dialog.field.partial_preview', 'plot_dialog.preview',
    'plot_dialog.apply_to_layout', 'plot_dialog.ok', 'plot_dialog.cancel',
    'plot_dialog.help', 'plot_dialog.more_options',
    'plot_dialog.option.plot_in_background', 'plot_dialog.option.plot_object_lineweights',
    'plot_dialog.option.plot_transparency', 'plot_dialog.option.plot_with_plot_styles',
    'plot_dialog.option.plot_paperspace_last', 'plot_dialog.option.hide_paperspace_objects',
    'plot_dialog.option.plot_stamp_on', 'plot_dialog.option.save_changes_to_layout',
    'plot_dialog.orientation.portrait', 'plot_dialog.orientation.landscape',
    'plot_dialog.value.none', 'plot_dialog.value.not_applicable',
    'plot_dialog.value.printer_description', 'plot_dialog.value.display',
    'plot_dialog.value.as_displayed', 'plot_dialog.value.normal',
    'plot_dialog.value.custom', 'plot_dialog.value.page_setup_none',
    'plot_dialog.value.mm', 'plot_dialog.value.unit',
    'plot_dialog.paper_preview_width', 'plot_dialog.paper_preview_height',
  ];
  assert.equal(keys.length, 75);
  for (const key of keys) {
    assert.equal(typeof zh[key], 'string', `zh-CN ${key}`);
    assert.equal(typeof en[key], 'string', `en ${key}`);
    assert.ok(zh[key].trim().length > 0, `zh-CN empty ${key}`);
    assert.ok(en[key].trim().length > 0, `en empty ${key}`);
    const zhPlaceholders = [...zh[key].matchAll(/\{([A-Za-z_][A-Za-z0-9_]*)\}/g)].map(m => m[1]).sort();
    const enPlaceholders = [...en[key].matchAll(/\{([A-Za-z_][A-Za-z0-9_]*)\}/g)].map(m => m[1]).sort();
    assert.deepEqual(zhPlaceholders, enPlaceholders, key);
  }
  // Official AutoCAD 2024 English labels and order-bearing strings.
  assert.equal(en['plot_dialog.title'], 'Plot');
  assert.equal(en['plot_dialog.title_space'], 'Plot - {space}');
  assert.equal(en['plot_dialog.group.page_setup'], 'Page setup');
  assert.equal(en['plot_dialog.group.printer_plotter'], 'Printer/plotter');
  assert.equal(en['plot_dialog.group.paper_size'], 'Paper size');
  assert.equal(en['plot_dialog.group.number_of_copies'], 'Number of copies');
  assert.equal(en['plot_dialog.group.plot_area'], 'Plot area');
  assert.equal(en['plot_dialog.group.plot_offset'], 'Plot offset (origin set to printable area)');
  assert.equal(en['plot_dialog.group.plot_scale'], 'Plot scale');
  assert.equal(en['plot_dialog.group.plot_style_table'], 'Plot style table (pen assignments)');
  assert.equal(en['plot_dialog.group.shaded_viewport_options'], 'Shaded viewport options');
  assert.equal(en['plot_dialog.group.plot_options'], 'Plot options');
  assert.equal(en['plot_dialog.group.drawing_orientation'], 'Drawing orientation');
  assert.equal(en['plot_dialog.preview'], 'Preview...');
  assert.equal(en['plot_dialog.apply_to_layout'], 'Apply to Layout');
  assert.equal(en['plot_dialog.ok'], 'OK');
  assert.equal(en['plot_dialog.cancel'], 'Cancel');
  assert.equal(en['plot_dialog.help'], 'Help');
  assert.equal(en['plot_dialog.value.page_setup_none'], '<None>');
  assert.equal(en['plot_dialog.value.printer_description'],
    'The layout will not be plotted unless a new plotter configuration name is selected.');
  assert.equal(en['plot_dialog.option.plot_paperspace_last'], 'Plot paperspace last');
  assert.equal(en['plot_dialog.option.hide_paperspace_objects'], 'Hide paperspace objects');
  assert.equal(en['plot_dialog.option.save_changes_to_layout'], 'Save changes to layout');
});
