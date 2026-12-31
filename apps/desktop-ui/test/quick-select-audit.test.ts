// Quick Select dialog audit: closed property/operator/scope/method model,
// exact QSELECT line construction (including the host tokenizer's parenthesis
// rule), empty/no-document/loading/error states, busy-close and focus mechanics,
// accessible names/titles/disabled states, long-value ellipsis with title,
// scoped CSS, >=22px touch targets, narrow-window scrolling, catalog-key
// closure, no hard-coded CJK/product copy, and no extra I/O or status writes.
//
// Source and pure-model assertions only: no DOM mount and no compile/test
// command is run by this suite.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import { HOST_NAMES } from './helpers.ts';
import {
  BUSY_KEY,
  NO_DOCUMENT_KEY,
  admitCommandText,
  setCommandCatalog,
} from '../src/commands/commands.ts';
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

setCommandCatalog(HOST_NAMES);

const CJK = /[\u3400-\u4dbf\u4e00-\u9fff\u3000-\u303f\uff00-\uffef]/;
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

function draft(overrides = {}) {
  return { ...DEFAULT_QUICK_SELECT_DRAFT, value: 'WALLS', ...overrides };
}

const LOADED = {
  documentLabel: 'fixture.dwg',
  entityCount: 3,
  loading: false,
  canOpen: true,
  canNew: true,
  canSave: true,
  canPlot: true,
  canFit: true,
  gridEnabled: true,
  snapGridEnabled: false,
  snapSpacing: 10,
  orthoEnabled: false,
};

test('the model covers every field and operator with existing catalog keys', () => {
  assert.deepEqual(
    QUICK_SELECT_PROPERTIES,
    QUICK_SELECT_PROPERTY_ROWS.filter(row => row.property !== null).map(row => row.property),
  );
  assert.equal(QUICK_SELECT_UNMODELED_PROPERTIES.length, 2);
  assert.equal(QUICK_SELECT_UNMODELED_PROPERTIES.every(row => row.property === null), true);
  assert.deepEqual([...QUICK_SELECT_OPERATORS], ['=', '!=', '>', '<', '>=', '<=', '~', '*']);
  assert.deepEqual([...QUICK_SELECT_SCOPES], ['drawing', 'selection']);
  assert.deepEqual([...QUICK_SELECT_METHODS], ['include', 'exclude']);
  assert.equal(DEFAULT_QUICK_SELECT_DRAFT.property, 'COLOR');
  assert.equal(DEFAULT_QUICK_SELECT_DRAFT.operator, '=');
  assert.equal(DEFAULT_QUICK_SELECT_DRAFT.scope, 'drawing');
  assert.equal(DEFAULT_QUICK_SELECT_DRAFT.method, 'include');
  assert.equal(DEFAULT_QUICK_SELECT_DRAFT.append, false);
  for (const row of QUICK_SELECT_PROPERTY_ROWS) {
    assert.ok(zh[row.labelKey]?.trim(), `zh-CN ${row.labelKey}`);
    assert.ok(en[row.labelKey]?.trim(), `en ${row.labelKey}`);
    if (row.property !== null) {
      assert.equal(quickSelectPropertyKey(row.property), row.labelKey);
    }
  }
  for (const operator of QUICK_SELECT_OPERATORS) {
    const key = quickSelectOperatorKey(operator);
    assert.ok(zh[key]?.trim(), key);
    assert.ok(en[key]?.trim(), key);
  }
  for (const scope of QUICK_SELECT_SCOPES) {
    const key = quickSelectScopeKey(scope);
    assert.ok(zh[key]?.trim(), key);
    assert.ok(en[key]?.trim(), key);
  }
  for (const method of QUICK_SELECT_METHODS) {
    const key = quickSelectMethodKey(method);
    assert.ok(zh[key]?.trim(), key);
    assert.ok(en[key]?.trim(), key);
    assert.equal(quickSelectAppendAllowed(method), method === 'include');
  }
});

test('the builder emits every property/operator/scope/method combination exactly', () => {
  for (const property of QUICK_SELECT_PROPERTIES) {
    for (const operator of QUICK_SELECT_OPERATORS) {
      const value = operator === '*' ? 'ignored' : 'X';
      assert.equal(
        quickSelectCommand(draft({ property, operator, value })),
        `QSELECT ${property} ${operator} ${operator === '*' ? '*' : 'X'}`,
        `${property} ${operator}`,
      );
    }
  }
  for (const scope of QUICK_SELECT_SCOPES) {
    for (const method of QUICK_SELECT_METHODS) {
      for (const append of [false, true]) {
        const modifier = method === 'exclude' ? ' EXCLUDE' : append ? ' APPEND' : '';
        const tail = scope === 'selection' ? ' SELECTION' : '';
        assert.equal(
          quickSelectCommand(draft({ scope, method, append })),
          `QSELECT COLOR = WALLS${modifier}${tail}`,
        );
      }
    }
  }
  // Whitespace keeps the quoted value; trimming is the dialog's only edit.
  assert.equal(quickSelectCommand(draft({ value: '  My Layer  ' })), 'QSELECT COLOR = "My Layer"');
  // Parentheses are standalone host tokens unless quoted; the chrome tokenizer
  // does not split them, so the dialog must quote them before admission.
  for (const value of ['A(B)C', 'A)B', 'A(B', '(A)', '(A B)']) {
    assert.equal(quickSelectCommand(draft({ value })), `QSELECT COLOR = "${value}"`, value);
  }
  assert.equal(quickSelectCommand(draft({ value: 'Layer*' })), 'QSELECT COLOR = Layer*');
});

test('invalid drafts stay local refusals before IPC', () => {
  for (const value of ['', '   ', '\t\n']) {
    assert.equal(quickSelectErrorKey(draft({ value })), 'properties.quick_select.value_required');
    assert.equal(quickSelectCommand(draft({ value })), null);
  }
  for (const value of ['A"B', '"', 'A" B']) {
    assert.equal(quickSelectErrorKey(draft({ value })), 'properties.quick_select.quote_unsupported');
    assert.equal(quickSelectCommand(draft({ value })), null);
  }
  // Select All ignores the field, like the host, and keeps the grammar valid.
  assert.equal(quickSelectErrorKey(draft({ operator: '*', value: '' })), null);
  assert.equal(quickSelectCommand(draft({ operator: '*', value: '' })), 'QSELECT COLOR * *');
  // Exclude ignores a stale append flag; the dialog also disables the checkbox.
  assert.equal(
    quickSelectCommand(draft({ method: 'exclude', append: true })),
    'QSELECT COLOR = WALLS EXCLUDE',
  );
});

test('admission reports no-document, loading, pending and ready states without inventing a result', () => {
  const admitted = admitCommandText('QSELECT COLOR = WALLS', { status: LOADED });
  assert.equal(admitted.kind, 'admitted');
  assert.equal(admitted.reasonKey, null);
  assert.equal(admitCommandText('QSELECT COLOR = "A(B)C"', { status: LOADED }).kind, 'admitted');

  const noDocument = admitCommandText('QSELECT COLOR = WALLS', {
    status: { ...LOADED, documentLabel: null },
  });
  assert.equal(noDocument.kind, 'unavailable');
  assert.equal(noDocument.reasonKey, NO_DOCUMENT_KEY);

  const loading = admitCommandText('QSELECT COLOR = WALLS', {
    status: { ...LOADED, loading: true },
  });
  assert.equal(loading.kind, 'unavailable');
  assert.equal(loading.reasonKey, BUSY_KEY);

  const pending = admitCommandText('QSELECT COLOR = WALLS', { status: LOADED, pending: true });
  assert.equal(pending.kind, 'unavailable');
  assert.equal(pending.reasonKey, BUSY_KEY);

  // Before the first status the chrome refuses to guess.
  assert.equal(admitCommandText('QSELECT COLOR = WALLS', { status: null }).kind, 'unavailable');
  // Zero matches is a host diagnostic, never a local success/message.
  assert.equal(NO_DOCUMENT_KEY, 'plot.no_document');
  assert.equal(BUSY_KEY, 'linux.busy');
});

test('the dialog wires the real states, focus trap and busy-close guard', async () => {
  const dialog = await readModule('components/QuickSelectDialog.tsx');

  assert.ok(dialog.includes("import { useConfirmDialogFocus } from './confirm-focus.ts';"));
  assert.ok(dialog.includes('const dialogRef = useRef<HTMLDivElement | null>(null);'));
  assert.ok(dialog.includes('useConfirmDialogFocus({ dialog: dialogRef, initial: valueRef }, requestClose)'));
  assert.ok(dialog.includes('const requestClose = useCallback(() => {'));
  assert.ok(dialog.includes('if (busy) return;'));
  assert.ok(dialog.includes('onPointerDown={event => { if (event.target === event.currentTarget) requestClose(); }}'));
  assert.ok(dialog.includes('disabled={busy}'));
  assert.ok((dialog.match(/onClick=\{requestClose\}/g) ?? []).length >= 2,
    'the close and cancel actions share the guarded close');

  // Dialog naming, busy state and description.
  assert.ok(dialog.includes('role="dialog"'));
  assert.ok(dialog.includes('aria-modal="true"'));
  assert.ok(dialog.includes('aria-labelledby="quick-select-title"'));
  assert.ok(dialog.includes('aria-describedby="quick-select-hint"'));
  assert.ok(dialog.includes('aria-busy={busy || undefined}'));
  assert.ok(dialog.includes('id="quick-select-hint"'));

  // Empty value: preview explains why OK is disabled and no error is painted
  // before the user has typed anything.
  assert.ok(dialog.includes("quickSelectCommand(draft)"));
  assert.ok(dialog.includes("const errorKey = quickSelectErrorKey(draft);"));
  assert.ok(dialog.includes("errorKey === 'properties.quick_select.quote_unsupported'"));
  assert.ok(dialog.includes("t('properties.quick_select.preview_empty')"));
  assert.ok(dialog.includes("if (command === null) return null;"));
  assert.ok(dialog.includes("if (shell.canCommand(command)) return null;"));
  assert.ok(dialog.includes("DOCUMENT_SCOPED_COMMANDS.includes('QSELECT') && shell.status && !shell.loading && !shell.documentOpen"));
  assert.ok(dialog.includes("t(NO_DOCUMENT_KEY, { command: t('draw.kind.qselect') })"));
  assert.ok(dialog.includes("unavailableReasonKey('QSELECT', { status: shell.status, pending: shell.pending })"));
  assert.ok(dialog.includes('const ready = command !== null && refusal === null && !busy;'));
  assert.ok(dialog.includes('disabled={!ready}'));
  assert.ok(dialog.includes('title={refusal ?? busyTitle}'));
  assert.ok(dialog.includes('role="alert"'));

  // The submit path keeps the busy guard, closes only on success and surfaces
  // a thrown error with the complete reason in the alert.
  assert.ok(dialog.includes('if (command === null || refusal !== null || busy) return;'));
  assert.equal((dialog.match(/await shell\.submitCommand\(command\)/g) ?? []).length, 1);
  assert.ok(dialog.includes('onClose();'));
  assert.match(dialog, /catch \(error\) \{\s*setSubmitError\(t\('properties\.quick_select\.submit_failed', \{/);
  assert.ok(dialog.includes('reason: error instanceof Error ? error.message : String(error ?? \'\')'));
  assert.ok(dialog.includes('} finally {'));
  assert.ok(dialog.includes('setBusy(false);'));

  // No local no-match/result fabrication: matching belongs to the host.
  assert.equal(/no.?match|selectedCount|matchCount/i.test(stripComments(dialog)), false);
});

test('dialog controls keep labels, titles, disabled states and roving keyboard behavior', async () => {
  const dialog = await readModule('components/QuickSelectDialog.tsx');

  // Close button disables while busy and keeps its accessible label.
  const closeIndex = dialog.indexOf('icon="close"');
  const close = dialog.slice(dialog.lastIndexOf('<IconButton', closeIndex), dialog.indexOf('/>', closeIndex) + 2);
  assert.ok(close.includes('label={t(\'dialog.options.close\')}'));
  assert.ok(close.includes('disabled={busy}'));
  assert.ok(close.includes('onClick={requestClose}'));
  assert.ok(close.includes('title={busy ? t(BUSY_KEY) : t(\'dialog.options.close\')}'));

  // Cancel disables/titles while busy and uses the guarded close.
  const cancelIndex = dialog.indexOf("t('dialog.options.cancel')");
  const cancel = dialog.slice(dialog.lastIndexOf('<Button', cancelIndex), dialog.indexOf('</Button>', cancelIndex));
  assert.ok(cancel.includes('disabled={busy}'));
  assert.ok(cancel.includes('title={busyTitle}'));
  assert.ok(cancel.includes('onClick={requestClose}'));

  // OK reports busy, exposes the refusal/busy title and submits the form.
  const okIndex = dialog.indexOf("t('dialog.options.ok')");
  const ok = dialog.slice(dialog.lastIndexOf('<Button', okIndex), dialog.indexOf('</Button>', okIndex));
  assert.ok(ok.includes('type="submit"'));
  assert.ok(ok.includes('disabled={!ready}'));
  assert.ok(ok.includes('aria-busy={busy || undefined}'));
  assert.ok(ok.includes('title={refusal ?? busyTitle}'));

  // Pending Help and the select-object picker stay disabled, titled and
  // described, with no fake action.
  const helpIndex = dialog.indexOf("t('properties.quick_select.help')");
  const help = dialog.slice(dialog.lastIndexOf('<Button', helpIndex), dialog.indexOf('</Button>', helpIndex));
  assert.ok(help.includes('disabled'));
  assert.ok(help.includes("title={t('properties.quick_select.help_pending')}"));
  assert.ok(help.includes('aria-describedby="quick-select-help-hint"'));
  assert.equal(help.includes('onClick'), false);
  assert.ok(dialog.includes('id="quick-select-help-hint"'));

  const pickIndex = dialog.indexOf('icon="select"');
  const picker = dialog.slice(dialog.lastIndexOf('<IconButton', pickIndex), dialog.indexOf('/>', pickIndex) + 2);
  assert.ok(picker.includes('disabled'));
  assert.ok(picker.includes('label={t(\'properties.quick_select.pick_objects_pending\')}'));
  assert.ok(picker.includes('title={t(\'properties.quick_select.pick_objects_pending\')}'));
  assert.equal(picker.includes('onClick'), false);

  // Object type is a disabled, explained read-only value; unmodeled rows are
  // non-button options that cannot be selected.
  const objectIndex = dialog.indexOf('id="quick-select-object-type"');
  const objectSelect = dialog.slice(dialog.lastIndexOf('<select', objectIndex), dialog.indexOf('>', objectIndex) + 1);
  assert.ok(objectSelect.includes('disabled'));
  assert.ok(objectSelect.includes('value="multiple"'));
  assert.ok(objectSelect.includes('aria-describedby="quick-select-object-type-hint"'));
  assert.equal(objectSelect.includes('onChange'), false);

  const unmodeled = dialog.match(/property === null \? \([\s\S]*?\) : \(/)?.[0] ?? '';
  assert.ok(unmodeled.includes('role="option"'));
  assert.ok(unmodeled.includes('aria-selected={false}'));
  assert.ok(unmodeled.includes('aria-disabled="true"'));
  assert.ok(unmodeled.includes("title={t('properties.quick_select.property_unmodeled')}"));
  assert.equal(unmodeled.includes('onClick'), false);
  assert.equal(unmodeled.includes('<button'), false);

  // Properties listbox: roving tabindex, arrow/home/end navigation and
  // delete/update wiring.
  assert.ok(dialog.includes('role="listbox"'));
  assert.ok(dialog.includes('aria-labelledby="quick-select-properties-label"'));
  assert.ok(dialog.includes('tabIndex={draft.property === property ? 0 : -1}'));
  assert.ok(dialog.includes('aria-selected={draft.property === property}'));
  assert.ok(dialog.includes('onClick={() => update(\'property\', property)}'));
  assert.ok(dialog.includes('onKeyDown={event => onPropertyKeyDown(event, property)}'));
  for (const key of ['ArrowDown', 'ArrowUp', 'Home', 'End']) {
    assert.ok(dialog.includes(`'${key}'`), key);
  }
  assert.ok(dialog.includes('event.preventDefault();'));
  assert.ok(dialog.includes('propertyRefs.current[target]?.focus?.({ preventScroll: true });'));

  // Value, scope, operator, radios and append reflect the staged draft.
  assert.ok(dialog.includes('value={wildcard ? \'*\' : draft.value}'));
  assert.ok(dialog.includes('disabled={busy || wildcard}'));
  assert.ok(dialog.includes('aria-invalid={localError !== null ? true : undefined}'));
  assert.ok(dialog.includes('aria-describedby="quick-select-hint quick-select-value-hint"'));
  assert.ok(dialog.includes('type="radio"'));
  assert.ok(dialog.includes('name="quick-select-apply"'));
  assert.ok(dialog.includes('checked={draft.method === method}'));
  assert.ok(dialog.includes('onChange={() => updateMethod(method)}'));
  assert.ok(dialog.includes('checked={appendAllowed ? draft.append : false}'));
  assert.ok(dialog.includes('disabled={busy || !appendAllowed}'));
  assert.ok(dialog.includes('aria-describedby={appendAllowed ? undefined : \'quick-select-append-hint\'}'));
});

test('long text ellipsizes with the full value in title and preview stays readable', async () => {
  const dialog = await readModule('components/QuickSelectDialog.tsx');
  const css = await readModule('components/quick-select.css');

  // Preview: full generated line in title, single-line ellipsis in CSS.
  assert.ok(dialog.includes('<code className="quick-select__preview" title={command ?? undefined}>'));
  const preview = declarationsFor(css, '.quick-select__preview');
  assert.equal(preview['white-space'], 'nowrap');
  assert.equal(preview.overflow, 'hidden');
  assert.equal(preview['text-overflow'], 'ellipsis');
  assert.equal(preview['min-width'], '0');
  assert.equal(preview['max-width'], '100%');

  // Option labels and property labels ellipsize instead of pushing the card.
  assert.ok(dialog.includes('<span className="quick-select__option-label" title={t(row.labelKey)}>'));
  const optionLabel = declarationsFor(css, '.quick-select__option-label');
  assert.equal(optionLabel['white-space'], 'nowrap');
  assert.equal(optionLabel.overflow, 'hidden');
  assert.equal(optionLabel['text-overflow'], 'ellipsis');
  assert.equal(optionLabel['min-width'], '0');
});

test('CSS is scoped, touch targets are >=22px and narrow windows scroll without overflow', async () => {
  const css = await readModule('components/quick-select.css');
  assert.ok(css.length > 0);

  // Every selector is scoped to the dialog (media queries excepted).
  for (const selector of selectorsOf(css)) {
    assert.ok(selector.startsWith('.quick-select'), `unscoped selector: ${selector}`);
  }

  // Card and form shrink inside the viewport; the body is the scrolling region.
  const card = declarationsFor(css, '.quick-select');
  assert.equal(card.width, 'min(440px, calc(100vw - 32px))');
  assert.equal(card['max-height'], 'calc(100dvh - 32px)');
  assert.equal(card.overflow, 'hidden');
  const form = declarationsFor(css, '.quick-select__form');
  assert.equal(form.flex, '1 1 auto');
  assert.equal(form['min-height'], '0');
  const body = declarationsFor(css, '.quick-select__body');
  assert.equal(body.flex, '1 1 auto');
  assert.equal(body['min-height'], '0');
  assert.equal(body['overflow-y'], 'auto');
  assert.equal(body['overscroll-behavior'], 'contain');
  const footer = declarationsFor(css, '.quick-select__footer');
  assert.equal(footer['flex-wrap'], 'wrap');
  assert.ok(css.includes('@media (max-width: 380px)'));
  assert.match(css, /@media \(max-width: 380px\) \{[\s\S]*\.quick-select__row \{[^}]*grid-template-columns: minmax\(0, 1fr\);/);
  assert.ok(css.includes('@media (pointer: coarse)'));

  // Minimum 22px targets for every interactive row/control.
  assert.ok(px(declarationsFor(css, '.quick-select__option')['min-height']) >= 22);
  assert.ok(px(declarationsFor(css, '.quick-select__radio')['min-height']) >= 22);
  assert.ok(px(declarationsFor(css, '.quick-select__checkbox')['min-height']) >= 22);
  assert.ok(px(declarationsFor(css, '.quick-select__control')['min-height']) >= 22);
  const iconButton = declarationsFor(css, '.quick-select .ui-icon-button');
  assert.ok(px(iconButton['min-width']) >= 22);
  assert.ok(px(iconButton['min-height']) >= 22);

  // Coarse pointers grow to the same 40px target as the sibling dialogs.
  assert.match(css, /@media \(pointer: coarse\) \{[\s\S]*min-height: 40px;/);
});

test('component and model add no CJK/product copy, catalog keys, I/O or status writes', async () => {
  const dialog = await readModule('components/QuickSelectDialog.tsx');
  const model = await readModule('properties/quick-select.ts');
  const css = await readModule('components/quick-select.css');

  for (const [name, source] of [['dialog', dialog], ['model', model], ['css', css]]) {
    assert.equal(CJK.test(source), false, `${name}: hardcoded CJK`);
    assert.equal(DEV_NOTE.test(stripComments(source)), false, `${name}: development note`);
  }
  assert.equal(PRODUCT.test(stripComments(dialog)), false, 'dialog: product name');
  assert.equal(PRODUCT.test(stripComments(model)), false, 'model: product name');
  assert.equal(PRODUCT.test(stripComments(css)), false, 'css: product name');

  for (const [name, source] of [['dialog', dialog], ['model', model]]) {
    const code = stripComments(source);
    assert.equal(DIRECT_IO.test(code), false, `${name}: direct I/O`);
    assert.equal(STATUS_WRITE.test(code), false, `${name}: status write`);
  }
  assert.equal((stripComments(dialog).match(/submitCommand\(/g) ?? []).length, 1,
    'the dialog uses the one command funnel exactly once');

  // Every literal catalog key the dialog reads resolves in both locales; the
  // model's dynamic keys are covered above. No total-key count is pinned here.
  assert.deepEqual(Object.keys(zh).sort(), Object.keys(en).sort(), 'catalog key sets match');
  const literalKeys = new Set(
    [...dialog.matchAll(/\bt\('([^']+)'/g)].map(match => match[1]),
  );
  for (const key of [
    'draw.kind.qselect',
    'dialog.options.close',
    'dialog.options.ok',
    'dialog.options.cancel',
    NO_DOCUMENT_KEY,
    BUSY_KEY,
    'properties.quick_select.hint',
    'properties.quick_select.value_required',
    'properties.quick_select.quote_unsupported',
    'properties.quick_select.submit_failed',
    'properties.quick_select.preview',
    'properties.quick_select.preview_empty',
    'properties.quick_select.help',
    'properties.quick_select.help_pending',
    'command.unsupported',
  ]) {
    literalKeys.add(key);
  }
  for (const key of literalKeys) {
    assert.ok(zh[key]?.trim(), `zh-CN ${key}`);
    assert.ok(en[key]?.trim(), `en ${key}`);
  }
  // The dialog has one alert role per local error, refusal and submit failure;
  // all three are rendered conditionally, never as fake success.
  assert.equal((dialog.match(/role="alert"/g) ?? []).length, 3);
});
