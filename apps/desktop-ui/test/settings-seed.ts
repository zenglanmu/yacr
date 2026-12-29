// Split out of `concept-preferences-drawing.test.ts` (piece 2) to keep both files within the 500-line gate.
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
export { BANNED, TOOLBAR, baselineOf, draftOf, snapshot };
