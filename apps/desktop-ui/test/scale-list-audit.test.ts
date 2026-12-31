// Edit Drawing Scales (bare SCALELISTEDIT) audit: stored rows / active scale /
// status line, Add / Edit / Delete / Reset / OK / Cancel through the real
// `cad_status.scales` + `cad_status.activeScale` fields and the existing
// `SCALELISTEDIT ADD/RENAME/DELETE` commands, empty / no-document / loading /
// command-error / busy states, name and ratio validation, long-name ellipsis
// with title, button title/aria/disabled, keyboard/Tab/initial focus/restore/
// Escape/busy close lock, >=22px touch targets, narrow-window scrolling without
// overflow, CSS scope, catalog-key closure without new keys or hard-coded
// CJK/product copy, and no extra I/O or status writes.
//
// Source and pure-model assertions only: no DOM mount and no compile/test
// command is run by this suite.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import { parseCadStatus } from '../src/cad/cad-status.ts';
import { activeScaleOf, scalesOf } from '../src/cad/cad-status-shape.ts';
import { isScaleListArgument } from '../src/commands/argument-command-predicates.ts';
import { commandTextForHost, splitCommandText } from '../src/commands/command-text.ts';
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

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');

const CJK = /[\u3400-\u4dbf\u4e00-\u9fff\u3000-\u303f\uff00-\uffef]/;
const PRODUCT = /\b(?:AutoCAD|Revit|SolidWorks|ArchiCAD|BricsCAD|YACR|2024)\b/i;
const DEV_NOTE = /\b(?:TODO|FIXME|XXX|HACK)\b/;
const DIRECT_IO = /\b(?:fetch|XMLHttpRequest|localStorage|sessionStorage|indexedDB|WebSocket)\b|@tauri-apps|\binvoke\s*\(|node:fs|\breadFile\b|\bwriteFile\b/;
const STATUS_WRITE = /\b(?:cad_status|setStatus|writeStatus|saveStatus)\b/;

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

function stripComments(text) {
  return text.replace(/\/\*[\s\S]*?\*\//g, '').replace(/^\s*\/\/.*$/gm, '');
}

function selectorsOf(css) {
  const code = stripComments(css);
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
  const code = stripComments(css).replace(/@media[^{]*\{[\s\S]*?\}\s*\}/g, '');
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

function buttonSliceAt(source, index) {
  const start = source.lastIndexOf('<Button', index);
  const end = source.indexOf('</Button>', index);
  assert.ok(start >= 0 && end > start, 'expected a complete Button element');
  return source.slice(start, end + '</Button>'.length);
}

test('stored rows, active scale, validation and the command builders stay closed', () => {
  // Only the real cad_status.scales / activeScale projection is read.
  assert.deepEqual(scaleListRows(null), []);
  assert.deepEqual(scaleListRows(undefined), []);
  assert.deepEqual(scaleListRows({}), []);
  assert.deepEqual(scaleListRows({ scales: [row100, row21] }), [row100, row21]);
  assert.equal(activeScaleStatus(null), null);
  assert.equal(activeScaleStatus({}), null);
  assert.equal(activeScaleStatus({ activeScale: active })?.name, '1:100');
  assert.equal(activeScaleRow([row100, row21], active)?.name, '1:100');
  assert.equal(activeScaleRow([row100], { name: ' 1:100 ', value: 0.01, named: true })?.name, '1:100');
  assert.equal(activeScaleRow([row100], { name: '1:50', value: 0.02, named: false }), null);
  assert.equal(activeScaleRow([row100], null), null);
  assert.equal(activeScaleIsNamed({ activeScale: active }), true);
  assert.equal(activeScaleIsNamed({ activeScale: { ...active, named: false } }), false);

  const status = parseCadStatus({ ...baseStatus, scales: [row100, row21], activeScale: active });
  assert.equal(scalesOf(status).length, 2);
  assert.equal(activeScaleOf(status)?.name, '1:100');
  for (const bad of [
    { scales: [{ ...row100, name: '' }] },
    { scales: [{ ...row100, paperUnits: '1' }] },
    { activeScale: { ...active, named: 'yes' } },
  ]) {
    assert.throws(() => parseCadStatus({ ...baseStatus, ...bad }), /CAD_STATUS_INVALID/);
  }

  // Name rules mirror the host grammar: non-empty single line, no double quote,
  // case-insensitive uniqueness (a rename ignores its own stored row).
  assert.equal(scaleNameErrorKey(''), 'scale_list.error.required');
  assert.equal(scaleNameErrorKey('   '), 'scale_list.error.required');
  assert.equal(scaleNameErrorKey('a\tb'), 'scale_list.error.invalid_name');
  assert.equal(scaleNameErrorKey('a\nb'), 'scale_list.error.invalid_name');
  assert.equal(scaleNameErrorKey('a\u007fb'), 'scale_list.error.invalid_name');
  assert.equal(scaleNameErrorKey('1" = 1\'-0"'), 'scale_list.error.quote_name');
  assert.equal(scaleNameErrorKey('1:100', ['1:100']), 'scale_list.error.duplicate');
  assert.equal(scaleNameErrorKey('1:100', ['1:100'], '1:100'), null);
  assert.equal(scaleNameErrorKey('1:100', ['1:50', '1:100'], '1:50'), 'scale_list.error.duplicate');
  assert.equal(scaleNameErrorKey(' 1:50 ', ['1:100']), null);

  // Ratio rules are the host decimal grammar, positive and finite only.
  assert.equal(scaleRatioErrorKey(''), 'scale_list.error.ratio_required');
  assert.equal(scaleRatioErrorKey('  '), 'scale_list.error.ratio_required');
  for (const bad of ['1e2', '.5', '1.', 'abc', '1/2', '0x10', 'Infinity', 'NaN']) {
    assert.equal(scaleRatioErrorKey(bad), 'scale_list.error.ratio_number', bad);
  }
  for (const bad of ['0', '-2', '-0.5', '+0']) {
    assert.equal(scaleRatioErrorKey(bad), 'scale_list.error.ratio_positive', bad);
  }
  for (const ok of ['1', '0.5', '100', '+2', ' 1.25 ']) {
    assert.equal(scaleRatioErrorKey(ok), null, ok);
  }

  // Token quoting and the typed editability check.
  assert.equal(scaleToken('1:100'), '1:100');
  assert.equal(scaleToken('my scale'), '"my scale"');
  assert.equal(scaleToken(''), null);
  assert.equal(scaleToken('a"b'), null);
  assert.equal(scaleToken('a\nb'), null);
  assert.equal(scaleTypedEditable('1:100'), true);
  assert.equal(scaleTypedEditable('my scale'), true);
  assert.equal(scaleTypedEditable('1" = 1\'-0"'), false);

  // Exact typed command lines over the existing SCALELISTEDIT grammar.
  const add = scaleAddCommand('my scale', ' 1 ', '50');
  const rename = scaleRenameCommand('1:100', 'my scale');
  const remove = scaleDeleteCommand('my scale');
  assert.equal(add, 'SCALELISTEDIT ADD "my scale" 1 50');
  assert.equal(rename, 'SCALELISTEDIT RENAME 1:100 "my scale"');
  assert.equal(remove, 'SCALELISTEDIT DELETE "my scale"');
  assert.equal(scaleAddCommand('my scale', '0', '50'), null);
  assert.equal(scaleAddCommand('my scale', '1', '1e2'), null);
  assert.equal(scaleAddCommand('a"b', '1', '50'), null);
  assert.equal(scaleRenameCommand('1" x', 'safe'), null);
  assert.equal(scaleRenameCommand('1:100', ''), null);
  assert.equal(scaleDeleteCommand('1" x'), null);
  for (const line of [add, rename, remove]) {
    const split = splitCommandText(line);
    assert.equal(split.name, 'SCALELISTEDIT');
    assert.equal(isScaleListArgument(split.argument), true, line);
    assert.equal(commandTextForHost(split, line), line, 'scale names keep their typed case');
  }
  assert.equal(isScaleListDialogCommand('SCALELISTEDIT'), true);
  assert.equal(isScaleListDialogCommand(' scalelistedit '), true);
  assert.equal(isScaleListDialogCommand('SCALELISTEDIT ADD 1:50 1 50'), false);
  assert.equal(isScaleListDialogCommand('-SCALELISTEDIT'), false);

  // Number/status formatting has no invented row fields.
  assert.equal(formatScaleNumber(0.01), '0.01');
  assert.equal(formatScaleNumber(1 / 3), '0.333333');
  assert.equal(formatScaleNumber(-0), '0');
  assert.equal(formatScaleNumber(Number.NaN), '—');
  assert.equal(formatScaleNumber(undefined), '—');
  assert.equal(scaleRatioText(row100), '1:100');
  assert.deepEqual(scaleStatusLine({ paperUnits: 1, drawingUnits: 100 }), {
    key: 'scale_list.status_line_single', paper: '1', drawing: '100',
  });
  assert.deepEqual(scaleStatusLine({ paperUnits: 2, drawingUnits: 1 }), {
    key: 'scale_list.status_line_plural', paper: '2', drawing: '1',
  });

  // The status-bar CANNOSCALE selector stays read-back safe (same module).
  const rows = [
    { name: '1:1', paperUnits: 1, drawingUnits: 1, factor: 1 },
    { name: 'Detail 1:20', paperUnits: 1, drawingUnits: 20, factor: 0.05 },
    { name: '1" = 1\'-0"', paperUnits: 1, drawingUnits: 12, factor: 1 / 12 },
  ];
  const choices = activeScaleChoices({
    scales: rows,
    activeScale: { name: 'Detail 1:20', value: 0.05, named: true },
  });
  assert.deepEqual(choices.map(choice => choice.command), [
    'CANNOSCALE 1:1', 'CANNOSCALE "Detail 1:20"', null,
  ]);
  assert.deepEqual(choices.map(choice => choice.disabled), [false, false, true]);
  assert.deepEqual(choices.map(choice => choice.selected), [false, true, false]);
  assert.equal(selectedScaleChoice(choices), 'Detail 1:20');
  assert.equal(cannoScaleCommand(''), null);
  assert.equal(cannoScaleCommand('1" = 1\'-0"'), null);
  assert.equal(isCannoscaleArgument('Detail 1:20'), true);
  for (const bad of ['', '   ', '"unterminated', '1" = 1\'-0"', 'a\nb']) {
    assert.equal(isCannoscaleArgument(bad), false, JSON.stringify(bad));
  }
});

test('dialog states, fields and commands come from the real host model only', async () => {
  const dialog = await readModule('components/ScaleListDialog.tsx');

  // Only the read-only status projection and the single submitCommand channel.
  const shellMembers = [...dialog.matchAll(/\bshell\.([A-Za-z0-9_]+)/g)].map(match => match[1]);
  assert.deepEqual([...new Set(shellMembers)].sort(), ['status', 'submitCommand'].sort());
  assert.equal((dialog.match(/await shell\.submitCommand\(/g) ?? []).length, 1);
  assert.ok(dialog.includes('await shell.submitCommand(line)'));

  // Real rows/active/status/commands, no invented fields or commands.
  for (const token of [
    'scaleListRows(shell.status)',
    'activeScaleStatus(shell.status)',
    'activeScaleRow(rows, active)',
    'scaleStatusLine(selectedRow)',
    'scaleTypedEditable(selectedRow.name)',
    'formatScaleNumber(selectedRow?.paperUnits)',
    'formatScaleNumber(selectedRow?.drawingUnits)',
    'scaleNameErrorKey(addName, rows.map(row => row.name))',
    'scaleNameErrorKey(editName, rows.map(row => row.name), selectedRow.name)',
    'scaleRatioErrorKey(addPaper)',
    'scaleRatioErrorKey(addDrawing)',
    'const line = scaleAddCommand(addName, addPaper, addDrawing);',
    'await run(line, addName.trim())',
    'const next = editName.trim();',
    'scaleRenameCommand(selectedRow.name, next)',
    'scaleDeleteCommand(selectedRow.name)',
    'if (next === selectedRow.name) {',
  ]) {
    assert.ok(dialog.includes(token), `missing ${token}`);
  }
  assert.equal(dialog.includes('localStorage'), false);
  assert.equal(dialog.includes('invoke('), false);

  // Loading and no-document are distinct states; empty rows are a status
  // notice; command failures and local validation errors are alerts.
  assert.ok(dialog.includes('const loading = shell.status?.loading === true;'));
  assert.ok(dialog.includes('const hasDocument = Boolean(shell.status?.documentLabel) && !loading;'));
  assert.ok(dialog.includes("t(loading ? 'field.loading' : 'scale_list.no_document')"));
  assert.ok(dialog.includes('<p className="scale-list__notice" role="status">{t(\'scale_list.empty\')}</p>'));
  assert.ok(dialog.includes('className="scale-list__notice" role="status"'));
  assert.ok(dialog.includes("t('scale_list.error.failed', { reason: reasonText(reason) })"));
  assert.ok(dialog.includes("setError(t(errorKey))"));
  assert.ok(dialog.includes('className="scale-list__error" role="alert"'));
  assert.ok(dialog.includes("t('scale_list.scales')"));
  assert.ok(dialog.includes("'scale_list.no_document'"));
  assert.ok(dialog.includes("t('scale_list.status_none')"));
  assert.ok(dialog.includes("t('scale_list.status_line_single'"));
  assert.ok(dialog.includes("t('scale_list.status_line_plural'"));
  assert.ok(dialog.includes('data-testid="scale-list-status"'));
  assert.ok(dialog.includes('scale-list__status'));

  // Rows show the stored name with aria state and a full-name title; the row
  // button and the long-name span both expose the name, not a rewritten label.
  assert.ok(dialog.includes('data-scale-name={row.name}'));
  assert.ok(dialog.includes('aria-pressed={row.name === selected}'));
  assert.ok(dialog.includes("aria-current={row.name === activeRow?.name ? 'true' : undefined}"));
  assert.ok(dialog.includes('data-autofocus={row.name === selected ? \'true\' : undefined}'));
  assert.ok(dialog.includes('className="scale-list__row-name" title={row.name}'));
  assert.ok(dialog.includes('title={busy ? busyTitle : row.name}'));
  assert.ok(dialog.includes('disabled={disabled}'));
  assert.ok(dialog.includes('onClick={() => setSelected(row.name)}'));

  // Add / Edit / Delete are real forms over the existing grammar; Edit keeps
  // the ratio fields read-only because the host has no ratio-edit command.
  assert.ok(dialog.includes('scaleAddCommand('));
  assert.ok(dialog.includes('scaleRenameCommand('));
  assert.ok(dialog.includes('scaleDeleteCommand('));
  assert.ok(dialog.includes('onSubmit={event => { void (mode === \'add\' ? submitAdd(event) : submitEdit(event)); }}'));
  assert.ok(dialog.includes("mode === 'add' ? addName : editName"));
  assert.ok(dialog.includes("mode === 'add' ? addPaper : formatScaleNumber(selectedRow?.paperUnits)"));
  assert.ok(dialog.includes("mode === 'add' ? addDrawing : formatScaleNumber(selectedRow?.drawingUnits)"));
  assert.ok(dialog.includes('disabled={busy || mode === \'edit\'}'));
  assert.ok(dialog.includes("data-pending={mode === 'edit' ? 'true' : undefined}"));
  assert.ok(dialog.includes("title={mode === 'edit' ? t('scale_list.ratio_edit_pending') : undefined}"));
  assert.ok(dialog.includes("mode === 'add' ? t('scale_list.add_dialog_title') : t('scale_list.edit_title')"));
  assert.ok(dialog.includes("t('scale_list.add_dialog_title')"));
  assert.ok(dialog.includes("t('scale_list.edit_title')"));
  assert.ok(dialog.includes("t('scale_list.group_scale_name')"));
  assert.ok(dialog.includes("t('scale_list.name_label')"));
  assert.ok(dialog.includes("t('scale_list.group_scale_properties')"));
  assert.ok(dialog.includes("t('scale_list.paper_label')"));
  assert.ok(dialog.includes("t('scale_list.drawing_label')"));

  // Delete is a two-choice confirmation alert, only for an editable row.
  assert.ok(dialog.includes('<div className="scale-list__confirm" role="alert">'));
  assert.ok(dialog.includes("t('scale_list.delete_confirm', { name: selectedRow.name })"));
  assert.ok(dialog.includes('onClick={() => { void confirmDelete(); }}'));
  assert.ok(dialog.includes('onClick={closeSub}'));

  // The official action column order and the pending/disabled actions.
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
  assert.equal((actionsBlock.match(/data-pending="true"/g) ?? []).length, 3,
    'Move Up, Move Down and Reset carry data-pending');
  assert.ok(actionsBlock.includes('title={pendingTitle}'));
  assert.ok(actionsBlock.includes("t('scale_list.move_up')"));
  assert.ok(actionsBlock.includes("t('scale_list.move_down')"));
  assert.ok(actionsBlock.includes("t('scale_list.reset')"));

  // OK/Cancel close the immediate-mode dialog; Help stays pending.
  const footerStart = dialog.indexOf('className="scale-list__footer"');
  const footerEnd = dialog.indexOf('</footer>', footerStart);
  assert.ok(footerStart >= 0 && footerEnd > footerStart);
  const mainFooter = dialog.slice(footerStart, footerEnd);
  const footerKeys = ['dialog.options.ok', 'dialog.options.cancel', 'dialog.options.help'];
  const footerIndexes = footerKeys.map(key => mainFooter.indexOf(`t('${key}')`));
  assert.ok(footerIndexes.every(index => index >= 0), 'OK / Cancel / Help present');
  assert.deepEqual([...footerIndexes].sort((left, right) => left - right), footerIndexes, 'official footer order');
  const footerHelp = buttonSliceAt(mainFooter, mainFooter.indexOf("t('dialog.options.help')"));
  assert.ok(footerHelp.includes('disabled'));
  assert.ok(footerHelp.includes('data-pending="true"'));
  assert.ok(footerHelp.includes("title={t('dialog.options.help_pending')}"));
});

test('modal focus, Tab containment, Escape, backdrop and busy close stay guarded', async () => {
  const dialog = await readModule('components/ScaleListDialog.tsx');

  // Both modal cards are labelled dialogs with a busy flag and a focusable root.
  assert.equal((dialog.match(/role="dialog"/g) ?? []).length, 2);
  assert.equal((dialog.match(/aria-modal="true"/g) ?? []).length, 2);
  assert.ok(dialog.includes('aria-labelledby="scale-list-heading"'));
  assert.ok(dialog.includes('aria-labelledby="scale-list-sub-heading"'));
  assert.equal((dialog.match(/aria-busy=\{busy \|\| undefined\}/g) ?? []).length, 2);
  assert.equal((dialog.match(/tabIndex=\{-1\}/g) ?? []).length, 2);
  assert.ok(dialog.includes('data-testid="scale-list"'));
  assert.ok(dialog.includes('data-testid="scale-list-subdialog"'));

  // Tab is trapped inside the active card in both directions.
  assert.ok(dialog.includes('function trapTabKey(event: KeyboardEvent, node: HTMLElement | null): void'));
  assert.ok(dialog.includes('const FOCUSABLE = ['));
  assert.ok(dialog.includes("'button:not([disabled])',"));
  assert.ok(dialog.includes("'[tabindex]:not([tabindex=\"-1\"])',"));
  assert.ok(dialog.includes('element.getClientRects().length > 0'));
  assert.ok(dialog.includes('const inside = active !== null && active !== node && node.contains(active);'));
  assert.ok(dialog.includes('event.shiftKey && (!inside || active === first)'));
  assert.ok(dialog.includes('!event.shiftKey && (!inside || active === last)'));
  assert.ok(dialog.includes("if (event.key === 'Tab') trapTabKey(event, subOpen ? subDialogRef.current : dialogRef.current);"));

  // Escape closes the subdialog/delete confirmation first, never closes while
  // busy or behind a handled event, and the shell never sees the same press.
  assert.ok(dialog.includes('if (event.isComposing || event.keyCode === 229) return;'));
  assert.ok(dialog.includes('if (event.defaultPrevented) return;'));
  assert.ok(dialog.includes('event.preventDefault();'));
  assert.ok(dialog.includes('event.stopPropagation();'));
  assert.ok(dialog.includes('if (busy) return;'));
  assert.ok(dialog.includes('if (mode !== \'none\') {'));
  assert.ok(dialog.includes('requestClose();'));
  assert.ok(dialog.includes('}, [busy, mode, onClose, subOpen]);'));
  assert.ok(dialog.includes("window.addEventListener('keydown', onKeyDown, true)"));

  // A write in flight locks every dismissal path.
  assert.match(dialog, /function requestClose\(\): void \{\s*if \(busy\) return;\s*onClose\(\);\s*\}/);
  assert.ok(dialog.includes('onPointerDown={event => { if (event.target === event.currentTarget) requestClose(); }}'));
  assert.ok(dialog.includes('onPointerDown={event => { if (event.target === event.currentTarget) closeSub(); }}'));
  assert.match(dialog, /function closeSub\(\) \{\s*if \(busy\) return;/);
  assert.match(dialog, /function openAdd\(\) \{\s*if \(busy\) return;/);
  assert.match(dialog, /function openEdit\(\) \{\s*if \(!selectedRow \|\| !editable \|\| busy\) return;/);
  assert.match(dialog, /function openDelete\(\) \{\s*if \(!selectedRow \|\| !editable \|\| busy\) return;/);
  assert.match(dialog, /async function submitAdd\(event: React\.FormEvent<HTMLFormElement>\) \{\s*event\.preventDefault\(\);\s*if \(busy\) return;/);
  assert.match(dialog, /async function submitEdit\(event: React\.FormEvent<HTMLFormElement>\) \{\s*event\.preventDefault\(\);\s*if \(!selectedRow \|\| !editable \|\| busy\) return;/);
  assert.match(dialog, /async function confirmDelete\(\) \{\s*if \(!selectedRow \|\| !editable \|\| busy\) return;/);
  assert.ok(dialog.includes('if (busy) return false;'));

  const closeIndex = dialog.indexOf("label={t('dialog.options.close')}");
  const closeStart = dialog.lastIndexOf('<IconButton', closeIndex);
  const closeEnd = dialog.indexOf('/>', closeIndex) + 2;
  assert.ok(closeStart >= 0 && closeEnd > closeStart);
  const closeSlice = dialog.slice(closeStart, closeEnd);
  assert.ok(closeSlice.includes("title={busy ? busyTitle : t('dialog.options.close')}"));
  assert.ok(closeSlice.includes('disabled={busy}'));
  assert.ok(closeSlice.includes('onClick={requestClose}'));

  const footerStart = dialog.indexOf('className="scale-list__footer"');
  const mainFooter = dialog.slice(footerStart, dialog.indexOf('</footer>', footerStart));
  const okButton = buttonSliceAt(mainFooter, mainFooter.indexOf("t('dialog.options.ok')"));
  assert.ok(okButton.includes('disabled={busy}'));
  assert.ok(okButton.includes('title={busy ? busyTitle : undefined}'));
  assert.ok(okButton.includes('onClick={requestClose}'));
  const cancelButton = buttonSliceAt(mainFooter, mainFooter.indexOf("t('dialog.options.cancel')"));
  assert.ok(cancelButton.includes('disabled={busy}'));
  assert.ok(cancelButton.includes('title={busy ? busyTitle : undefined}'));
  assert.ok(cancelButton.includes('onClick={requestClose}'));

  const subFooterStart = dialog.indexOf('className="scale-list__sub-footer"');
  const subFooter = dialog.slice(subFooterStart, dialog.indexOf('</footer>', subFooterStart));
  const subOk = buttonSliceAt(subFooter, subFooter.indexOf("t('dialog.options.ok')"));
  assert.ok(subOk.includes('type="submit"'));
  assert.ok(subOk.includes('disabled={busy}'));
  assert.ok(subOk.includes('title={busy ? busyTitle : undefined}'));
  const subCancel = buttonSliceAt(subFooter, subFooter.indexOf("t('dialog.options.cancel')"));
  assert.ok(subCancel.includes('disabled={busy}'));
  assert.ok(subCancel.includes('title={busy ? busyTitle : undefined}'));
  assert.ok(subCancel.includes('onClick={closeSub}'));

  const confirmStart = dialog.indexOf('className="scale-list__confirm"');
  const confirmBlock = dialog.slice(confirmStart, dialog.indexOf(') : null}', confirmStart));
  assert.equal((confirmBlock.match(/disabled=\{busy\}/g) ?? []).length, 2, 'confirm/cancel lock');
  assert.equal((confirmBlock.match(/title=\{busy \? busyTitle : undefined\}/g) ?? []).length, 2);

  // Busy/no-document/loading reasons are exposed as short titles on the
  // actions that are disabled because of them.
  assert.ok(dialog.includes("const busyTitle = busy ? t('linux.busy') : undefined;"));
  assert.ok(dialog.includes('const notReadyTitle = !hasDocument'));
  assert.ok(dialog.includes("? t(loading ? 'field.loading' : 'scale_list.no_document')"));
  assert.ok(dialog.includes('title={busy ? busyTitle : notReadyTitle}'));
  assert.equal(
    (dialog.match(/title=\{busy \? busyTitle : !hasDocument \? notReadyTitle : unavailableTitle\}/g) ?? []).length,
    2,
    'Edit and Delete carry the busy/no-document/unavailable title',
  );

  // Initial focus prefers the selected row then the first live control; the
  // opener gets focus back only when it is still connected.
  assert.ok(dialog.includes("root?.querySelector<HTMLElement>('[data-autofocus=\"true\"]:not(:disabled)')"));
  assert.ok(dialog.includes("root?.querySelector<HTMLElement>('[data-scale-name]:not(:disabled)')"));
  assert.ok(dialog.includes("root?.querySelector<HTMLElement>('button:not(:disabled)')"));
  assert.ok(dialog.includes('else dialogRef.current?.focus?.({ preventScroll: true });'));
  assert.ok(dialog.includes('previous && previous.isConnected'));
  assert.ok(dialog.includes('previous.focus({ preventScroll: true })'));

  // Leaving Add/Edit/Delete hands focus back to its opener (or the selected
  // row when the opener is gone), not to the document body.
  assert.ok(dialog.includes('const previousModeRef = useRef<InlineMode>(\'none\');'));
  assert.ok(dialog.includes('if (previousMode === \'none\' || mode !== \'none\') return;'));
  assert.ok(dialog.includes('addButtonRef.current'));
  assert.ok(dialog.includes('editButtonRef.current'));
  assert.ok(dialog.includes('deleteButtonRef.current'));
  assert.ok(dialog.includes('if (opener !== null && !opener.disabled) {'));
  assert.equal((dialog.match(/ref=\{addButtonRef\}/g) ?? []).length, 1);
  assert.equal((dialog.match(/ref=\{editButtonRef\}/g) ?? []).length, 1);
  assert.equal((dialog.match(/ref=\{deleteButtonRef\}/g) ?? []).length, 1);
  assert.ok(dialog.includes('fallback.focus({ preventScroll: true })'));
});

test('sources stay free of CJK, product copy, dev notes, extra I/O and status writes', async () => {
  const modules = {
    dialog: await readModule('components/ScaleListDialog.tsx'),
    model: await readModule('cad/scale-list.ts'),
    status: await readModule('cad/scale-list-status.ts'),
    css: await readModule('components/scale-list.css'),
  };
  for (const [name, source] of Object.entries(modules)) {
    const code = stripComments(source);
    assert.equal(CJK.test(source), false, `${name}: hardcoded CJK`);
    assert.equal(DEV_NOTE.test(code), false, `${name}: development note`);
    assert.equal(PRODUCT.test(code), false, `${name}: product name`);
  }
  for (const name of ['dialog', 'model', 'status']) {
    assert.equal(DIRECT_IO.test(stripComments(modules[name])), false, `${name}: direct I/O`);
    assert.equal(STATUS_WRITE.test(stripComments(modules[name])), false, `${name}: status write`);
  }
  assert.equal(STATUS_WRITE.test(stripComments(modules.css)), false, 'css: status write');

  // Every catalog key the dialog/model can reach exists in both locales. No
  // new shared key was invented: only already-live dialog/field/busy keys.
  const usedKeys = new Set();
  for (const source of [modules.dialog, modules.model, modules.status]) {
    for (const match of source.matchAll(/\bt\(\s*'([^']+)'/g)) usedKeys.add(match[1]);
    for (const match of source.matchAll(/'(scale_list\.[A-Za-z0-9_.]+)'/g)) usedKeys.add(match[1]);
  }
  // Dynamic keys chosen by the model helpers.
  for (const key of [
    'field.loading',
    'scale_list.error.required', 'scale_list.error.invalid_name',
    'scale_list.error.quote_name', 'scale_list.error.duplicate',
    'scale_list.error.ratio_required', 'scale_list.error.ratio_number',
    'scale_list.error.ratio_positive',
    'scale_list.status_line_single', 'scale_list.status_line_plural',
  ]) {
    usedKeys.add(key);
  }
  for (const key of usedKeys) {
    assert.equal(typeof en[key], 'string', `en missing ${key}`);
    assert.equal(typeof zh[key], 'string', `zh-CN missing ${key}`);
    assert.ok(en[key].trim().length > 0, `en empty ${key}`);
    assert.ok(zh[key].trim().length > 0, `zh-CN empty ${key}`);
    assert.equal(PRODUCT.test(en[key]), false, `en product name in ${key}`);
    assert.equal(PRODUCT.test(zh[key]), false, `zh-CN product name in ${key}`);
  }
  const sharedAllowed = new Set([
    'field.loading', 'linux.busy',
    'dialog.options.close', 'dialog.options.ok', 'dialog.options.cancel',
    'dialog.options.help', 'dialog.options.help_pending',
  ]);
  for (const match of modules.dialog.matchAll(/\bt\(\s*'([^']+)'/g)) {
    const key = match[1];
    if (key.startsWith('scale_list.')) continue;
    assert.ok(sharedAllowed.has(key), `unexpected shared key ${key}`);
  }
  const scaleKeys = key => key.startsWith('scale_list.');
  assert.deepEqual(
    Object.keys(en).filter(scaleKeys).sort(),
    Object.keys(zh).filter(scaleKeys).sort(),
    'scale_list keys match between locales',
  );
});

test('CSS stays scoped, ellipsizes long names and keeps >=22px targets without overflow', async () => {
  const css = await readModule('components/scale-list.css');
  const selectors = selectorsOf(css);
  assert.ok(selectors.length > 30, 'the stylesheet was parsed');
  for (const selector of selectors) {
    assert.ok(selector.startsWith('.scale-list'), `unscoped selector: ${selector}`);
  }

  const card = declarationsFor(css, '.scale-list');
  assert.equal(card.width, 'min(352px, calc(100vw - 32px))');
  assert.equal(card['min-height'], '0');
  assert.equal(card.overflow, 'hidden');
  assert.ok(css.includes('max-height: calc(100vh - 32px);'));
  assert.ok(css.includes('max-height: calc(100dvh - 32px);'));
  const subCard = declarationsFor(css, '.scale-list__subdialog');
  assert.equal(subCard.width, 'min(294px, calc(100vw - 32px))');
  assert.equal(subCard['min-height'], '0');
  assert.equal(subCard.overflow, 'hidden');

  // Narrow cards scroll their body/sub-body and never widen past the viewport.
  const backdrop = declarationsFor(css, '.scale-list__backdrop');
  assert.equal(backdrop.position, 'fixed');
  assert.equal(backdrop.inset, '0');
  assert.equal(backdrop.padding, '16px');
  assert.equal(backdrop['z-index'], '60');
  const subBackdrop = declarationsFor(css, '.scale-list__sub-backdrop');
  assert.equal(subBackdrop.position, 'fixed');
  assert.equal(subBackdrop.inset, '0');
  assert.equal(subBackdrop.padding, '16px');
  assert.equal(subBackdrop['z-index'], '62');
  const body = declarationsFor(css, '.scale-list__body');
  assert.equal(body.flex, '1 1 auto');
  assert.equal(body['min-height'], '0');
  assert.equal(body['overflow-y'], 'auto');
  assert.equal(body['overscroll-behavior'], 'contain');
  const subForm = declarationsFor(css, '.scale-list__sub-form');
  assert.equal(subForm.flex, '1 1 auto');
  assert.equal(subForm['min-height'], '0');
  const subBody = declarationsFor(css, '.scale-list__sub-body');
  assert.equal(subBody['min-height'], '0');
  assert.equal(subBody['overflow-y'], 'auto');
  assert.equal(subBody['overscroll-behavior'], 'contain');
  const layout = declarationsFor(css, '.scale-list__layout');
  assert.equal(layout['grid-template-columns'], 'minmax(0, 1fr) 96px');
  assert.equal(layout['min-height'], '0');
  assert.equal(declarationsFor(css, '.scale-list__left')['min-width'], '0');
  const list = declarationsFor(css, '.scale-list__list');
  assert.equal(list['max-height'], '196px');
  assert.equal(list['overflow-y'], 'auto');
  assert.equal(declarationsFor(css, '.scale-list__confirm')['flex-wrap'], 'wrap');
  assert.match(css, /@media \(max-width: 620px\) \{[\s\S]*\.scale-list__layout \{ grid-template-columns: minmax\(0, 1fr\); \}/);
  assert.match(css, /@media \(max-width: 620px\) \{[\s\S]*\.scale-list__actions \{ flex-direction: row; flex-wrap: wrap; \}/);

  // Long stored names ellipsize on one line (full name in title); free text
  // in the confirm/status/error wraps anywhere instead of widening the card.
  for (const selector of ['.scale-list__row-name', '.scale-list__head h2']) {
    const decl = declarationsFor(css, selector);
    assert.equal(decl.overflow, 'hidden', selector);
    assert.equal(decl['text-overflow'], 'ellipsis', selector);
    assert.equal(decl['white-space'], 'nowrap', selector);
  }
  for (const selector of [
    '.scale-list__confirm span', '.scale-list__status', '.scale-list__error',
  ]) {
    assert.equal(declarationsFor(css, selector)['overflow-wrap'], 'anywhere', selector);
  }
  assert.equal(declarationsFor(css, '.scale-list__confirm span')['min-width'], '0');

  // Every interactive surface meets the 22px floor (xs controls included).
  const touch = [
    ['.scale-list .ui-button', 'min-width'],
    ['.scale-list .ui-button', 'min-height'],
    ['.scale-list .ui-icon-button', 'min-width'],
    ['.scale-list .ui-icon-button', 'min-height'],
    ['.scale-list__subdialog .ui-button', 'min-width'],
    ['.scale-list__subdialog .ui-button', 'min-height'],
    ['.scale-list__actions .ui-button', 'min-height'],
    ['.scale-list__row', 'min-height'],
    ['.scale-list__field input', 'min-height'],
  ];
  for (const [selector, property] of touch) {
    const value = declarationsFor(css, selector)[property];
    assert.ok(px(value) >= 22, `${selector} ${property} is ${value}`);
  }
});
