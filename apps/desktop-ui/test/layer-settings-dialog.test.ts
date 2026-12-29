// Layer Settings dialog contract: the reference groups/fields/labels in order,
// live sysvar controls with parent/child linkage, disabled placeholders with a
// short neutral reason, OK writing changed rows through shell.submitCommand,
// failure retention (role=alert, no close, no remaining commands), Cancel/Esc/
// backdrop discard, no fake Apply, the toolbar Settings gear wiring, bilingual
// copy (no dev notes or product names) and the CSS layout tokens. The component
// is read as source like the other layer dialog suites (no DOM).
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import { DEV_EN, DEV_ZH, en, specKeys, zh } from "./title-five.ts";

test('both catalogs carry the dialog copy, the sources carry no CJK and the CSS uses chrome tokens', async () => {
  const dialog = await readModule('components/LayerSettingsDialog.tsx');
  const tools = await readModule('components/LayersPaletteTools.tsx');
  const css = await readModule('components/layer-settings-dialog.css');
  const keys = new Set([
    'layers.settings.button',
    'layers.settings.button_hint',
    'layers.settings.title',
    'layers.settings.close',
    'layers.settings.ok',
    'layers.settings.cancel',
    'layers.settings.help',
    'layers.settings.unavailable',
    'layers.settings.help_unavailable',
    'layers.settings.group.new_layer_notification',
    'layers.settings.group.isolate',
    'layers.settings.group.xref',
    'layers.settings.group.override_display',
    'layers.settings.group.dialog',
    'layers.settings.new_layer.evaluate_added',
    'layers.settings.new_layer.notify',
    ...specKeys(dialog, 'LAYER_SETTINGS_NEW_LAYER_RADIOS'),
    ...specKeys(dialog, 'LAYER_SETTINGS_NEW_LAYER_CHECKS'),
    ...specKeys(dialog, 'LAYER_SETTINGS_XREF_PROPERTIES'),
    ...specKeys(dialog, 'LAYER_SETTINGS_DIALOG_CHECKS'),
    'layers.settings.isolate.setting_for_layers',
    'layers.settings.isolate.lock_and_fade',
    'layers.settings.isolate.locked_layer_fading',
    'layers.settings.isolate.fade_value',
    'layers.settings.isolate.fade_value_label',
    'layers.settings.isolate.off',
    'layers.settings.isolate.paper_space_use',
    'layers.settings.isolate.vp_off',
    'layers.settings.isolate.vp_freeze',
    'layers.settings.xref.retain',
    'layers.settings.xref.reload_except_overrides',
    'layers.settings.xref.reload_retain_hint',
    'layers.settings.xref.dont_retain',
    'layers.settings.xref.treat_by_layer',
    'layers.settings.override.enable_background',
    'layers.settings.override.viewport_label',
    'layers.settings.override.xref_label',
    'layers.settings.override.color_value',
  ]);
  const sources = `${dialog}\n${tools}`;
  for (const key of keys) {
    assert.equal(typeof en[key], 'string', `en ${key}`);
    assert.equal(typeof zh[key], 'string', `zh ${key}`);
    assert.ok(en[key].trim().length > 0 && zh[key].trim().length > 0, key);
    assert.ok(sources.includes(`'${key}'`), `referenced ${key}`);
  }
  // Every `layers.settings.*` key in the catalogs belongs to this dialog and is
  // referenced by at least one of its sources (55 keys: 54 from the base
  // dialog plus the retain-linkage hint for the VISRETAINMODE group).
  for (const catalog of [en, zh]) {
    const settingsKeys = Object.keys(catalog).filter(key => key.startsWith('layers.settings.'));
    assert.equal(settingsKeys.length, 55, 'catalog key set matches the dialog contract');
    assert.equal(settingsKeys.length, keys.size, 'catalog key set matches the dialog contract');
    for (const key of settingsKeys) {
      assert.ok(keys.has(key), `unexpected catalog key ${key}`);
    }
  }
  // User-visible copy is neutral: no dev notes, no reference placeholder
  // wording, no product name, and Chinese always says 外部参照 for an xref.
  for (const [key, value] of Object.entries(en)) {
    if (!key.startsWith('layers.settings.')) continue;
    assert.equal(DEV_EN.test(value), false, `en dev wording: ${key}=${value}`);
  }
  for (const [key, value] of Object.entries(zh)) {
    if (!key.startsWith('layers.settings.')) continue;
    assert.equal(DEV_ZH.test(value), false, `zh dev wording: ${key}=${value}`);
    assert.equal(value.replaceAll('外部参照', '').includes('参照'), false, `zh bare 参照: ${key}=${value}`);
  }
  for (const [name, source] of [
    ['LayerSettingsDialog.tsx', dialog],
    ['LayersPaletteTools.tsx', tools],
    ['layer-settings-dialog.css', css],
  ]) {
    assert.equal(/[\u3400-\u9fff\uf900-\ufaff]/.test(source), false, `${name} carries no hardcoded CJK`);
  }
  assert.equal(/AutoCAD|2024/.test(dialog), false, 'dialog source carries no product name');
  assert.equal(/AutoCAD|2024/.test(css), false, 'dialog CSS carries no product name');
  assert.equal(dialog.includes('pending'), false);
  // No visible pending note styles remain.
  assert.equal(css.includes('.layer-settings__pending'), false);
  assert.equal(css.includes('.layer-settings__note'), false);
  for (const token of [
    'var(--chrome-2)', 'var(--chrome-3)', 'var(--field)', 'var(--line-soft)',
    'var(--focus)', 'var(--accent-strong)', 'var(--shadow-rgb)', 'var(--font-ui)',
    'var(--danger)',
  ]) {
    assert.ok(css.includes(token), `CSS uses ${token}`);
  }
  for (const selector of [
    '.layer-settings__backdrop',
    '.layer-settings__columns',
    '.layer-settings__group',
    '.layer-settings__grid',
    '.layer-settings__check--wide',
    '.layer-settings__fade-row',
    '.layer-settings__combo',
    '.layer-settings__select',
    '.layer-settings__sublabel',
    '.layer-settings__footer',
    '.layer-settings__error',
  ]) {
    assert.ok(css.includes(selector), `CSS styles ${selector}`);
  }
  assert.ok(css.includes('width: min(729px, calc(100vw - 32px))'));
  assert.ok(css.includes('min-height: min(593px, calc(100dvh - 32px))'));
  assert.ok(css.includes('max-height: min(690px, calc(100dvh - 32px))'));
  assert.ok(css.includes('overflow-y: auto'));
  assert.ok(css.includes('position: fixed'));
  assert.ok(css.includes('@media (max-width: 720px)'));
  assert.ok(css.includes('grid-template-columns: minmax(0, 1fr)'));
});
