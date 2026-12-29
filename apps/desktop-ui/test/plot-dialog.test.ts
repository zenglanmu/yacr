// Plot dialog contract (bare `PLOT` / `PRINT`): the selector route, the pure
// model (title/space, real paper, plot scale, orientation, edit target, OK
// availability), the editable page-setup write (`PAGESETUP`), the control
// admission with the official mutual exclusions, the official section order,
// the shared layout sections, the chrome surface wiring and the host `PLOT`
// execution path.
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

test('the Plot dialog catalog keys exist in both languages with matching placeholders', () => {
  const keys = Object.keys(en).filter(key => key.startsWith('plot_dialog.'));
  assert.ok(keys.length > 80, `plot_dialog keys: ${keys.length}`);
  for (const key of keys) {
    assert.equal(typeof zh[key], 'string', `zh-CN ${key}`);
    assert.ok(zh[key].trim().length > 0, `zh-CN empty ${key}`);
    assert.ok(en[key].trim().length > 0, `en empty ${key}`);
    const zhPlaceholders = [...zh[key].matchAll(/\{([A-Za-z_][A-Za-z0-9_]*)\}/g)].map(m => m[1]).sort();
    const enPlaceholders = [...en[key].matchAll(/\{([A-Za-z_][A-Za-z0-9_]*)\}/g)].map(m => m[1]).sort();
    assert.deepEqual(zhPlaceholders, enPlaceholders, key);
  }
  // Official English labels and order-bearing strings.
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
  assert.equal(en['plot_dialog.unavailable'], 'Currently unavailable');
  assert.equal(en['plot_dialog.value.page_setup_none'], '<None>');
  assert.equal(en['plot_dialog.value.custom_paper'], 'Custom...');
  assert.equal(en['plot_dialog.value.layout'], 'Layout');
  assert.equal(en['plot_dialog.field.display_plot_styles'], 'Display plot styles');
  assert.equal(en['plot_dialog.value.printer_description'],
    'The layout will not be plotted unless a new plotter configuration name is selected.');
  assert.equal(en['plot_dialog.option.plot_paperspace_last'], 'Plot paperspace last');
  assert.equal(en['plot_dialog.option.hide_paperspace_objects'], 'Hide paperspace objects');
  assert.equal(en['plot_dialog.option.save_changes_to_layout'], 'Save changes to layout');
  assert.equal(en['plot_dialog.pdf_options'], 'PDF Options...');
  assert.equal(en['plot_dialog.field.upside_down'], 'Plot upside-down');
  assert.equal(en['plot_dialog.plot_to_file_unavailable'], 'No plotter selected');
  assert.equal(en['plot_dialog.field.plot_style_edit'], 'Plot style table');
  assert.equal(en['plot_dialog.style.inspect_hint'], 'Plot style table');
  assert.ok(en['plot_dialog.submitted'].length <= 32, 'submitted stays short');
  assert.ok(en['plot_dialog.applied'].length <= 32, 'applied stays short');
  assert.ok(!/\n/.test(en['plot_dialog.submitted']), 'one-line status');
  assert.equal('pdf_options.entry.not_plot_to_file' in en, false, 'en old PDF entry key removed');
  assert.equal('pdf_options.entry.not_plot_to_file' in zh, false, 'zh-CN old PDF entry key removed');
  // No product name, version or development tone anywhere in this dialog's copy.
  for (const [locale, catalog] of [['zh-CN', zh], ['en', en]]) {
    for (const key of keys) {
      assert.equal(/AutoCAD|2024/i.test(catalog[key]), false, `${locale} ${key} must not name the reference product`);
      assert.equal(DEV_TONE.test(catalog[key]), false, `${locale} ${key} must not carry development tone`);
    }
  }
});
