// Preferences > Files: the real Support File Search Path list model, its draft
// transitions, whole-list write/read-back rules and the React wiring.
//
// The pure helpers are exercised directly. The page component is source-checked
// because these suites run plain Node without a DOM: it must expose a real
// scrollable list, Add/Remove/Move controls, a neutral localized error and the
// existing disabled file-location rows, with no direct invoke or storage.
import test from 'node:test';
import assert from 'node:assert/strict';
import { createTranslator } from '../src/i18n.ts';
import { readCatalog, readModule } from './helpers.ts';
import {
  FILES_INVALID_PATH,
  SUPPORT_FILE_SEARCH_PATHS_KEY,
  normalizeSupportPath,
} from '../src/options/options-files.ts';
import {
  SUPPORT_PATH_DUPLICATE,
  addConceptSupportPath,
  conceptSupportPathsErrorText,
  supportPathsSettingFrom,
} from '../src/domains/concept/preferences-files.ts';
import { canPickDirectory, pickDirectory } from '../src/options/fonts-dir.ts';
import {
  FONTS_DIR_OVERRIDE_FIELD,
  FONTS_DIR_SETTING,
  addConceptPreferencesSupportPath,
  conceptPreferencesDraftDirty,
  conceptPreferencesDraftFrom,
  conceptPreferencesSettingsFrom,
  conceptPreferencesWrites,
  withConceptPreferencesFontsDirOverride,
  moveConceptPreferencesSupportPathDown,
  removeConceptPreferencesSupportPath,
  withConceptPreferencesSupportPaths,
} from '../src/domains/concept/preferences-draft.ts';
import {
  conceptPreferenceWriteVisible,
  settleConceptPreferencesSettings,
} from '../src/domains/concept/preferences-settings.ts';
import { BANNED, TOOLBAR, en, tEn, tZh, zh } from "./settings-read-keeps.ts";

test('fonts settle waits for fontsDirOverride and reports failure or stale honestly', async () => {
  const baseline = conceptPreferencesSettingsFrom({
    fontsDir: '/opt/fonts',
    fontsDirOverride: '/opt/old',
    fontsDirMissing: false,
    refPathType: null,
  });
  const writes = conceptPreferencesWrites(
    withConceptPreferencesFontsDirOverride(conceptPreferencesDraftFrom(baseline, TOOLBAR), '/opt/new'),
    baseline,
  ).writes;

  let reads = 0;
  const invoke = async command => {
    assert.equal(command, 'cad_settings');
    reads += 1;
    if (reads === 1) throw 'cad_waiting';
    return {
      fontsDir: reads === 2 ? '/opt/fonts' : '/opt/new',
      fontsDirOverride: reads === 2 ? '/opt/old' : '/opt/new',
      fontsDirMissing: false,
      refPathType: null,
    };
  };
  const settled = await settleConceptPreferencesSettings(invoke, writes, {
    attempts: 4,
    delayMs: 0,
    sleep: async () => {},
  });
  assert.equal(settled.kind, 'ok');
  assert.equal(reads, 3);
  assert.equal(settled.settings.fontsDirOverride, '/opt/new');

  const stale = await settleConceptPreferencesSettings(
    async () => ({ fontsDir: '/opt/fonts', fontsDirOverride: '/opt/old', fontsDirMissing: false }),
    writes,
    { attempts: 2, delayMs: 0, sleep: async () => {} },
  );
  assert.equal(stale.kind, 'stale');
  assert.equal(stale.settings.fontsDirOverride, '/opt/old');

  const failed = await settleConceptPreferencesSettings(
    async () => { throw 'settings.read_failed'; },
    writes,
    { attempts: 2, delayMs: 0, sleep: async () => {} },
  );
  assert.deepEqual(failed, { kind: 'failed', error: 'settings.read_failed' });

  const clearedWrites = conceptPreferencesWrites(
    withConceptPreferencesFontsDirOverride(conceptPreferencesDraftFrom(baseline, TOOLBAR), ''),
    baseline,
  ).writes;
  const cleared = await settleConceptPreferencesSettings(
    async () => ({ fontsDir: '/opt/fonts', fontsDirMissing: false }),
    clearedWrites,
    { attempts: 2, delayMs: 0, sleep: async () => {} },
  );
  assert.equal(cleared.kind, 'ok');
});

test('directory picker is gated by native-below and keeps cancel distinct from a refusal', async () => {
  assert.equal(canPickDirectory({ status: { hostProfile: { surfaceMode: 'native-below' } } }), true);
  assert.equal(canPickDirectory({ status: { hostProfile: { surfaceMode: 'dom-canvas' } } }), false);
  assert.equal(canPickDirectory({ status: { hostProfile: { surfaceMode: 'unknown-mode' } } }), false);

  const commands = [];
  const cancelled = await pickDirectory(async command => {
    commands.push(command);
    return null;
  });
  assert.equal(cancelled, null);
  assert.deepEqual(commands, ['cad_pick_directory']);
  assert.equal(await pickDirectory(async () => '   '), null);
  assert.equal(await pickDirectory(async () => ' /opt/picked '), '/opt/picked');

  let refusal = '';
  try {
    await pickDirectory(async () => { throw 'host refused: no directory picker'; });
    assert.fail('the host refusal must reject');
  } catch (error) {
    refusal = String(error);
  }
  assert.equal(refusal, 'host refused: no directory picker');
});

test('the Files page renders the real fonts directory row with picker and clear', async () => {
  const source = await readModule('domains/concept/ConceptPreferencesFilesPage.tsx');
  const dialog = await readModule('domains/concept/ConceptPreferencesDialog.tsx');
  const hook = await readModule('domains/concept/useConceptPreferencesDialog.ts');
  const pageContent = await readModule('domains/concept/ConceptPreferencesPageContent.tsx');
  const draftSource = [
    await readModule('domains/concept/preferences-draft.ts'),
    await readModule('domains/concept/preferences-draft-settings.ts'),
    await readModule('domains/concept/preferences-draft-defaults.ts'),
    await readModule('domains/concept/preferences-draft-transitions.ts'),
  ].join('\n');
  const settingsSource = await readModule('domains/concept/preferences-settings.ts');

  assert.match(source, /import \{ invoke \} from '\.\.\/\.\.\/host\/invoke\.ts';/);
  assert.match(source, /import \{ pickDirectory \} from '\.\.\/\.\.\/options\/fonts-dir\.ts';/);
  assert.match(source, /id="concept-preferences-fonts-dir"/);
  assert.match(source, /aria-label=\{t\('options\.field\.fontsDir'\)\}/);
  assert.match(source, /value=\{savedFonts\}/);
  assert.match(source, /placeholder=\{effectiveFonts \?\? undefined\}/);
  assert.match(source, /id="concept-preferences-fonts-dir-effective"/);
  assert.match(source, /aria-label=\{t\('options\.field\.fontsDirEffective'\)\}/);
  assert.match(source, /value=\{effectiveFonts \?\? ''\}/);
  assert.match(source, /concept\.preferences\.files\.fonts_choose/);
  assert.match(source, /concept\.preferences\.files\.fonts_clear/);
  assert.match(source, /options\.help\.fontsDir/);
  assert.match(source, /options\.help\.fontsDirUnavailable/);
  assert.match(source, /options\.status\.fontsDirMissing/);
  assert.match(source, /const fontsAvailable = settingsReady && canPick && fontsSupported;/);
  assert.match(source, /const fontsTitle = fontsAvailable \? t\('options\.help\.fontsDir'\) : unavailable\(t\);/);
  assert.match(source, /title=\{fontsTitle\}/);
  assert.match(source, /disabled=\{fontsDisabled\}/);
  assert.match(source, /disabled=\{!fontsAvailable \|\| busy \|\| picking \|\| savedFonts\.length === 0\}/);
  assert.match(source, /const picked = await pickDirectory\(invoke\);/);
  assert.match(source, /if \(picked === null\) return;/);
  assert.match(source, /onFontsDirOverride\(picked\);/);
  assert.match(source, /onFontsDirOverride\(''\);/);
  assert.match(source, /setFontError\(text\.length > 0 \? text : t\('concept\.preferences\.files\.fonts_pick_failed'\)\);/);
  assert.match(source, /draft\.fontsDirMissing/);
  assert.match(source, /role="alert"/);
  assert.match(source, /readOnly/);
  assert.doesNotMatch(source, /invoke\(\s*['"]cad_|writeSetting\(|cad_settings|cad_set_setting|localStorage|sessionStorage/);
  assert.doesNotMatch(source, /cad_pick_directory|['"]\/(opt|usr|home)\//);

  assert.match(hook, /import \{ canPickDirectory \} from '\.\.\/\.\.\/options\/fonts-dir\.ts';/);
  assert.match(hook, /const canPick = canPickDirectory\(shell\);/);
  assert.match(pageContent, /canPick=\{controls\.canPick\}/);
  assert.match(pageContent, /onFontsDirOverride=\{controls\.onFontsDirOverride\}/);
  assert.match(hook, /onFontsDirOverride: value => setDraft\(current => withConceptPreferencesFontsDirOverride\(current, value\)\)/);
  assert.match(hook, /withConceptPreferencesFontsDirOverride,/);
  assert.doesNotMatch(dialog, /invoke\(\s*['"]cad_|cad_pick_directory|writeSetting\(invoke, ['"]fontsDirOverride['"]/);
  assert.doesNotMatch(hook, /invoke\(\s*['"]cad_|cad_pick_directory|writeSetting\(invoke, ['"]fontsDirOverride['"]/);

  assert.match(draftSource, /export const FONTS_DIR_SETTING = 'fontsDir';/);
  assert.match(draftSource, /export const FONTS_DIR_OVERRIDE_FIELD = 'fontsDirOverride';/);
  assert.match(draftSource, /import \{ fontsDirKnown, fontsDirMissing \} from '\.\.\/\.\.\/options\/fonts-dir\.ts';/);
  assert.match(draftSource, /snapshot\?\.fontsDir/);
  assert.match(draftSource, /snapshot\?\.\[FONTS_DIR_OVERRIDE_FIELD\]/);
  assert.match(draftSource, /fontsDirKnown\(snapshot\)/);
  assert.match(draftSource, /fontsDirMissing\(snapshot\)/);
  assert.match(
    draftSource,
    /writes\.push\(\{\s*field: FONTS_DIR_SETTING,\s*key: FONTS_DIR_SETTING,\s*value: fontsDirOverride,\s*\}\)/,
  );
  assert.doesNotMatch(draftSource, /key:\s*FONTS_DIR_OVERRIDE_FIELD/);
  assert.match(draftSource, /fontsDirOverride: keep\.fontsDirOverride \?\? null,/);
  assert.match(draftSource, /fontsDirEffective: keep\.fontsDirEffective \?\? null,/);
  assert.match(draftSource, /fontsDirMissing: keep\.fontsDirMissing \?\? false,/);

  assert.match(settingsSource, /case FONTS_DIR_SETTING:/);
  assert.match(settingsSource, /settings\?\.\[FONTS_DIR_OVERRIDE_FIELD\]/);
  assert.doesNotMatch(settingsSource, /write\.key === FONTS_DIR_OVERRIDE_FIELD/);

  for (const key of [
    'concept.preferences.files.fonts',
    'concept.preferences.files.fonts_choose',
    'concept.preferences.files.fonts_clear',
    'concept.preferences.files.fonts_pick_failed',
  ]) {
    assert.ok(en[key], `en ${key} exists`);
    assert.ok(zh[key], `zh-CN ${key} exists`);
    assert.doesNotMatch(en[key], BANNED, `en ${key} has no forbidden wording`);
    assert.doesNotMatch(zh[key], BANNED, `zh-CN ${key} has no forbidden wording`);
  }
});
