// Concept menu real entries for Shortcuts and Extension Manager (round 130).
//
// Shortcuts opens the existing Preferences window directly on its Shortcuts
// page; Extension Manager reuses the shared Options dialog's Plugins page.
// Store transitions are exercised directly, the menu table is resolved through
// the real action maps, and the entry points are proven against the same
// stores the app uses (no DOM is available in these suites).
import test from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import {
  CONCEPT_PREFERENCES_PAGE_IDS,
  DEFAULT_CONCEPT_PREFERENCES_PAGE,
  closeConceptPreferencesDialog,
  conceptPreferencesDialogOpen,
  conceptPreferencesDialogPage,
  openConceptPreferencesDialog,
  resolveConceptPreferencesPageId,
  selectConceptPreferencesPage,
  subscribeConceptPreferencesDialog,
} from '../src/domains/concept/preferences-dialog.ts';
import { CONCEPT_MENUS } from '../src/domains/concept/menus.ts';
import { SHELL_ACTIONS } from '../src/ribbon/actions.ts';
import { PANEL_ACTIONS } from '../src/chrome/panel-actions.ts';
import { openOptionsDialog } from '../src/options/open-options.ts';
import { resetOptionsTabForTests, takeOptionsTab } from '../src/options/options.ts';
import { readModule, readShellSource } from './helpers.ts';

const FIXTURE = new URL('./fixtures/sketchup-2026-preferences-dialog.json', import.meta.url);

function reset() {
  closeConceptPreferencesDialog();
}

function menuItem(tabId, id) {
  const tab = CONCEPT_MENUS.find(entry => entry.id === tabId);
  assert.ok(tab, `missing menu ${tabId}`);
  const found = tab.panels.flatMap(panel => [...panel.items]).find(entry => entry.id === id);
  assert.ok(found, `missing ${tabId} row ${id}`);
  return found;
}

test('the page tokens match the dialog sidebar order and the fixture', async () => {
  assert.deepEqual([...CONCEPT_PREFERENCES_PAGE_IDS], [
    'accessibility', 'applications', 'compatibility', 'drawing', 'files',
    'general', 'graphics', 'shortcuts', 'template', 'workspace',
  ]);
  assert.equal(DEFAULT_CONCEPT_PREFERENCES_PAGE, 'general');
  assert.ok(CONCEPT_PREFERENCES_PAGE_IDS.includes(DEFAULT_CONCEPT_PREFERENCES_PAGE));

  const source = await readModule('domains/concept/ConceptPreferencesDialog.tsx');
  const hook = await readModule('domains/concept/useConceptPreferencesDialog.ts');
  const pageIds = [...hook.matchAll(/labelKey: 'concept\.preferences\.page\.([a-z]+)'/g)].map(match => match[1]);
  assert.deepEqual(pageIds, [...CONCEPT_PREFERENCES_PAGE_IDS], 'store tokens and sidebar order stay identical');

  const fixture = JSON.parse(await readFile(FIXTURE, 'utf8'));
  assert.deepEqual([...CONCEPT_PREFERENCES_PAGE_IDS], fixture.pages);
});

test('deep-link tokens resolve only against the real sidebar page ids', () => {
  for (const id of CONCEPT_PREFERENCES_PAGE_IDS) {
    assert.equal(resolveConceptPreferencesPageId(id), id);
  }
  for (const bad of [
    '', 'General', 'SHORTCUTS', 'general ', 'model_info', null, undefined, 42, {}, [], true,
    '__proto__', 'constructor', 'toString',
  ]) {
    assert.equal(resolveConceptPreferencesPageId(bad), null, `${String(bad)} must not resolve`);
  }
});

test('Preferences deep links open, update an open window and reset on close', () => {
  reset();
  assert.equal(conceptPreferencesDialogOpen(), false);
  assert.equal(conceptPreferencesDialogPage(), 'general');

  const seen = [];
  const off = subscribeConceptPreferencesDialog(() => {
    seen.push([conceptPreferencesDialogOpen(), conceptPreferencesDialogPage()]);
  });

  // A plain open keeps the General start page; a repeat plain open is silent.
  openConceptPreferencesDialog();
  assert.equal(conceptPreferencesDialogOpen(), true);
  assert.equal(conceptPreferencesDialogPage(), 'general');
  openConceptPreferencesDialog();
  assert.deepEqual(seen, [[true, 'general']], 'a repeat plain open does not notify');

  // A valid deep link updates the open window once.
  openConceptPreferencesDialog('shortcuts');
  assert.equal(conceptPreferencesDialogPage(), 'shortcuts');
  assert.equal(seen.length, 2);
  assert.deepEqual(seen[1], [true, 'shortcuts']);

  // Same page again, an unknown token and no argument keep the current page silently.
  openConceptPreferencesDialog('shortcuts');
  openConceptPreferencesDialog('bogus');
  openConceptPreferencesDialog(undefined);
  assert.equal(conceptPreferencesDialogPage(), 'shortcuts');
  assert.equal(seen.length, 2, 'no notification without a real change');

  // Sidebar selection follows the same store; unknown tokens are ignored while open.
  selectConceptPreferencesPage('workspace');
  assert.equal(conceptPreferencesDialogPage(), 'workspace');
  assert.equal(seen.length, 3);
  selectConceptPreferencesPage('workspace');
  selectConceptPreferencesPage('bogus');
  selectConceptPreferencesPage(42);
  assert.equal(conceptPreferencesDialogPage(), 'workspace');
  assert.equal(seen.length, 3);

  // Closing returns to General once; a repeat close is silent.
  closeConceptPreferencesDialog();
  assert.equal(conceptPreferencesDialogOpen(), false);
  assert.equal(conceptPreferencesDialogPage(), 'general');
  assert.equal(seen.length, 4);
  closeConceptPreferencesDialog();
  assert.equal(seen.length, 4);

  // A fresh deep link starts on its page; an unknown one falls back to General.
  openConceptPreferencesDialog('applications');
  assert.deepEqual([conceptPreferencesDialogOpen(), conceptPreferencesDialogPage()], [true, 'applications']);
  closeConceptPreferencesDialog();
  assert.equal(seen.length, 6);
  openConceptPreferencesDialog('bogus');
  assert.deepEqual([conceptPreferencesDialogOpen(), conceptPreferencesDialogPage()], [true, 'general']);
  assert.equal(seen.length, 7);
  closeConceptPreferencesDialog();
  assert.equal(seen.length, 8);

  // Selecting while closed does nothing.
  selectConceptPreferencesPage('shortcuts');
  assert.equal(conceptPreferencesDialogOpen(), false);
  assert.equal(conceptPreferencesDialogPage(), 'general');
  assert.equal(seen.length, 8);

  off();
  openConceptPreferencesDialog('shortcuts');
  assert.equal(seen.length, 8, 'unsubscribed listeners stop receiving notifications');
  closeConceptPreferencesDialog();
  assert.equal(seen.length, 8);
});

test('Help > Shortcuts is a live row that opens the real Preferences window on its Shortcuts page', () => {
  reset();
  const row = menuItem('help', 'SHORTCUTS');
  assert.equal(row.action, SHELL_ACTIONS.conceptShortcuts);
  assert.equal(row.command, undefined);
  assert.equal(row.standardView, undefined);
  assert.equal(row.pendingKey, undefined);
  assert.equal(row.labelKey, 'concept.tool.shortcuts');
  assert.equal(SHELL_ACTIONS.conceptShortcuts, 'conceptShortcuts');
  assert.equal(typeof PANEL_ACTIONS.conceptShortcuts, 'function');

  PANEL_ACTIONS.conceptShortcuts();
  assert.equal(conceptPreferencesDialogOpen(), true);
  assert.equal(conceptPreferencesDialogPage(), 'shortcuts');

  // Reopening on the same page is silent; the plain entry keeps the current page.
  openConceptPreferencesDialog();
  assert.equal(conceptPreferencesDialogPage(), 'shortcuts');
  closeConceptPreferencesDialog();
});

test('the Preferences window follows the store page instead of local page state', async () => {
  const source = await readModule('domains/concept/ConceptPreferencesDialog.tsx');
  const hook = await readModule('domains/concept/useConceptPreferencesDialog.ts');
  const pageContent = await readModule('domains/concept/ConceptPreferencesPageContent.tsx');
  const chrome = await readModule('domains/concept/ConceptPreferencesChrome.tsx');
  assert.ok(hook.includes('conceptPreferencesDialogPage'));
  assert.ok(hook.includes('subscribeConceptPreferencesDialog'));
  assert.ok(source.includes('onSelect={selectConceptPreferencesPage}'));
  assert.ok(chrome.includes('onSelect(entry.id)'));
  assert.ok(hook.includes('pageRefs.current[page]?.focus()'));
  assert.equal(source.includes('useState<PageId>'), false);
  assert.equal(hook.includes('useState<PageId>'), false);

  const shortcuts = await readModule('domains/concept/ConceptShortcutsPage.tsx');
  assert.ok(shortcuts.includes('setShortcut(selectedCommand, key)'), 'the Shortcuts page is the real editor');
  assert.ok(pageContent.includes("case 'shortcuts': return <ConceptShortcutsPage t={t} />;"));
});

test('Extensions > Extension Manager opens the shared Plugins page and is no longer pending', async () => {
  const row = menuItem('extensions', 'EXTENSIONMANAGER');
  assert.equal(row.action, SHELL_ACTIONS.conceptExtensionManager);
  assert.equal(row.action, 'conceptExtensionManager');
  assert.notEqual(row.action, SHELL_ACTIONS.plugins, 'the shared File action is not copied into Extensions');
  assert.equal(row.command, undefined);
  assert.equal(row.standardView, undefined);
  assert.equal(row.pendingKey, undefined);
  assert.equal(row.labelKey, 'concept.tool.extension_manager');

  // File > Plugins keeps its shared token; no second plugin manager is introduced.
  const filePlugins = menuItem('file', 'plugins');
  assert.equal(filePlugins.action, SHELL_ACTIONS.plugins);

  const shell = await readShellSource();
  assert.ok(shell.includes("action === 'plugins'"));
  const branchAt = shell.indexOf("action === 'conceptExtensionManager'");
  assert.ok(branchAt > 0, 'the concept token has its own runAction branch');
  assert.ok(
    shell.slice(branchAt, branchAt + 300).includes("openOptionsDialog(requestOpenPopup, 'plugins')"),
    'the concept token opens the shared Options Plugins page',
  );
  assert.equal(shell.includes("requestOpenPopup('plugins')"), false);

  const opener = await readModule('options/open-options.ts');
  assert.ok(opener.includes('requestOptionsTab(tab);'));
  assert.ok(opener.includes("requestOpenPopup('options')"));

  // The token opens the one existing Options popup on the real Plugins page.
  resetOptionsTabForTests();
  let requested = 0;
  openOptionsDialog(() => { requested += 1; }, 'plugins');
  assert.equal(requested, 1, 'the shared popup is requested once');
  assert.equal(takeOptionsTab(), 'plugins', 'the Plugins page handoff is real');
  resetOptionsTabForTests();

  const dialog = await readModule('components/OptionsDialog.tsx');
  assert.ok(dialog.includes('const requested = resolveOptionsTabId(takeOptionsTab());'));
  assert.ok(dialog.includes('<OptionsPlugins />'), 'the Plugins page renders the real plugin manager');
});
