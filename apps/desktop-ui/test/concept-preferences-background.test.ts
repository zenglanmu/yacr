// Preferences > Workspace real model/paper background colours.
//
// `backgroundModel` and `backgroundPaper` are real root settings shared with
// Options > Display. They are read from `cad_settings` under the Options hex
// rule (strict `#RRGGBB`, canonical lowercase), staged in the Preferences draft
// with an editable hex text plus a native colour picker, and written only when
// changed through the single `cad_set_setting` seam. The pure helper contracts
// are exercised directly; the React wiring is source-checked because these
// suites run plain Node without a DOM.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import {
  BACKGROUND_MODEL_SETTING,
  BACKGROUND_PAPER_SETTING,
  THEME_SETTING,
  conceptPreferencesDraftDirty,
  conceptPreferencesDraftFrom,
  conceptPreferencesSettingsFrom,
  conceptPreferencesWrites,
  resetConceptWorkspace,
  withConceptPreferencesBackgroundModelText,
  withConceptPreferencesBackgroundPaperText,
  withConceptPreferencesGrid,
  withConceptPreferencesTheme,
} from '../src/domains/concept/preferences-draft.ts';
import {
  backgroundColourSettingFrom,
  backgroundPreferenceWriteVisible,
  canonicalBackgroundColour,
} from '../src/domains/concept/preferences-draft-background.ts';
import {
  conceptPreferenceWriteVisible,
  settleConceptPreferencesSettings,
} from '../src/domains/concept/preferences-settings.ts';
import { OPTIONS_FIELDS } from '../src/options/options-tables.ts';
import {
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
    apertureSize: 10,
    gripSize: 5,
    gripObjLimit: 100,
    snapSpacing: 0.5,
    leftDragPans: false,
    orbitSensitivityPercent: 100,
    pinchPanDeadzonePx: 12,
    pinchZoomDeadzonePx: 12,
    pinchSwitchChannel: false,
    axes: true,
    selectionHighlight: true,
    snapHints: true,
    snapEnabled: false,
    hoverPreview: true,
    navbarVisible: true,
    viewCubeIn2d: true,
    viewCubeIn3d: true,
    wgpu_backend: 'auto',
    msaaMode: '4x',
    theme: 'dark',
    backgroundModel: '#f0f0f0',
    backgroundPaper: '#ffffff',
    fontsDir: '/opt/fonts',
    fontsDirOverride: '/opt/fonts',
    fontsDirMissing: false,
    refPathType: null,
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

test('the background keys reuse the real Options colour rows', () => {
  assert.equal(BACKGROUND_MODEL_SETTING, 'backgroundModel');
  assert.equal(BACKGROUND_PAPER_SETTING, 'backgroundPaper');
  for (const [id, labelKey, helpKey] of [
    ['backgroundModel', 'options.field.backgroundModel', 'options.help.backgroundModel'],
    ['backgroundPaper', 'options.field.backgroundPaper', 'options.help.backgroundPaper'],
  ]) {
    const row = OPTIONS_FIELDS.find(field => field.id === id);
    assert.ok(row, `the Options ${id} row exists`);
    assert.equal(row.kind, 'color');
    assert.equal(row.wire, id);
    assert.equal(row.key, id);
    assert.equal(row.labelKey, labelKey);
    assert.equal(row.helpKey, helpKey);
  }
});

test('the snapshot reads both colours strictly and canonicalises lowercase', () => {
  assert.equal(backgroundColourSettingFrom('#A1B2C3'), '#a1b2c3');
  assert.equal(backgroundColourSettingFrom('#a1b2c3'), '#a1b2c3');
  for (const invalid of [
    undefined, null, '', ' ', '#fff', '#12345', '#1234567', '#gggggg', 'aabbcc',
    ' #aabbcc', '#aabbcc ', '#AABBCC\n', 0, 1, true, {}, ['#aabbcc'],
  ]) {
    assert.equal(
      backgroundColourSettingFrom(invalid),
      null,
      `${JSON.stringify(invalid)} is not a reported hex colour`,
    );
  }
  const mapped = conceptPreferencesSettingsFrom({
    backgroundModel: '#AbCdEf',
    backgroundPaper: '#010203',
  });
  assert.equal(mapped.backgroundModel, '#abcdef');
  assert.equal(mapped.backgroundPaper, '#010203');

  const missing = conceptPreferencesSettingsFrom({});
  assert.equal(missing.backgroundModel, null, 'a missing model colour is unavailable, never a guess');
  assert.equal(missing.backgroundPaper, null, 'a missing paper colour is unavailable, never a guess');
  const invalid = conceptPreferencesSettingsFrom({
    backgroundModel: '#12',
    backgroundPaper: 42,
  });
  assert.equal(invalid.backgroundModel, null);
  assert.equal(invalid.backgroundPaper, null);
  assert.equal(
    conceptPreferencesSettingsFrom({ modelBackground: '#112233' }).backgroundModel,
    null,
    'no other field is treated as the root model background',
  );
});

test('the draft seeds both colours and stages only changed canonical values', () => {
  const baseline = settingsOf({ backgroundModel: '#A1B2C3', backgroundPaper: '#d4e5f6' });
  const draft = conceptPreferencesDraftFrom(baseline, TOOLBAR);
  assert.equal(draft.backgroundModelText, '#a1b2c3');
  assert.equal(draft.backgroundPaperText, '#d4e5f6');
  assert.deepEqual(conceptPreferencesWrites(draft, baseline), { writes: [], error: null });
  assert.equal(conceptPreferencesDraftDirty(draft, baseline, TOOLBAR), false);

  const model = withConceptPreferencesBackgroundModelText(draft, '#112233');
  assert.notEqual(model, draft);
  assert.equal(draft.backgroundModelText, '#a1b2c3', 'staging never mutates the old draft');
  assert.equal(withConceptPreferencesBackgroundModelText(model, '#112233'), model);
  assert.deepEqual(conceptPreferencesWrites(model, baseline), {
    writes: [{ field: BACKGROUND_MODEL_SETTING, key: 'backgroundModel', value: '#112233' }],
    error: null,
  });
  assert.equal(conceptPreferencesDraftDirty(model, baseline, TOOLBAR), true);

  const paper = withConceptPreferencesBackgroundPaperText(draft, '#FF00AA');
  assert.equal(paper.backgroundPaperText, '#FF00AA', 'the draft keeps the editable text');
  assert.deepEqual(conceptPreferencesWrites(paper, baseline), {
    writes: [{ field: BACKGROUND_PAPER_SETTING, key: 'backgroundPaper', value: '#ff00aa' }],
    error: null,
  }, 'the write value is trimmed and lowercased');

  const whitespace = withConceptPreferencesBackgroundModelText(draft, ' #A1B2C3 ');
  assert.deepEqual(
    conceptPreferencesWrites(whitespace, baseline),
    { writes: [], error: null },
    'a trimmed case-insensitive match with the baseline is not a change',
  );
});

test('invalid hex text reports a neutral local error and sends no write', () => {
  const baseline = settingsOf();
  const draft = conceptPreferencesDraftFrom(baseline, TOOLBAR);
  const invalidModel = withConceptPreferencesBackgroundModelText(draft, '#12345');
  assert.deepEqual(conceptPreferencesWrites(invalidModel, baseline), {
    writes: [],
    error: 'invalid_background_model',
  });
  assert.equal(conceptPreferencesDraftDirty(invalidModel, baseline, TOOLBAR), true);
  assert.equal(canonicalBackgroundColour('#12345'), null);
  assert.equal(canonicalBackgroundColour('red'), null);
  assert.equal(canonicalBackgroundColour('#GGGGGG'), null);
  assert.equal(canonicalBackgroundColour(' #AABBCC '), '#aabbcc');

  const invalidPaper = withConceptPreferencesBackgroundPaperText(draft, '');
  assert.deepEqual(conceptPreferencesWrites(invalidPaper, baseline), {
    writes: [],
    error: 'invalid_background_paper',
  });

  const modelChanged = withConceptPreferencesBackgroundModelText(draft, '#101010');
  const both = withConceptPreferencesBackgroundPaperText(modelChanged, 'nope');
  assert.deepEqual(
    conceptPreferencesWrites(both, baseline),
    { writes: [], error: 'invalid_background_paper' },
    'an earlier valid change is not sent when a later field is invalid',
  );
  const modelInvalidAndPaperChanged = withConceptPreferencesBackgroundPaperText(
    invalidModel,
    '#202020',
  );
  assert.deepEqual(
    conceptPreferencesWrites(modelInvalidAndPaperChanged, baseline),
    { writes: [], error: 'invalid_background_model' },
  );
});

test('missing snapshot colours stay unavailable and are never staged or written', () => {
  const baseline = conceptPreferencesSettingsFrom({});
  const draft = conceptPreferencesDraftFrom(baseline, TOOLBAR);
  assert.equal(draft.backgroundModelText, null);
  assert.equal(draft.backgroundPaperText, null);
  assert.equal(withConceptPreferencesBackgroundModelText(draft, '#112233'), draft);
  assert.equal(withConceptPreferencesBackgroundPaperText(draft, '#112233'), draft);
  assert.deepEqual(conceptPreferencesWrites(draft, baseline), { writes: [], error: null });

  const onlyModel = conceptPreferencesSettingsFrom({ grid: true, backgroundModel: '#112233' });
  const partial = conceptPreferencesDraftFrom(onlyModel, TOOLBAR);
  assert.equal(partial.backgroundModelText, '#112233');
  assert.equal(partial.backgroundPaperText, null);
  assert.equal(withConceptPreferencesBackgroundPaperText(partial, '#445566'), partial);
  assert.deepEqual(conceptPreferencesWrites(partial, onlyModel), { writes: [], error: null });

  // Another page's real write still works while the colours are unavailable.
  const gridEdit = withConceptPreferencesGrid(partial, false);
  assert.deepEqual(conceptPreferencesWrites(gridEdit, onlyModel).writes, [
    { field: 'grid', key: 'grid', value: false },
  ]);
});

test('background writes follow the existing order and come last after theme', async () => {
  const baseline = settingsOf();
  const edited = withConceptPreferencesBackgroundPaperText(
    withConceptPreferencesBackgroundModelText(
      withConceptPreferencesGrid(
        withConceptPreferencesTheme(conceptPreferencesDraftFrom(baseline, TOOLBAR), 'light'),
        false,
      ),
      '#010203',
    ),
    '#040506',
  );
  const keys = conceptPreferencesWrites(edited, baseline).writes.map(write => write.key);
  assert.deepEqual(keys, ['grid', THEME_SETTING, 'backgroundModel', 'backgroundPaper']);

  const themeOnly = withConceptPreferencesTheme(
    conceptPreferencesDraftFrom(baseline, TOOLBAR),
    'light',
  );
  assert.deepEqual(
    conceptPreferencesWrites(themeOnly, baseline),
    {
      writes: [{ field: THEME_SETTING, key: 'theme', value: 'light' }],
      error: null,
    },
    'a theme-only change writes no background key',
  );

  const themeAndBackgrounds = withConceptPreferencesBackgroundModelText(
    withConceptPreferencesBackgroundPaperText(themeOnly, '#040506'),
    '#010203',
  );
  const ordered = conceptPreferencesWrites(themeAndBackgrounds, baseline).writes.map(write => write.key);
  assert.deepEqual(ordered, [THEME_SETTING, 'backgroundModel', 'backgroundPaper']);
  assert.deepEqual(
    conceptPreferencesWrites(themeAndBackgrounds, baseline).writes.map(write => write.value),
    ['light', '#010203', '#040506'],
    'the explicit background values are sent after the theme reset',
  );

  // A theme-only write is confirmed by the theme key alone; the host's reset
  // background colours then become the adopted baseline/draft instead of being
  // reported as the old values.
  const themeWrites = conceptPreferencesWrites(themeOnly, baseline).writes;
  const settled = await settleConceptPreferencesSettings(
    async () => snapshot({
      theme: 'light',
      backgroundModel: '#ffffff',
      backgroundPaper: '#000000',
    }),
    themeWrites,
    { attempts: 1, delayMs: 0, sleep: async () => {} },
  );
  assert.equal(settled.kind, 'ok');
  const adopted = conceptPreferencesSettingsFrom(settled.kind === 'ok' ? settled.settings : null);
  assert.equal(adopted.theme, 'light');
  assert.equal(adopted.backgroundModel, '#ffffff');
  assert.equal(adopted.backgroundPaper, '#000000');
});

test('read-back confirmation compares the Options-normalised colour string', () => {
  const baseline = settingsOf();
  const draft = withConceptPreferencesBackgroundModelText(
    conceptPreferencesDraftFrom(baseline, TOOLBAR),
    '#FF00AA',
  );
  const [write] = conceptPreferencesWrites(draft, baseline).writes;
  assert.equal(conceptPreferenceWriteVisible({ backgroundModel: '#ff00aa' }, write), true);
  assert.equal(conceptPreferenceWriteVisible({ backgroundModel: '#FF00AA' }, write), true);
  assert.equal(conceptPreferenceWriteVisible({ backgroundModel: ' #FF00AA ' }, write), true);
  assert.equal(conceptPreferenceWriteVisible({ backgroundModel: '#ff00ab' }, write), false);
  assert.equal(conceptPreferenceWriteVisible({ backgroundModel: 'ff00aa' }, write), false);
  assert.equal(conceptPreferenceWriteVisible({ backgroundModel: 7 }, write), false);
  assert.equal(conceptPreferenceWriteVisible({ backgroundPaper: '#ff00aa' }, write), false);
  assert.equal(conceptPreferenceWriteVisible({}, write), false);
  assert.equal(backgroundPreferenceWriteVisible('#FF00AA', '#ff00aa'), true);
  assert.equal(backgroundPreferenceWriteVisible(undefined, '#ff00aa'), false);

  const paperDraft = withConceptPreferencesBackgroundPaperText(
    conceptPreferencesDraftFrom(baseline, TOOLBAR),
    '#00aaff',
  );
  const [paperWrite] = conceptPreferencesWrites(paperDraft, baseline).writes;
  assert.equal(conceptPreferenceWriteVisible({ backgroundPaper: '#00AAFF' }, paperWrite), true);
  assert.equal(conceptPreferenceWriteVisible({ backgroundModel: '#00aaff' }, paperWrite), false);
});

test('settle waits for both background colours and reports stale and failed honestly', async () => {
  const baseline = settingsOf();
  const draft = withConceptPreferencesBackgroundPaperText(
    withConceptPreferencesBackgroundModelText(
      conceptPreferencesDraftFrom(baseline, TOOLBAR),
      '#ff00aa',
    ),
    '#00aaff',
  );
  const writes = conceptPreferencesWrites(draft, baseline).writes;
  assert.deepEqual(writes.map(write => write.key), ['backgroundModel', 'backgroundPaper']);

  let reads = 0;
  const waitingThenOk = async command => {
    assert.equal(command, 'cad_settings');
    reads += 1;
    if (reads === 1) throw 'cad_waiting';
    return snapshot({
      backgroundModel: reads === 2 ? '#f0f0f0' : '#FF00AA',
      backgroundPaper: reads === 2 ? '#ffffff' : '#00AAFF',
    });
  };
  const settled = await settleConceptPreferencesSettings(waitingThenOk, writes, {
    attempts: 5,
    delayMs: 0,
    sleep: async () => {},
  });
  assert.equal(settled.kind, 'ok');
  assert.equal(reads, 3);
  assert.equal(settled.settings.backgroundModel, '#FF00AA');
  assert.equal(settled.settings.backgroundPaper, '#00AAFF');

  const stale = await settleConceptPreferencesSettings(
    async () => snapshot({ backgroundModel: '#f0f0f0', backgroundPaper: '#ffffff' }),
    writes,
    { attempts: 2, delayMs: 0, sleep: async () => {} },
  );
  assert.equal(stale.kind, 'stale');
  assert.equal(stale.settings.backgroundModel, '#f0f0f0');

  const failed = await settleConceptPreferencesSettings(
    async () => { throw 'settings.read_failed'; },
    writes,
    { attempts: 2, delayMs: 0, sleep: async () => {} },
  );
  assert.deepEqual(failed, { kind: 'failed', error: 'settings.read_failed' });
});

test('Cancel discards staged colours while Reset Workspace keeps them with the theme', () => {
  restoreDefaults();
  const baseline = settingsOf({ backgroundModel: '#A1B2C3', backgroundPaper: '#d4e5f6' });
  const staged = withConceptPreferencesBackgroundModelText(
    withConceptPreferencesTheme(conceptPreferencesDraftFrom(baseline, TOOLBAR), 'light'),
    '#112233',
  );
  // Cancel / X / backdrop close without a write path: a fresh draft reads the
  // unchanged baseline values.
  const reopened = conceptPreferencesDraftFrom(baseline, TOOLBAR);
  assert.equal(reopened.backgroundModelText, '#a1b2c3');
  assert.equal(reopened.backgroundPaperText, '#d4e5f6');
  assert.deepEqual(conceptPreferencesWrites(reopened, baseline), { writes: [], error: null });

  const reset = resetConceptWorkspace(staged);
  assert.equal(reset.backgroundModelText, '#112233', 'Reset Workspace keeps the staged model colour');
  assert.equal(reset.backgroundPaperText, '#d4e5f6', 'Reset Workspace keeps the staged paper colour');
  assert.equal(reset.theme, 'light', 'Reset Workspace still keeps the staged theme');
  assert.equal(reset.largeToolIcons, false, 'Reset Workspace still resets toolbar state');
  assert.equal(reset.grid, true, 'Reset Workspace keeps other staged settings');
  assert.equal(staged.backgroundModelText, '#112233');
  restoreDefaults();
});

test('the Workspace page renders native colour and hex controls with neutral disabled states', async () => {
  const page = await readModule('domains/concept/ConceptWorkspacePage.tsx');
  const dialog = await readModule('domains/concept/ConceptPreferencesDialog.tsx');
  const hook = await readModule('domains/concept/useConceptPreferencesDialog.ts');
  const pageContent = await readModule('domains/concept/ConceptPreferencesPageContent.tsx');
  const settingsSource = await readModule('domains/concept/preferences-settings.ts');
  const css = await readModule('domains/concept/concept-preferences.css');

  assert.match(page, /const backgroundModelAvailable = settingsReady && draft\.backgroundModelText !== null;/);
  assert.match(page, /const backgroundPaperAvailable = settingsReady && draft\.backgroundPaperText !== null;/);
  assert.match(page, /canonicalBackgroundColour\(draft\.backgroundModelText\)/);
  assert.match(page, /canonicalBackgroundColour\(draft\.backgroundPaperText\)/);
  assert.match(page, /id="concept-preferences-background-model-color"[\s\S]*?type="color"/);
  assert.match(page, /id="concept-preferences-background-paper-color"[\s\S]*?type="color"/);
  assert.match(page, /htmlFor="concept-preferences-background-model"/);
  assert.match(page, /htmlFor="concept-preferences-background-paper"/);
  assert.match(page, /id="concept-preferences-background-model"[\s\S]*?type="text"/);
  assert.match(page, /id="concept-preferences-background-paper"[\s\S]*?type="text"/);
  assert.match(page, /placeholder="#RRGGBB"/);
  assert.match(page, /aria-label=\{t\('options\.field\.backgroundModel'\)\}/);
  assert.match(page, /aria-label=\{t\('options\.field\.backgroundPaper'\)\}/);
  assert.match(page, /value=\{draft\.backgroundModelText \?\? ''\}/);
  assert.match(page, /value=\{draft\.backgroundPaperText \?\? ''\}/);
  assert.match(page, /disabled=\{!backgroundModelAvailable \|\| busy\}/);
  assert.match(page, /disabled=\{!backgroundPaperAvailable \|\| busy\}/);
  assert.match(page, /title=\{backgroundModelTitle\}/);
  assert.match(page, /title=\{backgroundPaperTitle\}/);
  assert.match(page, /concept\.preferences\.error\.invalid_background_model/);
  assert.match(page, /concept\.preferences\.error\.invalid_background_paper/);
  assert.match(page, /const backgroundModelTitle = !backgroundModelAvailable[\s\S]*?unavailable\(t\)/);
  assert.match(page, /role=\{backgroundModelInvalid \? 'alert' : undefined\}/);
  assert.match(page, /role=\{backgroundPaperInvalid \? 'alert' : undefined\}/);
  assert.match(page, /onChange=\{event => onBackgroundModelText\(event\.target\.value\)\}/);
  assert.match(page, /onChange=\{event => onBackgroundPaperText\(event\.target\.value\)\}/);
  assert.match(page, /readonly onBackgroundModelText: \(value: string\) => void;/);
  assert.match(page, /readonly onBackgroundPaperText: \(value: string\) => void;/);
  assert.doesNotMatch(
    page,
    /document\.documentElement|document\.body|setProperty|style\.|dataset\.|localStorage|sessionStorage|invoke\(|writeSetting|cad_command|cad_set_setting|cad_status/,
    'the page stages the draft only and never fakes a theme or host write',
  );

  assert.match(pageContent, /import \{\s*ConceptWorkspacePage\s*\} from '\.\/ConceptWorkspacePage\.tsx';/);
  assert.match(pageContent, /onBackgroundModelText=\{controls\.onBackgroundModelText\}/);
  assert.match(pageContent, /onBackgroundPaperText=\{controls\.onBackgroundPaperText\}/);
  assert.match(hook, /onBackgroundModelText: value =>[\s\S]*?withConceptPreferencesBackgroundModelText\(current, value\)/);
  assert.match(hook, /onBackgroundPaperText: value =>[\s\S]*?withConceptPreferencesBackgroundPaperText\(current, value\)/);
  assert.match(hook, /invalid_background_model: 'concept\.preferences\.error\.invalid_background_model'/);
  assert.match(hook, /invalid_background_paper: 'concept\.preferences\.error\.invalid_background_paper'/);
  assert.match(hook, /backgroundModel: null,\s*\n\s*backgroundPaper: null,/);
  assert.match(hook, /writeSetting\(invoke, write\.key, write\.value\)/);
  assert.match(hook, /settleConceptPreferencesSettings\(invoke, planned\.writes\)/);
  assert.match(hook, /if \(settled\.kind !== 'ok'\) \{[\s\S]*?setError\([\s\S]*?return;/);
  assert.doesNotMatch(dialog, /invoke\(\s*['"]cad_(settings|set_setting)['"]|localStorage|sessionStorage/);
  assert.doesNotMatch(hook, /invoke\(\s*['"]cad_(settings|set_setting)['"]|localStorage|sessionStorage/);
  assert.doesNotMatch(dialog, /document\.documentElement|setProperty/, 'a confirmed theme still goes through the shared theme module');
  assert.doesNotMatch(hook, /document\.documentElement|setProperty/, 'a confirmed theme still goes through the shared theme module');

  assert.match(settingsSource, /case BACKGROUND_MODEL_SETTING:/);
  assert.match(settingsSource, /case BACKGROUND_PAPER_SETTING:/);
  assert.match(settingsSource, /backgroundPreferenceWriteVisible\(settings\?\.\[BACKGROUND_MODEL_SETTING\], write\.value\)/);
  assert.match(settingsSource, /backgroundPreferenceWriteVisible\(settings\?\.\[BACKGROUND_PAPER_SETTING\], write\.value\)/);
  assert.doesNotMatch(settingsSource, /invoke\(\s*['"]cad_/);

  assert.match(css, /\.concept-preferences__color \{/);
  assert.match(css, /\.concept-preferences__input--hex \{/);
  assert.match(css, /\.concept-preferences__hint--error \{/);
  assert.doesNotMatch(css, BANNED);

  for (const file of [
    'domains/concept/ConceptWorkspacePage.tsx',
    'domains/concept/ConceptPreferencesDialog.tsx',
    'domains/concept/useConceptPreferencesDialog.ts',
    'domains/concept/ConceptPreferencesPageContent.tsx',
    'domains/concept/preferences-draft.ts',
    'domains/concept/preferences-draft-settings.ts',
    'domains/concept/preferences-draft-defaults.ts',
    'domains/concept/preferences-draft-transitions.ts',
    'domains/concept/preferences-draft-background.ts',
    'domains/concept/preferences-settings.ts',
    'domains/concept/concept-preferences.css',
  ]) {
    const source = await readModule(file);
    assert.doesNotMatch(source, BANNED, `${file} contains wording that must stay out of the UI`);
    assert.doesNotMatch(source, /invoke\(\s*['"]cad_/, `${file} never calls a raw host command`);
  }
});

test('background labels reuse the bilingual Options keys and the new errors stay neutral', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  for (const key of [
    'options.field.backgroundModel',
    'options.field.backgroundPaper',
    'options.help.backgroundModel',
    'options.help.backgroundPaper',
    'concept.preferences.error.invalid_background_model',
    'concept.preferences.error.invalid_background_paper',
  ]) {
    assert.ok(zh[key], `zh-CN is missing ${key}`);
    assert.ok(en[key], `en is missing ${key}`);
    assert.ok(zh[key].trim().length > 0, `zh-CN ${key} is empty`);
    assert.ok(en[key].trim().length > 0, `en ${key} is empty`);
    assert.doesNotMatch(zh[key], BANNED, `zh-CN ${key} uses forbidden wording`);
    assert.doesNotMatch(en[key], BANNED, `en ${key} uses forbidden wording`);
  }
  assert.equal(
    zh['concept.preferences.error.invalid_background_model'],
    '模型背景色必须是 #RRGGBB 形式的十六进制颜色',
  );
  assert.equal(
    en['concept.preferences.error.invalid_background_model'],
    'Model background must be a hex color in the form #RRGGBB',
  );
  assert.equal(
    zh['concept.preferences.error.invalid_background_paper'],
    '图纸背景色必须是 #RRGGBB 形式的十六进制颜色',
  );
  assert.equal(
    en['concept.preferences.error.invalid_background_paper'],
    'Paper background must be a hex color in the form #RRGGBB',
  );
  assert.deepEqual(Object.keys(zh).sort(), Object.keys(en).sort(), 'the two catalogs keep the same key set');
});
