// Quick Select dialog contract: the AutoCAD 2024 layout mapping, the pure
// QSELECT line builder, the frontend admission grammar for structured/legacy
// lines, and the Properties palette entry/source wiring.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readCss, readModule } from './helpers.ts';
import { ARGUMENT_COMMANDS } from '../src/commands/argument-commands.ts';
import { isQuickSelectDialogCommand } from '../src/properties/quick-select.ts';
import { localSelectorFor } from '../src/commands/local-selectors.ts';
import {
  DEFAULT_QUICK_SELECT_DRAFT,
  QUICK_SELECT_METHODS,
  QUICK_SELECT_OPERATORS,
  QUICK_SELECT_PROPERTIES,
  QUICK_SELECT_PROPERTY_ROWS,
  QUICK_SELECT_SCOPES,
  QUICK_SELECT_UNMODELED_PROPERTIES,
  quickSelectAppendAllowed,
  quickSelectCommand,
  quickSelectErrorKey,
  quickSelectMethodKey,
  quickSelectOperatorKey,
  quickSelectPropertyKey,
  quickSelectScopeKey,
} from '../src/properties/quick-select.ts';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');

function draft(overrides = {}) {
  return { ...DEFAULT_QUICK_SELECT_DRAFT, value: 'WALLS', ...overrides };
}

test('the Properties listbox mirrors the AutoCAD 2024 order with explicit unmodeled rows', () => {
  // Official 2024 order: Color, Layer, Linetype, Linetype scale, Plot style,
  // Lineweight, Transparency, Hyperlink; then the extra host-only section.
  assert.deepEqual(QUICK_SELECT_PROPERTY_ROWS.map(row => row.key), [
    'color', 'layer', 'linetype', 'linetype_scale', 'plot_style', 'lineweight',
    'transparency', 'hyperlink', 'type', 'space', 'text', 'name',
  ]);
  assert.deepEqual([...QUICK_SELECT_PROPERTIES], [
    'COLOR', 'LAYER', 'LINETYPE', 'LINETYPESCALE', 'LINEWEIGHT',
    'TRANSPARENCY', 'TYPE', 'SPACE', 'TEXT', 'NAME',
  ]);
  assert.deepEqual(QUICK_SELECT_UNMODELED_PROPERTIES.map(row => row.key), ['plot_style', 'hyperlink']);
  for (const row of QUICK_SELECT_UNMODELED_PROPERTIES) {
    assert.equal(row.property, null, row.key);
    assert.equal(row.status, 'unmodeled', row.key);
    assert.equal(row.section, 'official', row.key);
  }
  for (const key of ['type', 'space', 'text', 'name']) {
    const row = QUICK_SELECT_PROPERTY_ROWS.find(candidate => candidate.key === key);
    assert.ok(row, key);
    assert.equal(row.section, 'extra', key);
    assert.equal(row.status, 'supported', key);
  }
  assert.deepEqual([...QUICK_SELECT_METHODS], ['include', 'exclude']);
  assert.deepEqual([...QUICK_SELECT_OPERATORS], ['=', '!=', '>', '<', '>=', '<=', '~', '*']);
  assert.deepEqual([...QUICK_SELECT_SCOPES], ['drawing', 'selection']);
  for (const row of QUICK_SELECT_PROPERTY_ROWS) {
    assert.equal(typeof zh[row.labelKey], 'string', `zh-CN ${row.labelKey}`);
    assert.equal(typeof en[row.labelKey], 'string', `en ${row.labelKey}`);
    assert.ok(zh[row.labelKey].trim() && en[row.labelKey].trim(), row.labelKey);
    if (row.property !== null) {
      assert.equal(quickSelectPropertyKey(row.property), row.labelKey, row.property);
    }
  }
  for (const operator of QUICK_SELECT_OPERATORS) {
    const key = quickSelectOperatorKey(operator);
    assert.equal(typeof zh[key], 'string', `zh-CN ${key}`);
    assert.equal(typeof en[key], 'string', `en ${key}`);
  }
  for (const scope of QUICK_SELECT_SCOPES) {
    const key = quickSelectScopeKey(scope);
    assert.equal(typeof zh[key], 'string', key);
    assert.equal(typeof en[key], 'string', key);
  }
  for (const method of QUICK_SELECT_METHODS) {
    const key = quickSelectMethodKey(method);
    assert.equal(typeof zh[key], 'string', key);
    assert.equal(typeof en[key], 'string', key);
  }
  for (const key of [
    'properties.quick_select.properties',
    'properties.quick_select.properties_extra',
    'properties.quick_select.unmodeled',
    'properties.quick_select.property_unmodeled',
    'properties.quick_select.object_type',
    'properties.quick_select.object_type.multiple',
    'properties.quick_select.object_type_hint',
    'properties.quick_select.pick_objects_pending',
    'properties.quick_select.value_hint',
    'properties.quick_select.append_disabled_hint',
    'properties.quick_select.help',
    'properties.quick_select.help_pending',
  ]) {
    assert.equal(typeof zh[key], 'string', `zh-CN ${key}`);
    assert.equal(typeof en[key], 'string', `en ${key}`);
    assert.ok(zh[key].trim() && en[key].trim(), key);
  }
  // Official wording for the two host scopes and the Equals operator row.
  assert.equal(en['properties.quick_select.scope.drawing'], 'Entire drawing');
  assert.equal(en['properties.quick_select.op.equals'], 'Equals');
});

test('the command builder emits the exact host structured QSELECT line', () => {
  assert.equal(DEFAULT_QUICK_SELECT_DRAFT.property, 'COLOR');
  assert.equal(DEFAULT_QUICK_SELECT_DRAFT.method, 'include');
  assert.equal(DEFAULT_QUICK_SELECT_DRAFT.append, false);
  assert.equal(quickSelectCommand(DEFAULT_QUICK_SELECT_DRAFT), null);
  assert.equal(quickSelectErrorKey(DEFAULT_QUICK_SELECT_DRAFT), 'properties.quick_select.value_required');
  assert.equal(quickSelectCommand(draft()), 'QSELECT COLOR = WALLS');
  assert.equal(quickSelectCommand(draft({ property: 'LAYER' })), 'QSELECT LAYER = WALLS');

  // How to apply: include -> no modifier / APPEND; exclude -> EXCLUDE.
  assert.equal(quickSelectCommand(draft({ method: 'include', append: false })), 'QSELECT COLOR = WALLS');
  assert.equal(quickSelectCommand(draft({ method: 'include', append: true })), 'QSELECT COLOR = WALLS APPEND');
  assert.equal(quickSelectCommand(draft({ method: 'exclude', append: false })), 'QSELECT COLOR = WALLS EXCLUDE');
  // Fixed honest mapping: the host grammar accepts only one of APPEND/EXCLUDE,
  // and the dialog disables Append while Exclude is selected; a stale draft
  // carrying both still emits EXCLUDE (append is ignored).
  assert.equal(quickSelectCommand(draft({ method: 'exclude', append: true })), 'QSELECT COLOR = WALLS EXCLUDE');
  assert.equal(quickSelectAppendAllowed('include'), true);
  assert.equal(quickSelectAppendAllowed('exclude'), false);

  assert.equal(quickSelectCommand(draft({ scope: 'selection' })), 'QSELECT COLOR = WALLS SELECTION');
  assert.equal(
    quickSelectCommand(draft({ property: 'TEXT', operator: '~', append: true, scope: 'selection', value: 'A*' })),
    'QSELECT TEXT ~ A* APPEND SELECTION',
  );
  assert.equal(
    quickSelectCommand(draft({ method: 'exclude', append: true, scope: 'selection' })),
    'QSELECT COLOR = WALLS EXCLUDE SELECTION',
  );
  assert.equal(quickSelectCommand(draft({ property: 'TRANSPARENCY', operator: '>=', value: '25' })), 'QSELECT TRANSPARENCY >= 25');
  assert.equal(quickSelectCommand(draft({ value: '  My Layer  ' })), 'QSELECT COLOR = "My Layer"');
  // Select All ignores the value, like the host; the literal `*` keeps the grammar valid.
  assert.equal(quickSelectCommand(draft({ operator: '*', value: '' })), 'QSELECT COLOR * *');
  assert.equal(quickSelectErrorKey(draft({ operator: '*', value: 'ignored' })), null);
  // A double quote has no escape in the host tokenizer: refused before IPC.
  assert.equal(quickSelectErrorKey(draft({ value: 'A"B' })), 'properties.quick_select.quote_unsupported');
  assert.equal(quickSelectCommand(draft({ value: 'A"B' })), null);
  // The host tokenizer treats unquoted parentheses as standalone tokens while
  // the chrome tokenizer does not; the builder quotes them so the line reaches
  // the host as one value.
  assert.equal(quickSelectCommand(draft({ value: 'A(B)C' })), 'QSELECT COLOR = "A(B)C"');
  assert.equal(quickSelectCommand(draft({ value: 'A)B' })), 'QSELECT COLOR = "A)B"');
  assert.equal(quickSelectCommand(draft({ value: '(A B)' })), 'QSELECT COLOR = "(A B)"');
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
    'COLOR = "A(B)C"',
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

test('the dialog follows the AutoCAD 2024 field order and disables unmodeled controls', async () => {
  const dialog = await readModule('components/QuickSelectDialog.tsx');
  assert.ok(dialog.includes('createPortal'));
  assert.ok(dialog.includes('document.body'));
  assert.ok(dialog.includes('role="dialog"'));
  assert.ok(dialog.includes('aria-modal="true"'));
  assert.ok(dialog.includes("import { useConfirmDialogFocus } from './confirm-focus.ts';"));
  assert.ok(dialog.includes('useConfirmDialogFocus({ dialog: dialogRef, initial: valueRef }, requestClose)'));
  assert.ok(dialog.includes('const requestClose = useCallback'));
  assert.ok(dialog.includes('if (busy) return;'));
  assert.ok(dialog.includes('onPointerDown={event => { if (event.target === event.currentTarget) requestClose(); }}'));
  assert.ok(dialog.includes('quickSelectCommand(draft)'));
  assert.ok(dialog.includes('shell.canCommand(command)'));
  assert.ok(dialog.includes('DOCUMENT_SCOPED_COMMANDS'));
  assert.ok(dialog.includes('await shell.submitCommand(command)'));
  assert.ok(dialog.includes('quickSelectErrorKey(draft)'));
  assert.ok(dialog.includes('quick-select__preview'));

  // Field order: Apply to -> Object type -> Properties -> Operator -> Value ->
  // How to apply -> Append.
  const order = [
    'id="quick-select-scope"',
    'id="quick-select-object-type"',
    'id="quick-select-properties"',
    'id="quick-select-operator"',
    'id="quick-select-value"',
    'QUICK_SELECT_METHODS.map',
    'id="quick-select-append"',
  ];
  let previous = -1;
  for (const marker of order) {
    const index = dialog.indexOf(marker);
    assert.ok(index > previous, `${marker} comes after the previous field`);
    previous = index;
  }

  // Official Properties listbox: rows from the model, unmodeled rows disabled,
  // keyboard roving. No extra fake properties are invented in the dialog.
  assert.ok(dialog.includes('QUICK_SELECT_PROPERTY_ROWS.map'));
  assert.ok(dialog.includes('QUICK_SELECT_SCOPES.map'));
  assert.ok(dialog.includes('QUICK_SELECT_OPERATORS.map'));
  assert.ok(dialog.includes('QUICK_SELECT_METHODS.map'));
  assert.ok(dialog.includes('role="listbox"'));
  assert.ok(dialog.includes('role="option"'));
  assert.ok(dialog.includes('aria-selected'));
  assert.ok(dialog.includes('aria-disabled="true"'));
  assert.ok(dialog.includes('onPropertyKeyDown'));
  assert.ok(dialog.includes("'ArrowDown'"));
  assert.ok(dialog.includes("'ArrowUp'"));

  // Apply to: scope dropdown plus disabled select-object picker with a pending
  // label and no handler.
  for (const scope of ['drawing', 'selection']) {
    assert.equal(quickSelectScopeKey(scope), `properties.quick_select.scope.${scope}`);
  }
  const selectIndex = dialog.indexOf('icon="select"');
  const picker = dialog.slice(dialog.lastIndexOf('<IconButton', selectIndex), dialog.indexOf('/>', selectIndex) + 2);
  assert.ok(picker, 'select-object icon button');
  assert.ok(picker.includes('disabled'));
  assert.ok(picker.includes('properties.quick_select.pick_objects_pending'));
  assert.equal(picker.includes('onClick'), false, 'disabled picker has no fake action');

  // Object type: disabled select showing Multiple with an explanation, no
  // fake options and no change handler.
  const objectTypeIndex = dialog.indexOf('id="quick-select-object-type"');
  const objectTypeStart = dialog.lastIndexOf('<select', objectTypeIndex);
  const objectType = dialog.slice(objectTypeStart, dialog.indexOf('>', objectTypeIndex) + 1);
  assert.ok(objectType, 'object type select');
  assert.ok(objectType.includes('disabled'));
  assert.ok(objectType.includes('value="multiple"'));
  assert.ok(dialog.includes('properties.quick_select.object_type.multiple'));
  assert.equal(objectType.includes('onChange'), false, 'object type has no fake options');
  assert.ok(dialog.includes('properties.quick_select.object_type_hint'));

  // Unmodeled property rows render as non-button options with the tag.
  const unmodeled = dialog.match(/property === null \? \([\s\S]*?\) : \(/)?.[0] ?? '';
  assert.ok(unmodeled, 'unmodeled row branch');
  assert.ok(unmodeled.includes('quick-select__option is-unmodeled'));
  assert.ok(unmodeled.includes('aria-disabled="true"'));
  assert.ok(unmodeled.includes('properties.quick_select.unmodeled'));
  assert.equal(unmodeled.includes('onClick'), false, 'unmodeled rows are not selectable');

  // Value stays a text input with the local-validation wiring and hint.
  assert.ok(dialog.includes('type="text"'));
  assert.ok(dialog.includes('properties.quick_select.value_hint'));
  assert.ok(dialog.includes('aria-invalid'));

  // How to apply uses two radios bound to method + append boolean; Append is
  // disabled while excluding and explained.
  assert.ok(dialog.includes('type="radio"'));
  assert.ok(dialog.includes('name="quick-select-apply"'));
  assert.ok(dialog.includes('updateMethod'));
  assert.ok(dialog.includes('quickSelectAppendAllowed'));
  assert.ok(dialog.includes('disabled={busy || !appendAllowed}'));
  assert.ok(dialog.includes('properties.quick_select.append_disabled_hint'));

  // Bottom buttons in official order OK -> Cancel -> Help; Help disabled with a
  // pending sentence and no handler.
  const footer = dialog.slice(dialog.indexOf('quick-select__footer'));
  assert.ok(footer.includes('dialog.options.ok'));
  assert.ok(footer.indexOf('dialog.options.ok') < footer.indexOf('dialog.options.cancel'));
  assert.ok(footer.indexOf('dialog.options.cancel') < footer.indexOf("t('properties.quick_select.help')"));
  assert.ok(footer.includes('properties.quick_select.help_pending'));
  const helpIndex = footer.indexOf("t('properties.quick_select.help')");
  const helpStart = footer.lastIndexOf('<Button', helpIndex);
  const help = footer.slice(helpStart, footer.indexOf('>', helpStart) + 1);
  assert.ok(help.includes('disabled'));
  assert.equal(help.includes('onClick'), false, 'Help is pending, not a fake action');

  assert.equal(/[\u3400-\u9fff\uf900-\ufaff]/.test(dialog), false, 'no hardcoded CJK');

  const palette = await readModule('components/PropertiesPalette.tsx');
  assert.ok(palette.includes("import { openQuickSelect } from '../chrome/surfaces.ts'"));
  assert.ok(palette.includes('onClick={openQuickSelect}'));
  assert.ok(palette.includes("label={t('draw.kind.qselect')}"));
  assert.equal(palette.includes('quickSelectOpen'), false, 'the dialog is a shared chrome surface');
  const surfaces = await readModule('components/ChromeSurfaces.tsx');
  assert.ok(surfaces.includes('{state.quickSelect ? <QuickSelectDialog onClose={closeQuickSelect} /> : null}'));
});

test('the dialog styling uses shared tokens and styles the official controls', async () => {
  const css = `${await readCss()}\n${await readModule('components/quick-select.css')}`;
  assert.ok(css.includes('.quick-select__backdrop'));
  assert.ok(css.includes('.quick-select__row'));
  assert.ok(css.includes('.quick-select__listbox'));
  assert.ok(css.includes('.quick-select__option'));
  assert.ok(css.includes('.quick-select__option.is-selected'));
  assert.ok(css.includes('.quick-select__option.is-unmodeled'));
  assert.ok(css.includes('.quick-select__group'));
  assert.ok(css.includes('.quick-select__radio'));
  assert.ok(css.includes('.quick-select__checkbox'));
  assert.ok(css.includes('.quick-select__field-hint'));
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
