// The real settings half of the concept Preferences window.
//
// The pure helper contracts are exercised directly: `cad_settings` snapshot
// mapping, exact whole-second recovery intervals (0 disables, 3600 is the
// ceiling), the default interval staged by the Auto-save checkbox, the boolean
// `zoomWheel` read/write shape, changed-key-only writes and unavailable keys.
// The React wiring is source-checked because these suites run plain Node
// without a DOM.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import {
  DEFAULT_RECOVERY_SECONDS,
  RECOVERY_SECONDS_MAX,
  RECOVERY_INTERVAL_SETTING,
  ZOOM_WHEEL_SETTING,
  conceptPreferencesAutoSaveEnabled,
  conceptPreferencesDraftDirty,
  conceptPreferencesDraftFrom,
  conceptPreferencesSettingsFrom,
  conceptPreferencesWrites,
  parseRecoverySeconds,
  resetConceptWorkspace,
  withConceptPreferencesAutoSave,
  withConceptPreferencesLargeToolIcons,
  withConceptPreferencesRecoverySecondsText,
  withConceptPreferencesSettings,
  withConceptPreferencesZoomWheel,
} from '../src/domains/concept/preferences-draft.ts';

const TOOLBAR = Object.freeze({ hidden: [], largeIcons: false, tooltips: true });
const BANNED = /SketchUp|Trimble|2026|2027|未建模|尚未实现|pending|not implemented|\bADR\b|\bcontract\b|\bstub\b|参考实现/i;

test('the settings snapshot keeps exact recovery seconds and a boolean zoomWheel', () => {
  assert.deepEqual(conceptPreferencesSettingsFrom({ recoveryInterval: 90, zoomWheel: true }), {
    recoverySeconds: 90,
    zoomWheel: true,
  });
  assert.deepEqual(conceptPreferencesSettingsFrom({ recoveryInterval: 0, zoomWheel: false }), {
    recoverySeconds: 0,
    zoomWheel: false,
  });
  assert.deepEqual(conceptPreferencesSettingsFrom({
    recoveryInterval: RECOVERY_SECONDS_MAX,
    zoomWheel: false,
  }), { recoverySeconds: 3600, zoomWheel: false });
  for (const invalid of [-1, 3601, 1.5, 'abc', null, true]) {
    assert.equal(
      conceptPreferencesSettingsFrom({ recoveryInterval: invalid }).recoverySeconds,
      null,
      `recoveryInterval ${String(invalid)} is not reported as a valid interval`,
    );
  }
  // `cad_settings` serialises the host's bool; 0/1 numbers are not coerced.
  for (const invalid of [0, 1, 'true', null]) {
    assert.equal(
      conceptPreferencesSettingsFrom({ zoomWheel: invalid }).zoomWheel,
      null,
      `zoomWheel ${String(invalid)} is not the boolean wire shape`,
    );
  }
  assert.deepEqual(conceptPreferencesSettingsFrom(null), { recoverySeconds: null, zoomWheel: null });
});

test('recovery seconds parsing enforces the 0..3600 integer range', () => {
  assert.equal(parseRecoverySeconds('0'), 0);
  assert.equal(parseRecoverySeconds('300'), 300);
  assert.equal(parseRecoverySeconds(' 3600 '), 3600);
  assert.equal(parseRecoverySeconds('0005'), 5);
  for (const invalid of ['', ' ', '3601', '-1', '-0', '5.5', '1e3', 'abc', 'NaN']) {
    assert.equal(parseRecoverySeconds(invalid), null, `${JSON.stringify(invalid)} is refused`);
  }
});

test('the draft seeds from real settings and only changed keys become writes', () => {
  const baseline = Object.freeze({ recoverySeconds: 90, zoomWheel: false });
  const draft = conceptPreferencesDraftFrom(baseline, TOOLBAR);
  assert.deepEqual(draft, {
    largeToolIcons: false,
    recoverySecondsText: '90',
    zoomWheel: false,
  });
  assert.deepEqual(conceptPreferencesWrites(draft, baseline), { writes: [], error: null });
  assert.equal(conceptPreferencesDraftDirty(draft, baseline, TOOLBAR), false);

  const edited = withConceptPreferencesZoomWheel(
    withConceptPreferencesRecoverySecondsText(draft, '120'),
    true,
  );
  assert.deepEqual(conceptPreferencesWrites(edited, baseline), {
    writes: [
      { field: RECOVERY_INTERVAL_SETTING, key: 'recoveryInterval', value: 120 },
      { field: ZOOM_WHEEL_SETTING, key: 'zoomWheel', value: true },
    ],
    error: null,
  });
  assert.equal(conceptPreferencesDraftDirty(edited, baseline, TOOLBAR), true);

  const same = withConceptPreferencesRecoverySecondsText(draft, '90');
  assert.equal(same, draft);
  assert.deepEqual(conceptPreferencesWrites(same, baseline).writes, []);
  assert.equal(conceptPreferencesWrites(withConceptPreferencesZoomWheel(draft, false), baseline).writes.length, 0);
});

test('an unreadable recovery interval reports a local error and writes nothing', () => {
  const baseline = Object.freeze({ recoverySeconds: 90, zoomWheel: false });
  const draft = withConceptPreferencesZoomWheel(
    withConceptPreferencesRecoverySecondsText(
      conceptPreferencesDraftFrom(baseline, TOOLBAR),
      '120.5',
    ),
    true,
  );
  assert.deepEqual(conceptPreferencesWrites(draft, baseline), {
    writes: [],
    error: 'invalid_recovery_seconds',
  });
  assert.equal(conceptPreferencesDraftDirty(draft, baseline, TOOLBAR), true);
});

test('an unreported key stays unavailable and is never edited or written', () => {
  const baseline = Object.freeze({ recoverySeconds: null, zoomWheel: null });
  const draft = conceptPreferencesDraftFrom(baseline, TOOLBAR);
  assert.deepEqual(draft, {
    largeToolIcons: false,
    recoverySecondsText: null,
    zoomWheel: null,
  });
  assert.equal(withConceptPreferencesRecoverySecondsText(draft, '60'), draft);
  assert.equal(withConceptPreferencesAutoSave(draft, true), draft);
  assert.equal(withConceptPreferencesZoomWheel(draft, true), draft);
  assert.deepEqual(conceptPreferencesWrites(draft, baseline), { writes: [], error: null });

  const toolbarOnly = withConceptPreferencesLargeToolIcons(draft, true);
  assert.deepEqual(conceptPreferencesWrites(toolbarOnly, baseline).writes, []);
  assert.equal(conceptPreferencesDraftDirty(toolbarOnly, baseline, TOOLBAR), true);
});

test('Auto-save off writes 0, on stages the default 300 seconds and keeps a positive value', () => {
  assert.equal(DEFAULT_RECOVERY_SECONDS, 300);
  const baseline = Object.freeze({ recoverySeconds: 90, zoomWheel: false });
  const draft = conceptPreferencesDraftFrom(baseline, TOOLBAR);

  const off = withConceptPreferencesAutoSave(draft, false);
  assert.equal(off.recoverySecondsText, '0');
  assert.equal(conceptPreferencesAutoSaveEnabled(off), false);
  assert.deepEqual(conceptPreferencesWrites(off, baseline).writes, [
    { field: RECOVERY_INTERVAL_SETTING, key: 'recoveryInterval', value: 0 },
  ]);

  const on = withConceptPreferencesAutoSave(off, true);
  assert.equal(on.recoverySecondsText, '300');
  assert.equal(conceptPreferencesAutoSaveEnabled(on), true);
  assert.deepEqual(conceptPreferencesWrites(on, baseline).writes, [
    { field: RECOVERY_INTERVAL_SETTING, key: 'recoveryInterval', value: 300 },
  ]);

  const custom = withConceptPreferencesRecoverySecondsText(draft, '45');
  assert.equal(withConceptPreferencesAutoSave(custom, true), custom, 'a positive interval is kept');
  assert.equal(withConceptPreferencesAutoSave(custom, false).recoverySecondsText, '0');
  assert.equal(conceptPreferencesAutoSaveEnabled(withConceptPreferencesAutoSave(
    withConceptPreferencesRecoverySecondsText(draft, 'abc'), true,
  )), true, 'checking an unreadable value stages the default interval');
});

test('read-back settings adopt into the draft without disturbing the toolbar choice', () => {
  const draft = withConceptPreferencesLargeToolIcons(
    conceptPreferencesDraftFrom({ recoverySeconds: 90, zoomWheel: false }, TOOLBAR),
    true,
  );
  assert.deepEqual(
    withConceptPreferencesSettings(draft, { recoverySeconds: 300, zoomWheel: true }),
    { largeToolIcons: true, recoverySecondsText: '300', zoomWheel: true },
  );
  assert.equal(
    withConceptPreferencesSettings(draft, { recoverySeconds: 90, zoomWheel: false }),
    draft,
  );
});

test('Reset Workspace keeps the staged settings fields while resetting the toolbar', () => {
  const draft = resetConceptWorkspace({ recoverySecondsText: '300', zoomWheel: true });
  assert.deepEqual(draft, {
    largeToolIcons: false,
    recoverySecondsText: '300',
    zoomWheel: true,
  });
});

test('Preferences reads settings on open and writes each changed key through cad_set_setting', async () => {
  const source = await readModule('domains/concept/ConceptPreferencesDialog.tsx');
  const draftSource = await readModule('domains/concept/preferences-draft.ts');

  assert.match(source, /import \{ readSettings, settleSettings, writeSetting \} from '\.\.\/\.\.\/options\/options\.ts';/);
  assert.match(source, /import \{ invoke \} from '\.\.\/\.\.\/host\/invoke\.ts';/);
  assert.match(source, /readSettings\(invoke\)/, 'opening reads the real settings snapshot');
  assert.match(source, /read\.kind === 'waiting'/, 'the host waiting state is retried rather than treated as a value');
  assert.match(source, /setLoadError\(read\.error\)/, 'a failed read keeps the host text');
  assert.match(source, /concept\.preferences\.error\.load_failed/);
  assert.match(source, /conceptPreferencesWrites\(draft, baseline\)/);
  assert.match(source, /writeSetting\(invoke, write\.key, write\.value\)/);
  assert.match(source, /if \(result\.kind !== 'accepted'\)/);
  assert.match(source, /reason: result\.code/, 'a refused write shows the host code');
  assert.match(source, /concept\.preferences\.error\.write_failed/);
  assert.match(source, /settleSettings\(invoke, planned\.writes\)/);
  assert.match(source, /settled\.kind === 'failed'/);
  assert.match(source, /concept\.preferences\.error\.confirm_failed/);
  assert.match(source, /concept\.preferences\.error\.invalid_interval/);
  assert.match(source, /setDraft\(current => withConceptPreferencesSettings\(current, settings\)\)/);
  assert.match(source, /onClick=\{\(\) => \{ void confirm\(\); \}\}/);

  assert.match(draftSource, /export const RECOVERY_INTERVAL_SETTING = 'recoveryInterval';/);
  assert.match(draftSource, /export const ZOOM_WHEEL_SETTING = 'zoomWheel';/);
  assert.match(draftSource, /snapshot\?\.\[RECOVERY_INTERVAL_SETTING\]/);
  assert.match(draftSource, /snapshot\?\.\[ZOOM_WHEEL_SETTING\]/);
  assert.match(draftSource, /typeof zoom === 'boolean' \? zoom : null/);
  assert.match(draftSource, /value: seconds/);
  assert.match(draftSource, /value: draft\.zoomWheel/);
});

test('General auto-save and Compatibility wheel are real controls; unrelated rows stay disabled', async () => {
  const source = await readModule('domains/concept/ConceptPreferencesDialog.tsx');
  const general = source.slice(source.indexOf('function GeneralPage'), source.indexOf('function GraphicsPage'));
  const compatibility = source.slice(source.indexOf('function CompatibilityPage'), source.indexOf('function DrawingPage'));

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

  assert.match(compatibility, /id="concept-preferences-invert-wheel"/);
  assert.match(compatibility, /checked=\{draft\.zoomWheel === true\}/);
  assert.match(compatibility, /disabled=\{!available \|\| busy\}/);
  assert.match(compatibility, /onChange=\{event => onZoomWheel\(event\.target\.checked\)\}/);
  assert.match(compatibility, /concept\.preferences\.compatibility\.invert_wheel_hint/);
  assert.match(compatibility, /id="concept-preferences-bounding-box" labelKey="concept\.preferences\.compatibility\.bounding_box"/);
  assert.doesNotMatch(compatibility, /readOnly/);
});

test('new Preferences setting copy is bilingual, placeholder-matched and unbranded', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  const keys = [
    'concept.preferences.loading',
    'concept.preferences.error.load_failed',
    'concept.preferences.error.invalid_interval',
    'concept.preferences.error.write_failed',
    'concept.preferences.error.confirm_failed',
    'concept.preferences.error.unconfirmed',
    'concept.preferences.general.auto_save_interval',
    'concept.preferences.general.auto_save_hint',
    'concept.preferences.compatibility.invert_wheel_hint',
  ];
  for (const key of keys) {
    assert.ok(zh[key], `zh-CN ${key} exists`);
    assert.ok(en[key], `en ${key} exists`);
    assert.doesNotMatch(zh[key], BANNED, `zh-CN ${key} has no forbidden wording`);
    assert.doesNotMatch(en[key], BANNED, `en ${key} has no forbidden wording`);
    const zhSlots = [...zh[key].matchAll(/\{([a-z]+)\}/g)].map(match => match[1]).sort();
    const enSlots = [...en[key].matchAll(/\{([a-z]+)\}/g)].map(match => match[1]).sort();
    assert.deepEqual(zhSlots, enSlots, `${key} uses the same placeholders`);
  }
  assert.equal(zh['concept.preferences.general.auto_save_interval'], '自动保存间隔（秒）');
  assert.equal(en['concept.preferences.general.auto_save_interval'], 'Auto-save interval (seconds)');
  assert.equal(zh['concept.preferences.unavailable'], '此设置不可用');
});
