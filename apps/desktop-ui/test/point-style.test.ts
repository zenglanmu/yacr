// Point Style dialog model + bare PTYPE selector + $PDMODE/$PDSIZE decoding.
import test from 'node:test';
import assert from 'node:assert/strict';
import { HOST_NAMES, readCatalog, readModule } from './helpers.ts';
import { parseCadStatus } from '../src/cad/cad-status.ts';
import { localSelectorFor } from '../src/commands/local-selectors.ts';
import { admitCommandText, setCommandCatalog } from '../src/commands/commands.ts';
import {
  POINT_BASE_STYLES,
  POINT_SURROUNDS,
  decodePointMode,
  draftPointMode,
  draftPointSize,
  encodePointMode,
  formatPointSize,
  isPointStyleDialogCommand,
  pointSizeMode,
  pointStyleCommand,
  pointStyleDraft,
  pointStyleDraftChanged,
  pointStyleDraftErrorKey,
  pointStyleState,
} from '../src/cad/point-style.ts';
import {
  POINT_GRID_COLUMNS,
  POINT_GRID_ROWS,
  POINT_STYLE_GRID,
  pointGridCellFor,
  pointGridCellFromMode,
  pointGridSelectedIndex,
} from '../src/cad/point-style-grid.ts';

setCommandCatalog([...HOST_NAMES]);

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');

const systemVariables = [
  { name: 'PDMODE', value: '35', kind: 'integer', absent: null, watched: false },
  { name: 'PDSIZE', value: '-5', kind: 'real', absent: null, watched: false },
];
const baseStatus = {
  documentLabel: 'plan.dwg', entityCount: 1, loading: false, importProgress: null,
  error: null, canOpen: true, canNew: true, gridEnabled: true, snapGridEnabled: false,
  snapSpacing: 10, orthoEnabled: false, iblEnabled: false, canSave: true, canPlot: true, canFit: true,
  backend: null, adapter: null, camera: null, importCount: 0, frameCount: 0,
  cursorWorld: null,
  selection: { count: 0, empty: true, rows: [], mixedKeys: [] },
};

test('bare PTYPE and DDPTYPE open the dialog while typed PTYPE stays an argument command', () => {
  assert.equal(isPointStyleDialogCommand('PTYPE'), true);
  assert.equal(isPointStyleDialogCommand(' ptype '), true);
  // The reference spelling from Format ▸ Point Style is the same dialog; the
  // catalog lists it, and no ribbon button is invented (the reference has none).
  assert.equal(isPointStyleDialogCommand('DDPTYPE'), true);
  assert.equal(isPointStyleDialogCommand(' ddptype '), true);
  assert.equal(isPointStyleDialogCommand('PTYPE 35'), false);
  assert.equal(isPointStyleDialogCommand('PTYPE 35 2.5'), false);
  assert.equal(isPointStyleDialogCommand('DDPTYPE 35'), false);
  assert.deepEqual(localSelectorFor('PTYPE', 'desktop'), { kind: 'pointStyle' });
  assert.deepEqual(localSelectorFor(' ptype ', 'mobile'), { kind: 'pointStyle' });
  assert.deepEqual(localSelectorFor('DDPTYPE', 'desktop'), { kind: 'pointStyle' });
  assert.deepEqual(localSelectorFor(' ddptype ', 'mobile'), { kind: 'pointStyle' });
  assert.equal(localSelectorFor('PTYPE 35 2.5', 'desktop'), null);
  assert.equal(localSelectorFor('DDPTYPE 35', 'desktop'), null);
  const doc = { documentLabel: 'plan.dwg', loading: false };
  for (const line of ['PTYPE 35', 'PTYPE 35 2.5', 'PTYPE 3 -20']) {
    assert.equal(admitCommandText(line, { status: doc }).kind, 'admitted', line);
  }
  // `DDPTYPE` is the bare chrome selector only: a value tail is not a second
  // grammar (it is refused locally instead of reaching the router).
  assert.equal(admitCommandText('DDPTYPE', { status: doc }).kind, 'admitted');
  assert.equal(admitCommandText('DDPTYPE 35', { status: doc }).kind, 'unsupported');
});

test('PDMODE base/surround bits round-trip and unsupported modes stay unsupported', () => {
  assert.equal(POINT_BASE_STYLES.length, 5);
  assert.equal(POINT_SURROUNDS.length, 4);
  assert.deepEqual(decodePointMode(0), { base: 'dot', surround: 'none', supported: true });
  assert.deepEqual(decodePointMode(1), { base: 'none', surround: 'none', supported: true });
  assert.deepEqual(decodePointMode(2), { base: 'plus', surround: 'none', supported: true });
  assert.deepEqual(decodePointMode(3), { base: 'cross', surround: 'none', supported: true });
  assert.deepEqual(decodePointMode(4), { base: 'tick', surround: 'none', supported: true });
  assert.deepEqual(decodePointMode(35), { base: 'cross', surround: 'circle', supported: true });
  assert.deepEqual(decodePointMode(66), { base: 'plus', surround: 'square', supported: true });
  assert.deepEqual(decodePointMode(98), { base: 'plus', surround: 'both', supported: true });
  assert.equal(decodePointMode(5).base, null);
  assert.equal(decodePointMode(5).supported, false);
  assert.equal(decodePointMode(-1).supported, false);
  assert.equal(decodePointMode(128).supported, false);
  for (const base of ['dot', 'none', 'plus', 'cross', 'tick'] as const) {
    for (const surround of ['none', 'circle', 'square', 'both'] as const) {
      const mode = encodePointMode(base, surround);
      const decoded = decodePointMode(mode);
      assert.equal(decoded.base, base);
      assert.equal(decoded.surround, surround);
      assert.equal(decoded.supported, true);
    }
  }
});

test('the draft maps live values and emits only a valid changed PTYPE line', () => {
  const state = pointStyleState({ systemVariables });
  assert.deepEqual(state, { mode: 35, size: -5 });
  assert.equal(pointStyleState({ systemVariables: [] }), null);
  assert.equal(pointStyleState({ systemVariables: [{ ...systemVariables[0], value: 'bad' }] }), null);
  const parsed = parseCadStatus({ ...baseStatus, systemVariables });
  assert.deepEqual(pointStyleState(parsed), { mode: 35, size: -5 });

  const draft = pointStyleDraft(state!);
  assert.equal(draft.base, 'cross');
  assert.equal(draft.surround, 'circle');
  assert.equal(draft.sizeMode, 'relative');
  assert.equal(draft.sizeInput, '5');
  assert.equal(pointStyleDraftErrorKey(draft), null);
  assert.equal(pointStyleDraftChanged(state!, draft), false);
  assert.equal(pointStyleCommand(draft), 'PTYPE 35 -5');

  const absolute = { ...draft, base: 'plus' as const, surround: 'square' as const, sizeMode: 'absolute' as const, sizeInput: '2.5' };
  assert.equal(pointStyleDraftChanged(state!, absolute), true);
  assert.equal(pointStyleCommand(absolute), 'PTYPE 66 2.5');
  assert.equal(pointStyleCommand({ ...absolute, sizeMode: 'default' }), 'PTYPE 66 0');
  assert.equal(pointStyleCommand({ ...absolute, sizeMode: 'relative' }), 'PTYPE 66 -2.5');
  assert.equal(draftPointMode(absolute), 66);
  assert.equal(draftPointSize(absolute), 2.5);
  assert.equal(pointSizeMode(0), 'default');
  assert.equal(pointSizeMode(-20), 'relative');
  assert.equal(pointSizeMode(2.5), 'absolute');
  assert.equal(formatPointSize(-5), '5');
  assert.equal(formatPointSize(-0), '0');

  for (const [patch, key] of [
    [{ base: null }, 'point_style.error.base_required'],
    [{ sizeMode: 'absolute' as const, sizeInput: '' }, 'point_style.error.size_required'],
    [{ sizeMode: 'absolute' as const, sizeInput: 'abc' }, 'point_style.error.size_number'],
    [{ sizeMode: 'absolute' as const, sizeInput: '-2' }, 'point_style.error.size_number'],
    [{ sizeMode: 'relative' as const, sizeInput: '0' }, 'point_style.error.size_positive'],
    [{ sizeMode: 'relative' as const, sizeInput: '0.0' }, 'point_style.error.size_positive'],
  ] as const) {
    const bad = { ...draft, ...patch };
    assert.equal(pointStyleDraftErrorKey(bad), key);
    assert.equal(pointStyleCommand(bad), null);
    assert.equal(pointStyleDraftChanged(state!, bad), false);
  }
});

test('the Point Style dialog mounts through the shared chrome surface and keys exist', async () => {
  const dialog = await readModule('components/PointStyleDialog.tsx');
  assert.ok(dialog.includes('createPortal('));
  assert.ok(dialog.includes('pointStyleState(shell.status)'));
  assert.ok(dialog.includes('await shell.submitCommand(command)'));
  assert.ok(dialog.includes("import './point-style.css'"));
  assert.equal(/[\u3400-\u9fff\uf900-\ufaff]/.test(dialog), false, 'no hardcoded CJK');
  const surfaces = await readModule('chrome/surfaces.ts');
  assert.ok(surfaces.includes('readonly pointStyle: boolean'));
  assert.ok(surfaces.includes('export function openPointStyleDialog()'));
  assert.ok(surfaces.includes('export function closePointStyleDialog()'));
  const chrome = await readModule('components/ChromeSurfaces.tsx');
  assert.ok(chrome.includes('{state.pointStyle ? <PointStyleDialog onClose={closePointStyleDialog} /> : null}'));
  const app = await readModule('App.tsx');
  assert.ok(app.includes('openPointStyleDialog,'));
  const selectors = await readModule('commands/local-selectors.ts');
  assert.ok(selectors.includes("case 'pointStyle': openPointStyleDialog(); break;"));
  for (const catalog of [zh, en]) {
    for (const key of ['point_style.title', 'point_style.hint', 'point_style.no_document',
      'point_style.no_style', 'point_style.base_section', 'point_style.surround_section',
      'point_style.size_section', 'point_style.preview_section', 'point_style.base.dot',
      'point_style.base.none', 'point_style.base.plus', 'point_style.base.cross',
      'point_style.base.tick', 'point_style.surround.none', 'point_style.surround.circle',
      'point_style.surround.square', 'point_style.surround.both', 'point_style.size_mode',
      'point_style.size_mode.default', 'point_style.size_mode.relative',
      'point_style.size_mode.absolute', 'point_style.size_relative', 'point_style.size_absolute',
      'point_style.pdmode', 'point_style.pdsize', 'point_style.current',
      'point_style.boundary_section', 'point_style.boundary_note',
      'point_style.unsupported_mode', 'point_style.apply', 'point_style.reset',
      'point_style.error.base_required', 'point_style.error.size_required',
      'point_style.error.size_number', 'point_style.error.size_positive',
      'point_style.error.failed', 'draw.kind.ptype', 'draw.kind.ptype.hint']) {
      assert.equal(typeof catalog[key], 'string', key);
      assert.ok(catalog[key].trim().length > 0, key);
    }
  }
  assert.match(en['draw.kind.ptype.hint'], /Point Style dialog/i);
  assert.match(en['draw.kind.ptype.hint'], /NOT IMPLEMENTED/i);
});

test('the 4x5 point-style grid maps all 20 displays onto the unchanged PDMODE bits', () => {
  assert.equal(POINT_STYLE_GRID.length, 20);
  assert.deepEqual(POINT_GRID_ROWS, ['none', 'circle', 'square', 'both']);
  assert.deepEqual(POINT_GRID_COLUMNS, ['dot', 'none', 'plus', 'cross', 'tick']);
  assert.deepEqual(POINT_STYLE_GRID.slice(0, 5).map(cell => cell.mode), [0, 1, 2, 3, 4]);
  assert.deepEqual(POINT_STYLE_GRID.slice(5, 10).map(cell => cell.mode), [32, 33, 34, 35, 36]);
  assert.deepEqual(POINT_STYLE_GRID.slice(10, 15).map(cell => cell.mode), [64, 65, 66, 67, 68]);
  assert.deepEqual(POINT_STYLE_GRID.slice(15, 20).map(cell => cell.mode), [96, 97, 98, 99, 100]);
  assert.equal(new Set(POINT_STYLE_GRID.map(cell => `${cell.row}:${cell.column}`)).size, 20);
  assert.equal(new Set(POINT_STYLE_GRID.map(cell => cell.mode)).size, 20);
  for (const cell of POINT_STYLE_GRID) {
    assert.equal(pointGridCellFor(cell.base, cell.surround)?.key, cell.key);
    assert.equal(pointGridCellFromMode(cell.mode)?.key, cell.key);
    assert.equal(encodePointMode(cell.base, cell.surround), cell.mode);
    const decoded = decodePointMode(cell.mode);
    assert.equal(decoded.base, cell.base);
    assert.equal(decoded.surround, cell.surround);
    assert.equal(decoded.supported, true);
  }
  assert.equal(pointGridCellFor(null, 'circle'), null);
  assert.equal(pointGridCellFromMode(5), null);
  assert.equal(pointGridSelectedIndex('cross', 'circle'), 8);
  assert.equal(pointGridSelectedIndex(null, 'none'), -1);
});

test('the Point Style dialog renders the official 4x5 grid, % suffix and OK/Cancel/Help', async () => {
  const dialog = await readModule('components/PointStyleDialog.tsx');
  assert.ok(dialog.includes('POINT_STYLE_GRID.map'));
  assert.ok(dialog.includes('data-point-mode={cell.mode}'));
  assert.ok(dialog.includes('pointGridCellFor(activeDraft.base, activeDraft.surround)'));
  assert.ok(dialog.includes("t('point_style.point_size')"));
  assert.ok(dialog.includes("t('point_style.size_relative_radio')"));
  assert.ok(dialog.includes("t('point_style.size_absolute_radio')"));
  assert.ok(dialog.includes("t('point_style.size_default_radio')"));
  assert.ok(dialog.includes("t('point_style.size_default_note')"));
  assert.ok(dialog.includes('point-style__unit'));
  assert.ok(dialog.includes("activeDraft.sizeMode === 'relative'"));
  assert.ok(dialog.includes("t('dialog.options.ok')"));
  assert.ok(dialog.includes("t('dialog.options.cancel')"));
  assert.ok(dialog.includes("t('dialog.options.help')"));
  assert.ok(dialog.includes("t('dialog.options.help_pending')"));
  assert.ok(dialog.includes('data-pending="true"'));
  assert.ok(dialog.includes('point_style.extension_badge'));
  assert.equal(dialog.includes('point-style__tiles'), false, 'old two-group tiles removed');
  for (const catalog of [zh, en]) {
    for (const key of [
      'point_style.grid_section', 'point_style.grid_label', 'point_style.point_size',
      'point_style.size_relative_radio', 'point_style.size_absolute_radio',
      'point_style.size_default_radio', 'point_style.size_default_note',
      'point_style.extension_badge',
    ]) {
      assert.equal(typeof catalog[key], 'string', key);
      assert.ok(catalog[key].trim().length > 0, key);
    }
  }
});
