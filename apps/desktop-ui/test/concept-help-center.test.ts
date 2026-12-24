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

const CONCEPT_FIXTURE = new URL('./fixtures/sketchup-2024-concept.json', import.meta.url);
const HELP_FIXTURE = new URL('./fixtures/sketchup-2026-help-center.json', import.meta.url);
const BRAND_OR_DEV_COPY = /SketchUp|Trimble|2026|2027|未建模|尚未实现|not modelled|not modeled|not implemented|\bADR\b|\bcontract\b|\bstub\b|\bpending\b/i;
const SOURCE_BANNED = /SketchUp|Trimble|2026|2027|未建模|尚未实现|not modelled|not modeled|not implemented|\bADR\b|\bcontract\b|\bstub\b|(?<!\.)\bpending\b/i;
const EXTERNAL_LINK = /https?:\/\/|www\./i;

const HELP_KEYS = [
  'concept.help.categories',
  'concept.help.category.all',
  'concept.help.category.draw',
  'concept.help.category.edit',
  'concept.help.category.view',
  'concept.help.category.file',
  'concept.help.category.shortcuts',
  'concept.help.search_label',
  'concept.help.search_placeholder',
  'concept.help.results',
  'concept.help.empty',
  'concept.help.detail',
  'concept.help.select_tool',
  'concept.help.shortcut',
  'concept.help.shortcut_none',
  'concept.help.command',
  'concept.help.run',
  'concept.help.run_unavailable',
  'concept.help.run_no_document',
  'concept.help.run_failed',
  'concept.help.no_hint',
  'concept.help.close',
  'concept.help.subtitle',
];

function fakeStorage() {
  const store = {};
  return {
    getItem(key) {
      return Object.prototype.hasOwnProperty.call(store, key) ? store[key] : null;
    },
    setItem(key, value) {
      store[key] = String(value);
    },
  };
}

function localizer(catalog) {
  return key => catalog[key] ?? key;
}

async function catalogs() {
  return {
    en: await readCatalog('en'),
    zh: await readCatalog('zh-CN'),
  };
}

function collectRealCommands() {
  const commands = [];
  const seen = new Set();
  function visit(item) {
    if (item.pendingKey === undefined && 'command' in item && typeof item.command === 'string') {
      const token = item.command.trim().toUpperCase();
      if (token.length > 0 && commandAllowedInDomain(token, 'concept') && !seen.has(token)) {
        seen.add(token);
        commands.push(token);
      }
    }
    for (const variant of item.variants ?? []) visit(variant);
  }
  for (const panel of CONCEPT_TOOLBAR) {
    for (const item of panel.items) visit(item);
  }
  for (const tab of CONCEPT_MENUS) {
    for (const panel of tab.panels) {
      for (const item of panel.items) visit(item);
    }
  }
  return commands;
}

test('help entries are exactly the real concept command rows and add no invented tools', () => {
  const expected = collectRealCommands();
  assert.ok(expected.length >= 40, `expected the real command catalog, got ${expected.length}`);
  assert.deepEqual(CONCEPT_HELP_ENTRIES.map(entry => entry.command), expected);
  assert.deepEqual(
    CONCEPT_HELP_ENTRIES.map(entry => entry.command),
    CONCEPT_SHORTCUT_COMMANDS.map(entry => entry.command),
    'the help catalog and the bindable command catalog stay one set',
  );
  for (const entry of CONCEPT_HELP_ENTRIES) {
    assert.match(entry.command, /^[A-Z0-9][A-Z0-9 .-]*$/);
    assert.ok(['draw', 'edit', 'view', 'file'].includes(entry.category));
    assert.ok(entry.labelKey.length > 0);
    assert.ok(entry.icon.length > 0);
    assert.ok(entry.hintKey === null || entry.hintKey.length > 0);
  }
  for (const pendingId of [
    'HIDDENGEOMETRY', 'EXTENSIONWAREHOUSE', 'WAREHOUSE3D',
    'COLLABORATIONBAR', 'COMPONENTOPTIONS',
  ]) {
    assert.equal(conceptHelpEntryForCommand(pendingId), null, `${pendingId} has no real command`);
  }
  assert.equal(conceptHelpEntryForCommand('COMPONENTATTRIBUTES'), null,
    'the menu row id is not a command token');
  assert.equal(conceptHelpEntryForCommand('NOT_A_REAL_COMMAND'), null);
  assert.equal(conceptHelpEntryForCommand(''), null);
  assert.equal(conceptHelpEntryForCommand(null), null);

  // The Large Tool Set row and the View submenu share one definition: the
  // catalog lists the parent toggle and its five typed commands once, under the
  // view topic, and the Set dialog action adds no fake command row.
  const sectionHelp = CONCEPT_HELP_ENTRIES
    .filter(entry => entry.command.startsWith('SECTIONPLANE'));
  assert.deepEqual(sectionHelp.map(entry => entry.command), [
    'SECTIONPLANE',
    'SECTIONPLANE ON',
    'SECTIONPLANE OFF',
    'SECTIONPLANE TOGGLE',
    'SECTIONPLANE LIST',
    'SECTIONPLANE CLEAR',
  ]);
  assert.equal(
    new Set(sectionHelp.map(entry => entry.command)).size,
    sectionHelp.length,
    'toolbar + menu visits never duplicate a Help row',
  );
  assert.equal(sectionHelp[0].labelKey, 'concept.tool.section_plane');
  assert.equal(sectionHelp[0].icon, 'view');
  assert.deepEqual(sectionHelp.slice(1).map(entry => entry.labelKey), [
    'concept.tool.section_plane_on',
    'concept.tool.section_plane_off',
    'concept.tool.section_plane_toggle',
    'concept.tool.section_plane_list',
    'concept.tool.section_plane_clear',
  ]);
  for (const entry of sectionHelp) assert.equal(entry.category, 'view');
  assert.equal(
    conceptHelpEntryForCommand('SECTIONPLANE SET'),
    null,
    'the Set dialog is an action, not a help command row',
  );

  const line = conceptHelpEntryForCommand('line');
  assert.ok(line, 'the lookup canonicalizes the token');
  assert.equal(line.labelKey, 'draw.kind.line');
  assert.equal(line.category, 'draw');
  assert.equal(line.hintKey, 'concept.status.hint.line', 'the real tool hint fills the description');
  assert.equal(conceptHelpEntryForCommand('ORBIT').category, 'view');
  assert.equal(conceptHelpEntryForCommand('ERASE').category, 'edit');
  assert.equal(conceptHelpEntryForCommand('NEW').category, 'file');
  assert.equal(conceptHelpEntryForCommand('MATERIALS').category, 'edit');

  const ucsIcon = conceptHelpEntryForCommand('UCSICON');
  assert.ok(ucsIcon, 'the View > Interface UCS icon toggle has a Help row');
  assert.equal(ucsIcon.labelKey, 'draw.kind.ucsicon');
  assert.equal(ucsIcon.hintKey, 'draw.kind.ucsicon.hint');
  assert.equal(ucsIcon.icon, 'axes');
  assert.equal(ucsIcon.category, 'view');
  const ucsTool = conceptHelpEntryForCommand('UCS');
  assert.ok(ucsTool, 'the Construction UCS work-plane tool keeps its Help row');
  assert.equal(ucsTool.labelKey, 'concept.tool.axes');
  assert.equal(ucsTool.category, 'draw');

  const attributes = conceptHelpEntryForCommand('BATTMAN');
  assert.ok(attributes, 'Component Attributes has a Help row through its real BATTMAN command');
  assert.equal(attributes.labelKey, 'concept.tool.component_attributes');
  assert.equal(attributes.hintKey, 'concept.tool.component_attributes.hint');
  assert.equal(attributes.icon, 'properties');
  assert.equal(attributes.category, 'edit');

  for (const command of Object.values(CONCEPT_DEFAULT_SHORTCUTS)) {
    assert.ok(
      conceptHelpEntryForCommand(command),
      `${command} has a default binding but no help entry`,
    );
  }
});

test('the shared Zoom Window item has one real Help row with its own label, hint and icon', async () => {
  const rows = CONCEPT_HELP_ENTRIES.filter(entry => entry.command === 'ZOOM WINDOW');
  assert.equal(rows.length, 1, 'the toolbar, menu and top bar share one command row');
  const row = rows[0];
  assert.equal(conceptHelpEntryForCommand('ZOOM WINDOW'), row);
  assert.equal(conceptHelpEntryForCommand('zoom window'), row, 'lookup canonicalizes the token');
  assert.equal(row.labelKey, 'toolbar.zoom_window');
  assert.equal(row.hintKey, 'toolbar.zoom_window.hint');
  assert.equal(row.icon, 'zoomWindow');
  assert.equal(row.category, 'view');
  assert.equal(conceptHelpEntryForToolKey('draw.line'), conceptHelpEntryForCommand('LINE'));
  assert.equal(conceptHelpEntryForToolKey('zoom.window'), null, 'the instant zoom form starts no capture');

  const { en } = await catalogs();
  const tEn = localizer(en);
  assert.equal(tEn(row.labelKey), 'Zoom window');
  assert.match(tEn(row.hintKey), /2D only/i);
  const unbound = filterConceptHelpEntries(
    CONCEPT_HELP_ENTRIES, 'shortcuts', '', EMPTY_CONCEPT_SHORTCUT_OVERRIDES, tEn,
  );
  assert.equal(
    unbound.some(entry => entry.command === 'ZOOM WINDOW'),
    false,
    'no default key, so the shortcut view does not list it before the user binds one',
  );
  const found = filterConceptHelpEntries(
    CONCEPT_HELP_ENTRIES, 'all', 'zoom window', EMPTY_CONCEPT_SHORTCUT_OVERRIDES, tEn,
  );
  assert.ok(found.some(entry => entry.command === 'ZOOM WINDOW'));
});

test('categories and case-insensitive search filter the real entries and end in a neutral empty state', async () => {
  const { en, zh } = await catalogs();
  const tEn = localizer(en);
  const tZh = localizer(zh);
  const all = filterConceptHelpEntries(
    CONCEPT_HELP_ENTRIES, 'all', '', EMPTY_CONCEPT_SHORTCUT_OVERRIDES, tEn,
  );
  assert.equal(all.length, CONCEPT_HELP_ENTRIES.length);

  for (const id of ['draw', 'edit', 'view', 'file']) {
    const rows = filterConceptHelpEntries(
      CONCEPT_HELP_ENTRIES, id, '', EMPTY_CONCEPT_SHORTCUT_OVERRIDES, tEn,
    );
    assert.ok(rows.length > 0, `${id} has real rows`);
    assert.ok(rows.every(row => row.category === id));
  }

  const lower = filterConceptHelpEntries(
    CONCEPT_HELP_ENTRIES, 'all', 'line', EMPTY_CONCEPT_SHORTCUT_OVERRIDES, tEn,
  );
  const upper = filterConceptHelpEntries(
    CONCEPT_HELP_ENTRIES, 'all', 'LINE', EMPTY_CONCEPT_SHORTCUT_OVERRIDES, tEn,
  );
  assert.deepEqual(upper.map(entry => entry.command), lower.map(entry => entry.command));
  assert.ok(lower.some(entry => entry.command === 'LINE'));

  const zhRows = filterConceptHelpEntries(
    CONCEPT_HELP_ENTRIES, 'all', '直线', EMPTY_CONCEPT_SHORTCUT_OVERRIDES, tZh,
  );
  assert.ok(zhRows.some(entry => entry.command === 'LINE'), 'the localized label is searchable');

  const commandRows = filterConceptHelpEntries(
    CONCEPT_HELP_ENTRIES, 'all', 'hideobj', EMPTY_CONCEPT_SHORTCUT_OVERRIDES, tEn,
  );
  assert.ok(commandRows.some(entry => entry.command === 'HIDEOBJECTS'), 'the command token is searchable');

  const hintRows = filterConceptHelpEntries(
    CONCEPT_HELP_ENTRIES, 'all', 'click the start point', EMPTY_CONCEPT_SHORTCUT_OVERRIDES, tEn,
  );
  assert.ok(hintRows.some(entry => entry.command === 'LINE'), 'the real hint text is searchable');

  const empty = filterConceptHelpEntries(
    CONCEPT_HELP_ENTRIES, 'all', '__no_such_tool__', EMPTY_CONCEPT_SHORTCUT_OVERRIDES, tEn,
  );
  assert.deepEqual(empty, []);

  const crossTopic = filterConceptHelpEntries(
    CONCEPT_HELP_ENTRIES, 'draw', 'hideobj', EMPTY_CONCEPT_SHORTCUT_OVERRIDES, tEn,
  );
  assert.deepEqual(crossTopic, [], 'the selected category scopes the search');

  const shortcuts = filterConceptHelpEntries(
    CONCEPT_HELP_ENTRIES, 'shortcuts', '', EMPTY_CONCEPT_SHORTCUT_OVERRIDES, tEn,
  );
  assert.ok(shortcuts.some(entry => entry.command === 'LINE'));
  assert.ok(shortcuts.some(entry => entry.command === 'FIT'));
  assert.ok(shortcuts.every(entry => conceptHelpEntryShortcut(
    entry.command, EMPTY_CONCEPT_SHORTCUT_OVERRIDES,
  ) !== null));
  assert.equal(
    shortcuts.length,
    CONCEPT_HELP_ENTRIES.filter(entry => conceptHelpEntryShortcut(
      entry.command, EMPTY_CONCEPT_SHORTCUT_OVERRIDES,
    ) !== null).length,
  );
});

test('the shortcut view and detail pane follow defaults plus live overrides', () => {
  setConceptShortcutStorageForTests(fakeStorage());
  resetConceptShortcutStoreForTests();
  try {
    assert.equal(conceptHelpEntryShortcut('OFFSET', EMPTY_CONCEPT_SHORTCUT_OVERRIDES), 'F');
    assert.equal(conceptHelpEntryShortcut('FIT', EMPTY_CONCEPT_SHORTCUT_OVERRIDES), 'Shift+Z');
    assert.equal(conceptHelpEntryShortcut('NOT_A_COMMAND', EMPTY_CONCEPT_SHORTCUT_OVERRIDES), null);

    const before = filterConceptHelpEntries(
      CONCEPT_HELP_ENTRIES, 'shortcuts', '', shortcutOverridesSnapshot(), key => key,
    );
    assert.ok(before.some(entry => entry.command === 'OFFSET'));

    let calls = 0;
    const off = subscribeConceptShortcuts(() => { calls += 1; });
    try {
      assert.deepEqual(setShortcut('OFFSET', 'w'), { ok: true, changed: true, persisted: true });
      assert.ok(calls > 0, 'the shortcut store notifies the window');
      const custom = shortcutOverridesSnapshot();
      assert.deepEqual(custom, { OFFSET: 'w' });
      assert.equal(conceptHelpEntryShortcut('OFFSET', custom), 'W');
      const withCustom = filterConceptHelpEntries(
        CONCEPT_HELP_ENTRIES, 'shortcuts', '', custom, key => key,
      );
      assert.ok(withCustom.some(entry => entry.command === 'OFFSET'));

      assert.deepEqual(clearShortcut('LINE', 'l'), { ok: true, changed: true, persisted: true });
      const cleared = shortcutOverridesSnapshot();
      assert.deepEqual(cleared, { OFFSET: 'w', LINE: null });
      assert.equal(conceptHelpEntryShortcut('LINE', cleared), null, 'a disabled default leaves no key');
      const after = filterConceptHelpEntries(
        CONCEPT_HELP_ENTRIES, 'shortcuts', '', cleared, key => key,
      );
      assert.equal(after.some(entry => entry.command === 'LINE'), false);
      assert.ok(after.some(entry => entry.command === 'OFFSET'));
    } finally {
      off();
    }
  } finally {
    resetAllShortcuts();
    resetConceptShortcutStoreForTests();
    setConceptShortcutStorageForTests(undefined);
  }
});

test('Run Tool is gated by the shell and rides the one submit funnel', async () => {
  assert.equal(conceptHelpRunBlock('LINE', true, false, true), null);
  assert.equal(conceptHelpRunBlock('LINE', true, true, true), 'busy');
  assert.equal(conceptHelpRunBlock('LINE', false, false, false), 'no_document');
  assert.equal(conceptHelpRunBlock('LINE', false, false, true), 'unavailable');
  assert.equal(conceptHelpRunBlock('', true, false, true), 'unavailable');
  assert.equal(conceptHelpRunBlock(null, true, false, true), 'unavailable');

  const dialog = await readModule('domains/concept/ConceptHelpDialog.tsx');
  const hook = await readModule('domains/concept/useConceptHelpDialog.ts');
  assert.ok(hook.includes("import { useI18n, useShell } from '../../context.ts';"));
  assert.ok(hook.includes('const shell = useShell();'));
  assert.ok(hook.includes('shell.canCommand(selected.command)'));
  assert.equal(
    hook.split('shell.submitCommand(').length - 1,
    1,
    'the window has exactly one submit call',
  );
  assert.ok(hook.includes('shell.submitCommand(command)'));
  assert.ok(hook.includes('busy || shell.pending'));
  assert.ok(dialog.includes('disabled={block !== null}'));
  assert.ok(dialog.includes("t('concept.help.run_no_document')"));
  assert.ok(dialog.includes("t('concept.help.run_unavailable')"));
  assert.ok(hook.includes("t('concept.help.run_failed'"));
  assert.ok(hook.includes("reason instanceof Error ? reason.message : String(reason ?? '')"));
  assert.ok(hook.includes('await shell.submitCommand(command)'));
  assert.match(hook,
    /await shell\.submitCommand\(command\);[\s\S]*?if \(documentRef\.current !== documentAtStart\) \{\s*setBusy\(false\);\s*return;\s*\}\s*setBusy\(false\);\s*closeConceptHelpDialog\(\);/,
    'the same-document success path closes only after the stale guard');
  assert.ok(
    hook.indexOf('closeConceptHelpDialog();', hook.indexOf('await shell.submitCommand(command);'))
      > hook.indexOf('await shell.submitCommand(command);'),
    'close still follows the awaited command',
  );
  assert.match(hook, /catch \(reason\) \{[\s\S]{0,260}setError\([\s\S]{0,200}return;/);
  for (const source of [dialog, hook]) {
    assert.equal(source.includes('invoke('), false, 'no second host call');
    assert.equal(source.includes("'cad_command'"), false, 'no direct router command');
    assert.equal(source.includes('runCommand('), false);
    assert.equal(source.includes('runAction('), false);
  }
});

test('Help > Help Center opens the real chrome-local store and is no longer pending', async () => {
  closeConceptHelpDialog();
  assert.equal(conceptHelpDialogOpen(), false);
  let calls = 0;
  const off = subscribeConceptHelpDialog(() => { calls += 1; });
  openConceptHelpDialog();
  assert.equal(conceptHelpDialogOpen(), true);
  assert.equal(calls, 1);
  openConceptHelpDialog();
  assert.equal(calls, 1, 'opening an open window is a no-op');
  closeConceptHelpDialog();
  assert.equal(conceptHelpDialogOpen(), false);
  assert.equal(calls, 2);
  closeConceptHelpDialog();
  assert.equal(calls, 2, 'closing a closed window is a no-op');
  off();
  openConceptHelpDialog();
  assert.equal(calls, 2, 'unsubscribed listeners stop receiving notifications');
  closeConceptHelpDialog();

  const helpTab = CONCEPT_MENUS.find(entry => entry.id === 'help');
  assert.ok(helpTab);
  const rows = helpTab.panels.flatMap(panel => [...panel.items]);
  assert.deepEqual(rows.map(row => row.id), ['HELPCENTER', 'ABOUT', 'SHORTCUTS']);
  const row = rows[0];
  assert.equal(row.action, SHELL_ACTIONS.conceptHelp);
  assert.equal(row.action, 'conceptHelp');
  assert.equal(row.labelKey, 'concept.tool.help_center');
  assert.equal(row.pendingKey, undefined);
  assert.equal(row.command, undefined);
  assert.equal(row.standardView, undefined);
  for (const shared of [SHELL_ACTIONS.options, SHELL_ACTIONS.plugins, SHELL_ACTIONS.about]) {
    assert.notEqual(row.action, shared, 'the Help row uses its own concept-specific action');
  }
  assert.equal(typeof PANEL_ACTIONS.conceptHelp, 'function');
  PANEL_ACTIONS.conceptHelp();
  assert.equal(conceptHelpDialogOpen(), true);
  closeConceptHelpDialog();

  const fixture = JSON.parse(await readFile(CONCEPT_FIXTURE, 'utf8'));
  assert.deepEqual([...fixture.pendingTools].sort(), [
    'COLLABORATIONBAR',
    'COMPONENTOPTIONS',
    'EXTENSIONWAREHOUSE',
    'HIDDENGEOMETRY',
    'WAREHOUSE3D',
  ]);
  assert.equal(fixture.pendingTools.includes('HELPCENTER'), false);

  const host = await readModule('domains/concept/ConceptToolbarsDialog.tsx');
  assert.match(host, /import \{ ConceptHelpDialog \} from '\.\/ConceptHelpDialog\.tsx';/);
  assert.match(host, /<ConceptHelpDialog \/>/);

  const dialog = await readModule('domains/concept/ConceptHelpDialog.tsx');
  const hook = await readModule('domains/concept/useConceptHelpDialog.ts');
  assert.ok(dialog.includes('role="dialog"'));
  assert.ok(dialog.includes('aria-modal="true"'));
  assert.ok(dialog.includes('aria-labelledby="concept-help-title"'));
  assert.ok(dialog.includes("t('concept.tool.help_center')"));
  assert.ok(dialog.includes("aria-label={t('concept.help.close')}"));
  assert.ok(hook.includes("event.key !== 'Escape'"));
  assert.ok(hook.includes("window.addEventListener('keydown', onKeyDown, true)"));
  assert.ok(hook.includes('previous.focus()'));
  assert.ok(hook.includes('searchRef.current?.focus()'));
  assert.ok(dialog.includes("aria-label={t('concept.help.categories')}"));
  assert.ok(dialog.includes("aria-label={t('concept.help.search_label')}"));
  assert.ok(dialog.includes("aria-label={t('concept.help.results')}"));
  assert.ok(dialog.includes("t('concept.help.empty')"));
  assert.ok(dialog.includes('aria-pressed={isSelected}'));
  assert.ok(dialog.includes('aria-live="polite"'));
  assert.ok(dialog.includes('useSyncExternalStore('));
  assert.ok(hook.includes('useSyncExternalStore('));
  assert.ok(hook.includes('subscribeConceptShortcuts'));
  assert.ok(hook.includes('shortcutOverridesSnapshot'));
  assert.ok(dialog.includes('subscribeConceptHelpDialog'));
  assert.ok(dialog.includes('conceptHelpDialogOpen'));
  assert.ok(hook.includes('subscribeConceptHelpDialog'));
  assert.ok(hook.includes('conceptHelpDialogCommand'));
});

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
