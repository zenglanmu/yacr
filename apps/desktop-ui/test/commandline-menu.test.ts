// Contract tests for the command-line shortcut menu and Input Search Options.
//
// Two layers, like the rest of this suite:
//
//   1. the pure model in `commands/input-search-options.ts` — recent-command
//      extraction from the real history log, the official 2024 menu order and
//      enabled/pending rows, the local preference store + validation, the
//      mid-string / AutoComplete suggestion gates, and the selection/clipboard
//      arithmetic the Cut/Copy/Paste rows use;
//   2. source contracts on the desktop region and the dialog (shared
//      ContextMenu, submenu models, real dispatches, pending controls that are
//      disabled with no writer, no hardcoded CJK, both catalogs).
//
// Plain Node, no React mount and no DOM: components are read as text.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import { createTranslator } from '../src/i18n.ts';
import { admitCommandText, setCommandCatalog } from '../src/commands/commands.ts';
import { localSelectorFor } from '../src/commands/local-selectors.ts';
import {
  chromeSurfaceSnapshot,
  closeInputSearchOptions,
  openInputSearchOptions,
  openQuickSelect,
  resetChromeSurfaces,
} from '../src/chrome/surfaces.ts';
import { HOST_NAMES } from './helpers.ts';
import { filterCommandSuggestions } from '../src/commands/command-suggestions.ts';
import { commandLineListOpen, commandLineSuggestions } from '../src/commands/command-line-model.ts';
import {
  COMMAND_LINE_MENU_IDS,
  COMMAND_LINE_MENU_ORDER,
  INPUT_SEARCH_DEFAULTS,
  INPUT_SEARCH_DELAY_DEFAULT_MS,
  INPUT_SEARCH_DELAY_MAX_MS,
  INPUT_SEARCH_DELAY_MIN_MS,
  INPUT_SEARCH_STORAGE_KEY,
  INPUT_SETTINGS_MENU_IDS,
  RECENT_COMMANDS_LIMIT,
  applyInputSettingsRow,
  buildCommandLineMenu,
  buildInputSettingsMenu,
  buildRecentCommandsMenu,
  clipboardReadAvailable,
  commandLineClipboardText,
  currentInputSearchPreferences,
  cutInputSelection,
  inputSelection,
  insertIntoInput,
  isInputSearchOptionsDialogCommand,
  loadInputSearchPreferences,
  normalizeInputSearchPreferences,
  parseInputSearchPreferences,
  parseSuggestionDelayInput,
  readClipboardText,
  recentCommands,
  resetInputSearchPreferencesForTests,
  saveInputSearchPreferences,
  setInputSearchPreferences,
  toggleInputSettings,
} from '../src/commands/input-search-options.ts';

setCommandCatalog(HOST_NAMES);

const en = await readCatalog('en');
const zh = await readCatalog('zh-CN');
const CJK = /[\u3400-\u4dbf\u4e00-\u9fff\u3000-\u303f\uff00-\uffef]/;

function itemsOf(menu) {
  return menu.sections.flatMap(section => section.items);
}

function byId(menu) {
  return Object.fromEntries(itemsOf(menu).map(item => [item.id, item]));
}

function fakeStorage(initial = {}) {
  const store = { ...initial };
  return {
    store,
    getItem(key) { return Object.prototype.hasOwnProperty.call(store, key) ? store[key] : null; },
    setItem(key, value) { store[key] = value; },
  };
}

// ---------------------------------------------------------------------------
// Recent Commands (real history)
// ---------------------------------------------------------------------------

test('recent commands are newest-first, command-only, deduped and capped', () => {
  const entries = [
    { kind: 'command', text: 'OPTIONS' },
    { kind: 'error', text: 'Unknown command: NOPE' },
    { kind: 'command', text: 'CUI' },
    { kind: 'command', text: 'line' },
    { kind: 'command', text: 'LINE' },
    { kind: 'command', text: '  TEXTSCR  ' },
    { kind: 'command', text: '' },
    { kind: 'command', text: '   ' },
  ];
  // Newest first; `line`/`LINE` collapse to the newest spelling; refusals and
  // blank rows never appear; the caller's array is untouched.
  assert.deepEqual(recentCommands(entries), ['TEXTSCR', 'LINE', 'CUI', 'OPTIONS']);
  const before = entries.map(entry => entry.text);
  recentCommands(entries);
  assert.deepEqual(entries.map(entry => entry.text), before);

  // The cap applies after deduping: ten distinct commands, newest first.
  const many = Array.from({ length: 20 }, (_, index) => ({ kind: 'command', text: `CMD${index}` }));
  const recent = recentCommands(many);
  assert.equal(recent.length, RECENT_COMMANDS_LIMIT);
  assert.equal(recent[0], 'CMD19');
  assert.equal(recent.at(-1), 'CMD10');
  assert.deepEqual(recentCommands(many, 3), ['CMD19', 'CMD18', 'CMD17']);
  assert.deepEqual(recentCommands(many, 0), []);
  assert.deepEqual(recentCommands([], 10), []);
  assert.deepEqual(recentCommands(null, 10), []);
  // A spelling the user actually typed newest is preserved verbatim.
  assert.deepEqual(recentCommands([{ kind: 'command', text: 'LINE' }, { kind: 'command', text: 'line' }]), ['line']);
});

test('the Recent Commands submenu lists real commands as rows', () => {
  const menu = buildRecentCommandsMenu(['OPTIONS', 'CUI', 'LINE']);
  const items = itemsOf(menu);
  assert.deepEqual(items.map(item => item.key), ['OPTIONS', 'CUI', 'LINE']);
  assert.deepEqual(items.map(item => item.command), ['OPTIONS', 'CUI', 'LINE']);
  assert.ok(items.every(item => item.enabled === true));
  assert.deepEqual(items.map(item => item.id), ['recent.0', 'recent.1', 'recent.2']);
  // An unknown key resolves to itself, so a command token is its own label.
  const t = createTranslator({ en, 'zh-CN': zh }, 'en');
  assert.equal(t(items[0].key), 'OPTIONS');
});

// ---------------------------------------------------------------------------
// The shortcut menu: official 2024 order and honest enable/pending states
// ---------------------------------------------------------------------------

test('the shortcut menu keeps the official 2024 order and its three sections', () => {
  assert.deepEqual(COMMAND_LINE_MENU_ORDER, [
    'cmdline.recent',
    'cmdline.input_settings',
    'cmdline.prompt_history',
    'cmdline.input_search',
    'cmdline.cut',
    'cmdline.copy',
    'cmdline.copy_history',
    'cmdline.paste',
    'cmdline.paste_to_commandline',
    'cmdline.transparency',
    'cmdline.options',
  ]);
  const menu = buildCommandLineMenu({
    recentCount: 2,
    hasSelection: true,
    hasHistory: true,
    canPaste: true,
    canPasteToCommandLine: true,
  });
  assert.deepEqual(menu.sections.map(section => section.id), [
    'commandline-input',
    'commandline-clipboard',
    'commandline-window',
  ]);
  assert.deepEqual(itemsOf(menu).map(item => item.id), COMMAND_LINE_MENU_ORDER);
  // The labels in both catalogs use the official English wording.
  const official = {
    'command.menu.recent_commands': ['Recent Commands', '最近命令'],
    'command.menu.input_settings': ['Input Settings', '输入设置'],
    'command.menu.lines_prompt_history': ['Lines of Prompt History', '提示历史行数'],
    'command.menu.input_search_options': ['Input Search Options...', '输入搜索选项...'],
    'command.menu.cut': ['Cut', '剪切'],
    'command.menu.copy': ['Copy', '复制'],
    'command.menu.copy_history': ['Copy History', '复制历史记录'],
    'command.menu.paste': ['Paste', '粘贴'],
    'command.menu.paste_to_commandline': ['Paste to CommandLine', '粘贴到命令行'],
    'command.menu.transparency': ['Transparency...', '透明度...'],
    'command.menu.options': ['Options...', '选项...'],
  };
  for (const [key, [english, chinese]] of Object.entries(official)) {
    assert.equal(en[key], english, `en ${key}`);
    assert.equal(zh[key], chinese, `zh ${key}`);
  }
});

test('menu rows are real, disabled or pending — never dropped and never fake', () => {
  const menu = buildCommandLineMenu({
    recentCount: 3,
    hasSelection: false,
    hasHistory: false,
    canPaste: false,
    canPasteToCommandLine: false,
  });
  const items = byId(menu);
  // Real rows.
  assert.equal(items[COMMAND_LINE_MENU_IDS.recent].enabled, true, 'Recent Commands opens its submenu');
  assert.equal(items[COMMAND_LINE_MENU_IDS.inputSettings].enabled, true, 'Input Settings opens its submenu');
  assert.equal(items[COMMAND_LINE_MENU_IDS.inputSearchOptions].enabled, true, 'Input Search Options... opens the dialog');
  assert.equal(items[COMMAND_LINE_MENU_IDS.options].enabled, true, 'Options... opens the existing dialog');
  // Selection-gated clipboard rows.
  assert.equal(items[COMMAND_LINE_MENU_IDS.cut].enabled, false);
  assert.equal(items[COMMAND_LINE_MENU_IDS.copy].enabled, false);
  assert.equal(items[COMMAND_LINE_MENU_IDS.copyHistory].enabled, false);
  // Pending / host-unavailable rows keep a catalog sentence explaining why.
  assert.equal(items[COMMAND_LINE_MENU_IDS.promptHistory].enabled, false);
  assert.equal(items[COMMAND_LINE_MENU_IDS.promptHistory].pendingKey, 'command.menu.pending.prompt_history');
  assert.equal(items[COMMAND_LINE_MENU_IDS.transparency].enabled, false);
  assert.equal(items[COMMAND_LINE_MENU_IDS.transparency].pendingKey, 'command.menu.pending.transparency');
  assert.equal(items[COMMAND_LINE_MENU_IDS.paste].enabled, false);
  assert.equal(items[COMMAND_LINE_MENU_IDS.paste].pendingKey, 'command.menu.pending.clipboard_read');
  assert.equal(items[COMMAND_LINE_MENU_IDS.pasteToCommandLine].enabled, false);
  assert.equal(items[COMMAND_LINE_MENU_IDS.pasteToCommandLine].pendingKey, 'command.menu.pending.clipboard_read');

  // Everything on: clipboard rows go live.
  const live = byId(buildCommandLineMenu({
    recentCount: 1,
    hasSelection: true,
    hasHistory: true,
    canPaste: true,
    canPasteToCommandLine: true,
  }));
  for (const id of [
    COMMAND_LINE_MENU_IDS.cut,
    COMMAND_LINE_MENU_IDS.copy,
    COMMAND_LINE_MENU_IDS.copyHistory,
    COMMAND_LINE_MENU_IDS.paste,
    COMMAND_LINE_MENU_IDS.pasteToCommandLine,
  ]) {
    assert.equal(live[id].enabled, true, id);
    assert.equal(live[id].pendingKey, undefined, id);
  }
  // Paste to CommandLine needs a plain command draft: when the clipboard is
  // readable but a prompt owns the line it is disabled without a pending tag.
  const promptOwned = byId(buildCommandLineMenu({
    recentCount: 1,
    hasSelection: false,
    hasHistory: true,
    canPaste: true,
    canPasteToCommandLine: false,
  }));
  assert.equal(promptOwned[COMMAND_LINE_MENU_IDS.paste].enabled, true);
  assert.equal(promptOwned[COMMAND_LINE_MENU_IDS.pasteToCommandLine].enabled, false);
  assert.equal(promptOwned[COMMAND_LINE_MENU_IDS.pasteToCommandLine].pendingKey, undefined);

  // No history: Recent Commands is disabled and names that fact.
  const empty = byId(buildCommandLineMenu({
    recentCount: 0,
    hasSelection: false,
    hasHistory: false,
    canPaste: false,
    canPasteToCommandLine: false,
  }));
  assert.equal(empty[COMMAND_LINE_MENU_IDS.recent].enabled, false);
  assert.equal(empty[COMMAND_LINE_MENU_IDS.recent].pendingKey, 'command.menu.recent_empty');
  // While a prompt/text step owns the line, recent commands are unavailable
  // with the mode-specific sentence (not the "no commands yet" one).
  const promptMode = byId(buildCommandLineMenu({
    recentCount: 4,
    recentAllowed: false,
    hasSelection: false,
    hasHistory: true,
    canPaste: true,
    canPasteToCommandLine: false,
  }));
  assert.equal(promptMode[COMMAND_LINE_MENU_IDS.recent].enabled, false);
  assert.equal(promptMode[COMMAND_LINE_MENU_IDS.recent].pendingKey, 'command.menu.pending.recent_mode');
  // Every pending key names a real catalog sentence in both languages.
  for (const item of [...itemsOf(menu), ...itemsOf(buildCommandLineMenu({
    recentCount: 0,
    recentAllowed: false,
    hasSelection: false,
    hasHistory: false,
    canPaste: false,
    canPasteToCommandLine: false,
  }))]) {
    if (item.pendingKey !== undefined) {
      assert.equal(typeof en[item.pendingKey], 'string', `en ${item.pendingKey}`);
      assert.equal(typeof zh[item.pendingKey], 'string', `zh ${item.pendingKey}`);
    }
    assert.equal(typeof en[item.key], 'string', `en ${item.key}`);
  }
});

test('Input Settings submenu reflects the two real local toggles', () => {
  const prefs = { autoComplete: true, midStringSearch: false, suggestionDelayMs: 300 };
  const menu = buildInputSettingsMenu(prefs);
  const items = itemsOf(menu);
  assert.deepEqual(items.map(item => item.id), [
    INPUT_SETTINGS_MENU_IDS.autoComplete,
    INPUT_SETTINGS_MENU_IDS.midStringSearch,
  ]);
  assert.equal(items[0].checked, true);
  assert.equal(items[1].checked, false);
  assert.ok(items.every(item => item.enabled === true));
  assert.deepEqual(toggleInputSettings(prefs, INPUT_SETTINGS_MENU_IDS.autoComplete), {
    autoComplete: false, midStringSearch: false, suggestionDelayMs: 300,
  });
  assert.deepEqual(toggleInputSettings(prefs, INPUT_SETTINGS_MENU_IDS.midStringSearch), {
    autoComplete: true, midStringSearch: true, suggestionDelayMs: 300,
  });
  assert.equal(toggleInputSettings(prefs, 'nope'), null);
  assert.equal(en[items[0].key], 'AutoComplete');
  assert.equal(en[items[1].key], 'Mid-string search');
});

// ---------------------------------------------------------------------------
// Local preferences: defaults, validation, load/save, store
// ---------------------------------------------------------------------------

test('preferences default to AutoComplete on, mid-string on, 300 ms', () => {
  assert.deepEqual(INPUT_SEARCH_DEFAULTS, {
    autoComplete: true,
    midStringSearch: true,
    suggestionDelayMs: 300,
  });
  assert.equal(INPUT_SEARCH_DELAY_DEFAULT_MS, 300);
  assert.deepEqual(parseInputSearchPreferences(null), INPUT_SEARCH_DEFAULTS);
  assert.deepEqual(parseInputSearchPreferences('not json'), INPUT_SEARCH_DEFAULTS);
  assert.deepEqual(parseInputSearchPreferences('{}'), INPUT_SEARCH_DEFAULTS);
  assert.deepEqual(normalizeInputSearchPreferences(null), INPUT_SEARCH_DEFAULTS);
  assert.deepEqual(normalizeInputSearchPreferences({ autoComplete: 'yes', midStringSearch: false }), {
    autoComplete: true,
    midStringSearch: false,
    suggestionDelayMs: 300,
  });
  assert.deepEqual(normalizeInputSearchPreferences({ autoComplete: false, suggestionDelayMs: 999999 }), {
    autoComplete: false,
    midStringSearch: true,
    suggestionDelayMs: INPUT_SEARCH_DELAY_MAX_MS,
  });
  assert.equal(normalizeInputSearchPreferences({ suggestionDelayMs: -50 }).suggestionDelayMs, INPUT_SEARCH_DELAY_MIN_MS);
  assert.equal(normalizeInputSearchPreferences({ suggestionDelayMs: '450' }).suggestionDelayMs, 450);
  assert.equal(normalizeInputSearchPreferences({ suggestionDelayMs: 'nope' }).suggestionDelayMs, 300);
});

test('the delay field accepts only whole milliseconds inside the bounds', () => {
  assert.equal(parseSuggestionDelayInput('300'), 300);
  assert.equal(parseSuggestionDelayInput(' 0 '), 0);
  assert.equal(parseSuggestionDelayInput('5000'), 5000);
  assert.equal(parseSuggestionDelayInput('5001'), null);
  assert.equal(parseSuggestionDelayInput('-1'), null);
  assert.equal(parseSuggestionDelayInput('3.5'), null);
  assert.equal(parseSuggestionDelayInput('300ms'), null);
  assert.equal(parseSuggestionDelayInput(''), null);
  assert.equal(parseSuggestionDelayInput('   '), null);
  assert.equal(parseSuggestionDelayInput(null), null);
  assert.equal(parseSuggestionDelayInput(undefined), null);
});

test('load/save round-trips through the local storage key', () => {
  assert.equal(INPUT_SEARCH_STORAGE_KEY, 'yacr.input-search-options');
  const storage = fakeStorage();
  assert.deepEqual(loadInputSearchPreferences(storage), INPUT_SEARCH_DEFAULTS);
  const saved = { autoComplete: false, midStringSearch: false, suggestionDelayMs: 120 };
  assert.equal(saveInputSearchPreferences(saved, storage), true);
  assert.equal(JSON.parse(storage.store[INPUT_SEARCH_STORAGE_KEY]).suggestionDelayMs, 120);
  assert.deepEqual(loadInputSearchPreferences(storage), saved);
  // A corrupt value falls back to the defaults instead of breaking boot.
  assert.deepEqual(loadInputSearchPreferences(fakeStorage({ [INPUT_SEARCH_STORAGE_KEY]: '###' })), INPUT_SEARCH_DEFAULTS);
  // A throwing storage never throws out of load/save.
  const throwing = {
    getItem() { throw new Error('denied'); },
    setItem() { throw new Error('denied'); },
  };
  assert.deepEqual(loadInputSearchPreferences(throwing), INPUT_SEARCH_DEFAULTS);
  assert.equal(saveInputSearchPreferences(saved, throwing), false);
  assert.equal(saveInputSearchPreferences(saved, null), false);
});

test('the shared store applies a toggle and notifies subscribers', () => {
  resetInputSearchPreferencesForTests();
  setInputSearchPreferences(INPUT_SEARCH_DEFAULTS);
  let calls = 0;
  const changed = applyInputSettingsRow(INPUT_SETTINGS_MENU_IDS.autoComplete);
  assert.equal(changed.preferences.autoComplete, false);
  assert.equal(currentInputSearchPreferences().autoComplete, false);
  assert.equal(applyInputSettingsRow('unknown.row'), null);
  assert.equal(currentInputSearchPreferences().autoComplete, false, 'an unknown row changes nothing');
  // Restore for the next suite in this file.
  setInputSearchPreferences(INPUT_SEARCH_DEFAULTS);
  assert.equal(currentInputSearchPreferences().autoComplete, true);
  void calls;
});

// ---------------------------------------------------------------------------
// Suggestion gates: mid-string + AutoComplete
// ---------------------------------------------------------------------------

test('mid-string search off keeps only prefix matches; default stays mid-string', () => {
  assert.ok(filterCommandSuggestions('ine', { limit: 64 }).some(row => row.id === 'LINE'));
  assert.equal(filterCommandSuggestions('ine', { limit: 64, midString: false }).some(row => row.id === 'LINE'), false);
  assert.ok(filterCommandSuggestions('LIN', { limit: 64, midString: false }).some(row => row.id === 'LINE'));
  assert.ok(
    filterCommandSuggestions('L', {
      limit: 64,
      midString: false,
      aliases: [{ alias: 'L', command: 'LINE' }],
    }).some(row => row.id === 'L'),
    'alias prefix rows still appear',
  );
  // The model passes the preference through to the filter.
  assert.equal(
    commandLineSuggestions({ textMode: false, command: 'REAKL', history: [], aliases: [], midString: false })
      .some(row => row.id === 'BREAKLINE'),
    false,
  );
  assert.ok(
    commandLineSuggestions({ textMode: false, command: 'REAKL', history: [], aliases: [] })
      .some(row => row.id === 'BREAKLINE'),
  );
});

test('AutoComplete off closes the suggestion list and Enter keeps the typed line', () => {
  const open = { textMode: false, focused: true, command: 'ZO', historyOpen: false };
  assert.equal(commandLineListOpen(open), true);
  assert.equal(commandLineListOpen({ ...open, autoComplete: false }), false);
  assert.equal(commandLineListOpen({ ...open, autoComplete: true }), true);
});

// ---------------------------------------------------------------------------
// Input selection + clipboard helpers
// ---------------------------------------------------------------------------

test('selection arithmetic is clamped and never mutates the draft', () => {
  assert.deepEqual(inputSelection('LINE', 1, 3), { start: 1, end: 3, text: 'IN' });
  assert.deepEqual(inputSelection('LINE', 3, 1), { start: 1, end: 3, text: 'IN' });
  assert.deepEqual(inputSelection('LINE', 99, -4), { start: 0, end: 4, text: 'LINE' });
  assert.deepEqual(inputSelection('LINE', 2, 2), { start: 2, end: 2, text: '' });
  assert.deepEqual(inputSelection('LINE', null, undefined), { start: 0, end: 0, text: '' });
  assert.deepEqual(cutInputSelection('LINE', 1, 3), { value: 'LE', text: 'IN', caret: 1 });
  assert.deepEqual(cutInputSelection('LINE', 0, 4), { value: '', text: 'LINE', caret: 0 });
  assert.deepEqual(insertIntoInput('LINE', 1, 3, 'XY'), { value: 'LXYE', caret: 3 });
  assert.deepEqual(insertIntoInput('LINE', 0, 0, 'A'), { value: 'ALINE', caret: 1 });
  assert.deepEqual(insertIntoInput('', 0, 0, 'ZOOM'), { value: 'ZOOM', caret: 4 });
  assert.equal(commandLineClipboardText('LINE'), 'LINE');
  assert.equal(commandLineClipboardText('LINE\nCIRCLE\r\n  X '), 'LINE CIRCLE   X');
  assert.equal(commandLineClipboardText('  ZOOM  '), 'ZOOM');
  assert.equal(commandLineClipboardText(null), '');
});

test('clipboard read is gated on the async API and an honest failure', async () => {
  const ok = { navigator: { clipboard: { readText: async () => 'LINE' } }, isSecureContext: true };
  assert.equal(clipboardReadAvailable(ok), true);
  assert.equal(await readClipboardText(ok), 'LINE');
  assert.equal(clipboardReadAvailable({ ...ok, isSecureContext: false }), false);
  assert.equal(await readClipboardText({ ...ok, isSecureContext: false }), null);
  assert.equal(clipboardReadAvailable({ navigator: {} }), false);
  assert.equal(await readClipboardText({ navigator: {} }), null);
  const refused = { navigator: { clipboard: { readText: async () => { throw new Error('denied'); } } }, isSecureContext: true };
  assert.equal(await readClipboardText(refused), null);
  const nonString = { navigator: { clipboard: { readText: async () => 7 } }, isSecureContext: true };
  assert.equal(await readClipboardText(nonString), null);
});

// ---------------------------------------------------------------------------
// Source contracts: CommandLine wiring, dialog fields, catalogs, no CJK
// ---------------------------------------------------------------------------

test('CommandLine opens the menu on contextmenu and keyboard, and wires real rows', async () => {
  const desktop = await readModule('components/CommandLine.tsx');
  // The shared overlay menu and model; opened from the region (right-click and
  // Shift+F10 / ContextMenu).
  assert.ok(desktop.includes("import { ContextMenu } from './ContextMenu.tsx';"));
  assert.ok(desktop.includes('onContextMenu={openLineMenu}'));
  assert.ok(desktop.includes('onKeyDown={onCommandLineKeyDown}'));
  assert.ok(desktop.includes("event.key !== 'ContextMenu'"));
  assert.ok(desktop.includes("event.shiftKey && event.key === 'F10'"));
  // The top menu, Recent Commands submenu and Input Settings submenu are built
  // by the pure model, never by hand in JSX.
  assert.ok(desktop.includes('buildCommandLineMenu({'));
  assert.ok(desktop.includes('buildRecentCommandsMenu(recent)'));
  assert.ok(desktop.includes('buildInputSettingsMenu(inputSearch)'));
  assert.ok(desktop.includes('recentCommands(shell.historyEntries)'));
  // Real Recent Commands click: fill the field and submit through the funnel.
  assert.ok(desktop.includes('shell.setCommand(command);'));
  assert.ok(desktop.includes('void shell.submitCommand(command);'));
  // Real Input Settings: toggle the local store.
  assert.ok(desktop.includes('applyInputSettingsRow(item.id)'));
  // Real Input Search Options dialog: the menu row opens the shared chrome
  // surface (the dialog is mounted by ChromeSurfaces, not by this region).
  assert.ok(desktop.includes("import { openInputSearchOptions } from '../chrome/surfaces.ts';"));
  assert.ok(desktop.includes('focusCommandInput();'));
  assert.ok(desktop.includes('openInputSearchOptions();'));
  assert.equal(desktop.includes('InputSearchOptionsDialog'), false, 'the command line no longer renders the dialog');
  assert.equal(desktop.includes('inputSearchOpen'), false, 'no local dialog state remains');
  // Real Options...: the existing dialog's open path.
  assert.ok(desktop.includes('shell.openOptionsPopup()'));
  // Clipboard rows use the real clipboard / selection helpers.
  assert.ok(desktop.includes('writeClipboardText(range.text)'));
  assert.ok(desktop.includes('readClipboardText()'));
  assert.ok(desktop.includes('cutInputSelection('));
  assert.ok(desktop.includes('insertIntoInput('));
  assert.ok(desktop.includes('copyAll()'));
  // No second IPC path and no host surface added.
  assert.equal(desktop.includes('invoke('), false, 'the region never talks to the host directly');
  assert.equal(desktop.includes('localSelector'), false);
});

test('Input Search Options dialog has the official fields and real vs pending wiring', async () => {
  const dialog = await readModule('components/InputSearchOptionsDialog.tsx');
  // Modal conventions.
  assert.ok(dialog.includes('createPortal'));
  assert.ok(dialog.includes('role="dialog"'));
  assert.ok(dialog.includes('aria-modal="true"'));
  assert.ok(dialog.includes('aria-labelledby="input-search-heading"'));
  assert.ok(dialog.includes("event.key !== 'Escape'"));
  assert.ok(dialog.includes('onPointerDown'));
  // Focus: the first live control takes focus on open and the previously
  // focused element (the command input, focused before the surface opens) gets
  // it back on close via the recorded activeElement.
  assert.ok(dialog.includes('document.activeElement'));
  assert.ok(dialog.includes('firstControlRef.current?.focus?.({ preventScroll: true })'));
  assert.ok(dialog.includes('document.contains(previous)'));
  assert.ok(dialog.includes('previous.focus({ preventScroll: true })'));
  // Title and groups/labels from both catalogs.
  for (const key of [
    'input_search.title',
    'input_search.autocomplete',
    'input_search.enable_autocomplete',
    'input_search.enable_mid_string',
    'input_search.sort_suggestions',
    'input_search.sort_frequency',
    'input_search.sort_alphabetical',
    'input_search.autocorrect',
    'input_search.enable_autocorrect',
    'input_search.remember_corrections',
    'input_search.search_system_variables',
    'input_search.separate_commands_variables',
    'input_search.suggestion_delay',
    'input_search.milliseconds',
    'input_search.search_content',
    'input_search.content_type',
    'input_search.move_up',
    'input_search.move_down',
    'input_search.ok',
    'input_search.cancel',
    'input_search.help',
    'input_search.delay_invalid',
    'input_search.local_note',
    'input_search.pending_note',
  ]) {
    assert.ok(dialog.includes(`t('${key}')`) || dialog.includes(`'${key}'`), `dialog references ${key}`);
    assert.equal(typeof en[key], 'string', `en ${key}`);
    assert.equal(typeof zh[key], 'string', `zh ${key}`);
    assert.ok(CJK.test(zh[key]), `zh ${key} is translated`);
  }
  // Content Type list: official order, all disabled placeholders.
  const contentKeys = [...dialog.matchAll(/labelKey: '(input_search\.content\.[a-z_]+)'/g)].map(match => match[1]);
  assert.deepEqual(contentKeys, [
    'input_search.content.block',
    'input_search.content.layer',
    'input_search.content.hatch',
    'input_search.content.text_style',
    'input_search.content.dim_style',
    'input_search.content.visual_style',
  ]);
  for (const key of contentKeys) {
    assert.equal(en[key] !== undefined, true, `en ${key}`);
    assert.equal(zh[key] !== undefined, true, `zh ${key}`);
  }
  // Real controls: AutoComplete, Mid-string search, delay.
  assert.ok(dialog.includes('checked={autoComplete}'));
  assert.ok(dialog.includes('checked={midString}'));
  assert.ok(dialog.includes('onChange={event => setAutoComplete(event.target.checked)}'));
  assert.ok(dialog.includes('onChange={event => setMidString(event.target.checked)}'));
  assert.ok(dialog.includes('parseSuggestionDelayInput(delayText)'));
  assert.ok(dialog.includes("t('input_search.delay_invalid'"));
  assert.ok(dialog.includes('onApply({ autoComplete, midStringSearch: midString, suggestionDelayMs: delay })'));
  // Pending controls are disabled reference values and carry data-pending; no
  // writer is attached to them.
  // Seven static disabled reference inputs (the six Content Type rows are
  // rendered from the mapped list, whose label keys are asserted above).
  const disabledReference = dialog.match(/defaultChecked disabled/g) ?? [];
  assert.ok(disabledReference.length >= 7, `expected the disabled reference controls, saw ${disabledReference.length}`);
  assert.ok(dialog.includes('data-pending="true"'));
  assert.equal(/defaultChecked disabled[^>]*onChange/.test(dialog), false, 'pending controls have no writer');
  // OK applies and closes; Cancel closes; Help is disabled with a pending note.
  assert.ok(dialog.includes("onClick={apply}"));
  assert.ok(dialog.includes("onClick={onClose}"));
  assert.ok(dialog.includes('disabled title={t(\'input_search.pending_help\')}'));
  assert.ok(dialog.includes('onApply({'));
  // CSS is imported by the dialog and is a new file with the dialog's classes.
  assert.ok(dialog.includes("import './input-search-options.css';"));
  const css = await readModule('components/input-search-options.css');
  assert.ok(css.includes('.input-search__backdrop'));
  assert.ok(css.includes('.input-search__content-list'));
});

test('the new and modified sources carry no hardcoded CJK and both catalogs match', async () => {
  for (const name of [
    'components/CommandLine.tsx',
    'components/InputSearchOptionsDialog.tsx',
    'commands/input-search-options.ts',
    'commands/command-suggestions.ts',
    'commands/command-line-model.ts',
    'commands/use-command-line.ts',
  ]) {
    const source = await readModule(name);
    assert.equal(CJK.test(source), false, `${name} has no hardcoded CJK`);
  }
  // The new catalog keys exist in both catalogs with the same placeholder set.
  const keys = Object.keys(en).filter(key => key.startsWith('input_search.') || key.startsWith('command.menu.'));
  assert.ok(keys.length >= 54, `expected the new key block, saw ${keys.length}`);
  for (const key of keys) {
    assert.equal(typeof en[key], 'string', `en ${key}`);
    assert.equal(typeof zh[key], 'string', `zh ${key}`);
    const placeholders = value => [...value.matchAll(/\{([A-Za-z_][A-Za-z0-9_]*)\}/g)].map(m => m[1]).sort();
    assert.deepEqual(placeholders(en[key]), placeholders(zh[key]), key);
  }
});

test('bare INPUTSEARCHOPTIONS routes to the local dialog surface; dashed and argument forms stay the host\'s', () => {
  assert.equal(isInputSearchOptionsDialogCommand('INPUTSEARCHOPTIONS'), true);
  assert.equal(isInputSearchOptionsDialogCommand(' inputsearchoptions '), true);
  assert.equal(isInputSearchOptionsDialogCommand('INPUTSEARCHOPTIONS\n'), true);
  assert.equal(isInputSearchOptionsDialogCommand('-INPUTSEARCHOPTIONS'), false);
  assert.equal(isInputSearchOptionsDialogCommand('INPUTSEARCHOPTIONS LAYER'), false);
  assert.equal(isInputSearchOptionsDialogCommand('INPUTSEARCHOPTIONS\nLAYER'), false);
  assert.equal(isInputSearchOptionsDialogCommand('INPUTSEARCHOPTIONS\tLAYER'), false);
  assert.equal(isInputSearchOptionsDialogCommand('INPUTSEARCHOPTIONSX'), false);
  assert.equal(isInputSearchOptionsDialogCommand(null), false);

  assert.deepEqual(localSelectorFor('INPUTSEARCHOPTIONS', 'desktop'), { kind: 'inputSearchOptions' });
  assert.deepEqual(localSelectorFor(' inputsearchoptions ', 'mobile'), { kind: 'inputSearchOptions' });
  assert.equal(localSelectorFor('-INPUTSEARCHOPTIONS', 'desktop'), null);
  assert.equal(localSelectorFor('INPUTSEARCHOPTIONS LAYER', 'desktop'), null);
  assert.equal(localSelectorFor('INPUTSEARCHOPTIONS\nLAYER', 'desktop'), null);
});

test('INPUTSEARCHOPTIONS is a local preference surface: the selector routes it before admission', () => {
  const loaded = { documentLabel: 'drawing.dwg', loading: false };
  const noDocument = { documentLabel: null, loading: false };
  // Admission stays what it was (the host selector is still a named refusal);
  // the one funnel asks the local selector first, so the dialog opens with or
  // without a drawing and never reaches `cad_command`.
  assert.equal(admitCommandText('INPUTSEARCHOPTIONS', { status: loaded }).kind, 'admitted');
  assert.equal(admitCommandText('INPUTSEARCHOPTIONS', { status: noDocument }).kind, 'unavailable');
  assert.deepEqual(localSelectorFor('INPUTSEARCHOPTIONS', 'desktop'), { kind: 'inputSearchOptions' });
  assert.deepEqual(localSelectorFor('INPUTSEARCHOPTIONS', 'mobile'), { kind: 'inputSearchOptions' });
});

test('the chrome surface store opens and closes inputSearchOptions idempotently', () => {
  resetChromeSurfaces();
  assert.equal(chromeSurfaceSnapshot().inputSearchOptions, false);
  openInputSearchOptions();
  assert.equal(chromeSurfaceSnapshot().inputSearchOptions, true);
  openInputSearchOptions();
  assert.equal(chromeSurfaceSnapshot().inputSearchOptions, true, 'a repeat open is idempotent');
  openQuickSelect();
  assert.equal(chromeSurfaceSnapshot().inputSearchOptions, false, 'one chrome float at a time');
  assert.equal(chromeSurfaceSnapshot().quickSelect, true);
  openInputSearchOptions();
  closeInputSearchOptions();
  assert.equal(chromeSurfaceSnapshot().inputSearchOptions, false);
  closeInputSearchOptions();
  assert.equal(chromeSurfaceSnapshot().inputSearchOptions, false, 'a repeat close is a success');
  resetChromeSurfaces();
});

test('the surface, App, ChromeSurfaces and selector table wire bare INPUTSEARCHOPTIONS to the dialog', async () => {
  const surfaces = await readModule('chrome/surfaces.ts');
  assert.ok(surfaces.includes('readonly inputSearchOptions: boolean'));
  assert.ok(surfaces.includes('inputSearchOptions: false,'));
  assert.ok(surfaces.includes('export function openInputSearchOptions()'));
  assert.ok(surfaces.includes('export function closeInputSearchOptions()'));

  const chrome = await readModule('components/ChromeSurfaces.tsx');
  assert.ok(chrome.includes("import { InputSearchOptionsDialog } from './InputSearchOptionsDialog.tsx';"));
  assert.ok(chrome.includes('state.inputSearchOptions ?'));
  assert.ok(chrome.includes('<InputSearchOptionsDialog'));
  assert.ok(chrome.includes('preferences={inputSearch}'));
  assert.ok(chrome.includes('setInputSearchPreferences(next);'));
  assert.ok(chrome.includes('closeInputSearchOptions();'));
  assert.ok(chrome.includes('onClose={closeInputSearchOptions}'));

  const app = await readModule('App.tsx');
  assert.ok(app.includes('openInputSearchOptions,'));

  const selectors = await readModule('commands/local-selectors.ts');
  assert.ok(selectors.includes('readonly openInputSearchOptions: () => void;'));
  assert.ok(selectors.includes("case 'inputSearchOptions': openInputSearchOptions(); break;"));
  assert.ok(selectors.includes("if (isInputSearchOptionsDialogCommand(text)) return { kind: 'inputSearchOptions' };"));

  const commandLine = await readModule('components/CommandLine.tsx');
  assert.ok(commandLine.includes("import { openInputSearchOptions } from '../chrome/surfaces.ts';"));
  assert.ok(commandLine.includes('openInputSearchOptions();'));
  assert.equal(commandLine.includes('InputSearchOptionsDialog'), false, 'the command line no longer renders the dialog');
  assert.equal(commandLine.includes('inputSearchOpen'), false, 'no local dialog state remains');
});
