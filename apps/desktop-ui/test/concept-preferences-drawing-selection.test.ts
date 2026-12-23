// Preferences > Drawing selection, grip and snap spacing settings.
//
// The pure half exercises the four real root numbers (`apertureSize`,
// `gripSize`, `gripObjLimit` and `snapSpacing`): strict snapshot reading and
// range checks, exact-text staging, changed-key-only numeric writes, read-back
// confirmation and the settle/failure transitions. The React half is
// source-checked because these suites run plain Node without a DOM.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readModule } from './helpers.ts';
import {
  APERTURE_SIZE_MAX,
  APERTURE_SIZE_MIN,
  APERTURE_SIZE_SETTING,
  AXES_SETTING,
  GRID_SETTING,
  GRIP_OBJ_LIMIT_MAX,
  GRIP_OBJ_LIMIT_MIN,
  GRIP_OBJ_LIMIT_SETTING,
  GRIP_SIZE_MAX,
  GRIP_SIZE_MIN,
  GRIP_SIZE_SETTING,
  SNAP_SPACING_MAX,
  SNAP_SPACING_MIN,
  SNAP_SPACING_SETTING,
  conceptPreferencesDraftDirty,
  conceptPreferencesDraftFrom,
  conceptPreferencesSettingsFrom,
  conceptPreferencesWrites,
  parseApertureSize,
  parseGripObjLimit,
  parseGripSize,
  parseSnapSpacing,
  resetConceptWorkspace,
  withConceptPreferencesApertureSizeText,
  withConceptPreferencesAxes,
  withConceptPreferencesGripObjLimitText,
  withConceptPreferencesGripSizeText,
  withConceptPreferencesGrid,
  withConceptPreferencesSettings,
  withConceptPreferencesSnapSpacingText,
} from '../src/domains/concept/preferences-draft.ts';
import {
  conceptPreferenceWriteVisible,
  settleConceptPreferencesSettings,
} from '../src/domains/concept/preferences-settings.ts';

const TOOLBAR = Object.freeze({ hidden: [], largeIcons: false, tooltips: true });

function snapshot(overrides = {}) {
  return Object.freeze({
    grid: true,
    axes: true,
    apertureSize: 10,
    gripSize: 5,
    gripObjLimit: 100,
    snapSpacing: 0.5,
    ...overrides,
  });
}

function draftOf(overrides) {
  return conceptPreferencesDraftFrom(conceptPreferencesSettingsFrom(snapshot(overrides)), TOOLBAR);
}

function baselineOf(overrides) {
  return conceptPreferencesSettingsFrom(snapshot(overrides));
}

test('selection, grips and snap spacing read strictly from the four real root keys', () => {
  assert.equal(APERTURE_SIZE_SETTING, 'apertureSize');
  assert.equal(GRIP_SIZE_SETTING, 'gripSize');
  assert.equal(GRIP_OBJ_LIMIT_SETTING, 'gripObjLimit');
  assert.equal(SNAP_SPACING_SETTING, 'snapSpacing');
  assert.equal(APERTURE_SIZE_MIN, 1);
  assert.equal(APERTURE_SIZE_MAX, 50);
  assert.equal(GRIP_SIZE_MIN, 1);
  assert.equal(GRIP_SIZE_MAX, 255);
  assert.equal(GRIP_OBJ_LIMIT_MIN, 0);
  assert.equal(GRIP_OBJ_LIMIT_MAX, 32767);
  assert.equal(SNAP_SPACING_MIN, Number.MIN_VALUE);
  assert.equal(SNAP_SPACING_MAX, 1_000_000);

  const baseline = baselineOf();
  assert.equal(baseline.apertureSize, 10);
  assert.equal(baseline.gripSize, 5);
  assert.equal(baseline.gripObjLimit, 100);
  assert.equal(baseline.snapSpacing, 0.5);
  const draft = conceptPreferencesDraftFrom(baseline, TOOLBAR);
  assert.equal(draft.apertureSizeText, '10');
  assert.equal(draft.gripSizeText, '5');
  assert.equal(draft.gripObjLimitText, '100');
  assert.equal(draft.snapSpacingText, '0.5');
  assert.deepEqual(conceptPreferencesWrites(draft, baseline), { writes: [], error: null });
  assert.equal(conceptPreferencesDraftDirty(draft, baseline, TOOLBAR), false);

  assert.equal(conceptPreferencesSettingsFrom({ apertureSize: 1 }).apertureSize, 1);
  assert.equal(conceptPreferencesSettingsFrom({ apertureSize: 50 }).apertureSize, 50);
  assert.equal(conceptPreferencesSettingsFrom({ gripSize: 1 }).gripSize, 1);
  assert.equal(conceptPreferencesSettingsFrom({ gripSize: 255 }).gripSize, 255);
  assert.equal(conceptPreferencesSettingsFrom({ gripObjLimit: 0 }).gripObjLimit, 0);
  assert.equal(conceptPreferencesSettingsFrom({ gripObjLimit: 32767 }).gripObjLimit, 32767);
  assert.equal(conceptPreferencesSettingsFrom({ snapSpacing: 1e-7 }).snapSpacing, 1e-7);
  assert.equal(conceptPreferencesSettingsFrom({ snapSpacing: 2.5 }).snapSpacing, 2.5);
  assert.equal(conceptPreferencesSettingsFrom({ snapSpacing: 1_000_000 }).snapSpacing, 1_000_000);

  const invalidByKey = {
    [APERTURE_SIZE_SETTING]: [undefined, null, '10', true, 0, 51, 1.5, NaN, Infinity, -Infinity],
    [GRIP_SIZE_SETTING]: [undefined, null, '5', true, 0, 256, 1.5, NaN, Infinity, -Infinity],
    [GRIP_OBJ_LIMIT_SETTING]: [undefined, null, '100', true, -1, 32768, 1.5, NaN, Infinity, -Infinity],
    [SNAP_SPACING_SETTING]: [undefined, null, '0.5', true, 0, -1, NaN, Infinity, -Infinity, 1_000_001],
  };
  const fieldByKey = {
    [APERTURE_SIZE_SETTING]: 'apertureSize',
    [GRIP_SIZE_SETTING]: 'gripSize',
    [GRIP_OBJ_LIMIT_SETTING]: 'gripObjLimit',
    [SNAP_SPACING_SETTING]: 'snapSpacing',
  };
  for (const [key, invalids] of Object.entries(invalidByKey)) {
    const field = fieldByKey[key];
    for (const invalid of invalids) {
      assert.equal(
        conceptPreferencesSettingsFrom({ [key]: invalid })[field],
        null,
        `${key} ${String(invalid)} is unavailable instead of being coerced`,
      );
    }
  }
});

test('selection, grip and snap spacing parsers enforce their exact bounds and wire shapes', () => {
  assert.equal(parseApertureSize('1'), 1);
  assert.equal(parseApertureSize(' 50 '), 50);
  for (const invalid of ['', ' ', '0', '51', '1.5', '1e1', 'abc', 'NaN', 'Infinity', '-1']) {
    assert.equal(parseApertureSize(invalid), null, `aperture ${JSON.stringify(invalid)} is refused`);
  }
  assert.equal(parseGripSize('1'), 1);
  assert.equal(parseGripSize('255'), 255);
  for (const invalid of ['', ' ', '0', '256', '1.5', '1e2', 'abc', 'NaN', 'Infinity', '-1']) {
    assert.equal(parseGripSize(invalid), null, `grip size ${JSON.stringify(invalid)} is refused`);
  }
  assert.equal(parseGripObjLimit('0'), 0);
  assert.equal(parseGripObjLimit('32767'), 32767);
  for (const invalid of ['', ' ', '-1', '32768', '1.5', '1e3', 'abc', 'NaN', 'Infinity']) {
    assert.equal(parseGripObjLimit(invalid), null, `grip limit ${JSON.stringify(invalid)} is refused`);
  }
  assert.equal(parseSnapSpacing('0.5'), 0.5);
  assert.equal(parseSnapSpacing(' 2.5 '), 2.5);
  assert.equal(parseSnapSpacing('.5'), 0.5);
  assert.equal(parseSnapSpacing('2.'), 2);
  assert.equal(parseSnapSpacing('1e-7'), 1e-7);
  assert.equal(parseSnapSpacing('1000000'), 1_000_000);
  for (const invalid of ['', ' ', '0', '-0', '-1', 'abc', 'NaN', 'Infinity', '0x10', '0b1', '1e', '1e+', '1e7', '1000001', '1.2.3']) {
    assert.equal(parseSnapSpacing(invalid), null, `snap spacing ${JSON.stringify(invalid)} is refused`);
  }
});

test('selection settings stage exact text and write only changed numeric keys in order', () => {
  const baseline = baselineOf();
  const draft = draftOf();
  const edited = withConceptPreferencesSnapSpacingText(
    withConceptPreferencesGripObjLimitText(
      withConceptPreferencesGripSizeText(
        withConceptPreferencesApertureSizeText(draft, '12'),
        '8',
      ),
      '0',
    ),
    '2.5',
  );
  assert.notEqual(edited, draft);
  assert.equal(draft.apertureSizeText, '10');
  assert.equal(draft.gripSizeText, '5');
  assert.equal(draft.gripObjLimitText, '100');
  assert.equal(draft.snapSpacingText, '0.5');
  assert.equal(edited.apertureSizeText, '12');
  assert.equal(edited.gripSizeText, '8');
  assert.equal(edited.gripObjLimitText, '0');
  assert.equal(edited.snapSpacingText, '2.5');
  const plan = conceptPreferencesWrites(edited, baseline);
  assert.deepEqual(plan, {
    writes: [
      { field: 'apertureSize', key: 'apertureSize', value: 12 },
      { field: 'gripSize', key: 'gripSize', value: 8 },
      { field: 'gripObjLimit', key: 'gripObjLimit', value: 0 },
      { field: 'snapSpacing', key: 'snapSpacing', value: 2.5 },
    ],
    error: null,
  });
  for (const write of plan.writes) {
    assert.equal(write.field, write.key);
    assert.equal(typeof write.value, 'number');
    assert.ok(Number.isFinite(write.value));
  }
  assert.equal(conceptPreferencesDraftDirty(edited, baseline, TOOLBAR), true);

  const singles = [
    [withConceptPreferencesApertureSizeText, '12', APERTURE_SIZE_SETTING, 12],
    [withConceptPreferencesGripSizeText, '8', GRIP_SIZE_SETTING, 8],
    [withConceptPreferencesGripObjLimitText, '0', GRIP_OBJ_LIMIT_SETTING, 0],
    [withConceptPreferencesSnapSpacingText, '2.5', SNAP_SPACING_SETTING, 2.5],
  ];
  for (const [apply, text, key, value] of singles) {
    assert.deepEqual(conceptPreferencesWrites(apply(draft, text), baseline).writes, [
      { field: key, key, value },
    ]);
  }

  assert.equal(withConceptPreferencesApertureSizeText(draft, '10'), draft);
  assert.equal(withConceptPreferencesGripSizeText(draft, '5'), draft);
  assert.equal(withConceptPreferencesGripObjLimitText(draft, '100'), draft);
  assert.equal(withConceptPreferencesSnapSpacingText(draft, '0.5'), draft);
  assert.equal(conceptPreferencesWrites(withConceptPreferencesApertureSizeText(draft, '10'), baseline).writes.length, 0);
  assert.equal(conceptPreferencesWrites(withConceptPreferencesGripSizeText(draft, '5'), baseline).writes.length, 0);
  assert.equal(conceptPreferencesWrites(withConceptPreferencesGripObjLimitText(draft, '100'), baseline).writes.length, 0);
  assert.equal(conceptPreferencesWrites(withConceptPreferencesSnapSpacingText(draft, '0.5'), baseline).writes.length, 0);

  const ordered = withConceptPreferencesSnapSpacingText(
    withConceptPreferencesAxes(draft, false),
    '3',
  );
  assert.deepEqual(
    conceptPreferencesWrites(ordered, baseline).writes.map(write => write.key),
    ['axes', 'snapSpacing'],
    'the new selection keys follow the existing display helpers',
  );
});

test('invalid selection values report a local error and send no write', () => {
  const baseline = baselineOf();
  const draft = draftOf();
  const cases = [
    [
      withConceptPreferencesApertureSizeText,
      ['', ' ', '0', '51', '1.5', '1e1', 'abc', 'NaN', 'Infinity', '-1'],
      'invalid_aperture_size',
    ],
    [
      withConceptPreferencesGripSizeText,
      ['', ' ', '0', '256', '1.5', '1e2', 'abc', 'NaN', 'Infinity', '-1'],
      'invalid_grip_size',
    ],
    [
      withConceptPreferencesGripObjLimitText,
      ['', ' ', '-1', '32768', '1.5', '1e3', 'abc', 'NaN', 'Infinity'],
      'invalid_grip_obj_limit',
    ],
    [
      withConceptPreferencesSnapSpacingText,
      ['', ' ', '0', '-1', 'abc', 'NaN', 'Infinity', '0x10', '1e', '1e7', '1000001'],
      'invalid_snap_spacing',
    ],
  ];
  for (const [apply, invalids, code] of cases) {
    for (const invalid of invalids) {
      const bad = apply(draft, invalid);
      assert.deepEqual(conceptPreferencesWrites(bad, baseline), {
        writes: [],
        error: code,
      }, `${invalid} is refused with ${code}`);
      assert.equal(conceptPreferencesDraftDirty(bad, baseline, TOOLBAR), true);
    }
  }
  const mixed = withConceptPreferencesSnapSpacingText(
    withConceptPreferencesGrid(draft, false),
    '0',
  );
  assert.deepEqual(conceptPreferencesWrites(mixed, baseline), {
    writes: [],
    error: 'invalid_snap_spacing',
  });
});

test('unreported selection settings stay unavailable and are never edited or written', () => {
  const baseline = conceptPreferencesSettingsFrom({});
  assert.equal(baseline.apertureSize, null);
  assert.equal(baseline.gripSize, null);
  assert.equal(baseline.gripObjLimit, null);
  assert.equal(baseline.snapSpacing, null);
  const draft = conceptPreferencesDraftFrom(baseline, TOOLBAR);
  assert.equal(draft.apertureSizeText, null);
  assert.equal(draft.gripSizeText, null);
  assert.equal(draft.gripObjLimitText, null);
  assert.equal(draft.snapSpacingText, null);
  assert.equal(withConceptPreferencesApertureSizeText(draft, '12'), draft);
  assert.equal(withConceptPreferencesGripSizeText(draft, '8'), draft);
  assert.equal(withConceptPreferencesGripObjLimitText(draft, '0'), draft);
  assert.equal(withConceptPreferencesSnapSpacingText(draft, '2.5'), draft);
  assert.deepEqual(conceptPreferencesWrites(draft, baseline), { writes: [], error: null });
  assert.equal(conceptPreferencesDraftDirty(draft, baseline, TOOLBAR), false);
});

test('selection read-back adopts the four values and Reset Workspace keeps them', () => {
  const draft = draftOf();
  const adopted = withConceptPreferencesSettings(draft, baselineOf({
    apertureSize: 12,
    gripSize: 8,
    gripObjLimit: 0,
    snapSpacing: 2.5,
  }));
  assert.equal(adopted.apertureSizeText, '12');
  assert.equal(adopted.gripSizeText, '8');
  assert.equal(adopted.gripObjLimitText, '0');
  assert.equal(adopted.snapSpacingText, '2.5');
  assert.equal(withConceptPreferencesSettings(draft, baselineOf()), draft);

  const kept = resetConceptWorkspace({
    apertureSizeText: '12',
    gripSizeText: '8',
    gripObjLimitText: '0',
    snapSpacingText: '2.5',
  });
  assert.equal(kept.apertureSizeText, '12');
  assert.equal(kept.gripSizeText, '8');
  assert.equal(kept.gripObjLimitText, '0');
  assert.equal(kept.snapSpacingText, '2.5');
  const cleared = resetConceptWorkspace();
  assert.equal(cleared.apertureSizeText, null);
  assert.equal(cleared.gripSizeText, null);
  assert.equal(cleared.gripObjLimitText, null);
  assert.equal(cleared.snapSpacingText, null);
});

test('selection read-back requires the exact numeric value under the same camelCase key', () => {
  const baseline = baselineOf();
  const edited = withConceptPreferencesSnapSpacingText(
    withConceptPreferencesGripObjLimitText(
      withConceptPreferencesGripSizeText(
        withConceptPreferencesApertureSizeText(draftOf(), '12'),
        '8',
      ),
      '0',
    ),
    '2.5',
  );
  const writes = conceptPreferencesWrites(edited, baseline).writes;
  assert.deepEqual(writes.map(write => write.key), [
    'apertureSize',
    'gripSize',
    'gripObjLimit',
    'snapSpacing',
  ]);
  for (const write of writes) {
    assert.equal(typeof write.value, 'number');
    assert.equal(conceptPreferenceWriteVisible({ [write.key]: write.value }, write), true);
    assert.equal(conceptPreferenceWriteVisible({ [write.key]: write.value + 1 }, write), false);
    assert.equal(conceptPreferenceWriteVisible({ [write.key]: String(write.value) }, write), false);
    assert.equal(conceptPreferenceWriteVisible({ [write.key]: null }, write), false);
    assert.equal(conceptPreferenceWriteVisible({}, write), false);
  }
  assert.equal(
    conceptPreferenceWriteVisible({ snapSpacing: 2.5000001 }, writes[3]),
    false,
    'a re-read snap spacing must match the staged value exactly',
  );
});

test('settle confirms selection writes with waiting, ok, stale and failed outcomes', async () => {
  const baseline = baselineOf();
  const edited = withConceptPreferencesSnapSpacingText(
    withConceptPreferencesGripObjLimitText(
      withConceptPreferencesGripSizeText(
        withConceptPreferencesApertureSizeText(draftOf(), '12'),
        '8',
      ),
      '0',
    ),
    '2.5',
  );
  const writes = conceptPreferencesWrites(edited, baseline).writes;
  const partial = {
    apertureSize: 12,
    gripSize: 8,
    gripObjLimit: 0,
    snapSpacing: 0.5,
  };
  const full = { ...partial, snapSpacing: 2.5 };
  const targets = ['cad_waiting', partial, full];
  let reads = 0;
  const invoke = async command => {
    assert.equal(command, 'cad_settings');
    const next = targets[Math.min(reads, targets.length - 1)];
    reads += 1;
    if (next === 'cad_waiting') throw next;
    return next;
  };
  const settled = await settleConceptPreferencesSettings(invoke, writes, {
    attempts: 4,
    delayMs: 0,
    sleep: async () => {},
  });
  assert.equal(settled.kind, 'ok');
  assert.equal(reads, 3);

  const stale = await settleConceptPreferencesSettings(
    async () => partial,
    writes,
    { attempts: 2, delayMs: 0, sleep: async () => {} },
  );
  assert.equal(stale.kind, 'stale', 'a partially applied selection write is not success');
  assert.deepEqual(stale.settings, partial);

  const failed = await settleConceptPreferencesSettings(
    async () => { throw 'settings.read_failed'; },
    writes,
    { attempts: 2, delayMs: 0, sleep: async () => {} },
  );
  assert.deepEqual(failed, { kind: 'failed', error: 'settings.read_failed' });
});

test('selection write failures keep the draft and Cancel discards it', async () => {
  const baseline = baselineOf();
  const edited = withConceptPreferencesSnapSpacingText(
    withConceptPreferencesGripObjLimitText(
      withConceptPreferencesGripSizeText(
        withConceptPreferencesApertureSizeText(draftOf(), '12'),
        '8',
      ),
      '0',
    ),
    '2.5',
  );
  const writes = conceptPreferencesWrites(edited, baseline).writes;
  const partial = {
    apertureSize: 12,
    gripSize: 8,
    gripObjLimit: 0,
    snapSpacing: 0.5,
  };
  const settled = await settleConceptPreferencesSettings(
    async () => partial,
    writes,
    { attempts: 2, delayMs: 0, sleep: async () => {} },
  );
  assert.equal(settled.kind, 'stale');
  assert.deepEqual(settled.settings, partial);
  assert.equal(edited.apertureSizeText, '12', 'the staged draft stays an immutable value on failure');
  assert.equal(edited.gripSizeText, '8');
  assert.equal(edited.gripObjLimitText, '0');
  assert.equal(edited.snapSpacingText, '2.5');
  assert.equal(baseline.apertureSize, 10, 'the baseline is untouched by staging');
  assert.equal(conceptPreferencesDraftFrom(baseline, TOOLBAR).apertureSizeText, '10', 'a fresh draft reads the committed value');
});

test('Preferences > Drawing renders the selection, grips and snap group with real numeric controls', async () => {
  const page = await readModule('domains/concept/ConceptPreferencesDrawingPage.tsx');
  const grid = await readModule('domains/concept/DrawingPreferencesGrid.tsx');
  const helpersView = await readModule('domains/concept/DrawingPreferencesHelpers.tsx');
  const selection = await readModule('domains/concept/DrawingPreferencesSelection.tsx');
  const pointer = await readModule('domains/concept/DrawingPreferencesPointer.tsx');
  const dialog = await readModule('domains/concept/ConceptPreferencesDialog.tsx');
  const hook = await readModule('domains/concept/useConceptPreferencesDialog.ts');
  const pageContent = await readModule('domains/concept/ConceptPreferencesPageContent.tsx');
  const chrome = await readModule('domains/concept/ConceptPreferencesChrome.tsx');
  const defaults = await readModule('domains/concept/preferences-draft-defaults.ts');
  const draft = await readModule('domains/concept/preferences-draft.ts');
  const transitions = await readModule('domains/concept/preferences-draft-transitions.ts');
  const settingsSource = await readModule('domains/concept/preferences-settings.ts');
  const draftSettings = await readModule('domains/concept/preferences-draft-settings.ts');
  const draftSource = [draft, draftSettings, defaults].join('\n');

  const rows = [
    {
      id: 'concept-preferences-aperture-size',
      field: 'apertureSize',
      available: 'apertureAvailable',
      title: 'apertureTitle',
      handler: 'onApertureSizeText',
      helper: 'ApertureSize',
      min: 'APERTURE_SIZE_MIN',
      max: 'APERTURE_SIZE_MAX',
      constant: 'APERTURE_SIZE_SETTING',
      key: 'apertureSize',
      label: 'options.field.apertureSize',
      help: 'options.help.apertureSize',
      unit: 'options.unit.pixel',
    },
    {
      id: 'concept-preferences-grip-size',
      field: 'gripSize',
      available: 'gripSizeAvailable',
      title: 'gripSizeTitle',
      handler: 'onGripSizeText',
      helper: 'GripSize',
      min: 'GRIP_SIZE_MIN',
      max: 'GRIP_SIZE_MAX',
      constant: 'GRIP_SIZE_SETTING',
      key: 'gripSize',
      label: 'options.field.gripSize',
      help: 'options.help.gripSize',
      unit: 'options.unit.pixel',
    },
    {
      id: 'concept-preferences-grip-obj-limit',
      field: 'gripObjLimit',
      available: 'gripObjLimitAvailable',
      title: 'gripObjLimitTitle',
      handler: 'onGripObjLimitText',
      helper: 'GripObjLimit',
      min: 'GRIP_OBJ_LIMIT_MIN',
      max: 'GRIP_OBJ_LIMIT_MAX',
      constant: 'GRIP_OBJ_LIMIT_SETTING',
      key: 'gripObjLimit',
      label: 'options.field.gripObjLimit',
      help: 'options.help.gripObjLimit',
      unit: 'options.unit.objects',
    },
    {
      id: 'concept-preferences-snap-spacing',
      field: 'snapSpacing',
      available: 'snapSpacingAvailable',
      title: 'snapSpacingTitle',
      handler: 'onSnapSpacingText',
      helper: 'SnapSpacing',
      min: 'SNAP_SPACING_MIN',
      max: 'SNAP_SPACING_MAX',
      constant: 'SNAP_SPACING_SETTING',
      key: 'snapSpacing',
      label: 'options.field.snapSpacing',
      help: 'options.help.snapSpacing',
      unit: 'options.unit.drawing_units',
    },
  ];

  assert.match(selection, /export function DrawingPreferencesSelection\(/);
  assert.match(selection, /concept\.preferences\.drawing\.selection_grips_snap/);
  for (const row of rows) {
    assert.match(selection, new RegExp(`id="${row.id}"`));
    assert.match(selection, new RegExp(`htmlFor="${row.id}"`));
    assert.match(selection, new RegExp(`const ${row.available} = settingsReady && draft\\.${row.field}Text !== null;`));
    assert.match(selection, new RegExp(`const ${row.title} = ${row.available} \\? t\\('${row.help.replace(/\./g, '\\.')}'\\) : unavailable\\(t\\);`));
    assert.match(selection, new RegExp(`aria-label=\\{t\\('${row.label.replace(/\./g, '\\.')}'\\)\\}`));
    assert.match(selection, new RegExp(`min=\\{${row.min}\\}`));
    assert.match(selection, new RegExp(`max=\\{${row.max}\\}`));
    assert.match(selection, new RegExp(`value=\\{draft\\.${row.field}Text \\?\\? ''\\}`));
    assert.match(selection, new RegExp(`disabled=\\{!${row.available} \\|\\| busy\\}`));
    assert.match(selection, new RegExp(`title=\\{${row.title}\\}`));
    assert.match(selection, new RegExp(`onChange=\\{event => ${row.handler}\\(event\\.target\\.value\\)\\}`));
    assert.match(selection, new RegExp(`${row.label.replace(/\./g, '\\.')}`));
    assert.match(selection, new RegExp(`${row.help.replace(/\./g, '\\.')}`));
    assert.match(selection, new RegExp(`${row.unit.replace(/\./g, '\\.')}`));
    assert.match(pageContent, new RegExp(`${row.handler}=\\{controls\\.${row.handler}\\}`));
    assert.match(
      hook,
      new RegExp(`${row.handler}: value => setDraft\\(current => withConceptPreferences${row.helper}Text\\(current, value\\)\\)`),
    );
    assert.match(hook, new RegExp(`withConceptPreferences${row.helper}Text,`));
    assert.match(hook, new RegExp(`EMPTY_SETTINGS[\\s\\S]*?${row.field}: null,`));
    assert.match(defaults, new RegExp(`export const ${row.constant} = '${row.key}';`));
    assert.match(draftSettings, new RegExp(`snapshot\\?\\.\\[${row.constant}\\]`));
    assert.match(defaults, new RegExp(`export function parse${row.helper}\\(`));
    assert.match(draft, new RegExp(`export function withConceptPreferences${row.helper}Text\\(`));
    assert.match(draft, new RegExp(`${row.field}Text: keep\\.${row.field}Text \\?\\? null,`));
    assert.match(transitions, new RegExp(`parse${row.helper}\\(draft\\.${row.field}Text\\)`));
    assert.match(transitions, new RegExp(`field: ${row.constant}`));
    assert.match(transitions, new RegExp(`key: ${row.constant}`));
    assert.match(settingsSource, new RegExp(`case ${row.constant}:`));
    assert.match(settingsSource, new RegExp(`mapped\\.${row.field} === write\\.value`));
  }
  assert.match(selection, /min=\{SNAP_SPACING_MIN\}[\s\S]{0,80}max=\{SNAP_SPACING_MAX\}[\s\S]{0,80}step="any"/);

  // The selection group sits after Display helpers and before the disabled rows.
  const mountStart = page.indexOf('<DrawingPreferencesSelection');
  const groupEnd = page.indexOf('concept.preferences.drawing.click_style');
  assert.ok(mountStart > page.indexOf('<DrawingPreferencesHelpers'));
  assert.ok(groupEnd > mountStart);
  const groupStart = selection.indexOf('concept.preferences.drawing.selection_grips_snap');
  assert.ok(groupStart > 0, 'the selection group title lives in the display view');
  const group = selection.slice(groupStart);
  assert.doesNotMatch(group, /readOnly/, 'the selection controls are editable when available');
  assert.match(group, /concept-preferences__row/);
  assert.match(group, /concept-preferences__input/);
  assert.match(group, /concept-preferences__unit/);
  for (const source of [page, grid, helpersView, selection, pointer]) {
    assert.doesNotMatch(source, /invoke\(|writeSetting|localStorage|sessionStorage|useState|useEffect|useRef/);
    assert.doesNotMatch(source, /cad_command|cad_status|submitCommand/);
  }

  // Existing drawing aids, display helpers and disabled official rows stay rendered.
  const drawingSource = [grid, helpersView, selection, pointer, page].join('\n');
  for (const id of [
    'concept-preferences-show-grid',
    'concept-preferences-crosshair-size',
    'concept-preferences-pickbox-size',
    'concept-preferences-axes',
    'concept-preferences-selection-highlight',
    'concept-preferences-snap-hints',
    'concept-preferences-snap-enabled',
    'concept-preferences-hover-preview',
    'concept-preferences-click-drag',
    'concept-preferences-lasso-cw',
    'concept-preferences-crosshairs',
    'concept-preferences-disable-prepick',
    'concept-preferences-rotation-grips',
  ]) {
    assert.match(drawingSource, new RegExp(`id="${id}"`));
  }
  assert.match(page, /title=\{unavailable\(t\)\}/);

  assert.match(pageContent, /import \{ ConceptPreferencesDrawingPage \} from '\.\/ConceptPreferencesDrawingPage\.tsx';/);
  assert.match(pageContent, /<ConceptPreferencesDrawingPage/);
  assert.match(hook, /writeSetting\(invoke, write\.key, write\.value\)/);
  assert.match(hook, /settleConceptPreferencesSettings\(invoke, planned\.writes\)/);
  assert.match(dialog, /onCancel=\{closeConceptPreferencesDialog\}/);
  assert.match(chrome, /onClick=\{onCancel\}/);
  assert.match(hook, /event\.key !== 'Escape'/);
  assert.match(dialog, /if \(event\.target === event\.currentTarget && !busy\) closeConceptPreferencesDialog\(\);/);
  assert.doesNotMatch(dialog, /invoke\(\s*['"]cad_(settings|set_setting)['"]|localStorage|sessionStorage/);
  assert.doesNotMatch(hook, /invoke\(\s*['"]cad_(settings|set_setting)['"]|localStorage|sessionStorage/);
  const confirm = hook.slice(hook.indexOf('async function confirm'), hook.indexOf('function resetWorkspace'));
  assert.match(confirm, /if \(result\.kind !== 'accepted'\)[\s\S]*?return;/);
  assert.match(confirm, /if \(settled\.kind !== 'ok'\)[\s\S]*?return;/);
  for (const key of [
    'invalid_aperture_size',
    'invalid_grip_size',
    'invalid_grip_obj_limit',
    'invalid_snap_spacing',
  ]) {
    assert.match(confirm, new RegExp(`${key}: 'concept\\.preferences\\.error\\.${key}'`));
  }
  assert.doesNotMatch(draftSource, /invoke\(|localStorage|sessionStorage/);
  assert.doesNotMatch(transitions, /invoke\(|writeSetting|readSettings|localStorage|sessionStorage|useState|useEffect|useRef/);
  assert.doesNotMatch(settingsSource, /localStorage|sessionStorage/);
  assert.ok(page.split('\n').length < 1000, 'the Drawing page stays under the code-file ceiling');
  for (const [name, source] of [
    ['DrawingPreferencesGrid.tsx', grid],
    ['DrawingPreferencesHelpers.tsx', helpersView],
    ['DrawingPreferencesSelection.tsx', selection],
    ['DrawingPreferencesPointer.tsx', pointer],
  ]) {
    assert.ok(source.split('\n').length < 1000, `${name} stays under the code-file ceiling`);
  }
  assert.ok(draft.split('\n').length < 1000, 'the draft stays under the code-file ceiling');
  assert.ok(transitions.split('\n').length < 1000, 'the transitions stay under the code-file ceiling');
});
