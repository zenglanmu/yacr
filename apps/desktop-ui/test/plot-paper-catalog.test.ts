// Standard paper catalog contract for the Plot / Page Setup `Paper size` select
// and the paper preview geometry.
//
// The catalog is static data aligned with the stored paper label format
// (`ISO A4 (210.00 x 297.00 MM)`). The stored paper remains the authority: an
// unknown paper is kept as its own extra select option and the `Custom...`
// entry keeps the three editable fields visible. The preview only draws a red
// printable boundary when a real inset is supplied.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import {
  PLOT_PAPER_CATALOG,
  PLOT_PAPER_CUSTOM_VALUE,
  PLOT_PAPER_PREVIEW_MAX_HEIGHT,
  PLOT_PAPER_PREVIEW_MAX_WIDTH,
  PLOT_PAPER_STORED_VALUE,
  formatPlotPaperDimension,
  matchPlotPaperCatalog,
  plotPaperCatalogOptionValue,
  plotPaperLabelText,
  plotPaperPreviewGeometry,
  plotPaperSelectState,
} from '../src/cad/plot-paper-catalog.ts';
import {
  plotApplyCommand,
  plotDialogDraft,
  plotDialogModel,
  plotPaperLabel,
} from '../src/cad/plot-dialog.ts';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');
const CJK = /[\u3400-\u4dbf\u4e00-\u9fff\u3000-\u303f\uff00-\uffef]/;

function paperStatus(name: string, width: number, height: number) {
  return {
    name, width, height,
    scaleNumerator: 1, scaleDenominator: 1, rotation: 0, provenance: 'default',
  };
}

test('the catalog lists ISO A0-A4 and ANSI A-E with official-style labels', () => {
  assert.deepEqual(
    PLOT_PAPER_CATALOG.map(entry => entry.name),
    ['ISO A0', 'ISO A1', 'ISO A2', 'ISO A3', 'ISO A4', 'ANSI A', 'ANSI B', 'ANSI C', 'ANSI D', 'ANSI E'],
  );
  for (const entry of PLOT_PAPER_CATALOG) {
    assert.ok(entry.width > 0 && entry.height > 0, entry.name);
    assert.ok(entry.width < entry.height, `${entry.name} is stored in portrait`);
    assert.equal(entry.label, `${entry.name} (${entry.width.toFixed(2)} x ${entry.height.toFixed(2)} MM)`);
    assert.equal(entry.label, plotPaperLabelText(entry.name, entry.width, entry.height));
  }
  assert.equal(PLOT_PAPER_CATALOG.find(entry => entry.name === 'ISO A4')?.label,
    'ISO A4 (210.00 x 297.00 MM)');
  // The catalog label format is the stored paper label format.
  assert.equal(
    plotPaperLabel(paperStatus('ISO A4', 210, 297)),
    PLOT_PAPER_CATALOG.find(entry => entry.name === 'ISO A4')?.label,
  );
  assert.equal(plotPaperLabelText('Plot A3', 420, 297), 'Plot A3 (420.00 x 297.00 MM)');
  assert.equal(formatPlotPaperDimension(210), '210.00');
  assert.equal(formatPlotPaperDimension(Number.NaN), '');
});

test('a stored paper matches a catalog entry only on name, width and height together', () => {
  const a4 = matchPlotPaperCatalog('ISO A4', 210, 297);
  assert.equal(a4?.name, 'ISO A4');
  assert.equal(matchPlotPaperCatalog(' ISO A4 ', '210', '297')?.name, 'ISO A4',
    'draft strings and surrounding whitespace resolve the same entry');
  assert.equal(matchPlotPaperCatalog('ISO A4', 210, 297.5), null, 'different height is not ISO A4');
  assert.equal(matchPlotPaperCatalog('ISO A3', 420, 297), null,
    'the stored landscape A3 is not silently reshaped to the portrait catalog entry');
  assert.equal(matchPlotPaperCatalog('Plot A3', 420, 297), null);
  assert.equal(matchPlotPaperCatalog('ISO A4', Number.NaN, 297), null);
  assert.equal(matchPlotPaperCatalog('ISO A4', '', 297), null);
});

test('selecting a catalog paper only fills the draft and writes the ordinary PAGESETUP', () => {
  const sheet = plotDialogModel({
    documentLabel: 'fixture.dwg',
    loading: false,
    layouts: [{
      id: 1, name: 'Sheet1', supported: true, reason: null, viewportCount: 1,
      paper: paperStatus('ISO A4', 210, 297),
    }],
    activeSpace: { kind: 'paper', id: 1 },
  });
  const a3 = PLOT_PAPER_CATALOG.find(entry => entry.name === 'ISO A3');
  assert.ok(a3);
  const draft = {
    ...plotDialogDraft(sheet),
    paperName: a3.name,
    width: String(a3.width),
    height: String(a3.height),
  };
  assert.equal(plotApplyCommand(sheet, draft), 'PAGESETUP Sheet1 "ISO A3" 297 420 1:1 0');
  assert.equal(plotPaperLabel(paperStatus(a3.name, a3.width, a3.height)), a3.label);
});

test('the Paper size select keeps an unknown stored paper and Custom... honest', () => {
  const customLabel = 'Custom...';
  const standard = plotPaperSelectState({
    name: 'ISO A4', width: '210', height: '297',
  }, customLabel);
  assert.equal(standard.match?.name, 'ISO A4');
  assert.equal(standard.selected, plotPaperCatalogOptionValue(standard.match));
  assert.equal(standard.selected, 'catalog:ISO A4');
  assert.equal(standard.showInputs, false, 'a standard paper needs no three-field editor');
  assert.equal(standard.options.length, PLOT_PAPER_CATALOG.length + 1,
    'catalog rows plus Custom... only');
  const lastStandard = standard.options[standard.options.length - 1];
  assert.equal(lastStandard?.value, PLOT_PAPER_CUSTOM_VALUE);
  assert.equal(lastStandard?.label, customLabel);
  assert.equal(standard.options.some(option => option.value === PLOT_PAPER_STORED_VALUE), false);

  // Unknown stored paper: its own extra option with exact stored label, and the
  // three fields stay visible so its real values remain editable.
  const unknown = plotPaperSelectState({
    name: 'Plot A3', width: '420', height: '297', fallbackLabel: 'stored label',
  }, customLabel);
  assert.equal(unknown.match, null);
  assert.equal(unknown.selected, PLOT_PAPER_STORED_VALUE);
  assert.equal(unknown.showInputs, true);
  const stored = unknown.options.find(option => option.value === PLOT_PAPER_STORED_VALUE);
  assert.equal(stored?.label, 'Plot A3 (420.00 x 297.00 MM)');
  assert.equal(stored?.paper, null);
  assert.equal(unknown.options.length, PLOT_PAPER_CATALOG.length + 2);

  // A stored paper named like a catalog entry but with different dimensions is
  // still an extra option, never matched by name alone.
  const reshaped = plotPaperSelectState({
    name: 'ISO A3', width: '420', height: '297',
  }, customLabel);
  assert.equal(reshaped.match, null);
  assert.equal(reshaped.selected, PLOT_PAPER_STORED_VALUE);
  assert.equal(reshaped.showInputs, true);
  assert.equal(
    reshaped.options.find(option => option.value === PLOT_PAPER_STORED_VALUE)?.label,
    'ISO A3 (420.00 x 297.00 MM)',
  );

  // Invalid draft dimensions still show the fields; the label falls back to the
  // name / stored label instead of inventing a measurement.
  const invalid = plotPaperSelectState({
    name: 'ISO A4', width: 'abc', height: '-1', fallbackLabel: 'stored label',
  }, customLabel);
  assert.equal(invalid.match, null);
  assert.equal(invalid.showInputs, true);
  assert.equal(invalid.options.find(option => option.value === PLOT_PAPER_STORED_VALUE)?.label, 'ISO A4');
  const blank = plotPaperSelectState({
    name: '', width: '', height: '', fallbackLabel: 'stored label',
  }, customLabel);
  assert.equal(blank.options.find(option => option.value === PLOT_PAPER_STORED_VALUE)?.label, 'stored label');

  // Custom... is selectable while the fields keep their current values.
  const custom = plotPaperSelectState({
    name: 'ISO A4', width: '210', height: '297', custom: true,
  }, customLabel);
  assert.equal(custom.match?.name, 'ISO A4');
  assert.equal(custom.selected, PLOT_PAPER_CUSTOM_VALUE);
  assert.equal(custom.showInputs, true);
});

test('paper preview preserves the paper aspect ratio and only draws a real printable area', () => {
  assert.equal(plotPaperPreviewGeometry(Number.NaN, 297), null);
  assert.equal(plotPaperPreviewGeometry(0, 297), null);
  assert.equal(plotPaperPreviewGeometry(210, -297), null);

  const portrait = plotPaperPreviewGeometry(210, 297);
  const landscape = plotPaperPreviewGeometry(297, 210);
  assert.ok(portrait && landscape);
  assert.ok(Math.abs(portrait.sheet.width / portrait.sheet.height - 210 / 297) < 1e-9);
  assert.ok(Math.abs(landscape.sheet.width / landscape.sheet.height - 297 / 210) < 1e-9);
  for (const geometry of [portrait, landscape]) {
    assert.ok(geometry.sheet.width <= PLOT_PAPER_PREVIEW_MAX_WIDTH + 1e-9);
    assert.ok(geometry.sheet.height <= PLOT_PAPER_PREVIEW_MAX_HEIGHT + 1e-9);
    assert.ok(geometry.sheet.x >= 4 && geometry.sheet.y >= 14);
    // Horizontal dimension line above the sheet; vertical line on the right.
    assert.equal(geometry.widthLine.y1, geometry.widthLine.y2);
    assert.ok(geometry.widthLine.y1 < geometry.sheet.y);
    assert.equal(geometry.heightLine.x1, geometry.heightLine.x2);
    assert.ok(geometry.heightLine.x1 > geometry.sheet.x + geometry.sheet.width);
    assert.equal(geometry.printArea, null, 'no inset data means no fabricated red boundary');
  }
  assert.ok(Math.abs(landscape.sheet.width - PLOT_PAPER_PREVIEW_MAX_WIDTH) < 1e-9);

  const inset = { left: 10, top: 10, right: 10, bottom: 10 };
  const printable = plotPaperPreviewGeometry(210, 297, inset);
  assert.ok(printable?.printArea);
  assert.ok(printable.printArea.x > printable.sheet.x);
  assert.ok(printable.printArea.y > printable.sheet.y);
  assert.ok(printable.printArea.width < printable.sheet.width);
  assert.ok(printable.printArea.height < printable.sheet.height);
  assert.ok(printable.printArea.x + printable.printArea.width < printable.sheet.x + printable.sheet.width);
  assert.ok(printable.printArea.y + printable.printArea.height < printable.sheet.y + printable.sheet.height);

  // An inset that consumes the whole sheet never produces a red area.
  assert.equal(plotPaperPreviewGeometry(210, 297, { left: 105, top: 0, right: 105, bottom: 0 })?.printArea, null);
  assert.equal(plotPaperPreviewGeometry(210, 297, { left: -1, top: 0, right: 0, bottom: 0 })?.printArea, null);
});

test('the shared Paper size section wires the catalog select, the three fields and the preview SVG', async () => {
  const sections = await readModule('components/PlotLayoutSections.tsx');
  const paper = await readModule('components/paper-view.tsx');
  const src = await readModule('cad/plot-paper-catalog.ts');
  assert.equal(CJK.test(sections), false, 'no hardcoded CJK in the sections');
  assert.equal(CJK.test(paper), false, 'no hardcoded CJK in the paper view');
  assert.ok(paper.includes("from '../cad/plot-paper-catalog.ts'"));
  assert.ok(paper.includes('plotPaperSelectState('));
  assert.ok(paper.includes('plotPaperPreviewGeometry('));
  assert.ok(paper.includes('PLOT_PAPER_CUSTOM_VALUE'));
  assert.ok(paper.includes('PLOT_PAPER_STORED_VALUE'));
  assert.ok(paper.includes("t('plot_dialog.value.custom_paper')"));
  assert.ok(paper.includes('data-testid={`${idPrefix}-paper-select`}'));
  assert.ok(paper.includes("onChange('paperName', next.name)"));
  assert.ok(paper.includes("onChange('width', String(next.width))"));
  assert.ok(paper.includes("onChange('height', String(next.height))"));
  assert.ok(paper.includes('<svg'));
  assert.ok(paper.includes('plot-dialog__paper-printable'));
  assert.ok(paper.includes('geometry.printArea !== null'));
  assert.ok(src.includes("paper('ISO A4', 210, 297)"));
  assert.ok(src.includes("paper('ANSI E', 864, 1118)"));
  // New and removed catalog keys are in both languages.
  for (const key of ['plot_dialog.value.custom_paper', 'plot_dialog.plot_to_file_unavailable']) {
    assert.equal(typeof zh[key], 'string', `zh-CN ${key}`);
    assert.equal(typeof en[key], 'string', `en ${key}`);
    assert.ok(zh[key].trim().length > 0, key);
    assert.ok(en[key].trim().length > 0, key);
    assert.equal(/AutoCAD|2024|not modell?ed|this build|本构建|未建模/i.test(`${zh[key]} ${en[key]}`), false, key);
  }
  assert.equal(en['plot_dialog.value.custom_paper'], 'Custom...');
  assert.equal(en['plot_dialog.plot_to_file_unavailable'], 'No plotter selected');
  for (const key of ['plot_dialog.plot_to_file_locked', 'pdf_options.entry.not_plot_to_file']) {
    assert.equal(key in zh, false, `zh-CN ${key} removed`);
    assert.equal(key in en, false, `en ${key} removed`);
  }
});
