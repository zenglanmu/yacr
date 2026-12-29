// The concept Preferences window, its draft/commit semantics and its menu wiring.
//
// The store side is exercised directly: open/close transitions, the Workspace
// draft (open reads live values, OK commits, Cancel/X/backdrop discard) and
// Reset Workspace's immediate reset + draft sync. The React window, the shell
// action table entries and the CSS metrics are source-checked because these
// suites run plain Node without a DOM. `panel-actions.ts` is read as text: it
// imports the Model Info dialog module that another lane adds, so this suite
// must not execute that module itself.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { readCatalog, readModule } from './helpers.ts';
import {
  closeConceptPreferencesDialog,
  conceptPreferencesDialogOpen,
  openConceptPreferencesDialog,
  subscribeConceptPreferencesDialog,
} from '../src/domains/concept/preferences-dialog.ts';
import {
  applyConceptPreferencesToolbarDraft,
  conceptPreferencesDraftDirty,
  conceptPreferencesDraftFrom,
  conceptPreferencesSettingsFrom,
  conceptPreferencesWrites,
  resetConceptWorkspace,
  withConceptPreferencesFontsDirOverride,
  withConceptPreferencesLargeToolIcons,
} from '../src/domains/concept/preferences-draft.ts';
import {
  conceptToolbarPrefsSnapshot,
  conceptToolbarVisible,
  resetConceptToolbarVisibility,
  setConceptToolbarLargeIcons,
  setConceptToolbarTooltips,
  setConceptToolbarVisible,
} from '../src/domains/concept/toolbar-prefs.ts';
import {
  conceptTrayLayoutSnapshot,
  resetConceptTrayPanels,
  setConceptTrayPanelVisible,
} from '../src/domains/concept/tray-layout.ts';
import { CONCEPT_SHORTCUTS } from '../src/domains/concept/shortcuts.ts';
import { CONCEPT_PREFERENCES_SHORTCUTS } from '../src/domains/concept/preferences-shortcuts.ts';
import { CONCEPT_MENUS } from '../src/domains/concept/menus.ts';
import { SHELL_ACTIONS } from '../src/ribbon/actions.ts';
import { BANNED, FIXTURE, NO_SETTINGS, fixture, restoreDefaults } from "./open-flag-notifies.ts";

test('the Preferences window keeps its official page order and live Workspace wiring', async () => {
  const fx = await fixture();
  const source = await readModule('domains/concept/ConceptPreferencesDialog.tsx');
  const hook = await readModule('domains/concept/useConceptPreferencesDialog.ts');
  const pageContent = await readModule('domains/concept/ConceptPreferencesPageContent.tsx');
  const chrome = await readModule('domains/concept/ConceptPreferencesChrome.tsx');
  assert.match(source, /export function ConceptPreferencesDialog\(\)/);
  assert.match(source, /if \(!open\) return null;/);
  assert.doesNotMatch(source, /createPortal/, 'the window host owns the portal');
  assert.match(source, /role="dialog"/);
  assert.match(source, /aria-modal="true"/);
  assert.match(source, /aria-labelledby="concept-preferences-title"/);
  assert.match(hook, /event\.key !== 'Escape'/);
  assert.match(hook, /event\.stopPropagation\(\)/);
  assert.match(hook, /closeConceptPreferencesDialog\(\)/);
  assert.match(hook, /pageRefs\.current\[page\]\?\.focus\(\)/);
  assert.match(hook, /previous\.isConnected\) previous\.focus\(\)/);
  assert.doesNotMatch(source, /\[page, setPage\] = useState/, 'the selected page is store-driven so deep links update an open window');
  assert.doesNotMatch(hook, /\[page, setPage\] = useState/, 'the selected page is store-driven so deep links update an open window');
  assert.match(source, /onSelect=\{selectConceptPreferencesPage\}/);
  assert.match(chrome, /onSelect\(entry\.id\)/);
  assert.match(hook, /applyConceptPreferencesToolbarDraft\(draft\)/);
  assert.match(hook, /setDraft\(current => resetConceptWorkspace\(current\)\)/);
  assert.match(hook, /withConceptPreferencesLargeToolIcons\(current, value\)/);
  assert.match(pageContent, /import \{ ConceptPreferencesGraphicsPage \} from '\.\/ConceptPreferencesGraphicsPage\.tsx';/);
  assert.match(pageContent, /<ConceptPreferencesGraphicsPage/);
  assert.match(pageContent, /onWgpuBackend=\{controls\.onWgpuBackend\}/);
  assert.match(pageContent, /onMsaaMode=\{controls\.onMsaaMode\}/);
  assert.match(hook, /withConceptPreferencesWgpuBackend\(current, value\)/);
  assert.match(hook, /withConceptPreferencesMsaaMode\(current, value\)/);
  assert.match(hook, /import \{ canPickDirectory \} from '\.\.\/\.\.\/options\/fonts-dir\.ts';/);
  assert.match(hook, /const canPick = canPickDirectory\(shell\);/);
  assert.match(pageContent, /<ConceptPreferencesFilesPage[\s\S]*?canPick=\{controls\.canPick\}[\s\S]*?onFontsDirOverride=\{controls\.onFontsDirOverride\}/);
  assert.match(hook, /onFontsDirOverride: value => setDraft\(current => withConceptPreferencesFontsDirOverride\(current, value\)\)/);
  assert.match(hook, /fontsDir: null,\s*\n\s*fontsDirOverride: null,\s*\n\s*fontsDirMissing: false,/);
  const confirm = hook.slice(hook.indexOf('async function confirm'), hook.indexOf('function resetWorkspace'));
  assert.match(confirm, /if \(result\.kind !== 'accepted'\)[\s\S]*?setError\(t\('concept\.preferences\.error\.write_failed', \{ reason: result\.code \}\)\);[\s\S]*?return;/);
  assert.match(confirm, /if \(settled\.kind !== 'ok'\)[\s\S]*?setError\(t\('concept\.preferences\.error\.confirm_failed', \{ reason \}\)\);[\s\S]*?return;/);
  assert.match(confirm, /const next = conceptPreferencesSettingsFrom\(settled\.settings\);/);
  assert.match(confirm, /setDraft\(current => withConceptPreferencesSettings\(current, next\)\);/);
  assert.doesNotMatch(confirm, /writeSetting\(invoke, ['"]fontsDirOverride['"]/);
  assert.match(source, /onClose=\{closeConceptPreferencesDialog\}/, 'the title-bar X discards the draft');
  assert.match(source, /onCancel=\{closeConceptPreferencesDialog\}/, 'Cancel discards the draft');
  assert.match(source, /import \{ useConceptPreferencesDialog \} from '\.\/useConceptPreferencesDialog\.ts';/);
  assert.match(source, /useConceptPreferencesDialog\(\)/);
  assert.match(chrome, /onClick=\{onClose\}/);
  assert.match(chrome, /onClick=\{onCancel\}/);
  assert.match(chrome, /concept\.preferences\.pages_label/);

  const pageIds = [...hook.matchAll(/labelKey: 'concept\.preferences\.page\.([a-z]+)'/g)].map(match => match[1]);
  assert.deepEqual(pageIds, fx.pages, 'the sidebar follows the documented category order');
  for (const page of fx.tallPages) {
    assert.match(hook, new RegExp(`id: '${page}'[^}]*tall: true`), `${page} uses the tall window`);
  }

  // The Shortcuts page is its own component with real add/clear/reset wiring.
  assert.match(pageContent, /import \{ ConceptShortcutsPage \} from '\.\/ConceptShortcutsPage\.tsx';/);
  assert.match(pageContent, /case 'shortcuts': return <ConceptShortcutsPage t=\{t\} \/>;/);
  assert.match(hook, /dataset\.shortcutCapture === 'true'/);
  const shortcuts = await readModule('domains/concept/ConceptShortcutsPage.tsx');
  const side = await readModule('domains/concept/ShortcutsSidePanel.tsx');
  assert.match(side, /placeholder=\{t\('concept\.preferences\.shortcuts\.add_shortcut'\)\}/);
  assert.match(side, /concept\.preferences\.shortcuts\.reset_all/);
  assert.match(shortcuts, /CONCEPT_SHORTCUT_FUNCTIONS\.filter/);
  assert.match(shortcuts, /setShortcut\(selectedCommand, key\)/);
  assert.match(shortcuts, /clearShortcut\(selectedCommand, activeKey\)/);
  assert.match(shortcuts, /resetAllShortcuts\(\)/);
  assert.match(side, /role="alert"/);
  assert.match(shortcuts, /event\.key === 'Escape'/);
  assert.doesNotMatch(shortcuts, /invoke\(|cad_command/);
});

test('the Shortcuts rows mirror the real key table in default order', async () => {
  const rows = CONCEPT_PREFERENCES_SHORTCUTS;
  assert.deepEqual(rows.map(row => row.keys === '' ? 'space' : row.keys), [
    'space', 'B', 'E', 'L', 'R', 'C', 'A', 'M', 'P', 'Q', 'S', 'F', 'T', 'O', 'H', 'Z', 'Shift+Z', 'G',
  ]);
  const select = rows.find(row => row.id === 'select');
  assert.equal(select?.command, null);
  assert.equal(select?.keysKey, 'concept.preferences.shortcuts.key_space');
  const fit = rows.find(row => row.id === 'fit');
  assert.equal(fit?.command, 'FIT');
  assert.equal(fit?.keys, 'Shift+Z');
  for (const row of rows) {
    if (row.keys.length === 1) {
      assert.equal(row.command, CONCEPT_SHORTCUTS[row.keys.toLowerCase()], `${row.keys} mirrors the real table`);
    }
  }
  for (const locale of ['zh-CN', 'en']) {
    const catalog = await readCatalog(locale);
    for (const row of rows) {
      assert.ok(catalog[row.labelKey], `${locale} is missing ${row.labelKey}`);
      if (row.keysKey) assert.ok(catalog[row.keysKey], `${locale} is missing ${row.keysKey}`);
    }
  }
});

test('new concept.preferences catalog keys are bilingual, unbranded and complete', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  const zhKeys = Object.keys(zh).filter(key => key.startsWith('concept.preferences.')).sort();
  const enKeys = Object.keys(en).filter(key => key.startsWith('concept.preferences.')).sort();
  assert.deepEqual(zhKeys, enKeys, 'the two catalogs carry the same Preferences keys');
  assert.ok(zhKeys.length >= 100, `only ${zhKeys.length} Preferences keys were found`);

  assert.equal(zh['concept.preferences.title'], '首选项');
  assert.equal(en['concept.preferences.title'], 'Preferences');
  assert.equal(zh['concept.preferences.unavailable'], '此设置不可用');
  assert.equal(en['concept.preferences.unavailable'], 'Unavailable');
  assert.equal(zh['concept.preferences.menu_preferences'], '首选项');
  assert.equal(en['concept.preferences.menu_preferences'], 'Preferences');
  assert.equal(zh['concept.preferences.model_info'], '模型信息');
  assert.equal(en['concept.preferences.model_info'], 'Model Info');

  for (const key of zhKeys) {
    assert.ok(zh[key].trim().length > 0, `zh-CN ${key} is empty`);
    assert.ok(en[key].trim().length > 0, `en ${key} is empty`);
    assert.doesNotMatch(zh[key], BANNED, `zh-CN ${key} uses forbidden wording`);
    assert.doesNotMatch(en[key], BANNED, `en ${key} uses forbidden wording`);
  }
  for (const page of ['accessibility', 'applications', 'compatibility', 'drawing', 'files', 'general', 'graphics', 'shortcuts', 'template', 'workspace']) {
    assert.ok(zh[`concept.preferences.page.${page}`], `zh-CN page ${page} exists`);
    assert.ok(en[`concept.preferences.page.${page}`], `en page ${page} exists`);
  }
});

test('the new Preferences files avoid product branding and development wording', async () => {
  for (const file of [
    'domains/concept/preferences-dialog.ts',
    'domains/concept/preferences-draft.ts',
    'domains/concept/preferences-draft-settings.ts',
    'domains/concept/preferences-draft-defaults.ts',
    'domains/concept/preferences-draft-pointer.ts',
    'domains/concept/preferences-draft-transitions.ts',
    'domains/concept/preferences-files.ts',
    'domains/concept/preferences-settings.ts',
    'domains/concept/preferences-shortcuts.ts',
    'domains/concept/ConceptPreferencesDialog.tsx',
    'domains/concept/useConceptPreferencesDialog.ts',
    'domains/concept/ConceptPreferencesPageContent.tsx',
    'domains/concept/ConceptPreferencesChrome.tsx',
    'domains/concept/ConceptPreferencesGeneralPage.tsx',
    'domains/concept/ConceptPreferencesStaticPages.tsx',
    'domains/concept/ConceptPreferencesGraphicsPage.tsx',
    'domains/concept/ConceptPreferencesDrawingPage.tsx',
    'domains/concept/DrawingPreferencesGrid.tsx',
    'domains/concept/DrawingPreferencesHelpers.tsx',
    'domains/concept/DrawingPreferencesSelection.tsx',
    'domains/concept/DrawingPreferencesPointer.tsx',
    'domains/concept/ConceptPreferencesFilesPage.tsx',
    'domains/concept/FilesExportDefaultsGroup.tsx',
    'domains/concept/FilesImportDefaultsGroup.tsx',
    'domains/concept/ConceptShortcutsPage.tsx',
    'domains/concept/ShortcutsCommandList.tsx',
    'domains/concept/ShortcutsSidePanel.tsx',
    'domains/concept/shortcut-defaults.ts',
    'domains/concept/shortcut-commands.ts',
    'domains/concept/shortcut-overrides.ts',
    'domains/concept/concept-preferences.css',
  ]) {
    const source = await readModule(file);
    assert.doesNotMatch(source, BANNED, `${file} contains wording that must stay out of the UI`);
  }
});

test('the Preferences window uses the measured desktop geometry and colors', async () => {
  const fx = await fixture();
  const css = await readModule('domains/concept/concept-preferences.css');

  assert.match(css, new RegExp(`width:\\s*min\\(${fx.window.width}px, calc\\(100vw - 32px\\)\\)`));
  assert.match(css, new RegExp(`\\.concept-preferences \\{[^}]*?height:\\s*${fx.window.height}px`));
  assert.match(css, new RegExp(`\\.concept-preferences--tall \\{[^}]*?height:\\s*${fx.window.tallHeight}px`));
  assert.match(css, new RegExp(`border:\\s*1px solid ${fx.borders.window}`));

  assert.match(css, new RegExp(`\\.concept-preferences__titlebar \\{[^}]*?height:\\s*${fx.title.height}px[^}]*?background:\\s*${fx.title.background}`));
  assert.match(css, new RegExp(`\\.concept-preferences__title \\{[^}]*?color:\\s*${fx.title.text}`));
  assert.match(css, new RegExp(`\\.concept-preferences__title-icon \\{[^}]*?color:\\s*${fx.title.icon}`));
  assert.match(css, new RegExp(`background:\\s*${fx.backgrounds.client}`));

  assert.match(css, new RegExp(`\\.concept-preferences__sidebar \\{[^}]*?width:\\s*${fx.sidebar.width}px`));
  assert.match(css, new RegExp(`border-right:\\s*1px solid ${fx.borders.divider}`));
  assert.match(css, new RegExp(`\\.concept-preferences__page \\{[^}]*?height:\\s*${fx.sidebar.rowHeight}px`));
  assert.match(css, new RegExp(`\\.concept-preferences__page\\.is-selected \\{[^}]*?background:\\s*${fx.backgrounds.sidebarSelected}`));
  assert.match(css, new RegExp(`\\.concept-preferences__group-title \\{[^}]*?border-bottom:\\s*1px solid ${fx.borders.groupRule}`));

  assert.match(css, new RegExp(`\\.concept-preferences__button \\{[^}]*?height:\\s*${fx.footer.buttonHeight}px[^}]*?border:\\s*1px solid ${fx.button.border}[^}]*?background:\\s*${fx.button.background}`));
  assert.match(css, new RegExp(`\\.concept-preferences__button:disabled \\{[^}]*?background:\\s*${fx.button.disabledBackground}[^}]*?border-color:\\s*${fx.button.disabledBorder}[^}]*?color:\\s*${fx.button.disabledText}`));
  assert.match(css, new RegExp(`\\.concept-preferences__button--default \\{[^}]*?width:\\s*${fx.footer.buttonWidth}px[^}]*?border-color:\\s*${fx.button.defaultBorder}`));
  assert.match(css, new RegExp(`\\.concept-preferences__footer \\.concept-preferences__button \\{[^}]*?width:\\s*${fx.footer.buttonWidth}px`));
  assert.match(css, new RegExp(`\\.concept-preferences__footer \\{[^}]*?gap:\\s*${fx.footer.flexGap}px`));
  assert.match(css, new RegExp(`\\.concept-preferences__button--cancel \\{[^}]*?margin-left:\\s*${fx.footer.cancelMarginLeft}px`));

  assert.match(css, new RegExp(`\\.concept-preferences__list \\{[^}]*?height:\\s*${fx.list.height}px`));
  assert.match(css, new RegExp(`\\.concept-preferences__list-row \\{[^}]*?height:\\s*${fx.list.rowHeight}px`));
  assert.match(css, new RegExp(`\\.concept-preferences__check \\{[^}]*?width:\\s*13px[^}]*?height:\\s*13px`));
});
