// Object Selection Filters dialog audit: the closed host grammar mirror
// (properties/comparators/logic/axis), term validation and list operations,
// generated `FILTER <expr>` lines admitted through the local command mirror,
// empty/no-document/loading/error states, busy-guarded close, focus mechanics,
// pending controls, long-value ellipsis with title, scoped CSS, >=22px touch
// targets, narrow-window scrolling, catalog-key closure, no hard-coded
// CJK/product copy, and no extra I/O or status writes.
//
// Source and pure-model assertions only: no DOM mount and no compile/test
// command is run by this suite.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readModule, HOST_NAMES } from './helpers.ts';
import {
  BUSY_KEY,
  NO_DOCUMENT_KEY,
  admitCommandText,
  setCommandCatalog,
} from '../src/commands/commands.ts';
import {
  STRUCTURED_FILTER_OPERATORS,
  STRUCTURED_FILTER_PROPERTIES,
  isFilterArgument,
} from '../src/commands/argument-command-predicates.ts';
import { DOCUMENT_SCOPED_COMMANDS } from '../src/commands/gating.ts';
import {
  SELECTION_FILTER_AXIS_HINT_KEY,
  SELECTION_FILTER_AXIS_OPERATOR,
  SELECTION_FILTER_AXIS_ROWS,
  SELECTION_FILTER_APPLY_HINT_KEY,
  SELECTION_FILTER_BUTTONS,
  SELECTION_FILTER_BUILDER_HINT_KEY,
  SELECTION_FILTER_COMPARATORS,
  SELECTION_FILTER_CURRENT_NONE_KEY,
  SELECTION_FILTER_DEFAULT_LOGIC,
  SELECTION_FILTER_DEFAULT_OPERATOR,
  SELECTION_FILTER_DEFAULT_PROPERTY,
  SELECTION_FILTER_EXPRESSION_HINT_KEY,
  SELECTION_FILTER_EXPRESSION_SAMPLE,
  SELECTION_FILTER_HELP_PENDING_KEY,
  SELECTION_FILTER_LIST_EMPTY_KEY,
  SELECTION_FILTER_LOADING_KEY,
  SELECTION_FILTER_LOGIC_HINT_KEY,
  SELECTION_FILTER_LOGIC_LABEL_KEY,
  SELECTION_FILTER_LOGIC_OPTIONS,
  SELECTION_FILTER_NAME_MAX,
  SELECTION_FILTER_NAMED_HINT_KEY,
  SELECTION_FILTER_NO_DOCUMENT_KEY,
  SELECTION_FILTER_OPERATORS,
  SELECTION_FILTER_OPERATOR_LABEL_KEY,
  SELECTION_FILTER_PENDING_HINT_KEY,
  SELECTION_FILTER_PENDING_NOTE_KEY,
  SELECTION_FILTER_PROPERTIES,
  SELECTION_FILTER_SAVE_AS_PLACEHOLDER_KEY,
  SELECTION_FILTER_SELECT_ITEM_HINT_KEY,
  SELECTION_FILTER_SUBMIT_FAILED_KEY,
  SELECTION_FILTER_VALUE_HINT_KEY,
  SELECTION_FILTER_VALUE_LABEL_KEY,
  SELECTION_FILTER_VALUE_PLACEHOLDER_KEY,
  addSelectionFilterTerm,
  clearSelectionFilterTerms,
  deleteSelectionFilterTerm,
  formatSelectionFilterValue,
  isSelectionFilterDialogCommand,
  selectionFilterButton,
  selectionFilterButtonState,
  selectionFilterButtonStates,
  selectionFilterDialogModel,
  selectionFilterExpression,
  selectionFilterLogicForCount,
  selectionFilterOperatorToken,
  selectionFilterPropertyCommand,
  selectionFilterSelection,
  selectionFilterSelectionAfterDelete,
  selectionFilterTerm,
  selectionFilterTermAt,
  selectionFilterTermError,
  selectionFilterTermText,
  substituteSelectionFilterTerm,
} from '../src/cad/selection-filter-dialog.ts';
import { ARC, CJK, LINE, LOADED, WALLS, en, zh } from './bare-opens-dialog.ts';

setCommandCatalog(HOST_NAMES);

const PRODUCT = /\b(?:AutoCAD|Revit|SolidWorks|ArchiCAD|BricsCAD|YACR|2024)\b/i;
const DEV_NOTE = /\b(?:TODO|FIXME|XXX|HACK)\b/;
const DIRECT_IO = /\b(?:fetch|XMLHttpRequest|localStorage|sessionStorage|indexedDB|WebSocket)\b|@tauri-apps|\binvoke\s*\(|node:fs|\breadFile\b|\bwriteFile\b/;
const STATUS_WRITE = /\b(?:cad_status|setStatus|writeStatus|saveStatus)\b/;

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
  const code = stripComments(css);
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

function buttonAfter(source, needle) {
  const index = source.indexOf(needle);
  assert.ok(index >= 0, `missing ${needle}`);
  const start = source.lastIndexOf('<Button', index);
  const end = source.indexOf('</Button>', index);
  assert.ok(start >= 0 && end >= 0, `unclosed Button around ${needle}`);
  return source.slice(start, end + '</Button>'.length);
}

function iconButtonAfter(source, needle) {
  const index = source.indexOf(needle);
  assert.ok(index >= 0, `missing ${needle}`);
  const start = source.lastIndexOf('<IconButton', index);
  const end = source.indexOf('/>', index);
  assert.ok(start >= 0 && end >= 0, `unclosed IconButton around ${needle}`);
  return source.slice(start, end + 2);
}

const KEYS = [
  SELECTION_FILTER_AXIS_HINT_KEY, SELECTION_FILTER_APPLY_HINT_KEY,
  SELECTION_FILTER_BUILDER_HINT_KEY, SELECTION_FILTER_CURRENT_NONE_KEY,
  SELECTION_FILTER_EXPRESSION_HINT_KEY, SELECTION_FILTER_HELP_PENDING_KEY,
  SELECTION_FILTER_LIST_EMPTY_KEY, SELECTION_FILTER_LOADING_KEY,
  SELECTION_FILTER_LOGIC_HINT_KEY, SELECTION_FILTER_LOGIC_LABEL_KEY,
  SELECTION_FILTER_NAMED_HINT_KEY, SELECTION_FILTER_NO_DOCUMENT_KEY,
  SELECTION_FILTER_OPERATOR_LABEL_KEY, SELECTION_FILTER_PENDING_HINT_KEY,
  SELECTION_FILTER_PENDING_NOTE_KEY, SELECTION_FILTER_SAVE_AS_PLACEHOLDER_KEY,
  SELECTION_FILTER_SELECT_ITEM_HINT_KEY, SELECTION_FILTER_SUBMIT_FAILED_KEY,
  SELECTION_FILTER_VALUE_HINT_KEY, SELECTION_FILTER_VALUE_LABEL_KEY,
  SELECTION_FILTER_VALUE_PLACEHOLDER_KEY,
];

test('the model mirrors the closed host FILTER grammar with existing catalog keys', () => {
  assert.equal(SELECTION_FILTER_PROPERTIES.length, 10);
  assert.deepEqual(
    SELECTION_FILTER_PROPERTIES.map(row => row.command).sort(),
    [...STRUCTURED_FILTER_PROPERTIES].sort(),
  );
  assert.equal(new Set(SELECTION_FILTER_PROPERTIES.map(row => row.command)).size, 10);
  assert.equal(SELECTION_FILTER_PROPERTIES[0].command, 'TYPE');
  assert.equal(SELECTION_FILTER_PROPERTIES[0].id, 'object');
  assert.equal(SELECTION_FILTER_DEFAULT_PROPERTY, 'TYPE');
  assert.equal(SELECTION_FILTER_DEFAULT_OPERATOR, '=');
  assert.equal(SELECTION_FILTER_DEFAULT_LOGIC, 'AND');

  assert.deepEqual(SELECTION_FILTER_COMPARATORS.map(row => row.token), [...STRUCTURED_FILTER_OPERATORS]);
  assert.equal(new Set(SELECTION_FILTER_COMPARATORS.map(row => row.id)).size,
    SELECTION_FILTER_COMPARATORS.length);
  assert.equal(SELECTION_FILTER_COMPARATORS.some(row => row.token === '*'), true);

  assert.deepEqual(SELECTION_FILTER_OPERATORS.map(row => row.id), [
    'begin_and', 'begin_or', 'begin_xor', 'begin_not',
    'end_and', 'end_or', 'end_xor', 'end_not',
  ]);
  assert.deepEqual(SELECTION_FILTER_LOGIC_OPTIONS.map(row => row.id), ['AND', 'OR', 'XOR']);
  assert.deepEqual(SELECTION_FILTER_AXIS_ROWS.map(row => row.id), ['x', 'y', 'z']);
  assert.equal(SELECTION_FILTER_AXIS_OPERATOR,
    SELECTION_FILTER_COMPARATORS.find(row => row.token === '=').token);
  assert.equal(SELECTION_FILTER_NAME_MAX, 18);
  assert.ok(SELECTION_FILTER_EXPRESSION_SAMPLE.startsWith('FILTER ('));

  for (const row of [
    ...SELECTION_FILTER_PROPERTIES, ...SELECTION_FILTER_OPERATORS,
    ...SELECTION_FILTER_COMPARATORS, ...SELECTION_FILTER_LOGIC_OPTIONS,
    ...SELECTION_FILTER_AXIS_ROWS, ...SELECTION_FILTER_BUTTONS,
  ]) {
    assert.ok(zh[row.labelKey]?.trim(), `zh-CN ${row.labelKey}`);
    assert.ok(en[row.labelKey]?.trim(), `en ${row.labelKey}`);
  }
  for (const key of KEYS) {
    assert.ok(zh[key]?.trim(), `zh-CN ${key}`);
    assert.ok(en[key]?.trim(), `en ${key}`);
  }

  assert.equal(selectionFilterPropertyCommand(' layer '), 'LAYER');
  assert.equal(selectionFilterPropertyCommand(' name '), 'NAME');
  assert.equal(selectionFilterPropertyCommand('ltscale'), null);
  assert.equal(selectionFilterPropertyCommand('BOGUS'), null);
  assert.equal(selectionFilterOperatorToken('~'), '~');
  assert.equal(selectionFilterOperatorToken('*'), '*');
  assert.equal(selectionFilterOperatorToken('==='), null);

  assert.equal(isSelectionFilterDialogCommand('FILTER'), true);
  assert.equal(isSelectionFilterDialogCommand(' filter '), true);
  assert.equal(isSelectionFilterDialogCommand('FILTER LAYER = Walls'), false);
  assert.equal(isSelectionFilterDialogCommand('FILTER (AND (LAYER = Walls))'), false);
  assert.equal(isSelectionFilterDialogCommand('-FILTER'), false);
  assert.equal(isSelectionFilterDialogCommand('SSX'), false);
  assert.equal(isSelectionFilterDialogCommand(''), false);
  assert.equal(isSelectionFilterDialogCommand(null), false);
});

test('term validation and list operations stay local, immutable and exact', () => {
  assert.equal(selectionFilterTermError({ property: ' layer ', operator: '=', value: 'Walls' }), null);
  assert.equal(selectionFilterTermError({ property: 'TYPE', operator: '*', value: '' }), null);
  assert.equal(selectionFilterTermError({ property: '', operator: '=', value: 'X' }),
    'selection_filter.error.property');
  assert.equal(selectionFilterTermError({ property: 'BOGUS', operator: '=', value: 'X' }),
    'selection_filter.error.property');
  assert.equal(selectionFilterTermError({ property: 'TYPE', operator: '===', value: 'X' }),
    'selection_filter.error.operator');
  for (const value of ['', '   ', '\t\n']) {
    assert.equal(selectionFilterTermError({ property: 'TYPE', operator: '=', value }),
      'selection_filter.error.value_required');
  }
  for (const value of ['A"B', '"', 'A" B']) {
    assert.equal(selectionFilterTermError({ property: 'TYPE', operator: '=', value }),
      'selection_filter.error.quote');
  }

  assert.deepEqual(
    selectionFilterTerm({ property: ' layer ', operator: '==', value: '  Walls  ' }),
    { property: 'LAYER', operator: '==', value: 'Walls' },
  );
  assert.deepEqual(
    selectionFilterTerm({ property: 'TYPE', operator: '*', value: 'ignored' }),
    { property: 'TYPE', operator: '*', value: '*' },
  );
  assert.equal(selectionFilterTerm({ property: 'BOGUS', operator: '=', value: 'X' }), null);
  assert.equal(selectionFilterTerm({ property: 'TYPE', operator: '=', value: '' }), null);

  assert.equal(formatSelectionFilterValue('Walls'), 'Walls');
  assert.equal(formatSelectionFilterValue('Walls 2'), '"Walls 2"');
  assert.equal(formatSelectionFilterValue('A(B)'), '"A(B)"');
  assert.equal(formatSelectionFilterValue('A)B'), '"A)B"');
  assert.equal(selectionFilterTermText(WALLS), 'LAYER = WALLS');
  assert.equal(
    selectionFilterTermText({ property: 'TEXT', operator: '=', value: 'A (B)' }),
    'TEXT = "A (B)"',
  );

  const empty = clearSelectionFilterTerms();
  assert.equal(empty.length, 0);
  assert.equal(Object.isFrozen(empty), true);
  const list = addSelectionFilterTerm(addSelectionFilterTerm(empty, WALLS), LINE);
  assert.equal(list.length, 2);
  assert.equal(Object.isFrozen(list), true);
  assert.deepEqual(list, [WALLS, LINE]);
  const color = selectionFilterTerm({ property: 'COLOR', operator: '=', value: '1' });
  assert.deepEqual(substituteSelectionFilterTerm(list, 1, color), [WALLS, color]);
  assert.deepEqual(list, [WALLS, LINE]);
  assert.equal(substituteSelectionFilterTerm(list, null, color), list);
  assert.equal(substituteSelectionFilterTerm(list, 5, color), list);
  assert.deepEqual(deleteSelectionFilterTerm(list, 0), [LINE]);
  assert.equal(deleteSelectionFilterTerm(list, 5), list);
  assert.equal(deleteSelectionFilterTerm(list, null), list);

  assert.equal(selectionFilterTermAt(list, 0), WALLS);
  assert.equal(selectionFilterTermAt(list, 1), LINE);
  assert.equal(selectionFilterTermAt(list, null), null);
  assert.equal(selectionFilterTermAt(list, -1), null);
  assert.equal(selectionFilterTermAt(list, 2), null);
  assert.equal(selectionFilterSelection(3, 2), 2);
  assert.equal(selectionFilterSelection(3, 3), null);
  assert.equal(selectionFilterSelection(0, 0), null);
  assert.equal(selectionFilterSelection(3, -1), null);
  assert.equal(selectionFilterSelection(3, null), null);

  assert.equal(selectionFilterSelectionAfterDelete(2, 0, 3), 1);
  assert.equal(selectionFilterSelectionAfterDelete(0, 0, 3), 0);
  assert.equal(selectionFilterSelectionAfterDelete(1, 1, 3), 1);
  assert.equal(selectionFilterSelectionAfterDelete(2, 2, 2), 1);
  assert.equal(selectionFilterSelectionAfterDelete(null, 0, 3), null);
  assert.equal(selectionFilterSelectionAfterDelete(0, 0, 0), null);

  assert.equal(selectionFilterLogicForCount('OR', 1), 'AND');
  assert.equal(selectionFilterLogicForCount('XOR', 1), 'AND');
  assert.equal(selectionFilterLogicForCount('XOR', 2), 'XOR');
  assert.equal(selectionFilterLogicForCount('XOR', 3), 'AND');
  assert.equal(selectionFilterLogicForCount('OR', 3), 'OR');
  assert.equal(selectionFilterLogicForCount('AND', 5), 'AND');
});

test('the generated FILTER line is exact and admitted by the local command mirror', () => {
  const two = [WALLS, LINE];
  assert.deepEqual(selectionFilterExpression([WALLS], 'AND'), {
    command: 'FILTER LAYER = WALLS', errorKey: null,
  });
  assert.deepEqual(selectionFilterExpression(two, 'AND'), {
    command: 'FILTER (AND (LAYER = WALLS) (TYPE = LINE))', errorKey: null,
  });
  assert.deepEqual(selectionFilterExpression(two, 'OR'), {
    command: 'FILTER (OR (LAYER = WALLS) (TYPE = LINE))', errorKey: null,
  });
  assert.deepEqual(selectionFilterExpression(two, 'XOR'), {
    command: 'FILTER (XOR (LAYER = WALLS) (TYPE = LINE))', errorKey: null,
  });
  const spaced = selectionFilterTerm({ property: 'LAYER', operator: '=', value: 'Walls 2' });
  assert.deepEqual(selectionFilterExpression([spaced], 'AND'), {
    command: 'FILTER LAYER = "Walls 2"', errorKey: null,
  });
  assert.deepEqual(
    selectionFilterExpression([selectionFilterTerm({ property: 'TEXT', operator: '=', value: 'A (B)' })], 'AND'),
    { command: 'FILTER TEXT = "A (B)"', errorKey: null },
  );

  assert.deepEqual(selectionFilterExpression([], 'AND'),
    { command: null, errorKey: 'selection_filter.error.empty' });
  assert.deepEqual(selectionFilterExpression([WALLS, LINE, ARC], 'XOR'),
    { command: null, errorKey: 'selection_filter.error.xor_arity' });
  assert.deepEqual(selectionFilterExpression([WALLS], 'NAND'),
    { command: null, errorKey: 'selection_filter.error.logic' });
  assert.deepEqual(selectionFilterExpression([{ property: 'BOGUS', operator: '=', value: 'X' }], 'AND'),
    { command: null, errorKey: 'selection_filter.error.property' });
  assert.deepEqual(selectionFilterExpression([{ property: 'TYPE', operator: '===', value: 'X' }], 'AND'),
    { command: null, errorKey: 'selection_filter.error.operator' });
  assert.deepEqual(selectionFilterExpression([{ property: 'TYPE', operator: '=', value: '' }], 'AND'),
    { command: null, errorKey: 'selection_filter.error.value_required' });
  assert.deepEqual(selectionFilterExpression([{ property: 'TYPE', operator: '=', value: 'A"B' }], 'AND'),
    { command: null, errorKey: 'selection_filter.error.quote' });

  assert.equal(DOCUMENT_SCOPED_COMMANDS.includes('FILTER'), true);
  const commands = [
    selectionFilterExpression([WALLS], 'AND').command,
    selectionFilterExpression(two, 'AND').command,
    selectionFilterExpression(two, 'OR').command,
    selectionFilterExpression(two, 'XOR').command,
    selectionFilterExpression([spaced], 'AND').command,
  ];
  for (const command of commands) {
    assert.equal(typeof command, 'string');
    assert.equal(isFilterArgument(command.slice('FILTER '.length)), true, command);
    const admitted = admitCommandText(command, { status: LOADED });
    assert.equal(admitted.kind, 'admitted', command);
    assert.equal(admitted.reasonKey, null, command);
  }
  const single = commands[0];
  const noDocument = admitCommandText(single, { status: { ...LOADED, documentLabel: null } });
  assert.equal(noDocument.kind, 'unavailable');
  assert.equal(noDocument.reasonKey, NO_DOCUMENT_KEY);
  const loading = admitCommandText(single, { status: { ...LOADED, loading: true } });
  assert.equal(loading.kind, 'unavailable');
  assert.equal(loading.reasonKey, BUSY_KEY);
  const pending = admitCommandText(single, { status: LOADED, pending: true });
  assert.equal(pending.kind, 'unavailable');
  assert.equal(pending.reasonKey, BUSY_KEY);
  assert.equal(admitCommandText(single, { status: null }).kind, 'unavailable');
});

test('button readiness, selected-index bounds and dialog document states are honest', () => {
  const suits = (overrides = {}) => selectionFilterButtonStates({
    hasDocument: true, termValid: false, selectedIndex: null, terms: [], logic: 'AND', ...overrides,
  });
  const enabled = (states, id) => selectionFilterButtonState(states, id).enabled;
  assert.throws(() => selectionFilterButton('nope'), /unknown selection filter button/);
  assert.throws(() => selectionFilterButtonState(suits(), 'nope'), /unknown selection filter button/);

  const empty = suits();
  for (const button of empty) {
    assert.equal(button.enabled, button.id === 'cancel', button.id);
  }
  for (const id of ['select', 'add_selected_object', 'delete_current_filter_list', 'help']) {
    assert.equal(enabled(empty, id), false, id);
    assert.equal(selectionFilterButton(id).pending, true, id);
  }
  const draft = suits({ termValid: true });
  assert.equal(enabled(draft, 'add_to_list'), true);
  for (const id of ['substitute', 'edit_item', 'delete', 'clear_list', 'apply']) {
    assert.equal(enabled(draft, id), false, id);
  }

  const one = suits({ terms: [WALLS], selectedIndex: 0, termValid: true });
  for (const id of ['add_to_list', 'substitute', 'edit_item', 'delete', 'clear_list', 'apply']) {
    assert.equal(enabled(one, id), true, id);
  }
  const staleSelection = suits({ terms: [WALLS], selectedIndex: 9, termValid: true });
  assert.equal(enabled(staleSelection, 'add_to_list'), true);
  for (const id of ['substitute', 'edit_item', 'delete']) {
    assert.equal(enabled(staleSelection, id), false, id);
  }
  assert.equal(enabled(staleSelection, 'clear_list'), true);
  assert.equal(enabled(staleSelection, 'apply'), true);

  const noDocument = suits({ hasDocument: false, terms: [WALLS], selectedIndex: 0, termValid: true });
  assert.equal(enabled(noDocument, 'apply'), false);
  for (const id of ['add_to_list', 'substitute', 'edit_item', 'delete', 'clear_list']) {
    assert.equal(enabled(noDocument, id), true, id);
  }
  const xorThree = suits({ terms: [WALLS, LINE, ARC], selectedIndex: 0, termValid: true, logic: 'XOR' });
  assert.equal(enabled(xorThree, 'apply'), false);
  const xorTwo = suits({ terms: [LINE, ARC], selectedIndex: 0, termValid: true, logic: 'XOR' });
  assert.equal(enabled(xorTwo, 'apply'), true);
  for (const button of suits({ terms: [WALLS, LINE], selectedIndex: 0, termValid: true })) {
    if (button.pending) assert.equal(button.enabled, false, button.id);
  }

  assert.deepEqual(selectionFilterDialogModel(LOADED), {
    hasDocument: true, loading: false, currentName: null, namedFiltersModelled: false,
  });
  for (const status of [null, undefined, {}, { documentLabel: '' }, { documentLabel: null }]) {
    assert.equal(selectionFilterDialogModel(status).hasDocument, false);
    assert.equal(selectionFilterDialogModel(status).loading, false);
  }
  const loading = selectionFilterDialogModel({ ...LOADED, loading: true });
  assert.equal(loading.hasDocument, false);
  assert.equal(loading.loading, true);
  assert.equal(selectionFilterDialogModel({ documentLabel: 'fixture.dwg' }).hasDocument, true);
  assert.equal(selectionFilterDialogModel({ documentLabel: 'fixture.dwg' }).namedFiltersModelled, false);
  assert.equal(selectionFilterDialogModel({ documentLabel: 'fixture.dwg' }).currentName, null);
});

test('the dialog wires real states, focus, busy-guarded close and the one command funnel', async () => {
  const dialog = await readModule('components/ObjectSelectionFiltersDialog.tsx');

  assert.ok(dialog.includes("import React, { useCallback, useMemo, useRef, useState } from 'react';"));
  assert.ok(dialog.includes("import { useConfirmDialogFocus } from './confirm-focus.ts';"));
  assert.ok(dialog.includes("import { BUSY_KEY, NO_DOCUMENT_KEY, unavailableReasonKey } from '../commands/commands.ts';"));
  assert.ok(dialog.includes('const requestClose = useCallback(() => {'));
  assert.ok(dialog.includes('if (busy) return;'));
  assert.ok(dialog.includes('}, [busy, onClose]);'));
  assert.ok(dialog.includes('useConfirmDialogFocus({ dialog: dialogRef, initial: cancelRef }, requestClose);'));
  assert.ok(dialog.includes('const busyTitle = busy ? t(BUSY_KEY) : undefined;'));
  assert.ok(dialog.includes('onPointerDown={event => { if (event.target === event.currentTarget) requestClose(); }}'));
  assert.equal(dialog.includes('onClick={onClose}'), false, 'no unguarded close path');

  const close = iconButtonAfter(dialog, 'icon="close"');
  assert.ok(close.includes("label={t('dialog.options.close')}"));
  assert.ok(close.includes("title={busy ? t(BUSY_KEY) : t('dialog.options.close')}"));
  assert.ok(close.includes('disabled={busy}'));
  assert.ok(close.includes('onClick={requestClose}'));

  const cancel = buttonAfter(dialog, 'ref={cancelRef}');
  assert.ok(cancel.includes('disabled={busy}'));
  assert.ok(cancel.includes('title={busyTitle}'));
  assert.ok(cancel.includes('onClick={requestClose}'));

  const apply = buttonAfter(dialog, 'void applyFilter()');
  assert.ok(apply.includes("disabled={!button('apply').enabled || refusal !== null || busy}"));
  assert.ok(apply.includes('aria-busy={busy || undefined}'));
  assert.ok(apply.includes('aria-describedby="selection-filter-apply-hint"'));
  assert.ok(apply.includes('title={busy ? busyTitle : (button(\'apply\').enabled && refusal === null ? undefined : footerHint)}'));

  const help = buttonAfter(dialog, "label('help')");
  assert.ok(help.includes('disabled'));
  assert.ok(help.includes('data-pending="true"'));
  assert.ok(help.includes('title={t(SELECTION_FILTER_HELP_PENDING_KEY)}'));
  assert.ok(help.includes('aria-describedby="selection-filter-help-hint"'));
  assert.equal(help.includes('onClick'), false);
  assert.ok(dialog.includes('id="selection-filter-help-hint"'));

  // Dialog naming, busy state and description.
  assert.ok(dialog.includes('role="dialog"'));
  assert.ok(dialog.includes('aria-modal="true"'));
  assert.ok(dialog.includes('aria-labelledby="selection-filter-heading"'));
  assert.ok(dialog.includes('aria-describedby="selection-filter-pending-note"'));
  assert.ok(dialog.includes('aria-busy={busy}'));
  assert.ok(dialog.includes('id="selection-filter-heading"'));
  assert.ok(dialog.includes('id="selection-filter-pending-note"'));

  // Local refusal and submit path.
  assert.ok(dialog.includes('selectionFilterDialogModel(shell.status)'));
  assert.ok(dialog.includes('if (shell.canCommand(command)) return null;'));
  assert.ok(dialog.includes("DOCUMENT_SCOPED_COMMANDS.includes('FILTER') && shell.status && !shell.loading && !model.hasDocument"));
  assert.ok(dialog.includes("t(NO_DOCUMENT_KEY, { command: t('draw.kind.filter') })"));
  assert.ok(dialog.includes("unavailableReasonKey('FILTER', { status: shell.status, pending: shell.pending })"));
  assert.ok(dialog.includes('if (!model.hasDocument || command === null || refusal !== null || busy) return;'));
  assert.equal((dialog.match(/await shell\.submitCommand\(command\)/g) ?? []).length, 1);
  assert.ok(dialog.includes('if (command === null) return null;'));
  assert.ok(dialog.includes("setSubmitError(t(SELECTION_FILTER_SUBMIT_FAILED_KEY, {"));
  assert.ok(dialog.includes("reason: error instanceof Error ? error.message : String(error ?? ''),"));
  assert.ok(dialog.includes('} finally {'));
  assert.ok(dialog.includes('setBusy(false);'));
  assert.equal(dialog.includes('invoke('), false, 'the dialog never calls IPC directly');
  assert.equal(dialog.includes('defaultChecked'), false, 'no fake checked default');
  assert.equal(dialog.includes('dangerouslySetInnerHTML'), false);
});

test('list, builder controls, pending rows and keyboard/focus behavior are wired', async () => {
  const dialog = await readModule('components/ObjectSelectionFiltersDialog.tsx');

  // Empty state and live list rows with roving tabindex and keyboard moves.
  assert.ok(dialog.includes('t(SELECTION_FILTER_LIST_EMPTY_KEY)'));
  assert.ok(dialog.includes('className="selection-filter__list-empty"'));
  assert.ok(dialog.includes('role="listbox"'));
  assert.ok(dialog.includes('role="option"'));
  assert.ok(dialog.includes('aria-selected={selectedIndex === index}'));
  assert.ok(dialog.includes('tabIndex={selectedIndex === index || (selectedIndex === null && index === 0) ? 0 : -1}'));
  assert.ok(dialog.includes('title={selectionFilterTermText(term)}'));
  assert.ok(dialog.includes('selection-filter__list-item'));
  assert.ok(dialog.includes('selection-filter__list-index'));
  assert.ok(dialog.includes('selection-filter__list-term'));
  assert.ok(dialog.includes('onFilterItemKeyDown(event, index)'));
  assert.ok(dialog.includes('setSelectedIndex(index)'));
  for (const key of ['ArrowDown', 'ArrowUp', 'Home', 'End']) {
    assert.ok(dialog.includes(`'${key}'`), key);
  }
  assert.ok(dialog.includes('event.preventDefault();'));
  assert.ok(dialog.includes('filterItemRefs.current[next]?.focus({ preventScroll: true });'));
  assert.ok(dialog.includes('propertyRefs.current[next]?.focus({ preventScroll: true });'));

  // Property listbox roving selection and the two live selects.
  assert.ok(dialog.includes('SELECTION_FILTER_PROPERTIES.map((row, index) => ('));
  assert.ok(dialog.includes('aria-selected={property === row.command}'));
  assert.ok(dialog.includes('tabIndex={property === row.command ? 0 : -1}'));
  assert.ok(dialog.includes('onKeyDown={event => onPropertyKeyDown(event, row.command)}'));
  assert.ok(dialog.includes('onClick={() => changeProperty(row.command)}'));
  assert.ok(dialog.includes('onChange={event => changeProperty(event.target.value)}'));
  assert.ok(dialog.includes('onChange={event => changeOperator(event.target.value)}'));
  assert.ok(dialog.includes('onChange={event => changeValue(event.target.value)}'));
  assert.ok(dialog.includes('SELECTION_FILTER_COMPARATORS.map'));
  assert.ok(dialog.includes('SELECTION_FILTER_OPERATORS.map'));

  // Logic control: gated on two terms/busy, XOR only for exactly two.
  assert.ok(dialog.includes('disabled={terms.length < 2 || busy}'));
  assert.ok(dialog.includes("disabled={row.id === 'XOR' && terms.length !== 2}"));
  assert.ok(dialog.includes('SELECTION_FILTER_LOGIC_OPTIONS.map'));
  assert.ok(dialog.includes('t(SELECTION_FILTER_LOGIC_LABEL_KEY)'));
  assert.ok(dialog.includes('t(SELECTION_FILTER_LOGIC_HINT_KEY)'));

  // Empty/loading/error states.
  assert.ok(dialog.includes('{!model.hasDocument ? ('));
  assert.ok(dialog.includes('role="status"'));
  assert.ok(dialog.includes('model.loading ? t(SELECTION_FILTER_LOADING_KEY) : t(SELECTION_FILTER_NO_DOCUMENT_KEY)'));
  assert.ok(dialog.includes('submitError !== null ? ('));
  assert.ok(dialog.includes('<p className="selection-filter__error" role="alert">{submitError}</p>'));
  assert.ok(dialog.includes("const localDraftError = draftErrorKey === 'selection_filter.error.quote' ? draftError : null;"));
  assert.ok(dialog.includes('localDraftError !== null ? ('));
  assert.ok(dialog.includes('role="alert"'));
  assert.ok(dialog.includes('aria-invalid={localDraftError !== null ? true : undefined}'));
  assert.ok(dialog.includes('aria-describedby="selection-filter-value-hint"'));
  assert.ok(dialog.includes('id="selection-filter-value-hint"'));

  // Draft validation and list mutations.
  assert.ok(dialog.includes('selectionFilterTermError({ property, operator, value })'));
  assert.ok(dialog.includes('selectionFilterExpression(terms, logic)'));
  assert.ok(dialog.includes('selectionFilterButtonStates({'));
  assert.ok(dialog.includes('onClick={addToList}'));
  assert.ok(dialog.includes('onClick={substituteSelected}'));
  assert.ok(dialog.includes('onClick={editSelected}'));
  assert.ok(dialog.includes('onClick={deleteSelected}'));
  assert.ok(dialog.includes('onClick={clearList}'));
  assert.ok(dialog.includes('if (term === null || selectedIndex === null) return;'));
  assert.ok(dialog.includes('if (selectedIndex === null) return;'));
  assert.ok(dialog.includes('if (term === null) return;'));
  assert.ok(dialog.includes('setTerms(next);'));
  assert.ok(dialog.includes('setTerms(substituteSelectionFilterTerm(terms, selectedIndex, term));'));
  assert.ok(dialog.includes('selectionFilterSelectionAfterDelete(selectedIndex, selectedIndex, next.length)'));
  assert.ok(dialog.includes('setTerms(clearSelectionFilterTerms());'));
  assert.ok(dialog.includes("setLogic('AND');"));
  assert.ok(dialog.includes('selectionFilterLogicForCount(current, next.length)'));

  // Wildcard value lock and pending controls.
  assert.ok(dialog.includes("const wildcard = operator === '*';"));
  assert.ok(dialog.includes("value={wildcard ? '*' : value}"));
  assert.ok(dialog.includes('disabled={busy || wildcard}'));
  assert.ok(dialog.includes('SELECTION_FILTER_AXIS_ROWS.map'));
  assert.ok(dialog.includes('SELECTION_FILTER_AXIS_OPERATOR'));
  assert.equal((dialog.match(/data-pending="true"/g) ?? []).length, 9);
  for (const pending of [
    "title={pendingTitleFor('select')}",
    'title={pendingTitle}',
    "title={pendingTitleFor('add_selected_object')}",
    "title={pendingTitleFor('delete_current_filter_list')}",
    'id="selection-filter-current"',
    'id="selection-filter-save-as"',
    'maxLength={SELECTION_FILTER_NAME_MAX}',
    'placeholder={t(SELECTION_FILTER_SAVE_AS_PLACEHOLDER_KEY)}',
  ]) {
    assert.ok(dialog.includes(pending), pending);
  }
  assert.ok(dialog.includes("t(SELECTION_FILTER_SAVE_AS_PLACEHOLDER_KEY)"));
  assert.ok(dialog.includes("t(SELECTION_FILTER_CURRENT_NONE_KEY)"));
  assert.ok(dialog.includes('aria-describedby="selection-filter-named-hint"'));
  assert.ok(dialog.includes('t(SELECTION_FILTER_NAMED_HINT_KEY)'));
  assert.ok(dialog.includes('t(SELECTION_FILTER_AXIS_HINT_KEY)'));
  assert.ok(dialog.includes('t(SELECTION_FILTER_BUILDER_HINT_KEY)'));
  assert.ok(dialog.includes('t(SELECTION_FILTER_EXPRESSION_HINT_KEY)'));
  assert.ok(dialog.includes('t(SELECTION_FILTER_VALUE_HINT_KEY)'));
  assert.ok(dialog.includes('t(SELECTION_FILTER_OPERATOR_LABEL_KEY)'));
  assert.ok(dialog.includes('t(SELECTION_FILTER_VALUE_LABEL_KEY)'));
  assert.ok(dialog.includes('t(SELECTION_FILTER_PENDING_NOTE_KEY)'));
  assert.ok(dialog.includes('t(SELECTION_FILTER_PENDING_HINT_KEY)'));

  // Title hints on disabled live controls.
  const add = buttonAfter(dialog, 'onClick={addToList}');
  assert.ok(add.includes("disabled={!button('add_to_list').enabled || busy}"));
  assert.ok(add.includes("title={button('add_to_list').enabled ? undefined : (draftError ?? pendingTitleFor('add_to_list'))}"));
  const substitute = buttonAfter(dialog, 'onClick={substituteSelected}');
  assert.ok(substitute.includes("disabled={!button('substitute').enabled || busy}"));
  assert.ok(substitute.includes('t(SELECTION_FILTER_SELECT_ITEM_HINT_KEY)'));
  const edit = buttonAfter(dialog, 'onClick={editSelected}');
  const del = buttonAfter(dialog, 'onClick={deleteSelected}');
  const clear = buttonAfter(dialog, 'onClick={clearList}');
  for (const [name, block, hint] of [
    ['edit', edit, 't(SELECTION_FILTER_SELECT_ITEM_HINT_KEY)'],
    ['delete', del, 't(SELECTION_FILTER_SELECT_ITEM_HINT_KEY)'],
    ['clear', clear, 't(SELECTION_FILTER_LIST_EMPTY_KEY)'],
  ]) {
    assert.ok(block.includes('|| busy}'), name);
    assert.ok(block.includes(hint), name);
  }
});

test('long values ellipsize with the full title, CSS is scoped, touch >=22px and narrow windows scroll', async () => {
  const dialog = await readModule('components/ObjectSelectionFiltersDialog.tsx');
  const css = await readModule('components/object-selection-filters.css');

  assert.ok(dialog.includes('title={selectionFilterTermText(term)}'));
  const term = declarationsFor(css, '.selection-filter__list-term');
  assert.equal(term['white-space'], 'nowrap');
  assert.equal(term.overflow, 'hidden');
  assert.equal(term['text-overflow'], 'ellipsis');
  assert.equal(term['min-width'], '0');
  const item = declarationsFor(css, '.selection-filter__list-item');
  assert.equal(item['min-width'], '0');
  const list = declarationsFor(css, '.selection-filter__list');
  assert.equal(list['overflow-x'], 'auto');

  // Every selector is scoped to the dialog (media queries excepted).
  assert.ok(selectorsOf(css).length > 30);
  for (const selector of selectorsOf(css)) {
    assert.ok(selector.startsWith('.selection-filter'), `unscoped selector: ${selector}`);
  }

  // Card and body scroll inside the viewport; columns collapse on narrow windows.
  const card = declarationsFor(css, '.selection-filter');
  assert.equal(card.width, 'min(760px, calc(100vw - 32px))');
  assert.equal(card['max-height'], 'calc(100dvh - 32px)');
  assert.equal(card.overflow, 'hidden');
  assert.equal(card['flex-direction'], 'column');
  const body = declarationsFor(css, '.selection-filter__body');
  assert.equal(body['min-height'], '0');
  assert.equal(body['overflow-y'], 'auto');
  assert.equal(body['overscroll-behavior'], 'contain');
  const footer = declarationsFor(css, '.selection-filter__footer');
  assert.equal(footer['flex-wrap'], 'wrap');
  assert.ok(css.includes('@media (max-width: 640px)'));
  assert.match(css, /@media \(max-width: 640px\) \{[\s\S]*\.selection-filter__columns \{[^}]*grid-template-columns: minmax\(0, 1fr\);/);
  assert.match(css, /@media \(max-width: 640px\) \{[\s\S]*\.selection-filter__properties \{[^}]*grid-template-columns: minmax\(0, 1fr\);/);

  // Minimum 22px targets for every interactive row and control.
  assert.ok(px(declarationsFor(css, '.selection-filter__list-item')['min-height']) >= 22);
  assert.ok(px(declarationsFor(css, '.selection-filter__option')['min-height']) >= 22);
  const control = declarationsFor(css, '.selection-filter__control');
  assert.ok(px(control.height) >= 22);
  assert.ok(px(control['min-height']) >= 22);
  assert.ok(px(declarationsFor(css, '.selection-filter .ui-button')['min-height']) >= 22);
  const iconButton = declarationsFor(css, '.selection-filter .ui-icon-button');
  assert.ok(px(iconButton['min-width']) >= 22);
  assert.ok(px(iconButton['min-height']) >= 22);

  // Coarse pointers grow to the same 40px target as the sibling dialogs.
  assert.ok(css.includes('@media (pointer: coarse)'));
  assert.match(css, /@media \(pointer: coarse\) \{[\s\S]*min-height: 40px;/);
  assert.match(css, /@media \(pointer: coarse\) \{[\s\S]*\.selection-filter__head \.ui-icon-button \{ width: 40px; height: 40px; \}/);
});

test('component and model add no CJK/product copy, catalog keys, I/O or status writes', async () => {
  const dialog = await readModule('components/ObjectSelectionFiltersDialog.tsx');
  const model = await readModule('cad/property-row.ts');
  const facade = await readModule('cad/selection-filter-dialog.ts');
  const css = await readModule('components/object-selection-filters.css');

  for (const [name, source] of [
    ['dialog', dialog], ['model', model], ['facade', facade], ['css', css],
  ]) {
    assert.equal(CJK.test(source), false, `${name}: hardcoded CJK`);
    assert.equal(DEV_NOTE.test(stripComments(source)), false, `${name}: development note`);
    assert.equal(PRODUCT.test(stripComments(source)), false, `${name}: product name`);
  }
  for (const [name, source] of [['dialog', dialog], ['model', model], ['facade', facade]]) {
    const code = stripComments(source);
    assert.equal(DIRECT_IO.test(code), false, `${name}: direct I/O`);
    assert.equal(STATUS_WRITE.test(code), false, `${name}: status write`);
  }
  assert.equal((stripComments(dialog).match(/submitCommand\(/g) ?? []).length, 1,
    'the dialog uses the one command funnel exactly once');
  assert.equal((stripComments(dialog).match(/shell\.status/g) ?? []).length >= 2, true);
  assert.equal(/shell\.status\s*=/.test(stripComments(dialog)), false, 'status is only read');

  // Every literal catalog key the dialog reads resolves in both locales, and
  // the model's row/button keys do too. No total-key count is pinned here.
  assert.deepEqual(Object.keys(zh).sort(), Object.keys(en).sort(), 'catalog key sets match');
  const literalKeys = new Set([...dialog.matchAll(/\bt\('([^']+)'/g)].map(match => match[1]));
  for (const key of [BUSY_KEY, NO_DOCUMENT_KEY, 'draw.kind.filter', 'dialog.options.close']) {
    literalKeys.add(key);
  }
  for (const key of literalKeys) {
    assert.ok(zh[key]?.trim(), `zh-CN ${key}`);
    assert.ok(en[key]?.trim(), `en ${key}`);
  }
  for (const row of [
    ...SELECTION_FILTER_PROPERTIES, ...SELECTION_FILTER_OPERATORS,
    ...SELECTION_FILTER_COMPARATORS, ...SELECTION_FILTER_LOGIC_OPTIONS,
    ...SELECTION_FILTER_AXIS_ROWS, ...SELECTION_FILTER_BUTTONS,
  ]) {
    assert.ok(zh[row.labelKey]?.trim(), `zh-CN ${row.labelKey}`);
    assert.ok(en[row.labelKey]?.trim(), `en ${row.labelKey}`);
  }
});
