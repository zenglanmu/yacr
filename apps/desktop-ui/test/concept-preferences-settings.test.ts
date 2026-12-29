// The real settings half of the concept Preferences window.
//
// The pure helper contracts are exercised directly: `cad_settings` snapshot
// mapping, exact whole-second recovery intervals (0 disables, 3600 is the
// ceiling), the default interval staged by the Auto-save checkbox, the boolean
// `zoomWheel` and `formatNoticeEnabled` reads/writes, the ordered
// `supportFileSearchPaths` list, changed-key-only writes, read-back
// confirmation and unavailable keys. The React wiring is source-checked
// because these suites run plain Node without a DOM.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import {
  CROSSHAIR_PERCENT_FIELD,
  CROSSHAIR_SIZE_MAX,
  CROSSHAIR_SIZE_MIN,
  CROSSHAIR_SIZE_SETTING,
  DEFAULT_RECOVERY_SECONDS,
  FONTS_DIR_OVERRIDE_FIELD,
  FONTS_DIR_SETTING,
  FORMAT_NOTICE_SETTING,
  GRID_SETTING,
  MSAA_MODE_SETTING,
  PICKBOX_SIZE_MAX,
  PICKBOX_SIZE_MIN,
  PICKBOX_SIZE_SETTING,
  RECOVERY_SECONDS_MAX,
  RECOVERY_INTERVAL_SETTING,
  SUPPORT_FILE_SEARCH_PATHS_KEY,
  THEME_SETTING,
  WGPU_BACKEND_SETTING,
  ZOOM_WHEEL_SETTING,
  addConceptPreferencesSupportPath,
  conceptPreferencesAutoSaveEnabled,
  conceptPreferencesDraftDirty,
  conceptPreferencesDraftFrom,
  conceptPreferencesSettingsFrom,
  conceptPreferencesWrites,
  moveConceptPreferencesSupportPathDown,
  moveConceptPreferencesSupportPathUp,
  parseCrosshairSize,
  parsePickboxSize,
  parseRecoverySeconds,
  removeConceptPreferencesSupportPath,
  resetConceptWorkspace,
  withConceptPreferencesAutoSave,
  withConceptPreferencesCrosshairSizeText,
  withConceptPreferencesFontsDirOverride,
  withConceptPreferencesFormatNotice,
  withConceptPreferencesGrid,
  withConceptPreferencesLargeToolIcons,
  withConceptPreferencesMsaaMode,
  withConceptPreferencesNavbarVisible,
  withConceptPreferencesPickboxSizeText,
  withConceptPreferencesRecoverySecondsText,
  withConceptPreferencesSettings,
  withConceptPreferencesSupportPaths,
  withConceptPreferencesTheme,
  withConceptPreferencesViewCubeIn2d,
  withConceptPreferencesViewCubeIn3d,
  withConceptPreferencesWgpuBackend,
  withConceptPreferencesZoomWheel,
} from '../src/domains/concept/preferences-draft.ts';
import {
  conceptPreferenceWriteVisible,
  settleConceptPreferencesSettings,
} from '../src/domains/concept/preferences-settings.ts';
import { BANNED, TOOLBAR, makeSettings } from "./snapshot-keeps.ts";

test('settle reports stale when the read-back never matches and failed keeps the read error', async () => {
  const baseline = makeSettings();
  const draft = withConceptPreferencesSupportPaths(
    conceptPreferencesDraftFrom(baseline, TOOLBAR),
    ['/opt/b', '/opt/a'],
  );
  const writes = conceptPreferencesWrites(draft, baseline).writes;
  let reads = 0;
  const staleInvoke = async () => {
    reads += 1;
    return { supportFileSearchPaths: ['/opt/a', '/opt/b'] };
  };
  const stale = await settleConceptPreferencesSettings(staleInvoke, writes, {
    attempts: 2,
    delayMs: 0,
    sleep: async () => {},
  });
  assert.equal(stale.kind, 'stale');
  assert.equal(reads, 2);
  assert.deepEqual(stale.settings, { supportFileSearchPaths: ['/opt/a', '/opt/b'] });

  const failed = await settleConceptPreferencesSettings(
    async () => { throw 'settings.read_failed'; },
    writes,
    { attempts: 2, delayMs: 0, sleep: async () => {} },
  );
  assert.deepEqual(failed, { kind: 'failed', error: 'settings.read_failed' });
});

test('Preferences reads settings on open and writes each changed key through cad_set_setting', async () => {
  const source = await readModule('domains/concept/ConceptPreferencesDialog.tsx');
  const hook = await readModule('domains/concept/useConceptPreferencesDialog.ts');
  const chrome = await readModule('domains/concept/ConceptPreferencesChrome.tsx');
  const draftSource = [
    await readModule('domains/concept/preferences-draft.ts'),
    await readModule('domains/concept/preferences-draft-settings.ts'),
    await readModule('domains/concept/preferences-draft-defaults.ts'),
    await readModule('domains/concept/preferences-draft-transitions.ts'),
  ].join('\n');

  assert.match(hook, /import \{ readSettings, writeSetting \} from '\.\.\/\.\.\/options\/options\.ts';/);
  assert.match(hook, /import \{ invoke \} from '\.\.\/\.\.\/host\/invoke\.ts';/);
  assert.match(hook, /import \{ settleConceptPreferencesSettings \} from '\.\/preferences-settings\.ts';/);
  assert.match(hook, /readSettings\(invoke\)/, 'opening reads the real settings snapshot');
  assert.match(hook, /read\.kind === 'waiting'/, 'the host waiting state is retried rather than treated as a value');
  assert.match(hook, /setLoadError\(read\.error\)/, 'a failed read keeps the host text');
  assert.match(source, /concept\.preferences\.error\.load_failed/);
  assert.match(hook, /conceptPreferencesWrites\(draft, baseline\)/);
  assert.match(hook, /writeSetting\(invoke, write\.key, write\.value\)/);
  assert.match(hook, /if \(result\.kind !== 'accepted'\)/);
  assert.match(hook, /reason: result\.code/, 'a refused write shows the host code');
  assert.match(hook, /concept\.preferences\.error\.write_failed/);
  assert.match(hook, /settleConceptPreferencesSettings\(invoke, planned\.writes\)/);
  assert.doesNotMatch(hook, /settleSettings\(/, 'the path list needs its own whole-list confirmation');
  assert.match(hook, /settled\.kind === 'failed'/);
  assert.match(hook, /concept\.preferences\.error\.confirm_failed/);
  assert.match(hook, /concept\.preferences\.error\.invalid_interval/);
  assert.match(hook, /setDraft\(current => withConceptPreferencesSettings\(current, settings\)\)/);
  assert.match(source, /onConfirm=\{\(\) => \{ void confirm\(\); \}\}/);
  assert.match(chrome, /onClick=\{onConfirm\}/);
  assert.doesNotMatch(source, /invoke\(\s*['"]cad_(settings|set_setting)['"]|localStorage|sessionStorage/);
  assert.doesNotMatch(hook, /invoke\(\s*['"]cad_(settings|set_setting)['"]|localStorage|sessionStorage/);

  assert.match(draftSource, /export const RECOVERY_INTERVAL_SETTING = 'recoveryInterval';/);
  assert.match(draftSource, /export const ZOOM_WHEEL_SETTING = 'zoomWheel';/);
  assert.match(draftSource, /export const GRID_SETTING = 'grid';/);
  assert.match(draftSource, /export const CROSSHAIR_SIZE_SETTING = 'crosshairSize';/);
  assert.match(draftSource, /export const PICKBOX_SIZE_SETTING = 'pickboxSize';/);
  assert.match(draftSource, /export const WGPU_BACKEND_SETTING = 'wgpu_backend';/);
  assert.match(draftSource, /export const MSAA_MODE_SETTING = 'msaaMode';/);
  assert.match(draftSource, /snapshot\?\.\[WGPU_BACKEND_SETTING\]/);
  assert.match(draftSource, /snapshot\?\.\[MSAA_MODE_SETTING\]/);
  assert.match(draftSource, /export const CROSSHAIR_PERCENT_FIELD = 'crosshairPercent';/);
  assert.match(draftSource, /snapshot\?\.\[RECOVERY_INTERVAL_SETTING\]/);
  assert.match(draftSource, /snapshot\?\.\[ZOOM_WHEEL_SETTING\]/);
  assert.match(draftSource, /snapshot\?\.\[FORMAT_NOTICE_SETTING\]/);
  assert.match(draftSource, /typeof zoom === 'boolean' \? zoom : null/);
  assert.match(draftSource, /typeof notice === 'boolean' \? notice : null/);
  assert.match(draftSource, /supportPathsSettingFrom\(snapshot\)/);
  assert.match(draftSource, /snapshot\?\.\[CROSSHAIR_PERCENT_FIELD\]/);
  assert.match(draftSource, /snapshot\?\.\[PICKBOX_SIZE_SETTING\]/);
  assert.match(draftSource, /snapshot\?\.\[GRID_SETTING\]/);
  assert.match(draftSource, /export const FONTS_DIR_SETTING = 'fontsDir';/);
  assert.match(draftSource, /export const FONTS_DIR_OVERRIDE_FIELD = 'fontsDirOverride';/);
  assert.match(draftSource, /fontsDirOverride: keep\.fontsDirOverride \?\? null,/);
  assert.match(draftSource, /export const REF_PATH_TYPE_SETTING = 'refPathType';/);
  assert.match(draftSource, /snapshot\?\.\[REF_PATH_TYPE_SETTING\]/);
  assert.match(draftSource, /refPathType: keep\.refPathType \?\? null,/);
  assert.match(draftSource, /value: draft\.refPathType,/);
  assert.match(draftSource, /value: seconds/);
  assert.match(draftSource, /value: draft\.zoomWheel/);
  assert.match(draftSource, /value: draft\.formatNoticeEnabled/);
  assert.match(draftSource, /value: supportPathsPayload\(draft\.supportPaths\)/);
  assert.match(draftSource, /value: draft\.grid/);
  assert.match(draftSource, /value: crosshair/);
  assert.match(draftSource, /value: pickbox/);
  assert.match(draftSource, /field: WGPU_BACKEND_SETTING,\s*\n\s*key: WGPU_BACKEND_SETTING,\s*\n\s*value: draft\.wgpuBackend,/);
  assert.match(draftSource, /field: MSAA_MODE_SETTING,\s*\n\s*key: MSAA_MODE_SETTING,\s*\n\s*value: draft\.msaaMode,/);
  assert.doesNotMatch(draftSource, /invoke\(|localStorage|sessionStorage/);
});

test('General auto-save, format notice and Compatibility wheel are real controls; unrelated rows stay disabled', async () => {
  const source = await readModule('domains/concept/ConceptPreferencesPageContent.tsx');
  const generalSource = await readModule('domains/concept/ConceptPreferencesGeneralPage.tsx');
  const general = generalSource.slice(generalSource.indexOf('export function ConceptPreferencesGeneralPage'));
  const compatibility = source.slice(source.indexOf('function CompatibilityPage'), source.indexOf('interface PreferencesPageControls'));

  assert.match(general, /id="concept-preferences-auto-save"/);
  assert.match(general, /checked=\{conceptPreferencesAutoSaveEnabled\(draft\)\}/);
  assert.match(general, /disabled=\{!available \|\| busy\}/);
  assert.match(general, /onChange=\{event => onAutoSave\(event\.target\.checked\)\}/);
  assert.match(general, /id="concept-preferences-auto-save-seconds"/);
  assert.match(general, /type="number"/);
  assert.match(general, /min=\{0\}[\s\S]{0,80}max=\{3600\}/);
  assert.match(general, /value=\{secondsText \?\? ''\}/);
  assert.match(general, /onChange=\{event => onRecoverySecondsText\(event\.target\.value\)\}/);
  assert.match(general, /concept\.preferences\.general\.auto_save_hint/);
  assert.doesNotMatch(general, /readOnly/, 'the auto-save controls are editable when the setting is available');

  assert.match(general, /id="concept-preferences-format-notice"/);
  assert.match(general, /checked=\{draft\.formatNoticeEnabled === true\}/);
  assert.match(general, /disabled=\{!noticeAvailable \|\| busy\}/);
  assert.match(general, /onChange=\{event => onFormatNotice\(event\.target\.checked\)\}/);
  assert.match(general, /concept\.preferences\.general\.format_notice_hint/);
  assert.match(general, /DisabledCheck t=\{t\} id="concept-preferences-urgent-only" labelKey="concept\.preferences\.general\.urgent_only"/);
  assert.match(general, /id="concept-preferences-create-backup"/);
  assert.match(general, /id="concept-preferences-auto-fix"/);
  assert.match(compatibility, /id="concept-preferences-invert-wheel"/);
  assert.match(compatibility, /checked=\{draft\.zoomWheel === true\}/);
  assert.match(compatibility, /disabled=\{!available \|\| busy\}/);
  assert.match(compatibility, /onChange=\{event => onZoomWheel\(event\.target\.checked\)\}/);
  assert.match(compatibility, /concept\.preferences\.compatibility\.invert_wheel_hint/);
  assert.match(compatibility, /id="concept-preferences-bounding-box" labelKey="concept\.preferences\.compatibility\.bounding_box"/);
  assert.doesNotMatch(compatibility, /readOnly/);
});
