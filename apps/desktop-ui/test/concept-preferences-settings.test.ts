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
  DEFAULT_RECOVERY_SECONDS,
  FORMAT_NOTICE_SETTING,
  RECOVERY_SECONDS_MAX,
  RECOVERY_INTERVAL_SETTING,
  SUPPORT_FILE_SEARCH_PATHS_KEY,
  ZOOM_WHEEL_SETTING,
  addConceptPreferencesSupportPath,
  conceptPreferencesAutoSaveEnabled,
  conceptPreferencesDraftDirty,
  conceptPreferencesDraftFrom,
  conceptPreferencesSettingsFrom,
  conceptPreferencesWrites,
  moveConceptPreferencesSupportPathDown,
  moveConceptPreferencesSupportPathUp,
  parseRecoverySeconds,
  removeConceptPreferencesSupportPath,
  resetConceptWorkspace,
  withConceptPreferencesAutoSave,
  withConceptPreferencesFormatNotice,
  withConceptPreferencesLargeToolIcons,
  withConceptPreferencesRecoverySecondsText,
  withConceptPreferencesSettings,
  withConceptPreferencesSupportPaths,
  withConceptPreferencesZoomWheel,
} from '../src/domains/concept/preferences-draft.ts';
import {
  conceptPreferenceWriteVisible,
  settleConceptPreferencesSettings,
} from '../src/domains/concept/preferences-settings.ts';

const TOOLBAR = Object.freeze({ hidden: [], largeIcons: false, tooltips: true });
const BANNED = /SketchUp|Trimble|2026|2027|未建模|尚未实现|pending|not implemented|\bADR\b|\bcontract\b|\bstub\b|参考实现/i;

function makeSettings(overrides = {}) {
  return Object.freeze({
    recoverySeconds: 90,
    zoomWheel: false,
    formatNoticeEnabled: true,
    supportPaths: Object.freeze(['/opt/a']),
    ...overrides,
  });
}

test('the settings snapshot keeps exact recovery seconds, booleans and the ordered path list', () => {
  assert.deepEqual(conceptPreferencesSettingsFrom({
    recoveryInterval: 90,
    zoomWheel: true,
    formatNoticeEnabled: false,
    supportFileSearchPaths: [' /opt/a ', '/opt/b'],
  }), {
    recoverySeconds: 90,
    zoomWheel: true,
    formatNoticeEnabled: false,
    supportPaths: ['/opt/a', '/opt/b'],
  });
  assert.deepEqual(conceptPreferencesSettingsFrom({
    recoveryInterval: 0,
    zoomWheel: false,
    formatNoticeEnabled: true,
    supportFileSearchPaths: [],
  }), {
    recoverySeconds: 0,
    zoomWheel: false,
    formatNoticeEnabled: true,
    supportPaths: [],
  });
  assert.deepEqual(conceptPreferencesSettingsFrom({
    recoveryInterval: RECOVERY_SECONDS_MAX,
    zoomWheel: false,
  }), {
    recoverySeconds: 3600,
    zoomWheel: false,
    formatNoticeEnabled: null,
    supportPaths: null,
  });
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
    assert.equal(
      conceptPreferencesSettingsFrom({ formatNoticeEnabled: invalid }).formatNoticeEnabled,
      null,
      `formatNoticeEnabled ${String(invalid)} is not the boolean wire shape`,
    );
  }
  // A malformed or absent path list stays unavailable, never a fabricated [].
  for (const invalid of [undefined, null, 'x', 1, true, {}, ['/ok', 2], [''], ['/bad\nline']]) {
    assert.equal(
      conceptPreferencesSettingsFrom({ supportFileSearchPaths: invalid }).supportPaths,
      null,
      `supportFileSearchPaths ${JSON.stringify(invalid)} is unavailable`,
    );
  }
  assert.deepEqual(conceptPreferencesSettingsFrom(null), {
    recoverySeconds: null,
    zoomWheel: null,
    formatNoticeEnabled: null,
    supportPaths: null,
  });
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
  const baseline = makeSettings();
  const draft = conceptPreferencesDraftFrom(baseline, TOOLBAR);
  assert.deepEqual(draft, {
    largeToolIcons: false,
    recoverySecondsText: '90',
    zoomWheel: false,
    formatNoticeEnabled: true,
    supportPaths: ['/opt/a'],
  });
  assert.deepEqual(conceptPreferencesWrites(draft, baseline), { writes: [], error: null });
  assert.equal(conceptPreferencesDraftDirty(draft, baseline, TOOLBAR), false);

  const edited = withConceptPreferencesSupportPaths(
    withConceptPreferencesFormatNotice(
      withConceptPreferencesZoomWheel(
        withConceptPreferencesRecoverySecondsText(draft, '120'),
        true,
      ),
      false,
    ),
    ['/opt/b', '/opt/a'],
  );
  assert.deepEqual(conceptPreferencesWrites(edited, baseline), {
    writes: [
      { field: RECOVERY_INTERVAL_SETTING, key: 'recoveryInterval', value: 120 },
      { field: ZOOM_WHEEL_SETTING, key: 'zoomWheel', value: true },
      { field: FORMAT_NOTICE_SETTING, key: 'formatNoticeEnabled', value: false },
      {
        field: SUPPORT_FILE_SEARCH_PATHS_KEY,
        key: 'supportFileSearchPaths',
        value: ['/opt/b', '/opt/a'],
      },
    ],
    error: null,
  });
  assert.equal(conceptPreferencesDraftDirty(edited, baseline, TOOLBAR), true);

  const same = withConceptPreferencesRecoverySecondsText(draft, '90');
  assert.equal(same, draft);
  assert.deepEqual(conceptPreferencesWrites(same, baseline).writes, []);
  assert.equal(conceptPreferencesWrites(withConceptPreferencesZoomWheel(draft, false), baseline).writes.length, 0);
  assert.equal(conceptPreferencesWrites(withConceptPreferencesFormatNotice(draft, true), baseline).writes.length, 0);
  assert.equal(conceptPreferencesWrites(withConceptPreferencesSupportPaths(draft, ['/opt/a']), baseline).writes.length, 0);
});

test('an unreadable recovery interval reports a local error and writes nothing', () => {
  const baseline = makeSettings();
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
  const baseline = Object.freeze({
    recoverySeconds: null,
    zoomWheel: null,
    formatNoticeEnabled: null,
    supportPaths: null,
  });
  const draft = conceptPreferencesDraftFrom(baseline, TOOLBAR);
  assert.deepEqual(draft, {
    largeToolIcons: false,
    recoverySecondsText: null,
    zoomWheel: null,
    formatNoticeEnabled: null,
    supportPaths: null,
  });
  assert.equal(withConceptPreferencesRecoverySecondsText(draft, '60'), draft);
  assert.equal(withConceptPreferencesAutoSave(draft, true), draft);
  assert.equal(withConceptPreferencesZoomWheel(draft, true), draft);
  assert.equal(withConceptPreferencesFormatNotice(draft, true), draft);
  assert.equal(withConceptPreferencesSupportPaths(draft, ['/opt/a']), draft);
  assert.deepEqual(addConceptPreferencesSupportPath(draft, '/opt/a'), { draft, error: null });
  assert.equal(removeConceptPreferencesSupportPath(draft, 0), draft);
  assert.equal(moveConceptPreferencesSupportPathUp(draft, 0), draft);
  assert.equal(moveConceptPreferencesSupportPathDown(draft, 0), draft);
  assert.deepEqual(conceptPreferencesWrites(draft, baseline), { writes: [], error: null });

  const toolbarOnly = withConceptPreferencesLargeToolIcons(draft, true);
  assert.deepEqual(conceptPreferencesWrites(toolbarOnly, baseline).writes, []);
  assert.equal(conceptPreferencesDraftDirty(toolbarOnly, baseline, TOOLBAR), true);
});

test('Auto-save off writes 0, on stages the default 300 seconds and keeps a positive value', () => {
  assert.equal(DEFAULT_RECOVERY_SECONDS, 300);
  const baseline = makeSettings();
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

test('the format notice and the whole path list are staged independently', () => {
  const baseline = makeSettings();
  const draft = conceptPreferencesDraftFrom(baseline, TOOLBAR);

  const noticeOff = withConceptPreferencesFormatNotice(draft, false);
  assert.notEqual(noticeOff, draft);
  assert.equal(noticeOff.formatNoticeEnabled, false);
  assert.equal(withConceptPreferencesFormatNotice(noticeOff, false), noticeOff);
  assert.deepEqual(conceptPreferencesWrites(noticeOff, baseline).writes, [
    { field: FORMAT_NOTICE_SETTING, key: 'formatNoticeEnabled', value: false },
  ]);
  assert.equal(conceptPreferencesDraftDirty(noticeOff, baseline, TOOLBAR), true);

  const added = addConceptPreferencesSupportPath(draft, ' /opt/b ');
  assert.equal(added.error, null);
  assert.deepEqual(added.draft.supportPaths, ['/opt/a', '/opt/b']);
  assert.deepEqual(conceptPreferencesWrites(added.draft, baseline).writes, [
    {
      field: SUPPORT_FILE_SEARCH_PATHS_KEY,
      key: 'supportFileSearchPaths',
      value: ['/opt/a', '/opt/b'],
    },
  ]);
  assert.equal(conceptPreferencesDraftDirty(added.draft, baseline, TOOLBAR), true);

  const invalid = addConceptPreferencesSupportPath(draft, '   ');
  assert.equal(invalid.error, 'files.invalid_path');
  assert.equal(invalid.draft, draft);
  const duplicate = addConceptPreferencesSupportPath(draft, '/opt/a');
  assert.equal(duplicate.error, 'support_paths.duplicate');
  assert.equal(duplicate.draft, draft);

  const moved = moveConceptPreferencesSupportPathDown(added.draft, 0);
  assert.deepEqual(moved.supportPaths, ['/opt/b', '/opt/a']);
  assert.deepEqual(conceptPreferencesWrites(moved, baseline).writes, [
    {
      field: SUPPORT_FILE_SEARCH_PATHS_KEY,
      key: 'supportFileSearchPaths',
      value: ['/opt/b', '/opt/a'],
    },
  ]);
  const back = moveConceptPreferencesSupportPathUp(moved, 1);
  assert.deepEqual(back.supportPaths, ['/opt/a', '/opt/b']);
  const removed = removeConceptPreferencesSupportPath(back, 1);
  assert.deepEqual(removed.supportPaths, ['/opt/a']);
  assert.equal(conceptPreferencesDraftDirty(removed, baseline, TOOLBAR), false);
});

test('read-back settings adopt into the draft without disturbing the toolbar choice', () => {
  const draft = withConceptPreferencesLargeToolIcons(
    conceptPreferencesDraftFrom(makeSettings(), TOOLBAR),
    true,
  );
  assert.deepEqual(
    withConceptPreferencesSettings(draft, makeSettings({
      recoverySeconds: 300,
      zoomWheel: true,
      formatNoticeEnabled: false,
      supportPaths: ['/opt/x', '/opt/y'],
    })),
    {
      largeToolIcons: true,
      recoverySecondsText: '300',
      zoomWheel: true,
      formatNoticeEnabled: false,
      supportPaths: ['/opt/x', '/opt/y'],
    },
  );
  assert.equal(withConceptPreferencesSettings(draft, makeSettings()), draft);
  assert.notEqual(
    withConceptPreferencesSettings(draft, makeSettings({ supportPaths: ['/opt/a', '/opt/b'] })),
    draft,
    'a reordered path list is a real change',
  );
});

test('Reset Workspace keeps the staged settings fields while resetting the toolbar', () => {
  const draft = resetConceptWorkspace({
    recoverySecondsText: '300',
    zoomWheel: true,
    formatNoticeEnabled: false,
    supportPaths: ['/opt/a', '/opt/b'],
  });
  assert.deepEqual(draft, {
    largeToolIcons: false,
    recoverySecondsText: '300',
    zoomWheel: true,
    formatNoticeEnabled: false,
    supportPaths: ['/opt/a', '/opt/b'],
  });
});

test('write visibility compares each key exactly, including path order and absence', () => {
  const baseline = makeSettings();
  const draft = conceptPreferencesDraftFrom(baseline, TOOLBAR);
  const plan = conceptPreferencesWrites(
    withConceptPreferencesSupportPaths(
      withConceptPreferencesFormatNotice(
        withConceptPreferencesRecoverySecondsText(draft, '120'),
        false,
      ),
      ['/opt/b', '/opt/a'],
    ),
    baseline,
  );
  const [recovery, notice, paths] = plan.writes;
  assert.equal(recovery.key, 'recoveryInterval');
  assert.equal(notice.key, 'formatNoticeEnabled');
  assert.equal(paths.key, 'supportFileSearchPaths');

  assert.equal(conceptPreferenceWriteVisible({ recoveryInterval: 120 }, recovery), true);
  assert.equal(conceptPreferenceWriteVisible({ recoveryInterval: 90 }, recovery), false);
  assert.equal(conceptPreferenceWriteVisible({ recoveryInterval: '120' }, recovery), true, 'the shared parser trims text');

  assert.equal(conceptPreferenceWriteVisible({ formatNoticeEnabled: false }, notice), true);
  assert.equal(conceptPreferenceWriteVisible({ formatNoticeEnabled: true }, notice), false);
  assert.equal(conceptPreferenceWriteVisible({}, notice), false, 'an absent key is not the written false');
  assert.equal(conceptPreferenceWriteVisible({ formatNoticeEnabled: 0 }, notice), false);

  const goodPaths = { supportFileSearchPaths: [' /opt/b ', '/opt/a'] };
  assert.equal(conceptPreferenceWriteVisible(goodPaths, paths), true);
  assert.equal(
    conceptPreferenceWriteVisible({ supportFileSearchPaths: ['/opt/a', '/opt/b'] }, paths),
    false,
    'reversed order is not the written sequence',
  );
  assert.equal(conceptPreferenceWriteVisible({ supportFileSearchPaths: [] }, paths), false);
  assert.equal(conceptPreferenceWriteVisible({}, paths), false, 'an absent key is not an empty list');
  assert.equal(
    conceptPreferenceWriteVisible({ supportFileSearchPaths: ['/opt/b', '/opt/a', 2] }, paths),
    false,
  );
});

test('settle retries waiting reads and confirms all changed keys', async () => {
  const baseline = makeSettings();
  const draft = withConceptPreferencesSupportPaths(
    withConceptPreferencesFormatNotice(conceptPreferencesDraftFrom(baseline, TOOLBAR), false),
    ['/opt/b', '/opt/a'],
  );
  const writes = conceptPreferencesWrites(draft, baseline).writes;
  const targets = [
    { formatNoticeEnabled: true, supportFileSearchPaths: ['/opt/a'] },
    { formatNoticeEnabled: true, supportFileSearchPaths: ['/opt/a'] },
    { formatNoticeEnabled: false, supportFileSearchPaths: ['/opt/b', '/opt/a'] },
  ];
  let reads = 0;
  const invoke = async (command) => {
    assert.equal(command, 'cad_settings');
    reads += 1;
    if (reads === 1) throw 'cad_waiting';
    return targets[Math.min(reads - 1, targets.length - 1)];
  };
  const result = await settleConceptPreferencesSettings(invoke, writes, {
    attempts: 4,
    delayMs: 0,
    sleep: async () => {},
  });
  assert.equal(result.kind, 'ok');
  assert.equal(reads, 3);
  assert.deepEqual(result.settings, targets.at(-1));
});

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
  const draftSource = await readModule('domains/concept/preferences-draft.ts');

  assert.match(source, /import \{ readSettings, writeSetting \} from '\.\.\/\.\.\/options\/options\.ts';/);
  assert.match(source, /import \{ invoke \} from '\.\.\/\.\.\/host\/invoke\.ts';/);
  assert.match(source, /import \{ settleConceptPreferencesSettings \} from '\.\/preferences-settings\.ts';/);
  assert.match(source, /readSettings\(invoke\)/, 'opening reads the real settings snapshot');
  assert.match(source, /read\.kind === 'waiting'/, 'the host waiting state is retried rather than treated as a value');
  assert.match(source, /setLoadError\(read\.error\)/, 'a failed read keeps the host text');
  assert.match(source, /concept\.preferences\.error\.load_failed/);
  assert.match(source, /conceptPreferencesWrites\(draft, baseline\)/);
  assert.match(source, /writeSetting\(invoke, write\.key, write\.value\)/);
  assert.match(source, /if \(result\.kind !== 'accepted'\)/);
  assert.match(source, /reason: result\.code/, 'a refused write shows the host code');
  assert.match(source, /concept\.preferences\.error\.write_failed/);
  assert.match(source, /settleConceptPreferencesSettings\(invoke, planned\.writes\)/);
  assert.doesNotMatch(source, /settleSettings\(/, 'the path list needs its own whole-list confirmation');
  assert.match(source, /settled\.kind === 'failed'/);
  assert.match(source, /concept\.preferences\.error\.confirm_failed/);
  assert.match(source, /concept\.preferences\.error\.invalid_interval/);
  assert.match(source, /setDraft\(current => withConceptPreferencesSettings\(current, settings\)\)/);
  assert.match(source, /onClick=\{\(\) => \{ void confirm\(\); \}\}/);
  assert.doesNotMatch(source, /invoke\(\s*['"]cad_(settings|set_setting)['"]|localStorage|sessionStorage/);

  assert.match(draftSource, /export const RECOVERY_INTERVAL_SETTING = 'recoveryInterval';/);
  assert.match(draftSource, /export const ZOOM_WHEEL_SETTING = 'zoomWheel';/);
  assert.match(draftSource, /snapshot\?\.\[RECOVERY_INTERVAL_SETTING\]/);
  assert.match(draftSource, /snapshot\?\.\[ZOOM_WHEEL_SETTING\]/);
  assert.match(draftSource, /snapshot\?\.\[FORMAT_NOTICE_SETTING\]/);
  assert.match(draftSource, /typeof zoom === 'boolean' \? zoom : null/);
  assert.match(draftSource, /typeof notice === 'boolean' \? notice : null/);
  assert.match(draftSource, /supportPathsSettingFrom\(snapshot\)/);
  assert.match(draftSource, /value: seconds/);
  assert.match(draftSource, /value: draft\.zoomWheel/);
  assert.match(draftSource, /value: draft\.formatNoticeEnabled/);
  assert.match(draftSource, /value: supportPathsPayload\(draft\.supportPaths\)/);
  assert.doesNotMatch(draftSource, /invoke\(|localStorage|sessionStorage/);
});

test('General auto-save, format notice and Compatibility wheel are real controls; unrelated rows stay disabled', async () => {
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
    'concept.preferences.general.format_notice',
    'concept.preferences.general.format_notice_hint',
    'concept.preferences.files.support_paths',
    'concept.preferences.files.support_paths_hint',
    'concept.preferences.files.support_paths_empty',
    'concept.preferences.files.support_path_placeholder',
    'concept.preferences.files.support_path_label',
    'concept.preferences.files.add',
    'concept.preferences.files.remove',
    'concept.preferences.files.move_up',
    'concept.preferences.files.move_down',
    'concept.preferences.files.duplicate_path',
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
  assert.equal(zh['concept.preferences.general.format_notice'], '显示格式转换通知');
  assert.equal(en['concept.preferences.general.format_notice'], 'Show format conversion notices');
  assert.equal(zh['concept.preferences.files.support_paths'], '支持文件搜索路径');
  assert.equal(en['concept.preferences.files.support_paths'], 'Support File Search Paths');
  assert.equal(zh['concept.preferences.unavailable'], '此设置不可用');
});
