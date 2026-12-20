// PDF Options dialog (opened from the Plot dialog's `PDF Options...` button):
// the nine read-only rows, the entry context (Plot to file only), the dialog
// component wiring and bilingual catalog. Also pins that DWF/DWFx stay explicit
// refusals instead of becoming a disguised PDF target.
import test from 'node:test';
import assert from 'node:assert/strict';
import { HOST_NAMES, readCatalog, readModule } from './helpers.ts';
import {
  admitCommandText,
  commandById,
  setCommandCatalog,
} from '../src/commands/commands.ts';
import { ARGUMENT_COMMANDS } from '../src/commands/gating.ts';
import { PLOT_FORMATS } from '../src/options/options-tables.ts';
import {
  PDF_OPTIONS_GROUPS,
  PDF_OPTIONS_MODEL,
  PDF_OPTIONS_ROWS,
  PDF_OPTIONS_STATE_KEYS,
  pdfOptionRow,
  pdfOptionsEntry,
} from '../src/cad/pdf-options.ts';
import * as pdfOptions from '../src/cad/pdf-options.ts';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');
const CJK = /[\u3400-\u4dbf\u4e00-\u9fff\u3000-\u303f\uff00-\uffef]/;
const PRODUCT_NAME = /AutoCAD|2024/i;

test('the pdf-options module exports every symbol its consumers import', () => {
  const expected = [
    'PDF_OPTIONS_MODEL', 'PDF_OPTIONS_STATE_KEYS', 'PDF_OPTION_GROUPS',
    'PDF_OPTION_ROWS', 'pdfOptionRow', 'pdfOptionsEntry',
  ];
  assert.deepEqual(Object.keys(pdfOptions).sort(), [...expected].sort());
  for (const name of expected) {
    assert.notEqual(pdfOptions[name], undefined, `${name} must be a runtime export`);
  }
  assert.equal(typeof pdfOptions.PDF_OPTIONS_MODEL, 'object');
  assert.equal(typeof pdfOptions.PDF_OPTIONS_STATE_KEYS, 'object');
  assert.equal(Array.isArray(pdfOptions.PDF_OPTION_GROUPS), true);
  assert.equal(Array.isArray(pdfOptions.PDF_OPTION_ROWS), true);
  assert.equal(typeof pdfOptions.pdfOptionRow, 'function');
  assert.equal(typeof pdfOptions.pdfOptionsEntry, 'function');
});

test('the nine PDF Options rows are pinned in order with fixed truth, n/a and pending reasons', () => {
  assert.equal(PDF_OPTIONS_ROWS.length, 9);
  assert.deepEqual(PDF_OPTIONS_ROWS.map(row => row.id), [
    'show_results_in_viewer', 'vector_quality', 'raster_image_quality', 'merge_control',
    'include_layer_information', 'include_hyperlinks', 'create_bookmarks',
    'capture_fonts', 'convert_all_text_to_geometry',
  ]);
  assert.deepEqual(PDF_OPTIONS_GROUPS.map(group => [group.id, group.rows.length]), [
    ['general', 1], ['quality', 3], ['data', 5],
  ]);
  assert.deepEqual(PDF_OPTIONS_MODEL.rows, PDF_OPTIONS_ROWS);
  assert.equal(PDF_OPTIONS_MODEL.titleKey, 'pdf_options.title');
  assert.equal(PDF_OPTIONS_MODEL.contextNoteKey, 'pdf_options.context_note');
  assert.equal(PDF_OPTIONS_MODEL.closeKey, 'pdf_options.close');
  assert.deepEqual(Object.keys(PDF_OPTIONS_STATE_KEYS), ['fixed', 'not_applicable', 'pending']);

  // Convert all text to geometry is fixed on; the PDF writer has no font
  // resource and reports unshaped text instead of embedding a font.
  const converter = pdfOptionRow('convert_all_text_to_geometry');
  assert.equal(converter.state, 'fixed');
  assert.equal(converter.checked, true);
  assert.equal(converter.valueKey, null);
  assert.equal(converter.reasonKey, 'pdf_options.reason.text_to_geometry');

  // Capture fonts is not applicable because all text is already geometry.
  const capture = pdfOptionRow('capture_fonts');
  assert.equal(capture.state, 'not_applicable');
  assert.equal(capture.checked, null);
  assert.equal(capture.valueKey, null);
  assert.equal(capture.reasonKey, 'pdf_options.reason.capture_fonts_na');

  // Merge control is fixed to Overwrite (lines overwrite).
  const merge = pdfOptionRow('merge_control');
  assert.equal(merge.state, 'fixed');
  assert.equal(merge.checked, null);
  assert.equal(merge.valueKey, 'pdf_options.value.lines_overwrite');
  assert.equal(en[merge.valueKey], 'Lines overwrite');
  assert.equal(zh[merge.valueKey], '直线覆盖');
  assert.equal(merge.reasonKey, 'pdf_options.reason.merge_overwrite');

  // Everything else is pending with its own reason, never a fake editable value.
  for (const id of [
    'show_results_in_viewer', 'vector_quality', 'raster_image_quality',
    'include_layer_information', 'include_hyperlinks', 'create_bookmarks',
  ]) {
    const row = pdfOptionRow(id);
    assert.equal(row.state, 'pending', id);
    assert.equal(row.checked, null, id);
    assert.equal(row.valueKey, null, id);
  }
  assert.equal(pdfOptionRow('missing'), null);

  for (const row of PDF_OPTIONS_ROWS) {
    assert.ok(zh[row.labelKey]?.length > 0, `zh-CN ${row.labelKey}`);
    assert.ok(en[row.labelKey]?.length > 0, `en ${row.labelKey}`);
    assert.ok(zh[row.reasonKey]?.length > 0, `zh-CN ${row.reasonKey}`);
    assert.ok(en[row.reasonKey]?.length > 20, `en ${row.reasonKey}`);
    assert.equal(PRODUCT_NAME.test(`${zh[row.reasonKey]} ${en[row.reasonKey]}`), false, row.id);
    if (row.valueKey !== null) {
      assert.ok(zh[row.valueKey]?.length > 0, `zh-CN ${row.valueKey}`);
      assert.ok(en[row.valueKey]?.length > 0, `en ${row.valueKey}`);
    }
  }
});

test('PDF Options opens only in the Plot-to-file context and needs a drawing', () => {
  assert.deepEqual(pdfOptionsEntry({ hasDocument: true, plotToFile: true }), {
    visible: true, enabled: true, pendingKey: null,
  });
  assert.deepEqual(pdfOptionsEntry({ hasDocument: false, plotToFile: true }), {
    visible: true, enabled: false, pendingKey: 'pdf_options.entry.no_document',
  });
  assert.deepEqual(pdfOptionsEntry({ hasDocument: true, plotToFile: false }), {
    visible: false, enabled: false, pendingKey: 'pdf_options.entry.not_plot_to_file',
  });
  assert.deepEqual(pdfOptionsEntry({ hasDocument: false, plotToFile: false }), {
    visible: false, enabled: false, pendingKey: 'pdf_options.entry.not_plot_to_file',
  });
  for (const key of ['pdf_options.entry.no_document', 'pdf_options.entry.not_plot_to_file']) {
    assert.ok(zh[key]?.length > 0, key);
    assert.ok(en[key]?.length > 0, key);
  }
});

test('PdfOptionsDialog is a read-only modal that reports every row with its reason', async () => {
  const dialog = await readModule('components/PdfOptionsDialog.tsx');
  assert.ok(dialog.includes('role="dialog"'));
  assert.ok(dialog.includes('aria-modal="true"'));
  assert.ok(dialog.includes('aria-labelledby="pdf-options-heading"'));
  assert.ok(dialog.includes('data-testid="pdf-options-dialog"'));
  assert.ok(dialog.includes("import './plot-dialog.css'"));
  assert.ok(dialog.includes('PDF_OPTIONS_MODEL.groups.map(group =>'));
  assert.ok(dialog.includes('group.rows.map(row =>'));
  assert.ok(dialog.includes('t(row.labelKey)'));
  assert.ok(dialog.includes('t(row.reasonKey)'));
  assert.ok(dialog.includes('t(stateKey)'));
  assert.ok(dialog.includes('PDF_OPTIONS_STATE_KEYS[row.state]'));
  assert.ok(dialog.includes('checked={row.checked === true}'));
  assert.ok(dialog.includes('readOnly'));
  assert.ok(dialog.includes('disabled'));
  assert.ok(dialog.includes('row.valueKey !== null'));
  assert.ok(dialog.includes('data-testid={`pdf-option-${row.id}`}'));
  assert.equal(dialog.includes('onChange'), false, 'no writable control');
  assert.equal(dialog.includes('defaultChecked'), false, 'no fake checked default');
  assert.equal(dialog.includes('invoke('), false, 'the dialog writes nothing');

  // Focus opens on Close and returns to the opener on unmount; Escape and
  // backdrop close only this nested dialog, and Tab stays inside its card.
  assert.ok(dialog.includes('closeRef.current?.focus({ preventScroll: true })'));
  assert.ok(dialog.includes('previousFocusRef.current'));
  assert.ok(dialog.includes("window.addEventListener('keydown', onKeyDown, true)"));
  assert.ok(dialog.includes('event.stopPropagation()'));
  assert.ok(dialog.includes('event.preventDefault()'));
  assert.ok(dialog.includes('onPointerDown={event => { if (event.target === event.currentTarget) onClose(); }}'));
  assert.ok(dialog.includes('onClick={onClose}'));
  assert.ok(dialog.includes('event.key !== \'Tab\''));
  assert.ok(dialog.includes('data-testid={`pdf-options-group-${group.id}`}'));
  assert.ok(dialog.includes('PDF_OPTIONS_MODEL.contextNoteKey'));
  assert.ok(dialog.includes('PDF_OPTIONS_MODEL.readOnlyNoteKey'));
  assert.equal(CJK.test(dialog), false, 'no hardcoded CJK in PdfOptionsDialog');
});

test('the PDF Options catalog is complete in both languages with no product name', () => {
  const keys = [
    'pdf_options.title', 'pdf_options.context_note', 'pdf_options.read_only_note',
    'pdf_options.close', 'pdf_options.group.quality', 'pdf_options.group.data',
    'pdf_options.state.fixed', 'pdf_options.state.not_applicable', 'pdf_options.state.pending',
    'pdf_options.option.show_results_in_viewer', 'pdf_options.option.vector_quality',
    'pdf_options.option.raster_image_quality', 'pdf_options.option.merge_control',
    'pdf_options.option.include_layer_information', 'pdf_options.option.include_hyperlinks',
    'pdf_options.option.create_bookmarks', 'pdf_options.option.capture_fonts',
    'pdf_options.option.convert_all_text_to_geometry',
    'pdf_options.value.lines_overwrite',
    'pdf_options.reason.show_results_pending', 'pdf_options.reason.vector_quality_pending',
    'pdf_options.reason.raster_image_quality_pending', 'pdf_options.reason.merge_overwrite',
    'pdf_options.reason.layers_pending', 'pdf_options.reason.hyperlinks_pending',
    'pdf_options.reason.bookmarks_pending', 'pdf_options.reason.capture_fonts_na',
    'pdf_options.reason.text_to_geometry',
    'pdf_options.entry.not_plot_to_file', 'pdf_options.entry.no_document',
  ];
  assert.equal(keys.length, 30);
  for (const key of keys) {
    assert.equal(typeof zh[key], 'string', `zh-CN ${key}`);
    assert.equal(typeof en[key], 'string', `en ${key}`);
    assert.ok(zh[key].trim().length > 0, `zh-CN empty ${key}`);
    assert.ok(en[key].trim().length > 0, `en empty ${key}`);
    const zhPlaceholders = [...zh[key].matchAll(/\{([A-Za-z_][A-Za-z0-9_]*)\}/g)].map(m => m[1]).sort();
    const enPlaceholders = [...en[key].matchAll(/\{([A-Za-z_][A-Za-z0-9_]*)\}/g)].map(m => m[1]).sort();
    assert.deepEqual(zhPlaceholders, enPlaceholders, key);
    assert.equal(PRODUCT_NAME.test(zh[key]), false, `zh-CN ${key} names the product`);
    assert.equal(PRODUCT_NAME.test(en[key]), false, `en ${key} names the product`);
  }
  assert.equal(en['pdf_options.title'], 'PDF Options');
  assert.equal(en['pdf_options.option.convert_all_text_to_geometry'], 'Convert all text to geometry');
  assert.equal(en['pdf_options.option.capture_fonts'], 'Capture fonts used in the drawing');
  assert.equal(en['pdf_options.option.merge_control'], 'Merge control');
  assert.equal(en['pdf_options.option.include_layer_information'], 'Include layer information');
  assert.equal(en['pdf_options.option.include_hyperlinks'], 'Include hyperlinks');
  assert.equal(en['pdf_options.option.create_bookmarks'], 'Create bookmarks');
  assert.equal(en['pdf_options.option.show_results_in_viewer'], 'Show results in viewer');
  // No stray keys outside the pinned model either.
  for (const locale of [zh, en]) {
    const pdfKeys = Object.keys(locale).filter(key => key.startsWith('pdf_options.'));
    assert.deepEqual(pdfKeys.sort(), [...keys].sort());
  }
});

test('DWF/DWFx stay explicit refusals and are never a disguised PDF target', () => {
  setCommandCatalog(HOST_NAMES);
  const loaded = {
    documentLabel: 'fixture.dwg', entityCount: 3, loading: false,
    canOpen: true, canNew: true, canSave: true, canPlot: true, canFit: true,
  };
  for (const token of ['DWF', 'DWFX']) {
    assert.equal(ARGUMENT_COMMANDS.EXPORT.parse(token), false,
      `EXPORT ${token} is not in the export argument grammar`);
    assert.deepEqual(admitCommandText(`EXPORT ${token}`, { status: loaded }), {
      kind: 'unsupported', command: `EXPORT ${token}`, reasonKey: 'command.unsupported',
    });
  }
  // The only plot output formats remain SVG and PDF; DWF/DWFx are absent.
  assert.deepEqual([...PLOT_FORMATS], ['svg', 'pdf']);
  assert.equal(PLOT_FORMATS.includes('dwf'), false);
  assert.equal(PLOT_FORMATS.includes('dwfx'), false);

  // The DWF commands stay catalogued as explicit refusals / read-only report.
  for (const [id, labelSlug] of [
    ['EXPORTDWF', 'exportdwf'],
    ['EXPORTDWFX', 'exportdwfx'],
    ['3DDWF', '3ddwf'],
    ['DWFFORMAT', 'dwfformat'],
  ]) {
    const row = commandById(id);
    assert.ok(row, `${id} must stay in the catalog`);
    assert.equal(row.labelKey, `draw.kind.${labelSlug}`);
    const hint = en[row.labelKey + '.hint'];
    assert.equal(typeof hint, 'string', `${id} hint`);
    assert.match(hint, /not implemented|unsupported|read-only report/i, `${id}: ${hint}`);
    assert.equal(/dwf6\s+eplot/i.test(hint), false, `${id} never claims a DWF plotter`);
  }
});
