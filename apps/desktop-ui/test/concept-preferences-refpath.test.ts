// Preferences > Files: the real root `refPathType` choice.
//
// `refPathType` is one closed token (`full`, `relative`, `none`) shared by the
// `cad_settings` snapshot field and the `cad_set_setting` write key. The
// snapshot mapping stays strict: a missing or unknown value is unavailable
// (`null`), never a guessed `relative`. The Files page stages the select in the
// window draft; OK writes only a changed token and confirms it through the
// fresh read-back, while Cancel/X discard the draft and Reset Workspace keeps
// the staged token. The pure helpers are exercised directly and the React
// wiring is source-checked because these suites run plain Node without a DOM.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import {
  REF_PATH_TYPE_CHOICES,
  REF_PATH_TYPE_SETTING,
  conceptPreferencesDraftDirty,
  conceptPreferencesDraftFrom,
  conceptPreferencesSettingsFrom,
  conceptPreferencesWrites,
  isRefPathType,
  resetConceptWorkspace,
  withConceptPreferencesRefPathType,
  withConceptPreferencesSettings,
} from '../src/domains/concept/preferences-draft.ts';
import {
  conceptPreferenceWriteVisible,
  settleConceptPreferencesSettings,
} from '../src/domains/concept/preferences-settings.ts';
import { writeSetting } from '../src/options/options.ts';
import { OPTIONS_FIELDS } from '../src/options/options-tables.ts';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');
const TOOLBAR = Object.freeze({ hidden: [], largeIcons: false, tooltips: true });
const BANNED = /SketchUp|Trimble|2026|2027|未建模|尚未实现|pending|not implemented|\bADR\b|\bcontract\b|\bstub\b|参考实现/i;

test('the three path-type tokens stay closed and the snapshot read is strict', () => {
  assert.equal(REF_PATH_TYPE_SETTING, 'refPathType');
  assert.deepEqual(REF_PATH_TYPE_CHOICES, ['full', 'relative', 'none']);
  for (const token of REF_PATH_TYPE_CHOICES) {
    assert.equal(isRefPathType(token), true);
    const settings = conceptPreferencesSettingsFrom({ refPathType: token });
    assert.equal(settings.refPathType, token);
    assert.equal(typeof settings.refPathType, 'string');
  }
  for (const invalid of [
    'Full', 'RELATIVE', 'Relative', 'full ', ' full', 'relative ', 'none\n', '',
    'auto', 0, 1, true, false, null, undefined, {}, [], ['full'],
  ]) {
    assert.equal(isRefPathType(invalid), false, `${String(invalid)} is not a path-type token`);
    assert.equal(
      conceptPreferencesSettingsFrom({ refPathType: invalid }).refPathType,
      null,
      `${String(invalid)} is unavailable rather than a guessed default`,
    );
  }
  assert.equal(
    conceptPreferencesSettingsFrom({}).refPathType,
    null,
    'an older host that omits the key stays unavailable, never relative',
  );
  assert.equal(conceptPreferencesSettingsFrom(null).refPathType, null);
  assert.equal(conceptPreferencesSettingsFrom(undefined).refPathType, null);
  assert.equal(
    conceptPreferencesSettingsFrom({ ref_path_type: 'full' }).refPathType,
    null,
    'no other field is treated as the root refPathType',
  );
  assert.equal(
    conceptPreferencesSettingsFrom({ uiConfig: { refPathType: 'full' } }).refPathType,
    null,
    'only the root cad_settings field is read',
  );
  assert.equal(
    OPTIONS_FIELDS.filter(field => field.key === 'refPathType').length,
    0,
    'the Options table keeps its existing rows and semantics',
  );
});

test('the draft seeds the real token and writes only a changed value', () => {
  assert.equal(OPTIONS_FIELDS.some(field => field.id === 'refPathType'), false);

  const baseline = conceptPreferencesSettingsFrom({ refPathType: 'relative' });
  const draft = conceptPreferencesDraftFrom(baseline, TOOLBAR);
  assert.equal(draft.refPathType, 'relative');
  assert.deepEqual(conceptPreferencesWrites(draft, baseline), { writes: [], error: null });
  assert.equal(conceptPreferencesDraftDirty(draft, baseline, TOOLBAR), false);

  const edited = withConceptPreferencesRefPathType(draft, 'full');
  assert.notEqual(edited, draft);
  assert.equal(edited.refPathType, 'full');
  assert.equal(draft.refPathType, 'relative', 'staging never mutates the previous draft');
  assert.deepEqual(conceptPreferencesWrites(edited, baseline), {
    writes: [{ field: 'refPathType', key: 'refPathType', value: 'full' }],
    error: null,
  });
  assert.equal(conceptPreferencesDraftDirty(edited, baseline, TOOLBAR), true);

  const none = withConceptPreferencesRefPathType(edited, 'none');
  assert.equal(none.refPathType, 'none');
  assert.deepEqual(conceptPreferencesWrites(none, baseline).writes, [
    { field: 'refPathType', key: 'refPathType', value: 'none' },
  ]);

  const write = conceptPreferencesWrites(none, baseline).writes[0];
  assert.equal(typeof write.value, 'string');
  assert.ok(REF_PATH_TYPE_CHOICES.includes(write.value));

  assert.equal(withConceptPreferencesRefPathType(draft, 'relative'), draft, 'an identical token keeps the draft');
  assert.equal(withConceptPreferencesRefPathType(edited, 'full'), edited);
  for (const invalid of ['Full', 'auto', '', ' full', 'relative ', 0, true, null]) {
    assert.equal(
      withConceptPreferencesRefPathType(draft, invalid),
      draft,
      `${String(invalid)} is not staged`,
    );
  }

  const missing = conceptPreferencesSettingsFrom({});
  const unavailable = conceptPreferencesDraftFrom(missing, TOOLBAR);
  assert.equal(unavailable.refPathType, null);
  assert.equal(withConceptPreferencesRefPathType(unavailable, 'full'), unavailable);
  assert.deepEqual(conceptPreferencesWrites(unavailable, missing), { writes: [], error: null });
  assert.equal(conceptPreferencesDraftDirty(unavailable, missing, TOOLBAR), false);
  assert.deepEqual(
    conceptPreferencesWrites(unavailable, baseline),
    { writes: [], error: null },
    'a known baseline never turns an unavailable draft into a write',
  );
  assert.deepEqual(
    conceptPreferencesWrites(draft, missing),
    { writes: [], error: null },
    'an unavailable baseline never turns a known draft into a write',
  );

  const adopted = withConceptPreferencesSettings(edited, baseline);
  assert.equal(adopted.refPathType, 'relative');
  assert.equal(adopted.refPathType, draft.refPathType);
  assert.equal(withConceptPreferencesSettings(draft, baseline), draft);
  assert.equal(withConceptPreferencesSettings(draft, missing).refPathType, null);
});

test('Reset Workspace keeps the staged path type and a fresh Reset clears it', () => {
  const kept = resetConceptWorkspace({ refPathType: 'none' });
  assert.equal(kept.refPathType, 'none');
  const keptFull = resetConceptWorkspace({ refPathType: 'full' });
  assert.equal(keptFull.refPathType, 'full');
  assert.equal(resetConceptWorkspace({}).refPathType, null);
  assert.equal(resetConceptWorkspace().refPathType, null);
});

test('the write reaches cad_set_setting once with the token and confirms on exact read-back', async () => {
  const baseline = conceptPreferencesSettingsFrom({ refPathType: 'relative' });
  const draft = conceptPreferencesDraftFrom(baseline, TOOLBAR);
  const edited = withConceptPreferencesRefPathType(draft, 'full');
  const plan = conceptPreferencesWrites(edited, baseline);
  assert.equal(plan.error, null);
  assert.equal(plan.writes.length, 1);
  const [write] = plan.writes;
  assert.equal(write.field, 'refPathType');
  assert.equal(write.key, 'refPathType');
  assert.equal(write.value, 'full');
  assert.equal(typeof write.value, 'string');

  const calls = [];
  const result = await writeSetting(async (command, args) => {
    calls.push({ command, args });
    return { accepted: true };
  }, write.key, write.value);
  assert.deepEqual(result, { kind: 'accepted' });
  assert.deepEqual(calls, [
    { command: 'cad_set_setting', args: { key: 'refPathType', value: 'full' } },
  ]);

  assert.equal(conceptPreferenceWriteVisible({ refPathType: 'full' }, write), true);
  assert.equal(conceptPreferenceWriteVisible({ refPathType: 'full ' }, write), false);
  assert.equal(conceptPreferenceWriteVisible({ refPathType: 'relative' }, write), false);
  assert.equal(conceptPreferenceWriteVisible({ refPathType: 'none' }, write), false);
  assert.equal(conceptPreferenceWriteVisible({}, write), false);
  assert.equal(conceptPreferenceWriteVisible({ refPathType: 7 }, write), false);
  assert.equal(conceptPreferenceWriteVisible({ refPathType: true }, write), false);
  assert.equal(conceptPreferenceWriteVisible({ refPathType: null }, write), false);
  assert.equal(conceptPreferenceWriteVisible({ ref_path_type: 'full' }, write), false);
  assert.equal(conceptPreferenceWriteVisible({ uiConfig: { refPathType: 'full' } }, write), false);
  assert.equal(conceptPreferenceWriteVisible(null, write), false);
});

test('settle waits through the real read, then reports ok, stale or failed without guessing', async () => {
  const baseline = conceptPreferencesSettingsFrom({ refPathType: 'relative' });
  const writes = conceptPreferencesWrites(
    withConceptPreferencesRefPathType(conceptPreferencesDraftFrom(baseline, TOOLBAR), 'full'),
    baseline,
  ).writes;

  let reads = 0;
  const invoke = async command => {
    assert.equal(command, 'cad_settings');
    reads += 1;
    if (reads === 1) throw 'cad_waiting';
    return { refPathType: reads === 2 ? 'relative' : 'full' };
  };
  const settled = await settleConceptPreferencesSettings(invoke, writes, {
    attempts: 4,
    delayMs: 0,
    sleep: async () => {},
  });
  assert.equal(settled.kind, 'ok');
  assert.equal(reads, 3);
  assert.equal(settled.settings.refPathType, 'full');

  const stale = await settleConceptPreferencesSettings(
    async () => ({ refPathType: 'relative' }),
    writes,
    { attempts: 2, delayMs: 0, sleep: async () => {} },
  );
  assert.equal(stale.kind, 'stale');
  assert.equal(stale.settings.refPathType, 'relative');

  const missing = await settleConceptPreferencesSettings(
    async () => ({}),
    writes,
    { attempts: 2, delayMs: 0, sleep: async () => {} },
  );
  assert.equal(missing.kind, 'stale');
  assert.equal(missing.settings.refPathType, undefined);

  const malformed = await settleConceptPreferencesSettings(
    async () => ({ refPathType: 'FULL' }),
    writes,
    { attempts: 2, delayMs: 0, sleep: async () => {} },
  );
  assert.equal(malformed.kind, 'stale');

  const failed = await settleConceptPreferencesSettings(
    async () => { throw 'settings.read_failed'; },
    writes,
    { attempts: 2, delayMs: 0, sleep: async () => {} },
  );
  assert.deepEqual(failed, { kind: 'failed', error: 'settings.read_failed' });
});

test('Cancel discards the staged token and a failed confirm keeps the draft for retry', async () => {
  const baseline = conceptPreferencesSettingsFrom({ refPathType: 'relative' });
  const staged = withConceptPreferencesRefPathType(
    conceptPreferencesDraftFrom(baseline, TOOLBAR),
    'none',
  );
  assert.equal(staged.refPathType, 'none');
  assert.deepEqual(conceptPreferencesWrites(staged, baseline).writes, [
    { field: 'refPathType', key: 'refPathType', value: 'none' },
  ]);
  const reopened = conceptPreferencesDraftFrom(baseline, TOOLBAR);
  assert.equal(reopened.refPathType, 'relative', 'a fresh draft reads the unchanged baseline');
  assert.deepEqual(conceptPreferencesWrites(reopened, baseline), { writes: [], error: null });

  const hook = await readModule('domains/concept/useConceptPreferencesDialog.ts');
  const dialog = await readModule('domains/concept/ConceptPreferencesDialog.tsx');
  const chrome = await readModule('domains/concept/ConceptPreferencesChrome.tsx');
  const confirm = hook.slice(hook.indexOf('async function confirm'), hook.indexOf('function resetWorkspace'));
  assert.match(
    confirm,
    /if \(result\.kind !== 'accepted'\)[\s\S]*?setError\([\s\S]*?\);[\s\S]*?return;/,
    'a refused write returns before closing and keeps the draft',
  );
  assert.match(
    confirm,
    /if \(settled\.kind !== 'ok'\)[\s\S]*?setError\([\s\S]*?\);[\s\S]*?return;/,
    'an unconfirmed or failed read-back returns before closing and keeps the draft',
  );
  assert.match(hook, /import \{ readSettings, writeSetting \} from '\.\.\/\.\.\/options\/options\.ts';/);
  assert.match(hook, /writeSetting\(invoke, write\.key, write\.value\)/);
  assert.match(hook, /settleConceptPreferencesSettings\(invoke, planned\.writes\)/);
  assert.match(dialog, /onCancel=\{closeConceptPreferencesDialog\}/, 'Cancel discards the draft');
  assert.match(dialog, /onClose=\{closeConceptPreferencesDialog\}/, 'the title-bar X discards the draft');
  assert.match(chrome, /onClick=\{onCancel\}/);
  assert.match(chrome, /onClick=\{onClose\}/);
});

test('the Files page renders the real select beside the existing list and fonts controls', async () => {
  const source = await readModule('domains/concept/ConceptPreferencesFilesPage.tsx');
  const pageContent = await readModule('domains/concept/ConceptPreferencesPageContent.tsx');
  const hook = await readModule('domains/concept/useConceptPreferencesDialog.ts');
  const draftSource = [
    await readModule('domains/concept/preferences-draft.ts'),
    await readModule('domains/concept/preferences-draft-settings.ts'),
    await readModule('domains/concept/preferences-draft-defaults.ts'),
    await readModule('domains/concept/preferences-draft-transitions.ts'),
  ].join('\n');
  const settingsSource = await readModule('domains/concept/preferences-settings.ts');
  const css = await readModule('domains/concept/concept-preferences.css');

  assert.match(source, /import \{[\s\S]*?\bREF_PATH_TYPE_CHOICES,[\s\S]*?\} from '\.\/preferences-draft\.ts';/);
  assert.match(source, /id="concept-preferences-ref-path-type"/);
  assert.match(source, /htmlFor="concept-preferences-ref-path-type"/);
  assert.match(source, /aria-label=\{t\('concept\.preferences\.files\.reference_path_type'\)\}/);
  assert.match(source, /value=\{draft\.refPathType \?\? ''\}/);
  assert.match(source, /disabled=\{!refPathAvailable \|\| busy\}/);
  assert.match(source, /const refPathAvailable = settingsReady && draft\.refPathType !== null;/);
  assert.match(source, /const refPathTitle = refPathAvailable\s*\n\s*\? t\('concept\.preferences\.files\.ref_path_help'\)\s*\n\s*: unavailable\(t\);/);
  assert.match(source, /title=\{refPathTitle\}/);
  assert.match(source, /onChange=\{event => onRefPathType\(event\.target\.value\)\}/);
  assert.match(source, /draft\.refPathType === null && \(/);
  assert.match(source, /<option value="" disabled>\{t\('concept\.preferences\.unavailable'\)\}<\/option>/);
  assert.match(source, /REF_PATH_TYPE_CHOICES\.map\(choice =>/);
  assert.match(source, /<option key=\{choice\} value=\{choice\}>\{t\(`concept\.preferences\.files\.ref_path_\$\{choice\}`\)\}<\/option>/);
  assert.match(source, /concept\.preferences\.files\.ref_path_help/);
  assert.match(source, /onRefPathType: \(value: string\) => void;/);

  // The existing Support File Search Path list, its keyboard Enter and the
  // fonts directory picker keep their real controls and wiring.
  assert.match(source, /id="concept-preferences-support-path-input"/);
  assert.match(source, /event\.key === 'Enter' && !event\.nativeEvent\.isComposing/);
  assert.match(source, /addConceptSupportPath\(paths, input\)/);
  assert.match(source, /moveSupportPathUp\(paths, index\)/);
  assert.match(source, /moveSupportPathDown\(paths, index\)/);
  assert.match(source, /removeSupportPath\(paths, index\)/);
  assert.match(source, /id="concept-preferences-fonts-dir"/);
  assert.match(source, /const picked = await pickDirectory\(invoke\);/);
  assert.match(source, /onFontsDirOverride\(picked\);/);
  assert.match(source, /FILE_ROWS/);
  assert.match(source, /readOnly[\s\S]{0,40}disabled/);
  assert.doesNotMatch(source, /invoke\(\s*['"]cad_|writeSetting\(|cad_set_setting|localStorage|sessionStorage|fetch\(/);
  assert.doesNotMatch(source, /[\u3400-\u4dbf\u4e00-\u9fff]/);

  assert.match(pageContent, /readonly onRefPathType: \(value: string\) => void;/);
  assert.match(pageContent, /<ConceptPreferencesFilesPage[\s\S]*?onRefPathType=\{controls\.onRefPathType\}[\s\S]*?\/>/);
  assert.match(hook, /withConceptPreferencesRefPathType,/);
  assert.match(hook, /onRefPathType: value => setDraft\(current => withConceptPreferencesRefPathType\(current, value\)\)/);
  assert.match(hook, /fontsDir: null,\s*\n\s*fontsDirOverride: null,\s*\n\s*fontsDirMissing: false,\s*\n\s*refPathType: null,/);
  assert.doesNotMatch(hook, /invoke\(\s*['"]cad_set_setting|localStorage|sessionStorage/);

  assert.match(draftSource, /export const REF_PATH_TYPE_SETTING = 'refPathType';/);
  assert.match(draftSource, /export type ConceptRefPathType = 'full' \| 'relative' \| 'none';/);
  assert.match(draftSource, /export function isRefPathType\(/);
  assert.match(draftSource, /export const REF_PATH_TYPE_CHOICES: readonly ConceptRefPathType\[\] = Object\.freeze\(\[/);
  assert.match(draftSource, /snapshot\?\.\[REF_PATH_TYPE_SETTING\]/);
  assert.match(draftSource, /isRefPathType\(refPathType\) \? refPathType : null/);
  assert.match(draftSource, /refPathType: settings\.refPathType \?\? null,/);
  assert.match(draftSource, /refPathType: keep\.refPathType \?\? null,/);
  assert.match(draftSource, /&& draft\.refPathType === refPathType/);
  assert.match(draftSource, /refPathType,/);
  assert.match(
    draftSource,
    /if \(\s*baseline\.refPathType !== null\s*&& draft\.refPathType !== null\s*&& draft\.refPathType !== baseline\.refPathType\s*\) \{\s*writes\.push\(\{\s*field: REF_PATH_TYPE_SETTING,\s*key: REF_PATH_TYPE_SETTING,\s*value: draft\.refPathType,\s*\}\);\s*\}/,
  );
  assert.doesNotMatch(draftSource, /key:\s*draft\.refPathType/);
  assert.match(settingsSource, /case REF_PATH_TYPE_SETTING:/);
  assert.match(settingsSource, /typeof value === 'string' && value === write\.value/);
  assert.doesNotMatch(settingsSource, /write\.key === REF_PATH_TYPE_SETTING/);

  // The select reuses the measured row/select classes; no new stylesheet rule
  // is required and the existing disabled styling still applies.
  assert.doesNotMatch(css, /ref-path|refPath/);
  assert.match(css, /\.concept-preferences__select \{[^}]*?flex:\s*0 0 auto/);
  assert.match(css, /\.concept-preferences__select:disabled \{[^}]*?color:\s*#6b6b6b/);

  for (const file of [
    'domains/concept/preferences-draft.ts',
    'domains/concept/preferences-draft-defaults.ts',
    'domains/concept/preferences-draft-settings.ts',
    'domains/concept/preferences-draft-transitions.ts',
    'domains/concept/preferences-settings.ts',
    'domains/concept/ConceptPreferencesFilesPage.tsx',
    'domains/concept/ConceptPreferencesPageContent.tsx',
    'domains/concept/useConceptPreferencesDialog.ts',
  ]) {
    const moduleSource = await readModule(file);
    assert.doesNotMatch(moduleSource, BANNED, `${file} keeps out of UI copy rules`);
    assert.doesNotMatch(moduleSource, /localStorage|sessionStorage|indexedDB/, `${file} uses no extra storage`);
  }
});

test('the new copy is bilingual, neutral and free of brand or dev wording', async () => {
  for (const key of [
    'concept.preferences.files.reference_path_type',
    'concept.preferences.files.ref_path_help',
    'concept.preferences.files.ref_path_full',
    'concept.preferences.files.ref_path_relative',
    'concept.preferences.files.ref_path_none',
  ]) {
    assert.ok(en[key] && en[key].trim().length > 0, `en ${key} exists`);
    assert.ok(zh[key] && zh[key].trim().length > 0, `zh-CN ${key} exists`);
    assert.doesNotMatch(en[key], BANNED, `en ${key} has no forbidden wording`);
    assert.doesNotMatch(zh[key], BANNED, `zh-CN ${key} has no forbidden wording`);
  }
  assert.equal(en['concept.preferences.files.reference_path_type'], 'Reference path type');
  assert.equal(zh['concept.preferences.files.reference_path_type'], '引用路径类型');
  assert.equal(en['concept.preferences.files.ref_path_full'], 'Full path');
  assert.equal(en['concept.preferences.files.ref_path_relative'], 'Relative path');
  assert.equal(en['concept.preferences.files.ref_path_none'], 'No path');
  assert.equal(zh['concept.preferences.files.ref_path_full'], '完整路径');
  assert.equal(zh['concept.preferences.files.ref_path_relative'], '相对路径');
  assert.equal(zh['concept.preferences.files.ref_path_none'], '无路径');
  for (const locale of [zh, en]) {
    for (const key of Object.keys(locale)) {
      if (!key.startsWith('concept.preferences.files.ref_path_')) continue;
      assert.doesNotMatch(locale[key], /SketchUp|Trimble/i, `${key} stays unbranded`);
    }
  }
});

test('the path-type modules keep their one-way imports and use no command or browser side channel', async () => {
  const defaults = await readModule('domains/concept/preferences-draft-defaults.ts');
  const transitions = await readModule('domains/concept/preferences-draft-transitions.ts');
  const settings = await readModule('domains/concept/preferences-draft-settings.ts');
  const page = await readModule('domains/concept/ConceptPreferencesFilesPage.tsx');
  const hook = await readModule('domains/concept/useConceptPreferencesDialog.ts');

  for (const forbidden of ['invoke(', 'writeSetting', 'readSettings', 'localStorage', 'sessionStorage', 'fetch(']) {
    assert.ok(!defaults.includes(forbidden), `the defaults helper must not use ${forbidden}`);
    assert.ok(!transitions.includes(forbidden), `the transitions helper must not use ${forbidden}`);
    assert.ok(!settings.includes(forbidden), `the settings helper must not use ${forbidden}`);
  }
  assert.doesNotMatch(page, /invoke\(\s*['"]cad_/);
  assert.doesNotMatch(page, /writeSetting\(|setDraft\(/);
  assert.doesNotMatch(hook, /invoke\(\s*['"]cad_(settings|set_setting)['"]/);
  assert.doesNotMatch(defaults, /options-tables|api\/register|plugin/i);
});
