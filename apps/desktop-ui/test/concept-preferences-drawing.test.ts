// Preferences > Drawing real drawing-aid settings.
//
// The pure half exercises the `grid`, `crosshairSize` and `pickboxSize` staging,
// range checks, changed-key-only writes and read-back confirmation, including
// the read-field `crosshairPercent` vs write-key `crosshairSize` difference.
// The React half is source-checked because these suites run plain Node without
// a DOM.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import {
  CROSSHAIR_PERCENT_FIELD,
  CROSSHAIR_SIZE_MAX,
  CROSSHAIR_SIZE_MIN,
  CROSSHAIR_SIZE_SETTING,
  GRID_SETTING,
  PICKBOX_SIZE_MAX,
  PICKBOX_SIZE_MIN,
  PICKBOX_SIZE_SETTING,
  conceptPreferencesDraftDirty,
  conceptPreferencesDraftFrom,
  conceptPreferencesSettingsFrom,
  conceptPreferencesWrites,
  parseCrosshairSize,
  parsePickboxSize,
  withConceptPreferencesCrosshairSizeText,
  withConceptPreferencesGrid,
  withConceptPreferencesPickboxSizeText,
  withConceptPreferencesSettings,
} from '../src/domains/concept/preferences-draft.ts';
import {
  conceptPreferenceWriteVisible,
  settleConceptPreferencesSettings,
} from '../src/domains/concept/preferences-settings.ts';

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
    ...overrides,
  });
}

function draftOf(overrides) {
  return conceptPreferencesDraftFrom(conceptPreferencesSettingsFrom(snapshot(overrides)), TOOLBAR);
}

function baselineOf(overrides) {
  return conceptPreferencesSettingsFrom(snapshot(overrides));
}

test('drawing settings seed from real keys with crosshairPercent read as crosshairSize', () => {
  const baseline = baselineOf();
  assert.equal(baseline.grid, true);
  assert.equal(baseline.crosshairSize, 60);
  assert.equal(baseline.pickboxSize, 12);
  const draft = conceptPreferencesDraftFrom(baseline, TOOLBAR);
  assert.equal(draft.grid, true);
  assert.equal(draft.crosshairSizeText, '60');
  assert.equal(draft.pickboxSizeText, '12');
  assert.deepEqual(conceptPreferencesWrites(draft, baseline), { writes: [], error: null });
  assert.equal(conceptPreferencesDraftDirty(draft, baseline, TOOLBAR), false);

  // The inactive host key is not read as the crosshair value.
  const onlyWriteKey = baselineOf({ crosshairPercent: undefined, crosshairSize: 60 });
  assert.equal(onlyWriteKey.crosshairSize, null);
  assert.equal(onlyWriteKey.grid, true);
  // A grid false is a real value, not an absent key.
  assert.equal(baselineOf({ grid: false }).grid, false);
});

test('only changed drawing keys become writes with the host write keys', () => {
  const baseline = baselineOf();
  const draft = draftOf();
  const edited = withConceptPreferencesPickboxSizeText(
    withConceptPreferencesCrosshairSizeText(
      withConceptPreferencesGrid(draft, false),
      '75',
    ),
    '25',
  );
  assert.notEqual(edited, draft);
  assert.equal(draft.grid, true, 'staging returns a new draft and keeps the old one');
  assert.equal(draft.crosshairSizeText, '60');
  assert.deepEqual(conceptPreferencesWrites(edited, baseline), {
    writes: [
      { field: GRID_SETTING, key: 'grid', value: false },
      { field: CROSSHAIR_SIZE_SETTING, key: 'crosshairSize', value: 75 },
      { field: PICKBOX_SIZE_SETTING, key: 'pickboxSize', value: 25 },
    ],
    error: null,
  });
  assert.equal(conceptPreferencesDraftDirty(edited, baseline, TOOLBAR), true);

  const onlyGrid = withConceptPreferencesGrid(draft, false);
  assert.deepEqual(conceptPreferencesWrites(onlyGrid, baseline).writes, [
    { field: 'grid', key: 'grid', value: false },
  ]);
  const onlyCrosshair = withConceptPreferencesCrosshairSizeText(draft, '75');
  assert.deepEqual(conceptPreferencesWrites(onlyCrosshair, baseline).writes, [
    { field: 'crosshairSize', key: 'crosshairSize', value: 75 },
  ]);
  const onlyPickbox = withConceptPreferencesPickboxSizeText(draft, '25');
  assert.deepEqual(conceptPreferencesWrites(onlyPickbox, baseline).writes, [
    { field: 'pickboxSize', key: 'pickboxSize', value: 25 },
  ]);

  assert.equal(conceptPreferencesWrites(withConceptPreferencesGrid(draft, true), baseline).writes.length, 0);
  assert.equal(conceptPreferencesWrites(withConceptPreferencesCrosshairSizeText(draft, '60'), baseline).writes.length, 0);
  assert.equal(conceptPreferencesWrites(withConceptPreferencesPickboxSizeText(draft, '12'), baseline).writes.length, 0);
  assert.equal(withConceptPreferencesGrid(draft, true), draft);
  assert.equal(withConceptPreferencesCrosshairSizeText(draft, '60'), draft);
  assert.equal(withConceptPreferencesPickboxSizeText(draft, '12'), draft);
});

test('the crosshair write key is crosshairSize and never the read field crosshairPercent', () => {
  const baseline = baselineOf();
  const draft = withConceptPreferencesCrosshairSizeText(draftOf(), '75');
  const [write] = conceptPreferencesWrites(draft, baseline).writes;
  assert.equal(write.key, 'crosshairSize');
  assert.notEqual(write.key, CROSSHAIR_PERCENT_FIELD);
  assert.equal(write.field, 'crosshairSize');
  assert.equal(typeof write.value, 'number');
  assert.equal(write.value, 75);
});

test('invalid drawing values report a local error and send no write', () => {
  const baseline = baselineOf();
  const draft = draftOf();

  for (const invalid of ['', ' ', '0', '101', '1.5', 'abc', '1e2']) {
    const bad = withConceptPreferencesCrosshairSizeText(draft, invalid);
    assert.deepEqual(conceptPreferencesWrites(bad, baseline), {
      writes: [],
      error: 'invalid_crosshair_size',
    }, `crosshair ${JSON.stringify(invalid)} is refused`);
    assert.equal(conceptPreferencesDraftDirty(bad, baseline, TOOLBAR), true);
    assert.equal(parseCrosshairSize(invalid), null);
  }
  for (const invalid of ['', ' ', '0', '51', '1.5', 'abc', '1e1']) {
    const bad = withConceptPreferencesPickboxSizeText(draft, invalid);
    assert.deepEqual(conceptPreferencesWrites(bad, baseline), {
      writes: [],
      error: 'invalid_pickbox_size',
    }, `pickbox ${JSON.stringify(invalid)} is refused`);
    assert.equal(conceptPreferencesDraftDirty(bad, baseline, TOOLBAR), true);
    assert.equal(parsePickboxSize(invalid), null);
  }

  // A valid edit on another key is not written when one staged value is bad.
  const mixed = withConceptPreferencesCrosshairSizeText(
    withConceptPreferencesGrid(draft, false),
    '101',
  );
  assert.deepEqual(conceptPreferencesWrites(mixed, baseline), {
    writes: [],
    error: 'invalid_crosshair_size',
  });

  assert.equal(parseCrosshairSize(String(CROSSHAIR_SIZE_MIN)), CROSSHAIR_SIZE_MIN);
  assert.equal(parseCrosshairSize(String(CROSSHAIR_SIZE_MAX)), CROSSHAIR_SIZE_MAX);
  assert.equal(parsePickboxSize(String(PICKBOX_SIZE_MIN)), PICKBOX_SIZE_MIN);
  assert.equal(parsePickboxSize(String(PICKBOX_SIZE_MAX)), PICKBOX_SIZE_MAX);
});

test('an unreported drawing key stays unavailable and is never edited or written', () => {
  const baseline = conceptPreferencesSettingsFrom({});
  assert.equal(baseline.grid, null);
  assert.equal(baseline.crosshairSize, null);
  assert.equal(baseline.pickboxSize, null);
  const draft = conceptPreferencesDraftFrom(baseline, TOOLBAR);
  assert.equal(draft.grid, null);
  assert.equal(draft.crosshairSizeText, null);
  assert.equal(draft.pickboxSizeText, null);

  assert.equal(withConceptPreferencesGrid(draft, true), draft);
  assert.equal(withConceptPreferencesCrosshairSizeText(draft, '75'), draft);
  assert.equal(withConceptPreferencesPickboxSizeText(draft, '25'), draft);
  assert.deepEqual(conceptPreferencesWrites(draft, baseline), { writes: [], error: null });
  assert.equal(conceptPreferencesDraftDirty(draft, baseline, TOOLBAR), false);
});

test('read-back adopts all three drawing values into the draft', () => {
  const draft = draftOf();
  const adopted = withConceptPreferencesSettings(draft, baselineOf({
    grid: false,
    crosshairPercent: 75,
    pickboxSize: 25,
  }));
  assert.equal(adopted.grid, false);
  assert.equal(adopted.crosshairSizeText, '75');
  assert.equal(adopted.pickboxSizeText, '25');
  assert.equal(withConceptPreferencesSettings(draft, baselineOf()), draft);
});

test('read-back visibility reads crosshairPercent and rejects the write key as the wire field', () => {
  const baseline = baselineOf();
  const draft = withConceptPreferencesPickboxSizeText(
    withConceptPreferencesCrosshairSizeText(
      withConceptPreferencesGrid(draftOf(), false),
      '75',
    ),
    '25',
  );
  const [gridWrite, crosshairWrite, pickboxWrite] = conceptPreferencesWrites(draft, baseline).writes;

  assert.equal(conceptPreferenceWriteVisible({ grid: false }, gridWrite), true);
  assert.equal(conceptPreferenceWriteVisible({ grid: true }, gridWrite), false);
  assert.equal(conceptPreferenceWriteVisible({}, gridWrite), false);
  assert.equal(conceptPreferenceWriteVisible({ grid: 0 }, gridWrite), false);

  assert.equal(conceptPreferenceWriteVisible({ crosshairPercent: 75 }, crosshairWrite), true);
  assert.equal(conceptPreferenceWriteVisible({ crosshairPercent: 60 }, crosshairWrite), false);
  assert.equal(
    conceptPreferenceWriteVisible({ crosshairSize: 75 }, crosshairWrite),
    false,
    'the write key alone is not the reported wire field',
  );
  assert.equal(conceptPreferenceWriteVisible({}, crosshairWrite), false);

  assert.equal(conceptPreferenceWriteVisible({ pickboxSize: 25 }, pickboxWrite), true);
  assert.equal(conceptPreferenceWriteVisible({ pickboxSize: 12 }, pickboxWrite), false);
  assert.equal(conceptPreferenceWriteVisible({}, pickboxWrite), false);
  assert.equal(conceptPreferenceWriteVisible({ pickboxSize: '25' }, pickboxWrite), false);
});

test('settle confirms all changed drawing writes through cad_settings', async () => {
  const baseline = baselineOf();
  const draft = withConceptPreferencesPickboxSizeText(
    withConceptPreferencesCrosshairSizeText(
      withConceptPreferencesGrid(draftOf(), false),
      '75',
    ),
    '25',
  );
  const writes = conceptPreferencesWrites(draft, baseline).writes;
  const targets = [
    { grid: false, crosshairPercent: 75, pickboxSize: 12 },
    { grid: false, crosshairPercent: 75, pickboxSize: 25 },
  ];
  let reads = 0;
  const invoke = async (command) => {
    assert.equal(command, 'cad_settings');
    reads += 1;
    return targets[Math.min(reads - 1, targets.length - 1)];
  };
  const settled = await settleConceptPreferencesSettings(invoke, writes, {
    attempts: 4,
    delayMs: 0,
    sleep: async () => {},
  });
  assert.equal(settled.kind, 'ok');
  assert.equal(reads, 2);

  // Missing any one changed key never settles as success.
  const stale = await settleConceptPreferencesSettings(
    async () => ({ grid: false, crosshairPercent: 75, pickboxSize: 12 }),
    writes,
    { attempts: 2, delayMs: 0, sleep: async () => {} },
  );
  assert.equal(stale.kind, 'stale');

  const failed = await settleConceptPreferencesSettings(
    async () => { throw 'settings.read_failed'; },
    writes,
    { attempts: 2, delayMs: 0, sleep: async () => {} },
  );
  assert.deepEqual(failed, { kind: 'failed', error: 'settings.read_failed' });
});

test('a refused or unsettled drawing write keeps the draft and never fakes success', async () => {
  const baseline = baselineOf();
  const draft = withConceptPreferencesPickboxSizeText(
    withConceptPreferencesCrosshairSizeText(draftOf(), '75'),
    '25',
  );
  const writes = conceptPreferencesWrites(draft, baseline).writes;
  // Only the crosshair write landed before the pickbox write was rolled back.
  const partial = { grid: true, crosshairPercent: 75, pickboxSize: 12 };
  const settled = await settleConceptPreferencesSettings(
    async () => partial,
    writes,
    { attempts: 2, delayMs: 0, sleep: async () => {} },
  );
  assert.equal(settled.kind, 'stale', 'a partially applied write is not success');
  assert.deepEqual(settled.settings, partial);

  const dialog = await readModule('domains/concept/ConceptPreferencesDialog.tsx');
  const confirm = dialog.slice(dialog.indexOf('async function confirm'), dialog.indexOf('function resetWorkspace'));
  assert.match(
    confirm,
    /if \(result\.kind !== 'accepted'\) \{\s*setError\(t\('concept\.preferences\.error\.write_failed', \{ reason: result\.code \}\)\);\s*return;/,
    'a refused write reports the host code and keeps the dialog draft',
  );
  assert.match(
    confirm,
    /if \(settled\.kind !== 'ok'\) \{[\s\S]*?setError\(t\('concept\.preferences\.error\.confirm_failed'[\s\S]*?return;/,
    'an unconfirmed read-back keeps the dialog draft',
  );
  assert.match(confirm, /setBaseline\(next\);[\s\S]*?applyConceptPreferencesToolbarDraft\(draft\);[\s\S]*?closeConceptPreferencesDialog\(\);/,
    'only the confirmed read-back closes the window');
  assert.match(dialog, /onClick=\{closeConceptPreferencesDialog\}/, 'Cancel discards the draft without a write');
  assert.equal(draft.grid, true, 'the staged draft stays an immutable value on failure');
  assert.equal(draft.crosshairSizeText, '75');
  assert.equal(draft.pickboxSizeText, '25');
  assert.equal(baseline.crosshairSize, 60, 'the baseline is untouched by staging');
});

test('Preferences > Drawing renders real grid and cursor controls beside the disabled rows', async () => {
  const page = await readModule('domains/concept/ConceptPreferencesDrawingPage.tsx');
  const dialog = await readModule('domains/concept/ConceptPreferencesDialog.tsx');

  assert.match(page, /export function ConceptPreferencesDrawingPage\(/);
  assert.match(page, /id="concept-preferences-show-grid"/);
  assert.match(page, /type="checkbox"/);
  assert.match(page, /checked=\{draft\.grid === true\}/);
  assert.match(page, /disabled=\{!gridAvailable \|\| busy\}/);
  assert.match(page, /onChange=\{event => onGrid\(event\.target\.checked\)\}/);
  assert.match(page, /id="concept-preferences-crosshair-size"/);
  assert.match(page, /id="concept-preferences-pickbox-size"/);
  assert.match(page, /type="number"/);
  assert.match(page, /min=\{CROSSHAIR_SIZE_MIN\}[\s\S]{0,80}max=\{CROSSHAIR_SIZE_MAX\}/);
  assert.match(page, /min=\{PICKBOX_SIZE_MIN\}[\s\S]{0,80}max=\{PICKBOX_SIZE_MAX\}/);
  assert.match(page, /value=\{draft\.crosshairSizeText \?\? ''\}/);
  assert.match(page, /value=\{draft\.pickboxSizeText \?\? ''\}/);
  assert.match(page, /disabled=\{!crosshairAvailable \|\| busy\}/);
  assert.match(page, /disabled=\{!pickboxAvailable \|\| busy\}/);
  assert.match(page, /onChange=\{event => onCrosshairSizeText\(event\.target\.value\)\}/);
  assert.match(page, /onChange=\{event => onPickboxSizeText\(event\.target\.value\)\}/);
  assert.match(page, /concept\.preferences\.drawing\.cursor_grid/);
  assert.match(page, /concept\.preferences\.drawing\.show_grid/);
  assert.match(page, /concept\.preferences\.drawing\.crosshair_size/);
  assert.match(page, /concept\.preferences\.drawing\.pickbox_size/);
  assert.match(page, /concept\.preferences\.drawing\.cursor_grid_hint/);
  assert.match(page, /options\.unit\.percent/);
  assert.match(page, /options\.unit\.pixel/);
  assert.match(page, /aria-label=\{t\('concept\.preferences\.drawing\.crosshair_size'\)\}/);
  assert.match(page, /aria-label=\{t\('concept\.preferences\.drawing\.pickbox_size'\)\}/);

  // The disabled official rows are kept with the neutral unavailable title.
  assert.match(page, /id="concept-preferences-crosshairs" labelKey="concept\.preferences\.drawing\.crosshairs"/);
  assert.match(page, /id="concept-preferences-disable-prepick" labelKey="concept\.preferences\.drawing\.disable_prepick"/);
  assert.match(page, /id="concept-preferences-rotation-grips" labelKey="concept\.preferences\.drawing\.rotation_grips"/);
  assert.match(page, /id="concept-preferences-click-drag"/);
  assert.match(page, /id="concept-preferences-lasso-cw"/);
  assert.match(page, /title=\{unavailable\(t\)\}/);

  const realStart = page.indexOf('concept.preferences.drawing.cursor_grid');
  const realEnd = page.indexOf('concept.preferences.drawing.click_style');
  assert.ok(realStart > 0 && realEnd > realStart, 'the real drawing-aid group precedes the disabled rows');
  const realGroup = page.slice(realStart, realEnd);
  assert.doesNotMatch(realGroup, /readOnly/, 'the real drawing-aid controls are editable when available');
  assert.doesNotMatch(page, /invoke\(|writeSetting|localStorage|sessionStorage/);

  assert.match(dialog, /import \{ ConceptPreferencesDrawingPage \} from '\.\/ConceptPreferencesDrawingPage\.tsx';/);
  assert.match(dialog, /<ConceptPreferencesDrawingPage/);
  assert.match(dialog, /onGrid=\{controls\.onGrid\}/);
  assert.match(dialog, /onCrosshairSizeText=\{controls\.onCrosshairSizeText\}/);
  assert.match(dialog, /onPickboxSizeText=\{controls\.onPickboxSizeText\}/);
  assert.match(dialog, /onGrid: value => setDraft\(current => withConceptPreferencesGrid\(current, value\)\)/);
  assert.match(dialog, /onCrosshairSizeText: value => setDraft\(current => withConceptPreferencesCrosshairSizeText\(current, value\)\)/);
  assert.match(dialog, /onPickboxSizeText: value => setDraft\(current => withConceptPreferencesPickboxSizeText\(current, value\)\)/);
  assert.match(dialog, /concept\.preferences\.error\.invalid_crosshair_size/);
  assert.match(dialog, /concept\.preferences\.error\.invalid_pickbox_size/);
  assert.match(dialog, /writeSetting\(invoke, write\.key, write\.value\)/);
  assert.match(dialog, /settleConceptPreferencesSettings\(invoke, planned\.writes\)/);
  assert.doesNotMatch(dialog, /invoke\(\s*['"]cad_(settings|set_setting)['"]|localStorage|sessionStorage/);

  const draftSource = [
    await readModule('domains/concept/preferences-draft.ts'),
    await readModule('domains/concept/preferences-draft-defaults.ts'),
  ].join('\n');
  assert.match(draftSource, /snapshot\?\.\[CROSSHAIR_PERCENT_FIELD\]/);
  assert.match(draftSource, /field: CROSSHAIR_SIZE_SETTING,\s*\n\s*key: CROSSHAIR_SIZE_SETTING,/);
  assert.match(draftSource, /field: PICKBOX_SIZE_SETTING,\s*\n\s*key: PICKBOX_SIZE_SETTING,/);
  assert.match(draftSource, /field: GRID_SETTING, key: GRID_SETTING, value: draft\.grid/);
  assert.doesNotMatch(draftSource, /invoke\(|localStorage|sessionStorage/);
});

test('drawing-aid copy and CSS are bilingual, placeholder-matched and unbranded', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  const keys = [
    'concept.preferences.drawing.cursor_grid',
    'concept.preferences.drawing.show_grid',
    'concept.preferences.drawing.crosshair_size',
    'concept.preferences.drawing.pickbox_size',
    'concept.preferences.drawing.cursor_grid_hint',
    'concept.preferences.error.invalid_crosshair_size',
    'concept.preferences.error.invalid_pickbox_size',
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
  assert.equal(zh['concept.preferences.drawing.cursor_grid'], '光标与网格');
  assert.equal(en['concept.preferences.drawing.cursor_grid'], 'Cursor & Grid');
  assert.equal(zh['concept.preferences.drawing.show_grid'], '显示网格');
  assert.equal(en['concept.preferences.drawing.show_grid'], 'Show Grid');
  // The unit labels come from the existing Options catalog keys.
  assert.ok(zh['options.unit.percent']);
  assert.ok(en['options.unit.percent']);
  assert.ok(zh['options.unit.pixel']);
  assert.ok(en['options.unit.pixel']);

  const css = await readModule('domains/concept/concept-preferences.css');
  assert.match(css, /\.concept-preferences__unit\s*\{/);
  assert.doesNotMatch(css, BANNED);
});
