// QPMODE/QPLOCATION status contract, Quick Properties automatic display state
// machine and the Drafting Settings Quick Properties / Selection Cycling /
// Dynamic Input page alignment.
import test from 'node:test';
import assert from 'node:assert/strict';
import {
  QP_LOCATION_CURSOR,
  QP_LOCATION_STATIC,
  QP_MODE_MAX,
  QP_MODE_MIN,
  qpModeAutoEnabled,
  statusQpLocation,
  statusQpMode,
} from '../src/cad/cad-status-shape.ts';
import { parseCadStatus } from '../src/cad/cad-status.ts';
import {
  initialQuickPropertiesAutoState,
  manualCloseQuickProperties,
  manualOpenQuickProperties,
  quickPropertiesAutoEligible,
  quickPropertiesAutoVisible,
  quickPropertiesSelectionKey,
  quickPropertiesVisible,
  withQuickPropertiesStatus,
} from '../src/properties/quick-properties-auto.ts';
import {
  closeQuickPropertiesPanel,
  openQuickPropertiesPanel,
  quickPropertiesPanelSnapshot,
  resetQuickPropertiesPanel,
  syncQuickPropertiesStatus,
} from '../src/properties/quick-properties-panel.ts';
import { readCatalog, readModule } from './helpers.ts';
import { customization, empty, en, selectionA, selectionB, zh } from "./status-qp.ts";

test('the new Quick Properties/Drafting Settings keys exist in both catalogs', async () => {
  const component = [
    await readModule('components/DraftingSettingsDialog.tsx'),
    await readModule('components/drafting-settings-fields.ts'),
    await readModule('components/drafting-settings-quick-properties-tab.tsx'),
    await readModule('components/drafting-settings-selection-cycling-tab.tsx'),
    await readModule('components/drafting-settings-dynamic-input-tab.tsx'),
  ].join('\n');
  const keys = [
    'drafting_settings.qp.unavailable',
    'drafting_settings.qp.display_on_selection',
    'drafting_settings.qp.palette_display',
    'drafting_settings.qp.all_objects',
    'drafting_settings.qp.specified_properties',
    'drafting_settings.qp.palette_location',
    'drafting_settings.qp.cursor_dependent',
    'drafting_settings.qp.quadrant',
    'drafting_settings.qp.distance_pixels',
    'drafting_settings.qp.static',
    'drafting_settings.qp.palette_behavior',
    'drafting_settings.qp.collapse_automatically',
    'drafting_settings.qp.minimum_rows',
    'drafting_settings.qp.quadrant.top_right',
    'drafting_settings.qp.quadrant.top_left',
    'drafting_settings.qp.quadrant.bottom_right',
    'drafting_settings.qp.quadrant.bottom_left',
    'drafting_settings.error.qp_distance_invalid',
    'drafting_settings.error.qp_min_rows_invalid',
    'drafting_settings.sc.allow',
    'drafting_settings.sc.group',
    'drafting_settings.sc.list_box',
    'drafting_settings.sc.cursor_dependent',
    'drafting_settings.sc.quadrant',
    'drafting_settings.sc.distance_pixels',
    'drafting_settings.sc.static',
    'drafting_settings.sc.show_title_bar',
    'drafting_settings.dyn.pointer_preview',
    'drafting_settings.dyn.dimension_preview',
    'drafting_settings.dyn.dynamic_prompts',
    'drafting_settings.dyn.settings',
    'drafting_settings.dyn.additional_tips',
    'drafting_settings.dyn.tooltip_appearance',
  ];
  for (const key of keys) {
    assert.equal(typeof en[key], 'string', `en missing ${key}`);
    assert.equal(typeof zh[key], 'string', `zh missing ${key}`);
    assert.ok(en[key].trim().length > 0, `en empty ${key}`);
    assert.ok(zh[key].trim().length > 0, `zh empty ${key}`);
    assert.ok(component.includes(key), `component does not reference ${key}`);
  }
  assert.equal(en['drafting_settings.qp.display_on_selection'],
    'Display the Quick Properties Palette on selection (CTRL+SHIFT+P)');
  assert.equal(en['drafting_settings.qp.all_objects'], 'All objects');
  assert.equal(en['drafting_settings.qp.cursor_dependent'], 'Cursor-dependent');
  assert.equal(en['drafting_settings.qp.static'], 'Static');
  assert.equal(en['drafting_settings.sc.allow'], 'Allow selection cycling');
  assert.equal(en['drafting_settings.sc.show_title_bar'], 'Show title bar');
  assert.equal(en['drafting_settings.dyn.tooltip_appearance'], 'Drafting Tooltip Appearance...');
});

test('the automatic display modules carry no hardcoded CJK and Workspace mounts the hook', async () => {
  for (const module of [
    'components/DraftingSettingsDialog.tsx',
    'components/drafting-settings-dynamic-input-tab.tsx',
    'components/drafting-settings-quick-properties-tab.tsx',
    'components/drafting-settings-selection-cycling-tab.tsx',
    'properties/quick-properties-auto.ts',
    'properties/use-quick-properties-auto.ts',
    'properties/quick-properties-panel.ts',
  ]) {
    const source = await readModule(module);
    assert.equal(/[\u3400-\u4dbf\u4e00-\u9fff\u3000-\u303f\uff00-\uffef]/.test(source), false, module);
  }
  const workspace = await readModule('components/Workspace.tsx');
  assert.ok(workspace.includes('useQuickPropertiesAuto(shell.status)'));
  assert.ok(workspace.includes("from '../properties/use-quick-properties-auto.ts'"));
  assert.ok(workspace.includes('useQuickPropertiesOpen()'));
  const hook = await readModule('properties/use-quick-properties-auto.ts');
  assert.ok(hook.includes('syncQuickPropertiesStatus(status)'));
});
