// Split out of `concept-preferences-drawing.test.ts` (piece 3) to keep both files within the 500-line gate.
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

import { BANNED, TOOLBAR, baselineOf, draftOf, snapshot } from "./settings-seed.ts";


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
