// UCS Manager dialog model + bare UCSMAN selector + named UCS status.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import { parseCadStatus } from '../src/cad/cad-status.ts';
import { ucsNamedOf } from '../src/cad/cad-status-shape.ts';
import { localSelectorFor } from '../src/commands/local-selectors.ts';
import { commandTextForHost, splitCommandText } from '../src/commands/command-text.ts';
import {
  formatUcsVector,
  isUcsManagerDialogCommand,
  ucsDeleteCommand,
  ucsManagerRows,
  ucsNameErrorKey,
  ucsRestoreCommand,
  ucsSaveCommand,
  ucsWorldCommand,
} from '../src/cad/ucs-manager.ts';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');

const named = {
  name: 'Wall',
  origin: [0, 0, 0],
  xAxis: [0.8660254, 0.5, 0],
  yAxis: [-0.5, 0.8660254, 0],
  zAxis: [0, 0, 1],
};
const worldUcs = {
  name: 'World', origin: [0, 0, 0], xAxis: [1, 0, 0], yAxis: [0, 1, 0], zAxis: [0, 0, 1], iconVisible: true,
};
const baseStatus = {
  documentLabel: 'plan.dwg', entityCount: 1, loading: false, importProgress: null,
  error: null, canOpen: true, canNew: true, gridEnabled: true, snapGridEnabled: false,
  snapSpacing: 10, orthoEnabled: false, iblEnabled: false, canSave: true, canPlot: true, canFit: true,
  backend: null, adapter: null, camera: null, importCount: 0, frameCount: 0,
  cursorWorld: null,
  selection: { count: 0, empty: true, rows: [], mixedKeys: [] },
};

test('bare UCSMAN is the dialog selector while typed forms stay argument commands', () => {
  assert.equal(isUcsManagerDialogCommand('UCSMAN'), true);
  assert.equal(isUcsManagerDialogCommand(' ucsman '), true);
  assert.equal(isUcsManagerDialogCommand('UCSMAN RESTORE Wall'), false);
  assert.deepEqual(localSelectorFor('UCSMAN', 'desktop'), { kind: 'ucsManager' });
  assert.deepEqual(localSelectorFor(' ucsman ', 'mobile'), { kind: 'ucsManager' });
  assert.equal(localSelectorFor('UCSMAN RESTORE Wall', 'desktop'), null);
});

test('ucs manager commands preserve spaced names and validate empty/invalid values', () => {
  assert.equal(ucsNameErrorKey(''), 'ucs_manager.error.required');
  assert.equal(ucsNameErrorKey('  '), 'ucs_manager.error.required');
  assert.equal(ucsNameErrorKey('a"b'), 'ucs_manager.error.invalid_name');
  assert.equal(ucsNameErrorKey('a\nb'), 'ucs_manager.error.invalid_name');
  assert.equal(ucsNameErrorKey('Wall Plane'), null);
  assert.equal(ucsSaveCommand('Wall Plane'), 'UCS SAVE Wall Plane');
  assert.equal(ucsRestoreCommand('Wall Plane'), 'UCSMAN RESTORE Wall Plane');
  assert.equal(ucsDeleteCommand('Wall Plane'), 'UCSMAN DELETE Wall Plane');
  assert.equal(ucsSaveCommand(''), null);
  assert.equal(ucsWorldCommand(), 'UCS WORLD');
  const typed = 'UCS SAVE Wall Plane';
  assert.equal(commandTextForHost(splitCommandText(typed), typed), typed, 'UCS names keep typed case');
  assert.equal(formatUcsVector([0, 0.5, -0]), '0.000000, 0.500000, 0.000000');
  assert.equal(formatUcsVector(null), '—');
  assert.deepEqual(ucsManagerRows({ ucsNamed: [named] }), [named]);
  assert.deepEqual(ucsManagerRows(null), []);
});

test('ucsNamed status parses strictly and is optional for older hosts', () => {
  const status = parseCadStatus({ ...baseStatus, ucs: worldUcs, ucsNamed: [named] });
  assert.equal(ucsNamedOf(status).length, 1);
  assert.equal(ucsNamedOf(status)[0].name, 'Wall');
  assert.equal(ucsNamedOf(parseCadStatus({ ...baseStatus, ucs: worldUcs })).length, 0);
  for (const bad of [
    { ...named, name: '' },
    { ...named, origin: [0, 0] },
    { ...named, xAxis: [0, '1', 0] },
    { ...named, zAxis: [Number.NaN, 0, 1] },
  ]) {
    assert.throws(() => parseCadStatus({ ...baseStatus, ucs: worldUcs, ucsNamed: [bad] }), /CAD_STATUS_INVALID/);
  }
});

test('the UCS Manager mounts through the shared chrome surface and keys exist', async () => {
  const dialog = await readModule('components/UcsManagerDialog.tsx');
  assert.ok(dialog.includes('createPortal('));
  assert.ok(dialog.includes('ucsDialogRows(shell.status)'));
  assert.ok(dialog.includes('await shell.submitCommand(line)'));
  assert.ok(dialog.includes("import './ucs-manager.css'"));
  assert.equal(/[\u3400-\u9fff\uf900-\ufaff]/.test(dialog), false, 'no hardcoded CJK');
  const surfaces = await readModule('chrome/surfaces.ts');
  assert.ok(surfaces.includes('readonly ucsManager: boolean'));
  assert.ok(surfaces.includes('export function openUcsManager()'));
  assert.ok(surfaces.includes('export function closeUcsManager()'));
  const chrome = await readModule('components/ChromeSurfaces.tsx');
  assert.ok(chrome.includes('{state.ucsManager ? <UcsManagerDialog onClose={closeUcsManager} /> : null}'));
  const app = await readModule('App.tsx');
  assert.ok(app.includes('openUcsManager,'));
  const selectors = await readModule('commands/local-selectors.ts');
  assert.ok(selectors.includes("case 'ucsManager': openUcsManager(); break;"));
  for (const catalog of [zh, en]) {
    for (const key of ['ucs_manager.title', 'ucs_manager.hint', 'ucs_manager.named',
      'ucs_manager.current', 'ucs_manager.current_section', 'ucs_manager.selected_section',
      'ucs_manager.restore', 'ucs_manager.delete', 'ucs_manager.world',
      'ucs_manager.delete_confirm', 'ucs_manager.save_current', 'ucs_manager.save',
      'ucs_manager.origin', 'ucs_manager.x_axis', 'ucs_manager.y_axis', 'ucs_manager.z_axis',
      'ucs_manager.no_document', 'ucs_manager.empty', 'ucs_manager.error.required',
      'ucs_manager.error.invalid_name', 'ucs_manager.error.failed', 'draw.kind.ucsman.hint',
      'ucs_manager.set_current', 'ucs_manager.details',
      'ucs_manager.tab.named', 'ucs_manager.tab.orthographic', 'ucs_manager.tab.settings',
      'ucs_manager.details_title', 'ucs_manager.pending.orthographic',
      'ucs_manager.pending.settings']) {
      assert.equal(typeof catalog[key], 'string', key);
      assert.ok(catalog[key].trim().length > 0, key);
    }
  }
  assert.equal(en['ucs_manager.title'], 'UCS');
  assert.equal(zh['ucs_manager.title'], 'UCS');
  assert.equal(en['ucs_manager.set_current'], 'Set Current');
  assert.equal(en['ucs_manager.restore'], 'Set Current', 'the old Restore label is aligned to Set Current');
  // The named UCS table persists with the drawing; the active plane and the
  // UCS Previous history stay session/view state.
  assert.match(en['ucs_manager.hint'], /named UCS list is saved with the drawing \(\.ymodel\)/);
  assert.match(zh['ucs_manager.hint'], /随图形（\.ymodel）保存/);
  assert.equal(/not persisted|never persisted/i.test(en['ucs_manager.hint']), false);
  assert.equal(/不会持久化|永不持久化/.test(zh['ucs_manager.hint']), false);
  assert.match(en['ucs_manager.hint'], /active UCS plane/);
  assert.match(en['ucs_manager.hint'], /UCS Previous/);
  assert.equal(en['ucs_manager.empty'], 'No named UCS saved in this drawing.');
  assert.equal(zh['ucs_manager.empty'], '此图形没有保存命名 UCS。');
  assert.match(en['draw.kind.ucsman.hint'], /saved with the drawing \(\.ymodel\)/);
  assert.equal(/not yet persisted|never persisted/i.test(en['draw.kind.ucsman.hint']), false);
  assert.match(en['draw.kind.ucs.hint'], /named UCS list is saved with the drawing \(\.ymodel\)/);
  assert.match(en['draw.kind.ucs.hint'], /UCS Previous/);
  assert.equal(/not yet saved/i.test(en['draw.kind.ucs.hint']), false);
  assert.match(en['draw.kind.elev.hint'], /saved with the drawing/);
  assert.equal(/session elevation/i.test(en['draw.kind.elev.hint']), false);
});

test('UCS model and dialog sources carry no stale "not persisted" claim', async () => {
  const model = await readModule('cad/ucs-manager.ts');
  assert.match(model, /saved with the drawing \(`\.ymodel`\)/);
  assert.equal(/never persisted to `\.ymodel`/.test(model), false);
  const dialog = await readModule('components/UcsManagerDialog.tsx');
  assert.match(dialog, /named UCS list is saved with the drawing/);
  assert.equal(/not persisted to/.test(dialog), false);
});
