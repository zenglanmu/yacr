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

test('the Quick Properties header: grip, Object Type, local Customize, open full, close, no title row', async () => {
  const palette = await readModule('components/PropertiesPalette.tsx');
  const headerStart = palette.indexOf('<header className="palette__head">');
  assert.ok(headerStart > 0, 'the header keeps the palette__head drag-handle class');
  const headerEnd = palette.indexOf('</header>', headerStart);
  const header = palette.slice(headerStart, headerEnd);
  const quickStart = header.indexOf('{quick ? (');
  const quickEnd = header.indexOf(') : (', quickStart);
  assert.ok(quickStart > 0 && quickEnd > quickStart, 'the quick header branch exists');
  const quickHead = header.slice(quickStart, quickEnd);
  const fullHead = header.slice(quickEnd);
  // No visible "Quick Properties" title row in the quick header; the section's
  // aria-label and the floating window name carry the accessible name.
  assert.equal(quickHead.includes('<h2>'), false, 'the quick header has no title text row');
  assert.equal(quickHead.includes("t('quick_properties.title')"), false, 'no title text in the quick header');
  // Drag grip is visual chrome, not a control; the header stays draggable.
  assert.ok(quickHead.includes('properties__quick-grip'));
  assert.ok(quickHead.includes('aria-hidden="true"'));
  // Object Type is a read-only combobox display of the real context label, with
  // no fake dropdown affordances.
  const outputStart = quickHead.indexOf('<output');
  const outputEnd = quickHead.indexOf('</output>', outputStart);
  assert.ok(outputStart > 0 && outputEnd > outputStart);
  const strip = quickHead.slice(outputStart, outputEnd);
  assert.ok(strip.includes('role="combobox"'));
  assert.ok(strip.includes('aria-readonly="true"'));
  assert.ok(strip.includes("t('properties.topbar.object_type')"));
  assert.ok(strip.includes('{contextLabel}'));
  assert.equal(strip.includes('<option'), false);
  assert.equal(strip.includes('<select'), false);
  assert.equal(strip.includes('onClick'), false);
  assert.equal(strip.includes('chevronDown'), false);
  assert.equal(strip.includes('aria-haspopup'), false);
  // Customize is a real enabled icon button opening the Quick Properties
  // customization dialog; the header carries no extra text or Open Properties.
  const cuiStart = quickHead.indexOf('properties__cui');
  const closeAt = quickHead.indexOf("t('properties.close')");
  assert.ok(cuiStart > 0 && closeAt > cuiStart, 'Customize precedes Close');
  const cui = quickHead.slice(cuiStart, closeAt);
  assert.equal(cui.includes('disabled'), false, 'Customize is enabled');
  assert.equal(cui.includes('data-pending'), false, 'Customize is not pending');
  assert.ok(cui.includes('icon="launcher"'));
  assert.ok(cui.includes("aria-label={t('quick_properties.customize')}"));
  assert.ok(cui.includes("title={t('quick_properties.customize')}"));
  assert.ok(cui.includes('onClick={() => setQuickCustomizeOpen(true)}'));
  assert.equal(cui.includes('customize_short'), false, 'Customize is icon-only');
  assert.equal(quickHead.includes('quick_properties.open_full'), false,
    'Open Properties stays out of the header');
  assert.ok(quickHead.includes('aria-label={t(\'quick_properties.customize\')}'));
  assert.ok(palette.includes(
    '<QuickPropertiesCustomizeDialog onClose={() => setQuickCustomizeOpen(false)} />',
  ));
  // Close stays a real control.
  assert.ok(quickHead.includes("label={t('properties.close')}"));
  assert.ok(quickHead.includes('onClick={closePalette}'));
  // Open Properties is an unobtrusive extra entry below the body, not a header
  // control that could be mistaken for a standard palette button.
  const extraAt = palette.indexOf('properties__quick-extra');
  assert.ok(extraAt > 0);
  const extraEnd = palette.indexOf('</section>', extraAt);
  const extra = palette.slice(extraAt, extraEnd);
  assert.ok(extra.includes("t('quick_properties.open_full')"));
  assert.ok(extra.includes("onClick={() => { onClose?.(); shell.runCommand('PROPERTIES'); }}"));
  assert.equal(quickHead.includes('properties__quick-extra'), false);
  const closeFnStart = palette.indexOf('function closePalette()');
  assert.ok(closeFnStart > 0);
  const closeFnEnd = palette.indexOf('\n  }\n', closeFnStart);
  const closeFn = palette.slice(closeFnStart, closeFnEnd);
  assert.ok(closeFn.includes('if (quick && onClose) { onClose(); return; }'));
  assert.ok(closeFn.includes("shell.runCommand('PROPERTIESCLOSE')"));
  // The full Properties header is unchanged: Properties title + close only.
  assert.ok(fullHead.includes("<h2><Icon name=\"properties\" size={15} />{t('properties.panel')}</h2>"));
  assert.ok(fullHead.includes("label={t('properties.close')}"));
  assert.equal(fullHead.includes('quick_properties.'), false, 'full header keeps no quick controls');
  // Quick folds Object Type into the header, so the full topbar is gated out
  // (no duplicate Object Type read-only display).
  const topbarAt = palette.indexOf('<div className="properties__topbar">');
  assert.ok(topbarAt > 0);
  const gate = palette.lastIndexOf('{!quick ? (', topbarAt);
  assert.ok(gate > 0 && topbarAt - gate < 160, 'the topbar renders in the full variant only');
  for (const catalog of [zh, en]) {
    for (const key of ['quick_properties.customize']) {
      assert.equal(typeof catalog[key], 'string', key);
      assert.ok(catalog[key].trim().length > 0, key);
    }
  }
});
