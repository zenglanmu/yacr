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
    ...overrides,
  });
}

function restoreDefaults() {
  resetConceptToolbarVisibility();
  setConceptToolbarLargeIcons(false);
  setConceptToolbarTooltips(true);
}

test('the graphics backend reads the real wgpu_backend root key with a strict token list', () => {
  assert.equal(WGPU_BACKEND_SETTING, 'wgpu_backend');
  assert.deepEqual(WGPU_BACKENDS, ['auto', 'vulkan', 'dx12']);
  assert.deepEqual(WGPU_BACKEND_CHOICES, WGPU_BACKENDS);

  for (const token of WGPU_BACKENDS) {
    assert.equal(isWgpuBackend(token), true);
    assert.equal(conceptPreferencesSettingsFrom({ wgpu_backend: token }).wgpuBackend, token);
  }
  for (const invalid of ['metal', 'DX12', 'Vulkan', ' auto', 'auto ', '', 0, 1, true, null, undefined, {}, []]) {
    assert.equal(isWgpuBackend(invalid), false, `${String(invalid)} is not a backend token`);
    assert.equal(
      conceptPreferencesSettingsFrom({ wgpu_backend: invalid }).wgpuBackend,
      null,
      `${String(invalid)} is unavailable rather than auto`,
    );
  }
  assert.equal(conceptPreferencesSettingsFrom({}).wgpuBackend, null, 'a missing key is unavailable, never auto');
  assert.equal(
    conceptPreferencesSettingsFrom({ wgpuBackend: 'vulkan' }).wgpuBackend,
    null,
    'the camelCase name is not the read field',
  );
  assert.equal(conceptPreferencesSettingsFrom(null).wgpuBackend, null);
});

test('the draft seeds wgpu_backend and writes only a changed token', () => {
  const baseline = conceptPreferencesSettingsFrom(snapshot());
  assert.equal(baseline.wgpuBackend, 'auto');
  const draft = conceptPreferencesDraftFrom(baseline, TOOLBAR);
  assert.equal(draft.wgpuBackend, 'auto');
  assert.deepEqual(conceptPreferencesWrites(draft, baseline), { writes: [], error: null });
  assert.equal(conceptPreferencesDraftDirty(draft, baseline, TOOLBAR), false);

  const edited = withConceptPreferencesWgpuBackend(draft, 'vulkan');
  assert.notEqual(edited, draft);
  assert.equal(draft.wgpuBackend, 'auto', 'staging never mutates the old draft');
  assert.equal(edited.wgpuBackend, 'vulkan');
  assert.deepEqual(conceptPreferencesWrites(edited, baseline), {
    writes: [{ field: WGPU_BACKEND_SETTING, key: 'wgpu_backend', value: 'vulkan' }],
    error: null,
  });
  assert.equal(conceptPreferencesDraftDirty(edited, baseline, TOOLBAR), true);

  assert.equal(withConceptPreferencesWgpuBackend(draft, 'auto'), draft);
  assert.equal(withConceptPreferencesWgpuBackend(edited, 'vulkan'), edited);
  for (const invalid of ['metal', 'DX12', '', ' dx12']) {
    assert.equal(withConceptPreferencesWgpuBackend(draft, invalid), draft);
  }
  assert.deepEqual(conceptPreferencesWrites(edited, baseline).writes.length, 1);

  const missing = conceptPreferencesSettingsFrom({});
  const unavailable = conceptPreferencesDraftFrom(missing, TOOLBAR);
  assert.equal(unavailable.wgpuBackend, null);
  assert.equal(withConceptPreferencesWgpuBackend(unavailable, 'vulkan'), unavailable);
  assert.deepEqual(conceptPreferencesWrites(unavailable, missing), { writes: [], error: null });
  assert.equal(conceptPreferencesDraftDirty(unavailable, missing, TOOLBAR), false);
  assert.deepEqual(
    conceptPreferencesWrites(unavailable, baseline),
    { writes: [], error: null },
    'a known baseline never turns an unavailable draft into a write',
  );
});

test('read-back confirmation requires the exact wgpu_backend string', () => {
  const baseline = conceptPreferencesSettingsFrom(snapshot({ wgpu_backend: 'auto' }));
  const edited = withConceptPreferencesWgpuBackend(conceptPreferencesDraftFrom(baseline, TOOLBAR), 'dx12');
  const writes = conceptPreferencesWrites(edited, baseline).writes;
  assert.equal(writes.length, 1);
  const [write] = writes;
  assert.equal(write.key, 'wgpu_backend');
  assert.equal(write.value, 'dx12');

  assert.equal(conceptPreferenceWriteVisible({ wgpu_backend: 'dx12' }, write), true);
  for (const bad of [
    { wgpu_backend: 'auto' },
    { wgpu_backend: 'dx12 ' },
    { wgpu_backend: 'DX12' },
    { wgpu_backend: 'vulkan' },
    { wgpu_backend: 12 },
    { wgpu_backend: null },
    { wgpuBackend: 'dx12' },
    {},
  ]) {
    assert.equal(
      conceptPreferenceWriteVisible(bad, write),
      false,
      `${JSON.stringify(bad)} is not the written token`,
    );
  }
});

test('settle retries waiting reads, confirms wgpu_backend and reports stale or failed', async () => {
  const baseline = conceptPreferencesSettingsFrom(snapshot({ wgpu_backend: 'auto' }));
  const edited = withConceptPreferencesWgpuBackend(conceptPreferencesDraftFrom(baseline, TOOLBAR), 'vulkan');
  const writes = conceptPreferencesWrites(edited, baseline).writes;
  assert.equal(writes.length, 1);

  let reads = 0;
  const invoke = async (command) => {
    assert.equal(command, 'cad_settings');
    reads += 1;
    if (reads === 1) throw 'cad_waiting';
    return reads === 2 ? { wgpu_backend: 'auto' } : { wgpu_backend: 'vulkan' };
  };
  const settled = await settleConceptPreferencesSettings(invoke, writes, {
    attempts: 4,
    delayMs: 0,
    sleep: async () => {},
  });
  assert.equal(settled.kind, 'ok');
  assert.equal(reads, 3);
  assert.equal(settled.settings.wgpu_backend, 'vulkan');

  const stale = await settleConceptPreferencesSettings(
    async () => ({ wgpu_backend: 'auto' }),
    writes,
    { attempts: 2, delayMs: 0, sleep: async () => {} },
  );
  assert.equal(stale.kind, 'stale');
  assert.equal(stale.settings.wgpu_backend, 'auto');

  const failed = await settleConceptPreferencesSettings(
    async () => { throw 'settings.read_failed'; },
    writes,
    { attempts: 2, delayMs: 0, sleep: async () => {} },
  );
  assert.deepEqual(failed, { kind: 'failed', error: 'settings.read_failed' });
});

test('Reset Workspace keeps the staged backend and read-back adoption follows it', () => {
  restoreDefaults();
  setConceptToolbarLargeIcons(true);
  assert.equal(conceptToolbarPrefsSnapshot().largeIcons, true);
  const kept = resetConceptWorkspace({ wgpuBackend: 'vulkan' });
  assert.equal(kept.largeToolIcons, false);
  assert.equal(kept.wgpuBackend, 'vulkan', 'Reset Workspace never resets the root graphics backend');
  assert.equal(resetConceptWorkspace().wgpuBackend, null);
  restoreDefaults();

  const baseline = conceptPreferencesSettingsFrom(snapshot({ wgpu_backend: 'auto' }));
  const draft = conceptPreferencesDraftFrom(baseline, TOOLBAR);
  assert.equal(withConceptPreferencesSettings(draft, baseline), draft);
  const adopted = withConceptPreferencesSettings(
    draft,
    conceptPreferencesSettingsFrom(snapshot({ wgpu_backend: 'dx12' })),
  );
  assert.notEqual(adopted, draft);
  assert.equal(adopted.wgpuBackend, 'dx12');
  assert.equal(withConceptPreferencesWgpuBackend(draft, 'vulkan').wgpuBackend, 'vulkan');
});

test('the Graphics page renders a real backend select wired through the window draft', async () => {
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

  assert.match(page, /export function ConceptPreferencesGraphicsPage\(/);
  assert.match(page, /id="concept-preferences-graphics-backend"/);
  assert.match(page, /htmlFor="concept-preferences-graphics-backend"/);
  assert.match(page, /<select/);
  assert.match(page, /className="concept-preferences__select"/);
  assert.match(page, /aria-label=\{t\('concept\.preferences\.graphics\.backend'\)\}/);
  assert.match(page, /value=\{draft\.wgpuBackend \?\? ''\}/);
  assert.match(page, /disabled=\{!backendAvailable \|\| busy\}/);
  assert.match(page, /onChange=\{event => onWgpuBackend\(event\.target\.value\)\}/);
  assert.match(page, /draft\.wgpuBackend === null &&/);
  assert.match(page, /<option value="" disabled>\{t\('concept\.preferences\.unavailable'\)\}<\/option>/);
  assert.match(page, /WGPU_BACKEND_CHOICES\.map\(choice =>/);
  assert.match(page, /t\(`options\.wgpuBackend\.\$\{choice\}`\)/);
  assert.match(page, /concept\.preferences\.graphics\.backend_hint/);
  assert.match(page, /title=\{unavailable\(t\)\}/);
  assert.ok(page.includes('concept.preferences.graphics.gpu_selection'), 'disabled reference rows stay');
  assert.ok(page.includes('DisabledCheck'), 'the shared disabled rows stay');
  assert.ok(!page.includes('invoke('), 'the page never calls the host directly');
  assert.ok(!page.includes('writeSetting'), 'writes go through the window');
  assert.ok(!page.includes('localStorage') && !page.includes('sessionStorage'));

  assert.match(pageContent, /import \{ ConceptPreferencesGraphicsPage \} from '\.\/ConceptPreferencesGraphicsPage\.tsx';/);
  assert.match(pageContent, /<ConceptPreferencesGraphicsPage/);
  assert.match(pageContent, /onWgpuBackend=\{controls\.onWgpuBackend\}/);
  assert.match(hook, /onWgpuBackend: value => setDraft\(current => withConceptPreferencesWgpuBackend\(current, value\)\)/);
  assert.match(hook, /EMPTY_SETTINGS[\s\S]*?wgpuBackend: null,/);
  assert.match(hook, /readSettings\(invoke\)/);
  assert.match(hook, /writeSetting\(invoke, write\.key, write\.value\)/);
  assert.match(hook, /settleConceptPreferencesSettings\(invoke, planned\.writes\)/);
  assert.doesNotMatch(dialog, /invoke\(\s*['"]cad_(settings|set_setting)['"]|localStorage|sessionStorage/);
  assert.doesNotMatch(hook, /invoke\(\s*['"]cad_(settings|set_setting)['"]|localStorage|sessionStorage/);
  assert.doesNotMatch(dialog, /cad_(get|set)_wgpu|graphicsBackend/);
  assert.doesNotMatch(hook, /cad_(get|set)_wgpu|graphicsBackend/);

  assert.match(draftSource, /export const WGPU_BACKEND_SETTING = 'wgpu_backend';/);
  assert.match(draftSource, /const wgpuBackend = snapshot\?\.\[WGPU_BACKEND_SETTING\];/);
  assert.match(draftSource, /wgpuBackend: isWgpuBackend\(wgpuBackend\) \? wgpuBackend : null,/);
  assert.match(draftSource, /wgpuBackend: keep\.wgpuBackend \?\? null,/);
  assert.match(
    draftSource,
    /field: WGPU_BACKEND_SETTING,\s*\n\s*key: WGPU_BACKEND_SETTING,\s*\n\s*value: draft\.wgpuBackend,/,
  );
  assert.doesNotMatch(draftSource, /invoke\(|localStorage|sessionStorage/);

  assert.match(settingsSource, /case WGPU_BACKEND_SETTING:/);
  assert.match(settingsSource, /typeof value === 'string' && value === write\.value/);
  assert.doesNotMatch(settingsSource, /invoke\(/);
});

test('a failed settle keeps the staged backend, while Cancel discards it without a write', async () => {
  const dialog = await readModule('domains/concept/ConceptPreferencesDialog.tsx');
  const hook = await readModule('domains/concept/useConceptPreferencesDialog.ts');
  const chrome = await readModule('domains/concept/ConceptPreferencesChrome.tsx');
  const confirm = hook.slice(hook.indexOf('async function confirm'), hook.indexOf('function resetWorkspace'));
  assert.match(
    confirm,
    /if \(result\.kind !== 'accepted'\) \{\s*setError\(t\('concept\.preferences\.error\.write_failed', \{ reason: result\.code \}\)\);\s*return;/,
    'a refused write reports the host code and keeps the draft',
  );
  assert.match(
    confirm,
    /if \(settled\.kind !== 'ok'\) \{[\s\S]*?setError\(t\('concept\.preferences\.error\.confirm_failed'[\s\S]*?return;/,
    'an unconfirmed read-back keeps the dialog draft',
  );
  assert.match(
    confirm,
    /setBaseline\(next\);[\s\S]*?applyConceptPreferencesToolbarDraft\(draft\);[\s\S]*?closeConceptPreferencesDialog\(\);/,
    'only the confirmed read-back closes the window',
  );
  assert.match(dialog, /onCancel=\{closeConceptPreferencesDialog\}/, 'Cancel discards the draft without a write');
  assert.match(chrome, /onClick=\{onCancel\}/);
  assert.match(hook, /event\.key !== 'Escape'/);

  const baseline = conceptPreferencesSettingsFrom(snapshot());
  const draft = withConceptPreferencesWgpuBackend(conceptPreferencesDraftFrom(baseline, TOOLBAR), 'dx12');
  assert.equal(draft.wgpuBackend, 'dx12', 'a failed attempt leaves the staged value in the immutable draft');
  assert.equal(conceptPreferencesWrites(draft, baseline).writes[0].key, 'wgpu_backend');
});

test('graphics backend copy and option choices are bilingual, placeholder-matched and unbranded', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  const keys = [
    'concept.preferences.graphics.backend',
    'concept.preferences.graphics.backend_hint',
    ...WGPU_BACKENDS.map(choice => `options.wgpuBackend.${choice}`),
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
  assert.equal(zh['concept.preferences.graphics.backend'], '图形后端');
  assert.equal(en['concept.preferences.graphics.backend'], 'Graphics Backend');
  assert.match(zh['concept.preferences.graphics.backend_hint'], /下次启动/);
  assert.match(en['concept.preferences.graphics.backend_hint'], /next time/i);
  assert.equal(zh['options.wgpuBackend.auto'], '自动');
  assert.equal(zh['options.wgpuBackend.vulkan'], 'Vulkan');
  assert.equal(zh['options.wgpuBackend.dx12'], 'DirectX 12');
  assert.equal(en['options.wgpuBackend.auto'], 'Auto');
  assert.equal(en['options.wgpuBackend.vulkan'], 'Vulkan');
  assert.equal(en['options.wgpuBackend.dx12'], 'DirectX 12');

  const zhKeys = Object.keys(zh).filter(key => key.startsWith('concept.preferences.graphics.')).sort();
  const enKeys = Object.keys(en).filter(key => key.startsWith('concept.preferences.graphics.')).sort();
  assert.deepEqual(zhKeys, enKeys, 'the two catalogs carry the same Graphics keys');
});

test('the real backend select reuses the measured Preferences select and hint styling', async () => {
  const css = await readModule('domains/concept/concept-preferences.css');
  assert.match(css, /\.concept-preferences__select \{[^}]*?width:\s*116px/);
  assert.match(css, /\.concept-preferences__select:disabled[^{]*\{[^}]*?background:\s*#f5f5f5/);
  assert.match(css, /\.concept-preferences__hint \{[^}]*?color:\s*#5a5a5a/);
  assert.doesNotMatch(css, BANNED);

  const page = await readModule('domains/concept/ConceptPreferencesGraphicsPage.tsx');
  assert.match(page, /className="concept-preferences__row"/);
  assert.match(page, /concept-preferences__label--disabled/);
  assert.match(page, /title=\{backendTitle\}/);
  assert.match(
    page,
    /const backendTitle = backendAvailable\s*\n\s*\? t\('concept\.preferences\.graphics\.backend_hint'\)\s*\n\s*: unavailable\(t\);/,
  );
  assert.doesNotMatch(page, /aria-hidden="true"/);
});

test('the graphics anti-aliasing reads the real msaaMode key with the strict Options token list', () => {
  assert.equal(MSAA_MODE_SETTING, 'msaaMode');
  assert.deepEqual(MSAA_MODES, ['off', '2x', '4x']);
  assert.deepEqual(MSAA_MODE_CHOICES, MSAA_MODES);

  for (const token of MSAA_MODES) {
    assert.equal(isMsaaMode(token), true);
    assert.equal(conceptPreferencesSettingsFrom({ msaaMode: token }).msaaMode, token);
  }
  for (const invalid of ['8x', '1x', '4', 'OFF', '2X', ' off', '4x ', '', 0, 2, true, null, undefined, {}, []]) {
    assert.equal(isMsaaMode(invalid), false, `${String(invalid)} is not an MSAA token`);
    assert.equal(
      conceptPreferencesSettingsFrom({ msaaMode: invalid }).msaaMode,
      null,
      `${String(invalid)} is unavailable rather than a default`,
    );
  }
  assert.equal(conceptPreferencesSettingsFrom({}).msaaMode, null, 'a missing key is unavailable, never 4x');
  assert.equal(
    conceptPreferencesSettingsFrom({ msaa_mode: '2x' }).msaaMode,
    null,
    'the snake_case name is not the read field',
  );
  assert.equal(
    conceptPreferencesSettingsFrom({ msaa: '2x' }).msaaMode,
    null,
    'the schema leaf is not the read field',
  );
  assert.equal(conceptPreferencesSettingsFrom(null).msaaMode, null);
});

test('the draft seeds msaaMode and writes only a changed token', () => {
  const baseline = conceptPreferencesSettingsFrom(snapshot());
  assert.equal(baseline.msaaMode, '4x');
  const draft = conceptPreferencesDraftFrom(baseline, TOOLBAR);
  assert.equal(draft.msaaMode, '4x');
  assert.deepEqual(conceptPreferencesWrites(draft, baseline), { writes: [], error: null });
  assert.equal(conceptPreferencesDraftDirty(draft, baseline, TOOLBAR), false);

  const edited = withConceptPreferencesMsaaMode(draft, '2x');
  assert.notEqual(edited, draft);
  assert.equal(draft.msaaMode, '4x', 'staging never mutates the old draft');
  assert.equal(edited.msaaMode, '2x');
  assert.deepEqual(conceptPreferencesWrites(edited, baseline), {
    writes: [{ field: MSAA_MODE_SETTING, key: 'msaaMode', value: '2x' }],
    error: null,
  });
  assert.equal(conceptPreferencesDraftDirty(edited, baseline, TOOLBAR), true);

  assert.equal(withConceptPreferencesMsaaMode(draft, '4x'), draft);
  assert.equal(withConceptPreferencesMsaaMode(edited, '2x'), edited);
  for (const invalid of ['8x', '1x', 'OFF', '', ' 2x']) {
    assert.equal(withConceptPreferencesMsaaMode(draft, invalid), draft);
  }

  const both = withConceptPreferencesMsaaMode(
    withConceptPreferencesWgpuBackend(draft, 'vulkan'),
    'off',
  );
  assert.deepEqual(conceptPreferencesWrites(both, baseline).writes, [
    { field: WGPU_BACKEND_SETTING, key: 'wgpu_backend', value: 'vulkan' },
    { field: MSAA_MODE_SETTING, key: 'msaaMode', value: 'off' },
  ]);

  const missing = conceptPreferencesSettingsFrom({});
  const unavailable = conceptPreferencesDraftFrom(missing, TOOLBAR);
  assert.equal(unavailable.msaaMode, null);
  assert.equal(withConceptPreferencesMsaaMode(unavailable, '2x'), unavailable);
  assert.deepEqual(conceptPreferencesWrites(unavailable, missing), { writes: [], error: null });
  assert.equal(conceptPreferencesDraftDirty(unavailable, missing, TOOLBAR), false);
  assert.deepEqual(
    conceptPreferencesWrites(unavailable, baseline),
    { writes: [], error: null },
    'a known baseline never turns an unavailable draft into a write',
  );
});

test('read-back confirmation requires the exact msaaMode string', () => {
  const baseline = conceptPreferencesSettingsFrom(snapshot({ msaaMode: '4x' }));
  const edited = withConceptPreferencesMsaaMode(conceptPreferencesDraftFrom(baseline, TOOLBAR), 'off');
  const writes = conceptPreferencesWrites(edited, baseline).writes;
  assert.equal(writes.length, 1);
  const [write] = writes;
  assert.equal(write.key, 'msaaMode');
  assert.equal(write.value, 'off');

  assert.equal(conceptPreferenceWriteVisible({ msaaMode: 'off' }, write), true);
  for (const bad of [
    { msaaMode: '4x' },
    { msaaMode: 'off ' },
    { msaaMode: 'OFF' },
    { msaaMode: '2x' },
    { msaaMode: 0 },
    { msaaMode: null },
    { msaa_mode: 'off' },
    {},
  ]) {
    assert.equal(
      conceptPreferenceWriteVisible(bad, write),
      false,
      `${JSON.stringify(bad)} is not the written token`,
    );
  }
});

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
