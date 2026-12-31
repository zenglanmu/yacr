// Drawing Scale List dialog model + bare SCALELISTEDIT selector + scale status.
import test from 'node:test';
import assert from 'node:assert/strict';
import { HOST_NAMES, readCatalog, readModule } from './helpers.ts';
import { parseCadStatus } from '../src/cad/cad-status.ts';
import { activeScaleOf, scalesOf } from '../src/cad/cad-status-shape.ts';
import { localSelectorFor } from '../src/commands/local-selectors.ts';
import { commandTextForHost, splitCommandText } from '../src/commands/command-text.ts';
import { admitCommandText, setCommandCatalog } from '../src/commands/commands.ts';
import { isScaleListArgument } from '../src/commands/argument-command-predicates.ts';
import {
  activeScaleChoices,
  activeScaleIsNamed,
  activeScaleRow,
  activeScaleStatus,
  cannoScaleCommand,
  formatScaleNumber,
  isCannoscaleArgument,
  isScaleListDialogCommand,
  scaleAddCommand,
  scaleDeleteCommand,
  scaleListRows,
  scaleNameErrorKey,
  scaleRatioErrorKey,
  scaleRatioText,
  scaleRenameCommand,
  scaleToken,
  scaleTypedEditable,
  selectedScaleChoice,
} from '../src/cad/scale-list.ts';
import { scaleStatusLine } from '../src/cad/scale-list-status.ts';

setCommandCatalog([...HOST_NAMES]);

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');

const row100 = { name: '1:100', paperUnits: 1, drawingUnits: 100, factor: 0.01 };
const row21 = { name: '2:1', paperUnits: 2, drawingUnits: 1, factor: 2 };
const active = { name: '1:100', value: 0.01, named: true };
const baseStatus = {
  documentLabel: 'plan.dwg', entityCount: 1, loading: false, importProgress: null,
  error: null, canOpen: true, canNew: true, gridEnabled: true, snapGridEnabled: false,
  snapSpacing: 10, orthoEnabled: false, iblEnabled: false, canSave: true, canPlot: true, canFit: true,
  backend: null, adapter: null, camera: null, importCount: 0, frameCount: 0,
  cursorWorld: null,
  selection: { count: 0, empty: true, rows: [], mixedKeys: [] },
};

test('bare SCALELISTEDIT opens the dialog while typed forms stay argument commands', () => {
  assert.equal(isScaleListDialogCommand('SCALELISTEDIT'), true);
  assert.equal(isScaleListDialogCommand(' scalelistedit '), true);
  assert.equal(isScaleListDialogCommand('SCALELISTEDIT ADD 1:50 1 50'), false);
  assert.equal(isScaleListDialogCommand('-SCALELISTEDIT'), false, 'the dash spelling stays the typed report');
  assert.deepEqual(localSelectorFor('SCALELISTEDIT', 'desktop'), { kind: 'scaleList' });
  assert.deepEqual(localSelectorFor(' scalelistedit ', 'mobile'), { kind: 'scaleList' });
  assert.equal(localSelectorFor('SCALELISTEDIT ADD 1:50 1 50', 'desktop'), null);
  assert.equal(localSelectorFor('-SCALELISTEDIT', 'desktop'), null);
});

test('scale names and ratios validate locally and commands preserve typed spelling', () => {
  assert.equal(scaleNameErrorKey(''), 'scale_list.error.required');
  assert.equal(scaleNameErrorKey('  '), 'scale_list.error.required');
  assert.equal(scaleNameErrorKey('a\nb'), 'scale_list.error.invalid_name');
  assert.equal(scaleNameErrorKey('1" = 1\'-0"'), 'scale_list.error.quote_name');
  assert.equal(scaleNameErrorKey('1:100', ['1:100']), 'scale_list.error.duplicate');
  assert.equal(scaleNameErrorKey('1:100', ['1:100'], '1:100'), null);
  assert.equal(scaleNameErrorKey('1:50', ['1:100']), null);
  assert.equal(scaleRatioErrorKey(''), 'scale_list.error.ratio_required');
  assert.equal(scaleRatioErrorKey('1e2'), 'scale_list.error.ratio_number');
  assert.equal(scaleRatioErrorKey('.5'), 'scale_list.error.ratio_number');
  assert.equal(scaleRatioErrorKey('abc'), 'scale_list.error.ratio_number');
  assert.equal(scaleRatioErrorKey('0'), 'scale_list.error.ratio_positive');
  assert.equal(scaleRatioErrorKey('-2'), 'scale_list.error.ratio_positive');
  assert.equal(scaleRatioErrorKey('0.5'), null);
  assert.equal(scaleToken('1:100'), '1:100');
  assert.equal(scaleToken('my scale'), '"my scale"');
  assert.equal(scaleToken('1" = 1\'-0"'), null);
  assert.equal(scaleTypedEditable('1:100'), true);
  assert.equal(scaleTypedEditable('1" = 1\'-0"'), false);
  assert.equal(scaleAddCommand('my scale', '1', '50'), 'SCALELISTEDIT ADD "my scale" 1 50');
  assert.equal(scaleAddCommand('my scale', '0', '50'), null);
  assert.equal(scaleRenameCommand('1:100', 'my scale'), 'SCALELISTEDIT RENAME 1:100 "my scale"');
  assert.equal(scaleRenameCommand('1" x', 'safe'), null);
  assert.equal(scaleDeleteCommand('my scale'), 'SCALELISTEDIT DELETE "my scale"');
  assert.equal(scaleDeleteCommand('1" x'), null);
  for (const typed of ['SCALELISTEDIT ADD "My Scale" 1 50', 'SCALELISTEDIT RENAME 1:100 "My Scale"']) {
    assert.equal(commandTextForHost(splitCommandText(typed), typed), typed, 'scale names keep case');
  }
  const dashed = '-SCALELISTEDIT ADD "My Scale" 1 50';
  assert.equal(commandTextForHost(splitCommandText(dashed), dashed), dashed, 'the dash spelling keeps case too');
});

test('the local argument grammar mirrors the host scale-list tokenizer', () => {
  for (const ok of [
    '?', 'RESET', 'ADD 1:200 1 200', 'add  "my scale"  1  12 ',
    'ADD half 0.5 2', 'ADD 1:0 1 0', 'RENAME 1:100 1:150',
    'RENAME "old name" "new name"', 'DELETE 1:100', 'DELETE "my scale"',
  ]) {
    assert.equal(isScaleListArgument(ok), true, ok);
  }
  for (const bad of [
    '', 'ADD', 'ADD 1:200', 'ADD 1:200 1', 'ADD 1:200 1 200 EXTRA',
    'ADD 1:200 one 200', 'ADD 1" = 1\'-0" 1 12',
    'RENAME', 'RENAME only', 'RENAME a b c', 'DELETE', 'DELETE a b',
    'RESET now', '? filter', 'LIST',
  ]) {
    assert.equal(isScaleListArgument(bad), false, bad);
  }
  const doc = { documentLabel: 'plan.dwg', loading: false };
  for (const line of [
    'SCALELISTEDIT ?', '-SCALELISTEDIT RESET', 'SCALELISTEDIT ADD "Detail 1:20" 1 20',
    'SCALELISTEDIT RENAME 1:100 1:150', 'scalelistedit delete "my scale"',
  ]) {
    const admission = admitCommandText(line, { status: doc });
    assert.equal(admission.kind, 'admitted', line);
    assert.equal(admission.command, commandTextForHost(splitCommandText(line), line), line);
  }
  assert.equal(admitCommandText('SCALELISTEDIT ADD 1:20 1', { status: doc }).kind, 'unsupported');
});

test('scale status parses strictly and is optional for older hosts', () => {
  const status = parseCadStatus({ ...baseStatus, scales: [row100, row21], activeScale: active });
  assert.equal(scalesOf(status).length, 2);
  assert.equal(activeScaleOf(status)?.name, '1:100');
  const legacy = parseCadStatus({ ...baseStatus });
  assert.deepEqual(scalesOf(legacy), []);
  assert.equal(activeScaleOf(legacy), null);
  assert.equal(activeScaleRow(scalesOf(status), activeScaleOf(status))?.name, '1:100');
  assert.equal(activeScaleRow(scalesOf(status), { name: '1:50', value: 0.02, named: false }), null);
  assert.deepEqual(scaleListRows({ scales: [row100] }), [row100]);
  assert.deepEqual(scaleListRows(null), []);
  assert.equal(activeScaleStatus({ activeScale: active })?.name, '1:100');
  assert.equal(formatScaleNumber(0.01), '0.01');
  assert.equal(formatScaleNumber(1 / 3), '0.333333');
  assert.equal(formatScaleNumber(-0), '0');
  assert.equal(formatScaleNumber(Number.NaN), '—');
  assert.equal(scaleRatioText(row100), '1:100');
  for (const bad of [
    { scales: [{ ...row100, name: '' }] },
    { scales: [{ ...row100, paperUnits: '1' }] },
    { scales: [{ ...row100, factor: Number.NaN }] },
    { activeScale: { ...active, name: '' } },
    { activeScale: { ...active, named: 'yes' } },
  ]) {
    assert.throws(() => parseCadStatus({ ...baseStatus, ...bad }), /CAD_STATUS_INVALID/);
  }
});

test('the Scale List dialog mounts through the shared chrome surface and keys exist', async () => {
  const dialog = await readModule('components/ScaleListDialog.tsx');
  assert.ok(dialog.includes('createPortal('));
  assert.ok(dialog.includes('scaleListRows(shell.status)'));
  assert.ok(dialog.includes('await shell.submitCommand(line)'));
  assert.ok(dialog.includes("import './scale-list.css'"));
  assert.equal(/[\u3400-\u9fff\uf900-\ufaff]/.test(dialog), false, 'no hardcoded CJK');
  const surfaces = await readModule('chrome/surfaces.ts');
  assert.ok(surfaces.includes('readonly scaleList: boolean'));
  assert.ok(surfaces.includes('export function openScaleListDialog()'));
  assert.ok(surfaces.includes('export function closeScaleListDialog()'));
  const chrome = await readModule('components/ChromeSurfaces.tsx');
  assert.ok(chrome.includes('{state.scaleList ? <ScaleListDialog onClose={closeScaleListDialog} /> : null}'));
  const app = await readModule('App.tsx');
  assert.ok(app.includes('openScaleListDialog,'));
  const selectors = await readModule('commands/local-selectors.ts');
  assert.ok(selectors.includes("case 'scaleList': openScaleListDialog(); break;"));
  for (const catalog of [zh, en]) {
    for (const key of ['scale_list.title', 'scale_list.scales',
      'scale_list.empty', 'scale_list.no_document', 'scale_list.add',
      'scale_list.rename', 'scale_list.delete', 'scale_list.add_title', 'scale_list.rename_title',
      'scale_list.add_name', 'scale_list.add_paper', 'scale_list.add_drawing', 'scale_list.create',
      'scale_list.apply_rename', 'scale_list.delete_confirm',
      'scale_list.typed_unavailable', 'scale_list.error.required',
      'scale_list.error.invalid_name', 'scale_list.error.quote_name', 'scale_list.error.duplicate',
      'scale_list.error.ratio_required', 'scale_list.error.ratio_number',
      'scale_list.error.ratio_positive', 'scale_list.error.failed',
      'draw.kind.scalelistedit.hint', 'draw.kind.dashscalelistedit.hint']) {
      assert.equal(typeof catalog[key], 'string', key);
      assert.ok(catalog[key].trim().length > 0, key);
    }
  }
});

test('the scale status line derives the official paper/drawing sentence from the stored row', () => {
  assert.deepEqual(scaleStatusLine({ paperUnits: 1, drawingUnits: 2 }), {
    key: 'scale_list.status_line_single', paper: '1', drawing: '2',
  });
  assert.deepEqual(scaleStatusLine({ paperUnits: 2, drawingUnits: 1 }), {
    key: 'scale_list.status_line_plural', paper: '2', drawing: '1',
  });
  assert.deepEqual(scaleStatusLine({ paperUnits: 0.5, drawingUnits: 2.5 }), {
    key: 'scale_list.status_line_plural', paper: '0.5', drawing: '2.5',
  });
  assert.deepEqual(scaleStatusLine({ paperUnits: 1.0000001, drawingUnits: 100 }), {
    key: 'scale_list.status_line_single', paper: '1', drawing: '100',
  });
});

test('the Scale List dialog shows the status line, official actions and Add/Edit subdialogs', async () => {
  const dialog = await readModule('components/ScaleListDialog.tsx');
  const css = await readModule('components/scale-list.css');
  assert.ok(css.includes('width: min(352px, calc(100vw - 32px))'), 'official 352 width with responsive clamp');
  assert.ok(css.includes('width: min(294px, calc(100vw - 32px))'), 'Edit Scale subdialog 294 width');
  assert.ok(dialog.includes('scaleStatusLine(selectedRow)'));
  assert.ok(dialog.includes("t('scale_list.status_line_single'"));
  assert.ok(dialog.includes("t('scale_list.status_line_plural'"));
  assert.ok(dialog.includes("t('scale_list.status_none')"));
  assert.ok(dialog.includes('data-testid="scale-list-status"'));
  assert.ok(dialog.includes('await shell.submitCommand(line)'));
  assert.ok(dialog.includes('scaleAddCommand('));
  assert.ok(dialog.includes('scaleRenameCommand('));
  assert.ok(dialog.includes('scaleDeleteCommand('));
  assert.ok(dialog.includes('fieldset className="scale-list__group"'), 'Scale List group box');
  assert.ok(dialog.includes('<legend>{t(\'scale_list.scales\')}</legend>'), 'group legend');
  assert.equal(dialog.includes('scale_list.hint'), false, 'no top hint paragraph');
  assert.equal(dialog.includes('scale_list.selected_section'), false, 'no Selected scale card');
  assert.equal(dialog.includes('scale_list.active_section'), false, 'no active scale card');
  assert.equal(dialog.includes('scale_list.pending_note'), false, 'no pending note paragraph');
  assert.equal(dialog.includes('scale_list.current'), false, 'no CANNOSCALE badge');
  assert.equal(dialog.includes('scale-list__badge'), false, 'no badge element');
  assert.equal(dialog.includes('scale-list__card'), false, 'no info cards');
  assert.equal(dialog.includes('scale-list__warning'), false, 'typed_unavailable is not body copy');
  assert.ok(
    dialog.includes('title={busy ? busyTitle : !hasDocument ? notReadyTitle : unavailableTitle}'),
    'typed_unavailable stays on Edit/Delete as a short title beside the busy/no-document reasons',
  );
  assert.ok(dialog.includes('delete_confirm'), 'Delete confirmation is kept');
  assert.equal(dialog.includes('scale-list__pending-note'), false, 'no pending note in the subdialog');

  const actionsStart = dialog.indexOf('className="scale-list__actions"');
  const actionsEnd = dialog.indexOf('className="scale-list__status"', actionsStart);
  assert.ok(actionsStart >= 0 && actionsEnd > actionsStart);
  const actionsBlock = dialog.slice(actionsStart, actionsEnd);
  const buttonOrder = [
    'scale_list.add', 'scale_list.edit', 'scale_list.move_up',
    'scale_list.move_down', 'scale_list.delete', 'scale_list.reset',
  ];
  const indexes = buttonOrder.map(key => actionsBlock.indexOf(key));
  assert.ok(indexes.every(index => index >= 0), 'official action labels present');
  assert.deepEqual([...indexes].sort((left, right) => left - right), indexes, 'official action order');
  assert.ok((actionsBlock.match(/data-pending="true"/g) ?? []).length >= 3,
    'Move Up, Move Down and Reset carry data-pending');
  assert.ok(actionsBlock.includes('title={pendingTitle}'), 'disabled actions keep a short title');

  const footerStart = dialog.indexOf('className="scale-list__footer"');
  const footerEnd = dialog.indexOf('</footer>', footerStart);
  assert.ok(footerStart >= 0 && footerEnd > footerStart);
  const mainFooter = dialog.slice(footerStart, footerEnd);
  const footerKeys = ['dialog.options.ok', 'dialog.options.cancel', 'dialog.options.help'];
  const footerIndexes = footerKeys.map(key => mainFooter.indexOf(`t('${key}')`));
  assert.ok(footerIndexes.every(index => index >= 0), 'OK / Cancel / Help present');
  assert.deepEqual([...footerIndexes].sort((left, right) => left - right), footerIndexes, 'official footer order');

  assert.ok(dialog.includes("t('scale_list.add_dialog_title')"));
  assert.ok(dialog.includes("t('scale_list.edit_title')"));
  assert.ok(dialog.includes("t('scale_list.group_scale_name')"));
  assert.ok(dialog.includes("t('scale_list.name_label')"));
  assert.ok(dialog.includes("t('scale_list.group_scale_properties')"));
  assert.ok(dialog.includes("t('scale_list.paper_label')"));
  assert.ok(dialog.includes("t('scale_list.drawing_label')"));
  assert.ok(dialog.includes("t('scale_list.ratio_edit_pending')"));
  assert.ok(dialog.includes("t('scale_list.pending_title')"));
  assert.ok(dialog.includes("t('dialog.options.ok')"));
  assert.ok(dialog.includes("t('dialog.options.cancel')"));
  assert.ok(dialog.includes("t('dialog.options.help')"));
  assert.ok(dialog.includes("t('dialog.options.help_pending')"));
  assert.ok((dialog.match(/data-pending="true"/g) ?? []).length >= 5);
  assert.equal(/[\u3400-\u9fff\uf900-\ufaff]/.test(dialog), false, 'no hardcoded CJK');

  for (const catalog of [zh, en]) {
    for (const key of [
      'scale_list.edit', 'scale_list.edit_title', 'scale_list.add_dialog_title',
      'scale_list.group_scale_name', 'scale_list.name_label',
      'scale_list.group_scale_properties', 'scale_list.paper_label',
      'scale_list.drawing_label', 'scale_list.ratio_edit_pending',
      'scale_list.status_line_single', 'scale_list.status_line_plural',
      'scale_list.status_none', 'scale_list.move_up', 'scale_list.move_down',
      'scale_list.reset', 'scale_list.pending_title',
    ]) {
      assert.equal(typeof catalog[key], 'string', key);
      assert.ok(catalog[key].trim().length > 0, key);
    }
  }
  assert.equal(en['scale_list.scales'], 'Scale List');
  assert.equal(zh['scale_list.scales'], '比例列表');
  for (const key of [
    'scale_list.delete_confirm', 'scale_list.typed_unavailable',
    'scale_list.ratio_edit_pending', 'scale_list.pending_title',
  ]) {
    assert.equal(/\b(AutoCAD|2024)\b|not modelled|未建模|grammar|宿主/i.test(en[key]), false, key);
    assert.equal(/\b(AutoCAD|2024)\b|未建模|语法|宿主/i.test(zh[key]), false, key);
    assert.ok(en[key].length <= 60, `${key} stays short`);
  }
});

// The status-bar selector uses the drawing's real scale rows and dispatches
// the typed `CANNOSCALE <name>` write; the host stays the authority.
test('CANNOSCALE selector choices come from real rows and stay read-back safe', () => {
  const rows = [
    { name: '1:1', paperUnits: 1, drawingUnits: 1, factor: 1 },
    { name: 'Detail 1:20', paperUnits: 1, drawingUnits: 20, factor: 0.05 },
    { name: '1" = 1\'-0"', paperUnits: 1, drawingUnits: 12, factor: 1 / 12 },
  ];
  const status = {
    scales: rows,
    activeScale: { name: 'Detail 1:20', value: 0.05, named: true },
  };
  const choices = activeScaleChoices(status);
  assert.deepEqual(choices.map(choice => choice.name), rows.map(row => row.name));
  assert.deepEqual(choices.map(choice => choice.selected), [false, true, false]);
  assert.equal(choices[0].command, 'CANNOSCALE 1:1');
  assert.equal(choices[1].command, 'CANNOSCALE "Detail 1:20"');
  assert.equal(choices[2].command, null, 'a double-quote name is untypeable');
  assert.equal(choices[2].disabled, true, 'untypeable rows are disabled, not rewritten');
  assert.equal(selectedScaleChoice(choices), 'Detail 1:20');
  assert.equal(activeScaleIsNamed(status), true);

  // A stored active name not in the table is never invented as a row; the
  // selector still lists only real rows and exposes the fallback flag.
  const fallback = {
    scales: [rows[0]],
    activeScale: { name: '1:100', value: 0.01, named: false },
  };
  assert.deepEqual(activeScaleChoices(fallback).map(choice => choice.selected), [false]);
  assert.equal(selectedScaleChoice(activeScaleChoices(fallback)), '');
  assert.equal(activeScaleIsNamed(fallback), false);

  // No rows and no active block -> no choices (the chip renders nothing).
  assert.deepEqual(activeScaleChoices({}), []);
  assert.deepEqual(activeScaleChoices(null), []);
  assert.equal(cannoScaleCommand('1:100'), 'CANNOSCALE 1:100');
  assert.equal(cannoScaleCommand(''), null);
  assert.equal(cannoScaleCommand('1" = 1\'-0"'), null);

  // The frontend syntax predicate mirrors the host grammar.
  assert.equal(isCannoscaleArgument('1:100'), true);
  assert.equal(isCannoscaleArgument('Detail 1:20'), true);
  assert.equal(isCannoscaleArgument('"Detail 1:20"'), true);
  for (const bad of ['', '   ', '"unterminated', '1" = 1\'-0"', 'a\nb']) {
    assert.equal(isCannoscaleArgument(bad), false, `${JSON.stringify(bad)} is refused`);
  }
});
