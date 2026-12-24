// Concept Help Center entry-list keyboard navigation (round 158).
//
// The Help Center renders one filtered, single-column list of real entry
// buttons for both the tool view and the shortcut view. ArrowUp/ArrowDown/Home/
// End move focus between the visible rows and clamp at the edges; Enter/Space
// stay native button clicks, so selection, details and Run Tool keep their
// existing path. These suites run plain Node: the window itself is source-
// checked because there is no DOM.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { readCatalog, readModule } from './helpers.ts';
import {
  CONCEPT_HELP_ENTRIES,
  HELP_ENTRY_NAV_KEYS,
  filterConceptHelpEntries,
  helpEntryNavigation,
  isHelpEntryNavKey,
} from '../src/domains/concept/help.ts';
import { EMPTY_CONCEPT_SHORTCUT_OVERRIDES } from '../src/domains/concept/shortcut-overrides.ts';

const ROWS = ['LINE', 'ERASE', 'FIT', 'NEW'];

test('the Help Center list handles vertical navigation keys and never activation keys', () => {
  assert.deepEqual([...HELP_ENTRY_NAV_KEYS], ['ArrowUp', 'ArrowDown', 'Home', 'End']);
  for (const key of HELP_ENTRY_NAV_KEYS) assert.equal(isHelpEntryNavKey(key), true, key);
  for (const key of [
    'ArrowLeft', 'ArrowRight', 'Enter', ' ', 'Spacebar', 'Escape', 'Tab', 'Delete',
    'a', 'PageUp', 'PageDown', 'F1',
  ]) {
    assert.equal(isHelpEntryNavKey(key), false, key);
    assert.deepEqual(
      helpEntryNavigation(ROWS, 'LINE', key),
      { handled: false, target: null },
      key,
    );
  }
});

test('navigation moves one visible row and clamps at both ends without wrapping', () => {
  assert.deepEqual(
    helpEntryNavigation(ROWS, 'LINE', 'ArrowDown'),
    { handled: true, target: 'ERASE' },
  );
  assert.deepEqual(
    helpEntryNavigation(ROWS, 'ERASE', 'ArrowDown'),
    { handled: true, target: 'FIT' },
  );
  assert.deepEqual(
    helpEntryNavigation(ROWS, 'ERASE', 'ArrowUp'),
    { handled: true, target: 'LINE' },
  );
  assert.deepEqual(
    helpEntryNavigation(ROWS, 'NEW', 'ArrowUp'),
    { handled: true, target: 'FIT' },
  );
  // Edges clamp instead of wrapping to the other end of the list.
  assert.deepEqual(
    helpEntryNavigation(ROWS, 'LINE', 'ArrowUp'),
    { handled: true, target: null },
  );
  assert.deepEqual(
    helpEntryNavigation(ROWS, 'NEW', 'ArrowDown'),
    { handled: true, target: null },
  );
  // Home/End jump to the first/last real row and stay put when already there.
  assert.deepEqual(
    helpEntryNavigation(ROWS, 'FIT', 'Home'),
    { handled: true, target: 'LINE' },
  );
  assert.deepEqual(
    helpEntryNavigation(ROWS, 'FIT', 'End'),
    { handled: true, target: 'NEW' },
  );
  assert.deepEqual(
    helpEntryNavigation(ROWS, 'LINE', 'Home'),
    { handled: true, target: null },
  );
  assert.deepEqual(
    helpEntryNavigation(ROWS, 'NEW', 'End'),
    { handled: true, target: null },
  );
});

test('filtered and empty lists never target rows that are not visible', () => {
  const filtered = ['LINE', 'FIT'];
  assert.deepEqual(
    helpEntryNavigation(filtered, 'LINE', 'ArrowDown'),
    { handled: true, target: 'FIT' },
  );
  assert.deepEqual(
    helpEntryNavigation(filtered, 'LINE', 'End'),
    { handled: true, target: 'FIT' },
  );
  assert.deepEqual(
    helpEntryNavigation(filtered, 'FIT', 'ArrowUp'),
    { handled: true, target: 'LINE' },
  );
  assert.deepEqual(
    helpEntryNavigation(filtered, 'FIT', 'ArrowDown'),
    { handled: true, target: null },
  );
  assert.deepEqual(
    helpEntryNavigation(filtered, 'FIT', 'Home'),
    { handled: true, target: 'LINE' },
  );
  // A row that the search/category filter removed (or no current row at all)
  // never yields a target outside the visible list.
  assert.deepEqual(
    helpEntryNavigation(filtered, 'ERASE', 'ArrowDown'),
    { handled: true, target: null },
  );
  assert.deepEqual(
    helpEntryNavigation(filtered, null, 'End'),
    { handled: true, target: null },
  );
  assert.deepEqual(
    helpEntryNavigation([], 'LINE', 'ArrowDown'),
    { handled: true, target: null },
  );
  assert.deepEqual(
    helpEntryNavigation([], null, 'Home'),
    { handled: true, target: null },
  );
  // Activation keys stay unhandled even when the list is empty.
  assert.deepEqual(
    helpEntryNavigation([], 'LINE', 'Enter'),
    { handled: false, target: null },
  );
  assert.deepEqual(
    helpEntryNavigation([], 'LINE', ' '),
    { handled: false, target: null },
  );
});

test('search-filtered tool and shortcut views navigate only the rows they show', async () => {
  const en = await readCatalog('en');
  const t = key => en[key] ?? key;
  const all = filterConceptHelpEntries(
    CONCEPT_HELP_ENTRIES, 'all', '', EMPTY_CONCEPT_SHORTCUT_OVERRIDES, t,
  );
  const allIds = all.map(entry => entry.command);
  assert.ok(allIds.length >= 40);
  assert.deepEqual(
    helpEntryNavigation(allIds, allIds[0], 'ArrowUp'),
    { handled: true, target: null },
  );
  assert.deepEqual(
    helpEntryNavigation(allIds, allIds[0], 'ArrowDown'),
    { handled: true, target: allIds[1] },
  );
  assert.deepEqual(
    helpEntryNavigation(allIds, allIds[0], 'End'),
    { handled: true, target: allIds[allIds.length - 1] },
  );

  const shortcuts = filterConceptHelpEntries(
    CONCEPT_HELP_ENTRIES, 'shortcuts', '', EMPTY_CONCEPT_SHORTCUT_OVERRIDES, t,
  );
  const shortcutIds = shortcuts.map(entry => entry.command);
  assert.ok(shortcutIds.length >= 2, 'the shortcut view has real rows to navigate');
  assert.deepEqual(
    helpEntryNavigation(shortcutIds, shortcutIds[0], 'ArrowDown'),
    { handled: true, target: shortcutIds[1] },
  );
  assert.deepEqual(
    helpEntryNavigation(shortcutIds, shortcutIds[shortcutIds.length - 1], 'ArrowDown'),
    { handled: true, target: null },
  );

  const filtered = filterConceptHelpEntries(
    CONCEPT_HELP_ENTRIES, 'all', 'line', EMPTY_CONCEPT_SHORTCUT_OVERRIDES, t,
  );
  const filteredIds = filtered.map(entry => entry.command);
  assert.ok(filteredIds.length >= 1);
  assert.ok(filteredIds.length < allIds.length, 'the search actually hides rows');
  const hidden = allIds.find(id => !filteredIds.includes(id));
  assert.ok(hidden, 'the search hides at least one row');
  assert.deepEqual(
    helpEntryNavigation(filteredIds, hidden, 'ArrowDown'),
    { handled: true, target: null },
  );
  assert.deepEqual(
    helpEntryNavigation(filteredIds, filteredIds[0], 'ArrowUp'),
    { handled: true, target: null },
  );
  if (filteredIds.length > 1) {
    assert.deepEqual(
      helpEntryNavigation(filteredIds, filteredIds[0], 'ArrowDown'),
      { handled: true, target: filteredIds[1] },
    );
  }
});

test('only the entry buttons wire keyboard navigation; Enter/Space stay native clicks', async () => {
  const source = await readModule('domains/concept/ConceptHelpDialog.tsx');
  const hook = await readModule('domains/concept/useConceptHelpDialog.ts');
  assert.match(hook, /import \{[\s\S]*?helpEntryNavigation,[\s\S]*?\} from '\.\/help\.ts';/);
  assert.ok(hook.includes('const visibleCommands = rows.map(entry => entry.command);'));
  assert.ok(source.includes('data-help-entry={entry.command}'));
  assert.ok(source.includes('onKeyDown={event => entryKeyDown(event, entry.command)}'));
  // Category tabs keep their own handler; the list and search/Run Tool do not
  // share it. Only those two keyboard handlers exist in the window.
  assert.ok(source.includes('onKeyDown={event => onCategoryKeyDown(event, index)}'));
  assert.equal((source.match(/onKeyDown=/g) ?? []).length, 2);

  const searchStart = source.indexOf('<input');
  const searchEnd = source.indexOf('/>', searchStart);
  assert.ok(searchStart >= 0 && searchEnd > searchStart);
  const search = source.slice(searchStart, searchEnd);
  assert.ok(search.includes('className="concept-help__search-input"'));
  assert.equal(search.includes('onKeyDown'), false, 'typing/search keys stay native');

  const runStart = source.indexOf('className="concept-help__run"');
  const runEnd = source.indexOf('</button>', runStart);
  assert.ok(runStart >= 0 && runEnd > runStart);
  const run = source.slice(runStart, runEnd);
  assert.equal(run.includes('onKeyDown'), false, 'the Run Tool button is untouched');
  assert.ok(run.includes('onClick={() => { void runSelected(); }}'));

  // The entry handler guards modifiers/IME, delegates movement to the pure
  // helper, and prevents default/bubbling only for recognized nav keys.
  const handlerStart = hook.indexOf('function entryKeyDown');
  const handlerEnd = hook.indexOf('function selectEntry', handlerStart);
  assert.ok(handlerStart >= 0 && handlerEnd > handlerStart);
  const handler = hook.slice(handlerStart, handlerEnd);
  assert.ok(handler.includes('event.nativeEvent.isComposing'));
  assert.ok(handler.includes('event.keyCode === 229'));
  for (const modifier of ['altKey', 'ctrlKey', 'metaKey', 'shiftKey']) {
    assert.ok(handler.includes(`event.${modifier}`), modifier);
  }
  assert.ok(handler.includes('const focusableCommands = visibleCommands.filter(candidate => {'));
  assert.ok(handler.includes('const node = rowRefs.current.get(candidate);'));
  assert.ok(handler.includes(
    'return node !== undefined && node.isConnected && !node.disabled;',
  ));
  assert.ok(handler.includes('helpEntryNavigation(focusableCommands, command, event.key)'));
  assert.ok(handler.includes('if (!navigation.handled) return;'));
  assert.ok(handler.includes('event.preventDefault();'));
  assert.ok(handler.includes('event.stopPropagation();'));
  assert.ok(handler.includes('const next = rowRefs.current.get(navigation.target);'));
  assert.ok(handler.includes(
    'if (next !== undefined && next.isConnected && !next.disabled) next.focus();',
  ));
  // No activation, selection, command or state side effects in the handler.
  assert.equal(handler.includes('selectEntry'), false);
  assert.equal(handler.includes('runSelected'), false);
  assert.equal(handler.includes('submitCommand'), false);
  assert.equal(handler.includes('runCommand'), false);
  assert.equal(handler.includes('setSelectedCommand'), false);
  assert.equal(handler.includes('.click('), false);
  assert.equal(handler.includes("'Enter'"), false);
  assert.equal(handler.includes("' '"), false);
  assert.equal(handler.includes('Spacebar'), false);
});

test('selection, Run Tool, search focus, Escape, F1 and Shift+S keep their existing paths', async () => {
  const source = await readModule('domains/concept/ConceptHelpDialog.tsx');
  const hook = await readModule('domains/concept/useConceptHelpDialog.ts');
  assert.ok(source.includes('onClick={() => selectEntry(entry)}'));
  assert.ok(source.includes('aria-pressed={isSelected}'));
  assert.equal(hook.split('shell.submitCommand(').length - 1, 1);
  assert.ok(hook.includes('await shell.submitCommand(command)'));
  assert.ok(source.includes('disabled={block !== null}'));
  assert.ok(hook.includes('searchRef.current?.focus()'));
  assert.ok(hook.includes(
    "if (event.key !== 'Escape' || event.isComposing || busyRef.current) return;",
  ));
  assert.ok(hook.includes("window.addEventListener('keydown', onKeyDown, true)"));
  assert.ok(hook.includes('previous.focus()'));
  // The helper adds no state, refs, host call or storage.
  assert.equal((hook.match(/\buseState(?:<[^>]*>)?\(/g) ?? []).length, 5);
  assert.equal((hook.match(/\buseRef(?=[<(])/g) ?? []).length, 5);
  assert.equal((source.match(/\buseState(?:<[^>]*>)?\(/g) ?? []).length, 0);
  assert.equal((source.match(/\buseRef(?=[<(])/g) ?? []).length, 0);
  for (const moduleSource of [source, hook]) {
    assert.equal(moduleSource.includes('invoke('), false);
    assert.equal(moduleSource.includes('cad_command'), false);
    assert.equal(moduleSource.includes('runCommand('), false);
    assert.equal(moduleSource.includes('localStorage'), false);
    assert.equal(moduleSource.includes('sessionStorage'), false);
  }

  // The F1 / Shift+S capture handler in ConceptShortcuts is untouched.
  const shortcuts = await readModule('domains/concept/ConceptShortcuts.tsx');
  assert.ok(shortcuts.includes("if (event.key !== 'F1' && event.shiftKey !== true) return;"));
  assert.ok(shortcuts.includes("result.kind === 'help'"));
  assert.ok(shortcuts.includes('openConceptHelpDialog()'));
  assert.ok(shortcuts.includes('else openConceptHelpDialog(command);'));
  assert.ok(shortcuts.includes("result.kind !== 'search'"));
  assert.ok(shortcuts.includes('focusInfoCenterSearch()'));
});

test('the list keeps its focus ring, geometry and bilingual copy with local-only wiring', async () => {
  const css = await readModule('domains/concept/concept-help.css');
  assert.match(
    css,
    /\.concept-help__row:focus-visible \{\s*outline: 1px dotted #000000;\s*outline-offset: -1px;\s*\}/,
  );
  assert.match(css, /\.concept-help__row \{[\s\S]*?height: 24px;/);
  const fixture = JSON.parse(
    await readFile(
      new URL('./fixtures/sketchup-2026-help-center.json', import.meta.url),
      'utf8',
    ),
  );
  assert.equal(fixture.list.rowHeight, 24);
  assert.equal(fixture.categories.includes('shortcuts'), true);

  const source = await readModule('domains/concept/ConceptHelpDialog.tsx');
  assert.doesNotMatch(source, /[\u4e00-\u9fff]/, 'no hardcoded copy in the window');
  const helper = await readModule('domains/concept/help.ts');
  assert.doesNotMatch(helper, /[\u4e00-\u9fff]/, 'no hardcoded copy in the helper');
  const helperCode = helper
    .replace(/\/\*[\s\S]*?\*\//g, '')
    .replace(/\/\/.*$/gm, '');
  assert.doesNotMatch(helperCode, /localStorage|sessionStorage|cad_command|invoke\(/);
  assert.doesNotMatch(helperCode, /addEventListener|dispatchEvent/);

  for (const locale of ['en', 'zh-CN']) {
    const catalog = await readCatalog(locale);
    for (const key of [
      'concept.help.results',
      'concept.help.empty',
      'concept.help.detail',
      'concept.help.run',
    ]) {
      assert.equal(typeof catalog[key], 'string', `${locale} ${key}`);
      assert.ok(catalog[key].length > 0, `${locale} ${key}`);
    }
  }
});
