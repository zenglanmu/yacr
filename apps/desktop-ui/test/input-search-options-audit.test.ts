// Input Search Options dialog audit.
//
// The dialog edits the three real local preferences (`autoComplete`,
// `midStringSearch`, `suggestionDelayMs`) through the existing local store and
// the shared chrome surface; every other control is a disabled reference
// value. This suite pins the model validation and storage channel, the
// dialog's focus trap / Escape / backdrop / focus restore, its aria and
// described-by wiring, the honest absence of a fake busy/reset/success state,
// source hygiene (no hardcoded copy, product names, extra I/O or status
// writes), catalog-key closure without a key-count constant, and the
// stylesheet's scoping, narrow-window stacking and >=22px touch targets.
//
// Source/pure-model audit only: no DOM mount and no compile/test command is
// run by the suite.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import {
  INPUT_SEARCH_DEFAULTS,
  INPUT_SEARCH_DELAY_DEFAULT_MS,
  INPUT_SEARCH_DELAY_MAX_MS,
  INPUT_SEARCH_DELAY_MIN_MS,
  INPUT_SEARCH_STORAGE_KEY,
  currentInputSearchPreferences,
  isInputSearchOptionsDialogCommand,
  loadInputSearchPreferences,
  normalizeInputSearchPreferences,
  parseInputSearchPreferences,
  parseSuggestionDelayInput,
  resetInputSearchPreferencesForTests,
  saveInputSearchPreferences,
  setInputSearchPreferences,
  subscribeInputSearchPreferences,
} from '../src/commands/input-search-options.ts';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');

const CJK = /[\u3400-\u4dbf\u4e00-\u9fff\u3000-\u303f\uff00-\uffef]/;
const PRODUCT = /\b(?:AutoCAD|Revit|YACR|SolidWorks|ArchiCAD|BricsCAD|2024)\b/i;
const IO = /\b(?:fetch|XMLHttpRequest|localStorage|sessionStorage|indexedDB|WebSocket)\b|@tauri-apps|\binvoke\s*\(|node:fs|\breadFile\b|\bwriteFile\b|host\/invoke/;
const STATUS_WRITE = /shell\.status(?:\.[A-Za-z0-9_]+)?\s*(?:=(?!=)|\+\+|--)/;
const DEV_NOTE = /\b(?:TODO|FIXME|XXX|HACK)\b/;

function stripComments(source) {
  return source
    .replace(/\/\*[\s\S]*?\*\//g, '')
    .replace(/^\s*\/\/.*$/gm, '');
}

function fakeStorage(initial = {}) {
  const store = { ...initial };
  return {
    store,
    getItem(key) { return Object.prototype.hasOwnProperty.call(store, key) ? store[key] : null; },
    setItem(key, value) { store[key] = value; },
  };
}

function placeholders(value) {
  return [...value.matchAll(/\{([A-Za-z_][A-Za-z0-9_]*)\}/g)].map(match => match[1]).sort();
}

function px(value) {
  const match = /^(-?[\d.]+)px$/.exec(value ?? '');
  return match === null ? Number.NaN : Number(match[1]);
}

function functionBlock(source, startNeedle, endNeedle) {
  const start = source.indexOf(startNeedle);
  assert.ok(start >= 0, `missing ${startNeedle}`);
  const end = source.indexOf(endNeedle, start + startNeedle.length);
  assert.ok(end > start, `missing ${endNeedle} after ${startNeedle}`);
  return source.slice(start, end);
}

/** Every comma-separated selector in a stylesheet, normalized to one space. */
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

/** Declarations of the first rule whose selector list contains `selector`. */
function firstRuleDeclarations(css, selector) {
  const code = stripComments(css);
  const pattern = /([^{}]+)\{([^{}]*)\}/g;
  let match;
  while ((match = pattern.exec(code)) !== null) {
    const selectors = match[1].split(',').map(part => part.replace(/\s+/g, ' ').trim());
    if (!selectors.includes(selector)) continue;
    const out = {};
    for (const part of match[2].split(';')) {
      const colon = part.indexOf(':');
      if (colon < 0) continue;
      out[part.slice(0, colon).trim()] = part.slice(colon + 1).trim();
    }
    return out;
  }
  return {};
}

test('only the three real preferences exist, with a bounded whole-millisecond delay', () => {
  assert.deepEqual(INPUT_SEARCH_DEFAULTS, {
    autoComplete: true,
    midStringSearch: true,
    suggestionDelayMs: 300,
  });
  assert.equal(INPUT_SEARCH_DELAY_DEFAULT_MS, 300);
  assert.equal(INPUT_SEARCH_DELAY_MIN_MS, 0);
  assert.equal(INPUT_SEARCH_DELAY_MAX_MS, 5000);

  assert.equal(parseSuggestionDelayInput('0'), 0);
  assert.equal(parseSuggestionDelayInput(' 300 '), 300);
  assert.equal(parseSuggestionDelayInput('5000'), 5000);
  assert.equal(parseSuggestionDelayInput('000300'), 300);
  assert.equal(parseSuggestionDelayInput(300), 300);
  const fullWidth = String.fromCharCode(0xff13, 0xff10, 0xff10);
  for (const bad of [
    '-1', '-0', '5001', '3.5', '300ms', '+300', '1e3', '', '   ',
    '99999999999999999999', fullWidth, 'Infinity', null, undefined,
  ]) {
    assert.equal(parseSuggestionDelayInput(bad), null, `rejects ${String(bad)}`);
  }

  // Each field falls back independently; a corrupt delay never drops a bool.
  assert.deepEqual(
    normalizeInputSearchPreferences({ autoComplete: false, midStringSearch: 'yes', suggestionDelayMs: '450' }),
    { autoComplete: false, midStringSearch: true, suggestionDelayMs: 450 },
  );
  assert.equal(normalizeInputSearchPreferences({ suggestionDelayMs: -5 }).suggestionDelayMs, 0);
  assert.equal(normalizeInputSearchPreferences({ suggestionDelayMs: 999999 }).suggestionDelayMs, 5000);
  assert.equal(normalizeInputSearchPreferences(null).autoComplete, true);
  assert.deepEqual(parseInputSearchPreferences('###'), INPUT_SEARCH_DEFAULTS);
  assert.deepEqual(parseInputSearchPreferences(''), INPUT_SEARCH_DEFAULTS);
});

test('the preference store keeps one local key, round-trips and survives storage refusal', () => {
  assert.equal(INPUT_SEARCH_STORAGE_KEY, 'yacr.input-search-options');
  const storage = fakeStorage();
  assert.deepEqual(loadInputSearchPreferences(storage), INPUT_SEARCH_DEFAULTS);
  const saved = { autoComplete: false, midStringSearch: false, suggestionDelayMs: 120 };
  assert.equal(saveInputSearchPreferences(saved, storage), true);
  assert.equal(JSON.parse(storage.store[INPUT_SEARCH_STORAGE_KEY]).suggestionDelayMs, 120);
  assert.deepEqual(loadInputSearchPreferences(storage), saved);
  assert.deepEqual(
    loadInputSearchPreferences(fakeStorage({ [INPUT_SEARCH_STORAGE_KEY]: '###' })),
    INPUT_SEARCH_DEFAULTS,
  );
  const throwing = {
    getItem() { throw new Error('denied'); },
    setItem() { throw new Error('denied'); },
  };
  assert.deepEqual(loadInputSearchPreferences(throwing), INPUT_SEARCH_DEFAULTS);
  assert.equal(saveInputSearchPreferences(saved, throwing), false);
  assert.equal(saveInputSearchPreferences(saved, null), false);

  // The shared store normalizes before publishing and notifies subscribers.
  resetInputSearchPreferencesForTests();
  setInputSearchPreferences(INPUT_SEARCH_DEFAULTS);
  let notified = 0;
  const unsubscribe = subscribeInputSearchPreferences(() => { notified += 1; });
  const stored = setInputSearchPreferences({
    autoComplete: false, midStringSearch: false, suggestionDelayMs: 99999,
  });
  assert.deepEqual(stored, { autoComplete: false, midStringSearch: false, suggestionDelayMs: 5000 });
  assert.deepEqual(currentInputSearchPreferences(), stored);
  assert.equal(notified, 1);
  unsubscribe();
  setInputSearchPreferences({ autoComplete: true, midStringSearch: true, suggestionDelayMs: 5 });
  assert.equal(notified, 1, 'an unsubscribed listener is not called again');
  setInputSearchPreferences(INPUT_SEARCH_DEFAULTS);
  resetInputSearchPreferencesForTests();
});

test('INPUTSEARCHOPTIONS stays the bare local command and the dialog rides the existing surface', async () => {
  assert.equal(isInputSearchOptionsDialogCommand('INPUTSEARCHOPTIONS'), true);
  assert.equal(isInputSearchOptionsDialogCommand(' inputsearchoptions '), true);
  assert.equal(isInputSearchOptionsDialogCommand('-INPUTSEARCHOPTIONS'), false);
  assert.equal(isInputSearchOptionsDialogCommand('INPUTSEARCHOPTIONS LAYER'), false);
  assert.equal(isInputSearchOptionsDialogCommand('INPUTSEARCHOPTIONS\nLAYER'), false);
  assert.equal(isInputSearchOptionsDialogCommand(null), false);

  const surfaces = await readModule('chrome/surfaces.ts');
  assert.ok(surfaces.includes('export function openInputSearchOptions()'));
  assert.ok(surfaces.includes('export function closeInputSearchOptions()'));

  const selectors = await readModule('commands/local-selectors.ts');
  assert.ok(selectors.includes('if (isInputSearchOptionsDialogCommand(text)) return { kind: \'inputSearchOptions\' };'));
  assert.ok(selectors.includes("case 'inputSearchOptions': openInputSearchOptions(); break;"));

  const commandLine = await readModule('components/CommandLine.tsx');
  assert.ok(commandLine.includes("import { openInputSearchOptions } from '../chrome/surfaces.ts';"));
  assert.ok(commandLine.includes('openInputSearchOptions();'));
  assert.equal(commandLine.includes('InputSearchOptionsDialog'), false);

  const chrome = await readModule('components/ChromeSurfaces.tsx');
  assert.ok(chrome.includes("import { InputSearchOptionsDialog } from './InputSearchOptionsDialog.tsx';"));
  assert.ok(chrome.includes('setInputSearchPreferences,'));
  assert.ok(chrome.includes('useInputSearchPreferences,'));
  assert.ok(chrome.includes("} from '../commands/input-search-options.ts';"));
  assert.ok(chrome.includes('const inputSearch = useInputSearchPreferences();'));
  assert.ok(chrome.includes('preferences={inputSearch}'));
  assert.ok(chrome.includes('setInputSearchPreferences(next);'));
  assert.ok(chrome.includes('closeInputSearchOptions();'));
  assert.ok(chrome.includes('onClose={closeInputSearchOptions}'));
});

test('the dialog exposes only the real controls, disabled reference values and no invented reset', async () => {
  const dialog = await readModule('components/InputSearchOptionsDialog.tsx');
  const code = stripComments(dialog);
  assert.ok(code.includes('useState(preferences.autoComplete)'));
  assert.ok(code.includes('useState(preferences.midStringSearch)'));
  assert.ok(code.includes('useState(String(preferences.suggestionDelayMs))'));
  assert.ok(code.includes('checked={autoComplete}'));
  assert.ok(code.includes('checked={midString}'));
  assert.ok(code.includes('onChange={event => setAutoComplete(event.target.checked)}'));
  assert.ok(code.includes('onChange={event => setMidString(event.target.checked)}'));
  assert.ok(code.includes('value={delayText}'));
  assert.ok(code.includes('setDelayText(event.target.value)'));
  assert.equal((code.match(/onChange=\{/g) ?? []).length, 3, 'exactly three live writers');

  // Pending controls: reference values only, disabled with data-pending and no
  // writer. Seven static inputs plus the mapped Content Type checkbox.
  const disabledReference = code.match(/defaultChecked disabled/g) ?? [];
  assert.ok(disabledReference.length >= 7, `expected disabled reference controls, saw ${disabledReference.length}`);
  assert.ok(code.includes('data-pending="true"'));
  assert.equal(/defaultChecked disabled[^>]*onChange/.test(code), false, 'pending controls have no writer');
  assert.ok(code.includes("disabled title={t('input_search.pending_help')}"));
  for (const key of [
    'input_search.pending_sort', 'input_search.pending_autocorrect',
    'input_search.pending_system_variables', 'input_search.pending_content',
    'input_search.pending_help',
  ]) {
    assert.ok(code.includes(`title={t('${key}')}`), `disabled controls explain ${key}`);
  }
  assert.ok(code.includes('labelKey: \'input_search.content.block\''));
  assert.equal(/\breset\b/i.test(code), false, 'no reset action is invented for this host');
});

test('OK validates before applying; Cancel, backdrop, close icon and Escape only dismiss', async () => {
  const dialog = await readModule('components/InputSearchOptionsDialog.tsx');
  const code = stripComments(dialog);
  const apply = functionBlock(code, 'function apply()', 'return createPortal(');
  const parseAt = apply.indexOf('const delay = parseSuggestionDelayInput(delayText);');
  const nullAt = apply.indexOf('if (delay === null)');
  const errorAt = apply.indexOf("setError(t('input_search.delay_invalid'");
  const returnAt = apply.indexOf('return;', errorAt);
  const clearAt = apply.indexOf('setError(null);');
  const onApplyAt = apply.indexOf(
    'onApply({ autoComplete, midStringSearch: midString, suggestionDelayMs: delay });',
  );
  assert.ok(parseAt >= 0 && nullAt > parseAt && errorAt > nullAt && returnAt > errorAt
    && clearAt > returnAt && onApplyAt > clearAt, 'validate, error-and-return, then clear and apply');
  assert.equal(apply.includes('onClose'), false, 'OK leaves closing to the caller after the save');
  assert.ok(apply.includes('min: INPUT_SEARCH_DELAY_MIN_MS'));
  assert.ok(apply.includes('max: INPUT_SEARCH_DELAY_MAX_MS'));

  assert.ok(code.includes("onClick={apply}"));
  assert.equal((code.match(/onClick=\{onClose\}/g) ?? []).length, 2, 'close icon and Cancel dismiss');
  assert.ok(code.includes(
    'onPointerDown={event => { if (event.target === event.currentTarget) onClose(); }}',
  ));
  assert.ok(code.includes("id=\"input-search-error\" role=\"alert\""));
  assert.ok(code.includes("aria-describedby={error !== null ? 'input-search-error' : undefined}"));
  assert.ok(code.includes('aria-invalid={error !== null ? true : undefined}'));
  assert.ok(code.includes('if (error !== null) setError(null)'));

  // The local preference write is synchronous, so there is no fake busy state
  // or success banner to race with; Escape and backdrop close directly.
  assert.equal(code.includes('async function apply'), false);
  assert.equal(code.includes('setBusy'), false);
  assert.equal(code.includes('aria-busy'), false);
  assert.equal(code.includes('role="status"'), false);
});

test('the dialog traps Tab, focuses the first live control, restores focus and guards IME Escape', async () => {
  const dialog = await readModule('components/InputSearchOptionsDialog.tsx');
  const code = stripComments(dialog);
  assert.ok(code.includes('role="dialog"'));
  assert.ok(code.includes('aria-modal="true"'));
  assert.ok(code.includes('aria-labelledby="input-search-heading"'));
  assert.ok(code.includes('id="input-search-heading"'));
  assert.ok(code.includes('aria-describedby="input-search-notes"'));
  assert.ok(code.includes('id="input-search-notes"'));
  assert.ok(code.includes('ref={dialogRef}'));
  assert.ok(code.includes('tabIndex={-1}'));
  assert.ok(code.includes('(firstControlRef.current ?? dialogRef.current)?.focus?.({ preventScroll: true })'));
  assert.ok(code.includes('document.activeElement instanceof HTMLElement'));
  assert.ok(code.includes('document.contains(previous)'));
  assert.ok(code.includes('previous.focus({ preventScroll: true })'));

  assert.ok(code.includes('const FOCUSABLE = ['));
  for (const selector of [
    "'button:not([disabled])'",
    "'input:not([disabled])'",
    "'[tabindex]:not([tabindex=\"-1\"])'",
  ]) {
    assert.ok(code.includes(selector), `focusable selector ${selector}`);
  }
  const keydown = functionBlock(code, 'const onKeyDown = (event: KeyboardEvent) => {', 'window.addEventListener');
  assert.ok(keydown.includes('if (event.isComposing || event.keyCode === 229) return;'));
  const escapeAt = keydown.indexOf("if (event.key === 'Escape')");
  const closeAt = keydown.indexOf('onClose();', escapeAt);
  const tabAt = keydown.indexOf("if (event.key !== 'Tab') return;");
  assert.ok(escapeAt >= 0 && closeAt > escapeAt && closeAt < tabAt,
    'Escape closes and returns before the Tab trap');
  assert.ok(keydown.includes('event.shiftKey && (!inside || active === first)'));
  assert.ok(keydown.includes('!event.shiftKey && (!inside || active === last)'));
  assert.ok(keydown.includes('last.focus();'));
  assert.ok(keydown.includes('first.focus();'));
  assert.ok(keydown.includes('node.focus();'));
  assert.ok(keydown.includes('event.preventDefault();'));
  assert.ok(keydown.includes('event.stopPropagation();'));
  assert.ok(code.includes("window.addEventListener('keydown', onKeyDown, true)"));
});

test('sources stay free of CJK, product names, extra I/O, shell status writes and dev notes', async () => {
  const files = [
    'components/InputSearchOptionsDialog.tsx',
    'components/input-search-options.css',
    'commands/input-search-options.ts',
  ];
  for (const file of files) {
    const source = await readModule(file);
    assert.equal(CJK.test(source), false, `${file}: hardcoded CJK`);
    const code = stripComments(source);
    // The local preference key is `yacr.input-search-options`, a storage
    // namespace rather than shipped copy; everything else must stay nameless.
    const copy = file === 'commands/input-search-options.ts'
      ? code.replaceAll("'yacr.input-search-options'", "''")
      : code;
    assert.equal(PRODUCT.test(copy), false, `${file}: product name in shipped copy`);
    assert.equal(DEV_NOTE.test(code), false, `${file}: development note marker`);
  }
  const dialog = stripComments(await readModule('components/InputSearchOptionsDialog.tsx'));
  assert.equal(IO.test(dialog), false, 'the dialog performs no direct I/O or storage');
  assert.equal(STATUS_WRITE.test(dialog), false, 'the dialog writes no shell status');
  assert.equal(dialog.includes('setShell'), false);
  assert.equal(dialog.includes('shell.'), false);
  assert.equal(dialog.includes('recordHistory'), false);
  assert.ok(dialog.includes("import './input-search-options.css';"));

  // The model owns the one local storage key; it never reaches the host.
  const model = await readModule('commands/input-search-options.ts');
  assert.equal(model.includes('@tauri-apps'), false);
  assert.equal(model.includes('invoke('), false);
  assert.equal(model.includes('shell.status'), false);
  assert.ok(model.includes("export const INPUT_SEARCH_STORAGE_KEY = 'yacr.input-search-options'"));
});

test('every dialog catalog key already exists in both locales with matching placeholders', async () => {
  const dialog = await readModule('components/InputSearchOptionsDialog.tsx');
  const code = stripComments(dialog);
  const used = new Set(
    [...code.matchAll(/\bt\(\s*'([^']+)'/g)].map(match => match[1]),
  );
  const contentKeys = [...code.matchAll(/labelKey: '(input_search\.content\.[a-z_]+)'/g)]
    .map(match => match[1]);
  assert.deepEqual(contentKeys, [
    'input_search.content.block',
    'input_search.content.layer',
    'input_search.content.hatch',
    'input_search.content.text_style',
    'input_search.content.dim_style',
    'input_search.content.visual_style',
  ]);
  for (const key of contentKeys) used.add(key);

  for (const key of [
    'input_search.title', 'input_search.enable_autocomplete', 'input_search.enable_mid_string',
    'input_search.suggestion_delay', 'input_search.delay_invalid', 'input_search.ok',
    'input_search.cancel', 'input_search.help', 'input_search.pending_help',
    'input_search.local_note', 'input_search.pending_note', 'dialog.options.close',
  ]) {
    assert.ok(used.has(key), `dialog references ${key}`);
  }
  for (const key of used) {
    assert.ok(key.startsWith('input_search.') || key.startsWith('dialog.options.'),
      `unexpected key namespace ${key}`);
    for (const [locale, catalog] of [['en', en], ['zh-CN', zh]]) {
      assert.equal(typeof catalog[key], 'string', `${locale} missing ${key}`);
      assert.ok(catalog[key].trim().length > 0, `${locale} empty ${key}`);
      assert.equal(PRODUCT.test(catalog[key]), false, `${locale} ${key}: product name`);
    }
    assert.deepEqual(placeholders(en[key]), placeholders(zh[key]), key);
  }
  // Both catalogs carry the same input_search namespace; no key was added to
  // one locale alone.
  const enKeys = Object.keys(en).filter(key => key.startsWith('input_search.')).sort();
  const zhKeys = Object.keys(zh).filter(key => key.startsWith('input_search.')).sort();
  assert.deepEqual(enKeys, zhKeys);
  for (const key of enKeys) {
    assert.equal(PRODUCT.test(en[key]) || PRODUCT.test(zh[key]), false, `${key}: product name`);
  }
});

test('the stylesheet stays scoped, stacks on narrow windows and keeps touch targets >=22px', async () => {
  const css = await readModule('components/input-search-options.css');
  const code = stripComments(css);
  for (const selector of selectorsOf(css)) {
    assert.ok(selector.startsWith('.input-search'),
      `input-search-options.css selector is out of scope: ${selector}`);
  }

  const card = firstRuleDeclarations(css, '.input-search');
  assert.equal(card.width, 'min(586px, calc(100vw - 32px))');
  assert.ok(code.includes('max-height: calc(100vh - 32px);'));
  assert.ok(code.includes('max-height: calc(100dvh - 32px);'));
  assert.equal(card['min-height'], '0');
  assert.equal(card.overflow, 'hidden');

  const body = firstRuleDeclarations(css, '.input-search__body');
  assert.equal(body['min-height'], '0');
  assert.equal(body['overflow-y'], 'auto');
  assert.equal(body['overscroll-behavior'], 'contain');
  assert.equal(body['grid-template-columns'], 'minmax(0, 1fr) 238px');
  const flat = code.replace(/\s+/g, ' ');
  assert.ok(flat.includes(
    '@media (max-width: 620px) { .input-search__body { grid-template-columns: minmax(0, 1fr); }',
  ), 'a narrow window stacks the two columns');

  // Long labels wrap instead of overflowing the card.
  const headTitle = firstRuleDeclarations(css, '.input-search__head h2');
  assert.equal(headTitle['min-width'], '0');
  assert.equal(headTitle.overflow, 'hidden');
  assert.equal(headTitle['text-overflow'], 'ellipsis');
  const check = firstRuleDeclarations(css, '.input-search__check');
  const checkText = firstRuleDeclarations(css, '.input-search__check > span');
  assert.equal(checkText['min-width'], '0');
  assert.equal(checkText['overflow-wrap'], 'anywhere');
  assert.equal(firstRuleDeclarations(css, '.input-search__content-head')['overflow-wrap'], 'anywhere');
  assert.equal(firstRuleDeclarations(css, '.input-search__subhead')['overflow-wrap'], 'anywhere');

  const touch = [
    ['.input-search__head .ui-icon-button', 'min-width'],
    ['.input-search__head .ui-icon-button', 'min-height'],
    ['.input-search__foot .ui-button', 'min-height'],
    ['.input-search__check', 'min-height'],
    ['.input-search__number', 'min-height'],
    ['.input-search__arrow', 'min-width'],
    ['.input-search__arrow', 'min-height'],
  ];
  for (const [selector, prop] of touch) {
    const value = px(firstRuleDeclarations(css, selector)[prop]);
    assert.ok(value >= 22, `${selector} ${prop} is ${value}px, expected >=22px`);
  }
  assert.ok(px(check['min-height']) >= 22, 'checkbox rows are at least 22px tall');
});
