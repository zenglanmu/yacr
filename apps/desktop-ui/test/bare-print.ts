// Split out of `plot-dialog.test.ts` (piece 2) to keep both files within the 500-line gate.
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


const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');
const CJK = /[\u3400-\u4dbf\u4e00-\u9fff\u3000-\u303f\uff00-\uffef]/;
const DEV_TONE = /AutoCAD|2024|not modell?ed|this build|本构建|未建模|参考占位|官方默认|reference placeholder/i;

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

function slice(source, start, end) {
  const from = source.indexOf(start);
  const to = source.indexOf(end, from + start.length);
  assert.ok(from >= 0, `missing ${start}`);
  assert.ok(to > from, `missing ${end} after ${start}`);
  return source.slice(from, to);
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
  assert.equal(none.plotType, null);
  assert.equal(none.printableInset, null);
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
  assert.equal(model.plotType, null);
  assert.equal(model.printableInset, null);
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
  assert.equal(bare.plotType, null);
  assert.equal(bare.printableInset, null);

  // A current layout whose page setup the host did not report cannot be edited
  // either: an empty draft would have to invent the stored values.
  const noRecord = plotDialogModel(status({
    layouts: [{ ...LAYOUT_A4, paper: null }], activeSpace: { kind: 'paper', id: 1 },
  }));
  assert.deepEqual(noRecord.target, { id: 1, name: 'Layout1' });
  assert.equal(noRecord.paper, null);
  assert.equal(noRecord.upsideDown, false);
  assert.equal(noRecord.editable, false);
  assert.equal(noRecord.plotType, null);
  assert.equal(noRecord.printableInset, null);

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
  // Official exclusion 1: no plotter is selected, so Plot to file shows the
  // official unchecked + disabled shape and copies stay unavailable at one.
  assert.deepEqual(controls.plotToFile, {
    checked: false, enabled: false, pendingKey: 'plot_dialog.plot_to_file_unavailable',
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
  assert.deepEqual(controls.plotArea, {
    enabled: false,
    pendingKey: 'plot_dialog.unavailable',
  });

  // Model space (or a layout with no reported record) has no write target: the
  // page-setup fields are pending with the short unavailable reason.
  for (const readOnly of [plotDialogModel(status()), plotDialogModel(status({
    layouts: [{ ...LAYOUT_A4, paper: null }], activeSpace: { kind: 'paper', id: 1 },
  }))]) {
    const pending = plotDialogControls(readOnly);
    for (const control of [pending.paperSize, pending.scale, pending.orientation, pending.upsideDown, pending.plotArea]) {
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
  assert.equal(PLOT_UNAVAILABLE_KEY, 'plot_dialog.unavailable');
});

test('the official group order and Plot option rows are pinned', () => {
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
  assert.equal(PLOT_UNAVAILABLE_KEY, 'plot_dialog.unavailable');
  assert.equal(en['plot_dialog.unavailable'], 'Currently unavailable');
  assert.equal(zh['plot_dialog.unavailable'], '当前不可用');
  // The long pending note/tag keys are removed from both catalogs.
  for (const key of [
    'plot_dialog.pending.note', 'plot_dialog.pending.hint', 'plot_dialog.pending.tag',
    'plot_dialog.real.hint', 'plot_dialog.edit.hint', 'plot_dialog.option.tag',
    'plot_dialog.option.note', 'plot_dialog.submitted_hint',
    'plot_dialog.plot_to_file_locked',
  ]) {
    assert.equal(key in en, false, `en ${key} removed`);
    assert.equal(key in zh, false, `zh-CN ${key} removed`);
  }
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
    assert.equal(DEV_TONE.test(`${zh[row.reasonKey]} ${en[row.reasonKey]}`), false, row.id);
    // The reason is a short neutral phrase, not a development explanation.
    assert.ok(en[row.reasonKey].length <= 32, `${row.id} reason stays short`);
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
export { CJK, DEV_TONE, LAYOUT_A3, LAYOUT_A4, PAPER_A3, PAPER_A4, en, slice, status, zh };
