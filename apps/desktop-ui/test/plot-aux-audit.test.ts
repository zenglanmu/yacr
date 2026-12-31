// Plot auxiliary components audit: PlotOptionsGroup, the shared Plot/Page
// Setup layout sections (PlotLayoutSections + paper-view) and the paper
// preview model/CSS.
//
// These are source/pure-model contracts: no DOM mount and no compile/test
// command is needed to run this suite. They pin the real stored fields and
// callback channels, the fixed option truths, the preview geometry/bounds,
// accessibility (labels/titles/described reasons/disabled state), the touch
// and narrow-window CSS rules, catalog-key closure (no new keys) and source
// hygiene (no hardcoded copy, direct I/O, status writes or unscoped CSS).
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import {
  PAGE_SETUP_OPTION_ROWS,
  PLOT_OPTION_MUTUAL_EXCLUSIONS,
  PLOT_OPTION_ROWS,
  PLOT_ORIENTATION_ROWS,
  PLOT_SCALE_PRESETS,
  PLOT_UNAVAILABLE_KEY,
  plotOptionsRespectExclusions,
  plotOrientationRotation,
  plotScaleSelection,
  plotUpsideDownRotation,
} from '../src/cad/plot-dialog.ts';
import {
  PLOT_AREA_OPTIONS,
  plotPrintableInset,
} from '../src/cad/plot-area.ts';
import {
  PLOT_PAPER_CATALOG,
  PLOT_PAPER_CUSTOM_VALUE,
  PLOT_PAPER_PREVIEW_MAX_HEIGHT,
  PLOT_PAPER_PREVIEW_MAX_WIDTH,
  PLOT_PAPER_STORED_VALUE,
  plotPaperCatalogOptionValue,
  plotPaperPreviewGeometry,
  plotPaperSelectState,
} from '../src/cad/plot-paper-catalog.ts';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');

const CJK = /[\u3400-\u4dbf\u4e00-\u9fff\u3000-\u303f\uff00-\uffef]/;
const PRODUCT = /\b(?:AutoCAD|Revit|YACR|SolidWorks|ArchiCAD|2024)\b/i;
const DEV_NOTE = /\b(?:TODO|FIXME|XXX)\b/;
const DIRECT_IO = /\b(?:fetch|XMLHttpRequest|localStorage|sessionStorage|indexedDB|WebSocket)\b|@tauri-apps|node:fs|\breadFile\b|\bwriteFile\b/;
const STATUS_WRITE = /shell\.status(?:\.[A-Za-z0-9_]+)?\s*(?:=(?!=)|\+\+|--)/;
const COMMAND_CHANNEL = /\b(?:invoke|cad_command|submitCommand|admitCommandText|useShell|readPageSetupLibrary|writePdfLayersPreference)\b/;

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

function quotedKeys(source) {
  return [...new Set(
    [...source.matchAll(/['"]((?:plot_dialog|page_setup)\.[A-Za-z0-9_.]+)['"]/g)].map(match => match[1]),
  )].sort();
}

function slice(source, startNeedle, endNeedle) {
  const start = source.indexOf(startNeedle);
  assert.ok(start >= 0, `missing ${startNeedle}`);
  const end = source.indexOf(endNeedle, start + startNeedle.length);
  assert.ok(end > start, `missing ${endNeedle} after ${startNeedle}`);
  return source.slice(start, end);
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

function assertBoxFinite(box, label) {
  for (const key of ['x', 'y', 'width', 'height']) {
    assert.ok(Number.isFinite(box[key]), `${label}.${key} is finite`);
  }
}

function assertLineFinite(line, label) {
  for (const key of ['x1', 'y1', 'x2', 'y2']) {
    assert.ok(Number.isFinite(line[key]), `${label}.${key} is finite`);
  }
}

test('plot options keep the real fixed truths, pending rows and Page Setup subset', () => {
  assert.deepEqual(PLOT_OPTION_ROWS.map(row => row.id), [
    'plot_in_background',
    'plot_object_lineweights',
    'plot_transparency',
    'plot_with_plot_styles',
    'plot_paperspace_last',
    'hide_paperspace_objects',
    'plot_stamp_on',
    'save_changes_to_layout',
  ]);
  const byId = Object.fromEntries(PLOT_OPTION_ROWS.map(row => [row.id, row]));
  assert.equal(byId.plot_in_background.checked, false);
  assert.equal(byId.plot_object_lineweights.checked, true);
  assert.equal(byId.plot_transparency.checked, true);
  assert.equal(byId.plot_with_plot_styles.checked, false);
  for (const id of ['plot_paperspace_last', 'hide_paperspace_objects', 'plot_stamp_on', 'save_changes_to_layout']) {
    assert.equal(byId[id].checked, null, `${id} is pending, not a guessed default`);
  }
  assert.deepEqual(PAGE_SETUP_OPTION_ROWS.map(row => row.id), [
    'plot_object_lineweights',
    'plot_transparency',
    'plot_with_plot_styles',
    'plot_paperspace_last',
    'hide_paperspace_objects',
  ]);
  assert.equal(PAGE_SETUP_OPTION_ROWS.length, 5);
  assert.equal(PAGE_SETUP_OPTION_ROWS.some(row => row.id === 'plot_in_background'), false);
  assert.equal(PAGE_SETUP_OPTION_ROWS.some(row => row.id === 'plot_stamp_on'), false);
  assert.equal(PAGE_SETUP_OPTION_ROWS.some(row => row.id === 'save_changes_to_layout'), false);

  for (const row of [...PLOT_OPTION_ROWS, ...PAGE_SETUP_OPTION_ROWS]) {
    assert.ok(row.checked === null || typeof row.checked === 'boolean', row.id);
    for (const catalog of [zh, en]) {
      assert.equal(typeof catalog[row.labelKey], 'string', `missing ${row.labelKey}`);
      assert.equal(typeof catalog[row.reasonKey], 'string', `missing ${row.reasonKey}`);
      assert.ok(catalog[row.labelKey].trim().length > 0, `empty ${row.labelKey}`);
      assert.ok(catalog[row.reasonKey].trim().length > 0, `empty ${row.reasonKey}`);
    }
  }
  assert.equal(plotOptionsRespectExclusions(PLOT_OPTION_ROWS), true);
  const conflict = PLOT_OPTION_ROWS.map(row => (
    row.id === 'plot_with_plot_styles' ? { ...row, checked: true } : row
  ));
  assert.equal(plotOptionsRespectExclusions(conflict), false);
  for (const rule of PLOT_OPTION_MUTUAL_EXCLUSIONS) {
    assert.ok(byId[rule.id], `unknown exclusion id ${rule.id}`);
    for (const id of rule.excludes) assert.ok(byId[id], `unknown excluded id ${id}`);
  }
});

test('scale and orientation helpers preserve real quarter turns and presets', () => {
  assert.ok(PLOT_SCALE_PRESETS.includes('1:1'));
  assert.equal(plotScaleSelection('1:1'), '1:1');
  assert.equal(plotScaleSelection(' 1:2 '), '1:2');
  assert.equal(plotScaleSelection('2:1'), 'custom');
  assert.equal(plotScaleSelection(''), 'custom');
  assert.equal(plotScaleSelection(undefined), 'custom');
  assert.equal(plotOrientationRotation('portrait', false), '0');
  assert.equal(plotOrientationRotation('portrait', true), '180');
  assert.equal(plotOrientationRotation('landscape', false), '90');
  assert.equal(plotOrientationRotation('landscape', true), '270');
  assert.equal(plotUpsideDownRotation(0, true), '180');
  assert.equal(plotUpsideDownRotation(90, true), '270');
  assert.equal(plotUpsideDownRotation(180, false), '0');
  assert.equal(plotUpsideDownRotation(270, false), '90');
  assert.equal(plotUpsideDownRotation(45, true), '180');
  assert.deepEqual(PLOT_ORIENTATION_ROWS.map(row => row.id), ['portrait', 'landscape']);
  for (const row of PLOT_ORIENTATION_ROWS) {
    for (const catalog of [zh, en]) {
      assert.equal(typeof catalog[row.labelKey], 'string', row.labelKey);
      assert.ok(catalog[row.labelKey].trim().length > 0, row.labelKey);
    }
  }
  for (const option of PLOT_AREA_OPTIONS) {
    for (const catalog of [zh, en]) {
      assert.equal(typeof catalog[option.labelKey], 'string', option.labelKey);
      assert.ok(catalog[option.labelKey].trim().length > 0, option.labelKey);
    }
  }
});

test('PlotOptionsGroup renders read-only truth/pending rows with an accessible reason', async () => {
  const group = stripComments(await readModule('components/PlotOptionsGroup.tsx'));
  assert.ok(group.includes('rows = PLOT_OPTION_ROWS'));
  assert.ok(group.includes("idPrefix = 'plot-dialog'"));
  assert.ok(group.includes('rows.map(row => {'));
  assert.ok(group.includes('const reasonId = `${idPrefix}-plot-option-reason-${row.id}`;'));
  assert.ok(group.includes('aria-describedby={reasonId}'));
  assert.ok(group.includes('className="sr-only"'));
  assert.ok(group.includes('t(row.labelKey)'));
  assert.ok(group.includes('t(row.reasonKey)'));
  assert.ok(group.includes("title={t(row.reasonKey)}"));
  assert.ok(group.includes('data-testid={`plot-option-${row.id}`}'));
  assert.ok(group.includes("data-state={row.checked === null ? 'pending' : 'fixed'}"));
  assert.ok(group.includes("data-real={row.checked === null ? undefined : 'true'}"));
  assert.ok(group.includes('type="checkbox"'));
  assert.ok(group.includes('checked={row.checked === true}'));
  assert.ok(group.includes('readOnly'));
  assert.ok(group.includes('disabled'));
  assert.ok(group.includes('aria-labelledby={`${idPrefix}-plot-options-heading`}'));
  assert.equal(group.includes('onClick'), false);
  assert.equal(group.includes('onChange'), false);
  assert.equal(group.includes('defaultChecked'), false);
  assert.equal(group.includes('defaultValue'), false);
});

test('shared sections keep stored-field callbacks, disabled truth and accessible labels', async () => {
  const sections = stripComments(await readModule('components/PlotLayoutSections.tsx'));
  const paper = stripComments(await readModule('components/paper-view.tsx'));

  const offset = slice(sections, 'export function PlotPlotOffsetSection', 'export interface PlotScaleSectionProps');
  assert.ok(offset.includes('aria-labelledby={`${idPrefix}-plot-offset-heading`}'));
  assert.ok(offset.includes("htmlFor={`${idPrefix}-offset-x`}"));
  assert.ok(offset.includes("htmlFor={`${idPrefix}-offset-y`}"));
  assert.equal(offset.includes('type="checkbox"'), true);
  assert.ok(offset.includes('disabled'));
  assert.ok(offset.includes('readOnly'));
  assert.ok(offset.includes('title={t(PLOT_UNAVAILABLE_KEY)}'));
  assert.equal(offset.includes('onClick'), false);
  assert.equal(offset.includes('onChange'), false);
  assert.equal(offset.includes('defaultChecked'), false);

  const scale = slice(sections, 'export function PlotScaleSection', 'export interface PlotShadedSectionProps');
  assert.ok(scale.includes('aria-labelledby={`${idPrefix}-plot-scale-heading`}'));
  assert.ok(scale.includes('plotScaleSelection(values.scale)'));
  assert.ok(scale.includes('PLOT_SCALE_PRESETS.map(preset =>'));
  assert.ok(scale.includes("if (event.target.value !== 'custom') onChange('scale', event.target.value);"));
  assert.ok(scale.includes("onChange('scale', `${event.target.value}:${denominator}`)"));
  assert.ok(scale.includes("onChange('scale', `${numerator}:${event.target.value}`)"));
  assert.ok(scale.includes('disabled={!enabled}'));
  assert.ok(scale.includes('title={disabledTitle}'));
  assert.ok(scale.includes('<output className="plot-dialog__value" data-real="true">{scaleLabel}</output>'));
  assert.ok(scale.includes("t('plot_dialog.paper_none')"));
  assert.ok(scale.includes("t('plot_dialog.field.fit_to_paper')"));
  assert.ok(scale.includes("t('plot_dialog.field.scale_lineweights')"));
  assert.ok(scale.includes("t('page_setup.scale')"));
  assert.ok(scale.includes("t('plot_dialog.field.scale')"));

  const shaded = slice(sections, 'export function PlotShadedSection', 'export interface PlotOrientationSectionProps');
  assert.ok(shaded.includes('aria-labelledby={`${idPrefix}-shaded-heading`}'));
  assert.ok(shaded.includes('disabled'));
  assert.ok(shaded.includes('title={t(PLOT_UNAVAILABLE_KEY)}'));
  assert.ok(shaded.includes('readOnly'));
  assert.equal(shaded.includes('onClick'), false);
  assert.equal(shaded.includes('onChange'), false);
  assert.equal(shaded.includes('defaultChecked'), false);

  const orientation = slice(sections, 'export function PlotOrientationSection', 'export interface PlotPaperView');
  assert.ok(orientation.includes('aria-labelledby={`${idPrefix}-orientation-heading`}'));
  assert.ok(orientation.includes('PLOT_ORIENTATION_ROWS.map(row =>'));
  assert.ok(orientation.includes('type="radio"'));
  assert.ok(orientation.includes('name={`${idPrefix}-orientation`}'));
  assert.ok(orientation.includes('checked={orientation === row.id}'));
  assert.ok(orientation.includes('disabled={!enabled}'));
  assert.ok(orientation.includes('onChange={() => onChange(\'rotation\', plotOrientationRotation(row.id, upsideDown))}'));
  assert.ok(orientation.includes('checked={upsideDown}'));
  assert.ok(orientation.includes('onChange={event => onChange(\'rotation\', plotUpsideDownRotation(rotation ?? 0, event.target.checked))}'));
  assert.ok(orientation.includes("t('plot_dialog.orientation_none')"));
  assert.ok(orientation.includes('aria-hidden="true"'));

  const paperSize = slice(paper, 'export function PlotPaperSizeSection', 'export interface PlotPlotAreaSectionProps');
  assert.ok(paperSize.includes('aria-labelledby={`${idPrefix}-paper-size-heading`}'));
  assert.ok(paperSize.includes('plotPaperSelectState('));
  assert.ok(paperSize.includes('PLOT_PAPER_CUSTOM_VALUE'));
  assert.ok(paperSize.includes('PLOT_PAPER_STORED_VALUE'));
  assert.ok(paperSize.includes('selectPaper(event.target.value)'));
  assert.ok(paperSize.includes("onChange('paperName', next.name)"));
  assert.ok(paperSize.includes("onChange('width', String(next.width))"));
  assert.ok(paperSize.includes("onChange('height', String(next.height))"));
  assert.ok(paperSize.includes('aria-label={t(\'plot_dialog.group.paper_size\')}'));
  assert.ok(paperSize.includes('aria-label={t(\'page_setup.paper_name\')}'));
  assert.ok(paperSize.includes('aria-label={t(\'page_setup.width\')}'));
  assert.ok(paperSize.includes('aria-label={t(\'page_setup.height\')}'));
  assert.ok(paperSize.includes('disabled={!enabled}'));
  assert.ok(paperSize.includes('title={disabledTitle}'));
  assert.ok(paperSize.includes('role="status"'));
  assert.ok(paperSize.includes('autoComplete="off"'));
  assert.ok(paperSize.includes('spellCheck={false}'));

  const area = slice(paper, 'export function PlotPlotAreaSection', 'export interface PlotPlotOffsetSectionProps');
  assert.ok(area.includes('aria-labelledby={`${idPrefix}-plot-area-heading`}'));
  assert.ok(area.includes('PLOT_AREA_OPTIONS.map(option =>'));
  assert.ok(area.includes('plotAreaFromToken(event.target.value)'));
  assert.ok(area.includes('plotAreaOptionEnabled(next)'));
  assert.ok(area.includes('disabled={disabled}'));
  assert.ok(area.includes('disabled={!option.enabled}'));
  assert.ok(area.includes('title={disabled ? disabledTitle : undefined}'));
  assert.ok(area.includes('onChange={event =>'));

  const printer = slice(paper, 'export function PlotPrinterSection', 'export interface PlotPaperSizeSectionProps');
  assert.ok(printer.includes('aria-labelledby={`${idPrefix}-printer-heading`}'));
  assert.ok(printer.includes("deviceText = device ?? t('plot_dialog.value.none')"));
  assert.ok(printer.includes("plotPaperPreviewGeometry(previewWidth, previewHeight, paper.printableInset ?? null)"));
  assert.ok(printer.includes('checked={plotToFile.checked}'));
  assert.ok(printer.includes('readOnly'));
  assert.ok(printer.includes('disabled'));
  assert.ok(printer.includes('disabled={!pdfEntry.enabled}'));
  assert.ok(printer.includes('onClick={() => { pdfEntry.onOpen(); }}'));
  assert.equal((printer.match(/onClick=/g) ?? []).length, 1);
  assert.equal(printer.includes('onChange'), false);
  assert.equal(printer.includes('defaultChecked'), false);

  const preview = slice(paper, 'function PaperPreview', 'export function PlotPrinterSection');
  assert.ok(preview.includes('viewBox="0 0 96 88"'));
  assert.ok(preview.includes('aria-hidden="true"'));
  assert.ok(preview.includes('const arrowId = `${idPrefix}-paper-arrow`;'));
  assert.ok(preview.includes('data-testid={`${idPrefix}-paper-preview`}'));
  assert.ok(preview.includes('plot-dialog__paper-sheet'));
  assert.ok(preview.includes('plot-dialog__paper-printable'));
  assert.ok(preview.includes('geometry.printArea !== null'));
  assert.ok(preview.includes("t('plot_dialog.paper_preview_width'"));
  assert.ok(preview.includes("t('plot_dialog.paper_preview_height'"));
  assert.ok(preview.includes('formatPlotPreviewNumber(width)'));
  assert.ok(preview.includes('formatPlotPreviewNumber(height)'));

  // `readModule` folds the split paper-view piece into PlotLayoutSections and
  // strips the import/export scaffold, so the logical module keeps the three
  // exported section functions in piece order.
  assert.ok(sections.includes('export function PlotPaperSizeSection'));
  assert.ok(sections.includes('export function PlotPlotAreaSection'));
  assert.ok(sections.includes('export function PlotPrinterSection'));
});

test('paper preview keeps aspect ratio, orientation, bounds and real margins', () => {
  const sizes = [
    [210, 297], [297, 210], [841, 1189], [864, 1118],
    [100, 100], [10, 1000], [1000, 10], [1, 1],
  ];
  for (const [width, height] of sizes) {
    const geometry = plotPaperPreviewGeometry(width, height);
    assert.ok(geometry, `${width}x${height}: geometry`);
    assertBoxFinite(geometry.sheet, `${width}x${height} sheet`);
    assertLineFinite(geometry.widthLine, `${width}x${height} widthLine`);
    assertLineFinite(geometry.heightLine, `${width}x${height} heightLine`);
    assert.ok(Math.abs(geometry.sheet.width / geometry.sheet.height - width / height) < 1e-9);
    assert.ok(geometry.sheet.width <= PLOT_PAPER_PREVIEW_MAX_WIDTH + 1e-9);
    assert.ok(geometry.sheet.height <= PLOT_PAPER_PREVIEW_MAX_HEIGHT + 1e-9);
    assert.ok(geometry.sheet.x >= 4);
    assert.ok(geometry.sheet.y >= 14);
    assert.ok(geometry.sheet.x + geometry.sheet.width <= 68 + 1e-9);
    assert.ok(geometry.sheet.y + geometry.sheet.height <= 82 + 1e-9);
    const fill = Math.max(
      geometry.sheet.width / PLOT_PAPER_PREVIEW_MAX_WIDTH,
      geometry.sheet.height / PLOT_PAPER_PREVIEW_MAX_HEIGHT,
    );
    assert.ok(Math.abs(fill - 1) < 1e-9, `${width}x${height} fills one preview bound`);
    assert.equal(geometry.widthLine.y1, geometry.widthLine.y2);
    assert.ok(geometry.widthLine.y1 < geometry.sheet.y);
    assert.equal(geometry.heightLine.x1, geometry.heightLine.x2);
    assert.ok(geometry.heightLine.x1 > geometry.sheet.x + geometry.sheet.width);
    assert.equal(geometry.printArea, null);
  }
  const portrait = plotPaperPreviewGeometry(210, 297);
  const landscape = plotPaperPreviewGeometry(297, 210);
  assert.ok(portrait.sheet.height > portrait.sheet.width);
  assert.ok(landscape.sheet.width > landscape.sheet.height);
  assert.ok(Math.abs(portrait.sheet.width / portrait.sheet.height - 210 / 297) < 1e-9);
  assert.ok(Math.abs(landscape.sheet.width / landscape.sheet.height - 297 / 210) < 1e-9);
  assert.ok(Math.abs(landscape.sheet.width - PLOT_PAPER_PREVIEW_MAX_WIDTH) < 1e-9);

  for (const [width, height] of [
    [Number.NaN, 297], [297, Number.NaN], [0, 297], [-210, 297],
    [210, -297], [Infinity, 297], [210, -Infinity],
    [Number.MIN_VALUE, Number.MIN_VALUE],
    [Number.MAX_VALUE, Number.MIN_VALUE],
    [Number.MIN_VALUE, Number.MAX_VALUE],
  ]) {
    assert.equal(plotPaperPreviewGeometry(width, height), null, `${width}x${height} is not drawable`);
  }

  const inset = { left: 5, top: 10, right: 8, bottom: 6 };
  const printable = plotPaperPreviewGeometry(210, 297, inset);
  assert.ok(printable && printable.printArea);
  const area = printable.printArea;
  assertBoxFinite(area, 'printArea');
  assert.ok(area.x > printable.sheet.x);
  assert.ok(area.y > printable.sheet.y);
  assert.ok(area.width < printable.sheet.width);
  assert.ok(area.height < printable.sheet.height);
  assert.ok(area.x + area.width < printable.sheet.x + printable.sheet.width);
  assert.ok(area.y + area.height < printable.sheet.y + printable.sheet.height);
  assert.ok(Math.abs(area.x - (printable.sheet.x + (5 / 210) * printable.sheet.width)) < 1e-9);
  assert.ok(Math.abs(area.y - (printable.sheet.y + (10 / 297) * printable.sheet.height)) < 1e-9);
  assert.equal(plotPaperPreviewGeometry(210, 297, null)?.printArea, null);
  const full = plotPaperPreviewGeometry(210, 297, { left: 0, top: 0, right: 0, bottom: 0 });
  assert.ok(full?.printArea);
  assert.equal(full.printArea.x, full.sheet.x);
  assert.equal(full.printArea.y, full.sheet.y);
  assert.equal(full.printArea.width, full.sheet.width);
  assert.equal(full.printArea.height, full.sheet.height);
  for (const bad of [
    { left: -1, top: 0, right: 0, bottom: 0 },
    { left: 0, top: Number.NaN, right: 0, bottom: 0 },
    { left: 0, top: 0, right: Infinity, bottom: 0 },
    { left: 105, top: 0, right: 105, bottom: 0 },
    { left: 0, top: 150, right: 0, bottom: 147 },
  ]) {
    assert.equal(plotPaperPreviewGeometry(210, 297, bad)?.printArea, null, JSON.stringify(bad));
  }

  assert.equal(plotPrintableInset(null), null);
  assert.equal(plotPrintableInset(undefined), null);
  assert.equal(plotPrintableInset({ left: 0, top: 0, right: 0, bottom: 0 }), null);
  assert.equal(plotPrintableInset({ left: -1, top: 0, right: 0, bottom: 0 }), null);
  assert.deepEqual(plotPrintableInset(inset), inset);
});

test('paper size select keeps catalog, stored and custom choices honest', () => {
  const customLabel = 'Custom...';
  const standard = plotPaperSelectState({ name: 'ISO A4', width: '210', height: '297' }, customLabel);
  assert.equal(standard.match?.name, 'ISO A4');
  assert.equal(standard.selected, plotPaperCatalogOptionValue(standard.match));
  assert.equal(standard.showInputs, false);
  const unknown = plotPaperSelectState({ name: 'Plot A3', width: '420', height: '297' }, customLabel);
  assert.equal(unknown.match, null);
  assert.equal(unknown.selected, PLOT_PAPER_STORED_VALUE);
  assert.equal(unknown.showInputs, true);
  const invalid = plotPaperSelectState({ name: 'ISO A4', width: 'abc', height: '297' }, customLabel);
  assert.equal(invalid.match, null);
  assert.equal(invalid.showInputs, true);
  const custom = plotPaperSelectState({
    name: 'ISO A4', width: '210', height: '297', custom: true,
  }, customLabel);
  assert.equal(custom.selected, PLOT_PAPER_CUSTOM_VALUE);
  assert.equal(custom.showInputs, true);
  assert.equal(custom.options.some(option => option.value === PLOT_PAPER_CUSTOM_VALUE), true);
  assert.equal(PLOT_PAPER_CATALOG.some(entry => entry.name === 'ISO A4'), true);
});

test('aux components add no catalog keys, direct I/O, status writes or hardcoded copy', async () => {
  const tsxFiles = [
    'components/PlotOptionsGroup.tsx',
    'components/PlotLayoutSections.tsx',
    'components/paper-view.tsx',
  ];
  const sources = {};
  for (const file of tsxFiles) {
    const raw = await readModule(file);
    const code = stripComments(raw);
    sources[file] = code;
    assert.equal(CJK.test(raw), false, `${file}: hardcoded CJK`);
    assert.equal(PRODUCT.test(raw), false, `${file}: product name`);
    assert.equal(DEV_NOTE.test(raw), false, `${file}: development note marker`);
    assert.equal(DIRECT_IO.test(code), false, `${file}: direct I/O or storage`);
    assert.equal(COMMAND_CHANNEL.test(code), false, `${file}: extra command/I/O channel`);
    assert.equal(STATUS_WRITE.test(code), false, `${file}: shell.status write`);
    assert.equal(code.includes('setShell'), false, `${file}: shell store mutation`);
  }

  const css = await readModule('components/plot-dialog.css');
  assert.equal(CJK.test(css), false, 'plot-dialog.css: hardcoded CJK');
  assert.equal(PRODUCT.test(stripComments(css)), false, 'plot-dialog.css: product name');
  assert.equal(DEV_NOTE.test(css), false, 'plot-dialog.css: development note marker');
  assert.equal(/@import\b/.test(css), false, 'plot-dialog.css: no external imports');
  assert.equal(/url\(/.test(css), false, 'plot-dialog.css: no external URLs');

  const keys = new Set([
    PLOT_UNAVAILABLE_KEY,
    'plot_dialog.plot_to_file_unavailable',
    'plot_dialog.pending.no_page_setup',
    ...literalKeys(sources['components/PlotOptionsGroup.tsx']),
    ...literalKeys(sources['components/PlotLayoutSections.tsx']),
    ...literalKeys(sources['components/paper-view.tsx']),
    ...quotedKeys(sources['components/PlotOptionsGroup.tsx']),
    ...quotedKeys(sources['components/PlotLayoutSections.tsx']),
    ...quotedKeys(sources['components/paper-view.tsx']),
  ]);
  for (const row of [...PLOT_OPTION_ROWS, ...PAGE_SETUP_OPTION_ROWS]) {
    keys.add(row.labelKey);
    keys.add(row.reasonKey);
  }
  for (const row of PLOT_ORIENTATION_ROWS) keys.add(row.labelKey);
  for (const option of PLOT_AREA_OPTIONS) keys.add(option.labelKey);
  assert.ok(keys.size > 0);
  const allowed = ['plot_dialog.', 'page_setup.'];
  for (const key of keys) {
    assert.ok(allowed.some(prefix => key.startsWith(prefix)), `unexpected key namespace ${key}`);
    for (const catalog of [zh, en]) {
      assert.equal(typeof catalog[key], 'string', `missing catalog key ${key}`);
      assert.ok(catalog[key].trim().length > 0, `empty catalog key ${key}`);
    }
  }
});

test('stylesheet stays scoped, reaches 22px touch targets and guards narrow windows', async () => {
  const css = await readModule('components/plot-dialog.css');
  for (const selector of selectorsOf(css)) {
    assert.ok(
      selector.startsWith('.plot-dialog') || selector.startsWith('.page-setup__name')
        || selector.startsWith('.pdf-options'),
      `out-of-scope selector ${selector}`,
    );
  }
  const card = declarationsFor(css, '.plot-dialog');
  assert.equal(card.width, 'min(745px, calc(100vw - 32px))');
  assert.ok(css.includes('max-height: min(557px, calc(100vh - 32px));'));
  assert.ok(css.includes('max-height: min(557px, calc(100dvh - 32px));'));
  assert.equal(card.overflow, 'hidden');
  const body = declarationsFor(css, '.plot-dialog__body');
  assert.equal(body['min-height'], '0');
  assert.equal(body['overflow-y'], 'auto');
  assert.equal(body['overscroll-behavior'], 'contain');
  assert.ok(css.includes('@media (max-width: 680px)'));
  assert.ok(css.includes('.plot-dialog__columns { grid-template-columns: minmax(0, 1fr); }'));
  assert.ok(css.includes('.plot-dialog__printer-grid { grid-template-columns: minmax(0, 1fr); }'));
  assert.equal(declarationsFor(css, '.plot-dialog__footer')['flex-wrap'], 'wrap');
  assert.ok(css.includes('.plot-dialog__feedback { flex: 1 1 100%; max-width: 100%; text-align: left; }'));

  const preview = declarationsFor(css, '.plot-dialog__paper-preview');
  assert.equal(preview['min-width'], '0');
  assert.equal(preview['max-width'], '100%');
  assert.equal(preview.width, '100px');
  const previewSvg = declarationsFor(css, '.plot-dialog__paper-preview-svg');
  assert.equal(previewSvg['max-width'], '100%');
  assert.equal(previewSvg.width, '96px');
  assert.equal(previewSvg.height, '88px');
  assert.equal(declarationsFor(css, '.plot-dialog__printer-preview')['min-width'], '0');

  const touch = [
    ['.plot-dialog .ui-button', 'min-height'],
    ['.plot-dialog .ui-icon-button', 'min-width'],
    ['.plot-dialog .ui-icon-button', 'min-height'],
    ['.plot-dialog__head .ui-icon-button', 'min-width'],
    ['.plot-dialog__head .ui-icon-button', 'min-height'],
    ['.plot-dialog__footer .ui-button', 'min-height'],
    ['.plot-dialog__check', 'min-height'],
    ['.plot-dialog__radio', 'min-height'],
    ['.plot-dialog__control', 'min-height'],
  ];
  for (const [selector, property] of touch) {
    const value = px(declarationsFor(css, selector)[property]);
    assert.ok(value >= 22, `${selector} ${property} >= 22px, got ${value}`);
  }
});
