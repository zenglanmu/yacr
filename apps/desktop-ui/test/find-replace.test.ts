// Find and Replace Text dialog contract: the host FIND line builder, the bare
// FIND local selector / Annotate Text ribbon entry, and the modal source.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readCss, readModule } from './helpers.ts';
import {
  DEFAULT_FIND_REPLACE_DRAFT,
  findCommand,
  findOptionsOf,
  findReplaceErrorKey,
  isFindReplaceDialogCommand,
  replaceAllCommand,
} from '../src/search/find-replace.ts';
import { parseCadStatus } from '../src/cad/cad-status.ts';
import { localSelectorFor } from '../src/commands/local-selectors.ts';
import { ANNOTATE_TEXT_PANEL } from '../src/ribbon/panel-items.ts';
import { SHELL_ACTIONS } from '../src/ribbon/actions.ts';
import {
  chromeSurfaceSnapshot,
  closeFindReplace,
  openFindReplace,
  resetChromeSurfaces,
} from '../src/chrome/surfaces.ts';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');

test('the FIND line builder mirrors the host needle/replacement grammar', () => {
  assert.deepEqual({ ...DEFAULT_FIND_REPLACE_DRAFT }, { needle: '', replacement: '' });
  assert.equal(findCommand(''), null);
  assert.equal(findCommand('   '), null);
  assert.equal(findReplaceErrorKey(''), 'find_replace.needle_required');
  assert.equal(findCommand(' alpha '), 'FIND alpha');
  assert.equal(findCommand('hello world'), 'FIND hello world');
  assert.equal(replaceAllCommand('alpha', 'beta'), 'FIND alpha => beta');
  assert.equal(replaceAllCommand(' alpha ', ' beta '), 'FIND alpha => beta');
  // Empty replacement is the documented explicit delete (the arrow stays).
  assert.equal(replaceAllCommand('alpha', ''), 'FIND alpha =>');
  assert.equal(replaceAllCommand('alpha', '  x => y  '), 'FIND alpha => x => y');
  // Needle cannot carry the separator; control characters are refused.
  assert.equal(findReplaceErrorKey('a => b'), 'find_replace.needle_arrow');
  assert.equal(replaceAllCommand('a => b', 'c'), null);
  assert.equal(findReplaceErrorKey('a\nb'), 'find_replace.control_char');
  assert.equal(replaceAllCommand('a', 'b\tc'), null);
  assert.equal(findCommand('alpha'), 'FIND alpha');
});

test('bare FIND opens the dialog locally while FIND <arg> stays a router line', () => {
  assert.equal(isFindReplaceDialogCommand('FIND'), true);
  assert.equal(isFindReplaceDialogCommand(' find '), true);
  assert.equal(isFindReplaceDialogCommand('FIND alpha'), false);
  assert.equal(isFindReplaceDialogCommand('FINDER'), false);
  assert.deepEqual(localSelectorFor('FIND', 'desktop'), { kind: 'findReplace' });
  assert.deepEqual(localSelectorFor('find', 'mobile'), { kind: 'findReplace' });
  assert.equal(localSelectorFor('FIND alpha', 'desktop'), null);
  assert.equal(localSelectorFor('FIND alpha => beta', 'mobile'), null);
});

test('the dialog stacks Find/Replace All over the host FIND command', async () => {
  const dialog = await readModule('components/FindReplaceDialog.tsx');
  assert.ok(dialog.includes('createPortal'));
  assert.ok(dialog.includes('role="dialog"'));
  assert.ok(dialog.includes('aria-modal="true"'));
  assert.ok(dialog.includes("window.addEventListener('keydown', onKeyDown, true)"));
  assert.ok(dialog.includes('id="find-replace-needle"'));
  assert.ok(dialog.includes('id="find-replace-replacement"'));
  assert.ok(dialog.includes('findCommand(draft.needle)'));
  assert.ok(dialog.includes('replaceAllCommand(draft.needle, draft.replacement)'));
  assert.ok(dialog.includes('shell.canCommand(line)'));
  assert.ok(dialog.includes('await shell.submitCommand(line)'));
  assert.ok(dialog.includes("submit('find')"));
  assert.ok(dialog.includes("submit('replace')"));
  assert.ok(dialog.includes('find-replace__actions'));
  assert.equal(/[\u3400-\u4dbf\u4e00-\u9fff\u3000-\u303f\uff00-\uffef]/.test(dialog), false, 'no hardcoded CJK');

  const annotate = ANNOTATE_TEXT_PANEL.items.find(item => item.id === 'FIND');
  assert.ok(annotate, 'Annotate > Text carries the Find entry');
  assert.equal(annotate.action, SHELL_ACTIONS.findReplace);
  assert.equal(annotate.command, undefined, 'the dialog entry is chrome-local, not a bare router token');
  assert.equal(annotate.labelKey, 'draw.kind.find');
  assert.equal(annotate.icon, 'search');
  const surfaces = await readModule('chrome/surfaces.ts');
  assert.ok(surfaces.includes('readonly findReplace: boolean'));
  assert.ok(surfaces.includes('export function openFindReplace()'));
  assert.ok(surfaces.includes('export function closeFindReplace()'));
  const chrome = await readModule('components/ChromeSurfaces.tsx');
  assert.ok(chrome.includes("import { FindReplaceDialog } from './FindReplaceDialog.tsx'"));
  assert.ok(chrome.includes('<FindReplaceDialog onClose={closeFindReplace} />'));
  const panelActions = await readModule('chrome/panel-actions.ts');
  assert.ok(panelActions.includes('findReplace: openFindReplace'));
});

test('the dialog mirrors the AutoCAD 2024 layout and the real FIND switch wiring', async () => {
  const dialog = await readModule('components/FindReplaceDialog.tsx');
  assert.ok(dialog.includes("t('find_replace.title')"));
  assert.ok(dialog.includes("t('find_replace.needle')"));
  assert.ok(dialog.includes("t('find_replace.replacement')"));
  assert.ok(dialog.includes("t('find_replace.find_where')"));
  assert.ok(dialog.includes("t('find_replace.find_where_value')"));
  assert.ok(dialog.includes("t('find_replace.list_results')"));

  // Official Search Options order: Match case, Find whole words only, Use
  // wildcards, Search xrefs, Search blocks, Ignore hidden items, Match
  // diacritics, Match half or full width forms.
  const searchOrder = [
    'find_replace.option.match_case',
    'find_replace.option.find_whole_words',
    'find_replace.option.use_wildcards',
    'find_replace.option.search_xrefs',
    'find_replace.option.search_blocks',
    'find_replace.option.ignore_hidden',
    'find_replace.option.match_diacritics',
    'find_replace.option.half_full_width',
  ];
  const searchPositions = searchOrder.map(key => dialog.indexOf(`'${key}'`));
  assert.equal(searchPositions.every(index => index >= 0), true, 'every Search Options label is referenced');
  assert.deepEqual(searchPositions, [...searchPositions].sort((a, b) => a - b),
    'the eight Search Options keep the official order');

  // Official Text Types order: Block attribute value, Dimension or leader text,
  // Single-line or multiline text, Table text, Hyperlink description, Hyperlink.
  const textOrder = [
    'find_replace.text_type.block_attribute',
    'find_replace.text_type.dimension_leader',
    'find_replace.text_type.single_multiline',
    'find_replace.text_type.table_text',
    'find_replace.text_type.hyperlink_description',
    'find_replace.text_type.hyperlink',
  ];
  const textPositions = textOrder.map(key => dialog.indexOf(`'${key}'`));
  assert.equal(textPositions.every(index => index >= 0), true, 'every Text Types label is referenced');
  assert.deepEqual(textPositions, [...textPositions].sort((a, b) => a - b),
    'the six Text Types keep the official order');

  // Official layout groups: Find what / Replace with on the left, Find where on
  // the right, List results, the action row, then the two option groups.
  for (const className of [
    'find-replace__top',
    'find-replace__fields',
    'find-replace__where',
    'find-replace__results-row',
    'find-replace__actions',
    'find-replace__groups',
  ]) {
    assert.ok(dialog.includes(className), className);
  }
  const layoutOrder = [
    'find-replace__top',
    'find-replace__results-row',
    'find-replace__actions',
    'find-replace__groups',
  ].map(className => dialog.indexOf(className));
  assert.deepEqual([...layoutOrder].sort((a, b) => a - b), layoutOrder,
    'the dialog follows the official vertical order');

  // Official buttons and the local real collapse/expand button.
  for (const key of [
    'find_replace.replace_one_action', 'find_replace.replace_action',
    'find_replace.find_action', 'find_replace.done_action', 'find_replace.help_action',
  ]) {
    assert.ok(dialog.includes(`'${key}'`), key);
  }
  const buttonOrder = [
    'find_replace.replace_one_action', 'find_replace.replace_action',
    'find_replace.find_action', 'find_replace.done_action', 'find_replace.help_action',
  ].map(key => dialog.indexOf(`'${key}'`));
  assert.deepEqual([...buttonOrder].sort((a, b) => a - b), buttonOrder,
    'Replace / Replace All / Find / Done / Help keep the official order');
  assert.ok(dialog.includes('aria-expanded={optionsOpen}'));
  assert.ok(dialog.includes('aria-controls="find-replace-options"'));

  // Real wiring: checked state comes from cad_status.findOptions; the toggles
  // send the real FINDMATCH / FINDINCLUDE commands only when requested differs
  // from the host-reported state, with no local optimistic mirror.
  assert.ok(dialog.includes('findOptionsOf(shell.status)'));
  assert.ok(dialog.includes('checked={matchCase}'));
  assert.ok(dialog.includes('checked={includeBlocks}'));
  assert.ok(dialog.includes("shell.canCommand('FINDMATCH')"));
  assert.ok(dialog.includes("shell.canCommand('FINDINCLUDE')"));
  assert.ok(dialog.includes("shell.submitCommand('FINDMATCH')"));
  assert.ok(dialog.includes("shell.submitCommand('FINDINCLUDE')"));
  assert.ok(dialog.includes('next === findOptions.matchCase'));
  assert.ok(dialog.includes('next === findOptions.includeBlocks'));
  // The unmodelled controls are disabled with an explicit pending hint and no
  // click handler of their own.
  const pendingStart = dialog.indexOf('function PendingCheckbox');
  const pendingEnd = dialog.indexOf('export interface FindReplaceDialogProps');
  assert.ok(pendingStart >= 0 && pendingEnd > pendingStart, 'the pending checkbox component exists');
  const pending = dialog.slice(pendingStart, pendingEnd);
  assert.ok(pending.includes('disabled'));
  assert.equal(pending.includes('onClick'), false, 'a pending checkbox has no click handler');
  assert.equal(pending.includes('onChange'), false, 'a pending checkbox has no change handler');
  assert.ok(pending.includes('t(hintKey)'));
  assert.ok(dialog.includes("t('find_replace.list_results.pending')"));
  assert.ok(dialog.includes("t('find_replace.replace_one.pending')"));
  assert.ok(dialog.includes("t('find_replace.help.pending')"));
  assert.ok(dialog.includes("t('find_replace.find_where.pending')"));
  // Unmodelled rows are disabled without a visible "unavailable" tag or a
  // pending paragraph; the short title alone explains them.
  assert.equal(dialog.includes('find-replace__mode-pending'), false);
  assert.equal(dialog.includes("t('find_replace.pending')"), false);
  assert.equal(dialog.includes('find_replace__note'), false);
  // No command-line preview box and no development wording.
  assert.equal(dialog.includes('find-replace__preview'), false);
  assert.equal(dialog.includes('find_replace.preview'), false);
  assert.equal(/autocad|2024/i.test(dialog), false, 'no product name in the dialog');
  assert.equal(/[\u3400-\u4dbf\u4e00-\u9fff\u3000-\u303f\uff00-\uffef]/.test(dialog), false, 'no hardcoded CJK');
});

test('parseCadStatus validates the optional findOptions block strictly', () => {
  const base = {
    documentLabel: null, entityCount: null, loading: false, importProgress: null,
    error: null, canOpen: true, canNew: true, gridEnabled: true, snapGridEnabled: false,
    snapSpacing: 10, orthoEnabled: false, iblEnabled: false, canSave: false, canPlot: false,
    canFit: false, backend: null, adapter: null, camera: null, importCount: 0,
    frameCount: 0, cursorWorld: null,
    selection: { count: 0, empty: true, rows: [], mixedKeys: [] },
  };
  // Absent (older host or no document) still parses unchanged.
  assert.equal(parseCadStatus(base), base);
  const good = { ...base, findOptions: { matchCase: false, includeBlocks: true } };
  assert.equal(parseCadStatus(good), good);
  assert.deepEqual(parseCadStatus(good).findOptions, { matchCase: false, includeBlocks: true });
  const matched = { ...base, findOptions: { matchCase: true, includeBlocks: false } };
  assert.deepEqual(parseCadStatus(matched).findOptions, { matchCase: true, includeBlocks: false });
  for (const findOptions of [
    null, [], 'on', 1, {},
    { matchCase: true }, { includeBlocks: true },
    { matchCase: 'true', includeBlocks: true },
    { matchCase: true, includeBlocks: 1 },
  ]) {
    assert.throws(() => parseCadStatus({ ...base, findOptions }), /CAD_STATUS_INVALID/,
      `findOptions ${JSON.stringify(findOptions)}`);
  }
});

test('findOptionsOf tolerates absence and malformed blocks', () => {
  for (const status of [
    null, undefined, {}, { findOptions: undefined }, { findOptions: null },
    { findOptions: [] }, { findOptions: 'on' },
    { findOptions: { matchCase: 1, includeBlocks: true } },
    { findOptions: { matchCase: true } },
    { findOptions: { matchCase: true, includeBlocks: 'yes' } },
  ]) {
    assert.equal(findOptionsOf(status), null, JSON.stringify(status));
  }
  assert.deepEqual(findOptionsOf({ findOptions: { matchCase: true, includeBlocks: false } }),
    { matchCase: true, includeBlocks: false });
  assert.deepEqual(findOptionsOf({ findOptions: { matchCase: false, includeBlocks: true } }),
    { matchCase: false, includeBlocks: true });
});

test('the surfaces store opens and closes the Find dialog idempotently', () => {
  resetChromeSurfaces();
  assert.equal(chromeSurfaceSnapshot().findReplace, false);
  closeFindReplace();
  openFindReplace();
  assert.equal(chromeSurfaceSnapshot().findReplace, true);
  // Opening another float resets it (one chrome surface at a time).
  resetChromeSurfaces();
  assert.equal(chromeSurfaceSnapshot().findReplace, false);
  closeFindReplace();
  assert.equal(chromeSurfaceSnapshot().findReplace, false);
});

test('all Find dialog copy is in both catalogs and the CSS uses shared tokens', async () => {
  const keys = [
    'find_replace.hint', 'find_replace.needle', 'find_replace.replacement',
    'find_replace.needle_placeholder', 'find_replace.replacement_placeholder',
    'find_replace.find_action', 'find_replace.replace_action', 'find_replace.preview',
    'find_replace.preview_empty', 'find_replace.preview_find', 'find_replace.preview_replace',
    'find_replace.needle_required', 'find_replace.needle_arrow',
    'find_replace.control_char', 'find_replace.submit_failed',
    'find_replace.title', 'find_replace.find_where', 'find_replace.find_where_value',
    'find_replace.select_objects', 'find_replace.list_results',
    'find_replace.replace_one_action', 'find_replace.done_action', 'find_replace.help_action',
    'find_replace.search_options', 'find_replace.text_types',
    'find_replace.advanced_options', 'find_replace.expand_options', 'find_replace.collapse_options',
    'find_replace.pending', 'find_replace.not_modelled_hint',
    'find_replace.find_options_unavailable', 'find_replace.match_case_hint',
    'find_replace.search_blocks_hint', 'find_replace.toggle_failed',
    'find_replace.option.match_case', 'find_replace.option.find_whole_words',
    'find_replace.option.use_wildcards', 'find_replace.option.search_xrefs',
    'find_replace.option.search_blocks', 'find_replace.option.ignore_hidden',
    'find_replace.option.match_diacritics', 'find_replace.option.half_full_width',
    'find_replace.text_type.block_attribute', 'find_replace.text_type.dimension_leader',
    'find_replace.text_type.single_multiline', 'find_replace.text_type.table_text',
    'find_replace.text_type.hyperlink_description', 'find_replace.text_type.hyperlink',
    'find_replace.find_where.pending', 'find_replace.list_results.pending',
    'find_replace.replace_one.pending', 'find_replace.help.pending',
    'find_replace.search_options.pending', 'find_replace.text_types.pending',
  ];
  for (const key of keys) {
    assert.equal(typeof zh[key], 'string', `zh-CN ${key}`);
    assert.equal(typeof en[key], 'string', `en ${key}`);
    assert.ok(zh[key].trim() && en[key].trim(), key);
  }
  // The official 2024 labels are copied verbatim from the dialog screenshot.
  assert.equal(en['find_replace.title'], 'Find and Replace');
  assert.equal(en['find_replace.needle'], 'Find what:');
  assert.equal(en['find_replace.replacement'], 'Replace with:');
  assert.equal(en['find_replace.find_where'], 'Find where:');
  assert.equal(en['find_replace.find_where_value'], 'Entire drawing');
  assert.equal(en['find_replace.list_results'], 'List results');
  assert.equal(en['find_replace.replace_one_action'], 'Replace');
  assert.equal(en['find_replace.replace_action'], 'Replace All');
  assert.equal(en['find_replace.find_action'], 'Find');
  assert.equal(en['find_replace.done_action'], 'Done');
  assert.equal(en['find_replace.help_action'], 'Help');
  assert.equal(en['find_replace.search_options'], 'Search Options');
  assert.equal(en['find_replace.text_types'], 'Text Types');
  const css = `${await readCss()}\n${await readModule('components/find-replace.css')}`;
  assert.match(css, /\.find-replace\s*\{[^}]*background:\s*var\(--chrome-2\)/);
  assert.match(css, /\.find-replace__control\s*\{[^}]*background:\s*var\(--field\)/);
  assert.match(css, /\.find-replace__error\s*\{[^}]*color:\s*var\(--danger\)/);
});

test('the Find and Replace copy carries no development wording or long notes', () => {
  const DEV = /not modelled|not modeled|this build|reference implementation|\bhost\b|pending|本构建|未建模|参考实现|宿主|尚未/i;
  for (const [locale, catalog] of [['en', en], ['zh-CN', zh]]) {
    for (const [key, value] of Object.entries(catalog)) {
      if (!key.startsWith('find_replace.')) continue;
      assert.equal(DEV.test(value), false, `${locale} ${key}: ${value}`);
      assert.ok(value.length <= 100, `${locale} ${key} is too long: ${value}`);
    }
  }
  assert.equal(en['find_replace.hint'], 'Searches TEXT and MTEXT in model and layout space.');
  assert.equal(zh['find_replace.hint'], '在模型空间和布局空间中查找 TEXT 与 MTEXT。');
});
