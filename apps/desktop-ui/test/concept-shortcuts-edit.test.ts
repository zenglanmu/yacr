// Editable concept shortcuts: default preservation, the chrome-local override
// store, persistence, key resolution, the Preferences page wiring and the
// bilingual catalogs. Plain Node: no DOM, source checks are text scans.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { readCatalog, readModule } from './helpers.ts';
import {
  CONCEPT_SHORTCUTS,
  CONCEPT_SHIFTED_SHORTCUTS,
  CONCEPT_DEFAULT_SHORTCUTS,
  defaultCommandForKey,
  defaultKeyForCommand,
} from '../src/domains/concept/shortcut-defaults.ts';
import {
  CONCEPT_SHORTCUT_COMMANDS,
  isBindableConceptCommand,
} from '../src/domains/concept/shortcut-commands.ts';
import {
  CONCEPT_SHORTCUTS_STORAGE_KEY,
  activeShortcutForCommand,
  addShortcut,
  clearShortcut,
  loadConceptShortcutOverrides,
  normalizeShortcutKey,
  parseConceptShortcutOverrides,
  resetAllShortcuts,
  resetConceptShortcutStoreForTests,
  saveConceptShortcutOverrides,
  setConceptShortcutStorageForTests,
  setShortcut,
  shortcutCommandForKey,
  shortcutKeyFromEvent,
  shortcutOverridesSnapshot,
  subscribeConceptShortcuts,
} from '../src/domains/concept/shortcut-overrides.ts';
import { conceptShortcut } from '../src/domains/concept/shortcuts.ts';
import {
  CONCEPT_PREFERENCES_SHORTCUTS,
  CONCEPT_SHORTCUT_FUNCTIONS,
} from '../src/domains/concept/preferences-shortcuts.ts';
import { commandAllowedInDomain } from '../src/commands/command-domains.ts';
import { BANNED, FIXTURE, fakeStorage, freshStore, silence } from "./table-stays.ts";

test('the Shortcuts CSS keeps the measured fixture and styles the new states', async () => {
  const fixture = JSON.parse(await readFile(
    new URL('./fixtures/sketchup-2026-preferences-dialog.json', import.meta.url),
    'utf8',
  ));
  const css = await readModule('domains/concept/concept-preferences.css');
  assert.match(css, new RegExp(`\\.concept-preferences__list \\{[^}]*?height:\\s*${fixture.list.height}px`));
  assert.match(css, new RegExp(`\\.concept-preferences__list-row \\{[^}]*?height:\\s*${fixture.list.rowHeight}px`));
  assert.match(css, /\.concept-preferences__shortcut-add \.concept-preferences__input\.is-capturing \{/);
  assert.match(css, /\.concept-preferences__shortcut-error \{/);
  assert.match(css, /\.concept-preferences__assigned-empty \{/);
  assert.doesNotMatch(css, BANNED);
});

test('the new shortcuts catalogs are bilingual, complete and unbranded', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  const keys = [
    'press_key', 'capture_hint', 'error_conflict', 'error_invalid_key',
    'error_unknown_function', 'no_command_hint', 'none', 'clear_custom_hint',
  ];
  for (const suffix of keys) {
    const key = `concept.preferences.shortcuts.${suffix}`;
    assert.ok(zh[key], `zh-CN is missing ${key}`);
    assert.ok(en[key], `en is missing ${key}`);
    assert.ok(zh[key].trim().length > 0, `zh-CN ${key} is empty`);
    assert.ok(en[key].trim().length > 0, `en ${key} is empty`);
    assert.doesNotMatch(zh[key], BANNED, `zh-CN ${key}`);
    assert.doesNotMatch(en[key], BANNED, `en ${key}`);
  }
  const zhShortcutKeys = Object.keys(zh).filter(key => key.startsWith('concept.preferences.shortcuts.')).sort();
  const enShortcutKeys = Object.keys(en).filter(key => key.startsWith('concept.preferences.shortcuts.')).sort();
  assert.deepEqual(zhShortcutKeys, enShortcutKeys);
});

test('the edited shortcut files avoid product branding and development wording', async () => {
  for (const file of [
    'domains/concept/shortcuts.ts',
    'domains/concept/shortcut-defaults.ts',
    'domains/concept/shortcut-commands.ts',
    'domains/concept/shortcut-overrides.ts',
    'domains/concept/preferences-shortcuts.ts',
    'domains/concept/ConceptShortcutsPage.tsx',
    'domains/concept/ShortcutsCommandList.tsx',
    'domains/concept/ShortcutsSidePanel.tsx',
    'domains/concept/ConceptPreferencesDialog.tsx',
    'domains/concept/useConceptPreferencesDialog.ts',
    'domains/concept/ConceptPreferencesPageContent.tsx',
    'domains/concept/ConceptPreferencesChrome.tsx',
    'domains/concept/ConceptPreferencesGeneralPage.tsx',
    'domains/concept/ConceptShortcuts.tsx',
  ]) {
    const source = await readModule(file);
    assert.doesNotMatch(source, BANNED, `${file} contains forbidden wording`);
  }
});
