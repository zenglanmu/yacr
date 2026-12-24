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
  AXES_SETTING,
  CROSSHAIR_PERCENT_FIELD,
  CROSSHAIR_SIZE_MAX,
  CROSSHAIR_SIZE_MIN,
  CROSSHAIR_SIZE_SETTING,
  GRID_SETTING,
  HOVER_PREVIEW_SETTING,
  PICKBOX_SIZE_MAX,
  PICKBOX_SIZE_MIN,
  PICKBOX_SIZE_SETTING,
  SELECTION_HIGHLIGHT_SETTING,
  SNAP_ENABLED_SETTING,
  SNAP_HINTS_SETTING,
  conceptPreferencesDraftDirty,
  conceptPreferencesDraftFrom,
  conceptPreferencesSettingsFrom,
  conceptPreferencesWrites,
  parseCrosshairSize,
  parsePickboxSize,
  resetConceptWorkspace,
  withConceptPreferencesAxes,
  withConceptPreferencesCrosshairSizeText,
  withConceptPreferencesGrid,
  withConceptPreferencesHoverPreview,
  withConceptPreferencesPickboxSizeText,
  withConceptPreferencesSelectionHighlight,
  withConceptPreferencesSettings,
  withConceptPreferencesSnapEnabled,
  withConceptPreferencesSnapHints,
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
    apertureSize: 10,
    gripSize: 5,
    gripObjLimit: 100,
    snapSpacing: 0.5,
    axes: true,
    selectionHighlight: false,
    snapHints: true,
    snapEnabled: true,
    hoverPreview: false,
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
    apertureSize: 10,
    gripSize: 5,
    gripObjLimit: 100,
    snapSpacing: 0.5,
  }));
  assert.equal(adopted.grid, false);
  assert.equal(adopted.crosshairSizeText, '75');
  assert.equal(adopted.pickboxSizeText, '25');
  assert.equal(withConceptPreferencesSettings(draft, baselineOf()), draft);
});

test('display helpers read the five root booleans strictly and keep missing keys unavailable', () => {
  assert.equal(AXES_SETTING, 'axes');
  assert.equal(SELECTION_HIGHLIGHT_SETTING, 'selectionHighlight');
  assert.equal(SNAP_HINTS_SETTING, 'snapHints');
  assert.equal(SNAP_ENABLED_SETTING, 'snapEnabled');
  assert.equal(HOVER_PREVIEW_SETTING, 'hoverPreview');
  const baseline = baselineOf();
  assert.equal(baseline.axes, true);
  assert.equal(baseline.selectionHighlight, false);
  assert.equal(baseline.snapHints, true);
  assert.equal(baseline.snapEnabled, true);
  assert.equal(baseline.hoverPreview, false);
  const draft = conceptPreferencesDraftFrom(baseline, TOOLBAR);
  assert.equal(draft.axes, true);
  assert.equal(draft.selectionHighlight, false);
  assert.equal(draft.snapHints, true);
  assert.equal(draft.snapEnabled, true);
  assert.equal(draft.hoverPreview, false);
  assert.deepEqual(conceptPreferencesWrites(draft, baseline), { writes: [], error: null });
  assert.equal(conceptPreferencesDraftDirty(draft, baseline, TOOLBAR), false);

  const inverted = baselineOf({
    axes: false,
    selectionHighlight: true,
    snapHints: false,
    snapEnabled: false,
    hoverPreview: true,
  });
  assert.equal(inverted.axes, false);
  assert.equal(inverted.selectionHighlight, true);
  assert.equal(inverted.snapHints, false);
  assert.equal(inverted.snapEnabled, false);
  assert.equal(inverted.hoverPreview, true);

  const missing = baselineOf({
    axes: undefined,
    selectionHighlight: undefined,
    snapHints: undefined,
    snapEnabled: undefined,
    hoverPreview: undefined,
  });
  for (const field of ['axes', 'selectionHighlight', 'snapHints', 'snapEnabled', 'hoverPreview']) {
    assert.equal(missing[field], null, `${field} is unavailable when the host omits it`);
  }
  for (const key of [AXES_SETTING, SELECTION_HIGHLIGHT_SETTING, SNAP_HINTS_SETTING, SNAP_ENABLED_SETTING, HOVER_PREVIEW_SETTING]) {
    for (const invalid of [0, 1, 'true', 'false', null, {}, []]) {
      assert.equal(
        conceptPreferencesSettingsFrom({ [key]: invalid })[key],
        null,
        `${key} ${JSON.stringify(invalid)} is not the boolean wire shape`,
      );
    }
  }
});

test('display helpers stage only changed booleans and write them after the drawing aids', () => {
  const baseline = baselineOf();
  const draft = draftOf();
  const edited = withConceptPreferencesHoverPreview(
    withConceptPreferencesSnapEnabled(
      withConceptPreferencesSnapHints(
        withConceptPreferencesSelectionHighlight(
          withConceptPreferencesAxes(withConceptPreferencesGrid(draft, false), false),
          true,
        ),
        false,
      ),
      false,
    ),
    true,
  );
  assert.notEqual(edited, draft);
  assert.equal(draft.axes, true, 'staging returns a new draft and keeps the old one');
  assert.equal(draft.selectionHighlight, false);
  assert.equal(draft.snapHints, true);
  assert.equal(draft.snapEnabled, true);
  assert.equal(draft.hoverPreview, false);
  assert.equal(edited.axes, false);
  assert.equal(edited.selectionHighlight, true);
  assert.equal(edited.snapHints, false);
  assert.equal(edited.snapEnabled, false);
  assert.equal(edited.hoverPreview, true);
  assert.deepEqual(conceptPreferencesWrites(edited, baseline), {
    writes: [
      { field: GRID_SETTING, key: 'grid', value: false },
      { field: AXES_SETTING, key: 'axes', value: false },
      { field: SELECTION_HIGHLIGHT_SETTING, key: 'selectionHighlight', value: true },
      { field: SNAP_HINTS_SETTING, key: 'snapHints', value: false },
      { field: SNAP_ENABLED_SETTING, key: 'snapEnabled', value: false },
      { field: HOVER_PREVIEW_SETTING, key: 'hoverPreview', value: true },
    ],
    error: null,
  });
  assert.equal(conceptPreferencesDraftDirty(edited, baseline, TOOLBAR), true);

  // Each helper is the only changed key in its own plan.
  const singleChanges = [
    [withConceptPreferencesAxes, false, AXES_SETTING],
    [withConceptPreferencesSelectionHighlight, true, SELECTION_HIGHLIGHT_SETTING],
    [withConceptPreferencesSnapHints, false, SNAP_HINTS_SETTING],
    [withConceptPreferencesSnapEnabled, false, SNAP_ENABLED_SETTING],
    [withConceptPreferencesHoverPreview, true, HOVER_PREVIEW_SETTING],
  ];
  for (const [apply, value, key] of singleChanges) {
    assert.deepEqual(conceptPreferencesWrites(apply(draft, value), baseline).writes, [
      { field: key, key, value },
    ]);
  }

  // Re-applying the baseline value is a no-op on the draft and writes nothing.
  assert.equal(withConceptPreferencesAxes(draft, true), draft);
  assert.equal(withConceptPreferencesSelectionHighlight(draft, false), draft);
  assert.equal(withConceptPreferencesSnapHints(draft, true), draft);
  assert.equal(withConceptPreferencesSnapEnabled(draft, true), draft);
  assert.equal(withConceptPreferencesHoverPreview(draft, false), draft);
  assert.equal(conceptPreferencesWrites(withConceptPreferencesAxes(draft, true), baseline).writes.length, 0);
  assert.equal(conceptPreferencesWrites(withConceptPreferencesSelectionHighlight(draft, false), baseline).writes.length, 0);
  assert.equal(conceptPreferencesWrites(withConceptPreferencesSnapHints(draft, true), baseline).writes.length, 0);
  assert.equal(conceptPreferencesWrites(withConceptPreferencesSnapEnabled(draft, true), baseline).writes.length, 0);
  assert.equal(conceptPreferencesWrites(withConceptPreferencesHoverPreview(draft, false), baseline).writes.length, 0);
});

test('unreported display helpers stay unavailable and are never edited or written', () => {
  const baseline = conceptPreferencesSettingsFrom({});
  const draft = conceptPreferencesDraftFrom(baseline, TOOLBAR);
  for (const field of ['axes', 'selectionHighlight', 'snapHints', 'snapEnabled', 'hoverPreview']) {
    assert.equal(baseline[field], null);
    assert.equal(draft[field], null);
  }
  assert.equal(withConceptPreferencesAxes(draft, true), draft);
  assert.equal(withConceptPreferencesSelectionHighlight(draft, true), draft);
  assert.equal(withConceptPreferencesSnapHints(draft, true), draft);
  assert.equal(withConceptPreferencesSnapEnabled(draft, true), draft);
  assert.equal(withConceptPreferencesHoverPreview(draft, true), draft);
  assert.deepEqual(conceptPreferencesWrites(draft, baseline), { writes: [], error: null });
  assert.equal(conceptPreferencesDraftDirty(draft, baseline, TOOLBAR), false);
});

test('read-back adopts the five display-helper booleans and Reset Workspace keeps them', () => {
  const draft = draftOf();
  const adopted = withConceptPreferencesSettings(draft, baselineOf({
    axes: false,
    selectionHighlight: true,
    snapHints: false,
    snapEnabled: false,
    hoverPreview: true,
  }));
  assert.equal(adopted.axes, false);
  assert.equal(adopted.selectionHighlight, true);
  assert.equal(adopted.snapHints, false);
  assert.equal(adopted.snapEnabled, false);
  assert.equal(adopted.hoverPreview, true);
  assert.equal(withConceptPreferencesSettings(draft, baselineOf()), draft);

  const kept = resetConceptWorkspace({
    axes: false,
    selectionHighlight: true,
    snapHints: false,
    snapEnabled: false,
    hoverPreview: true,
  });
  assert.equal(kept.axes, false);
  assert.equal(kept.selectionHighlight, true);
  assert.equal(kept.snapHints, false);
  assert.equal(kept.snapEnabled, false);
  assert.equal(kept.hoverPreview, true);
  const cleared = resetConceptWorkspace();
  for (const field of ['axes', 'selectionHighlight', 'snapHints', 'snapEnabled', 'hoverPreview']) {
    assert.equal(cleared[field], null);
  }
});

test('display-helper read-back requires the exact boolean under the same key', () => {
  const baseline = baselineOf();
  const edited = withConceptPreferencesHoverPreview(
    withConceptPreferencesSnapEnabled(
      withConceptPreferencesSnapHints(
        withConceptPreferencesSelectionHighlight(
          withConceptPreferencesAxes(draftOf(), false),
          true,
        ),
        false,
      ),
      false,
    ),
    true,
  );
  const writes = conceptPreferencesWrites(edited, baseline).writes;
  assert.deepEqual(writes.map(write => write.key), [
    'axes',
    'selectionHighlight',
    'snapHints',
    'snapEnabled',
    'hoverPreview',
  ]);
  for (const write of writes) {
    assert.equal(write.field, write.key);
    assert.equal(typeof write.value, 'boolean');
    assert.equal(conceptPreferenceWriteVisible({ [write.key]: write.value }, write), true);
    assert.equal(conceptPreferenceWriteVisible({ [write.key]: !write.value }, write), false);
    assert.equal(conceptPreferenceWriteVisible({}, write), false);
    assert.equal(conceptPreferenceWriteVisible({ [write.key]: 1 }, write), false);
    assert.equal(conceptPreferenceWriteVisible({ [write.key]: String(write.value) }, write), false);
    assert.equal(conceptPreferenceWriteVisible({ [write.key]: null }, write), false);
  }
});

test('settle confirms the five display-helper writes through cad_settings', async () => {
  const baseline = baselineOf();
  const edited = withConceptPreferencesHoverPreview(
    withConceptPreferencesSnapEnabled(
      withConceptPreferencesSnapHints(
        withConceptPreferencesSelectionHighlight(
          withConceptPreferencesAxes(draftOf(), false),
          true,
        ),
        false,
      ),
      false,
    ),
    true,
  );
  const writes = conceptPreferencesWrites(edited, baseline).writes;
  const partial = { axes: false, selectionHighlight: true, snapHints: false, snapEnabled: false, hoverPreview: false };
  const full = { axes: false, selectionHighlight: true, snapHints: false, snapEnabled: false, hoverPreview: true };
  const targets = [partial, full];
  let reads = 0;
  const invoke = async command => {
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

  // Missing the last helper key never settles as success.
  const stale = await settleConceptPreferencesSettings(
    async () => partial,
    writes,
    { attempts: 2, delayMs: 0, sleep: async () => {} },
  );
  assert.equal(stale.kind, 'stale');
  assert.deepEqual(stale.settings, partial);

  const failed = await settleConceptPreferencesSettings(
    async () => { throw 'settings.read_failed'; },
    writes,
    { attempts: 2, delayMs: 0, sleep: async () => {} },
  );
  assert.deepEqual(failed, { kind: 'failed', error: 'settings.read_failed' });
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
  const hook = await readModule('domains/concept/useConceptPreferencesDialog.ts');
  const chrome = await readModule('domains/concept/ConceptPreferencesChrome.tsx');
  const confirm = hook.slice(hook.indexOf('async function confirm'), hook.indexOf('function resetWorkspace'));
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
  assert.match(dialog, /onCancel=\{closeConceptPreferencesDialog\}/, 'Cancel discards the draft without a write');
  assert.match(chrome, /onClick=\{onCancel\}/);
  assert.equal(draft.grid, true, 'the staged draft stays an immutable value on failure');
  assert.equal(draft.crosshairSizeText, '75');
  assert.equal(draft.pickboxSizeText, '25');
  assert.equal(baseline.crosshairSize, 60, 'the baseline is untouched by staging');
});

test('Preferences > Drawing renders real grid and cursor controls beside the disabled rows', async () => {
  const page = await readModule('domains/concept/ConceptPreferencesDrawingPage.tsx');
  const grid = await readModule('domains/concept/DrawingPreferencesGrid.tsx');
  const dialog = await readModule('domains/concept/ConceptPreferencesDialog.tsx');
  const hook = await readModule('domains/concept/useConceptPreferencesDialog.ts');
  const pageContent = await readModule('domains/concept/ConceptPreferencesPageContent.tsx');

  assert.match(page, /export function ConceptPreferencesDrawingPage\(/);
  assert.match(grid, /export function DrawingPreferencesGrid\(/);
  assert.match(grid, /id="concept-preferences-show-grid"/);
  assert.match(grid, /type="checkbox"/);
  assert.match(grid, /checked=\{draft\.grid === true\}/);
  assert.match(grid, /disabled=\{!gridAvailable \|\| busy\}/);
  assert.match(grid, /onChange=\{event => onGrid\(event\.target\.checked\)\}/);
  assert.match(grid, /id="concept-preferences-crosshair-size"/);
  assert.match(grid, /id="concept-preferences-pickbox-size"/);
  assert.match(grid, /type="number"/);
  assert.match(grid, /min=\{CROSSHAIR_SIZE_MIN\}[\s\S]{0,80}max=\{CROSSHAIR_SIZE_MAX\}/);
  assert.match(grid, /min=\{PICKBOX_SIZE_MIN\}[\s\S]{0,80}max=\{PICKBOX_SIZE_MAX\}/);
  assert.match(grid, /value=\{draft\.crosshairSizeText \?\? ''\}/);
  assert.match(grid, /value=\{draft\.pickboxSizeText \?\? ''\}/);
  assert.match(grid, /disabled=\{!crosshairAvailable \|\| busy\}/);
  assert.match(grid, /disabled=\{!pickboxAvailable \|\| busy\}/);
  assert.match(grid, /onChange=\{event => onCrosshairSizeText\(event\.target\.value\)\}/);
  assert.match(grid, /onChange=\{event => onPickboxSizeText\(event\.target\.value\)\}/);
  assert.match(grid, /concept\.preferences\.drawing\.cursor_grid/);
  assert.match(grid, /concept\.preferences\.drawing\.show_grid/);
  assert.match(grid, /concept\.preferences\.drawing\.crosshair_size/);
  assert.match(grid, /concept\.preferences\.drawing\.pickbox_size/);
  assert.match(grid, /concept\.preferences\.drawing\.cursor_grid_hint/);
  assert.match(grid, /options\.unit\.percent/);
  assert.match(grid, /options\.unit\.pixel/);
  assert.match(grid, /aria-label=\{t\('concept\.preferences\.drawing\.crosshair_size'\)\}/);
  assert.match(grid, /aria-label=\{t\('concept\.preferences\.drawing\.pickbox_size'\)\}/);

  // The disabled official rows are kept with the neutral unavailable title.
  assert.match(page, /id="concept-preferences-crosshairs" labelKey="concept\.preferences\.drawing\.crosshairs"/);
  assert.match(page, /id="concept-preferences-disable-prepick" labelKey="concept\.preferences\.drawing\.disable_prepick"/);
  assert.match(page, /id="concept-preferences-rotation-grips" labelKey="concept\.preferences\.drawing\.rotation_grips"/);
  assert.match(page, /id="concept-preferences-click-drag"/);
  assert.match(page, /id="concept-preferences-lasso-cw"/);
  assert.match(page, /title=\{unavailable\(t\)\}/);

  const realStart = page.indexOf('<DrawingPreferencesGrid');
  const realEnd = page.indexOf('concept.preferences.drawing.click_style');
  assert.ok(realStart > 0 && realEnd > realStart, 'the real drawing-aid group precedes the disabled rows');
  const realGroup = page.slice(realStart, realEnd);
  assert.doesNotMatch(realGroup, /readOnly/, 'the real drawing-aid controls are editable when available');
  assert.ok(grid.includes('concept.preferences.drawing.cursor_grid'), 'the real grid group lives in its display view');
  assert.ok(
    realStart
      < page.indexOf('<DrawingPreferencesHelpers')
      && page.indexOf('<DrawingPreferencesHelpers')
      < page.indexOf('<DrawingPreferencesSelection')
      && page.indexOf('<DrawingPreferencesSelection')
      < page.indexOf('<DrawingPreferencesPointer')
      && page.indexOf('<DrawingPreferencesPointer') < realEnd,
    'the live groups mount in the existing order before the disabled rows',
  );
  assert.doesNotMatch(grid, /readOnly/, 'the real drawing-aid controls are editable when available');
  for (const source of [page, grid]) {
    assert.doesNotMatch(source, /invoke\(|writeSetting|localStorage|sessionStorage/);
    assert.doesNotMatch(source, /useState|useEffect|useRef/);
  }

  assert.match(pageContent, /import \{ ConceptPreferencesDrawingPage \} from '\.\/ConceptPreferencesDrawingPage\.tsx';/);
  assert.match(pageContent, /<ConceptPreferencesDrawingPage/);
  assert.match(pageContent, /onGrid=\{controls\.onGrid\}/);
  assert.match(pageContent, /onCrosshairSizeText=\{controls\.onCrosshairSizeText\}/);
  assert.match(pageContent, /onPickboxSizeText=\{controls\.onPickboxSizeText\}/);
  assert.match(hook, /onGrid: value => setDraft\(current => withConceptPreferencesGrid\(current, value\)\)/);
  assert.match(hook, /onCrosshairSizeText: value => setDraft\(current => withConceptPreferencesCrosshairSizeText\(current, value\)\)/);
  assert.match(hook, /onPickboxSizeText: value => setDraft\(current => withConceptPreferencesPickboxSizeText\(current, value\)\)/);
  assert.match(hook, /concept\.preferences\.error\.invalid_crosshair_size/);
  assert.match(hook, /concept\.preferences\.error\.invalid_pickbox_size/);
  assert.match(hook, /writeSetting\(invoke, write\.key, write\.value\)/);
  assert.match(hook, /settleConceptPreferencesSettings\(invoke, planned\.writes\)/);
  assert.doesNotMatch(dialog, /invoke\(\s*['"]cad_(settings|set_setting)['"]|localStorage|sessionStorage/);
  assert.doesNotMatch(hook, /invoke\(\s*['"]cad_(settings|set_setting)['"]|localStorage|sessionStorage/);

  const draftSource = [
    await readModule('domains/concept/preferences-draft.ts'),
    await readModule('domains/concept/preferences-draft-settings.ts'),
    await readModule('domains/concept/preferences-draft-defaults.ts'),
    await readModule('domains/concept/preferences-draft-transitions.ts'),
  ].join('\n');
  assert.match(draftSource, /snapshot\?\.\[CROSSHAIR_PERCENT_FIELD\]/);
  assert.match(draftSource, /field: CROSSHAIR_SIZE_SETTING,\s*\n\s*key: CROSSHAIR_SIZE_SETTING,/);
  assert.match(draftSource, /field: PICKBOX_SIZE_SETTING,\s*\n\s*key: PICKBOX_SIZE_SETTING,/);
  assert.match(draftSource, /field: GRID_SETTING, key: GRID_SETTING, value: draft\.grid/);
  assert.doesNotMatch(draftSource, /invoke\(|localStorage|sessionStorage/);
});

test('Preferences > Drawing wires the five Display helpers through the window draft', async () => {
  const page = await readModule('domains/concept/ConceptPreferencesDrawingPage.tsx');
  const grid = await readModule('domains/concept/DrawingPreferencesGrid.tsx');
  const helpersView = await readModule('domains/concept/DrawingPreferencesHelpers.tsx');
  const dialog = await readModule('domains/concept/ConceptPreferencesDialog.tsx');
  const hook = await readModule('domains/concept/useConceptPreferencesDialog.ts');
  const pageContent = await readModule('domains/concept/ConceptPreferencesPageContent.tsx');
  const chrome = await readModule('domains/concept/ConceptPreferencesChrome.tsx');
  const transitions = await readModule('domains/concept/preferences-draft-transitions.ts');
  const settingsSource = await readModule('domains/concept/preferences-settings.ts');
  const draftSource = [
    await readModule('domains/concept/preferences-draft.ts'),
    await readModule('domains/concept/preferences-draft-settings.ts'),
    await readModule('domains/concept/preferences-draft-defaults.ts'),
  ].join('\n');

  assert.match(helpersView, /concept\.preferences\.drawing\.display_helpers/);
  const helpers = [
    ['concept-preferences-axes', 'axes', 'axesAvailable', 'axesTitle', 'onAxes', 'Axes'],
    [
      'concept-preferences-selection-highlight',
      'selectionHighlight',
      'selectionHighlightAvailable',
      'selectionHighlightTitle',
      'onSelectionHighlight',
      'SelectionHighlight',
    ],
    [
      'concept-preferences-snap-hints',
      'snapHints',
      'snapHintsAvailable',
      'snapHintsTitle',
      'onSnapHints',
      'SnapHints',
    ],
    [
      'concept-preferences-snap-enabled',
      'snapEnabled',
      'snapEnabledAvailable',
      'snapEnabledTitle',
      'onSnapEnabled',
      'SnapEnabled',
    ],
    [
      'concept-preferences-hover-preview',
      'hoverPreview',
      'hoverPreviewAvailable',
      'hoverPreviewTitle',
      'onHoverPreview',
      'HoverPreview',
    ],
  ];
  for (const [id, field, available, title, handler] of helpers) {
    assert.match(helpersView, new RegExp(`id="${id}"`));
    assert.match(helpersView, new RegExp(`htmlFor="${id}"`));
    assert.match(helpersView, new RegExp(`const ${available} = settingsReady && draft\\.${field} !== null;`));
    assert.match(helpersView, new RegExp(`checked=\\{draft\\.${field} === true\\}`));
    assert.match(helpersView, new RegExp(`disabled=\\{!${available} \\|\\| busy\\}`));
    assert.match(helpersView, new RegExp(`title=\\{${title}\\}`));
    assert.match(helpersView, new RegExp(`onChange=\\{event => ${handler}\\(event\\.target\\.checked\\)\\}`));
    assert.match(helpersView, new RegExp(`options\\.field\\.${field}`));
    assert.match(helpersView, new RegExp(`options\\.help\\.${field}`));
    assert.match(helpersView, new RegExp(`concept-preferences__label\\$\\{${available} \\? '' : ' concept-preferences__label--disabled'\\}`));
  }

  // The helper group sits after Cursor & Grid and before the disabled rows.
  const helperStart = page.indexOf('<DrawingPreferencesHelpers');
  const helperEnd = page.indexOf('concept.preferences.drawing.click_style');
  assert.ok(helperStart > page.indexOf('<DrawingPreferencesGrid'));
  assert.ok(helperEnd > helperStart);
  const helperKey = helpersView.indexOf('concept.preferences.drawing.display_helpers');
  assert.ok(helperKey > 0, 'the helper group title lives in the display view');
  const helperGroup = helpersView.slice(helperKey);
  assert.doesNotMatch(helperGroup, /readOnly/, 'the display helpers are editable when available');
  assert.match(helperGroup, /concept-preferences__row/);
  assert.match(helperGroup, /concept-preferences__check/);
  assert.match(helperGroup, /concept-preferences__label/);
  for (const source of [page, grid, helpersView]) {
    assert.doesNotMatch(source, /invoke\(|writeSetting|localStorage|sessionStorage|useState|useEffect|useRef/);
    assert.doesNotMatch(source, /cad_command|cad_status|submitCommand/);
  }

  // The existing drawing aids and disabled reference rows stay rendered.
  assert.match(grid, /id="concept-preferences-show-grid"/);
  assert.match(grid, /id="concept-preferences-crosshair-size"/);
  assert.match(grid, /id="concept-preferences-pickbox-size"/);
  assert.match(page, /id="concept-preferences-click-drag"/);
  assert.match(page, /id="concept-preferences-lasso-cw"/);
  assert.match(page, /id="concept-preferences-crosshairs"/);
  assert.match(page, /title=\{unavailable\(t\)\}/);

  for (const [id, field, , , , name] of helpers) {
    const withName = `withConceptPreferences${name}`;
    assert.ok(id.length > 0);
    assert.match(pageContent, new RegExp(`on${name}=\\{controls\\.on${name}\\}`));
    assert.match(
      hook,
      new RegExp(`on${name}: value => setDraft\\(current => ${withName}\\(current, value\\)\\)`),
    );
    assert.match(hook, new RegExp(`${withName},`));
    assert.match(hook, new RegExp(`EMPTY_SETTINGS[\\s\\S]*?${field}: null,`));
  }
  assert.match(pageContent, /import \{ ConceptPreferencesDrawingPage \} from '\.\/ConceptPreferencesDrawingPage\.tsx';/);
  assert.match(pageContent, /<ConceptPreferencesDrawingPage/);
  assert.match(pageContent, /onAxes=\{controls\.onAxes\}/);
  assert.match(pageContent, /onSelectionHighlight=\{controls\.onSelectionHighlight\}/);
  assert.match(pageContent, /onSnapHints=\{controls\.onSnapHints\}/);
  assert.match(pageContent, /onSnapEnabled=\{controls\.onSnapEnabled\}/);
  assert.match(pageContent, /onHoverPreview=\{controls\.onHoverPreview\}/);
  assert.match(hook, /writeSetting\(invoke, write\.key, write\.value\)/);
  assert.match(hook, /settleConceptPreferencesSettings\(invoke, planned\.writes\)/);
  assert.match(dialog, /onCancel=\{closeConceptPreferencesDialog\}/);
  assert.match(chrome, /onClick=\{onCancel\}/);
  assert.match(hook, /event\.key !== 'Escape'/);
  assert.match(dialog, /if \(event\.target === event\.currentTarget && !busy\) closeConceptPreferencesDialog\(\);/);
  const confirm = hook.slice(hook.indexOf('async function confirm'), hook.indexOf('function resetWorkspace'));
  assert.match(confirm, /if \(result\.kind !== 'accepted'\) \{[\s\S]*?return;/);
  assert.match(confirm, /if \(settled\.kind !== 'ok'\) \{[\s\S]*?return;/);
  assert.doesNotMatch(dialog, /invoke\(\s*['"]cad_(settings|set_setting)['"]|localStorage|sessionStorage/);
  assert.doesNotMatch(hook, /invoke\(\s*['"]cad_(settings|set_setting)['"]|localStorage|sessionStorage/);

  const fieldRows = [
    ['axes', 'AXES_SETTING', 'Axes'],
    ['selectionHighlight', 'SELECTION_HIGHLIGHT_SETTING', 'SelectionHighlight'],
    ['snapHints', 'SNAP_HINTS_SETTING', 'SnapHints'],
    ['snapEnabled', 'SNAP_ENABLED_SETTING', 'SnapEnabled'],
    ['hoverPreview', 'HOVER_PREVIEW_SETTING', 'HoverPreview'],
  ];
  for (const [field, constant, name] of fieldRows) {
    assert.match(draftSource, new RegExp(`export const ${constant} = '${field}';`));
    assert.match(draftSource, new RegExp(`snapshot\\?\\.\\[${constant}\\]`));
    assert.match(draftSource, new RegExp(`typeof ${field} === 'boolean' \\? ${field} : null`));
    assert.match(draftSource, new RegExp(`export function withConceptPreferences${name}\\(`));
    assert.match(draftSource, new RegExp(`${field}: keep\\.${field} \\?\\? null,`));
    assert.match(transitions, new RegExp(`field: ${constant}`));
    assert.match(transitions, new RegExp(`key: ${constant}`));
    assert.match(transitions, new RegExp(`value: draft\\.${field}`));
    assert.match(settingsSource, new RegExp(`case ${constant}:`));
    assert.match(settingsSource, new RegExp(`settings\\?\\.\\[${constant}\\]`));
  }
  assert.match(draftSource, /export \{ conceptPreferencesWrites \};/);
  assert.match(draftSource, /import \{ conceptPreferencesWrites \} from '\.\/preferences-draft-transitions\.ts';/);
  assert.match(transitions, /export function conceptPreferencesWrites\(/);
  assert.doesNotMatch(draftSource, /invoke\(|localStorage|sessionStorage/);
  assert.doesNotMatch(transitions, /invoke\(|writeSetting|readSettings|localStorage|sessionStorage|useState|useEffect|useRef/);
  assert.doesNotMatch(settingsSource, /localStorage|sessionStorage/);
});

test('display-helper write failures keep the draft and Cancel discards it', async () => {
  const baseline = baselineOf();
  const draft = withConceptPreferencesHoverPreview(
    withConceptPreferencesSnapEnabled(
      withConceptPreferencesSnapHints(
        withConceptPreferencesSelectionHighlight(
          withConceptPreferencesAxes(draftOf(), false),
          true,
        ),
        false,
      ),
      false,
    ),
    true,
  );
  const writes = conceptPreferencesWrites(draft, baseline).writes;
  const partial = { axes: false, selectionHighlight: true, snapHints: false, snapEnabled: false, hoverPreview: false };
  const settled = await settleConceptPreferencesSettings(
    async () => partial,
    writes,
    { attempts: 2, delayMs: 0, sleep: async () => {} },
  );
  assert.equal(settled.kind, 'stale', 'a partially applied helper write is not success');
  assert.deepEqual(settled.settings, partial);
  assert.equal(draft.axes, false, 'the staged draft stays an immutable value on failure');
  assert.equal(draft.selectionHighlight, true);
  assert.equal(draft.snapHints, false);
  assert.equal(draft.snapEnabled, false);
  assert.equal(draft.hoverPreview, true);
  assert.equal(baseline.axes, true, 'the baseline is untouched by staging');
  assert.equal(conceptPreferencesDraftFrom(baseline, TOOLBAR).axes, true, 'a fresh draft reads the committed value');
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
    'concept.preferences.drawing.display_helpers',
    'concept.preferences.drawing.selection_grips_snap',
    'concept.preferences.drawing.pointer_navigation',
    'concept.preferences.error.invalid_crosshair_size',
    'concept.preferences.error.invalid_pickbox_size',
    'concept.preferences.error.invalid_aperture_size',
    'concept.preferences.error.invalid_grip_size',
    'concept.preferences.error.invalid_grip_obj_limit',
    'concept.preferences.error.invalid_snap_spacing',
    'concept.preferences.error.invalid_orbit_sensitivity',
    'concept.preferences.error.invalid_pinch_pan_deadzone',
    'concept.preferences.error.invalid_pinch_zoom_deadzone',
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
  assert.equal(zh['concept.preferences.drawing.display_helpers'], '显示辅助');
  assert.equal(en['concept.preferences.drawing.display_helpers'], 'Display helpers');
  assert.equal(zh['concept.preferences.drawing.selection_grips_snap'], '选择、夹点与捕捉');
  assert.equal(en['concept.preferences.drawing.selection_grips_snap'], 'Selection, Grips & Snapping');
  assert.equal(zh['concept.preferences.drawing.pointer_navigation'], '指针与导航');
  assert.equal(en['concept.preferences.drawing.pointer_navigation'], 'Pointer & Navigation');
  for (const field of [
    'axes',
    'selectionHighlight',
    'snapHints',
    'snapEnabled',
    'hoverPreview',
    'apertureSize',
    'gripSize',
    'gripObjLimit',
    'snapSpacing',
    'leftDragPans',
    'orbitSensitivity',
    'orbitPoleMode',
    'pinchPanDeadzone',
    'pinchZoomDeadzone',
    'pinchSwitchChannel',
  ]) {
    for (const prefix of ['options.field.', 'options.help.']) {
      const key = `${prefix}${field}`;
      assert.ok(zh[key], `zh-CN ${key} exists`);
      assert.ok(en[key], `en ${key} exists`);
      assert.doesNotMatch(zh[key], BANNED, `zh-CN ${key} has no forbidden wording`);
      assert.doesNotMatch(en[key], BANNED, `en ${key} has no forbidden wording`);
    }
  }
  // The unit labels come from the existing Options catalog keys.
  assert.ok(zh['options.unit.percent']);
  assert.ok(en['options.unit.percent']);
  assert.ok(zh['options.unit.pixel']);
  assert.ok(en['options.unit.pixel']);
  assert.ok(zh['options.unit.objects']);
  assert.ok(en['options.unit.objects']);
  assert.ok(zh['options.unit.drawing_units']);
  assert.ok(en['options.unit.drawing_units']);

  const css = await readModule('domains/concept/concept-preferences.css');
  assert.match(css, /\.concept-preferences__unit\s*\{/);
  assert.doesNotMatch(css, BANNED);
});
