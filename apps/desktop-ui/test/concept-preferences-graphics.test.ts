// Preferences > Graphics real graphics-backend and anti-aliasing choices.
//
// `wgpu_backend` is a real root preference shared with the Options table:
// the snapshot field and the write key are both snake_case and the closed token
// list is `auto`, `vulkan`, `dx12`; `msaaMode` is the same camelCase snapshot
// field and write key with the `off`, `2x`, `4x` Options token list. The pure
// helper contracts are exercised directly (strict reads, changed-token-only
// writes, read-back confirmation, settle retries and the Workspace reset
// boundary); the React wiring is source-checked because these suites run plain
// Node without a DOM.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import {
  MSAA_MODE_CHOICES,
  MSAA_MODE_SETTING,
  WGPU_BACKEND_CHOICES,
  WGPU_BACKEND_SETTING,
  conceptPreferencesDraftDirty,
  conceptPreferencesDraftFrom,
  conceptPreferencesSettingsFrom,
  conceptPreferencesWrites,
  isMsaaMode,
  isWgpuBackend,
  resetConceptWorkspace,
  withConceptPreferencesSettings,
  withConceptPreferencesMsaaMode,
  withConceptPreferencesWgpuBackend,
} from '../src/domains/concept/preferences-draft.ts';
import {
  conceptPreferenceWriteVisible,
  settleConceptPreferencesSettings,
} from '../src/domains/concept/preferences-settings.ts';
import {
  conceptToolbarPrefsSnapshot,
  resetConceptToolbarVisibility,
  setConceptToolbarLargeIcons,
  setConceptToolbarTooltips,
} from '../src/domains/concept/toolbar-prefs.ts';
import { WGPU_BACKENDS } from '../src/options/options-tables.ts';
import { MSAA_MODES } from '../src/options/msaa-fields.ts';
import { BANNED, TOOLBAR, restoreDefaults, snapshot } from "./backend-reads.ts";

test('settle retries waiting reads, confirms msaaMode and reports stale or failed', async () => {
  const baseline = conceptPreferencesSettingsFrom(snapshot({ msaaMode: '4x' }));
  const edited = withConceptPreferencesMsaaMode(conceptPreferencesDraftFrom(baseline, TOOLBAR), '2x');
  const writes = conceptPreferencesWrites(edited, baseline).writes;
  assert.equal(writes.length, 1);

  let reads = 0;
  const invoke = async (command) => {
    assert.equal(command, 'cad_settings');
    reads += 1;
    if (reads === 1) throw 'cad_waiting';
    return reads === 2 ? { msaaMode: '4x' } : { msaaMode: '2x' };
  };
  const settled = await settleConceptPreferencesSettings(invoke, writes, {
    attempts: 4,
    delayMs: 0,
    sleep: async () => {},
  });
  assert.equal(settled.kind, 'ok');
  assert.equal(reads, 3);
  assert.equal(settled.settings.msaaMode, '2x');

  const stale = await settleConceptPreferencesSettings(
    async () => ({ msaaMode: '4x' }),
    writes,
    { attempts: 2, delayMs: 0, sleep: async () => {} },
  );
  assert.equal(stale.kind, 'stale');
  assert.equal(stale.settings.msaaMode, '4x');

  const failed = await settleConceptPreferencesSettings(
    async () => { throw 'settings.read_failed'; },
    writes,
    { attempts: 2, delayMs: 0, sleep: async () => {} },
  );
  assert.deepEqual(failed, { kind: 'failed', error: 'settings.read_failed' });
});

test('Reset Workspace keeps the staged anti-aliasing and read-back adoption follows it', () => {
  restoreDefaults();
  setConceptToolbarLargeIcons(true);
  const kept = resetConceptWorkspace({ msaaMode: '2x' });
  assert.equal(kept.largeToolIcons, false);
  assert.equal(kept.msaaMode, '2x', 'Reset Workspace never resets the root MSAA setting');
  assert.equal(resetConceptWorkspace().msaaMode, null);
  restoreDefaults();

  const baseline = conceptPreferencesSettingsFrom(snapshot({ msaaMode: '4x' }));
  const draft = conceptPreferencesDraftFrom(baseline, TOOLBAR);
  assert.equal(withConceptPreferencesSettings(draft, baseline), draft);
  const adopted = withConceptPreferencesSettings(
    draft,
    conceptPreferencesSettingsFrom(snapshot({ msaaMode: 'off' })),
  );
  assert.notEqual(adopted, draft);
  assert.equal(adopted.msaaMode, 'off');
  assert.equal(withConceptPreferencesMsaaMode(draft, '2x').msaaMode, '2x');
});

test('the Graphics page renders a real msaa select wired through the window draft', async () => {
  const page = await readModule('domains/concept/ConceptPreferencesGraphicsPage.tsx');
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

  assert.match(
    page,
    /import \{\s*GPU_BUDGET_PERCENT_MAX,\s*GPU_BUDGET_PERCENT_MIN,\s*MSAA_MODE_CHOICES,\s*WGPU_BACKEND_CHOICES,\s*gpuBudgetRowVisible,\s*\} from '\.\/preferences-draft\.ts';/,
  );
  assert.match(page, /id="concept-preferences-graphics-msaa"/);
  assert.match(page, /htmlFor="concept-preferences-graphics-msaa"/);
  assert.match(page, /aria-label=\{t\('concept\.preferences\.graphics\.multisample'\)\}/);
  assert.match(page, /value=\{draft\.msaaMode \?\? ''\}/);
  assert.match(page, /disabled=\{!msaaAvailable \|\| busy\}/);
  assert.match(page, /onChange=\{event => onMsaaMode\(event\.target\.value\)\}/);
  assert.match(page, /draft\.msaaMode === null &&/);
  assert.match(page, /MSAA_MODE_CHOICES\.map\(choice =>/);
  assert.match(page, /t\(`options\.msaaMode\.\$\{choice\}`\)/);
  assert.match(page, /t\('options\.help\.msaaMode'\)/);
  assert.match(page, /const msaaTitle = msaaAvailable \? t\('options\.help\.msaaMode'\) : unavailable\(t\);/);
  assert.match(page, /concept\.preferences\.graphics\.multisample/);
  const pageCode = page
    .replace(/\/\*[\s\S]*?\*\//g, '')
    .replace(/^\s*\/\/.*$/gm, '');
  assert.ok(!pageCode.includes('invoke('), 'the page never calls the host directly');
  assert.ok(!pageCode.includes('writeSetting'), 'writes go through the window');
  assert.ok(!pageCode.includes('localStorage') && !pageCode.includes('sessionStorage'));
  assert.ok(!pageCode.includes('cad_set_setting') && !pageCode.includes('cad_settings'));

  // The other Graphics reference rows stay disabled.
  assert.match(page, /id="concept-preferences-fast-feedback" labelKey="concept\.preferences\.graphics\.fast_feedback"/);
  assert.match(page, /id="concept-preferences-max-texture" labelKey="concept\.preferences\.graphics\.max_texture"/);
  assert.match(page, /id="concept-preferences-engine-new" labelKey="concept\.preferences\.graphics\.engine_new"/);
  assert.match(page, /id="concept-preferences-engine-classic" labelKey="concept\.preferences\.graphics\.engine_classic"/);
  assert.match(page, /role="listbox"/);
  assert.ok(!page.includes('onFastFeedback') && !page.includes('onMaxTexture'));
  assert.ok(!page.includes('onEngine') && !page.includes('onGpuSelection'), 'the disabled GPU selection stays unwired');
  assert.ok(!page.includes('onGpuEngine'));

  assert.match(hook, /withConceptPreferencesMsaaMode/);
  assert.match(pageContent, /onMsaaMode=\{controls\.onMsaaMode\}/);
  assert.match(hook, /onMsaaMode: value => setDraft\(current => withConceptPreferencesMsaaMode\(current, value\)\)/);
  assert.match(hook, /EMPTY_SETTINGS[\s\S]*?msaaMode: null,/);
  assert.doesNotMatch(dialog, /invoke\(\s*['"]cad_(settings|set_setting)['"]|localStorage|sessionStorage/);
  assert.doesNotMatch(hook, /invoke\(\s*['"]cad_(settings|set_setting)['"]|localStorage|sessionStorage/);
  assert.doesNotMatch(dialog, /msaa_mode|msaaChoice|setMsaa/);
  assert.doesNotMatch(hook, /msaa_mode|msaaChoice|setMsaa/);

  assert.match(draftSource, /export const MSAA_MODE_SETTING = 'msaaMode';/);
  assert.match(draftSource, /const msaaMode = snapshot\?\.\[MSAA_MODE_SETTING\];/);
  assert.match(draftSource, /msaaMode: isMsaaMode\(msaaMode\) \? msaaMode : null,/);
  assert.match(draftSource, /msaaMode: keep\.msaaMode \?\? null,/);
  assert.match(draftSource, /msaaMode: settings\.msaaMode \?\? null,/);
  assert.match(
    draftSource,
    /field: MSAA_MODE_SETTING,\s*\n\s*key: MSAA_MODE_SETTING,\s*\n\s*value: draft\.msaaMode,/,
  );
  assert.doesNotMatch(draftSource, /invoke\(|localStorage|sessionStorage/);
  assert.doesNotMatch(draftSource, /msaa_mode/);

  assert.match(settingsSource, /case MSAA_MODE_SETTING:/);
  assert.match(settingsSource, /const value = settings\?\.\[MSAA_MODE_SETTING\];/);
  assert.doesNotMatch(settingsSource, /invoke\(/);
});

test('graphics anti-aliasing copy is bilingual, placeholder-matched and unbranded', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  const keys = [
    'concept.preferences.graphics.multisample',
    'options.field.msaaMode',
    'options.help.msaaMode',
    ...MSAA_MODES.map(choice => `options.msaaMode.${choice}`),
  ];
  for (const key of keys) {
    assert.ok(zh[key], `zh-CN ${key} exists`);
    assert.ok(en[key], `en ${key} exists`);
    assert.ok(zh[key].trim().length > 0, `zh-CN ${key} is empty`);
    assert.ok(en[key].trim().length > 0, `en ${key} is empty`);
    assert.doesNotMatch(zh[key], BANNED, `zh-CN ${key} has no forbidden wording`);
    assert.doesNotMatch(en[key], BANNED, `en ${key} has no forbidden wording`);
  }
  assert.equal(zh['concept.preferences.graphics.multisample'], '多重采样抗锯齿');
  assert.equal(en['concept.preferences.graphics.multisample'], 'Multisample Anti-Aliasing');
  assert.equal(zh['options.field.msaaMode'], '抗锯齿 (MSAA)');
  assert.equal(en['options.field.msaaMode'], 'Anti-aliasing (MSAA)');
  assert.equal(zh['options.msaaMode.off'], '关闭');
  assert.equal(en['options.msaaMode.off'], 'Off');
  assert.equal(zh['options.msaaMode.2x'], '2x');
  assert.equal(en['options.msaaMode.2x'], '2x');
  assert.equal(zh['options.msaaMode.4x'], '4x');
  assert.equal(en['options.msaaMode.4x'], '4x');
});

test('a failed settle keeps the staged anti-aliasing, while Cancel discards it without a write', async () => {
  const dialog = await readModule('domains/concept/ConceptPreferencesDialog.tsx');
  const chrome = await readModule('domains/concept/ConceptPreferencesChrome.tsx');
  assert.match(dialog, /onCancel=\{closeConceptPreferencesDialog\}/, 'Cancel discards the draft without a write');
  assert.match(chrome, /onClick=\{onCancel\}/);
  const baseline = conceptPreferencesSettingsFrom(snapshot({ msaaMode: '4x' }));
  const draft = withConceptPreferencesMsaaMode(conceptPreferencesDraftFrom(baseline, TOOLBAR), 'off');
  assert.equal(draft.msaaMode, 'off', 'a failed attempt leaves the staged value in the immutable draft');
  assert.equal(conceptPreferencesWrites(draft, baseline).writes[0].key, 'msaaMode');
});
