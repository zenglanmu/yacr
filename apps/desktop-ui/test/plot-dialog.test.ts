// Plot dialog contract (bare `PLOT` / `PRINT`): the selector route, the pure
// model (title/space, real paper, plot scale, orientation, edit target, OK
// availability), the editable page-setup write (`PAGESETUP`), the control
// admission with the official mutual exclusions, the layout groups/pending rows,
// the chrome surface wiring and the host `PLOT` execution path.
//
// The Rust `PLOT`/`PAGESETUP` commands remain the authority for the output, the
// stored record and every refusal; this suite pins the frontend's dialog and its
// bilingual catalog.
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
  PLOT_OPTION_NOTE_KEY,
  PLOT_OPTION_ROWS,
  PLOT_OPTION_TAG_KEY,
  PLOT_ORIENTATION_ROWS,
  PLOT_DEVICE_TAG_KEY,
  PLOT_PRINTER_NOTE_KEY,
  PLOT_STYLE_NOTE_KEY,
  PLOT_EDIT_HINT_KEY,
  PLOT_PENDING_HINT_KEY,
  PLOT_PENDING_NOTE_KEY,
  PLOT_REAL_HINT_KEY,
  PLOT_SCALE_PRESETS,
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
  assert.equal(none.upsideDown, false);
  assert.equal(none.copies, 1);
  assert.equal(none.pageSetupName, null);
  assert.equal(none.target, null);
  assert.equal(none.editable, false);
  assert.equal(none.plotDevice, null);
  assert.equal(none.plotStyle, null);
  assert.equal(plotDialogSpace(null), null);
  assert.equal(plotDialogTarget(null), null);
  assert.equal(plotDialogHasDocument(status()), true);
  assert.equal(plotDialogHasDocument(status({ loading: true })), false);

  // Model space: space is Model, paper falls back to the first stored layout
  // paper instead of inventing one. No sheet is current, so there is nothing to
  // write: the fields stay read-only.
  const model = plotDialogModel(status());
  assert.equal(model.hasDocument, true);
  assert.deepEqual(model.space, { kind: 'model', name: null });
  assert.equal(model.paper.name, 'ISO A4');
  assert.equal(model.paper.width, 210);
  assert.equal(model.paper.height, 297);
  assert.equal(model.paper.label, 'ISO A4 (210.00 x 297.00 MM)');
  assert.equal(model.paper.scaleNumerator, 1);
  assert.equal(model.paper.scaleDenominator, 1);
  assert.equal(model.paper.rotation, 0);
  assert.equal(model.paper.provenance, 'default');
  assert.equal(model.scaleLabel, '1:1');
  assert.equal(model.orientation, 'portrait');
  assert.equal(model.upsideDown, false);
  assert.equal(model.copies, 1);
  assert.equal(model.pageSetupName, null);
  assert.equal(model.target, null);
  assert.equal(model.editable, false);
  assert.equal(model.plotDevice, null);
  assert.equal(model.plotStyle, null);
  assert.equal(plotDialogDraft(model), null, 'no sheet means no draft to edit');

  // Paper space uses the active layout's own name and its own paper (never the
  // first layout's): A3, 1:2, rotated 90 degrees -> Landscape.
  const paper = plotDialogModel(status({
    layouts: [LAYOUT_A4, LAYOUT_A3], activeSpace: { kind: 'paper', id: 2 },
  }));
  assert.deepEqual(paper.space, { kind: 'paper', name: 'Layout2' });
  assert.equal(paper.paper.label, 'ISO A3 (420.00 x 297.00 MM)');
  assert.equal(paper.scaleLabel, '1:2');
  assert.equal(paper.orientation, 'landscape');
  assert.equal(paper.upsideDown, false);
  assert.deepEqual(paper.target, { id: 2, name: 'Layout2' });
  assert.equal(paper.editable, true);
  assert.deepEqual(plotDialogDraft(paper), {
    paperName: 'ISO A3', width: '420', height: '297', scale: '1:2', rotation: '90',
  });

  // A stored 180° or 270° turn seeds the same Portrait/Landscape orientation
  // plus Plot upside-down; the seed draft keeps the exact quarter turn.
  for (const [rotation, orientation] of [[180, 'portrait'], [270, 'landscape']]) {
    const turned = plotDialogModel(status({
      layouts: [{ ...LAYOUT_A4, paper: { ...PAPER_A4, rotation } }],
      activeSpace: { kind: 'paper', id: 1 },
    }));
    assert.equal(turned.orientation, orientation);
    assert.equal(turned.upsideDown, true);
    assert.equal(plotDialogDraft(turned)?.rotation, String(rotation));
  }

  // Model space with no stored paper reports no paper data instead of guessing.
  const bare = plotDialogModel(status({
    layouts: [{ ...LAYOUT_A4, paper: null }], activeSpace: { kind: 'model' },
  }));
  assert.equal(bare.paper, null);
  assert.equal(bare.scaleLabel, null);
  assert.equal(bare.orientation, null);
  assert.equal(bare.upsideDown, false);
  assert.equal(bare.editable, false);

  // A current layout whose page setup the host did not report cannot be edited
  // either: an empty draft would have to invent the stored values.
  const noRecord = plotDialogModel(status({
    layouts: [{ ...LAYOUT_A4, paper: null }], activeSpace: { kind: 'paper', id: 1 },
  }));
  assert.deepEqual(noRecord.target, { id: 1, name: 'Layout1' });
  assert.equal(noRecord.paper, null);
  assert.equal(noRecord.upsideDown, false);
  assert.equal(noRecord.editable, false);

  // Orientation mapping: only the four quarter turns are modelled.
  assert.equal(plotOrientation(0), 'portrait');
  assert.equal(plotOrientation(180), 'portrait');
  assert.equal(plotOrientation(90), 'landscape');
  assert.equal(plotOrientation(270), 'landscape');
  assert.equal(plotOrientation(-90), 'landscape');
  assert.equal(plotOrientation(360), 'portrait');
  assert.equal(plotOrientation(45), null);
  assert.equal(plotOrientation(Number.NaN), null);
  // `Plot upside-down` is the 180° turn inside the stored rotation: 180/270
  // are the upside-down Portrait/Landscape turns; nothing else is.
  assert.equal(plotUpsideDown(0), false);
  assert.equal(plotUpsideDown(90), false);
  assert.equal(plotUpsideDown(180), true);
  assert.equal(plotUpsideDown(270), true);
  assert.equal(plotUpsideDown(360), false);
  assert.equal(plotUpsideDown(-180), true);
  // -90 normalises to the 270° quarter turn, which is the upside-down
  // Landscape turn.
  assert.equal(plotUpsideDown(-90), true);
  assert.equal(plotUpsideDown(-270), false);
  assert.equal(plotUpsideDown(45), false);
  assert.equal(plotUpsideDown(Number.NaN), false);
  // The radios write the exact quarter turn, preserving the upside-down flag.
  assert.equal(plotOrientationRotation('portrait'), '0');
  assert.equal(plotOrientationRotation('landscape'), '90');
  assert.equal(plotOrientationRotation('portrait', true), '180');
  assert.equal(plotOrientationRotation('landscape', true), '270');
  // The checkbox toggles the 180° turn while keeping the base orientation.
  assert.equal(plotUpsideDownRotation(0, true), '180');
  assert.equal(plotUpsideDownRotation(180, false), '0');
  assert.equal(plotUpsideDownRotation(90, true), '270');
  assert.equal(plotUpsideDownRotation(270, false), '90');
  assert.equal(plotUpsideDownRotation('270', false), '90');
  assert.equal(plotUpsideDownRotation(45, true), '180');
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

test('paper, scale and rotation are editable and write the real PAGESETUP', () => {
  const sheet = plotDialogModel(status({
    layouts: [LAYOUT_A4, LAYOUT_A3], activeSpace: { kind: 'paper', id: 2 },
  }));
  const controls = plotDialogControls(sheet);
  assert.deepEqual(controls.paperSize, { enabled: true, pendingKey: null });
  assert.deepEqual(controls.scale, { enabled: true, pendingKey: null });
  assert.deepEqual(controls.orientation, { enabled: true, pendingKey: null });
  assert.deepEqual(controls.upsideDown, { enabled: true, pendingKey: null });
  // Official exclusion 1: Plot to File is always in effect here (this build
  // writes a vector file), so the number of copies is unavailable.
  assert.deepEqual(controls.plotToFile, {
    checked: true, enabled: false, pendingKey: 'plot_dialog.plot_to_file_locked',
  });
  assert.equal(controls.copies.enabled, false);
  assert.equal(controls.copies.pendingKey, 'plot_dialog.copies_hint');
  // Exclusion 3 cannot fire: the record has no fit flag, so Fit is pending and
  // the scale keeps its real editable value.
  assert.deepEqual(controls.fitToPaper, {
    enabled: false, pendingKey: 'plot_dialog.pending.fit_to_paper',
  });
  // Exclusion 2: plot offset/Center are not stored by this build.
  assert.deepEqual(controls.centerPlot, {
    enabled: false, pendingKey: 'plot_dialog.pending.center_plot',
  });
  assert.deepEqual(controls.scaleLineweights, {
    enabled: false, pendingKey: 'plot_dialog.pending.scale_lineweights',
  });

  // Model space (or a layout with no reported record) has no write target: the
  // page-setup fields are pending with the shared reason.
  for (const readOnly of [plotDialogModel(status()), plotDialogModel(status({
    layouts: [{ ...LAYOUT_A4, paper: null }], activeSpace: { kind: 'paper', id: 1 },
  }))]) {
    const pending = plotDialogControls(readOnly);
    for (const control of [pending.paperSize, pending.scale, pending.orientation, pending.upsideDown]) {
      assert.deepEqual(control, {
        enabled: false, pendingKey: 'plot_dialog.pending.no_page_setup',
      });
    }
  }

  const draft = plotDialogDraft(sheet);
  assert.equal(plotDraftChanged(sheet, draft), false);
  assert.equal(plotDraftError(sheet, draft), null);
  const edited = {
    ...draft, paperName: 'ISO A2', width: '420', height: '594', scale: '1:5', rotation: '270',
  };
  assert.equal(plotDraftChanged(sheet, edited), true);
  // The write is the same command the Page Setup form dispatches; a paper name
  // that contains spaces — which a printed paper name really does — is quoted
  // with the host grammar's own name convention instead of being refused.
  assert.equal(
    plotApplyCommand(sheet, edited),
    'PAGESETUP Layout2 "ISO A2" 420 594 1:5 270',
  );
  assert.equal(
    plotApplyCommand(sheet, { ...draft, rotation: '180' }),
    'PAGESETUP Layout2 "ISO A3" 420 297 1:2 180',
    'the upside-down Portrait turn is written as 180 degrees',
  );
  assert.equal(
    plotApplyCommand(sheet, { ...draft, rotation: '270' }),
    'PAGESETUP Layout2 "ISO A3" 420 297 1:2 270',
    'the upside-down Landscape turn is written as 270 degrees',
  );
  assert.equal(
    plotApplyCommand(sheet, { ...draft, paperName: 'A2' }),
    'PAGESETUP Layout2 A2 420 297 1:2 90',
    'a one-token paper name is written unquoted',
  );
  // The page-setup grammar is shared: an invalid draft is never composed.
  assert.equal(plotDraftError(sheet, { ...draft, width: '0' }), 'page_setup.error.size');
  assert.equal(plotDraftError(sheet, { ...draft, scale: '1:0' }), 'page_setup.error.scale');
  assert.equal(plotDraftError(sheet, { ...draft, rotation: '45' }), 'page_setup.error.rotation');
  assert.equal(plotApplyCommand(sheet, { ...draft, rotation: '45' }), null);
  // A layout name with spaces is addressable now (quoted); only a name that
  // contains a quote cannot be represented, and that is reported.
  const spaced = plotDialogModel(status({
    layouts: [{ ...LAYOUT_A4, id: 9, name: 'Layout 9' }], activeSpace: { kind: 'paper', id: 9 },
  }));
  assert.equal(plotDraftError(spaced, plotDialogDraft(spaced)), null);
  assert.equal(
    plotApplyCommand(spaced, plotDialogDraft(spaced)),
    'PAGESETUP "Layout 9" "ISO A4" 210 297 1:1 0',
  );
  const quoted = plotDialogModel(status({
    layouts: [{ ...LAYOUT_A4, id: 10, name: 'Layout "10"' }], activeSpace: { kind: 'paper', id: 10 },
  }));
  assert.equal(plotDraftError(quoted, plotDialogDraft(quoted)), 'page_setup.error.layout_name');
  assert.equal(plotApplyCommand(quoted, plotDialogDraft(quoted)), null);

  // Every preset is a ratio the grammar accepts; a typed ratio stays `custom`.
  assert.deepEqual([...PLOT_SCALE_PRESETS], ['1:1', '1:2', '1:5', '1:10', '1:20', '1:50', '1:100']);
  for (const preset of PLOT_SCALE_PRESETS) assert.equal(plotScaleSelection(preset), preset);
  assert.equal(plotScaleSelection('1:3'), 'custom');
  assert.equal(plotScaleSelection(''), 'custom');
  assert.equal(PLOT_EDIT_HINT_KEY, 'plot_dialog.edit.hint');
});

test('the reference group order and Plot option rows are pinned', () => {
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
  assert.equal(PLOT_OPTION_TAG_KEY, 'plot_dialog.option.tag');
  assert.equal(PLOT_OPTION_NOTE_KEY, 'plot_dialog.option.note');
});

test('Plot options report fixed truths and pending reasons, and keep the style/lineweight exclusion', () => {
  const byId = Object.fromEntries(PLOT_OPTION_ROWS.map(row => [row.id, row]));
  // Object lineweights and transparency always on; plot styles and background
  // plotting always off — these are the real facts of the vector writer.
  assert.equal(byId.plot_object_lineweights.checked, true);
  assert.equal(byId.plot_transparency.checked, true);
  assert.equal(byId.plot_with_plot_styles.checked, false);
  assert.equal(byId.plot_in_background.checked, false);
  for (const id of [
    'plot_paperspace_last', 'hide_paperspace_objects', 'plot_stamp_on', 'save_changes_to_layout',
  ]) {
    assert.equal(byId[id].checked, null, `${id} stays pending, not a fake truth`);
  }
  for (const row of PLOT_OPTION_ROWS) {
    assert.equal(typeof row.reasonKey, 'string', row.id);
    assert.ok(zh[row.reasonKey]?.length > 0, `zh-CN ${row.reasonKey}`);
    assert.ok(en[row.reasonKey]?.length > 0, `en ${row.reasonKey}`);
    assert.equal(/AutoCAD|2024/i.test(`${zh[row.reasonKey]} ${en[row.reasonKey]}`), false, row.id);
  }
  // Reference exclusion: plot styles override object lineweights, so both can
  // never be on together. The current fixed truth obeys it.
  assert.deepEqual(PLOT_OPTION_MUTUAL_EXCLUSIONS, [
    { id: 'plot_with_plot_styles', excludes: ['plot_object_lineweights'] },
  ]);
  assert.equal(plotOptionsRespectExclusions(), true);
  const conflicting = PLOT_OPTION_ROWS.map(row =>
    row.id === 'plot_with_plot_styles' ? { ...row, checked: true } : row);
  assert.equal(plotOptionsRespectExclusions(conflicting), false,
    'turning plot styles on with object lineweights on violates the exclusion');
});

test('Printer/plotter and plot style show stored names read-only and never fabricate a device', async () => {
  const dialog = await readModule('components/PlotDialog.tsx');
  assert.equal(PLOT_PRINTER_NOTE_KEY, 'plot_dialog.printer.not_modelled');
  assert.equal(PLOT_STYLE_NOTE_KEY, 'plot_dialog.style.read_only_note');
  assert.equal(PLOT_DEVICE_TAG_KEY, 'plot_dialog.device.not_applied');

  // Default state: no stored name -> localized No device / None, never a
  // fabricated .pc3/.ctb value.
  const bare = plotDialogModel(status());
  assert.equal(bare.plotDevice, null);
  assert.equal(bare.plotStyle, null);
  assert.ok(dialog.includes("model.plotDevice ?? t('plot_dialog.value.no_device')"));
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

  // The device/style groups are read-only and explicitly tagged not applied.
  assert.ok(dialog.includes('t(PLOT_DEVICE_TAG_KEY)'));
  assert.ok(dialog.includes('t(PLOT_PRINTER_NOTE_KEY)'));
  assert.ok(dialog.includes('t(PLOT_STYLE_NOTE_KEY)'));
  // No fabricated values in the copy, and no reference-product name.
  for (const [key, text] of Object.entries({
    'printer.note': en[PLOT_PRINTER_NOTE_KEY],
    'style.note': en[PLOT_STYLE_NOTE_KEY],
    'device.tag': en[PLOT_DEVICE_TAG_KEY],
    'zh style.note': zh[PLOT_STYLE_NOTE_KEY],
    'zh device.tag': zh[PLOT_DEVICE_TAG_KEY],
  })) {
    assert.equal(/\.pc3\s*\./i.test(text), false, `${key}: no fabricated PC3 file name`);
    assert.equal(/AutoCAD|2024/i.test(text), false, `${key}: no product name`);
  }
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
  assert.ok(dialog.includes('checked={shownOrientation === row.id}'));
  assert.ok(dialog.includes('plotOrientationRotation(row.id, upsideDown)'));
  assert.ok(dialog.includes('checked={upsideDown}'));
  assert.ok(dialog.includes('plotUpsideDownRotation(shownRotation ?? 0, event.target.checked)'));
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
  // PLOT itself still goes straight to the host command (the bare word is
  // claimed by the local selector), while the page-setup write goes through the
  // shared command funnel exactly like the Page Setup form.
  assert.ok(dialog.includes('await shell.submitCommand(applyCommand)'));
  assert.ok(dialog.includes('plotApplyCommand(model, values)'));
  assert.ok(dialog.includes('plotDraftChanged(model, values)'));
  assert.ok(dialog.includes('plotDraftError(model, values)'));
  assert.ok(dialog.includes('plotDialogDraft(model)'));
  assert.ok(dialog.includes('plotDialogControls(model)'));
  assert.ok(dialog.includes("t('plot_dialog.error.apply_failed'"));
  assert.ok(dialog.includes("t('plot_dialog.applied')"));

  // The editable page-setup fields exist and only render when the model says
  // they can be written; the labels come from the catalog.
  assert.ok(dialog.includes('id="plot-dialog-paper-name"'));
  assert.ok(dialog.includes('id="plot-dialog-paper-width"'));
  assert.ok(dialog.includes('id="plot-dialog-paper-height"'));
  assert.ok(dialog.includes('id="plot-dialog-scale-select"'));
  assert.ok(dialog.includes('PLOT_SCALE_PRESETS.map(preset =>'));
  assert.ok(dialog.includes('controls.paperSize.enabled'));
  assert.ok(dialog.includes('controls.scale.enabled'));
  assert.ok(dialog.includes('controls.orientation.enabled'));
  assert.ok(dialog.includes('controls.upsideDown.enabled'));
  assert.ok(dialog.includes('t(PLOT_EDIT_HINT_KEY)'));

  // Cancel closes, Apply to Layout is real (and says why it is idle), and
  // Help / More Options stay pending.
  assert.ok(dialog.includes('onClick={onClose}'));
  assert.ok(dialog.includes('disabled={!canApply}'));
  assert.ok(dialog.includes("t('plot_dialog.apply.unchanged')"));
  assert.match(dialog, /disabled\s+title=\{pendingTitle\}[^>]*>\s*\{t\('plot_dialog\.help'\)\}/);
  assert.ok(dialog.includes("label={t('plot_dialog.more_options')}"));

  // The Plot options group moved to its own component (PlotDialog stays under
  // the 1000-line gate) and its checkboxes are read-only truth/pending rows.
  assert.ok(dialog.includes("import { PlotOptionsGroup } from './PlotOptionsGroup.tsx'"));
  assert.ok(dialog.includes('<PlotOptionsGroup />'));
  const optionsGroup = await readModule('components/PlotOptionsGroup.tsx');
  assert.ok(optionsGroup.includes('PLOT_OPTION_ROWS.map(row =>'));
  assert.ok(optionsGroup.includes('t(row.labelKey)'));
  assert.ok(optionsGroup.includes('t(row.reasonKey)'));
  assert.ok(optionsGroup.includes('checked={row.checked === true}'));
  assert.ok(optionsGroup.includes('readOnly'));
  assert.ok(optionsGroup.includes('disabled'));
  assert.ok(optionsGroup.includes('data-testid={`plot-option-${row.id}`}'));
  assert.ok(optionsGroup.includes('t(PLOT_OPTION_NOTE_KEY)'));
  assert.ok(optionsGroup.includes("t('plot_dialog.pending.tag')"));
  assert.equal(optionsGroup.includes('onClick'), false);
  assert.equal(optionsGroup.includes('onChange'), false);
  assert.equal(optionsGroup.includes('defaultChecked'), false);
  assert.equal(CJK.test(optionsGroup), false, 'no hardcoded CJK in PlotOptionsGroup');

  // The PDF Options entry lives in the Plot-to-file context and opens the
  // independent PDF Options dialog; the Plot dialog itself stays open.
  assert.ok(dialog.includes("import { PdfOptionsDialog } from './PdfOptionsDialog.tsx'"));
  assert.ok(dialog.includes("import { pdfOptionsEntry } from '../cad/pdf-options.ts'"));
  assert.ok(dialog.includes('const [pdfOptionsOpen, setPdfOptionsOpen] = useState(false);'));
  assert.ok(dialog.includes('pdfOptionsEntry({'));
  assert.ok(dialog.includes('hasDocument: model.hasDocument'));
  assert.ok(dialog.includes('plotToFile: controls.plotToFile.checked'));
  assert.ok(dialog.includes('data-testid="plot-dialog-pdf-options"'));
  assert.ok(dialog.includes('onClick={() => { setPdfOptionsOpen(true); }}'));
  assert.ok(dialog.includes('disabled={!pdfEntry.enabled}'));
  assert.ok(dialog.includes("t('plot_dialog.pdf_options')"));
  assert.ok(dialog.includes("t('plot_dialog.pdf_options_hint')"));
  assert.ok(dialog.includes('{pdfOptionsOpen ? ('));
  assert.ok(dialog.includes('<PdfOptionsDialog onClose={() => setPdfOptionsOpen(false)} />'));

  // The Printer/plotter group has disabled fields, a real read-only device
  // value and exactly one handler: the PDF Options button.
  const printer = dialog.slice(
    dialog.indexOf('data-testid="plot-dialog-printer"'),
    dialog.indexOf('data-testid="plot-dialog-paper-size"'),
  );
  assert.ok(printer.length > 0);
  assert.ok(printer.includes('disabled'));
  assert.ok(printer.includes('model.plotDevice ?? t(\'plot_dialog.value.no_device\')'));
  assert.ok(printer.includes('t(PLOT_DEVICE_TAG_KEY)'));
  assert.equal((printer.match(/onClick=/g) ?? []).length, 1,
    'only the PDF Options button is clickable in the printer group');
  assert.equal(printer.includes('onChange'), false);
  assert.equal(printer.includes('defaultChecked'), false);
  const styleBlock = dialog.slice(
    dialog.indexOf('data-testid="plot-dialog-plot-style"'),
    dialog.indexOf('data-testid="plot-dialog-shaded"'),
  );
  assert.ok(styleBlock.includes("model.plotStyle ?? t('plot_dialog.value.none')"));
  assert.ok(styleBlock.includes('t(PLOT_STYLE_NOTE_KEY)'));
  assert.equal(styleBlock.includes('onChange'), false);
  assert.equal(styleBlock.includes('defaultChecked'), false);
  // The one handler in the style group is the inspect pencil, enabled only when
  // a stored table name exists; it opens the read-only inspector, never an apply.
  assert.equal((styleBlock.match(/onClick=/g) ?? []).length, 1);
  assert.ok(styleBlock.includes('openPlotStyleTableFromPlot(model.plotStyle)'));
  assert.ok(styleBlock.includes('disabled={model.plotStyle === null}'));

  // Every remaining unmodelled group renders disabled controls with no handlers.
  const blocks = [
    ['data-testid="plot-dialog-plot-area"', 'data-testid="plot-dialog-plot-offset"'],
    ['data-testid="plot-dialog-plot-offset"', 'data-testid="plot-dialog-plot-scale"'],
    ['data-testid="plot-dialog-shaded"', 'data-testid="plot-dialog-orientation"'],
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
    'plot_dialog.option.tag', 'plot_dialog.option.note',
    'plot_dialog.option.plot_in_background_off',
    'plot_dialog.option.plot_object_lineweights_on',
    'plot_dialog.option.plot_transparency_on',
    'plot_dialog.option.plot_with_plot_styles_off',
    'plot_dialog.option.plot_paperspace_last_pending',
    'plot_dialog.option.hide_paperspace_objects_pending',
    'plot_dialog.option.plot_stamp_pending',
    'plot_dialog.option.save_changes_pending',
    'plot_dialog.printer.not_modelled', 'plot_dialog.value.no_device',
    'plot_dialog.style.read_only_note', 'plot_dialog.device.not_applied',
    'plot_dialog.pdf_options', 'plot_dialog.pdf_options_hint',
    'plot_dialog.orientation.portrait', 'plot_dialog.orientation.landscape',
    'plot_dialog.value.none', 'plot_dialog.value.not_applicable',
    'plot_dialog.value.printer_description', 'plot_dialog.value.display',
    'plot_dialog.value.as_displayed', 'plot_dialog.value.normal',
    'plot_dialog.value.custom', 'plot_dialog.value.page_setup_none',
    'plot_dialog.value.mm', 'plot_dialog.value.unit',
    'plot_dialog.paper_preview_width', 'plot_dialog.paper_preview_height',
    'plot_dialog.pending.no_page_setup', 'plot_dialog.pending.fit_to_paper',
    'plot_dialog.pending.center_plot', 'plot_dialog.pending.scale_lineweights',
    'plot_dialog.plot_to_file_locked', 'plot_dialog.orientation.upside_down',
    'plot_dialog.edit.hint', 'plot_dialog.applied', 'plot_dialog.apply.unchanged',
    'plot_dialog.error.apply_failed',
  ];
  assert.equal(keys.length, 101);
  for (const key of keys) {
    assert.equal(typeof zh[key], 'string', `zh-CN ${key}`);
    assert.equal(typeof en[key], 'string', `en ${key}`);
    assert.ok(zh[key].trim().length > 0, `zh-CN empty ${key}`);
    assert.ok(en[key].trim().length > 0, `en empty ${key}`);
    const zhPlaceholders = [...zh[key].matchAll(/\{([A-Za-z_][A-Za-z0-9_]*)\}/g)].map(m => m[1]).sort();
    const enPlaceholders = [...en[key].matchAll(/\{([A-Za-z_][A-Za-z0-9_]*)\}/g)].map(m => m[1]).sort();
    assert.deepEqual(zhPlaceholders, enPlaceholders, key);
  }
  // Reference English labels and order-bearing strings.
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
    'PLOT writes the vector file (.svg or .pdf) chosen in the platform save dialog; no plotter device or PC3 configuration is applied.');
  assert.equal(en['plot_dialog.option.plot_paperspace_last'], 'Plot paperspace last');
  assert.equal(en['plot_dialog.option.hide_paperspace_objects'], 'Hide paperspace objects');
  assert.equal(en['plot_dialog.option.save_changes_to_layout'], 'Save changes to layout');
  assert.equal(en['plot_dialog.pdf_options'], 'PDF Options...');
  assert.equal(en['plot_dialog.value.no_device'], 'No device');
  // Plot upside-down is the real 180° turn of the stored rotation, documented
  // in both languages rather than reported as unmodelled.
  assert.equal(en['plot_dialog.field.upside_down'], 'Plot upside-down');
  assert.ok(en['plot_dialog.orientation.upside_down'].includes('180'));
  assert.ok(zh['plot_dialog.orientation.upside_down'].includes('180'));
  assert.ok(zh['plot_dialog.pending.note'].includes('上下颠倒'));
  assert.ok(en['plot_dialog.pending.note'].includes('Plot upside-down'));
  // No product name or version anywhere in this dialog's copy.
  for (const [locale, catalog] of [['zh-CN', zh], ['en', en]]) {
    for (const [key, value] of Object.entries(catalog)) {
      if (!key.startsWith('plot_dialog.')) continue;
      assert.equal(/AutoCAD|2024/i.test(value), false, `${locale} ${key} must not name the reference product`);
    }
  }
});
