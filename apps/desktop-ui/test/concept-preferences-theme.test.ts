// Preferences > Workspace real interface-theme choice.
//
// `theme` is the one root preference shared with Options > Display and the
// Styles panel's theme switch. The Workspace select reads the real `theme`
// (`dark`/`light`) from `cad_settings`, stages the choice in the Preferences
// draft, writes only a changed key through the single `cad_set_setting` seam,
// and applies the confirmed value through the theme module. The pure helper
// contracts are exercised directly; the React wiring is source-checked because
// these suites run plain Node without a DOM.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import {
  THEME_SETTING,
  THEME_SETTING_CHOICES,
  conceptPreferencesDraftDirty,
  conceptPreferencesDraftFrom,
  conceptPreferencesSettingsFrom,
  conceptPreferencesWrites,
  isTheme,
  resetConceptWorkspace,
  withConceptPreferencesSettings,
  withConceptPreferencesTheme,
} from '../src/domains/concept/preferences-draft.ts';
import {
  conceptPreferenceWriteVisible,
  settleConceptPreferencesSettings,
} from '../src/domains/concept/preferences-settings.ts';
import { writeSetting } from '../src/options/options.ts';
import { OPTIONS_FIELDS, THEME_CHOICES } from '../src/options/options-tables.ts';
import {
  conceptToolbarPrefsSnapshot,
  resetConceptToolbarVisibility,
  setConceptToolbarLargeIcons,
  setConceptToolbarTooltips,
} from '../src/domains/concept/toolbar-prefs.ts';

const TOOLBAR = Object.freeze({ hidden: [], largeIcons: false, tooltips: true });
const BANNED = /SketchUp|Trimble|2026|2027|未建模|尚未实现|pending|not implemented|\bADR\b|\bcontract\b|\bstub\b|参考实现/i;

function snapshot(overrides = {}) {
  return Object.freeze({
    recoveryInterval: 90,
    zoomWheel: false,
    formatNoticeEnabled: true,
    supportFileSearchPaths: ['/opt/a'],
    grid: true,
    crosshairPercent: 60,
    pickboxSize: 12,
    navbarVisible: true,
    viewCubeIn2d: true,
    viewCubeIn3d: true,
    wgpu_backend: 'auto',
    msaaMode: '4x',
    theme: 'dark',
    ...overrides,
  });
}

function settingsOf(overrides = {}) {
  return conceptPreferencesSettingsFrom(snapshot(overrides));
}

function draftOf(overrides = {}) {
  return conceptPreferencesDraftFrom(settingsOf(overrides), TOOLBAR);
}

function restoreDefaults() {
  resetConceptToolbarVisibility();
  setConceptToolbarLargeIcons(false);
  setConceptToolbarTooltips(true);
}

test('the interface theme reads the real root theme key with a strict token list', () => {
  assert.equal(THEME_SETTING, 'theme');
  assert.deepEqual(THEME_CHOICES, ['dark', 'light']);
  assert.deepEqual(THEME_SETTING_CHOICES, THEME_CHOICES);

  // The Options table and this page share one root setting, one write key and
  // one closed token pair.
  const row = OPTIONS_FIELDS.find(field => field.id === 'theme');
  assert.ok(row, 'the Options theme row exists');
  assert.equal(row.kind, 'select');
  assert.equal(row.wire, 'theme');
  assert.equal(row.key, 'theme');
  assert.equal(row.choiceKeyPrefix, 'options.theme');
  assert.equal(row.labelKey, 'options.field.theme');
  assert.equal(row.helpKey, 'options.help.theme');
  assert.deepEqual(row.choices, THEME_CHOICES);

  for (const token of THEME_CHOICES) {
    assert.equal(isTheme(token), true);
    assert.equal(conceptPreferencesSettingsFrom({ theme: token }).theme, token);
  }
  for (const invalid of ['Dark', 'Light', 'DARK', 'dark ', ' dark', 'auto', '', 0, 1, true, null, undefined, {}, ['dark']]) {
    assert.equal(isTheme(invalid), false, `${String(invalid)} is not a theme token`);
    assert.equal(
      conceptPreferencesSettingsFrom({ theme: invalid }).theme,
      null,
      `${String(invalid)} is unavailable rather than a guessed theme`,
    );
  }
  assert.equal(conceptPreferencesSettingsFrom({}).theme, null, 'a missing key is unavailable, never dark');
  assert.equal(
    conceptPreferencesSettingsFrom({ colorTheme: 'light' }).theme,
    null,
    'no other field is treated as the root theme',
  );
  assert.equal(conceptPreferencesSettingsFrom(null).theme, null);
});

test('the draft seeds the real theme and writes only a changed token', () => {
  const baseline = settingsOf({ theme: 'dark' });
  assert.equal(baseline.theme, 'dark');
  const draft = conceptPreferencesDraftFrom(baseline, TOOLBAR);
  assert.equal(draft.theme, 'dark');
  assert.deepEqual(conceptPreferencesWrites(draft, baseline), { writes: [], error: null });
  assert.equal(conceptPreferencesDraftDirty(draft, baseline, TOOLBAR), false);

  const edited = withConceptPreferencesTheme(draft, 'light');
  assert.notEqual(edited, draft);
  assert.equal(draft.theme, 'dark', 'staging never mutates the old draft');
  assert.equal(edited.theme, 'light');
  assert.deepEqual(conceptPreferencesWrites(edited, baseline), {
    writes: [{ field: THEME_SETTING, key: 'theme', value: 'light' }],
    error: null,
  });
  assert.equal(conceptPreferencesDraftDirty(edited, baseline, TOOLBAR), true);

  assert.equal(withConceptPreferencesTheme(draft, 'dark'), draft, 'an identical token keeps the draft');
  assert.equal(withConceptPreferencesTheme(edited, 'light'), edited);
  for (const invalid of ['Dark', 'auto', '', ' light', 0, true, null]) {
    assert.equal(withConceptPreferencesTheme(draft, invalid), draft, `${String(invalid)} is not staged`);
  }

  const missing = conceptPreferencesSettingsFrom({});
  const unavailable = conceptPreferencesDraftFrom(missing, TOOLBAR);
  assert.equal(unavailable.theme, null);
  assert.equal(withConceptPreferencesTheme(unavailable, 'light'), unavailable);
  assert.deepEqual(conceptPreferencesWrites(unavailable, missing), { writes: [], error: null });
  assert.equal(conceptPreferencesDraftDirty(unavailable, missing, TOOLBAR), false);
  assert.deepEqual(
    conceptPreferencesWrites(unavailable, baseline),
    { writes: [], error: null },
    'a known baseline never turns an unavailable draft into a write',
  );
});

test('the theme write is appended beside the other changed settings and is the only key it sends', async () => {
  const baseline = settingsOf({ theme: 'dark', msaaMode: '4x' });
  const draft = conceptPreferencesDraftFrom(baseline, TOOLBAR);
  const edited = withConceptPreferencesTheme(draft, 'light');
  assert.deepEqual(conceptPreferencesWrites(edited, baseline).writes, [
    { field: 'theme', key: 'theme', value: 'light' },
  ]);

  const calls = [];
  const invoke = async (command, args) => {
    calls.push({ command, args });
    return { accepted: true };
  };
  const plan = conceptPreferencesWrites(edited, baseline);
  assert.equal(plan.error, null);
  for (const write of plan.writes) {
    const result = await writeSetting(invoke, write.key, write.value);
    assert.deepEqual(result, { kind: 'accepted' });
  }
  assert.deepEqual(calls, [
    { command: 'cad_set_setting', args: { key: 'theme', value: 'light' } },
  ]);
  assert.equal(withConceptPreferencesTheme(draft, 'dark'), draft, 'unchanged means no write at all');
  assert.deepEqual(conceptPreferencesWrites(draft, baseline).writes, []);
});

test('read-back visibility requires the exact theme string', () => {
  const baseline = settingsOf({ theme: 'dark' });
  const edited = withConceptPreferencesTheme(draftOf({ theme: 'dark' }), 'light');
  const writes = conceptPreferencesWrites(edited, baseline).writes;
  assert.equal(writes.length, 1);
  const [write] = writes;
  assert.equal(write.key, 'theme');
  assert.equal(write.field, 'theme');
  assert.equal(write.value, 'light');

  assert.equal(conceptPreferenceWriteVisible({ theme: 'light' }, write), true);
  assert.equal(conceptPreferenceWriteVisible({ theme: 'dark' }, write), false);
  assert.equal(conceptPreferenceWriteVisible({}, write), false);
  for (const bad of [
    { theme: 'Light' },
    { theme: 'LIGHT' },
    { theme: 'light ' },
    { theme: ' light' },
    { theme: 1 },
    { theme: true },
    { theme: null },
    { colorTheme: 'light' },
    { themes: 'light' },
  ]) {
    assert.equal(
      conceptPreferenceWriteVisible(bad, write),
      false,
      `${JSON.stringify(bad)} is not the written theme`,
    );
  }
});

test('settle retries waiting reads, confirms the theme and reports stale or failed', async () => {
  const baseline = settingsOf({ theme: 'dark' });
  const edited = withConceptPreferencesTheme(draftOf({ theme: 'dark' }), 'light');
  const writes = conceptPreferencesWrites(edited, baseline).writes;
  assert.equal(writes.length, 1);

  let reads = 0;
  const invoke = async (command) => {
    assert.equal(command, 'cad_settings');
    reads += 1;
    if (reads === 1) throw 'cad_waiting';
    return reads === 2 ? { theme: 'dark' } : { theme: 'light' };
  };
  const settled = await settleConceptPreferencesSettings(invoke, writes, {
    attempts: 4,
    delayMs: 0,
    sleep: async () => {},
  });
  assert.equal(settled.kind, 'ok');
  assert.equal(reads, 3);
  assert.equal(settled.settings.theme, 'light');

  const stale = await settleConceptPreferencesSettings(
    async () => ({ theme: 'dark' }),
    writes,
    { attempts: 2, delayMs: 0, sleep: async () => {} },
  );
  assert.equal(stale.kind, 'stale');
  assert.equal(stale.settings.theme, 'dark');

  const failed = await settleConceptPreferencesSettings(
    async () => { throw 'settings.read_failed'; },
    writes,
    { attempts: 2, delayMs: 0, sleep: async () => {} },
  );
  assert.deepEqual(failed, { kind: 'failed', error: 'settings.read_failed' });
});

test('Reset Workspace resets the toolbar but keeps the staged theme; read-back adoption follows it', () => {
  restoreDefaults();
  setConceptToolbarLargeIcons(true);
  setConceptToolbarTooltips(false);
  const kept = resetConceptWorkspace({ theme: 'light' });
  assert.deepEqual(conceptToolbarPrefsSnapshot(), { hidden: [], largeIcons: false, tooltips: true });
  assert.equal(kept.largeToolIcons, false);
  assert.equal(kept.theme, 'light', 'Reset Workspace never resets the root theme');
  assert.equal(resetConceptWorkspace().theme, null);
  restoreDefaults();

  const baseline = settingsOf({ theme: 'dark' });
  const draft = conceptPreferencesDraftFrom(baseline, TOOLBAR);
  assert.equal(withConceptPreferencesSettings(draft, baseline), draft);
  const adopted = withConceptPreferencesSettings(draft, settingsOf({ theme: 'light' }));
  assert.notEqual(adopted, draft);
  assert.equal(adopted.theme, 'light');
  assert.equal(withConceptPreferencesTheme(draft, 'light').theme, 'light');
});

test('the Workspace page renders a real theme select wired through the window draft', async () => {
  const page = await readModule('domains/concept/ConceptWorkspacePage.tsx');
  const dialog = await readModule('domains/concept/ConceptPreferencesDialog.tsx');
  const hook = await readModule('domains/concept/useConceptPreferencesDialog.ts');
  const pageContent = await readModule('domains/concept/ConceptPreferencesPageContent.tsx');
  const chrome = await readModule('domains/concept/ConceptPreferencesChrome.tsx');
  const draftSource = [
    await readModule('domains/concept/preferences-draft.ts'),
    await readModule('domains/concept/preferences-draft-settings.ts'),
    await readModule('domains/concept/preferences-draft-defaults.ts'),
    await readModule('domains/concept/preferences-draft-transitions.ts'),
  ].join('\n');
  const settingsSource = await readModule('domains/concept/preferences-settings.ts');
  const themeSource = await readModule('theme/theme.ts');

  assert.match(page, /export function ConceptWorkspacePage\(/);
  assert.match(page, /import \{ THEME_SETTING_CHOICES \} from '\.\/preferences-draft\.ts';/);
  assert.match(page, /id="concept-preferences-theme"/);
  assert.match(page, /htmlFor="concept-preferences-theme"/);
  assert.match(page, /<select/);
  assert.match(page, /className="concept-preferences__select"/);
  assert.match(page, /aria-label=\{t\('options\.field\.theme'\)\}/);
  assert.match(page, /const themeAvailable = settingsReady && draft\.theme !== null;/);
  assert.match(page, /value=\{draft\.theme \?\? ''\}/);
  assert.match(page, /disabled=\{!themeAvailable \|\| busy\}/);
  assert.match(page, /onChange=\{event => onTheme\(event\.target\.value\)\}/);
  assert.match(page, /draft\.theme === null &&/);
  assert.match(page, /<option value="" disabled>\{t\('concept\.preferences\.unavailable'\)\}<\/option>/);
  assert.match(page, /THEME_SETTING_CHOICES\.map\(choice =>/);
  assert.match(page, /t\(`options\.theme\.\$\{choice\}`\)/);
  assert.match(page, /const themeTitle = themeAvailable \? t\('options\.help\.theme'\) : unavailable\(t\);/);
  assert.match(page, /title=\{themeTitle\}/);
  assert.match(page, /concept\.styles\.theme/);
  assert.match(page, /options\.field\.theme/);
  assert.match(page, /options\.help\.theme/);
  assert.match(page, /readonly onTheme: \(value: string\) => void;/);

  // The page never calls the host, never keeps local theme state and never
  // flips the document attribute itself; the confirmed host value applies it.
  const pageCode = page
    .replace(/\/\*[\s\S]*?\*\//g, '')
    .replace(/^\s*\/\/.*$/gm, '');
  for (const forbidden of ['invoke(', 'writeSetting', 'cad_set_setting', 'cad_settings', 'localStorage', 'sessionStorage', 'useState', 'applyTheme', 'applyConfirmedTheme', 'documentElement', 'dataset.theme', 'data-theme']) {
    assert.ok(!pageCode.includes(forbidden), `the page must not use ${forbidden}`);
  }
  assert.doesNotMatch(pageCode, /cad_command|shell\.submitCommand/);

  // Existing Workspace controls stay in place beside the new select.
  for (const id of [
    'concept-preferences-large-tool-buttons',
    'concept-preferences-show-navbar',
    'concept-preferences-show-viewcube-2d',
    'concept-preferences-show-viewcube-3d',
    'concept-preferences-show-getting-started',
    'concept-preferences-show-large-tool-set',
    'concept-preferences-theme',
  ]) {
    assert.match(page, new RegExp(`id="${id}"`), `${id} stays rendered`);
  }

  assert.match(hook, /import \{ applyConfirmedTheme \} from '\.\.\/\.\.\/theme\/theme\.ts';/);
  assert.match(pageContent, /import \{ ConceptWorkspacePage \} from '\.\/ConceptWorkspacePage\.tsx';/);
  assert.match(pageContent, /onTheme=\{controls\.onTheme\}/);
  assert.match(pageContent, /readonly onTheme: \(value: string\) => void;/);
  assert.match(hook, /onTheme: value => setDraft\(current => withConceptPreferencesTheme\(current, value\)\)/);
  assert.match(hook, /EMPTY_SETTINGS[\s\S]*?theme: null,/);
  assert.match(hook, /readSettings\(invoke\)/);
  assert.match(hook, /writeSetting\(invoke, write\.key, write\.value\)/);
  assert.match(hook, /settleConceptPreferencesSettings\(invoke, planned\.writes\)/);
  assert.match(hook, /setDraft\(current => resetConceptWorkspace\(current\)\)/);
  assert.doesNotMatch(dialog, /invoke\(\s*['"]cad_(settings|set_setting)['"]|localStorage|sessionStorage/);
  assert.doesNotMatch(hook, /invoke\(\s*['"]cad_(settings|set_setting)['"]|localStorage|sessionStorage/);

  // The confirmed theme is applied only after the read-back returns `ok` and
  // only when this plan actually wrote the theme key.
  const confirm = hook.slice(hook.indexOf('async function confirm'), hook.indexOf('function resetWorkspace'));
  const settledOk = confirm.indexOf("if (settled.kind !== 'ok')");
  const applyTheme = confirm.indexOf('applyConfirmedTheme(settled.settings.theme)');
  assert.ok(settledOk >= 0, 'the window rejects an unconfirmed read-back');
  assert.ok(applyTheme > settledOk, 'the theme applies only after the confirmed read-back');
  assert.match(
    confirm,
    /if \(planned\.writes\.some\(write => write\.key === THEME_SETTING\)\) \{\s*applyConfirmedTheme\(settled\.settings\.theme\);\s*\}/,
    'only a theme write applies the confirmed theme',
  );
  assert.match(
    confirm,
    /if \(result\.kind !== 'accepted'\) \{[\s\S]*?setError\([\s\S]*?return;/,
    'a refused write keeps the dialog and draft open',
  );
  assert.match(
    confirm,
    /if \(settled\.kind !== 'ok'\) \{[\s\S]*?setError\([\s\S]*?return;/,
    'a stale or failed read-back keeps the dialog and draft open',
  );
  assert.match(confirm, /const next = conceptPreferencesSettingsFrom\(settled\.settings\);/);
  assert.match(confirm, /setDraft\(current => withConceptPreferencesSettings\(current, next\)\);/);
  assert.match(confirm, /setBaseline\(next\);[\s\S]*?applyConceptPreferencesToolbarDraft\(draft\);[\s\S]*?closeConceptPreferencesDialog\(\);/);
  assert.match(dialog, /onClose=\{closeConceptPreferencesDialog\}/, 'the title-bar X discards the staged theme');
  assert.match(dialog, /onCancel=\{closeConceptPreferencesDialog\}/, 'Cancel discards the staged theme');
  assert.match(chrome, /onClick=\{onClose\}/);
  assert.match(chrome, /onClick=\{onCancel\}/);
  assert.match(hook, /event\.key !== 'Escape'/);
  assert.match(dialog, /if \(event\.target === event\.currentTarget && !busy\) closeConceptPreferencesDialog\(\);/, 'the backdrop discards');

  assert.match(draftSource, /export const THEME_SETTING = 'theme';/);
  assert.match(draftSource, /export type ConceptTheme = 'dark' \| 'light';/);
  assert.match(draftSource, /isTheme\(value\)/);
  assert.match(draftSource, /snapshot\?\.\[THEME_SETTING\]/);
  assert.match(draftSource, /themeSettingFrom\(snapshot\)/);
  assert.match(draftSource, /theme: settings\.theme \?\? null,/);
  assert.match(draftSource, /theme: keep\.theme \?\? null,/);
  assert.match(draftSource, /themePreferenceWrite\(draft, baseline\)/);
  assert.match(draftSource, /draft\.theme === theme/);
  assert.doesNotMatch(draftSource, /invoke\(|localStorage|sessionStorage/);
  assert.doesNotMatch(draftSource, /colorTheme|themes:|data-theme/);

  assert.match(settingsSource, /case THEME_SETTING:/);
  assert.match(settingsSource, /const value = settings\?\.\[THEME_SETTING\];/);
  assert.match(settingsSource, /typeof value === 'string' && value === write\.value/);
  assert.doesNotMatch(settingsSource, /invoke\(/);

  // The shared theme module still owns the document attribute and cache; this
  // lane only calls its confirmed-value entry after the read-back.
  assert.match(themeSource, /export function applyConfirmedTheme\(/);
  assert.match(themeSource, /export const THEME_SETTING_KEY = 'theme';/);
});

test('the Styles panel theme switch and the Options theme row keep their existing wiring', async () => {
  const styles = await readModule('domains/concept/StylesPanel.tsx');
  const optionsDialog = await readModule('components/OptionsDialog.tsx');
  assert.match(styles, /import \{ ThemeToggle \} from '\.\.\/\.\.\/components\/ThemeToggle\.tsx';/);
  assert.match(styles, /<ThemeToggle \/>/);
  assert.match(optionsDialog, /applyConfirmedTheme\(settled\.settings\.theme\)/);
});

test('the interface theme copy is bilingual, reused from the Options catalog and unbranded', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  const keys = [
    'concept.styles.theme',
    'options.field.theme',
    'options.help.theme',
    'options.theme.dark',
    'options.theme.light',
  ];
  for (const key of keys) {
    assert.ok(zh[key], `zh-CN ${key} exists`);
    assert.ok(en[key], `en ${key} exists`);
    assert.ok(zh[key].trim().length > 0, `zh-CN ${key} is empty`);
    assert.ok(en[key].trim().length > 0, `en ${key} is empty`);
    assert.doesNotMatch(zh[key], BANNED, `zh-CN ${key} has no forbidden wording`);
    assert.doesNotMatch(en[key], BANNED, `en ${key} has no forbidden wording`);
    const zhSlots = [...zh[key].matchAll(/\{([a-z]+)\}/g)].map(match => match[1]).sort();
    const enSlots = [...en[key].matchAll(/\{([a-z]+)\}/g)].map(match => match[1]).sort();
    assert.deepEqual(zhSlots, enSlots, `${key} uses the same placeholders`);
  }
  assert.equal(zh['options.theme.dark'], '深色');
  assert.equal(en['options.theme.dark'], 'Dark');
  assert.equal(zh['options.theme.light'], '浅色');
  assert.equal(en['options.theme.light'], 'Light');

  const zhKeys = Object.keys(zh).filter(key => key.startsWith('options.theme.')).sort();
  const enKeys = Object.keys(en).filter(key => key.startsWith('options.theme.')).sort();
  assert.deepEqual(zhKeys, enKeys, 'the two catalogs carry the same theme keys');

  for (const file of [
    'domains/concept/ConceptWorkspacePage.tsx',
    'domains/concept/ConceptPreferencesDialog.tsx',
    'domains/concept/useConceptPreferencesDialog.ts',
    'domains/concept/ConceptPreferencesPageContent.tsx',
    'domains/concept/ConceptPreferencesChrome.tsx',
    'domains/concept/ConceptPreferencesGeneralPage.tsx',
    'domains/concept/preferences-draft.ts',
    'domains/concept/preferences-draft-settings.ts',
    'domains/concept/preferences-draft-defaults.ts',
    'domains/concept/preferences-draft-transitions.ts',
    'domains/concept/preferences-settings.ts',
    'domains/concept/concept-preferences.css',
  ]) {
    const source = await readModule(file);
    assert.doesNotMatch(source, BANNED, `${file} contains wording that must stay out of the UI`);
  }

  const css = await readModule('domains/concept/concept-preferences.css');
  assert.match(css, /\.concept-preferences__select \{[^}]*?width:\s*116px/);
  assert.match(css, /\.concept-preferences__hint \{[^}]*?color:\s*#5a5a5a/);
});
