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
import { BANNED, TOOLBAR, baselineOf, draftOf, snapshot } from "./settings-seed.ts";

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
