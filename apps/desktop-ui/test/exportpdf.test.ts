// EXPORTPDF multi-page export: typed grammar, chrome prompt wiring and the
// bilingual surface copy. The Rust session/host tests own the PDF bytes and
// refusals; this suite pins the user-facing TypeScript surface.
import test from 'node:test';
import assert from 'node:assert/strict';
import {
  exportPdfCommand, exportPdfPathValid, isExportPdfDialogCommand,
} from '../src/cad/exportpdf-dialog.ts';
import { localSelectorFor } from '../src/commands/local-selectors.ts';
import { ARGUMENT_COMMANDS } from '../src/commands/gating.ts';
import { commandTextForHost, splitCommandText } from '../src/commands/command-text.ts';
import {
  chromeSurfaceSnapshot, closeExportPdf, openExportPdf, openPlot,
} from '../src/chrome/surfaces.ts';
import { readCatalog, readModule } from './helpers.ts';

test('the EXPORTPDF argument grammar admits exactly one pdf destination path', () => {
  const parse = ARGUMENT_COMMANDS.EXPORTPDF.parse;
  assert.equal(parse('/tmp/sheets.pdf'), true);
  assert.equal(parse(' /tmp/My Sheets.PDF '), true);
  assert.equal(parse('C:\\Sheets\\My Plan.pdf'), true);
  assert.equal(parse(''), false);
  assert.equal(parse('   '), false);
  assert.equal(parse('/tmp/sheets.txt'), false);
  assert.equal(parse('/tmp/sheets'), false);
  assert.equal(parse('a.pdf\u0000'), false);
});

test('a bare EXPORTPDF opens the chrome path prompt and argument forms stay router lines', () => {
  assert.deepEqual(localSelectorFor('EXPORTPDF', 'desktop'), { kind: 'exportPdf' });
  assert.deepEqual(localSelectorFor(' exportpdf ', 'mobile'), { kind: 'exportPdf' });
  assert.equal(localSelectorFor('EXPORTPDF /tmp/sheets.pdf', 'desktop'), null);
  assert.equal(localSelectorFor('EXPORTPDF a.pdf b.pdf', 'desktop'), null);
  assert.equal(isExportPdfDialogCommand('EXPORTPDF'), true);
  assert.equal(isExportPdfDialogCommand('EXPORTPDF /tmp/sheets.pdf'), false);
});

test('the dialog builds one typed path line and keeps the typed path case', () => {
  assert.equal(exportPdfPathValid('/tmp/sheets.pdf'), true);
  assert.equal(exportPdfPathValid(' /tmp/My Sheets.PDF '), true);
  assert.equal(exportPdfPathValid(''), false);
  assert.equal(exportPdfPathValid('sheets.txt'), false);
  assert.equal(exportPdfPathValid('sheets.pdf\u0007'), false);
  assert.equal(exportPdfCommand(' /tmp/My Sheets.PDF '), 'EXPORTPDF /tmp/My Sheets.PDF');
  assert.equal(exportPdfCommand(''), null);
  assert.equal(exportPdfCommand('/tmp/sheets.txt'), null);

  const typed = 'EXPORTPDF /tmp/My Sheets.PDF';
  assert.equal(commandTextForHost(splitCommandText(typed), typed), typed);
  assert.equal(
    commandTextForHost(
      splitCommandText('exportpdf /tmp/My Sheets.PDF'),
      'exportpdf /tmp/My Sheets.PDF',
    ),
    typed,
  );
});

test('opening the Export PDF prompt closes the Plot dialog and closing is idempotent', () => {
  openPlot();
  assert.equal(chromeSurfaceSnapshot().plot, true);
  openExportPdf();
  assert.equal(chromeSurfaceSnapshot().exportPdf, true);
  assert.equal(chromeSurfaceSnapshot().plot, false);
  closeExportPdf();
  assert.equal(chromeSurfaceSnapshot().exportPdf, false);
  closeExportPdf();
  assert.equal(chromeSurfaceSnapshot().exportPdf, false, 'closing twice is a success');
});

test('the Export PDF dialog, wiring and bilingual catalogs state the real export', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  const keys = [
    'title', 'close', 'note', 'path_label', 'path_placeholder', 'export_action',
    'path_invalid', 'unavailable', 'failed', 'submitted',
  ];
  for (const key of keys) {
    const full = `exportpdf_dialog.${key}`;
    assert.equal(typeof zh[full], 'string', `zh-CN ${full}`);
    assert.equal(typeof en[full], 'string', `en ${full}`);
  }
  assert.equal(zh['exportpdf_dialog.submitted'].includes('{path}'), true);
  assert.equal(en['exportpdf_dialog.submitted'].includes('{path}'), true);
  assert.equal(zh['exportpdf_dialog.failed'].includes('{reason}'), true);
  assert.equal(en['exportpdf_dialog.failed'].includes('{reason}'), true);
  for (const catalog of [zh, en]) {
    assert.match(catalog['draw.kind.exportpdf.hint'], /EXPORTPDF <path\.pdf>/);
    assert.match(catalog['draw.kind.exportpdf.hint'], /PUBLISH/);
  }

  const component = await readModule('components/ExportPdfDialog.tsx');
  assert.match(component, /data-testid="export-pdf-dialog"/);
  assert.match(component, /type="submit"/);
  assert.match(component, /shell\.submitCommand\(line\)/);
  assert.match(component, /exportPdfCommand\(pathDraft\)/);
  assert.match(component, /exportpdf_dialog\.path_label/);
  assert.match(component, /exportpdf_dialog\.export_action/);

  const chrome = await readModule('components/ChromeSurfaces.tsx');
  assert.match(chrome, /state\.exportPdf/);
  assert.match(chrome, /<ExportPdfDialog onClose=\{closeExportPdf\} \/>/);

  const app = await readModule('App.tsx');
  assert.match(app, /openExportPdf/);

  const catalog = await readModule('commands/catalog-view-file.ts');
  assert.match(catalog, /id: 'EXPORTPDF'/);
});
