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
import { TOOLBAR, baselineOf, draftOf, snapshot } from "./grips-snap.ts";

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
