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
import { CJK, byId, en, fakeStorage, itemsOf, zh } from "./recent-commands.ts";

test('Input Search Options dialog has the official fields and real vs pending wiring', async () => {
  const dialog = await readModule('components/InputSearchOptionsDialog.tsx');
  // Modal conventions.
  assert.ok(dialog.includes('createPortal'));
  assert.ok(dialog.includes('role="dialog"'));
  assert.ok(dialog.includes('aria-modal="true"'));
  assert.ok(dialog.includes('aria-labelledby="input-search-heading"'));
  assert.ok(dialog.includes("event.key === 'Escape'"));
  assert.ok(dialog.includes("event.key !== 'Tab'"));
  assert.ok(dialog.includes('onPointerDown'));
  // Focus: the first live control takes focus on open and the previously
  // focused element (the command input, focused before the surface opens) gets
  // it back on close via the recorded activeElement.
  assert.ok(dialog.includes('document.activeElement'));
  assert.ok(dialog.includes('(firstControlRef.current ?? dialogRef.current)?.focus?.({ preventScroll: true })'));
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
