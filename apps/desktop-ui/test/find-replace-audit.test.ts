// Find and Replace dialog audit.
//
// Source/pure-model audit (no DOM mount and no compile/test command run by the
// suite): field validation and the exact FIND line builder, the host-reported
// findOptions block, the real FIND/FINDMATCH/FINDINCLUDE command funnel and
// host-echo toggles, disabled/error/empty/no-result states, Enter/Escape/Tab
// focus mechanics with IME guards and opener focus restore, ARIA/title wiring,
// catalog-key closure without a key-count constant, source hygiene (no CJK,
// product name, extra I/O or shell status write) and the dialog stylesheet's
// scoping, narrow-window scrolling and >=22px touch targets.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import {
  DEFAULT_FIND_REPLACE_DRAFT,
  findCommand,
  findOptionsOf,
  findReplaceErrorKey,
  findReplaceReplacementErrorKey,
  isFindReplaceDialogCommand,
  replaceAllCommand,
} from '../src/search/find-replace.ts';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');

const CJK = /[\u3400-\u4dbf\u4e00-\u9fff\u3000-\u303f\uff00-\uffef]/;
const PRODUCT = /\b(?:AutoCAD|Revit|YACR|SolidWorks|ArchiCAD|BricsCAD|2024)\b/i;
const DIRECT_IO = /\b(?:fetch|XMLHttpRequest|localStorage|sessionStorage|indexedDB|WebSocket)\b|@tauri-apps|\binvoke\s*\(|node:fs|\breadFile\b|\bwriteFile\b/;
const STATUS_WRITE = /shell\.status(?:\.[A-Za-z0-9_]+)?\s*(?:=(?!=)|\+\+|--)/;
const DEV_NOTE = /\b(?:TODO|FIXME|XXX|HACK)\b/;

function stripComments(source) {
  return source
    .replace(/\/\*[\s\S]*?\*\//g, '')
    .replace(/^\s*\/\/.*$/gm, '');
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
function declarationsFor(css, selector) {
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

function px(value) {
  const match = /^(-?[\d.]+)px$/.exec(value ?? '');
  return match === null ? Number.NaN : Number(match[1]);
}

function placeholders(value) {
  return [...value.matchAll(/\{([A-Za-z_][A-Za-z0-9_]*)\}/g)].map(match => match[1]).sort();
}

test('the model validates fields, trims, and refuses arrow/control/empty needles', () => {
  assert.equal(Object.isFrozen(DEFAULT_FIND_REPLACE_DRAFT), true);
  assert.deepEqual({ ...DEFAULT_FIND_REPLACE_DRAFT }, { needle: '', replacement: '' });

  assert.equal(findReplaceErrorKey(''), 'find_replace.needle_required');
  assert.equal(findReplaceErrorKey('    '), 'find_replace.needle_required');
  assert.equal(findReplaceErrorKey('a => b'), 'find_replace.needle_arrow');
  assert.equal(findReplaceErrorKey('  =>  '), 'find_replace.needle_arrow');
  assert.equal(findReplaceErrorKey(' alpha '), null);

  for (const ch of ['\u0000', '\u0009', '\u000a', '\u001f', '\u007f', '\u0085', '\u009f', '\u2028', '\u2029']) {
    assert.equal(findReplaceErrorKey(`a${ch}b`), 'find_replace.control_char', `needle ${ch.charCodeAt(0)}`);
    assert.equal(findReplaceErrorKey('a', `b${ch}c`), 'find_replace.control_char', `replacement ${ch.charCodeAt(0)}`);
    assert.equal(findReplaceReplacementErrorKey(`b${ch}c`), 'find_replace.control_char');
  }
  assert.equal(findReplaceReplacementErrorKey('clean'), null);

  assert.equal(findCommand(' alpha '), 'FIND alpha');
  assert.equal(findCommand('hello world'), 'FIND hello world');
  assert.equal(findCommand('a => b'), null);
  assert.equal(findCommand(''), null);
  assert.equal(replaceAllCommand('alpha', 'beta'), 'FIND alpha => beta');
  assert.equal(replaceAllCommand(' alpha ', ' beta '), 'FIND alpha => beta');
  assert.equal(replaceAllCommand('alpha', ''), 'FIND alpha =>', 'empty replacement stays an explicit delete');
  assert.equal(replaceAllCommand('alpha', '  '), 'FIND alpha =>');
  assert.equal(replaceAllCommand('alpha', 'x => y'), 'FIND alpha => x => y');
  assert.equal(replaceAllCommand('a => b', 'c'), null);
  assert.equal(replaceAllCommand('alpha', 'bad\t'), null);

  assert.equal(isFindReplaceDialogCommand('FIND'), true);
  assert.equal(isFindReplaceDialogCommand(' find '), true);
  assert.equal(isFindReplaceDialogCommand('FIND alpha'), false);
  assert.equal(isFindReplaceDialogCommand('-FIND'), false);
  assert.equal(isFindReplaceDialogCommand('FINDER'), false);
  assert.equal(isFindReplaceDialogCommand(null), false);
  assert.equal(isFindReplaceDialogCommand(undefined), false);
});

test('only the two host-reported find switches are read; missing or malformed blocks are null', () => {
  for (const status of [
    null, undefined, {}, { findOptions: undefined }, { findOptions: null },
    { findOptions: [] }, { findOptions: 'on' }, { findOptions: 1 },
    { findOptions: { matchCase: 1, includeBlocks: true } },
    { findOptions: { matchCase: true } },
    { findOptions: { matchCase: true, includeBlocks: 'false' } },
    { findOptions: { includeBlocks: true } },
  ]) {
    assert.equal(findOptionsOf(status), null, JSON.stringify(status));
  }
  assert.deepEqual(
    findOptionsOf({ findOptions: { matchCase: true, includeBlocks: false } }),
    { matchCase: true, includeBlocks: false },
  );
  const parsed = findOptionsOf({
    findOptions: { matchCase: false, includeBlocks: true, extra: 'ignored' },
  });
  assert.deepEqual(parsed, { matchCase: false, includeBlocks: true });
  assert.deepEqual(Object.keys(parsed).sort(), ['includeBlocks', 'matchCase']);
});

test('the dialog submits only FIND/FINDMATCH/FINDINCLUDE through the shell funnel', async () => {
  const dialog = await readModule('components/FindReplaceDialog.tsx');
  const code = stripComments(dialog);
  for (const needle of [
    'findCommand(draft.needle)',
    'replaceAllCommand(draft.needle, draft.replacement)',
    'shell.canCommand(line)',
    'await shell.submitCommand(line)',
    "shell.canCommand('FINDMATCH')",
    "shell.submitCommand('FINDMATCH')",
    "shell.canCommand('FINDINCLUDE')",
    "shell.submitCommand('FINDINCLUDE')",
    'findOptionsOf(shell.status)',
    'next === findOptions.matchCase',
    'next === findOptions.includeBlocks',
  ]) {
    assert.ok(code.includes(needle), needle);
  }

  const submitted = [...code.matchAll(/shell\.submitCommand\(([^)]*)\)/g)].map(match => match[1].trim());
  assert.deepEqual(submitted.sort(), ["'FINDINCLUDE'", "'FINDMATCH'", 'line'].sort());
  assert.equal(submitted.length, 3, 'submission goes through the one shell funnel only');
  const commandLiterals = [...new Set([...code.matchAll(/'([A-Z][A-Z0-9_]{2,})'/g)].map(match => match[1]))].sort();
  assert.deepEqual(commandLiterals, ['FIND', 'FINDINCLUDE', 'FINDMATCH']);

  // Only reads the host status/pending flags and submits/tests admission.
  const shellRefs = [...new Set([...code.matchAll(/\bshell\.([A-Za-z_][A-Za-z0-9_]*)/g)].map(match => match[1]))].sort();
  assert.deepEqual(shellRefs, ['canCommand', 'documentOpen', 'loading', 'pending', 'status', 'submitCommand'].sort());
  assert.equal(DIRECT_IO.test(code), false, 'no direct I/O or storage');
  assert.equal(STATUS_WRITE.test(code), false, 'no shell status write');
  assert.equal(/\bsetShell\b/.test(code), false);
  assert.equal(/\brecordHistory/.test(code), false);
  assert.equal(/\breportError\b/.test(code), false);
  assert.ok(code.includes("import './find-replace.css';"));

  const model = stripComments(await readModule('search/find-replace.ts'));
  assert.equal(DIRECT_IO.test(model), false);
  assert.equal(STATUS_WRITE.test(model), false);
  assert.equal(/\bshell\b/.test(model), false);
  assert.equal(model.includes('@tauri-apps'), false);
});

test('inputs, options and pending controls expose only real writers and host-echo state', async () => {
  const dialog = await readModule('components/FindReplaceDialog.tsx');
  const code = stripComments(dialog);

  assert.ok(code.includes('const [draft, setDraft] = useState<FindReplaceDraft>(DEFAULT_FIND_REPLACE_DRAFT);'));
  assert.ok(code.includes('value={draft.needle}'));
  assert.ok(code.includes('value={draft.replacement}'));
  assert.ok(code.includes("update('needle', event.target.value)"));
  assert.ok(code.includes("update('replacement', event.target.value)"));
  assert.ok(code.includes('autoComplete="off"'));
  assert.ok(code.includes('spellCheck={false}'));
  assert.ok(code.includes('placeholder={t(\'find_replace.needle_placeholder\')}'));
  assert.ok(code.includes('placeholder={t(\'find_replace.replacement_placeholder\')}'));
  assert.ok(code.includes('disabled={busy}'));
  assert.equal((code.match(/update\('(?:needle|replacement)', event\.target\.value\)/g) ?? []).length, 2,
    'exactly two live field writers');

  const commands = [...code.matchAll(
    /id: '[a-z_]+', labelKey: 'find_replace\.option\.[a-z_]+', command: (null|'FINDMATCH'|'FINDINCLUDE')/g,
  )].map(match => match[1]);
  assert.deepEqual(commands, [
    "'FINDMATCH'", 'null', 'null', 'null',
    "'FINDINCLUDE'", 'null', 'null', 'null',
  ], 'eight Search Options in order with only two real toggles');
  assert.equal((code.match(/labelKey: 'find_replace\.text_type\./g) ?? []).length, 6);
  assert.ok(code.includes('checked={matchCase}'));
  assert.ok(code.includes('checked={includeBlocks}'));
  assert.ok(code.includes('const matchCaseDisabled = busy || findOptions === null || !matchCaseAdmitted;'));
  assert.ok(code.includes('const includeBlocksDisabled = busy || findOptions === null || !includeBlocksAdmitted;'));
  assert.ok(code.includes('if (matchCaseDisabled || busyRef.current || !shell.canCommand(\'FINDMATCH\')) return;'));
  assert.ok(code.includes('if (includeBlocksDisabled || busyRef.current || !shell.canCommand(\'FINDINCLUDE\')) return;'));
  assert.ok(code.includes('if (findOptions === null || next === findOptions.matchCase) return;'));
  assert.ok(code.includes('if (findOptions === null || next === findOptions.includeBlocks) return;'));
  assert.equal(code.includes('setMatchCase'), false, 'no optimistic local mirror');
  assert.equal(code.includes('setIncludeBlocks'), false, 'no optimistic local mirror');

  const pending = functionBlock(code, 'function PendingCheckbox', 'export interface FindReplaceDialogProps');
  assert.ok(pending.includes('disabled'));
  assert.equal(pending.includes('onClick'), false);
  assert.equal(pending.includes('onChange'), false);
  assert.ok(pending.includes('t(hintKey)'));
  assert.equal(code.includes('find-replace__mode-pending'), false);
  assert.match(code, /disabled\s+title=\{t\('find_replace\.replace_one\.pending'\)\}/);
  assert.match(code, /disabled\s+title=\{t\('find_replace\.help\.pending'\)\}/);
  assert.ok(code.includes("title={t('find_replace.find_where.pending')}"));
  assert.ok(code.includes("aria-label={t('find_replace.select_objects')}"));
  assert.ok(code.includes("title={t('find_replace.list_results.pending')}"));
  assert.equal(dialog.includes('find-replace__preview'), false, 'no command-line preview box');
  assert.ok(code.includes("title={t(optionsOpen ? 'find_replace.collapse_options' : 'find_replace.expand_options')}"));
  assert.ok(code.includes('aria-expanded={optionsOpen}'));
  assert.ok(code.includes('aria-controls="find-replace-options"'));
});

test('empty, error, submit and no-result states stay honest without a fake result list', async () => {
  const dialog = await readModule('components/FindReplaceDialog.tsx');
  const code = stripComments(dialog);

  assert.ok(code.includes("const errorKey = findReplaceErrorKey(draft.needle, draft.replacement);"));
  assert.ok(code.includes('const needleErrorKey = findReplaceErrorKey(draft.needle);'));
  assert.ok(code.includes('const replacementErrorKey = findReplaceReplacementErrorKey(draft.replacement);'));
  assert.ok(code.includes("const liveError = errorKey === null || errorKey === 'find_replace.needle_required' ? null : t(errorKey);"));
  assert.ok(code.includes('const needleInvalid = needleErrorKey === \'find_replace.needle_arrow\''));
  assert.ok(code.includes('const replacementInvalid = replacementErrorKey !== null;'));
  assert.ok(code.includes('aria-invalid={needleInvalid || undefined}'));
  assert.ok(code.includes('aria-invalid={replacementInvalid || undefined}'));
  assert.ok(code.includes("aria-describedby={liveError ? 'find-replace-error' : undefined}"));
  assert.equal((code.match(/aria-describedby=\{liveError \? 'find-replace-error' : undefined\}/g) ?? []).length, 2);
  assert.ok(code.includes('id="find-replace-error"'));
  assert.ok(code.includes('id="find-replace-refusal"'));
  assert.ok(code.includes('id="find-replace-submit-error"'));
  assert.equal((code.match(/role="alert"/g) ?? []).length, 3);
  assert.ok(code.includes("t('find_replace.submit_failed'"));
  assert.ok(code.includes("t('find_replace.toggle_failed'"));
  assert.ok(code.includes('setSubmitError(null);'));

  assert.ok(code.includes('const findTitle = reportRefusal ?? (needleErrorKey !== null ? t(needleErrorKey) : undefined);'));
  assert.ok(code.includes('const replaceTitle = replaceRefusal ?? (errorKey !== null ? t(errorKey) : undefined);'));
  assert.ok(code.includes('title={findTitle}'));
  assert.ok(code.includes('title={replaceTitle}'));
  assert.ok(code.includes('aria-describedby={reportRefusal ? \'find-replace-refusal\' : undefined}'));
  assert.ok(code.includes('disabled={busy || replaceLine === null || replaceRefusal !== null}'));
  assert.ok(code.includes('disabled={busy || reportLine === null || reportRefusal !== null}'));

  // Combined busy state and in-flight ref: repeated clicks/keys cannot queue
  // the same FIND/toggle twice.
  assert.ok(code.includes('const busyRef = useRef(false);'));
  assert.ok(code.includes('if (line === null || refusal !== null || busy || busyRef.current) return;'));
  assert.equal((code.match(/busyRef\.current = true;/g) ?? []).length, 3);
  assert.equal((code.match(/busyRef\.current = false;/g) ?? []).length, 3);
  assert.ok(code.includes('aria-busy={busy || undefined}'));

  // No invented match count/list/no-match UI or direct result reads: the host
  // prints matches on the command line, and the List results checkbox is a
  // disabled truthful placeholder.
  for (const absent of [
    'role="listbox"', 'role="status"', 'shell.commandResult',
    'find_replace.no_match', 'no_matches', 'result_count', 'find-replace__results-list',
  ]) {
    assert.equal(code.includes(absent), false, absent);
  }
  assert.ok(code.includes("t('find_replace.list_results.pending')"));
  assert.match(code, /disabled\s+title=\{t\('find_replace\.list_results\.pending'\)\}/);
});

test('Enter submits the field it belongs to; Escape/Tab trap focus and restore the opener', async () => {
  const dialog = await readModule('components/FindReplaceDialog.tsx');
  const code = stripComments(dialog);

  assert.ok(code.includes('role="dialog"'));
  assert.ok(code.includes('aria-modal="true"'));
  assert.ok(code.includes('aria-labelledby="find-replace-title"'));
  assert.ok(code.includes('id="find-replace-title"'));
  assert.ok(code.includes('<h2 id="find-replace-title" title={t(\'find_replace.title\')}>'));
  assert.ok(code.includes('ref={dialogRef}'));
  assert.ok(code.includes('tabIndex={-1}'));

  // Focus starts on the needle field and falls back to the card; the element
  // focused before opening is restored when the dialog unmounts.
  assert.ok(code.includes('const previous = document.activeElement instanceof HTMLElement ? document.activeElement : null;'));
  assert.ok(code.includes('(needleRef.current ?? dialogRef.current)?.focus?.({ preventScroll: true })'));
  assert.ok(code.includes('if (previous && document.contains(previous)) {'));
  assert.ok(code.includes('previous.focus({ preventScroll: true });'));

  assert.ok(code.includes('const FOCUSABLE = ['));
  for (const selector of [
    "'button:not([disabled])'", "'[href]'", "'input:not([disabled])'",
    "'select:not([disabled])'", "'textarea:not([disabled])'",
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
  assert.ok(code.includes("window.addEventListener('keydown', onKeyDown, true)"));
  assert.ok(code.includes("window.removeEventListener('keydown', onKeyDown, true)"));
  assert.ok(keydown.includes('Array.from(node.querySelectorAll<HTMLElement>(FOCUSABLE))'));
  assert.ok(keydown.includes('.filter(element => element.getClientRects().length > 0)'));
  assert.ok(keydown.includes('if (focusable.length === 0)'));
  assert.ok(keydown.includes('node.focus();'));
  assert.ok(keydown.includes('const first = focusable[0];'));
  assert.ok(keydown.includes('const last = focusable[focusable.length - 1];'));
  assert.ok(keydown.includes('const inside = active !== null && node.contains(active);'));
  assert.ok(keydown.includes('event.shiftKey && (!inside || active === first)'));
  assert.ok(keydown.includes('!event.shiftKey && (!inside || active === last)'));
  assert.ok(keydown.includes('last.focus();'));
  assert.ok(keydown.includes('first.focus();'));
  assert.ok(keydown.includes('event.preventDefault();'));
  assert.ok(keydown.includes('event.stopPropagation();'));

  const helper = functionBlock(code, 'function isSubmitEnter', 'function PendingCheckbox');
  assert.ok(helper.includes("event.key === 'Enter'"));
  assert.ok(helper.includes('!event.nativeEvent.isComposing'));
  assert.ok(helper.includes('event.nativeEvent.keyCode !== 229'));
  assert.ok(helper.includes('!event.repeat'));

  const needleAt = code.indexOf('id="find-replace-needle"');
  const needleKeyAt = code.indexOf('onKeyDown', needleAt);
  const needleBlock = code.slice(needleKeyAt, code.indexOf('}}', needleKeyAt) + 2);
  const needlePreventAt = needleBlock.indexOf('event.preventDefault();');
  const needleFindAt = needleBlock.indexOf("submit('find')");
  assert.ok(needlePreventAt >= 0 && needleFindAt > needlePreventAt,
    'Enter in Find what prevents the form submit and runs Find');
  assert.equal(needleBlock.includes("submit('replace')"), false,
    'Enter in Find what never runs Replace All');

  const replacementAt = code.indexOf('id="find-replace-replacement"');
  const replacementKeyAt = code.indexOf('onKeyDown', replacementAt);
  const replacementBlock = code.slice(replacementKeyAt, code.indexOf('}}', replacementKeyAt) + 2);
  const replacementPreventAt = replacementBlock.indexOf('event.preventDefault();');
  const replacementReplaceAt = replacementBlock.indexOf("submit('replace')");
  assert.ok(replacementPreventAt >= 0 && replacementReplaceAt > replacementPreventAt,
    'Enter in Replace with prevents the form submit and runs Replace All');
  assert.equal(replacementBlock.includes("submit('find')"), false);

  assert.ok(code.includes("onSubmit={event => { event.preventDefault(); void submit('replace'); }}"));
  assert.ok(code.includes('if (!isSubmitEnter(event)) return;'));
  assert.equal((code.match(/if \(!isSubmitEnter\(event\)\) return;/g) ?? []).length, 2);
});

test('every used catalog key exists in both locales with matching placeholders and no new key', async () => {
  const dialog = await readModule('components/FindReplaceDialog.tsx');
  const code = stripComments(dialog);
  const used = new Set([...code.matchAll(/'(find_replace\.[^']+)'/g)].map(match => match[1]));
  for (const key of [
    'find_replace.needle_required',
    'find_replace.needle_arrow',
    'find_replace.control_char',
  ]) {
    used.add(key);
  }
  const expected = [
    'find_replace.advanced_options',
    'find_replace.collapse_options',
    'find_replace.done_action',
    'find_replace.expand_options',
    'find_replace.find_action',
    'find_replace.find_options_unavailable',
    'find_replace.find_where',
    'find_replace.find_where.pending',
    'find_replace.find_where_value',
    'find_replace.help.pending',
    'find_replace.help_action',
    'find_replace.list_results',
    'find_replace.list_results.pending',
    'find_replace.match_case_hint',
    'find_replace.needle',
    'find_replace.needle_placeholder',
    'find_replace.not_modelled_hint',
    'find_replace.option.find_whole_words',
    'find_replace.option.half_full_width',
    'find_replace.option.ignore_hidden',
    'find_replace.option.match_case',
    'find_replace.option.match_diacritics',
    'find_replace.option.search_blocks',
    'find_replace.option.search_xrefs',
    'find_replace.option.use_wildcards',
    'find_replace.replace_action',
    'find_replace.replace_one.pending',
    'find_replace.replace_one_action',
    'find_replace.replacement',
    'find_replace.replacement_placeholder',
    'find_replace.search_blocks_hint',
    'find_replace.search_options',
    'find_replace.select_objects',
    'find_replace.submit_failed',
    'find_replace.text_type.block_attribute',
    'find_replace.text_type.dimension_leader',
    'find_replace.text_type.hyperlink',
    'find_replace.text_type.hyperlink_description',
    'find_replace.text_type.single_multiline',
    'find_replace.text_type.table_text',
    'find_replace.text_types',
    'find_replace.title',
    'find_replace.toggle_failed',
    'find_replace.needle_required',
    'find_replace.needle_arrow',
    'find_replace.control_char',
  ].sort();
  assert.deepEqual([...used].sort(), expected, 'the dialog references only existing find_replace keys');

  for (const key of used) {
    for (const [locale, catalog] of [['en', en], ['zh-CN', zh]]) {
      assert.equal(typeof catalog[key], 'string', `${locale} missing ${key}`);
      assert.ok(catalog[key].trim().length > 0, `${locale} empty ${key}`);
      assert.equal(PRODUCT.test(catalog[key]), false, `${locale} ${key}: product name`);
    }
    assert.deepEqual(placeholders(en[key]), placeholders(zh[key]), `${key} placeholders`);
  }
  for (const key of [
    'dialog.options.close',
    'draw.kind.find',
    'draw.kind.findmatch',
    'draw.kind.findinclude',
  ]) {
    assert.equal(typeof en[key], 'string', `en missing ${key}`);
    assert.equal(typeof zh[key], 'string', `zh-CN missing ${key}`);
  }
  const enFind = Object.keys(en).filter(key => key.startsWith('find_replace.')).sort();
  const zhFind = Object.keys(zh).filter(key => key.startsWith('find_replace.')).sort();
  assert.deepEqual(enFind, zhFind, 'both catalogs carry the same find_replace namespace');
  for (const key of enFind) {
    assert.equal(PRODUCT.test(en[key]) || PRODUCT.test(zh[key]), false, `${key}: product name`);
  }
});

test('sources stay free of CJK, product names, dev notes and extra status writes', async () => {
  const files = [
    'components/FindReplaceDialog.tsx',
    'components/find-replace.css',
    'search/find-replace.ts',
  ];
  for (const file of files) {
    const source = await readModule(file);
    assert.equal(CJK.test(source), false, `${file}: hardcoded CJK`);
    const code = stripComments(source);
    assert.equal(PRODUCT.test(code), false, `${file}: product name`);
    assert.equal(DEV_NOTE.test(code), false, `${file}: development note marker`);
  }
  const dialog = stripComments(await readModule('components/FindReplaceDialog.tsx'));
  assert.equal(DIRECT_IO.test(dialog), false);
  assert.equal(STATUS_WRITE.test(dialog), false);
  const css = stripComments(await readModule('components/find-replace.css'));
  assert.equal(/\burl\s*\(/.test(css), false, 'no image or remote asset in the dialog stylesheet');
  assert.equal(/@import/.test(css), false, 'the component stylesheet imports nothing');
});

test('the dialog stylesheet is scoped, ellipsizes long titles, scrolls and keeps >=22px targets', async () => {
  const dialog = stripComments(await readModule('components/FindReplaceDialog.tsx'));
  const css = await readModule('components/find-replace.css');
  const code = stripComments(css);

  // Every selector, including those inside the narrow-window media query.
  for (const selector of selectorsOf(css)) {
    assert.ok(selector.startsWith('.find-replace'), `unscoped selector: ${selector}`);
  }

  const card = declarationsFor(css, '.find-replace');
  assert.equal(card.display, 'flex');
  assert.equal(card['flex-direction'], 'column');
  assert.equal(card.width, 'min(617px, calc(100vw - 32px))');
  assert.equal(card['max-height'], 'calc(100dvh - 32px)');
  assert.ok(code.includes('max-height: calc(100vh - 32px);'), 'vh fallback stays before dvh');
  assert.equal(card['min-height'], '0');
  assert.equal(card.overflow, 'hidden');
  assert.equal(declarationsFor(css, '.find-replace__backdrop').padding, '16px');

  const form = declarationsFor(css, '.find-replace__form');
  assert.equal(form.flex, '1 1 auto');
  assert.equal(form['min-height'], '0');
  assert.equal(form.overflow, 'hidden');
  const body = declarationsFor(css, '.find-replace__body');
  assert.equal(body.flex, '1 1 auto');
  assert.equal(body['min-height'], '0');
  assert.equal(body['overflow-y'], 'auto');
  assert.equal(body['overflow-x'], 'hidden');
  assert.equal(body['overscroll-behavior'], 'contain');

  // Long heading text ellipsizes and keeps the full title attribute.
  assert.ok(dialog.includes('<h2 id="find-replace-title" title={t(\'find_replace.title\')}>'));
  assert.ok(dialog.includes('<span className="find-replace__title">{t(\'find_replace.title\')}</span>'));
  const headTitle = declarationsFor(css, '.find-replace__head h2');
  assert.equal(headTitle['min-width'], '0');
  assert.equal(headTitle['white-space'], 'nowrap');
  assert.equal(headTitle.overflow, 'hidden');
  assert.equal(headTitle['text-overflow'], 'ellipsis');
  const headTitleText = declarationsFor(css, '.find-replace__head h2 .find-replace__title');
  assert.equal(headTitleText['min-width'], '0');
  assert.equal(headTitleText['white-space'], 'nowrap');
  assert.equal(headTitleText.overflow, 'hidden');
  assert.equal(headTitleText['text-overflow'], 'ellipsis');

  // Labels, option rows and error text wrap instead of pushing the card wide.
  assert.equal(declarationsFor(css, '.find-replace__label')['overflow-wrap'], 'anywhere');
  assert.equal(declarationsFor(css, '.find-replace__label')['white-space'], undefined);
  const checkText = declarationsFor(css, '.find-replace__check > span');
  assert.equal(checkText['min-width'], '0');
  assert.equal(checkText['overflow-wrap'], 'anywhere');
  assert.equal(declarationsFor(css, '.find-replace__group legend')['max-width'], '100%');
  assert.equal(declarationsFor(css, '.find-replace__group legend')['overflow-wrap'], 'anywhere');
  assert.equal(declarationsFor(css, '.find-replace__error')['overflow-wrap'], 'anywhere');

  // The action row wraps and the two columns stack on narrow windows.
  assert.equal(declarationsFor(css, '.find-replace__actions')['flex-wrap'], 'wrap');
  const flat = code.replace(/\s+/g, ' ');
  assert.ok(flat.includes(
    '@media (max-width: 520px) { .find-replace__top { grid-template-columns: minmax(0, 1fr); row-gap: 8px; } .find-replace__groups { grid-template-columns: minmax(0, 1fr); }',
  ), 'the narrow window stacks the two columns');

  // Touch targets are at least 22px on every interactive control.
  const touch = [
    ['.find-replace__head .ui-icon-button', 'min-width'],
    ['.find-replace__head .ui-icon-button', 'min-height'],
    ['.find-replace__actions .ui-button', 'min-height'],
    ['.find-replace__expand', 'width'],
    ['.find-replace__expand', 'height'],
    ['.find-replace__expand', 'min-width'],
    ['.find-replace__expand', 'min-height'],
    ['.find-replace__select-objects', 'width'],
    ['.find-replace__select-objects', 'height'],
    ['.find-replace__control', 'height'],
    ['.find-replace__check', 'min-height'],
  ];
  for (const [selector, prop] of touch) {
    const value = px(declarationsFor(css, selector)[prop]);
    assert.ok(value >= 22, `${selector} ${prop} is ${value}px, expected >=22px`);
  }
  assert.equal(declarationsFor(css, '.find-replace__actions .ui-button').width, '82px');
});
