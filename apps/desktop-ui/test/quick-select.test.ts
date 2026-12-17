// Quick Select dialog contract: the pure QSELECT line builder, the frontend
// admission grammar for structured/legacy lines, and the Properties palette
// entry/source wiring.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readCss, readModule } from './helpers.ts';
import { ARGUMENT_COMMANDS } from '../src/commands/argument-commands.ts';
import { isQuickSelectDialogCommand } from '../src/properties/quick-select.ts';
import { localSelectorFor } from '../src/commands/local-selectors.ts';
import {
  DEFAULT_QUICK_SELECT_DRAFT,
  QUICK_SELECT_APPLY,
  QUICK_SELECT_OPERATORS,
  QUICK_SELECT_PROPERTIES,
  QUICK_SELECT_SCOPES,
  quickSelectApplyKey,
  quickSelectCommand,
  quickSelectErrorKey,
  quickSelectOperatorKey,
  quickSelectPropertyKey,
  quickSelectScopeKey,
} from '../src/properties/quick-select.ts';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');

function draft(overrides = {}) {
  return { ...DEFAULT_QUICK_SELECT_DRAFT, value: 'WALLS', ...overrides };
}

test('the quick select option tables mirror the host SelectionProperty/Operator set', () => {
  assert.deepEqual([...QUICK_SELECT_PROPERTIES], [
    'TYPE', 'LAYER', 'COLOR', 'LINETYPE', 'LINEWEIGHT',
    'LINETYPESCALE', 'TRANSPARENCY', 'SPACE', 'TEXT', 'NAME',
  ]);
  assert.deepEqual([...QUICK_SELECT_OPERATORS], ['=', '!=', '>', '<', '>=', '<=', '~', '*']);
  assert.deepEqual([...QUICK_SELECT_APPLY], ['include', 'exclude', 'append']);
  assert.deepEqual([...QUICK_SELECT_SCOPES], ['drawing', 'selection']);
  for (const property of QUICK_SELECT_PROPERTIES) {
    const key = quickSelectPropertyKey(property);
    assert.equal(typeof zh[key], 'string', `zh-CN ${key}`);
    assert.equal(typeof en[key], 'string', `en ${key}`);
    assert.ok(zh[key].trim() && en[key].trim(), key);
  }
  for (const operator of QUICK_SELECT_OPERATORS) {
    const key = quickSelectOperatorKey(operator);
    assert.equal(typeof zh[key], 'string', `zh-CN ${key}`);
    assert.equal(typeof en[key], 'string', `en ${key}`);
  }
  for (const scope of QUICK_SELECT_SCOPES) {
    const key = quickSelectScopeKey(scope);
    assert.equal(typeof zh[key], 'string', key);
  }
  for (const apply of QUICK_SELECT_APPLY) {
    const key = quickSelectApplyKey(apply);
    assert.equal(typeof zh[key], 'string', key);
  }
});

test('the command builder emits the exact host structured QSELECT line', () => {
  assert.equal(quickSelectCommand(DEFAULT_QUICK_SELECT_DRAFT), null);
  assert.equal(quickSelectErrorKey(DEFAULT_QUICK_SELECT_DRAFT), 'properties.quick_select.value_required');
  assert.equal(quickSelectCommand(draft()), 'QSELECT LAYER = WALLS');
  assert.equal(quickSelectCommand(draft({ apply: 'append' })), 'QSELECT LAYER = WALLS APPEND');
  assert.equal(quickSelectCommand(draft({ apply: 'exclude' })), 'QSELECT LAYER = WALLS EXCLUDE');
  assert.equal(quickSelectCommand(draft({ scope: 'selection' })), 'QSELECT LAYER = WALLS SELECTION');
  assert.equal(
    quickSelectCommand(draft({ property: 'TEXT', operator: '~', apply: 'append', scope: 'selection', value: 'A*' })),
    'QSELECT TEXT ~ A* APPEND SELECTION',
  );
  assert.equal(quickSelectCommand(draft({ property: 'TRANSPARENCY', operator: '>=', value: '25' })), 'QSELECT TRANSPARENCY >= 25');
  assert.equal(quickSelectCommand(draft({ value: '  My Layer  ' })), 'QSELECT LAYER = "My Layer"');
  // Select All ignores the value, like the host; the literal `*` keeps the grammar valid.
  assert.equal(quickSelectCommand(draft({ operator: '*', value: '' })), 'QSELECT LAYER * *');
  assert.equal(quickSelectErrorKey(draft({ operator: '*', value: 'ignored' })), null);
  // A double quote has no escape in the host tokenizer: refused before IPC.
  assert.equal(quickSelectErrorKey(draft({ value: 'A"B' })), 'properties.quick_select.quote_unsupported');
  assert.equal(quickSelectCommand(draft({ value: 'A"B' })), null);
});

test('frontend admission accepts the legacy and structured QSELECT forms', () => {
  const parse = ARGUMENT_COMMANDS.QSELECT.parse;
  for (const ok of [
    'LAYER WALLS',
    'TYPE LINE',
    'LAYER = WALLS',
    'LAYER = "My Layer"',
    'TEXT ~ A*',
    'TRANSPARENCY >= 25',
    'TYPE * *',
    'TYPE = LINE EXCLUDE SELECTION',
    'SPACE = Model APPEND',
    'LINETYPESCALE <= 2 SELECTION',
  ]) {
    assert.equal(parse(ok), true, ok);
  }
  for (const bad of [
    '',
    'FOO = X',
    'LAYER = X BOGUS',
    'LAYER = X APPEND APPEND',
    'LAYER = X SELECTION SELECTION',
  ]) {
    assert.equal(parse(bad), false, bad);
  }
  // Existing legacy parser is untouched for FILTER/GETSEL.
  assert.equal(ARGUMENT_COMMANDS.FILTER.parse('LAYER WALLS'), true);
});

test('the dialog portals a modal form and submits through the shared funnel', async () => {
  const dialog = await readModule('components/QuickSelectDialog.tsx');
  assert.ok(dialog.includes('createPortal'));
  assert.ok(dialog.includes('document.body'));
  assert.ok(dialog.includes('role="dialog"'));
  assert.ok(dialog.includes('aria-modal="true"'));
  assert.ok(dialog.includes("window.addEventListener('keydown', onKeyDown, true)"));
  assert.ok(dialog.includes("event.key !== 'Escape'"));
  assert.ok(dialog.includes('onPointerDown={event => { if (event.target === event.currentTarget) onClose(); }}'));
  assert.ok(dialog.includes('quickSelectCommand(draft)'));
  assert.ok(dialog.includes('shell.canCommand(command)'));
  assert.ok(dialog.includes('DOCUMENT_SCOPED_COMMANDS'));
  assert.ok(dialog.includes('await shell.submitCommand(command)'));
  assert.ok(dialog.includes('id="quick-select-property"'));
  assert.ok(dialog.includes('id="quick-select-operator"'));
  assert.ok(dialog.includes('id="quick-select-value"'));
  assert.ok(dialog.includes('id="quick-select-scope"'));
  assert.ok(dialog.includes('id="quick-select-apply"'));
  assert.ok(dialog.includes('QUICK_SELECT_PROPERTIES.map'));
  assert.ok(dialog.includes('QUICK_SELECT_OPERATORS.map'));
  assert.ok(dialog.includes('QUICK_SELECT_APPLY.map'));
  assert.ok(dialog.includes('QUICK_SELECT_SCOPES.map'));
  assert.ok(dialog.includes('quickSelectErrorKey(draft)'));
  assert.ok(dialog.includes('quick-select__preview'));
  assert.equal(/[\u3400-\u9fff\uf900-\ufaff]/.test(dialog), false, 'no hardcoded CJK');

  const palette = await readModule('components/PropertiesPalette.tsx');
  assert.ok(palette.includes("import { openQuickSelect } from '../chrome/surfaces.ts'"));
  assert.ok(palette.includes('onClick={openQuickSelect}'));
  assert.ok(palette.includes("label={t('draw.kind.qselect')}"));
  assert.equal(palette.includes('quickSelectOpen'), false, 'the dialog is a shared chrome surface');
  const surfaces = await readModule('components/ChromeSurfaces.tsx');
  assert.ok(surfaces.includes('{state.quickSelect ? <QuickSelectDialog onClose={closeQuickSelect} /> : null}'));
});

test('the dialog styling uses shared tokens and keeps its two-column form', async () => {
  const css = `${await readCss()}\n${await readModule('components/quick-select.css')}`;
  assert.ok(css.includes('.quick-select__backdrop'));
  assert.ok(css.includes('.quick-select__row'));
  assert.match(css, /\.quick-select\s*\{[^}]*background:\s*var\(--chrome-2\)/);
  assert.match(css, /\.quick-select__control\s*\{[^}]*background:\s*var\(--field\)/);
  assert.match(css, /\.quick-select__error\s*\{[^}]*color:\s*var\(--danger\)/);
  assert.match(css, /\.properties__head-actions\s*\{[^}]*display:\s*inline-flex/);
});

test('bare QSELECT opens the dialog while structured lines stay argument commands', () => {
  assert.equal(isQuickSelectDialogCommand('QSELECT'), true);
  assert.equal(isQuickSelectDialogCommand(' qselect '), true);
  assert.equal(isQuickSelectDialogCommand('QSELECT TYPE = INSERT'), false);
  assert.deepEqual(localSelectorFor('QSELECT', 'desktop'), { kind: 'quickSelect' });
  assert.deepEqual(localSelectorFor('qselect', 'mobile'), { kind: 'quickSelect' });
  assert.equal(localSelectorFor('QSELECT TYPE = INSERT', 'desktop'), null);
  assert.equal(localSelectorFor('QSELECT LAYER = 0 APPEND', 'desktop'), null);
});
