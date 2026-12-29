// Concept Help Center (round 131).
//
// The catalog rows are checked against the real command-bearing toolbar and
// menu items, the live shortcut store drives the shortcut view and the detail
// pane, Run Tool is gated by the shell admission and rides the one submit
// funnel, and the Help menu entry opens the same chrome-local store. These
// suites run plain Node: the window itself is source-checked because there is
// no DOM.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { readCatalog, readModule } from './helpers.ts';
import { CONCEPT_MENUS } from '../src/domains/concept/menus.ts';
import {
  CONCEPT_COMMAND_TOOL_KEYS,
  CONCEPT_TOOLBAR,
} from '../src/domains/concept/toolbar.ts';
import { CONCEPT_SHORTCUT_COMMANDS } from '../src/domains/concept/shortcut-commands.ts';
import {
  CONCEPT_DEFAULT_SHORTCUTS,
  defaultCommandForKey,
} from '../src/domains/concept/shortcut-defaults.ts';
import {
  conceptShortcut,
  isConceptHelpShortcut,
} from '../src/domains/concept/shortcuts.ts';
import {
  CONCEPT_HELP_CATEGORIES,
  CONCEPT_HELP_ENTRIES,
  conceptHelpEntryForCommand,
  conceptHelpEntryForToolKey,
  conceptHelpEntryShortcut,
  conceptHelpRunBlock,
  filterConceptHelpEntries,
} from '../src/domains/concept/help.ts';
import { instructorHelpCommand } from '../src/domains/concept/instructor-panel.ts';
import {
  EMPTY_CONCEPT_SHORTCUT_OVERRIDES,
  clearShortcut,
  resetAllShortcuts,
  resetConceptShortcutStoreForTests,
  setConceptShortcutStorageForTests,
  setShortcut,
  shortcutCommandForKey,
  shortcutOverridesSnapshot,
  subscribeConceptShortcuts,
} from '../src/domains/concept/shortcut-overrides.ts';
import {
  closeConceptHelpDialog,
  conceptHelpDialogCommand,
  conceptHelpDialogOpen,
  openConceptHelpDialog,
  subscribeConceptHelpDialog,
} from '../src/domains/concept/help-dialog.ts';
import { SHELL_ACTIONS } from '../src/ribbon/actions.ts';
import { PANEL_ACTIONS } from '../src/chrome/panel-actions.ts';
import { commandAllowedInDomain } from '../src/commands/command-domains.ts';
import { BRAND_OR_DEV_COPY, CONCEPT_FIXTURE, EXTERNAL_LINK, HELP_FIXTURE, HELP_KEYS, SOURCE_BANNED, catalogs, collectRealCommands, fakeStorage, localizer } from "./entries-exactly.ts";

test('the Help Center store accepts real tool deep links and falls back safely', () => {
  closeConceptHelpDialog();
  assert.equal(conceptHelpDialogOpen(), false);
  assert.equal(conceptHelpDialogCommand(), null);

  let calls = 0;
  const off = subscribeConceptHelpDialog(() => { calls += 1; });
  try {
    openConceptHelpDialog();
    assert.equal(conceptHelpDialogOpen(), true);
    assert.equal(conceptHelpDialogCommand(), null, 'a plain open keeps the home list');
    assert.equal(calls, 1);
    openConceptHelpDialog();
    assert.equal(calls, 1, 'a plain open on an open window is a no-op');

    openConceptHelpDialog(' line ');
    assert.equal(conceptHelpDialogCommand(), 'LINE', 'the real command token is normalized');
    assert.equal(calls, 2);
    openConceptHelpDialog('LINE');
    assert.equal(calls, 2, 'repeating the same tool does not notify or update');

    openConceptHelpDialog('erase');
    assert.equal(conceptHelpDialogCommand(), 'ERASE');
    assert.equal(calls, 3);

    openConceptHelpDialog('NOT_A_REAL_COMMAND');
    assert.equal(conceptHelpDialogCommand(), 'ERASE', 'unknown input keeps the current selection');
    openConceptHelpDialog(null);
    assert.equal(conceptHelpDialogCommand(), 'ERASE');
    openConceptHelpDialog();
    assert.equal(conceptHelpDialogCommand(), 'ERASE');
    assert.equal(calls, 3);

    closeConceptHelpDialog();
    assert.equal(conceptHelpDialogOpen(), false);
    assert.equal(conceptHelpDialogCommand(), null, 'closing clears the deep link');
    assert.equal(calls, 4);
    closeConceptHelpDialog();
    assert.equal(calls, 4, 'closing a closed window is a no-op');

    openConceptHelpDialog('NOT_A_REAL_COMMAND');
    assert.equal(conceptHelpDialogOpen(), true);
    assert.equal(conceptHelpDialogCommand(), null, 'a fresh unknown link falls back to the list');
    assert.equal(calls, 5);
    closeConceptHelpDialog();
    assert.equal(calls, 6);
  } finally {
    off();
    closeConceptHelpDialog();
  }
});

test('active tool keys resolve to a Help Center row only when the real command exists', () => {
  for (const [command, toolKey] of Object.entries(CONCEPT_COMMAND_TOOL_KEYS)) {
    const entry = conceptHelpEntryForCommand(command);
    assert.ok(entry, `${command} has a real help row`);
    assert.equal(conceptHelpEntryForToolKey(toolKey)?.command, entry.command);
  }
  assert.equal(conceptHelpEntryForToolKey(' DRAW.LINE ')?.command, 'LINE');
  assert.equal(conceptHelpEntryForToolKey('draw.freehand')?.command, 'SKETCH');
  assert.equal(conceptHelpEntryForToolKey('measure.distance')?.command, 'DIST');
  for (const unknown of [null, undefined, '', '   ', 'draw.copy', 'select', 'draw.not_a_tool', 42]) {
    assert.equal(conceptHelpEntryForToolKey(unknown), null);
  }
});

test('the Instructor Learn more deep-links the current tool into the Help Center', () => {
  closeConceptHelpDialog();
  const command = instructorHelpCommand({ key: 'draw.line', points: 0, ready: false });
  assert.equal(command, 'LINE');
  let calls = 0;
  const off = subscribeConceptHelpDialog(() => { calls += 1; });
  try {
    openConceptHelpDialog(command);
    assert.equal(conceptHelpDialogOpen(), true);
    assert.equal(conceptHelpDialogCommand(), 'LINE');
    assert.equal(calls, 1);
    openConceptHelpDialog(command);
    assert.equal(calls, 1, 'opening the same tool again does not update');
    closeConceptHelpDialog();
    assert.equal(conceptHelpDialogOpen(), false);
    assert.equal(conceptHelpDialogCommand(), null);
  } finally {
    off();
    closeConceptHelpDialog();
  }
  assert.equal(instructorHelpCommand({ key: 'draw.not_a_tool', points: 0, ready: false }), null);
});

test('the Help Center window honors the deep-linked tool, clears filters and keeps live data', async () => {
  const dialog = await readModule('domains/concept/ConceptHelpDialog.tsx');
  const hook = await readModule('domains/concept/useConceptHelpDialog.ts');
  assert.ok(hook.includes('conceptHelpDialogCommand'));
  assert.ok(hook.includes('const requestedCommand = useSyncExternalStore('));
  assert.ok(hook.includes('() => conceptHelpDialogCommand()'));
  assert.ok(hook.includes("setCategory('all')"));
  assert.ok(hook.includes("setQuery('')"));
  assert.ok(hook.includes('setSelectedCommand(requestedCommand)'));
  assert.ok(hook.includes(
    "rowRefs.current.get(selectedRowCommand)?.scrollIntoView?.({ block: 'nearest' })",
  ));
  assert.ok(hook.includes('subscribeConceptShortcuts'), 'the live shortcut view stays');
  assert.ok(hook.includes('await shell.submitCommand(command)'), 'Run Tool stays on the funnel');
  assert.ok(hook.includes('const selected: ConceptHelpEntry | null'));
  assert.ok(hook.includes('rows.find(entry => entry.command === selectedCommand)'));
  assert.ok(hook.includes('searchRef.current?.focus()'), 'focus still enters the search field');
  assert.ok(hook.includes("event.key !== 'Escape'"));
  for (const source of [dialog, hook]) {
    assert.equal(source.includes('invoke('), false);
    assert.equal(source.includes('https://'), false);
    assert.equal(source.includes('http://'), false);
  }

  const css = await readModule('domains/concept/concept-help.css');
  assert.match(css, /\.concept-help__row\.is-selected/);
  assert.match(css, /\.concept-help__row:focus-visible/);
});

test('the Help Center copy is bilingual, catalog-backed and free of brand or development wording', async () => {
  const { en, zh } = await catalogs();
  for (const [locale, catalog] of [['en', en], ['zh-CN', zh]]) {
    for (const key of HELP_KEYS) {
      assert.equal(typeof catalog[key], 'string', `${locale} is missing ${key}`);
      assert.ok(catalog[key].length > 0, `${locale} ${key} is empty`);
      assert.doesNotMatch(catalog[key], BRAND_OR_DEV_COPY, `${locale} ${key}`);
    }
    const t = localizer(catalog);
    for (const category of CONCEPT_HELP_CATEGORIES) {
      assert.equal(typeof catalog[category.labelKey], 'string', `${locale} is missing ${category.labelKey}`);
      assert.doesNotMatch(t(category.labelKey), BRAND_OR_DEV_COPY);
    }
    for (const entry of CONCEPT_HELP_ENTRIES) {
      assert.equal(typeof catalog[entry.labelKey], 'string', `${locale} is missing ${entry.labelKey}`);
      if (entry.hintKey !== null) {
        assert.equal(typeof catalog[entry.hintKey], 'string', `${locale} is missing ${entry.hintKey}`);
      }
    }
  }
  assert.ok(en['concept.help.run_failed'].includes('{reason}'));
  assert.ok(zh['concept.help.run_failed'].includes('{reason}'));

  for (const file of [
    'domains/concept/help.ts',
    'domains/concept/help-dialog.ts',
    'domains/concept/useConceptHelpDialog.ts',
    'domains/concept/ConceptHelpDialog.tsx',
    'domains/concept/concept-help.css',
  ]) {
    const source = await readModule(file);
    assert.doesNotMatch(source, SOURCE_BANNED, `${file} contains wording that must stay out of the UI`);
    assert.doesNotMatch(source, EXTERNAL_LINK, `${file} must stay a local reference with no links`);
  }
});

test('the Help Center window uses the measured desktop geometry and colors', async () => {
  const fx = JSON.parse(await readFile(HELP_FIXTURE, 'utf8'));
  const css = await readModule('domains/concept/concept-help.css');
  assert.deepEqual(fx.categories, CONCEPT_HELP_CATEGORIES.map(entry => entry.id));
  assert.match(css, new RegExp(`z-index:\\s*${fx.layerZIndex}`));
  assert.match(css, new RegExp(`width:\\s*min\\(${fx.window.width}px, calc\\(100vw - 32px\\)\\)`));
  assert.match(css, new RegExp(`height:\\s*${fx.window.height}px`));
  assert.match(css, new RegExp(`border:\\s*1px solid ${fx.window.border}`));
  assert.match(css, new RegExp(`height:\\s*${fx.title.height}px[\\s\\S]*?background:\\s*${fx.title.background}`));
  assert.match(css, new RegExp(`width:\\s*${fx.sidebar.width}px`));
  assert.match(css, new RegExp(`height:\\s*${fx.search.height}px[\\s\\S]*?border:\\s*1px solid ${fx.search.border}`));
  assert.match(css, new RegExp(`width:\\s*${fx.list.width}px[\\s\\S]*?border:\\s*1px solid ${fx.list.border}`));
  assert.match(css, new RegExp(`height:\\s*${fx.list.rowHeight}px`));
  assert.match(css, new RegExp(`scrollbar-color:\\s*${fx.list.scrollbarThumb}\\s+${fx.list.scrollbarTrack}`));
  assert.match(css, new RegExp(`background:\\s*${fx.detail.background}[\\s\\S]*?border:\\s*1px solid ${fx.detail.border}`));
  assert.match(css, new RegExp(`\\.concept-help__run \\{[\\s\\S]*?height:\\s*${fx.button.height}px[\\s\\S]*?background:\\s*${fx.button.background}`));
  assert.match(css, new RegExp(`\\.concept-help__run:disabled \\{[\\s\\S]*?background:\\s*${fx.button.disabledBackground}[\\s\\S]*?color:\\s*${fx.button.disabledText}`));
});

test('F1 resolves to the local Help Center without joining the command table', () => {
  setConceptShortcutStorageForTests(null);
  resetConceptShortcutStoreForTests();

  assert.equal(isConceptHelpShortcut({ key: 'F1' }), true);
  assert.equal(isConceptHelpShortcut({ key: 'F1', shiftKey: true }), true);
  assert.deepEqual(conceptShortcut({ key: 'F1' }), { kind: 'help' });
  assert.deepEqual(conceptShortcut({ key: 'F1', shiftKey: true }), { kind: 'help' });
  assert.deepEqual(
    conceptShortcut({ key: 'F1' }, { toolActive: true }),
    { kind: 'help' },
    'an active tool keeps F1 as a Help press, not a capture-level command',
  );

  // F1 has no bindable row, no default row and no catalog command.
  assert.equal(defaultCommandForKey('F1'), null);
  assert.equal(shortcutCommandForKey('F1'), null);
  assert.equal(Object.prototype.hasOwnProperty.call(CONCEPT_DEFAULT_SHORTCUTS, 'F1'), false);
  assert.equal(CONCEPT_SHORTCUT_COMMANDS.some(entry => entry.command === 'F1'), false);
  assert.equal(conceptHelpEntryForCommand('F1'), null);

  // Every existing plain/shifted letter semantic stays untouched.
  assert.deepEqual(conceptShortcut({ key: 'l' }), { kind: 'command', command: 'LINE' });
  assert.deepEqual(conceptShortcut({ key: 'S', shiftKey: true }), { kind: 'search' });
  assert.deepEqual(conceptShortcut({ key: 'Z', shiftKey: true }), { kind: 'command', command: 'FIT' });
  assert.deepEqual(conceptShortcut({ key: ' ' }), { kind: 'select' });

  setConceptShortcutStorageForTests(undefined);
  resetConceptShortcutStoreForTests();
});

test('F1 declines modifiers, IME and keyboard-owning contexts', () => {
  const chord = { key: 'F1' };

  assert.equal(isConceptHelpShortcut({ ...chord, ctrlKey: true }), false);
  assert.equal(isConceptHelpShortcut({ ...chord, metaKey: true }), false);
  assert.equal(isConceptHelpShortcut({ ...chord, altKey: true }), false);
  assert.equal(isConceptHelpShortcut({ ...chord, isComposing: true }), false);
  assert.equal(isConceptHelpShortcut({ ...chord, keyCode: 229 }), false);
  assert.equal(isConceptHelpShortcut({ key: 'F2' }), false);
  assert.equal(isConceptHelpShortcut({ key: 'f1' }), false);
  assert.equal(isConceptHelpShortcut({}), false);

  assert.deepEqual(conceptShortcut({ ...chord, ctrlKey: true }), { kind: 'none' });
  assert.deepEqual(conceptShortcut({ ...chord, metaKey: true }), { kind: 'none' });
  assert.deepEqual(conceptShortcut({ ...chord, altKey: true }), { kind: 'none' });
  assert.deepEqual(conceptShortcut({ ...chord, isComposing: true }), { kind: 'none' });
  assert.deepEqual(conceptShortcut({ ...chord, keyCode: 229 }), { kind: 'none' });
  assert.deepEqual(conceptShortcut(chord, { typing: true }), { kind: 'none' });
  assert.deepEqual(conceptShortcut(chord, { popupOpen: true }), { kind: 'none' });
  assert.deepEqual(conceptShortcut(chord, { textStep: true }), { kind: 'none' });
  assert.deepEqual(conceptShortcut(chord, { gripDragActive: true }), { kind: 'none' });
});

test('ConceptShortcuts claims F1 in capture and opens the local Help Center', async () => {
  const source = await readModule('domains/concept/ConceptShortcuts.tsx');
  assert.ok(source.includes("import { openConceptHelpDialog } from './help-dialog.ts';"));
  assert.ok(source.includes("import { instructorHelpCommand } from './instructor-panel.ts';"));
  assert.ok(source.includes("if (event.key !== 'F1' && event.shiftKey !== true) return;"));

  const capture = source.slice(
    source.indexOf('const onKeyDownCapture'),
    source.indexOf('const onKeyDown ='),
  );
  assert.ok(capture.includes("result.kind === 'help'"));
  assert.ok(capture.includes('event.preventDefault()'), 'the browser default is suppressed');
  assert.ok(capture.includes('event.stopPropagation()'), 'the shared shell never sees F1');
  assert.ok(capture.includes('openHelpForActiveTool()'));
  assert.equal(capture.includes('submitCommand'), false, 'F1 dispatches no command');
  assert.equal(capture.includes('canCommand'), false, 'F1 never asks command admission');
  // The Shift+S capture branch keeps its existing behavior.
  assert.ok(capture.includes("result.kind !== 'search'"));
  assert.ok(capture.includes('focusInfoCenterSearch()'));

  // A real tool deep-link is used only through the existing mapping helper;
  // an unmapped tool opens the plain home list with no argument.
  assert.ok(source.includes('const command = instructorHelpCommand(tool);'));
  assert.ok(source.includes('if (command === null) openConceptHelpDialog();'));
  assert.ok(source.includes('else openConceptHelpDialog(command);'));
  assert.equal(source.includes("openConceptHelpDialog('LINE')"), false);

  // Both listeners are still removed on unmount and no direct host call exists.
  assert.ok(source.includes("window.removeEventListener('keydown', onKeyDownCapture, true)"));
  assert.ok(source.includes("window.removeEventListener('keydown', onKeyDown)"));
  assert.equal(source.includes('invoke('), false);
  assert.equal(source.includes("'cad_command'"), false);
  assert.equal(source.includes('runCommand('), false);
  assert.doesNotMatch(source, SOURCE_BANNED);
});
