// Preferences > Drawing pointer and navigation settings.
//
// The pure half exercises the five real root settings (`leftDragPans`,
// `orbitSensitivityPercent`, `pinchPanDeadzonePx`, `pinchZoomDeadzonePx` and
// `pinchSwitchChannel`): strict snapshot reading and range checks, exact-text
// staging, changed-key-only writes, read-back confirmation and the
// settle/failure transitions. The React half is source-checked because these
// suites run plain Node without a DOM.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import {
  LEFT_DRAG_PANS_SETTING,
  ORBIT_SENSITIVITY_MAX,
  ORBIT_SENSITIVITY_MIN,
  ORBIT_SENSITIVITY_SETTING,
  PINCH_PAN_DEADZONE_MAX,
  PINCH_PAN_DEADZONE_MIN,
  PINCH_PAN_DEADZONE_SETTING,
  PINCH_SWITCH_CHANNEL_SETTING,
  PINCH_ZOOM_DEADZONE_MAX,
  PINCH_ZOOM_DEADZONE_MIN,
  PINCH_ZOOM_DEADZONE_SETTING,
  conceptPreferencesDraftDirty,
  conceptPreferencesDraftFrom,
  conceptPreferencesSettingsFrom,
  conceptPreferencesWrites,
  parseOrbitSensitivity,
  parsePinchPanDeadzone,
  parsePinchZoomDeadzone,
  resetConceptWorkspace,
  withConceptPreferencesApertureSizeText,
  withConceptPreferencesGrid,
  withConceptPreferencesLeftDragPans,
  withConceptPreferencesOrbitSensitivityText,
  withConceptPreferencesPinchPanDeadzoneText,
  withConceptPreferencesPinchSwitchChannel,
  withConceptPreferencesPinchZoomDeadzoneText,
  withConceptPreferencesSettings,
  withConceptPreferencesSnapSpacingText,
} from '../src/domains/concept/preferences-draft.ts';
import {
  conceptPreferenceWriteVisible,
  settleConceptPreferencesSettings,
} from '../src/domains/concept/preferences-settings.ts';
import { BANNED, TOOLBAR, baselineOf, draftOf, snapshot } from "./settings-read.ts";

test('Preferences > Drawing renders the pointer and navigation group with real controls', async () => {
  const page = await readModule('domains/concept/ConceptPreferencesDrawingPage.tsx');
  const grid = await readModule('domains/concept/DrawingPreferencesGrid.tsx');
  const helpersView = await readModule('domains/concept/DrawingPreferencesHelpers.tsx');
  const selection = await readModule('domains/concept/DrawingPreferencesSelection.tsx');
  const pointerView = await readModule('domains/concept/DrawingPreferencesPointer.tsx');
  const dialog = await readModule('domains/concept/ConceptPreferencesDialog.tsx');
  const hook = await readModule('domains/concept/useConceptPreferencesDialog.ts');
  const pageContent = await readModule('domains/concept/ConceptPreferencesPageContent.tsx');
  const chrome = await readModule('domains/concept/ConceptPreferencesChrome.tsx');
  const defaults = await readModule('domains/concept/preferences-draft-defaults.ts');
  const draft = await readModule('domains/concept/preferences-draft.ts');
  const draftSettings = await readModule('domains/concept/preferences-draft-settings.ts');
  const transitions = await readModule('domains/concept/preferences-draft-transitions.ts');
  const settingsSource = await readModule('domains/concept/preferences-settings.ts');
  const pointerSource = await readModule('domains/concept/preferences-draft-pointer.ts');

  assert.match(pointerView, /export function DrawingPreferencesPointer\(/);
  assert.match(pointerView, /concept\.preferences\.drawing\.pointer_navigation/);

  const switches = [
    ['concept-preferences-left-drag-pans', 'leftDragPans', 'leftDragPansAvailable', 'leftDragPansTitle', 'onLeftDragPans', 'LeftDragPans', 'leftDragPans', 'LEFT_DRAG_PANS_SETTING'],
    ['concept-preferences-pinch-switch-channel', 'pinchSwitchChannel', 'pinchSwitchChannelAvailable', 'pinchSwitchChannelTitle', 'onPinchSwitchChannel', 'PinchSwitchChannel', 'pinchSwitchChannel', 'PINCH_SWITCH_CHANNEL_SETTING'],
  ];
  for (const [id, field, available, title, handler, helper, key, constant] of switches) {
    assert.match(pointerView, new RegExp(`id="${id}"`));
    assert.match(pointerView, new RegExp(`htmlFor="${id}"`));
    assert.match(pointerView, new RegExp(`const ${available} = settingsReady && draft\\.${field} !== null;`));
    assert.match(pointerView, new RegExp(`checked=\\{draft\\.${field} === true\\}`));
    assert.match(pointerView, new RegExp(`disabled=\\{!${available} \\|\\| busy\\}`));
    assert.match(pointerView, new RegExp(`title=\\{${title}\\}`));
    assert.match(pointerView, new RegExp(`onChange=\\{event => ${handler}\\(event\\.target\\.checked\\)\\}`));
    assert.match(pointerView, new RegExp(`options\\.field\\.${key}`));
    assert.match(pointerView, new RegExp(`options\\.help\\.${key}`));
    assert.match(pageContent, new RegExp(`${handler}=\\{controls\\.${handler}\\}`));
    assert.match(hook, new RegExp(`${handler}: value => setDraft\\(current => withConceptPreferences${helper}\\(current, value\\)\\)`));
    assert.match(hook, new RegExp(`withConceptPreferences${helper},`));
    assert.match(hook, new RegExp(`EMPTY_SETTINGS[\\s\\S]*?${field}: null,`));
    assert.match(defaults, new RegExp(`export const ${constant} = '${key}';`));
    assert.match(draft, new RegExp(`export \\{[\\s\\S]*?withConceptPreferences${helper},`));
    assert.match(pointerSource, new RegExp(`export function withConceptPreferences${helper}\\(`));
    assert.match(transitions, new RegExp(`value: draft\\.${field},`));
    assert.match(settingsSource, new RegExp(`case ${constant}:[\\s\\S]*?settings\\?\\.\\[${constant}\\]`));
  }

  const numbers = [
    {
      id: 'concept-preferences-orbit-sensitivity',
      field: 'orbitSensitivityText',
      available: 'orbitSensitivityAvailable',
      title: 'orbitSensitivityTitle',
      handler: 'onOrbitSensitivityText',
      helper: 'OrbitSensitivityText',
      min: 'ORBIT_SENSITIVITY_MIN',
      max: 'ORBIT_SENSITIVITY_MAX',
      step: 'step="any"',
      key: 'orbitSensitivityPercent',
      label: 'options.field.orbitSensitivity',
      help: 'options.help.orbitSensitivity',
      unit: 'options.unit.percent',
      error: 'invalid_orbit_sensitivity',
    },
    {
      id: 'concept-preferences-pinch-pan-deadzone',
      field: 'pinchPanDeadzoneText',
      available: 'pinchPanDeadzoneAvailable',
      title: 'pinchPanDeadzoneTitle',
      handler: 'onPinchPanDeadzoneText',
      helper: 'PinchPanDeadzoneText',
      min: 'PINCH_PAN_DEADZONE_MIN',
      max: 'PINCH_PAN_DEADZONE_MAX',
      step: 'step={1}',
      key: 'pinchPanDeadzonePx',
      label: 'options.field.pinchPanDeadzone',
      help: 'options.help.pinchPanDeadzone',
      unit: 'options.unit.pixel',
      error: 'invalid_pinch_pan_deadzone',
    },
    {
      id: 'concept-preferences-pinch-zoom-deadzone',
      field: 'pinchZoomDeadzoneText',
      available: 'pinchZoomDeadzoneAvailable',
      title: 'pinchZoomDeadzoneTitle',
      handler: 'onPinchZoomDeadzoneText',
      helper: 'PinchZoomDeadzoneText',
      min: 'PINCH_ZOOM_DEADZONE_MIN',
      max: 'PINCH_ZOOM_DEADZONE_MAX',
      step: 'step={1}',
      key: 'pinchZoomDeadzonePx',
      label: 'options.field.pinchZoomDeadzone',
      help: 'options.help.pinchZoomDeadzone',
      unit: 'options.unit.pixel',
      error: 'invalid_pinch_zoom_deadzone',
    },
  ];
  for (const row of numbers) {
    assert.match(pointerView, new RegExp(`id="${row.id}"`));
    assert.match(pointerView, new RegExp(`htmlFor="${row.id}"`));
    assert.match(pointerView, new RegExp(`const ${row.available} = settingsReady && draft\\.${row.field} !== null;`));
    assert.match(pointerView, new RegExp(`const ${row.title} = ${row.available}\\s*\\?\\s*t\\('${row.help.replace(/\./g, '\\.')}'\\)\\s*:\\s*unavailable\\(t\\);`));
    assert.match(pointerView, new RegExp(`aria-label=\\{t\\('${row.label.replace(/\./g, '\\.')}'\\)\\}`));
    assert.match(pointerView, new RegExp(`min=\\{${row.min}\\}`));
    assert.match(pointerView, new RegExp(`max=\\{${row.max}\\}`));
    assert.match(pointerView, new RegExp(row.step.replace(/[{}]/g, '\\$&')));
    assert.match(pointerView, new RegExp(`value=\\{draft\\.${row.field} \\?\\? ''\\}`));
    assert.match(pointerView, new RegExp(`disabled=\\{!${row.available} \\|\\| busy\\}`));
    assert.match(pointerView, new RegExp(`title=\\{${row.title}\\}`));
    assert.match(pointerView, new RegExp(`onChange=\\{event => ${row.handler}\\(event\\.target\\.value\\)\\}`));
    assert.match(pointerView, new RegExp(`options\\.field\\.${row.label.split('.').pop()}`));
    assert.match(pointerView, new RegExp(`options\\.help\\.${row.help.split('.').pop()}`));
    assert.match(pointerView, new RegExp(row.unit.replace(/\./g, '\\.')));
    assert.match(pageContent, new RegExp(`${row.handler}=\\{controls\\.${row.handler}\\}`));
    assert.match(hook, new RegExp(`${row.handler}: value => setDraft\\(current => withConceptPreferences${row.helper}\\(current, value\\)\\)`));
    assert.match(hook, new RegExp(`withConceptPreferences${row.helper},`));
    assert.match(hook, new RegExp(`EMPTY_SETTINGS[\\s\\S]*?${row.key}: null,`));
    assert.match(defaults, new RegExp(`export const [A-Z_]+ = '${row.key}';`));
    assert.match(defaults, new RegExp(`export function parse${row.helper.replace(/Text$/, '')}\\(`));
    assert.match(pointerSource, new RegExp(`export function withConceptPreferences${row.helper}\\(`));
    assert.match(transitions, new RegExp(`parse${row.helper.replace(/Text$/, '')}\\(draft\\.${row.field}\\)`));
    assert.match(settingsSource, new RegExp(`case [A-Z_]+:\\s*\\n\\s*return mapped\\.${row.key} === write\\.value;`));
    assert.match(hook, new RegExp(`${row.error}: 'concept\\.preferences\\.error\\.${row.error}'`));
  }

  // The pointer group sits after the selection/grip group and before disabled rows.
  const mountStart = page.indexOf('<DrawingPreferencesPointer');
  const groupEnd = page.indexOf('concept.preferences.drawing.click_style');
  assert.ok(mountStart > page.indexOf('<DrawingPreferencesSelection'));
  assert.ok(groupEnd > mountStart);
  const groupStart = pointerView.indexOf('concept.preferences.drawing.pointer_navigation');
  assert.ok(groupStart > 0, 'the pointer group title lives in the display view');
  const group = pointerView.slice(groupStart);
  assert.doesNotMatch(group, /readOnly/, 'the pointer controls are editable when available');
  assert.match(group, /concept-preferences__row/);
  assert.match(group, /concept-preferences__inline/);
  assert.match(group, /concept-preferences__input/);
  assert.match(group, /concept-preferences__unit/);
  for (const source of [page, grid, helpersView, selection, pointerView]) {
    assert.doesNotMatch(source, /invoke\(|writeSetting|localStorage|sessionStorage|useState|useEffect|useRef/);
    assert.doesNotMatch(source, /cad_command|cad_status|submitCommand/);
  }
  assert.doesNotMatch(pointerSource, /invoke\(|writeSetting|readSettings|localStorage|sessionStorage|useState|useEffect|useRef|react/);
  assert.doesNotMatch(transitions, /invoke\(|writeSetting|readSettings|localStorage|sessionStorage|useState|useEffect|useRef/);
  assert.doesNotMatch(settingsSource, /localStorage|sessionStorage/);

  // Existing Drawing controls and disabled official rows stay rendered.
  const drawingSource = [grid, helpersView, selection, pointerView, page].join('\n');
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
    'concept-preferences-click-drag',
    'concept-preferences-auto-detect',
    'concept-preferences-click-move',
    'concept-preferences-continue-line',
    'concept-preferences-lasso-cw',
    'concept-preferences-lasso-ccw',
    'concept-preferences-crosshairs',
    'concept-preferences-disable-prepick',
    'concept-preferences-rotation-grips',
  ]) {
    assert.match(drawingSource, new RegExp(`id="${id}"`));
  }
  assert.match(page, /title=\{unavailable\(t\)\}/);

  // Other Preferences pages stay mounted by the same window.
  for (const component of [
    'ConceptPreferencesFilesPage',
    'ConceptPreferencesGraphicsPage',
    'ConceptShortcutsPage',
    'ConceptWorkspacePage',
  ]) {
    assert.ok(pageContent.includes(`<${component}`), `${component} stays rendered`);
  }
  for (const pageId of ['compatibility', 'files', 'general', 'graphics', 'shortcuts', 'workspace']) {
    assert.match(pageContent, new RegExp(`case '${pageId}'`), `${pageId} page stays wired`);
  }

  // The dialog state hook keeps the single write path and read-back settle;
  // the window keeps the real cancel paths.
  assert.match(pageContent, /import \{ ConceptPreferencesDrawingPage \} from '\.\/ConceptPreferencesDrawingPage\.tsx';/);
  assert.match(pageContent, /<ConceptPreferencesDrawingPage/);
  assert.match(hook, /writeSetting\(invoke, write\.key, write\.value\)/);
  assert.match(hook, /settleConceptPreferencesSettings\(invoke, planned\.writes\)/);
  assert.match(dialog, /onClose=\{closeConceptPreferencesDialog\}/);
  assert.match(dialog, /onCancel=\{closeConceptPreferencesDialog\}/);
  assert.match(chrome, /onClick=\{onClose\}/);
  assert.match(chrome, /onClick=\{onCancel\}/);
  assert.match(hook, /event\.key !== 'Escape'/);
  assert.match(dialog, /if \(event\.target === event\.currentTarget && !busy\) closeConceptPreferencesDialog\(\);/);
  assert.match(chrome, /disabled=\{busy\}/);
  assert.doesNotMatch(dialog, /invoke\(\s*['"]cad_(settings|set_setting|command)['"]|localStorage|sessionStorage/);
  assert.doesNotMatch(hook, /invoke\(\s*['"]cad_(settings|set_setting|command)['"]|localStorage|sessionStorage/);
  const confirm = hook.slice(hook.indexOf('async function confirm'), hook.indexOf('function resetWorkspace'));
  assert.match(confirm, /if \(result\.kind !== 'accepted'\)[\s\S]*?return;/);
  assert.match(confirm, /if \(settled\.kind !== 'ok'\)[\s\S]*?return;/);
  assert.match(confirm, /if \(planned\.error !== null\)[\s\S]*?return;/);
  assert.match(confirm, /if \(planned\.writes\.length === 0\)[\s\S]*?closeConceptPreferencesDialog\(\);/);
  for (const key of [
    'invalid_orbit_sensitivity',
    'invalid_pinch_pan_deadzone',
    'invalid_pinch_zoom_deadzone',
  ]) {
    assert.match(confirm, new RegExp(`${key}: 'concept\\.preferences\\.error\\.${key}'`));
  }
  const plans = [draft, draftSettings, defaults, transitions, pointerSource].join('\n');
  assert.doesNotMatch(plans, /invoke\(|localStorage|sessionStorage/);
  assert.ok(page.split('\n').length < 1000, 'the Drawing page stays under the code-file ceiling');
  for (const [name, source] of [
    ['DrawingPreferencesGrid.tsx', grid],
    ['DrawingPreferencesHelpers.tsx', helpersView],
    ['DrawingPreferencesSelection.tsx', selection],
    ['DrawingPreferencesPointer.tsx', pointerView],
  ]) {
    assert.ok(source.split('\n').length < 1000, `${name} stays under the code-file ceiling`);
  }
  assert.ok(draft.split('\n').length < 700, 'the draft stays below its split target');
  assert.ok(defaults.split('\n').length < 1000, 'the defaults helper stays under the code-file ceiling');
  assert.ok(transitions.split('\n').length < 1000, 'the transitions stay under the code-file ceiling');
  assert.ok(settingsSource.split('\n').length < 1000, 'the settings helper stays under the code-file ceiling');
  assert.ok(pointerSource.split('\n').length < 1000, 'the pointer helper stays under the code-file ceiling');
  assert.ok(draftSettings.split('\n').length < 1000, 'the settings helper stays under the code-file ceiling');
});

test('pointer copy and CSS are bilingual, placeholder-matched and unbranded', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  for (const key of [
    'concept.preferences.drawing.pointer_navigation',
    'concept.preferences.error.invalid_orbit_sensitivity',
    'concept.preferences.error.invalid_pinch_pan_deadzone',
    'concept.preferences.error.invalid_pinch_zoom_deadzone',
  ]) {
    assert.ok(zh[key], `zh-CN ${key} exists`);
    assert.ok(en[key], `en ${key} exists`);
    assert.doesNotMatch(zh[key], BANNED, `zh-CN ${key} has no forbidden wording`);
    assert.doesNotMatch(en[key], BANNED, `en ${key} has no forbidden wording`);
    const zhSlots = [...zh[key].matchAll(/\{([a-z]+)\}/g)].map(match => match[1]).sort();
    const enSlots = [...en[key].matchAll(/\{([a-z]+)\}/g)].map(match => match[1]).sort();
    assert.deepEqual(zhSlots, enSlots, `${key} uses the same placeholders`);
  }
  assert.equal(zh['concept.preferences.drawing.pointer_navigation'], '指针与导航');
  assert.equal(en['concept.preferences.drawing.pointer_navigation'], 'Pointer & Navigation');

  // Label, help and unit copy come from the existing Options catalog keys.
  for (const field of [
    'leftDragPans',
    'orbitSensitivity',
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
  assert.ok(zh['options.unit.percent']);
  assert.ok(en['options.unit.percent']);
  assert.ok(zh['options.unit.pixel']);
  assert.ok(en['options.unit.pixel']);
  assert.deepEqual(
    Object.keys(zh).filter(key => key.startsWith('concept.preferences.')).sort(),
    Object.keys(en).filter(key => key.startsWith('concept.preferences.')).sort(),
    'the two catalogs carry the same Preferences keys',
  );

  const css = await readModule('domains/concept/concept-preferences.css');
  assert.match(css, /\.concept-preferences__row\s*\{/);
  assert.match(css, /\.concept-preferences__inline\s*\{/);
  assert.match(css, /\.concept-preferences__input\s*\{/);
  assert.match(css, /\.concept-preferences__unit\s*\{/);
  assert.doesNotMatch(css, BANNED);
  for (const file of [
    'domains/concept/preferences-draft-pointer.ts',
    'domains/concept/preferences-draft-settings.ts',
    'domains/concept/ConceptPreferencesDrawingPage.tsx',
    'domains/concept/DrawingPreferencesGrid.tsx',
    'domains/concept/DrawingPreferencesHelpers.tsx',
    'domains/concept/DrawingPreferencesSelection.tsx',
    'domains/concept/DrawingPreferencesPointer.tsx',
    'domains/concept/preferences-draft-defaults.ts',
    'domains/concept/preferences-draft-transitions.ts',
    'domains/concept/preferences-settings.ts',
    'domains/concept/ConceptPreferencesDialog.tsx',
    'domains/concept/useConceptPreferencesDialog.ts',
    'domains/concept/ConceptPreferencesPageContent.tsx',
    'domains/concept/ConceptPreferencesChrome.tsx',
    'domains/concept/ConceptPreferencesGeneralPage.tsx',
  ]) {
    const source = await readModule(file);
    assert.doesNotMatch(source, BANNED, `${file} contains wording that must stay out of the UI`);
  }
});
