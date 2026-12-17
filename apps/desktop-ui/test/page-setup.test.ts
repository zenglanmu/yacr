// Page Setup dialog model + bare PAGESETUP selector + layout paper status.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import { parseCadStatus } from '../src/cad/cad-status.ts';
import { localSelectorFor } from '../src/commands/local-selectors.ts';
import { ARGUMENT_COMMANDS } from '../src/commands/argument-commands.ts';
import {
  PAGE_SETUP_ROTATIONS,
  formatPageSetupNumber,
  initialPageSetupLayout,
  isPageSetupDialogCommand,
  pageSetupChanged,
  pageSetupCommand,
  pageSetupDraft,
  pageSetupFieldErrorKey,
  pageSetupLayoutErrorKey,
  pageSetupLayouts,
} from '../src/cad/page-setup.ts';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');

const paper = {
  name: 'A4', width: 210, height: 297, scaleNumerator: 1, scaleDenominator: 1,
  rotation: 0, provenance: 'default',
};
const layout = (name, id, extra = {}) => ({
  id, name, supported: true, reason: null, viewportCount: 0, paper, ...extra,
});
const baseStatus = {
  documentLabel: 'plan.dwg', entityCount: 1, loading: false, importProgress: null,
  error: null, canOpen: true, canNew: true, gridEnabled: true, snapGridEnabled: false,
  snapSpacing: 10, orthoEnabled: false, iblEnabled: false, canSave: true, canPlot: true, canFit: true,
  backend: null, adapter: null, camera: null, importCount: 0, frameCount: 0,
  cursorWorld: null,
  selection: { count: 0, empty: true, rows: [], mixedKeys: [] },
};

test('bare PAGESETUP is the dialog selector while typed forms stay argument commands', () => {
  assert.equal(isPageSetupDialogCommand('PAGESETUP'), true);
  assert.equal(isPageSetupDialogCommand(' pagesetup '), true);
  assert.equal(isPageSetupDialogCommand('PAGESETUP Layout1 A4 210 297'), false);
  assert.equal(isPageSetupDialogCommand('-PAGESETUP'), false);
  assert.deepEqual(localSelectorFor('PAGESETUP', 'desktop'), { kind: 'pageSetup' });
  assert.deepEqual(localSelectorFor(' pagesetup ', 'mobile'), { kind: 'pageSetup' });
  assert.equal(localSelectorFor('PAGESETUP Layout1 A4 210 297', 'desktop'), null);
  assert.equal(ARGUMENT_COMMANDS.PAGESETUP.parse('Layout1 A4 210 297 1:1 90'), true);
  assert.equal(ARGUMENT_COMMANDS.PAGESETUP.parse(''), false);
});

test('page setup model selects the active layout and validates every field', () => {
  const status = {
    layouts: [layout('Layout1', 1), layout('Layout2', 2)],
    activeSpace: { kind: 'paper', id: 2 },
  };
  assert.equal(initialPageSetupLayout(status), 'Layout2');
  assert.equal(initialPageSetupLayout({ layouts: status.layouts, activeSpace: { kind: 'model' } }), 'Layout1');
  assert.equal(initialPageSetupLayout(null), null);
  assert.equal(pageSetupLayouts(status).length, 2);
  assert.equal(formatPageSetupNumber(1), '1');
  assert.equal(formatPageSetupNumber(-0), '0');
  const draft = pageSetupDraft(paper);
  assert.deepEqual(draft, { paperName: 'A4', width: '210', height: '297', scale: '1:1', rotation: '0' });
  assert.deepEqual([...PAGE_SETUP_ROTATIONS], ['0', '90', '180', '270']);
  assert.equal(pageSetupChanged(paper, draft), false);
  assert.equal(pageSetupChanged(paper, { ...draft, paperName: 'A3', width: '420', rotation: '90' }), true);
  assert.equal(pageSetupChanged(paper, { ...draft, scale: '1:0' }), null);
  assert.equal(pageSetupCommand('Layout1', { ...draft, paperName: 'A3', width: '420', rotation: '90', scale: '1:2' }),
    'PAGESETUP Layout1 A3 420 297 1:2 90');
  assert.equal(pageSetupCommand('Layout 1', draft), null);
  assert.equal(pageSetupCommand('Layout1', { ...draft, width: '0' }), null);
  for (const [field, value, key] of [
    ['paperName', '', 'page_setup.error.paper_name'],
    ['paperName', 'A 4', 'page_setup.error.paper_name'],
    ['paperName', 'A"4', 'page_setup.error.paper_name'],
    ['width', '0', 'page_setup.error.size'],
    ['height', 'x', 'page_setup.error.size'],
    ['scale', '1', 'page_setup.error.scale'],
    ['scale', '1:0', 'page_setup.error.scale'],
    ['rotation', '45', 'page_setup.error.rotation'],
  ]) {
    assert.equal(pageSetupFieldErrorKey(field, value), key, `${field}=${value}`);
  }
  assert.equal(pageSetupLayoutErrorKey('Layout1'), null);
  assert.equal(pageSetupLayoutErrorKey('Layout 1'), 'page_setup.error.layout_name');
  assert.equal(pageSetupLayoutErrorKey(''), 'page_setup.error.layout_name');
});

test('layout paper status parses strictly and remains optional for older hosts', () => {
  const status = parseCadStatus({ ...baseStatus, layouts: [layout('Layout1', 1, { paper })] });
  const row = (status.layouts ?? [])[0];
  assert.equal(row.paper?.name, 'A4');
  assert.equal(row.paper?.rotation, 0);
  const older = parseCadStatus({ ...baseStatus, layouts: [{ id: 1, name: 'Layout1', supported: true, reason: null, viewportCount: 0 }] });
  assert.equal((older.layouts ?? [])[0].paper, undefined);
  for (const bad of [
    { ...paper, provenance: 'guessed' },
    { ...paper, rotation: 45 },
    { ...paper, width: -1 },
    { ...paper, scaleDenominator: 0 },
    { ...paper, name: 7 },
  ]) {
    assert.throws(() => parseCadStatus({
      ...baseStatus,
      layouts: [layout('Layout1', 1, { paper: bad })],
    }), /CAD_STATUS_INVALID/);
  }
});

test('the Page Setup dialog mounts through the shared chrome surface and keys exist', async () => {
  const dialog = await readModule('components/PageSetupDialog.tsx');
  assert.ok(dialog.includes('createPortal('));
  assert.ok(dialog.includes('pageSetupLayouts(shell.status)'));
  assert.ok(dialog.includes('pageSetupCommand(selectedLayout.name, values)'));
  assert.ok(dialog.includes('await shell.submitCommand(line)'));
  assert.ok(dialog.includes("import './page-setup.css'"));
  assert.equal(/[\u3400-\u9fff\uf900-\ufaff]/.test(dialog), false, 'no hardcoded CJK');
  const surfaces = await readModule('chrome/surfaces.ts');
  assert.ok(surfaces.includes('readonly pageSetup: boolean'));
  assert.ok(surfaces.includes('export function openPageSetup()'));
  assert.ok(surfaces.includes('export function closePageSetup()'));
  const chrome = await readModule('components/ChromeSurfaces.tsx');
  assert.ok(chrome.includes('{state.pageSetup ? <PageSetupDialog onClose={closePageSetup} /> : null}'));
  const app = await readModule('App.tsx');
  assert.ok(app.includes('openPageSetup,'));
  const selectors = await readModule('commands/local-selectors.ts');
  assert.ok(selectors.includes("case 'pageSetup': openPageSetup(); break;"));
  for (const catalog of [zh, en]) {
    for (const key of ['page_setup.title', 'page_setup.hint', 'page_setup.layouts',
      'page_setup.active', 'page_setup.paper_name', 'page_setup.width', 'page_setup.height',
      'page_setup.scale', 'page_setup.rotation', 'page_setup.provenance',
      'page_setup.no_paper', 'page_setup.no_document', 'page_setup.empty',
      'page_setup.apply', 'page_setup.reset', 'page_setup.error.paper_name',
      'page_setup.error.size', 'page_setup.error.scale', 'page_setup.error.rotation',
      'page_setup.error.layout_name', 'page_setup.error.failed', 'draw.kind.pagesetup.hint',
      'page_setup.provenance.imported', 'page_setup.provenance.authored',
      'page_setup.provenance.default', 'page_setup.rotation.0', 'page_setup.rotation.90',
      'page_setup.rotation.180', 'page_setup.rotation.270']) {
      assert.equal(typeof catalog[key], 'string', key);
      assert.ok(catalog[key].trim().length > 0, key);
    }
  }
});
