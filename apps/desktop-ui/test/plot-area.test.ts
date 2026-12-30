// Plot area (What to plot) + printable margin projection + `PAGESETUP AREA`.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import { parseCadStatus } from '../src/cad/cad-status.ts';
import {
  plotApplyCommand,
  plotDialogControls,
  plotDialogDraft,
  plotDialogModel,
} from '../src/cad/plot-dialog.ts';
import {
  PLOT_AREA_OPTIONS,
  appendPlotAreaOption,
  pageSetupCommandWithPlotArea,
  plotAreaCommandOption,
  plotAreaControlEnabled,
  plotAreaFromToken,
  plotAreaOptionEnabled,
  plotAreaSelectionChanged,
  plotPrintableInset,
  plotTypeFromStatus,
  plotTypeLabelKey,
} from '../src/cad/plot-area.ts';
import { plotPaperPreviewGeometry } from '../src/cad/plot-paper-catalog.ts';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');

const baseStatus = {
  documentLabel: 'plan.dwg', entityCount: 1, loading: false, importProgress: null,
  error: null, canOpen: true, canNew: true, gridEnabled: true, snapGridEnabled: false,
  snapSpacing: 10, orthoEnabled: false, iblEnabled: false, canSave: true, canPlot: true, canFit: true,
  backend: null, adapter: null, camera: null, importCount: 0, frameCount: 0,
  cursorWorld: null,
  selection: { count: 0, empty: true, rows: [], mixedKeys: [] },
  activeSpace: { kind: 'paper', id: 1 },
};

const BASE_PAPER = {
  name: 'ISO A4', width: 210, height: 297,
  scaleNumerator: 1, scaleDenominator: 1, rotation: 0, provenance: 'authored',
};

function statusWith(extraPaper = {}) {
  return parseCadStatus({
    ...baseStatus,
    layouts: [{
      id: 1, name: 'Sheet1', supported: true, reason: null, viewportCount: 0,
      paper: { ...BASE_PAPER, ...extraPaper },
    }],
  });
}

test('plotType and margins parse strictly and older hosts stay compatible', () => {
  const status = statusWith({
    plotType: 'limits',
    margins: { left: 5, top: 10, right: 8, bottom: 6 },
  });
  const paper = status.layouts?.[0]?.paper;
  assert.equal(paper?.plotType, 'limits');
  assert.deepEqual(paper?.margins, { left: 5, top: 10, right: 8, bottom: 6 });

  const model = plotDialogModel(status);
  assert.equal(model.plotType, 'limits');
  assert.deepEqual(model.printableInset, { left: 5, top: 10, right: 8, bottom: 6 });
  assert.deepEqual(plotDialogControls(model).plotArea, { enabled: true, pendingKey: null });

  // An older host omits both keys: parsing succeeds and the select is disabled
  // with a short neutral reason instead of showing a guessed value.
  const older = statusWith();
  assert.equal(older.layouts?.[0]?.paper?.plotType, undefined);
  assert.equal(older.layouts?.[0]?.paper?.margins, undefined);
  const olderModel = plotDialogModel(older);
  assert.equal(olderModel.plotType, null);
  assert.equal(olderModel.printableInset, null);
  assert.deepEqual(plotDialogControls(olderModel).plotArea, {
    enabled: false, pendingKey: 'plot_dialog.unavailable',
  });

  // Explicit nulls are tolerated as "not reported"; zero margins yield no
  // printable inset (the preview draws no red boundary).
  const nulls = statusWith({ plotType: null, margins: null });
  assert.equal(nulls.layouts?.[0]?.paper?.plotType, null);
  assert.equal(nulls.layouts?.[0]?.paper?.margins, null);
  assert.equal(plotDialogModel(nulls).plotType, null);
  assert.equal(plotDialogModel(nulls).printableInset, null);
  const zero = statusWith({
    plotType: 'layout', margins: { left: 0, top: 0, right: 0, bottom: 0 },
  });
  assert.equal(plotDialogModel(zero).plotType, 'layout');
  assert.equal(plotDialogModel(zero).printableInset, null);

  // Malformed present values are refused by the status parser.
  for (const bad of [
    { plotType: 'bogus' },
    { plotType: 'EXTENTS' },
    { plotType: 7 },
    { plotType: true },
    { plotType: [] },
    { margins: [] },
    { margins: '5' },
    { margins: { left: 5, top: 5, right: 5 } },
    { margins: { left: -1, top: 0, right: 0, bottom: 0 } },
    { margins: { left: '5', top: 0, right: 0, bottom: 0 } },
    { margins: { left: 5, top: Number.NaN, right: 0, bottom: 0 } },
  ]) {
    assert.throws(
      () => statusWith(bad),
      /CAD_STATUS_INVALID/,
      JSON.stringify(bad, (_key, value) => (Number.isNaN(value) ? 'NaN' : value)),
    );
  }
});

test('plot area options only enable the four kinds this build can really write', () => {
  assert.deepEqual(PLOT_AREA_OPTIONS.map(option => option.id), [
    'display', 'extents', 'limits', 'view', 'window', 'layout',
  ]);
  assert.deepEqual(
    PLOT_AREA_OPTIONS.filter(option => option.enabled).map(option => option.id),
    ['display', 'extents', 'limits', 'layout'],
  );
  assert.equal(plotAreaOptionEnabled('display'), true);
  assert.equal(plotAreaOptionEnabled('extents'), true);
  assert.equal(plotAreaOptionEnabled('limits'), true);
  assert.equal(plotAreaOptionEnabled('layout'), true);
  assert.equal(plotAreaOptionEnabled('view'), false);
  assert.equal(plotAreaOptionEnabled('window'), false);

  assert.deepEqual(
    PLOT_AREA_OPTIONS.map(option => option.labelKey),
    [
      'plot_dialog.value.display', 'plot_dialog.value.extents',
      'plot_dialog.value.limits', 'plot_dialog.value.view',
      'plot_dialog.value.window', 'plot_dialog.value.layout',
    ],
  );
  for (const kind of ['display', 'extents', 'limits', 'view', 'window', 'layout']) {
    const key = plotTypeLabelKey(kind);
    assert.equal(key, `plot_dialog.value.${kind}`);
    assert.equal(typeof en[key], 'string', key);
    assert.equal(typeof zh[key], 'string', key);
  }
  assert.equal(en['plot_dialog.value.display'], 'Display');
  assert.equal(en['plot_dialog.value.extents'], 'Extents');
  assert.equal(en['plot_dialog.value.limits'], 'Limits');
  assert.equal(en['plot_dialog.value.view'], 'View');
  assert.equal(en['plot_dialog.value.window'], 'Window');
  assert.equal(en['plot_dialog.value.layout'], 'Layout');
  assert.equal(zh['plot_dialog.value.extents'], '范围');
  assert.equal(zh['plot_dialog.value.limits'], '图形界限');
  assert.equal(zh['plot_dialog.value.view'], '视图');
  assert.equal(zh['plot_dialog.value.window'], '窗口');

  assert.equal(plotAreaFromToken('extents'), 'extents');
  assert.equal(plotAreaFromToken('Extents'), null);
  assert.equal(plotAreaFromToken(undefined), null);
  assert.equal(plotAreaFromToken(null), null);
  assert.equal(plotTypeFromStatus({ plotType: 'display' }), 'display');
  assert.equal(plotTypeFromStatus({ plotType: null }), null);
  assert.equal(plotTypeFromStatus(null), null);
  assert.equal(plotTypeFromStatus(undefined), null);

  assert.equal(plotAreaControlEnabled(true, 'layout'), true);
  assert.equal(plotAreaControlEnabled(false, 'layout'), false);
  assert.equal(plotAreaControlEnabled(true, null), false);
  assert.equal(plotAreaSelectionChanged('layout', 'extents'), true);
  assert.equal(plotAreaSelectionChanged('layout', 'layout'), false);
  assert.equal(plotAreaSelectionChanged(null, 'extents'), false);
  assert.equal(plotAreaSelectionChanged('layout', null), false);
  assert.equal(plotAreaCommandOption('display'), 'AREA display');
  assert.equal(plotAreaCommandOption('layout'), 'AREA layout');
});

test('PlotDialog and PageSetupDialog append AREA only when the area changed', () => {
  const status = statusWith({
    plotType: 'limits',
    margins: { left: 5, top: 10, right: 8, bottom: 6 },
  });
  const model = plotDialogModel(status);
  const draft = plotDialogDraft(model);
  assert.ok(draft !== null);
  const baseLine = 'PAGESETUP Sheet1 "ISO A4" 210 297 1:1 0';
  assert.equal(plotApplyCommand(model, draft), baseLine);
  assert.equal(plotApplyCommand(model, draft, 'limits'), baseLine);
  assert.equal(plotApplyCommand(model, draft, null), baseLine);
  assert.equal(
    plotApplyCommand(model, draft, 'extents'),
    `${baseLine} AREA extents`,
  );
  assert.equal(
    plotApplyCommand(model, draft, 'display'),
    `${baseLine} AREA display`,
  );
  assert.equal(plotApplyCommand(model, { ...draft, width: '0' }, 'extents'), null);

  assert.equal(appendPlotAreaOption(baseLine, 'layout', 'layout'), baseLine);
  assert.equal(appendPlotAreaOption(baseLine, 'layout', 'extents'), `${baseLine} AREA extents`);
  assert.equal(appendPlotAreaOption(baseLine, null, 'extents'), baseLine);
  assert.equal(appendPlotAreaOption(baseLine, 'layout', null), baseLine);
  assert.equal(appendPlotAreaOption(null, 'layout', 'extents'), null);

  assert.equal(
    pageSetupCommandWithPlotArea('Layout1', draft, 'layout', 'layout'),
    'PAGESETUP Layout1 "ISO A4" 210 297 1:1 0',
  );
  assert.equal(
    pageSetupCommandWithPlotArea('Layout1', draft, 'layout', 'view'),
    'PAGESETUP Layout1 "ISO A4" 210 297 1:1 0 AREA view',
    'the command grammar stores every kind even when the UI keeps two disabled',
  );
  assert.equal(pageSetupCommandWithPlotArea('Layout1', { ...draft, width: '0' }, 'layout', 'extents'), null);
});

test('the preview inset comes from real margins only', () => {
  assert.equal(plotPrintableInset(null), null);
  assert.equal(plotPrintableInset(undefined), null);
  assert.equal(plotPrintableInset({ left: 0, top: 0, right: 0, bottom: 0 }), null);
  assert.equal(plotPrintableInset({ left: -1, top: 0, right: 0, bottom: 0 }), null);
  assert.deepEqual(
    plotPrintableInset({ left: 5, top: 10, right: 8, bottom: 6 }),
    { left: 5, top: 10, right: 8, bottom: 6 },
  );
  const inset = plotPrintableInset({ left: 5, top: 10, right: 8, bottom: 6 });
  const geometry = plotPaperPreviewGeometry(210, 297, inset);
  assert.ok(geometry !== null && geometry.printArea !== null);
  assert.equal(
    plotPaperPreviewGeometry(210, 297, plotPrintableInset({ left: 0, top: 0, right: 0, bottom: 0 }))?.printArea,
    null,
  );
  // Margins that leave no printable area produce no red boundary either.
  assert.equal(
    plotPaperPreviewGeometry(210, 297, { left: 105, top: 0, right: 105, bottom: 0 })?.printArea,
    null,
  );
});

test('the dialogs wire the editable plot area, named-mode disable and real inset', async () => {
  const plotDialog = await readModule('components/PlotDialog.tsx');
  const pageSetupDialog = await readModule('components/PageSetupDialog.tsx');
  const manager = await readModule('components/PageSetupManagerDialog.tsx');
  const sections = await readModule('components/PlotLayoutSections.tsx');

  assert.ok(plotDialog.includes('plotApplyCommand(model, values, shownPlotType)'));
  assert.ok(plotDialog.includes('plotAreaSelectionChanged(model.plotType, shownPlotType)'));
  assert.ok(plotDialog.includes("plotAreaFromToken(picked.plotType)"));
  assert.ok(plotDialog.includes('setAreaDraft(kind)'));
  assert.ok(plotDialog.includes('enabled={controls.plotArea.enabled && !busy}'));
  assert.ok(plotDialog.includes('pendingKey={controls.plotArea.pendingKey}'));
  assert.ok(plotDialog.includes('printableInset: model.printableInset'));
  assert.ok(plotDialog.includes('paper={paperView}'));

  // Layout mode writes the real record form with an optional AREA; named mode
  // submits MODIFY (no AREA) and disables the control instead of faking one.
  assert.ok(pageSetupDialog.includes('pageSetupCommandWithPlotArea('));
  assert.ok(pageSetupDialog.includes('pageSetupModifyCommand(setupName, values)'));
  assert.ok(pageSetupDialog.includes('const plotAreaEnabled = !named && editable && storedPlotType !== null;'));
  assert.ok(pageSetupDialog.includes("'plot_dialog.unavailable'"));
  assert.ok(pageSetupDialog.includes('initialPlotType'));
  assert.ok(pageSetupDialog.includes('plotPrintableInset(paper.margins)'));
  assert.ok(pageSetupDialog.includes('plotType={shownPlotType}'));
  assert.ok(pageSetupDialog.includes('pendingKey={plotAreaPendingKey}'));
  assert.ok(pageSetupDialog.includes('setAreaDraft(kind)'));

  assert.ok(manager.includes('initialPlotType: entry.plotType'));
  assert.ok(manager.includes("initialPlotType: base.kind === 'named'"));
  assert.ok(manager.includes('initialPlotType={editing.initialPlotType}'));

  assert.ok(sections.includes('PLOT_AREA_OPTIONS.map'));
  assert.ok(sections.includes('disabled={!option.enabled}'));
  assert.ok(sections.includes('plotPaperPreviewGeometry(previewWidth, previewHeight, paper.printableInset ?? null)'));
});
