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

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');
const tEn = createTranslator({ 'zh-CN': zh, en }, 'en');
const tZh = createTranslator({ 'zh-CN': zh, en }, 'zh-CN');
const TOOLBAR = Object.freeze({ hidden: [], largeIcons: false, tooltips: true });
const BANNED = /SketchUp|Trimble|2026|2027|未建模|尚未实现|pending|not implemented|\bADR\b|\bcontract\b|\bstub\b|参考实现/i;

test('the settings read keeps a malformed or absent list unavailable instead of inventing empty', () => {
  assert.equal(SUPPORT_FILE_SEARCH_PATHS_KEY, 'supportFileSearchPaths');
  assert.deepEqual(
    supportPathsSettingFrom({ supportFileSearchPaths: [' /opt/a ', '/opt/b'] }),
    ['/opt/a', '/opt/b'],
  );
  assert.deepEqual(supportPathsSettingFrom({ supportFileSearchPaths: [] }), []);
  for (const value of [
    undefined, null, '/opt/a', 1, true, {}, ['/ok', 2], [''], ['  '], ['/bad\nline'], [null],
  ]) {
    assert.equal(
      supportPathsSettingFrom({ supportFileSearchPaths: value }),
      null,
      JSON.stringify(value),
    );
  }
  assert.equal(supportPathsSettingFrom({}), null, 'an older host that omits the key is unavailable');
  assert.equal(supportPathsSettingFrom(null), null);
  assert.equal(supportPathsSettingFrom(undefined), null);
});

test('adding a path trims, validates and refuses empty, control characters and duplicates', () => {
  const start = ['/opt/a', '/opt/b'];
  const added = addConceptSupportPath(start, ' /opt/c ');
  assert.deepEqual(added, { ok: true, paths: ['/opt/a', '/opt/b', '/opt/c'] });
  assert.deepEqual(start, ['/opt/a', '/opt/b'], 'the input array is not mutated');

  for (const raw of ['', '   ', '/bad\nline', '/bad\tline', '/bad\u0000', '/bad\u007f', '/bad\u0085', 7, null]) {
    assert.deepEqual(
      addConceptSupportPath(start, raw),
      { ok: false, code: FILES_INVALID_PATH },
      JSON.stringify(raw),
    );
  }
  assert.equal(normalizeSupportPath(' /opt/c '), '/opt/c');

  assert.deepEqual(
    addConceptSupportPath(start, '/opt/a'),
    { ok: false, code: SUPPORT_PATH_DUPLICATE },
  );
  assert.deepEqual(
    addConceptSupportPath(start, '  /opt/b  '),
    { ok: false, code: SUPPORT_PATH_DUPLICATE },
    'duplicates are compared after trimming',
  );
  assert.deepEqual(addConceptSupportPath([], ' /first '), { ok: true, paths: ['/first'] });
});

test('path refusals use neutral bilingual copy and keep unknown host codes verbatim', () => {
  assert.equal(
    conceptSupportPathsErrorText(FILES_INVALID_PATH, tEn),
    en['options.files.error.invalid_path'],
  );
  assert.equal(
    conceptSupportPathsErrorText(FILES_INVALID_PATH, tZh),
    zh['options.files.error.invalid_path'],
  );
  assert.equal(
    conceptSupportPathsErrorText(SUPPORT_PATH_DUPLICATE, tEn),
    en['concept.preferences.files.duplicate_path'],
  );
  assert.equal(
    conceptSupportPathsErrorText(SUPPORT_PATH_DUPLICATE, tZh),
    zh['concept.preferences.files.duplicate_path'],
  );
  assert.equal(conceptSupportPathsErrorText('settings.read_only', tEn), 'settings.read_only');
  assert.doesNotMatch(en['concept.preferences.files.duplicate_path'], BANNED);
  assert.doesNotMatch(zh['concept.preferences.files.duplicate_path'], BANNED);
});

test('the draft sends the whole ordered list once, only when it changed', () => {
  const baseline = conceptPreferencesSettingsFrom({
    supportFileSearchPaths: ['/opt/a'],
  });
  const draft = conceptPreferencesDraftFrom(baseline, TOOLBAR);
  assert.deepEqual(draft.supportPaths, ['/opt/a']);
  assert.deepEqual(conceptPreferencesWrites(draft, baseline), { writes: [], error: null });
  assert.equal(conceptPreferencesDraftDirty(draft, baseline, TOOLBAR), false);

  const added = addConceptPreferencesSupportPath(draft, ' /opt/b ');
  assert.equal(added.error, null);
  assert.deepEqual(added.draft.supportPaths, ['/opt/a', '/opt/b']);
  assert.deepEqual(conceptPreferencesWrites(added.draft, baseline), {
    writes: [{
      field: 'supportFileSearchPaths',
      key: 'supportFileSearchPaths',
      value: ['/opt/a', '/opt/b'],
    }],
    error: null,
  });
  assert.equal(conceptPreferencesDraftDirty(added.draft, baseline, TOOLBAR), true);

  const invalid = addConceptPreferencesSupportPath(draft, '');
  assert.equal(invalid.error, FILES_INVALID_PATH);
  assert.equal(invalid.draft, draft);
  const duplicate = addConceptPreferencesSupportPath(draft, ' /opt/a ');
  assert.equal(duplicate.error, SUPPORT_PATH_DUPLICATE);
  assert.equal(duplicate.draft, draft);

  const moved = moveConceptPreferencesSupportPathDown(added.draft, 0);
  assert.deepEqual(moved.supportPaths, ['/opt/b', '/opt/a']);
  assert.deepEqual(conceptPreferencesWrites(moved, baseline).writes, [{
    field: 'supportFileSearchPaths',
    key: 'supportFileSearchPaths',
    value: ['/opt/b', '/opt/a'],
  }]);

  const reversedBaseline = conceptPreferencesSettingsFrom({
    supportFileSearchPaths: ['/opt/b', '/opt/a'],
  });
  assert.deepEqual(conceptPreferencesWrites(moved, reversedBaseline).writes, []);
  assert.equal(conceptPreferencesDraftDirty(moved, reversedBaseline, TOOLBAR), false);

  const removed = removeConceptPreferencesSupportPath(moved, 0);
  assert.deepEqual(removed.supportPaths, ['/opt/a']);
  assert.deepEqual(conceptPreferencesWrites(removed, reversedBaseline).writes, [{
    field: 'supportFileSearchPaths',
    key: 'supportFileSearchPaths',
    value: ['/opt/a'],
  }]);

  const cleared = withConceptPreferencesSupportPaths(draft, []);
  assert.deepEqual(cleared.supportPaths, []);
  assert.deepEqual(conceptPreferencesWrites(cleared, baseline).writes, [{
    field: 'supportFileSearchPaths',
    key: 'supportFileSearchPaths',
    value: [],
  }]);
});

test('read-back confirmation compares the path list order-sensitively and rejects malformed reads', async () => {
  const baseline = conceptPreferencesSettingsFrom({ supportFileSearchPaths: ['/opt/a'] });
  const draft = withConceptPreferencesSupportPaths(
    conceptPreferencesDraftFrom(baseline, TOOLBAR),
    ['/opt/b', '/opt/a'],
  );
  const writes = conceptPreferencesWrites(draft, baseline).writes;
  assert.deepEqual(writes[0]?.value, ['/opt/b', '/opt/a']);

  const reversed = await settleConceptPreferencesSettings(
    async () => ({ supportFileSearchPaths: ['/opt/a', '/opt/b'] }),
    writes,
    { attempts: 2, delayMs: 0, sleep: async () => {} },
  );
  assert.equal(reversed.kind, 'stale');

  const malformed = await settleConceptPreferencesSettings(
    async () => ({ supportFileSearchPaths: ['/opt/b', '/opt/a', 7] }),
    writes,
    { attempts: 2, delayMs: 0, sleep: async () => {} },
  );
  assert.equal(malformed.kind, 'stale');

  const missing = await settleConceptPreferencesSettings(
    async () => ({}),
    writes,
    { attempts: 2, delayMs: 0, sleep: async () => {} },
  );
  assert.equal(missing.kind, 'stale');

  const exact = await settleConceptPreferencesSettings(
    async () => ({ supportFileSearchPaths: [' /opt/b ', '/opt/a'] }),
    writes,
    { attempts: 2, delayMs: 0, sleep: async () => {} },
  );
  assert.equal(exact.kind, 'ok');
  assert.deepEqual(exact.settings.supportFileSearchPaths, [' /opt/b ', '/opt/a']);
});

test('the Files page exposes the real list editor and keeps the disabled location rows', async () => {
  const source = await readModule('domains/concept/ConceptPreferencesFilesPage.tsx');
  const dialog = await readModule('domains/concept/ConceptPreferencesDialog.tsx');
  const hook = await readModule('domains/concept/useConceptPreferencesDialog.ts');
  const pageContent = await readModule('domains/concept/ConceptPreferencesPageContent.tsx');
  const css = await readModule('domains/concept/concept-preferences.css');

  assert.match(source, /id="concept-preferences-support-path-input"/);
  assert.match(source, /aria-label=\{t\('concept\.preferences\.files\.support_path_label'\)\}/);
  assert.match(source, /placeholder=\{t\('concept\.preferences\.files\.support_path_placeholder'\)\}/);
  assert.match(source, /onChange=\{event => setInput\(event\.target\.value\)\}/);
  assert.match(source, /event\.key === 'Enter'/);
  assert.match(source, /addConceptSupportPath\(paths, input\)/);
  assert.match(source, /conceptSupportPathsErrorText\(result\.code, t\)/);
  assert.match(source, /onSupportPaths\(result\.paths\)/);
  assert.match(source, /role="alert"/);
  assert.match(source, /className="concept-preferences__path-add"/);
  assert.match(source, /<ul className="concept-preferences__paths"/);
  assert.match(source, /paths\.map\(\(path, index\)/);
  assert.match(source, /moveSupportPathUp\(paths, index\)/);
  assert.match(source, /moveSupportPathDown\(paths, index\)/);
  assert.match(source, /removeSupportPath\(paths, index\)/);
  assert.match(source, /disabled=\{disabled \|\| index === 0\}/);
  assert.match(source, /disabled=\{disabled \|\| index === paths\.length - 1\}/);
  assert.match(source, /disabled=\{disabled\}/);
  assert.match(source, /title=\{title\}/);
  assert.match(source, /concept\.preferences\.files\.support_paths_hint/);
  assert.match(source, /concept\.preferences\.files\.support_paths_empty/);
  assert.match(source, /concept\.preferences\.files\.locations/);
  assert.match(source, /concept\.preferences\.files\.open_folder/);
  assert.match(source, /FILE_ROWS/);
  assert.match(source, /id="concept-preferences-ref-path-type"/);
  assert.match(source, /REF_PATH_TYPE_CHOICES\.map\(choice =>/);
  assert.match(source, /readOnly[\s\S]{0,40}disabled/);
  assert.doesNotMatch(source, /invoke\(|cad_settings|cad_set_setting|localStorage|sessionStorage|fetch\(/);
  assert.doesNotMatch(source, BANNED);

  assert.match(pageContent, /import \{ ConceptPreferencesFilesPage \} from '\.\/ConceptPreferencesFilesPage\.tsx';/);
  assert.match(pageContent, /<ConceptPreferencesFilesPage[\s\S]*?onSupportPaths=\{controls\.onSupportPaths\}[\s\S]*?\/>/);
  assert.match(hook, /onSupportPaths: paths => setDraft\(current => withConceptPreferencesSupportPaths\(current, paths\)\)/);
  assert.match(hook, /onRefPathType: value => setDraft\(current => withConceptPreferencesRefPathType\(current, value\)\)/);
  assert.match(pageContent, /onRefPathType=\{controls\.onRefPathType\}/);
  assert.doesNotMatch(dialog, /function FilesPage\(/);

  assert.match(css, /\.concept-preferences__paths \{[^}]*?max-height:\s*96px[^}]*?overflow-y:\s*auto/);
  assert.match(css, /\.concept-preferences__path-row \{[^}]*?display:\s*flex/);
  assert.match(css, /\.concept-preferences__path-button:focus-visible[\s\S]{0,80}outline:/);
  assert.match(css, /\.concept-preferences__path-error \{[^}]*?color:\s*#8a1f1f/);
  assert.doesNotMatch(css, BANNED);
});

test('new Preferences Files source files stay unbranded and use no side-channel storage', async () => {
  for (const file of [
    'domains/concept/preferences-files.ts',
    'domains/concept/preferences-settings.ts',
    'domains/concept/preferences-draft.ts',
    'domains/concept/preferences-draft-settings.ts',
    'domains/concept/preferences-draft-transitions.ts',
    'domains/concept/ConceptPreferencesFilesPage.tsx',
    'domains/concept/FilesExportDefaultsGroup.tsx',
    'domains/concept/FilesImportDefaultsGroup.tsx',
    'domains/concept/ConceptPreferencesChrome.tsx',
    'domains/concept/ConceptPreferencesGeneralPage.tsx',
    'domains/concept/ConceptPreferencesPageContent.tsx',
    'domains/concept/useConceptPreferencesDialog.ts',
  ]) {
    const source = await readModule(file);
    assert.doesNotMatch(source, BANNED, `${file} contains wording that must stay out of the UI`);
    assert.doesNotMatch(source, /localStorage|sessionStorage|indexedDB/, `${file} uses no extra storage`);
  }
  const settingsSource = await readModule('domains/concept/preferences-settings.ts');
  assert.doesNotMatch(settingsSource, /invoke\(\s*['"]cad_/, 'reads go through readSettings only');
  assert.match(settingsSource, /readSettings\(invoke\)/);
});

test('fonts directory reads the saved override, effective directory and missing verdict', () => {
  const full = conceptPreferencesSettingsFrom({
    fontsDir: ' /opt/fonts ',
    fontsDirOverride: ' /opt/choice ',
    fontsDirMissing: true,
    refPathType: null,
  });
  assert.equal(full.fontsDir, '/opt/fonts');
  assert.equal(full.fontsDirOverride, '/opt/choice');
  assert.equal(full.fontsDirMissing, true);
  assert.equal(FONTS_DIR_SETTING, 'fontsDir');
  assert.equal(FONTS_DIR_OVERRIDE_FIELD, 'fontsDirOverride');

  const noOverride = conceptPreferencesSettingsFrom({
    fontsDir: '/opt/fonts',
    fontsDirMissing: false,
    refPathType: null,
  });
  assert.equal(noOverride.fontsDirOverride, null, 'an absent override is unset, not a fabricated path');
  assert.equal(noOverride.fontsDir, '/opt/fonts');
  assert.equal(noOverride.fontsDirMissing, false);

  const noLocal = conceptPreferencesSettingsFrom({ fontsDirMissing: true });
  assert.equal(noLocal.fontsDir, null, 'no local directory stays unavailable');
  assert.equal(noLocal.fontsDirOverride, null);
  assert.equal(noLocal.fontsDirMissing, true);

  for (const invalid of [undefined, null, 7, true, {}, [], '   ']) {
    assert.equal(
      conceptPreferencesSettingsFrom({ fontsDir: invalid }).fontsDir,
      null,
      `fontsDir ${JSON.stringify(invalid)} is unavailable`,
    );
  }
  for (const invalid of [7, true, {}, []]) {
    assert.equal(
      conceptPreferencesSettingsFrom({ fontsDir: '/opt/fonts', fontsDirOverride: invalid }).fontsDirOverride,
      null,
      `fontsDirOverride ${JSON.stringify(invalid)} is not a string`,
    );
  }
  for (const invalid of [false, 'true', 1, null, undefined]) {
    assert.equal(
      conceptPreferencesSettingsFrom({ fontsDir: '/opt/fonts', fontsDirMissing: invalid }).fontsDirMissing,
      false,
      'only the host boolean true is a warning',
    );
  }
});

test('fonts draft stages picks and clears without writing until OK', () => {
  const baseline = conceptPreferencesSettingsFrom({
    fontsDir: '/opt/fonts',
    fontsDirMissing: false,
    refPathType: null,
  });
  const draft = conceptPreferencesDraftFrom(baseline, TOOLBAR);
  assert.equal(draft.fontsDirOverride, '', 'an absent override seeds the documented empty choice');
  assert.equal(draft.fontsDirEffective, '/opt/fonts');
  assert.equal(draft.fontsDirMissing, false);
  assert.deepEqual(conceptPreferencesWrites(draft, baseline), { writes: [], error: null });
  assert.equal(conceptPreferencesDraftDirty(draft, baseline, TOOLBAR), false);

  const picked = withConceptPreferencesFontsDirOverride(draft, ' /opt/picked ');
  assert.notEqual(picked, draft);
  assert.equal(picked.fontsDirOverride, '/opt/picked');
  assert.equal(draft.fontsDirOverride, '', 'staging returns a new draft');
  assert.deepEqual(conceptPreferencesWrites(picked, baseline), {
    writes: [{ field: 'fontsDir', key: 'fontsDir', value: '/opt/picked' }],
    error: null,
  });
  assert.equal(conceptPreferencesDraftDirty(picked, baseline, TOOLBAR), true);
  assert.equal(withConceptPreferencesFontsDirOverride(picked, '/opt/picked'), picked);

  const savedBaseline = conceptPreferencesSettingsFrom({
    fontsDir: '/opt/fonts',
    fontsDirOverride: '/opt/old',
    fontsDirMissing: false,
    refPathType: null,
  });
  const savedDraft = conceptPreferencesDraftFrom(savedBaseline, TOOLBAR);
  assert.equal(savedDraft.fontsDirOverride, '/opt/old');
  assert.equal(withConceptPreferencesFontsDirOverride(savedDraft, '/opt/old'), savedDraft);
  assert.deepEqual(conceptPreferencesWrites(savedDraft, savedBaseline), { writes: [], error: null });

  const cleared = withConceptPreferencesFontsDirOverride(savedDraft, '');
  assert.equal(cleared.fontsDirOverride, '');
  assert.deepEqual(conceptPreferencesWrites(cleared, savedBaseline), {
    writes: [{ field: 'fontsDir', key: 'fontsDir', value: '' }],
    error: null,
  });

  const missingChoice = conceptPreferencesSettingsFrom({
    fontsDir: '/usr/share/fonts',
    fontsDirOverride: '/opt/gone',
    fontsDirMissing: true,
    refPathType: null,
  });
  const missingDraft = conceptPreferencesDraftFrom(missingChoice, TOOLBAR);
  assert.equal(missingDraft.fontsDirEffective, '/usr/share/fonts');
  assert.equal(missingDraft.fontsDirOverride, '/opt/gone');
  assert.equal(missingDraft.fontsDirMissing, true, 'the host warning is preserved, not inferred');

  const noLocal = conceptPreferencesSettingsFrom({ fontsDirMissing: true });
  const unavailable = conceptPreferencesDraftFrom(noLocal, TOOLBAR);
  assert.equal(unavailable.fontsDirOverride, null);
  assert.equal(unavailable.fontsDirEffective, null);
  assert.equal(withConceptPreferencesFontsDirOverride(unavailable, '/opt/x'), unavailable);
  assert.deepEqual(conceptPreferencesWrites(unavailable, noLocal), { writes: [], error: null });

  // A cancelled pick stages nothing; the fresh draft is still the baseline
  // and OK would send no fonts write.
  const cancelledDraft = conceptPreferencesDraftFrom(baseline, TOOLBAR);
  assert.equal(cancelledDraft.fontsDirOverride, '');
  assert.deepEqual(conceptPreferencesWrites(cancelledDraft, baseline), { writes: [], error: null });
});

test('fonts read-back compares fontsDirOverride, never the effective directory or the read key', () => {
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
  assert.equal(writes.length, 1);
  const [write] = writes;
  assert.equal(write.field, 'fontsDir');
  assert.equal(write.key, 'fontsDir');
  assert.equal(write.value, '/opt/new');
  assert.notEqual(write.key, 'fontsDirOverride', 'the saved key is the wire field, not the write key');

  assert.equal(conceptPreferenceWriteVisible({ fontsDirOverride: '/opt/new' }, write), true);
  assert.equal(conceptPreferenceWriteVisible({ fontsDirOverride: ' /opt/new ' }, write), true);
  assert.equal(conceptPreferenceWriteVisible({ fontsDir: '/opt/new' }, write), false);
  assert.equal(conceptPreferenceWriteVisible({ fontsDirOverride: '/opt/old' }, write), false);
  assert.equal(conceptPreferenceWriteVisible({}, write), false);
  assert.equal(conceptPreferenceWriteVisible({ fontsDirOverride: 7 }, write), false);

  const [cleared] = conceptPreferencesWrites(
    withConceptPreferencesFontsDirOverride(conceptPreferencesDraftFrom(baseline, TOOLBAR), ''),
    baseline,
  ).writes;
  assert.equal(cleared.key, 'fontsDir');
  assert.equal(cleared.value, '');
  assert.equal(conceptPreferenceWriteVisible({}, cleared), true, 'a cleared override is absent on the host');
  assert.equal(conceptPreferenceWriteVisible({ fontsDirOverride: '' }, cleared), true);
  assert.equal(conceptPreferenceWriteVisible({ fontsDirOverride: null }, cleared), true);
  assert.equal(conceptPreferenceWriteVisible({ fontsDir: '/opt/fonts' }, cleared), true);
  assert.equal(conceptPreferenceWriteVisible({ fontsDirOverride: '/opt/old' }, cleared), false);
});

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
