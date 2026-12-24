// PDF Options dialog (opened from the Plot dialog's `PDF Options...` button):
// the nine rows (one real persisted setting: Include layer information), the
// entry context (Plot to file only), the dialog component wiring, the settings
// read/write helpers and bilingual catalog. Also pins that DWF/DWFx stay
// explicit refusals instead of becoming a disguised PDF target.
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
  PDF_LAYERS_SETTING,
  PDF_OPTION_GROUPS,
  PDF_OPTIONS_MODEL,
  PDF_OPTION_ROWS,
  PDF_OPTIONS_STATE_KEYS,
  pdfOptionRow,
  pdfOptionsEntry,
  pdfIncludeLayersSetting,
  readPdfLayersPreference,
  writePdfLayersPreference,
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
    'PDF_LAYERS_SETTING', 'pdfIncludeLayersSetting', 'readPdfLayersPreference',
    'writePdfLayersPreference',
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
  assert.equal(typeof pdfOptions.pdfIncludeLayersSetting, 'function');
  assert.equal(typeof pdfOptions.readPdfLayersPreference, 'function');
  assert.equal(typeof pdfOptions.writePdfLayersPreference, 'function');
  assert.equal(pdfOptions.PDF_LAYERS_SETTING, 'pdfIncludeLayers');
});

test('the nine PDF Options rows are pinned in order with one editable setting and read-only truths', () => {
  assert.equal(PDF_OPTION_ROWS.length, 9);
  assert.deepEqual(PDF_OPTION_ROWS.map(row => row.id), [
    'show_results_in_viewer', 'vector_quality', 'raster_image_quality', 'merge_control',
    'include_layer_information', 'include_hyperlinks', 'create_bookmarks',
    'capture_fonts', 'convert_all_text_to_geometry',
  ]);
  assert.deepEqual(PDF_OPTION_GROUPS.map(group => [group.id, group.rows.length]), [
    ['general', 1], ['quality', 3], ['data', 5],
  ]);
  assert.deepEqual(PDF_OPTIONS_MODEL.rows, PDF_OPTION_ROWS);
  assert.equal(PDF_OPTIONS_MODEL.titleKey, 'pdf_options.title');
  assert.equal(PDF_OPTIONS_MODEL.contextNoteKey, 'pdf_options.context_note');
  assert.equal(PDF_OPTIONS_MODEL.closeKey, 'pdf_options.close');
  assert.deepEqual(Object.keys(PDF_OPTIONS_STATE_KEYS), ['fixed', 'not_applicable', 'pending', 'editable']);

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

  // Include layer information is the one real editable setting: the host
  // preference `pdfIncludeLayers`, default off, persisted through
  // `cad_set_setting` and applied to the next .pdf plot.
  const layers = pdfOptionRow('include_layer_information');
  assert.equal(layers.state, 'editable');
  assert.equal(layers.checked, false);
  assert.equal(layers.valueKey, null);
  assert.equal(layers.settingKey, PDF_LAYERS_SETTING);
  assert.equal(layers.reasonKey, 'pdf_options.reason.layers_setting');
  assert.equal(en[layers.reasonKey].includes('optional-content group'), true);
  assert.equal(zh[layers.reasonKey].includes('可选内容组'), true);
  assert.equal(PDF_LAYERS_SETTING, 'pdfIncludeLayers');

  // Every other checkbox row is pending with its own reason, never a fake
  // editable value, and carries no setting key.
  for (const id of [
    'show_results_in_viewer', 'vector_quality', 'raster_image_quality',
    'include_hyperlinks', 'create_bookmarks',
  ]) {
    const row = pdfOptionRow(id);
    assert.equal(row.state, 'pending', id);
    assert.equal(row.checked, null, id);
    assert.equal(row.valueKey, null, id);
    assert.equal(row.settingKey, null, id);
  }
  for (const id of ['merge_control', 'convert_all_text_to_geometry']) {
    assert.equal(pdfOptionRow(id).settingKey, null, id);
  }
  assert.equal(pdfOptionRow('capture_fonts').settingKey, null);
  assert.equal(pdfOptionRow('missing'), null);

  for (const row of PDF_OPTION_ROWS) {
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

test('PDF Options follows the real file output capability and needs a drawing', () => {
  assert.deepEqual(pdfOptionsEntry({ hasDocument: true }), {
    visible: true, enabled: true, pendingKey: null,
  });
  assert.deepEqual(pdfOptionsEntry({ hasDocument: false }), {
    visible: true, enabled: false, pendingKey: 'pdf_options.entry.no_document',
  });
  for (const key of ['pdf_options.entry.no_document']) {
    assert.ok(zh[key]?.length > 0, key);
    assert.ok(en[key]?.length > 0, key);
  }
  // The old Plot-to-file gate is gone: this build always has real file output,
  // so the official unchecked Plot-to-file checkbox never hides PDF Options.
  assert.equal('pdf_options.entry.not_plot_to_file' in zh, false);
  assert.equal('pdf_options.entry.not_plot_to_file' in en, false);
});

test('PdfOptionsDialog makes only Include layer information editable through the host setting path', async () => {
  const dialog = await readModule('components/PdfOptionsDialog.tsx');
  assert.ok(dialog.includes('role="dialog"'));
  assert.ok(dialog.includes('aria-modal="true"'));
  assert.ok(dialog.includes('aria-labelledby="pdf-options-heading"'));
  assert.ok(dialog.includes('data-testid="pdf-options-dialog"'));
  assert.ok(dialog.includes("import './plot-dialog.css'"));
  assert.ok(dialog.includes('PDF_OPTIONS_MODEL.groups.map(group =>'));
  assert.ok(dialog.includes('group.rows.map(row =>'));
  assert.ok(dialog.includes('t(row.labelKey)'));
  assert.ok(dialog.includes('t(stateKey)'));
  assert.ok(dialog.includes('PDF_OPTIONS_STATE_KEYS[state]'));
  assert.ok(dialog.includes('checked={row.checked === true}'));
  assert.ok(dialog.includes('readOnly'));
  assert.ok(dialog.includes('disabled'));
  assert.ok(dialog.includes('row.valueKey !== null'));
  assert.ok(dialog.includes('data-testid={`pdf-option-${row.id}`}'));
  // One real editable row: it reads the persisted preference on open and
  // writes through the shared settings helper; the host snapshot decides the
  // checked value after a write.
  assert.ok(dialog.includes("import { invoke } from '../host/invoke.ts'"));
  assert.ok(dialog.includes('readPdfLayersPreference(invoke)'));
  assert.ok(dialog.includes('writePdfLayersPreference(invoke, next)'));
  assert.ok(dialog.includes('onChange={event => editable.onToggle(event.target.checked)}'));
  assert.ok(dialog.includes('disabled={!editable.known || editable.busy}'));
  assert.ok(dialog.includes('data-editable={row.state === \'editable\' ? \'true\' : undefined}'));
  assert.ok(dialog.includes("data-pending={state === 'pending' ? 'true' : undefined}"));
  assert.ok(dialog.includes('pdf_options.reason.layers_unavailable'));
  assert.ok(dialog.includes('data-testid="pdf-options-error"'));
  assert.equal(dialog.includes('defaultChecked'), false, 'no fake checked default');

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
    'pdf_options.state.editable',
    'pdf_options.option.show_results_in_viewer', 'pdf_options.option.vector_quality',
    'pdf_options.option.raster_image_quality', 'pdf_options.option.merge_control',
    'pdf_options.option.include_layer_information', 'pdf_options.option.include_hyperlinks',
    'pdf_options.option.create_bookmarks', 'pdf_options.option.capture_fonts',
    'pdf_options.option.convert_all_text_to_geometry',
    'pdf_options.value.lines_overwrite',
    'pdf_options.reason.show_results_pending', 'pdf_options.reason.vector_quality_pending',
    'pdf_options.reason.raster_image_quality_pending', 'pdf_options.reason.merge_overwrite',
    'pdf_options.reason.layers_setting', 'pdf_options.reason.layers_unavailable',
    'pdf_options.reason.hyperlinks_pending',
    'pdf_options.reason.bookmarks_pending', 'pdf_options.reason.capture_fonts_na',
    'pdf_options.reason.text_to_geometry',
    'pdf_options.error.not_saved', 'pdf_options.error.not_reported',
    'pdf_options.entry.no_document',
  ];
  assert.equal(keys.length, 33);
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
  assert.equal(en['pdf_options.state.editable'], 'Editable');
  assert.equal(en['pdf_options.reason.layers_setting'].includes('optional-content group'), true);
  assert.equal(en['pdf_options.reason.layers_unavailable'].includes('disabled'), true);
  assert.equal(en['pdf_options.error.not_saved'],
    'The layer-information setting was not saved ({reason}); the checkbox keeps the value the host confirmed.');
  assert.equal(en['pdf_options.error.not_reported'],
    'The layer-information setting could not be confirmed: the host snapshot did not report this preference; the checkbox keeps the value the host confirmed.');
  assert.equal(en['pdf_options.option.show_results_in_viewer'], 'Show results in viewer');
  // No stray keys outside the pinned model either.
  for (const locale of [zh, en]) {
    const pdfKeys = Object.keys(locale).filter(key => key.startsWith('pdf_options.'));
    assert.deepEqual(pdfKeys.sort(), [...keys].sort());
  }
});

test('the PDF layer preference reads the host snapshot and never guesses an absent value', async () => {
  assert.equal(pdfIncludeLayersSetting(undefined), null);
  assert.equal(pdfIncludeLayersSetting({}), null);
  assert.equal(pdfIncludeLayersSetting({ pdfIncludeLayers: 'on' }), null);
  assert.equal(pdfIncludeLayersSetting({ pdfIncludeLayers: false }), false);
  assert.equal(pdfIncludeLayersSetting({ pdfIncludeLayers: true }), true);

  const reader = (answer: unknown) => async (command: string) => {
    assert.equal(command, 'cad_settings');
    if (answer instanceof Error) throw answer;
    return answer;
  };
  assert.equal(await readPdfLayersPreference(reader({ pdfIncludeLayers: true })), 'on');
  assert.equal(await readPdfLayersPreference(reader({ pdfIncludeLayers: false })), 'off');
  assert.equal(await readPdfLayersPreference(reader({})), 'unknown');
  assert.equal(await readPdfLayersPreference(reader(new Error('cad_waiting'))), 'unknown');
  assert.equal(await readPdfLayersPreference(reader(new Error('boom'))), 'unknown');
});

test('writing the PDF layer preference confirms through a fresh host snapshot', async () => {
  const calls: Array<{ command: string; args?: Record<string, unknown> }> = [];
  let reads = 0;
  const invoke = async (command: string, args?: Record<string, unknown>) => {
    calls.push({ command, ...(args === undefined ? {} : { args }) });
    if (command === 'cad_set_setting') return { accepted: true };
    assert.equal(command, 'cad_settings');
    reads += 1;
    return reads === 1 ? { pdfIncludeLayers: false } : { pdfIncludeLayers: true };
  };
  const confirmed = await writePdfLayersPreference(invoke, true, {
    attempts: 3, delayMs: 0, sleep: async () => {},
  });
  assert.deepEqual(confirmed, { kind: 'confirmed', checked: true });
  assert.deepEqual(calls[0], {
    command: 'cad_set_setting', args: { key: 'pdfIncludeLayers', value: true },
  });
  assert.equal(calls.filter(call => call.command === 'cad_settings').length, 2);

  // Refused write: no read-back and no claimed success.
  const refusedCalls: string[] = [];
  const refused = await writePdfLayersPreference(async (command) => {
    refusedCalls.push(command);
    return { accepted: false };
  }, false, { attempts: 1, sleep: async () => {} });
  if (refused.kind !== 'failed') assert.fail('a refused write must fail');
  assert.equal(refused.reasonKey, 'pdf_options.error.not_saved');
  assert.deepEqual(refusedCalls, ['cad_set_setting']);

  // Accepted but the snapshot never reports the field: not reported.
  const missing = await writePdfLayersPreference(async (command) => (
    command === 'cad_set_setting' ? { accepted: true } : {}
  ), true, { attempts: 2, delayMs: 0, sleep: async () => {} });
  if (missing.kind !== 'failed') assert.fail('an unreported preference must fail');
  assert.equal(missing.reasonKey, 'pdf_options.error.not_reported');

  // Accepted but the snapshot stays stale: failed, never confirmed.
  const stale = await writePdfLayersPreference(async (command) => (
    command === 'cad_set_setting' ? { accepted: true } : { pdfIncludeLayers: false }
  ), true, { attempts: 2, delayMs: 0, sleep: async () => {} });
  if (stale.kind !== 'failed') assert.fail('a stale snapshot must fail');
  assert.equal(stale.reasonKey, 'pdf_options.error.not_saved');
  assert.equal(stale.reason, 'settings.stale_snapshot');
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
  // EXPORTDWF/EXPORTDWFX use the shared user-facing unavailable sentence; the
  // other two keep their specific limits (no DWF/DWFx export; PLOT for SVG/PDF).
  const UNAVAILABLE_EN = 'This feature is not available in this version.';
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
    if (id === 'EXPORTDWF' || id === 'EXPORTDWFX') {
      assert.equal(hint, UNAVAILABLE_EN, `${id}: ${hint}`);
      assert.doesNotMatch(hint, /\.unsupported:|not implemented|this build/i, `${id}: ${hint}`);
    } else {
      assert.match(hint, /not implemented|unsupported|read-only report/i, `${id}: ${hint}`);
    }
    assert.equal(/dwf6\s+eplot/i.test(hint), false, `${id} never claims a DWF plotter`);
  }
});
