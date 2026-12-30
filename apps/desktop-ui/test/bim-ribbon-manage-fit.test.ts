// BIM Manage ribbon width contract for the 1920px reference window.
//
// Round 22 added the Project Settings rows (project units, phasing, view
// templates, view filters, global parameters, design options, datum & scope,
// sheets, title block & dimensions) to the Manage tab; round 25 adds project
// information next to project units. This contract reads the real layout from
// the BIM stylesheet metrics and the model's item groups (each large item is
// its own group, consecutive small items share one three-row column grid) and
// runs the shared overflow predicate: 1920 must show every Manage panel and
// tool with no start/end cue, while a narrow window still pages. It also proves
// every row resolves a catalog label (zh-CN and en) and an icon-map glyph.
//
// The metrics and panel-width arithmetic are shared with
// `bim-ribbon-modify-fit.test.ts` through `helpers-bim-ribbon.ts`, so the
// Architecture Modify-panel contract and this one can never drift apart.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readCss, readModule } from './helpers.ts';
import {
  BIM_PANELS,
  bimRibbonMetrics,
  bodyOf,
  declarations,
  panelsWidth,
} from './helpers-bim-ribbon.ts';
import { BIM_RIBBON_TABS } from '../src/domains/bim/ribbon.ts';
import { offeredPanels } from '../src/ribbon/ribbon-model.ts';
import { ribbonBandOverflow } from '../src/ribbon/ribbon-overflow.ts';

function manageTab() {
  const tab = BIM_RIBBON_TABS.find(entry => entry.id === 'bim.manage');
  assert.ok(tab, 'the Manage tab is registered');
  return tab;
}

test('the Manage tab carries the five panels and the ten Project Settings rows', () => {
  const tab = manageTab();
  assert.deepEqual(
    tab.panels.map(panel => panel.id),
    ['bim.parameters', 'bim.project', 'bim.project_settings', 'bim.settings', 'bim.inquiry'],
  );
  const settings = tab.panels.find(panel => panel.id === 'bim.project_settings');
  assert.ok(settings, 'bim.manage > bim.project_settings exists');
  assert.deepEqual(
    settings.items.map(item => item.id),
    [
      'bim.units', 'bim.project_info', 'bim.phasing', 'bim.view_templates', 'bim.view_filters',
      'bim.global_parameters', 'bim.design_options', 'bim.datum_tools',
      'bim.sheets', 'bim.title_fields',
    ],
  );
  // Only units and view templates are large tiles; the other eight rows share
  // the small grid (project information and phasing share one column between
  // the two large tiles, the remaining six form a two-column grid).
  assert.deepEqual(
    settings.items.filter(item => item.large).map(item => item.id),
    ['bim.units', 'bim.view_templates'],
  );
  assert.equal(settings.items.length, 10, 'all ten Project Settings rows remain in the panel');

  // The Settings panel keeps the Dimension Style large tile and groups the
  // System Variables and Materials small rows in its one small column (the
  // three-row grid still fits both, so the panel width stays 185px).
  const settingsPanel = tab.panels.find(panel => panel.id === 'bim.settings');
  assert.ok(settingsPanel, 'bim.manage > bim.settings exists');
  assert.deepEqual(
    settingsPanel.items.map(item => item.id),
    ['bim.dimstyle', 'bim.sysvdlg', 'bim.materials'],
  );
  assert.deepEqual(
    settingsPanel.items.filter(item => item.large).map(item => item.id),
    ['bim.dimstyle'],
    'only Dimension Style is a large tile in Settings',
  );
});

test('the Manage tab fits 1920px with no overflow cue', async () => {
  const m = await bimRibbonMetrics();
  const catalog = await readCatalog('zh-CN');
  const tab = manageTab();
  const panels = offeredPanels(tab.panels, true);
  assert.equal(panels.length, 5, 'every Manage panel is offered at 1920');

  const { widths, total } = panelsWidth(panels, catalog, m);
  const byId = new Map(panels.map((panel, index) => [panel.id, widths[index]]));
  // Per-panel arithmetic at the current BIM metrics (large tile clamp 60–72px,
  // 104px small column, 2px column gap, 4px body gap, 8px panel gutters, 1px
  // panel rule):
  //   Parameters      69.5 + 4 + 60 + 16 + 1                 = 150.5
  //   Project         104 + 16 + 1                           = 121
  //   Project Settings 60 + 4 + 104 + 4 + 60 + 4 + 210 + 16 + 1 = 463
  //   (project information sits in phasing's small column, so the panel keeps
  //   the same width: 2 small rows still fit the three-row grid in one column)
  //   Settings        60 + 4 + 104 + 16 + 1                  = 185
  //   (System Variables and Materials share the one small column, 2 rows in
  //   the three-row grid, so adding Materials leaves the width unchanged)
  //   Inquiry         104 + 16                              = 120
  assert.equal(byId.get('bim.parameters'), 150.5);
  assert.equal(byId.get('bim.project'), 121);
  assert.equal(byId.get('bim.project_settings'), 463);
  assert.equal(byId.get('bim.settings'), 185);
  assert.equal(byId.get('bim.inquiry'), 120);
  assert.equal(total, 1047.5, 'Manage tab width at the current CSS metrics');
  assert.ok(total <= 1920, `Manage tab needs ${total}px at 1920`);
  // Leave real headroom for browser glyph-metric rounding: the tab uses well
  // under half the band, so CJK/label-width estimates cannot push it over.
  assert.ok(1920 - total >= 100, `Manage tab keeps margin: ${1920 - total}px`);

  const state = ribbonBandOverflow({ scrollWidth: total, bandWidth: 1920, scrollLeft: 0 });
  assert.equal(state.overflowing, false, `1920 must show every Manage panel without a cue (${total}px)`);
  assert.equal(state.start, false);
  assert.equal(state.end, false);
});

test('every Manage ribbon row resolves its icon and zh-CN/en labels', async () => {
  const source = await readModule('icons.tsx');
  const map = /const P = \{([\s\S]*?)\n\};/.exec(source);
  assert.ok(map, 'expected the icon name map in icons.tsx');
  const iconMap = map[1];
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  const panels = offeredPanels(manageTab().panels, true);
  const seen = new Set();
  for (const panel of panels) {
    assert.equal(typeof zh[panel.titleKey], 'string', `panel title ${panel.titleKey} has a zh-CN label`);
    assert.ok(zh[panel.titleKey].length > 0, `panel title ${panel.titleKey} is not empty`);
    assert.equal(typeof en[panel.titleKey], 'string', `panel title ${panel.titleKey} has an en label`);
    for (const item of panel.items) {
      assert.equal(typeof item.icon, 'string', `${item.id} carries an icon name`);
      assert.ok(item.icon.startsWith('bim'), `${item.id} keeps a BIM color glyph: ${item.icon}`);
      assert.match(iconMap, new RegExp(`\\n  ${item.icon}:`), `${item.id} icon ${item.icon} resolves in the icon map`);
      const zhLabel = item.label ?? zh[item.labelKey];
      const enLabel = item.label ?? en[item.labelKey];
      assert.equal(typeof zhLabel, 'string', `${item.id} has a zh-CN label (${item.labelKey})`);
      assert.ok(zhLabel.length > 0, `${item.id} zh-CN label is not empty`);
      assert.equal(typeof enLabel, 'string', `${item.id} has an en label (${item.labelKey})`);
      assert.ok(enLabel.length > 0, `${item.id} en label is not empty`);
      assert.equal(seen.has(item.id), false, `${item.id} appears once on the Manage tab`);
      seen.add(item.id);
    }
  }
});

test('a narrow window still overflows the Manage tab and pages with the shared cues', async () => {
  const m = await bimRibbonMetrics();
  const catalog = await readCatalog('zh-CN');
  const panels = offeredPanels(manageTab().panels, true);
  const { total } = panelsWidth(panels, catalog, m);
  const band = 800;
  const narrow = ribbonBandOverflow({ scrollWidth: total, bandWidth: band, scrollLeft: 0 });
  assert.equal(narrow.overflowing, true);
  assert.equal(narrow.start, false);
  assert.equal(narrow.end, true);
  const hidden = total - band;
  const paged = ribbonBandOverflow({ scrollWidth: total, bandWidth: band, scrollLeft: hidden });
  assert.equal(paged.start, true);
  assert.equal(paged.end, false);
  // Overflow is still a horizontal scroller in the shared stylesheet, and the
  // BIM scope does not switch it off.
  const base = await readCss();
  assert.match(base, /\.ribbon__panels\s*\{[^}]*overflow-x:\s*auto;/);
  assert.equal(declarations(bodyOf(m.css, BIM_PANELS)).has('overflow-x'), false);
});
