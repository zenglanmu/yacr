// Layer Settings dialog contract: the reference groups/fields/labels in order,
// control shapes and disabled placeholder states (no host model, no fake
// handlers), short neutral unavailable reasons, OK/Cancel/Help behaviour, the
// Layers palette Settings gear wiring, bilingual copy (no dev notes or product
// names) and the CSS layout tokens. The component is read as source like the
// other layer dialog suites (no DOM).
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');

function specKeys(source, name) {
  const start = source.indexOf(`export const ${name}`);
  assert.ok(start >= 0, `${name} is exported`);
  const end = source.indexOf('];', start);
  assert.ok(end > start, `${name} has a closing bracket`);
  const block = source.slice(start, end);
  return [...block.matchAll(/labelKey:\s*'([^']+)'/g)].map(match => match[1]);
}

const DEV_EN = /not model|not modelled|in this build|this build|this host|reference|placeholder|official|development|AutoCAD|2024/i;
const DEV_ZH = /本构建|未建模|本宿主|开发|占位|参考默认|官方|AutoCAD|2024/;

test('the dialog title, five groups and their order follow the reference layout', async () => {
  assert.equal(en['layers.settings.title'], 'Layer Settings');
  assert.equal(en['layers.settings.ok'], 'OK');
  assert.equal(en['layers.settings.cancel'], 'Cancel');
  assert.equal(en['layers.settings.help'], 'Help');
  assert.equal(zh['layers.settings.title'], '图层设置');
  const groups = [
    ['layers.settings.group.new_layer_notification', 'New Layer Notification'],
    ['layers.settings.group.isolate', 'Isolate Layer Settings'],
    ['layers.settings.group.xref', 'Xref Layer Settings'],
    ['layers.settings.group.override_display', 'Override Display Settings'],
    ['layers.settings.group.dialog', 'Dialog Settings'],
  ];
  for (const [key, label] of groups) {
    assert.equal(en[key], label);
    assert.ok(zh[key]?.trim(), `zh ${key}`);
  }
  assert.equal(zh['layers.settings.group.xref'], '外部参照图层设置');
  const dialog = await readModule('components/LayerSettingsDialog.tsx');
  // Left column (New Layer Notification, Isolate) then right column (Xref,
  // Override Display, Dialog Settings) matches the reference layout.
  const positions = groups.map(([key]) => dialog.indexOf(`t('${key}')`));
  assert.ok(positions.every(index => index > 0), 'every group legend is rendered');
  assert.deepEqual([...positions].sort((a, b) => a - b), positions, 'groups render in layout order');
});

test('New Layer Notification lists the official fields in order', async () => {
  const dialog = await readModule('components/LayerSettingsDialog.tsx');
  assert.equal(en['layers.settings.new_layer.evaluate_added'], 'Evaluate new layers added to drawing');
  assert.equal(en['layers.settings.new_layer.notify'], 'Notify when new layers are present');
  assert.deepEqual(
    specKeys(dialog, 'LAYER_SETTINGS_NEW_LAYER_RADIOS').map(key => en[key]),
    ['Evaluate new xref layers only', 'Evaluate all new layers'],
  );
  assert.deepEqual(
    specKeys(dialog, 'LAYER_SETTINGS_NEW_LAYER_CHECKS').map(key => en[key]),
    [
      'Open',
      'Save',
      'Attach/Reload xrefs',
      'Insert',
      'Restore layer state',
      'Display alert for plot when new layers are present',
    ],
  );
  for (const key of [
    'layers.settings.new_layer.evaluate_added',
    'layers.settings.new_layer.evaluate_xref_only',
    'layers.settings.new_layer.evaluate_all',
    'layers.settings.new_layer.notify',
    'layers.settings.new_layer.open',
    'layers.settings.new_layer.save',
    'layers.settings.new_layer.attach_reload_xrefs',
    'layers.settings.new_layer.insert',
    'layers.settings.new_layer.restore_layer_state',
    'layers.settings.new_layer.display_alert_plot',
  ]) {
    assert.ok(zh[key]?.trim(), `zh ${key}`);
    assert.ok(dialog.includes(`'${key}'`), `dialog renders ${key}`);
  }
});

test('Isolate, Xref, Override and Dialog Settings keep every label and order', async () => {
  const dialog = await readModule('components/LayerSettingsDialog.tsx');
  const expected = {
    'layers.settings.isolate.setting_for_layers': 'Setting for layers not isolated',
    'layers.settings.isolate.lock_and_fade': 'Lock and fade',
    'layers.settings.isolate.locked_layer_fading': 'Locked Layer Fading',
    'layers.settings.isolate.fade_value': '50%',
    'layers.settings.isolate.off': 'Off',
    'layers.settings.isolate.paper_space_use': 'In paper space viewport use',
    'layers.settings.isolate.vp_off': 'Off',
    'layers.settings.isolate.vp_freeze': 'VP Freeze',
    'layers.settings.xref.retain': 'Retain overrides to xref layer properties',
    'layers.settings.xref.reload_except_overrides': 'Xref layer properties to reload (except overrides)',
    'layers.settings.xref.dont_retain': "Don't retain overrides to xref layer properties",
    'layers.settings.xref.treat_by_layer': 'Treat xref object properties as ByLayer',
    'layers.settings.override.enable_background': 'Enable layer property overrides background color',
    'layers.settings.override.viewport_label': 'Viewport override background color:',
    'layers.settings.override.xref_label': 'Xref override background color:',
    'layers.settings.override.color_value': '106,182,226',
    'layers.settings.dialog.apply_filter_toolbar': 'Apply layer filter to layer toolbar',
    'layers.settings.dialog.indicate_in_use': 'Indicate layers in use',
  };
  for (const [key, label] of Object.entries(expected)) {
    assert.equal(en[key], label, `en ${key}`);
    assert.ok(zh[key]?.trim(), `zh ${key}`);
    assert.ok(dialog.includes(`'${key}'`), `dialog renders ${key}`);
  }
  // Chinese copy refers to an xref as 外部参照, never bare 参照.
  assert.equal(zh['layers.settings.override.xref_label'], '外部参照替代背景色：');
  assert.equal(zh['layers.settings.xref.retain'], '保留对外部参照图层特性的替代');
  assert.equal(zh['layers.settings.xref.reload_except_overrides'], '要重载的外部参照图层特性（替代除外）');
  assert.equal(zh['layers.settings.xref.dont_retain'], '不保留对外部参照图层特性的替代');
  assert.equal(zh['layers.settings.xref.treat_by_layer'], '将外部参照对象特性视为随图层');
  // The 11 Xref property checkboxes read row by row, two per row, with
  // Description alone in the last row's left cell.
  assert.deepEqual(
    specKeys(dialog, 'LAYER_SETTINGS_XREF_PROPERTIES').map(key => en[key]),
    [
      'On/Off', 'Color',
      'Freeze/Thaw', 'Linetype',
      'Lock/Unlock', 'Lineweight',
      'Plot/No Plot', 'Transparency',
      'New VP Freeze', 'Plot Style',
      'Description',
    ],
  );
  assert.deepEqual(
    specKeys(dialog, 'LAYER_SETTINGS_DIALOG_CHECKS').map(key => en[key]),
    ['Apply layer filter to layer toolbar', 'Indicate layers in use'],
  );
  // The two override colour combos keep their swatch/value pair; the former
  // explanatory note is gone, so both catalogs and the dialog no longer carry it.
  assert.ok(dialog.includes("export const LAYER_SETTINGS_OVERRIDE_COLOR = '#6AB6E2';"));
  assert.equal(dialog.match(/style=\{\{ background: LAYER_SETTINGS_OVERRIDE_COLOR \}\}/g)?.length, 2);
  assert.equal(dialog.includes('color_hint'), false);
  assert.equal('layers.settings.override.color_hint' in en, false);
  assert.equal('layers.settings.override.color_hint' in zh, false);
  assert.equal(dialog.includes('layer-settings__note'), false);
  // The defaults shown selected/unchecked are expressed only as
  // `defaultChecked`; no controlled `checked=` prop exists.
  assert.equal(dialog.includes('checked='), false, 'no controlled checked props');
  assert.ok(dialog.includes('defaultChecked'));
});

test('controls keep their official shapes, stay disabled and share one short unavailable reason', async () => {
  const dialog = await readModule('components/LayerSettingsDialog.tsx');
  const controlTags = [
    ...dialog.matchAll(/<input\b[\s\S]*?\/>/g),
    ...dialog.matchAll(/<select\b[\s\S]*?>/g),
  ].map(match => match[0]);
  // 18 input templates + 2 selects; the map templates expand to 37 controls in
  // total (1 legend + 1 evaluate + 2 radios + 1 notify + 6 events + 6 isolate +
  // 15 xref + 1 override + 2 colours + 2 dialog).
  assert.equal(controlTags.filter(tag => tag.startsWith('<input')).length, 18);
  assert.equal(controlTags.filter(tag => tag.startsWith('<select')).length, 2);
  for (const tag of controlTags) {
    assert.ok(tag.includes('disabled'), `control is disabled: ${tag.slice(0, 80)}`);
    assert.equal(tag.includes('onChange'), false, 'setting controls never write on change');
    assert.equal(tag.includes('onClick'), false, 'setting controls never fake a click');
    assert.ok(tag.includes('title={unavailable}'), `control carries the neutral reason: ${tag.slice(0, 80)}`);
    assert.ok(tag.includes('aria-describedby={describedBy}'), `control references the neutral description`);
  }
  // Official control shapes: radios for exclusive choices, checkboxes for
  // toggles, text fields for the fade row, and two selects for the colour combos.
  assert.equal(dialog.match(/type="radio"/g)?.length, 7, 'seven radio templates');
  assert.equal(dialog.match(/type="checkbox"/g)?.length, 9, 'nine checkbox templates');
  assert.equal(dialog.match(/type="text"/g)?.length, 2, 'two fade text fields');
  assert.equal(dialog.match(/<option>/g)?.length, 2, 'each color combo has one option');
  assert.equal(dialog.includes('onChange='), false, 'no change handler anywhere in the dialog');
  // No host/IPC/persistence path exists for these settings.
  for (const forbidden of ['invoke(', 'submitCommand', 'shell.', 'cad_', 'localStorage', 'sessionStorage', 'fetch(', 'dispatchEvent']) {
    assert.equal(dialog.includes(forbidden), false, `dialog does not use ${forbidden}`);
  }
  // One short neutral description, no long dev note or placeholder copy.
  assert.ok(dialog.includes("const UNAVAILABLE_NOTE_ID = 'layer-settings-unavailable';"));
  assert.ok(dialog.includes("const unavailable = t('layers.settings.unavailable');"));
  assert.ok(dialog.includes("const describedBy = UNAVAILABLE_NOTE_ID;"));
  assert.ok(dialog.includes('<p id={UNAVAILABLE_NOTE_ID} className="sr-only">{unavailable}</p>'));
  assert.equal(en['layers.settings.unavailable'], 'Currently unavailable');
  assert.equal(zh['layers.settings.unavailable'], '当前不可用');
  assert.equal(dialog.includes('pending'), false);
  assert.equal(dialog.includes('layer-settings__pending'), false);
  for (const gone of ['layers.settings.pending_note', 'layers.settings.pending_help']) {
    assert.equal(gone in en, false, `en drops ${gone}`);
    assert.equal(gone in zh, false, `zh drops ${gone}`);
  }
});

test('the dialog is a portalled modal: Escape/backdrop/close/OK/Cancel close, Help has a short reason', async () => {
  const dialog = await readModule('components/LayerSettingsDialog.tsx');
  assert.ok(dialog.includes("import { createPortal } from 'react-dom'"));
  assert.ok(dialog.includes('document.body'));
  assert.ok(dialog.includes('role="dialog"'));
  assert.ok(dialog.includes('aria-modal="true"'));
  assert.ok(dialog.includes('aria-labelledby="layer-settings-title"'));
  assert.ok(dialog.includes('aria-describedby={UNAVAILABLE_NOTE_ID}'));
  assert.ok(dialog.includes('data-testid="layer-settings-dialog"'));
  assert.ok(dialog.includes("window.addEventListener('keydown', onKeyDown, true)"));
  assert.ok(dialog.includes("event.key !== 'Escape'"));
  assert.ok(dialog.includes('event.preventDefault()'));
  assert.ok(dialog.includes('event.stopPropagation()'));
  assert.ok(dialog.includes('onPointerDown={event => { if (event.target === event.currentTarget) onClose(); }}'));
  // Close (header X), OK and Cancel are the three real closure controls.
  assert.equal(dialog.match(/onClick=\{onClose\}/g)?.length, 3);
  // Initial focus lands on OK; the palette restores focus to the gear on close.
  assert.ok(dialog.includes('const okRef = useRef<HTMLButtonElement | null>(null);'));
  assert.ok(dialog.includes('okRef.current?.focus?.({ preventScroll: true })'));
  assert.ok(dialog.includes('ref={okRef}'));
  // Footer follows the official OK / Cancel / Help order; there is no Apply
  // button and no extra save action.
  const okAt = dialog.indexOf("t('layers.settings.ok')");
  const cancelAt = dialog.indexOf("t('layers.settings.cancel')");
  const helpAt = dialog.indexOf("t('layers.settings.help')");
  assert.ok(okAt > 0 && cancelAt > okAt && helpAt > cancelAt, 'footer button order is OK, Cancel, Help');
  assert.equal(dialog.includes('layers.settings.apply'), false);
  assert.equal('layers.settings.apply' in en, false);
  assert.equal('layers.settings.apply' in zh, false);
  // Help is disabled, explained with a short neutral reason and never dispatches.
  const helpStart = dialog.lastIndexOf('<Button', helpAt);
  const helpEnd = dialog.indexOf('</Button>', helpAt);
  const helpButton = dialog.slice(helpStart, helpEnd + '</Button>'.length);
  assert.ok(helpButton.includes('disabled'));
  assert.equal(helpButton.includes('onClick'), false);
  assert.ok(helpButton.includes('title={helpUnavailable}'));
  assert.ok(helpButton.includes('aria-describedby={UNAVAILABLE_NOTE_ID}'));
  assert.equal(en['layers.settings.help_unavailable'], 'Help is currently unavailable');
  assert.equal(zh['layers.settings.help_unavailable'], '帮助当前不可用');
});

test('the Layers palette toolbar exposes a localized Settings gear and returns focus to it', async () => {
  const tools = await readModule('components/LayersPaletteTools.tsx');
  assert.ok(tools.includes("import { LayerSettingsDialog } from './LayerSettingsDialog.tsx';"));
  assert.ok(tools.includes('icon="settings"'));
  assert.ok(tools.includes('className="layers__settings-trigger"'));
  assert.ok(tools.includes("label={t('layers.settings.button')}"));
  assert.ok(tools.includes("title={t('layers.settings.button_hint')}"));
  assert.ok(tools.includes('aria-haspopup="dialog"'));
  assert.ok(tools.includes('aria-expanded={settingsOpen}'));
  assert.ok(tools.includes('const [settingsOpen, setSettingsOpen] = React.useState(false);'));
  assert.ok(tools.includes('const settingsTriggerRef = React.useRef<HTMLButtonElement | null>(null);'));
  assert.ok(tools.includes('ref={settingsTriggerRef}'));
  assert.ok(tools.includes('onClick={() => setSettingsOpen(true)}'));
  assert.ok(tools.includes('<LayerSettingsDialog'));
  assert.ok(tools.includes('{settingsOpen ? ('));
  assert.ok(tools.includes('setSettingsOpen(false);'));
  assert.ok(tools.includes('settingsTriggerRef.current?.focus?.({ preventScroll: true });'));
  // Existing toolbar buttons and their order are untouched: filter toggle, New
  // Layer, Layer States Manager, Refresh, then Settings, and Restore last.
  const order = [
    "t('layers.filters.toggle')",
    "t('layers.new')",
    "t('layers.states.manager')",
    "t('layers.refresh')",
    "t('layers.settings.button')",
    "t('layers.restore')",
  ].map(needle => tools.indexOf(needle));
  assert.ok(order.every(index => index > 0), 'every toolbar action is present');
  assert.deepEqual([...order].sort((a, b) => a - b), order, 'toolbar button order is preserved');
  assert.ok(tools.includes('layers__filters-toggle'));
  assert.ok(tools.includes('layers__states-trigger'));
  assert.ok(tools.includes('aria-expanded={statesOpen}'));
  assert.ok(tools.includes('className="layers__refresh"'));
  // The gear only opens the read-only dialog; it stores nothing.
  for (const forbidden of ['invoke(', 'submitCommand', 'localStorage', 'sessionStorage']) {
    assert.equal(tools.includes(forbidden), false, `toolbar does not use ${forbidden}`);
  }
});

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
  // referenced by at least one of its sources.
  for (const catalog of [en, zh]) {
    const settingsKeys = Object.keys(catalog).filter(key => key.startsWith('layers.settings.'));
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
  // No visible pending note styles remain.
  assert.equal(css.includes('.layer-settings__pending'), false);
  assert.equal(css.includes('.layer-settings__note'), false);
  for (const token of [
    'var(--chrome-2)', 'var(--chrome-3)', 'var(--field)', 'var(--line-soft)',
    'var(--focus)', 'var(--accent-strong)', 'var(--shadow-rgb)', 'var(--font-ui)',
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
