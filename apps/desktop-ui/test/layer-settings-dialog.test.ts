// Layer Settings dialog contract: the AutoCAD 2024 reference groups/fields/
// labels in order, honest disabled placeholders (no host model, no fake
// handlers), OK/Cancel/Help behaviour, the Layers palette Settings gear wiring,
// both catalogs and the CSS tokens. The component is read as source like the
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

test('the dialog title, five groups and their order follow the 2024 screenshot', async () => {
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
  const dialog = await readModule('components/LayerSettingsDialog.tsx');
  // Left column (New Layer Notification, Isolate) then right column (Xref,
  // Override Display, Dialog Settings) matches the reference layout.
  const positions = groups.map(([key]) => dialog.indexOf(`t('${key}')`));
  assert.ok(positions.every(index => index > 0), 'every group legend is rendered');
  assert.deepEqual([...positions].sort((a, b) => a - b), positions, 'groups render in screenshot order');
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

test('Isolate Layer Settings, Xref Layer Settings, Override Display and Dialog Settings keep every label', async () => {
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
  // The 11 Xref property checkboxes read row by row, two per row, with
  // Description alone in the last row's left cell — exactly the screenshot.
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
  // The two override colour combos show the 2024 reference default swatch/value
  // as read-only placeholders, and a visible note says it is a placeholder.
  assert.ok(dialog.includes("export const LAYER_SETTINGS_OVERRIDE_COLOR = '#6AB6E2';"));
  assert.equal(dialog.match(/style=\{\{ background: LAYER_SETTINGS_OVERRIDE_COLOR \}\}/g)?.length, 2);
  assert.ok(dialog.includes("t('layers.settings.override.color_hint')"));
  assert.match(en['layers.settings.override.color_hint'], /placeholder/);
  assert.match(en['layers.settings.override.color_hint'], /#6AB6E2/);
  // The reference defaults that the screenshot shows selected/unchecked are
  // expressed only as `defaultChecked`; no controlled `checked=` prop exists.
  assert.equal(dialog.includes('checked='), false, 'no controlled checked props');
  assert.ok(dialog.includes('defaultChecked'));
});

test('every setting control is disabled and never carries a fake handler', async () => {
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
  }
  assert.equal(dialog.includes('onChange='), false, 'no change handler anywhere in the dialog');
  // No host/IPC/persistence path exists for these settings.
  for (const forbidden of ['invoke(', 'submitCommand', 'shell.', 'cad_', 'localStorage', 'sessionStorage', 'fetch(', 'dispatchEvent']) {
    assert.equal(dialog.includes(forbidden), false, `dialog does not use ${forbidden}`);
  }
  // Every control carries the pending explanation.
  assert.ok(dialog.includes("const pendingTitle = t('layers.settings.pending_note');"));
  assert.ok(dialog.includes("aria-describedby={pendingDescribedBy}"));
  assert.ok(dialog.includes("const pendingDescribedBy = PENDING_NOTE_ID;"));
});

test('the dialog is a portalled modal: Escape/backdrop/close/OK/Cancel close, Help is disabled and pending', async () => {
  const dialog = await readModule('components/LayerSettingsDialog.tsx');
  assert.ok(dialog.includes("import { createPortal } from 'react-dom'"));
  assert.ok(dialog.includes('document.body'));
  assert.ok(dialog.includes('role="dialog"'));
  assert.ok(dialog.includes('aria-modal="true"'));
  assert.ok(dialog.includes('aria-labelledby="layer-settings-title"'));
  assert.ok(dialog.includes('aria-describedby={PENDING_NOTE_ID}'));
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
  // Visible pending note names the missing model and the Help gap.
  assert.ok(dialog.includes('<p id={PENDING_NOTE_ID} className="layer-settings__pending">{pendingTitle}</p>'));
  assert.match(en['layers.settings.pending_note'], /^Not modelled in this build/);
  assert.match(en['layers.settings.pending_note'], /disabled placeholder/);
  assert.match(en['layers.settings.pending_note'], /OK and Cancel only close/);
  assert.match(en['layers.settings.pending_note'], /Help is not implemented/);
  assert.match(en['layers.settings.pending_help'], /^Not modelled in this build/);
  // Help is disabled, explained and never dispatches.
  const helpKey = dialog.indexOf("t('layers.settings.help')");
  const helpStart = dialog.lastIndexOf('<Button', helpKey);
  const helpEnd = dialog.indexOf('</Button>', helpKey);
  const helpButton = dialog.slice(helpStart, helpEnd + '</Button>'.length);
  assert.ok(helpButton.includes('disabled'));
  assert.equal(helpButton.includes('onClick'), false);
  assert.ok(helpButton.includes("title={t('layers.settings.pending_help')}"));
  assert.ok(helpButton.includes('aria-describedby={PENDING_NOTE_ID}'));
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
  // The gear only opens the read-only reference dialog; it stores nothing.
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
    'layers.settings.pending_note',
    'layers.settings.pending_help',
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
    'layers.settings.override.color_hint',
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
  for (const [name, source] of [
    ['LayerSettingsDialog.tsx', dialog],
    ['LayersPaletteTools.tsx', tools],
    ['layer-settings-dialog.css', css],
  ]) {
    assert.equal(/[\u3400-\u9fff\uf900-\ufaff]/.test(source), false, `${name} carries no hardcoded CJK`);
  }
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
    '.layer-settings__pending',
    '.layer-settings__footer',
  ]) {
    assert.ok(css.includes(selector), `CSS styles ${selector}`);
  }
  assert.ok(css.includes('position: fixed'));
  assert.ok(css.includes('max-height: calc(100dvh - 32px)'));
});
