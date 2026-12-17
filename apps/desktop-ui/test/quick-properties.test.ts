// Quick Properties compact palette model + entry-point contract.
//
// The compact view filters the same host-backed property rows the full palette
// renders; no second property store or edit path is introduced.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import { localSelectorFor } from '../src/commands/local-selectors.ts';
import {
  QUICK_PROPERTIES_MAX_WIDTH,
  QUICK_PROPERTIES_MIN_WIDTH,
  QUICK_PROPERTY_KEYS,
  QUICK_PROPERTY_LIMIT,
  quickPropertiesGeometry,
  quickPropertiesView,
} from '../src/properties/quick-properties.ts';
import {
  closeQuickPropertiesPanel,
  openQuickPropertiesPanel,
  quickPropertiesPanelSnapshot,
  resetQuickPropertiesPanel,
  subscribeQuickPropertiesPanel,
} from '../src/properties/quick-properties-panel.ts';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');

function row(key, extra = {}) {
  return {
    key, group: 'entity', label: key, kind: 'text', editable: false, mixed: false,
    rawValue: 'v', value: 'v', mixedText: null, mixedHelp: null, options: [], editor: 'value', range: null,
    ...extra,
  };
}

function fullView() {
  return {
    kind: 'single',
    count: 1,
    countLabel: null,
    mixedHelp: null,
    contextLabel: 'AcDbLine',
    sections: [
      { group: 'entity', label: 'Entity', rows: [row('id'), row('type'), row('layer'), row('space')] },
      { group: 'geometry', label: 'Geometry', rows: [row('start'), row('end'), row('length'), row('radius')] },
      { group: 'display', label: 'Display', rows: [row('color'), row('linetype'), row('lineweight'), row('transparency')] },
      { group: 'bim', label: 'BIM', rows: [row('bim_name')] },
    ],
  };
}

test('quickPropertiesView keeps the common subset in section order and caps the rows', () => {
  const full = fullView();
  const quick = quickPropertiesView(full);
  assert.equal(quick.kind, 'single');
  assert.equal(quick.contextLabel, 'AcDbLine');
  const keys = quick.sections.flatMap(section => section.rows.map(item => item.key));
  assert.deepEqual(keys, ['layer', 'start', 'end', 'length', 'radius', 'color', 'linetype', 'lineweight']);
  assert.equal(keys.length, QUICK_PROPERTY_LIMIT);
  assert.equal(quick.sections.some(section => section.group === 'bim'), false);
  assert.ok(QUICK_PROPERTY_KEYS.includes('layer'));
  // Empty stays empty (no invented rows).
  const empty = { ...full, kind: 'empty', count: 0, contextLabel: null, sections: [] };
  assert.deepEqual(quickPropertiesView(empty), empty);
  // Unknown keys fall back to the first rows instead of rendering a blank body.
  const unusual = {
    ...full,
    sections: [{ group: 'entity', label: 'Entity', rows: [row('id'), row('handle'), row('status')] }],
  };
  assert.deepEqual(
    quickPropertiesView(unusual).sections.flatMap(section => section.rows.map(item => item.key)),
    ['id', 'handle', 'status'],
  );
});

test('quickPropertiesGeometry anchors the compact window clear of the right edge', () => {
  const wide = quickPropertiesGeometry(1853);
  assert.equal(wide.width, 268);
  assert.equal(wide.top, 150);
  assert.ok(wide.left > 0 && wide.left + wide.width < 1853);
  const narrow = quickPropertiesGeometry(200);
  assert.equal(narrow.width, QUICK_PROPERTIES_MIN_WIDTH);
  assert.equal(narrow.left, 12);
  assert.ok(quickPropertiesGeometry(5000).width <= QUICK_PROPERTIES_MAX_WIDTH);
  assert.equal(quickPropertiesGeometry(undefined).width, 268);
});

test('QUICKPROPERTIES opens the compact float on desktop and keeps the sheet on mobile', () => {
  assert.deepEqual(localSelectorFor('QUICKPROPERTIES', 'desktop'), { kind: 'quickProperties' });
  assert.deepEqual(localSelectorFor(' quickproperties ', 'desktop'), { kind: 'quickProperties' });
  assert.deepEqual(localSelectorFor('QUICKPROPERTIES', 'mobile'), { kind: 'properties' });
  resetQuickPropertiesPanel();
  assert.equal(quickPropertiesPanelSnapshot(), false);
  let changes = 0;
  const unsubscribe = subscribeQuickPropertiesPanel(() => { changes += 1; });
  openQuickPropertiesPanel();
  assert.equal(quickPropertiesPanelSnapshot(), true);
  openQuickPropertiesPanel();
  assert.equal(changes, 1, 'opening twice does not republish');
  closeQuickPropertiesPanel();
  assert.equal(quickPropertiesPanelSnapshot(), false);
  closeQuickPropertiesPanel();
  assert.equal(changes, 2);
  unsubscribe();
});

test('the Quick Properties float mounts through the shared properties palette and keys exist', async () => {
  const palette = await readModule('components/PropertiesPalette.tsx');
  assert.ok(palette.includes("quickPropertiesView"));
  assert.ok(palette.includes("const quick = variant === 'quick';"));
  assert.ok(palette.includes("properties--quick"));
  assert.ok(palette.includes("quick_properties.open_full"));
  assert.ok(palette.includes("if (quick && onClose) { onClose(); return; }"));
  assert.ok(palette.includes("shell.runCommand('PROPERTIESCLOSE')"));
  assert.ok(palette.includes("label={t('properties.close')}"));
  assert.equal(/[\u3400-\u9fff\uf900-\ufaff]/.test(palette), false, 'no hardcoded CJK');
  const window = await readModule('components/QuickPropertiesWindow.tsx');
  assert.ok(window.includes('container="viewport"'));
  assert.ok(window.includes('windowKey="quick-properties"'));
  assert.ok(window.includes('<PropertiesPalette variant="quick" onClose={closeQuickPropertiesPanel} />'));
  assert.ok(window.includes("import './quick-properties.css'"));
  const workspace = await readModule('components/Workspace.tsx');
  assert.ok(workspace.includes('useQuickPropertiesOpen()'));
  assert.ok(workspace.includes('{showQuickProperties ? <QuickPropertiesWindow /> : null}'));
  assert.ok(workspace.includes('!shell.mobile'));
  const app = await readModule('App.tsx');
  assert.ok(app.includes('openQuickProperties: openQuickPropertiesPanel'));
  const selectors = await readModule('commands/local-selectors.ts');
  assert.ok(selectors.includes("case 'quickProperties': openQuickProperties(); break;"));
  for (const catalog of [zh, en]) {
    for (const key of ['quick_properties.title', 'quick_properties.open_full']) {
      assert.equal(typeof catalog[key], 'string', key);
      assert.ok(catalog[key].trim().length > 0, key);
    }
  }
});
