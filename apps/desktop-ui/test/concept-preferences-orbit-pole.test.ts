// Preferences > Drawing: the real root `orbitPoleMode` choice.
//
// `orbitPoleMode` is one closed token (`clamp`, `free`, `roll`) shared by the
// `cad_settings` snapshot field and the `cad_set_setting` write key. The token
// list comes from the Options table (`ORBIT_POLE_MODES`) and the choice copy
// reuses the existing `options.orbitPoleMode.*` catalog keys. The snapshot
// mapping stays strict: a missing or unknown value is unavailable (`null`),
// never a guessed `clamp` (the host reports its default itself). The Pointer &
// Navigation group stages the select in the window draft; OK writes only a
// changed token and confirms it through the fresh read-back, while Cancel
// discards the draft and Reset Workspace keeps the staged token. The pure
// helpers are exercised directly and the React wiring is source-checked
// because these suites run plain Node without a DOM.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import {
  ORBIT_POLE_MODE_CHOICES,
  ORBIT_POLE_MODE_SETTING,
  conceptPreferencesDraftDirty,
  conceptPreferencesDraftFrom,
  conceptPreferencesSettingsFrom,
  conceptPreferencesWrites,
  isOrbitPoleMode,
  resetConceptWorkspace,
  withConceptPreferencesOrbitPoleMode,
  withConceptPreferencesSettings,
} from '../src/domains/concept/preferences-draft.ts';
import {
  conceptPreferenceWriteVisible,
  settleConceptPreferencesSettings,
} from '../src/domains/concept/preferences-settings.ts';
import { OPTIONS_FIELDS } from '../src/options/options-tables.ts';
import { ORBIT_POLE_MODES, writeSetting } from '../src/options/options.ts';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');
const TOOLBAR = Object.freeze({ hidden: [], largeIcons: false, tooltips: true });
const BANNED = /SketchUp|Trimble|2026|2027|未建模|尚未实现|pending|not implemented|\bADR\b|\bcontract\b|\bstub\b|参考实现/i;

/** Drop block and line comments so wording scans ignore explanatory text. */
function withoutComments(source) {
  return source
    .replace(/\/\*[\s\S]*?\*\//g, '')
    .replace(/(^|[^:])\/\/[^\n]*/g, '$1');
}

test('the three pole-mode tokens stay closed and the snapshot read is strict', () => {
  assert.equal(ORBIT_POLE_MODE_SETTING, 'orbitPoleMode');
  assert.deepEqual(ORBIT_POLE_MODE_CHOICES, ['clamp', 'free', 'roll']);
  assert.deepEqual(ORBIT_POLE_MODE_CHOICES, [...ORBIT_POLE_MODES]);
  for (const token of ORBIT_POLE_MODE_CHOICES) {
    assert.equal(isOrbitPoleMode(token), true);
    assert.ok(ORBIT_POLE_MODES.includes(token), `${token} comes from the Options token list`);
    const settings = conceptPreferencesSettingsFrom({ orbitPoleMode: token });
    assert.equal(settings.orbitPoleMode, token);
    assert.equal(typeof settings.orbitPoleMode, 'string');
  }
  for (const invalid of [
    'Clamp', 'FREE', 'Free', 'clamp ', ' clamp', 'free ', 'roll\n', '',
    'auto', '0', 0, 1, true, false, null, undefined, {}, [], ['free'],
  ]) {
    assert.equal(isOrbitPoleMode(invalid), false, `${String(invalid)} is not a pole-mode token`);
    assert.equal(
      conceptPreferencesSettingsFrom({ orbitPoleMode: invalid }).orbitPoleMode,
      null,
      `${String(invalid)} is unavailable rather than a guessed default`,
    );
  }
  assert.equal(
    conceptPreferencesSettingsFrom({}).orbitPoleMode,
    null,
    'an older host that omits the key stays unavailable, never clamp',
  );
  assert.equal(conceptPreferencesSettingsFrom(null).orbitPoleMode, null);
  assert.equal(conceptPreferencesSettingsFrom(undefined).orbitPoleMode, null);
  assert.equal(
    conceptPreferencesSettingsFrom({ orbit_pole_mode: 'free' }).orbitPoleMode,
    null,
    'no other field is treated as the root orbitPoleMode',
  );
  assert.equal(
    conceptPreferencesSettingsFrom({ uiConfig: { orbitPoleMode: 'free' } }).orbitPoleMode,
    null,
    'only the root cad_settings field is read',
  );
  const rows = OPTIONS_FIELDS.filter(field => field.key === 'orbitPoleMode');
  assert.equal(rows.length, 1, 'the Options table keeps its one orbit pole row');
  assert.equal(rows[0].wire, 'orbitPoleMode');
  assert.equal(rows[0].kind, 'select');
  assert.deepEqual(rows[0].choices, [...ORBIT_POLE_MODES]);
  assert.equal(rows[0].choiceKeyPrefix, 'options.orbitPoleMode');
  assert.equal(rows[0].labelKey, 'options.field.orbitPoleMode');
  assert.equal(rows[0].helpKey, 'options.help.orbitPoleMode');
});

test('the draft seeds the real token and writes only a changed value', () => {
  const baseline = conceptPreferencesSettingsFrom({ orbitPoleMode: 'clamp' });
  const draft = conceptPreferencesDraftFrom(baseline, TOOLBAR);
  assert.equal(draft.orbitPoleMode, 'clamp');
  assert.deepEqual(conceptPreferencesWrites(draft, baseline), { writes: [], error: null });
  assert.equal(conceptPreferencesDraftDirty(draft, baseline, TOOLBAR), false);

  const edited = withConceptPreferencesOrbitPoleMode(draft, 'free');
  assert.notEqual(edited, draft);
  assert.equal(edited.orbitPoleMode, 'free');
  assert.equal(draft.orbitPoleMode, 'clamp', 'staging never mutates the previous draft');
  assert.deepEqual(conceptPreferencesWrites(edited, baseline), {
    writes: [{ field: 'orbitPoleMode', key: 'orbitPoleMode', value: 'free' }],
    error: null,
  });
  assert.equal(conceptPreferencesDraftDirty(edited, baseline, TOOLBAR), true);

  const roll = withConceptPreferencesOrbitPoleMode(edited, 'roll');
  assert.equal(roll.orbitPoleMode, 'roll');
  assert.deepEqual(conceptPreferencesWrites(roll, baseline).writes, [
    { field: 'orbitPoleMode', key: 'orbitPoleMode', value: 'roll' },
  ]);

  const write = conceptPreferencesWrites(roll, baseline).writes[0];
  assert.equal(typeof write.value, 'string');
  assert.ok(ORBIT_POLE_MODES.includes(write.value));

  assert.equal(withConceptPreferencesOrbitPoleMode(draft, 'clamp'), draft, 'an identical token keeps the draft');
  assert.equal(withConceptPreferencesOrbitPoleMode(edited, 'free'), edited);
  for (const invalid of ['Free', 'auto', '', ' free', 'free ', 0, true, null]) {
    assert.equal(
      withConceptPreferencesOrbitPoleMode(draft, invalid),
      draft,
      `${String(invalid)} is not staged`,
    );
  }

  const missing = conceptPreferencesSettingsFrom({});
  const unavailable = conceptPreferencesDraftFrom(missing, TOOLBAR);
  assert.equal(unavailable.orbitPoleMode, null);
  assert.equal(withConceptPreferencesOrbitPoleMode(unavailable, 'free'), unavailable);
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
  assert.equal(adopted.orbitPoleMode, 'clamp');
  assert.equal(adopted.orbitPoleMode, draft.orbitPoleMode);
  assert.equal(withConceptPreferencesSettings(draft, baseline), draft);
  assert.equal(withConceptPreferencesSettings(draft, missing).orbitPoleMode, null);
});

test('Reset Workspace keeps the staged pole mode and a fresh Reset clears it', () => {
  assert.equal(resetConceptWorkspace({ orbitPoleMode: 'roll' }).orbitPoleMode, 'roll');
  assert.equal(resetConceptWorkspace({ orbitPoleMode: 'free' }).orbitPoleMode, 'free');
  assert.equal(resetConceptWorkspace({}).orbitPoleMode, null);
  assert.equal(resetConceptWorkspace().orbitPoleMode, null);
});

test('the write reaches cad_set_setting once with the token and confirms on exact read-back', async () => {
  const baseline = conceptPreferencesSettingsFrom({ orbitPoleMode: 'clamp' });
  const draft = conceptPreferencesDraftFrom(baseline, TOOLBAR);
  const edited = withConceptPreferencesOrbitPoleMode(draft, 'free');
  const plan = conceptPreferencesWrites(edited, baseline);
  assert.equal(plan.error, null);
  assert.equal(plan.writes.length, 1);
  const [write] = plan.writes;
  assert.equal(write.field, 'orbitPoleMode');
  assert.equal(write.key, 'orbitPoleMode');
  assert.equal(write.value, 'free');
  assert.equal(typeof write.value, 'string');

  const calls = [];
  const result = await writeSetting(async (command, args) => {
    calls.push({ command, args });
    return { accepted: true };
  }, write.key, write.value);
  assert.deepEqual(result, { kind: 'accepted' });
  assert.deepEqual(calls, [
    { command: 'cad_set_setting', args: { key: 'orbitPoleMode', value: 'free' } },
  ]);

  assert.equal(conceptPreferenceWriteVisible({ orbitPoleMode: 'free' }, write), true);
  assert.equal(conceptPreferenceWriteVisible({ orbitPoleMode: 'free ' }, write), false);
  assert.equal(conceptPreferenceWriteVisible({ orbitPoleMode: 'Free' }, write), false);
  assert.equal(conceptPreferenceWriteVisible({ orbitPoleMode: 'clamp' }, write), false);
  assert.equal(conceptPreferenceWriteVisible({ orbitPoleMode: 'roll' }, write), false);
  assert.equal(conceptPreferenceWriteVisible({}, write), false);
  assert.equal(conceptPreferenceWriteVisible({ orbitPoleMode: 7 }, write), false);
  assert.equal(conceptPreferenceWriteVisible({ orbitPoleMode: true }, write), false);
  assert.equal(conceptPreferenceWriteVisible({ orbitPoleMode: null }, write), false);
  assert.equal(conceptPreferenceWriteVisible({ orbit_pole_mode: 'free' }, write), false);
  assert.equal(conceptPreferenceWriteVisible({ uiConfig: { orbitPoleMode: 'free' } }, write), false);
  assert.equal(conceptPreferenceWriteVisible(null, write), false);
});

test('settle waits through the real read, then reports ok, stale or failed without guessing', async () => {
  const baseline = conceptPreferencesSettingsFrom({ orbitPoleMode: 'clamp' });
  const writes = conceptPreferencesWrites(
    withConceptPreferencesOrbitPoleMode(conceptPreferencesDraftFrom(baseline, TOOLBAR), 'free'),
    baseline,
  ).writes;

  let reads = 0;
  const invoke = async command => {
    assert.equal(command, 'cad_settings');
    reads += 1;
    if (reads === 1) throw 'cad_waiting';
    return { orbitPoleMode: reads === 2 ? 'clamp' : 'free' };
  };
  const settled = await settleConceptPreferencesSettings(invoke, writes, {
    attempts: 4,
    delayMs: 0,
    sleep: async () => {},
  });
  assert.equal(settled.kind, 'ok');
  assert.equal(reads, 3);
  assert.equal(settled.settings.orbitPoleMode, 'free');

  const stale = await settleConceptPreferencesSettings(
    async () => ({ orbitPoleMode: 'clamp' }),
    writes,
    { attempts: 2, delayMs: 0, sleep: async () => {} },
  );
  assert.equal(stale.kind, 'stale');
  assert.equal(stale.settings.orbitPoleMode, 'clamp');

  const missing = await settleConceptPreferencesSettings(
    async () => ({}),
    writes,
    { attempts: 2, delayMs: 0, sleep: async () => {} },
  );
  assert.equal(missing.kind, 'stale');
  assert.equal(missing.settings.orbitPoleMode, undefined);

  const malformed = await settleConceptPreferencesSettings(
    async () => ({ orbitPoleMode: 'FREE' }),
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
  const baseline = conceptPreferencesSettingsFrom({ orbitPoleMode: 'clamp' });
  const staged = withConceptPreferencesOrbitPoleMode(
    conceptPreferencesDraftFrom(baseline, TOOLBAR),
    'roll',
  );
  assert.equal(staged.orbitPoleMode, 'roll');
  assert.deepEqual(conceptPreferencesWrites(staged, baseline).writes, [
    { field: 'orbitPoleMode', key: 'orbitPoleMode', value: 'roll' },
  ]);
  const reopened = conceptPreferencesDraftFrom(baseline, TOOLBAR);
  assert.equal(reopened.orbitPoleMode, 'clamp', 'a fresh draft reads the unchanged baseline');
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

test('the Drawing Pointer group renders the real select from the Options tokens', async () => {
  const pointerView = await readModule('domains/concept/DrawingPreferencesPointer.tsx');
  const drawingPage = await readModule('domains/concept/ConceptPreferencesDrawingPage.tsx');
  const pageContent = await readModule('domains/concept/ConceptPreferencesPageContent.tsx');
  const hook = await readModule('domains/concept/useConceptPreferencesDialog.ts');
  const defaults = await readModule('domains/concept/preferences-draft-defaults.ts');
  const pointerSource = await readModule('domains/concept/preferences-draft-pointer.ts');
  const transitions = await readModule('domains/concept/preferences-draft-transitions.ts');
  const settingsSource = await readModule('domains/concept/preferences-settings.ts');
  const css = await readModule('domains/concept/concept-preferences.css');

  // The select imports the real token list from the draft vocabulary (which
  // filters the Options table's `ORBIT_POLE_MODES`) and reuses the Options keys.
  assert.match(pointerView, /ORBIT_POLE_MODE_CHOICES,/);
  assert.match(pointerView, /from '\.\/preferences-draft-defaults\.ts';/);
  assert.match(pointerView, /<select/);
  assert.match(pointerView, /id="concept-preferences-orbit-pole-mode"/);
  assert.match(pointerView, /htmlFor="concept-preferences-orbit-pole-mode"/);
  assert.match(pointerView, /const orbitPoleModeAvailable = settingsReady && draft\.orbitPoleMode !== null;/);
  assert.match(
    pointerView,
    /const orbitPoleModeTitle = orbitPoleModeAvailable\s*\? t\('options\.help\.orbitPoleMode'\)\s*: unavailable\(t\);/,
  );
  assert.match(pointerView, /aria-label=\{t\('options\.field\.orbitPoleMode'\)\}/);
  assert.match(pointerView, /\{t\('options\.field\.orbitPoleMode'\)\}/);
  assert.match(pointerView, /value=\{draft\.orbitPoleMode \?\? ''\}/);
  assert.match(pointerView, /disabled=\{!orbitPoleModeAvailable \|\| busy\}/);
  assert.match(pointerView, /title=\{orbitPoleModeTitle\}/);
  assert.match(pointerView, /onChange=\{event => onOrbitPoleMode\(event\.target\.value\)\}/);
  assert.match(pointerView, /draft\.orbitPoleMode === null && \(/);
  assert.match(pointerView, /<option value="" disabled>\{t\('concept\.preferences\.unavailable'\)\}<\/option>/);
  assert.match(pointerView, /ORBIT_POLE_MODE_CHOICES\.map\(choice =>/);
  assert.match(pointerView, /<option key=\{choice\} value=\{choice\}>\{t\(`options\.orbitPoleMode\.\$\{choice\}`\)\}<\/option>/);
  assert.match(pointerView, /readonly onOrbitPoleMode: \(value: string\) => void;/);
  assert.match(pointerView, /concept-preferences__select/);

  // The select sits after the orbit-sensitivity row and before the deadzones.
  const orbitAt = pointerView.indexOf('id="concept-preferences-orbit-sensitivity"');
  const poleAt = pointerView.indexOf('id="concept-preferences-orbit-pole-mode"');
  const panAt = pointerView.indexOf('id="concept-preferences-pinch-pan-deadzone"');
  assert.ok(orbitAt > 0 && poleAt > orbitAt && panAt > poleAt, 'the select keeps its group position');

  // The page, page content and hook forward the same callback.
  assert.match(drawingPage, /readonly onOrbitPoleMode: \(value: string\) => void;/);
  assert.match(drawingPage, /onOrbitPoleMode=\{onOrbitPoleMode\}/);
  assert.match(pageContent, /readonly onOrbitPoleMode: \(value: string\) => void;/);
  assert.match(pageContent, /onOrbitPoleMode=\{controls\.onOrbitPoleMode\}/);
  assert.match(hook, /withConceptPreferencesOrbitPoleMode,/);
  assert.match(hook, /onOrbitPoleMode: value => setDraft\(current => withConceptPreferencesOrbitPoleMode\(current, value\)\)/);
  assert.match(hook, /EMPTY_SETTINGS[\s\S]*?orbitPoleMode: null,/);

  // The vocabulary helpers and write plan use the real camelCase key/string.
  assert.match(defaults, /export const ORBIT_POLE_MODE_SETTING = 'orbitPoleMode';/);
  assert.match(defaults, /import \{ ORBIT_POLE_MODES \} from '\.\.\/\.\.\/options\/orbit-fields\.ts';/);
  assert.match(defaults, /export type ConceptOrbitPoleMode = 'clamp' \| 'free' \| 'roll';/);
  assert.match(defaults, /export function isOrbitPoleMode\(/);
  assert.match(defaults, /ORBIT_POLE_MODES\.includes\(value\)/);
  assert.match(defaults, /ORBIT_POLE_MODES\.filter\(isOrbitPoleMode\)/);
  assert.match(defaults, /readonly orbitPoleMode: ConceptOrbitPoleMode \| null;/);
  assert.match(pointerSource, /snapshot\?\.\[ORBIT_POLE_MODE_SETTING\]/);
  assert.match(pointerSource, /isOrbitPoleMode\(orbitPole\) \? orbitPole : null/);
  assert.match(pointerSource, /export function withConceptPreferencesOrbitPoleMode\(/);
  assert.match(pointerSource, /orbitPoleMode: settings\.orbitPoleMode \?\? null,/);
  assert.match(pointerSource, /orbitPoleMode: keep\.orbitPoleMode \?\? null,/);
  assert.match(pointerSource, /&& draft\.orbitPoleMode === fields\.orbitPoleMode/);
  assert.match(transitions, /ORBIT_POLE_MODE_SETTING/);
  assert.match(
    transitions,
    /if \(\s*baseline\.orbitPoleMode !== null\s*&& draft\.orbitPoleMode !== null\s*&& draft\.orbitPoleMode !== baseline\.orbitPoleMode\s*\) \{\s*writes\.push\(\{\s*field: ORBIT_POLE_MODE_SETTING,\s*key: ORBIT_POLE_MODE_SETTING,\s*value: draft\.orbitPoleMode,\s*\}\);\s*\}/,
  );
  assert.doesNotMatch(transitions, /key:\s*draft\.orbitPoleMode/);
  assert.match(settingsSource, /case ORBIT_POLE_MODE_SETTING:/);
  assert.match(settingsSource, /typeof value === 'string' && value === write\.value/);
  assert.doesNotMatch(settingsSource, /write\.key === ORBIT_POLE_MODE_SETTING/);
  assert.match(css, /\.concept-preferences__select \{/);

  // Existing Drawing settings and controls stay wired; nothing was removed.
  const existingDrawing = [
    await readModule('domains/concept/DrawingPreferencesGrid.tsx'),
    await readModule('domains/concept/DrawingPreferencesHelpers.tsx'),
    await readModule('domains/concept/DrawingPreferencesSelection.tsx'),
    pointerView,
    drawingPage,
  ].join('\n');
  for (const id of [
    'concept-preferences-show-grid',
    'concept-preferences-crosshair-size',
    'concept-preferences-pickbox-size',
    'concept-preferences-axes',
    'concept-preferences-selection-highlight',
    'concept-preferences-snap-hints',
    'concept-preferences-snap-enabled',
    'concept-preferences-hover-preview',
    'concept-preferences-aperture-size',
    'concept-preferences-grip-size',
    'concept-preferences-grip-obj-limit',
    'concept-preferences-snap-spacing',
    'concept-preferences-left-drag-pans',
    'concept-preferences-orbit-sensitivity',
    'concept-preferences-pinch-pan-deadzone',
    'concept-preferences-pinch-zoom-deadzone',
    'concept-preferences-pinch-switch-channel',
    'concept-preferences-click-drag',
    'concept-preferences-lasso-cw',
  ]) {
    assert.match(existingDrawing, new RegExp(`id="${id}"`));
  }
  for (const constant of [
    'GRID_SETTING',
    'CROSSHAIR_SIZE_SETTING',
    'PICKBOX_SIZE_SETTING',
    'LEFT_DRAG_PANS_SETTING',
    'ORBIT_SENSITIVITY_SETTING',
    'PINCH_PAN_DEADZONE_SETTING',
    'PINCH_ZOOM_DEADZONE_SETTING',
    'PINCH_SWITCH_CHANNEL_SETTING',
  ]) {
    assert.match(defaults, new RegExp(`export const ${constant} = '`));
  }
  assert.ok(
    OPTIONS_FIELDS.some(field => field.id === 'orbitSensitivity')
      && OPTIONS_FIELDS.some(field => field.id === 'orbitPoleMode'),
    'the Options table keeps the orbit rows',
  );

  // No new IPC, command, storage or browser side channel in the new helpers;
  // the hook keeps the one existing settings write/settle path.
  for (const [name, source] of [
    ['DrawingPreferencesPointer.tsx', pointerView],
    ['ConceptPreferencesDrawingPage.tsx', drawingPage],
    ['preferences-draft-defaults.ts', defaults],
    ['preferences-draft-pointer.ts', pointerSource],
    ['preferences-draft-transitions.ts', transitions],
  ]) {
    const code = withoutComments(source);
    assert.doesNotMatch(code, /invoke\(|writeSetting|readSettings|localStorage|sessionStorage|indexedDB|fetch\(/, `no side channel in ${name}`);
    assert.doesNotMatch(code, /cad_command|cad_status|submitCommand/, `no command in ${name}`);
  }
  assert.doesNotMatch(withoutComments(pageContent), /localStorage|sessionStorage|indexedDB/);
  assert.doesNotMatch(hook, /invoke\(\s*['"]cad_(?!settings|set_setting)/, 'no new IPC command');

  for (const source of [pointerView, drawingPage, pointerSource, defaults, transitions, settingsSource, pageContent, hook]) {
    assert.ok(source.split('\n').length < 1000, 'code files stay under the ceiling');
  }
  const draftText = await readModule('domains/concept/preferences-draft.ts');
  assert.ok(draftText.split('\n').length < 700, 'the draft stays below its split target');
});

test('the pole-mode copy reuses the existing Options keys and adds no new catalog key', () => {
  const keys = [
    'options.field.orbitPoleMode',
    'options.help.orbitPoleMode',
    ...ORBIT_POLE_MODE_CHOICES.map(choice => `options.orbitPoleMode.${choice}`),
  ];
  for (const key of keys) {
    assert.ok(zh[key] && zh[key].trim().length > 0, `zh-CN ${key} exists`);
    assert.ok(en[key] && en[key].trim().length > 0, `en ${key} exists`);
    assert.doesNotMatch(zh[key], BANNED, `zh-CN ${key} has no forbidden wording`);
    assert.doesNotMatch(en[key], BANNED, `en ${key} has no forbidden wording`);
  }
  // The Preferences window adds no orbit-pole catalog key of its own; it only
  // reuses the Options keys above (and the existing unavailable key).
  for (const [name, catalog] of [['zh-CN', zh], ['en', en]]) {
    for (const key of Object.keys(catalog)) {
      if (key.startsWith('concept.preferences.') && /orbitPole/i.test(key)) {
        assert.fail(`${name} adds a new Preferences key ${key}`);
      }
    }
  }
  assert.ok(zh['concept.preferences.unavailable']);
  assert.ok(en['concept.preferences.unavailable']);
});

test('the new modules contain no brand or development wording', async () => {
  for (const file of [
    'domains/concept/preferences-draft-defaults.ts',
    'domains/concept/preferences-draft-pointer.ts',
    'domains/concept/preferences-draft-settings.ts',
    'domains/concept/preferences-draft-transitions.ts',
    'domains/concept/preferences-draft.ts',
    'domains/concept/preferences-settings.ts',
    'domains/concept/DrawingPreferencesPointer.tsx',
    'domains/concept/ConceptPreferencesDrawingPage.tsx',
    'domains/concept/ConceptPreferencesPageContent.tsx',
    'domains/concept/useConceptPreferencesDialog.ts',
  ]) {
    const source = withoutComments(await readModule(file));
    assert.doesNotMatch(source, BANNED, `${file} carries no brand or development wording`);
  }
});
