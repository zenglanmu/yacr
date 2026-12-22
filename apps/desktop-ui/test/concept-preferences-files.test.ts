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
import {
  addConceptPreferencesSupportPath,
  conceptPreferencesDraftDirty,
  conceptPreferencesDraftFrom,
  conceptPreferencesSettingsFrom,
  conceptPreferencesWrites,
  moveConceptPreferencesSupportPathDown,
  removeConceptPreferencesSupportPath,
  withConceptPreferencesSupportPaths,
} from '../src/domains/concept/preferences-draft.ts';
import { settleConceptPreferencesSettings } from '../src/domains/concept/preferences-settings.ts';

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
  assert.match(source, /readOnly[\s\S]{0,40}disabled/);
  assert.doesNotMatch(source, /invoke\(|cad_settings|cad_set_setting|localStorage|sessionStorage|fetch\(/);
  assert.doesNotMatch(source, BANNED);

  assert.match(dialog, /import \{ ConceptPreferencesFilesPage \} from '\.\/ConceptPreferencesFilesPage\.tsx';/);
  assert.match(dialog, /<ConceptPreferencesFilesPage[\s\S]*?onSupportPaths=\{controls\.onSupportPaths\}[\s\S]*?\/>/);
  assert.match(dialog, /onSupportPaths: paths => setDraft\(current => withConceptPreferencesSupportPaths\(current, paths\)\)/);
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
    'domains/concept/ConceptPreferencesFilesPage.tsx',
  ]) {
    const source = await readModule(file);
    assert.doesNotMatch(source, BANNED, `${file} contains wording that must stay out of the UI`);
    assert.doesNotMatch(source, /localStorage|sessionStorage|indexedDB/, `${file} uses no extra storage`);
  }
  const settingsSource = await readModule('domains/concept/preferences-settings.ts');
  assert.doesNotMatch(settingsSource, /invoke\(\s*['"]cad_/, 'reads go through readSettings only');
  assert.match(settingsSource, /readSettings\(invoke\)/);
});
