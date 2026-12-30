// BIM ribbon width/overflow/catalog contract for every tab at the 1920px
// reference window.
//
// `bim-ribbon-modify-fit.test.ts` owns the Architecture Modify panel and
// `bim-ribbon-manage-fit.test.ts` owns the Manage tab (which another round
// extends with the Project Information row). This suite covers the remaining
// BIM tabs with the same arithmetic from `helpers-bim-ribbon.ts`: each panel's
// large tiles are independent clamped groups, consecutive small items share
// three-row 104px columns, and the strip adds its own padding and panel rules.
//
// The Architecture tab carries seven panels and eleven large tiles; at the
// shared 60px tile minimum it measured 1874px (zh-CN) / 1898px (en), leaving
// only 22px of slack in English. Its tab-scoped CSS override lowers only that
// tab's large-tile minimum to 50px (1764px / 1808px), while the base 60px
// metric still drives the Modify/Manage contracts. The Manage tab is skipped
// here on purpose: its width assertions live in its own suite so adding the
// Project Information row does not collide with this audit.
//
// Every other BIM row is checked for a resolvable icon, zh-CN/en label and
// panel title, a unique id inside its tab, and a label with no command token
// repeated in a parenthetical suffix (the command stays in the hint).
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import {
  BIM_RIBBON_CSS,
  BIM_SCOPE,
  bimRibbonMetrics,
  bimTabLargeButtonSelector,
  bimTabRibbonMetrics,
  labelOf,
  panelsWidth,
  rules,
} from './helpers-bim-ribbon.ts';
import { BIM_RIBBON_TABS } from '../src/domains/bim/ribbon.ts';
import { offeredPanels } from '../src/ribbon/ribbon-model.ts';
import { ribbonBandOverflow } from '../src/ribbon/ribbon-overflow.ts';

const EXPECTED_TABS = [
  'bim.file',
  'bim.architecture',
  'bim.structure',
  'bim.steel',
  'bim.precast',
  'bim.systems',
  'bim.insert',
  'bim.annotate',
  'bim.analyze',
  'bim.massing',
  'bim.collaborate',
  'bim.view',
  'bim.manage',
  'bim.addins',
];

// Current totals at the 1920px reference width (zh-CN / en). `bim.manage` is
// deliberately absent: its fit contract and exact totals belong to
// `bim-ribbon-manage-fit.test.ts` (Project Information row added there).
const EXPECTED_TOTALS = {
  'bim.file': { zh: 1008.0, en: 1021.45 },
  'bim.architecture': { zh: 1764.0, en: 1808.0 },
  'bim.structure': { zh: 1250.0, en: 1262.0 },
  'bim.steel': { zh: 772.0, en: 784.0 },
  'bim.precast': { zh: 315.0, en: 363.0 },
  'bim.systems': { zh: 756.5, en: 771.0 },
  'bim.insert': { zh: 823.3, en: 861.6 },
  'bim.annotate': { zh: 1145.0, en: 1181.0 },
  'bim.analyze': { zh: 562.3, en: 576.6 },
  'bim.massing': { zh: 677.5, en: 692.0 },
  'bim.collaborate': { zh: 542.0, en: 556.6 },
  'bim.view': { zh: 1511.0, en: 1549.6 },
  'bim.addins': { zh: 96.0, en: 96.0 },
};

function nonManageTabs() {
  return BIM_RIBBON_TABS.filter(tab => tab.id !== 'bim.manage');
}

test('the BIM ribbon registers the fourteen reference tabs in order', () => {
  assert.deepEqual(BIM_RIBBON_TABS.map(tab => tab.id), EXPECTED_TABS);
});

test('every non-Manage BIM tab fits 1920px with a 100px margin and no overflow cue', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  for (const tab of nonManageTabs()) {
    const m = await bimTabRibbonMetrics(tab.id);
    const panels = offeredPanels(tab.panels, true);
    assert.ok(panels.length > 0, `${tab.id} offers at least one panel`);
    const expected = EXPECTED_TOTALS[tab.id];
    assert.ok(expected, `${tab.id} has a recorded width expectation`);
    for (const [locale, catalog] of [['zh-CN', zh], ['en', en]]) {
      const { total } = panelsWidth(panels, catalog, m);
      const wanted = locale === 'zh-CN' ? expected.zh : expected.en;
      assert.ok(
        Math.abs(total - wanted) <= 0.05,
        `${tab.id} ${locale} width moved: ${total}px (expected ${wanted}px)`,
      );
      assert.ok(total <= 1920, `${tab.id} ${locale} needs ${total}px at 1920`);
      assert.ok(1920 - total >= 100, `${tab.id} ${locale} keeps only ${1920 - total}px of margin`);
      const state = ribbonBandOverflow({ scrollWidth: total, bandWidth: 1920, scrollLeft: 0 });
      assert.equal(state.overflowing, false, `${tab.id} ${locale} must show every panel without a cue (${total}px)`);
      assert.equal(state.start, false);
      assert.equal(state.end, false);
    }
  }
});

test('the Architecture tile override is tab-scoped and leaves the base metrics intact', async () => {
  const base = await bimRibbonMetrics();
  assert.equal(base.largeMin, 60, 'the base BIM large-tile minimum stays 60px');
  const architecture = await bimTabRibbonMetrics('bim.architecture');
  assert.equal(architecture.largeMin, 50, 'Architecture uses its 50px tile minimum');
  for (const tab of BIM_RIBBON_TABS) {
    if (tab.id === 'bim.architecture') continue;
    const tabMetrics = await bimTabRibbonMetrics(tab.id);
    assert.equal(tabMetrics.largeMin, base.largeMin, `${tab.id} keeps the base large-tile minimum`);
  }
  const css = await readModule(BIM_RIBBON_CSS);
  const selector = bimTabLargeButtonSelector('bim.architecture');
  const override = rules(css).find(entry => entry.selector === selector);
  assert.ok(override, `missing Architecture tile override rule: ${selector}`);
  assert.ok(override.selector.startsWith(BIM_SCOPE), `Architecture override stays in the BIM scope: ${selector}`);
  assert.match(override.body, /min-width:\s*50px/);
});

test('every non-Manage BIM row resolves its icon, zh-CN/en label and unique id', async () => {
  const source = await readModule('icons.tsx');
  const map = /const P = \{([\s\S]*?)\n\};/.exec(source);
  assert.ok(map, 'expected the icon name map in icons.tsx');
  const iconMap = map[1];
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  for (const tab of nonManageTabs()) {
    const seen = new Set();
    for (const panel of offeredPanels(tab.panels, true)) {
      for (const [locale, catalog] of [['zh-CN', zh], ['en', en]]) {
        assert.equal(typeof catalog[panel.titleKey], 'string', `${tab.id} panel ${panel.id} ${locale} title key ${panel.titleKey}`);
        assert.ok(catalog[panel.titleKey].length > 0, `${tab.id} panel ${panel.id} ${locale} title is not empty`);
      }
      for (const item of panel.items) {
        assert.equal(typeof item.icon, 'string', `${tab.id} ${item.id} carries an icon name`);
        if (tab.id === 'bim.file') {
          // File reuses the shared application panels, whose glyphs are the
          // drafting icon set rather than the BIM colour set.
          assert.match(iconMap, new RegExp(`\\n  ${item.icon}:`), `${tab.id} ${item.id} icon ${item.icon} resolves`);
        } else {
          assert.ok(item.icon.startsWith('bim'), `${tab.id} ${item.id} keeps a BIM color glyph: ${item.icon}`);
          assert.match(iconMap, new RegExp(`\\n  ${item.icon}:`), `${tab.id} ${item.id} icon ${item.icon} resolves`);
        }
        const zhLabel = labelOf(item, zh);
        const enLabel = labelOf(item, en);
        assert.equal(typeof zhLabel, 'string', `${tab.id} ${item.id} has a zh-CN label (${item.labelKey})`);
        assert.ok(zhLabel.length > 0, `${tab.id} ${item.id} zh-CN label is not empty`);
        assert.equal(typeof enLabel, 'string', `${tab.id} ${item.id} has an en label (${item.labelKey})`);
        assert.ok(enLabel.length > 0, `${tab.id} ${item.id} en label is not empty`);
        assert.equal(seen.has(item.id), false, `${tab.id} lists ${item.id} more than once`);
        seen.add(item.id);
      }
    }
  }
});

test('BIM ribbon labels keep command tokens out of parenthetical suffixes', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  // Command tokens are ASCII uppercase (BLOCK? included); descriptive
  // parentheticals such as 墙（按面） are not command repeats.
  const commandSuffix = /[（(]\s*[A-Z][A-Z0-9?]*\s*[）)]/;
  for (const tab of nonManageTabs()) {
    for (const panel of offeredPanels(tab.panels, true)) {
      for (const item of panel.items) {
        for (const [locale, catalog] of [['zh-CN', zh], ['en', en]]) {
          const label = labelOf(item, catalog);
          assert.doesNotMatch(
            label,
            commandSuffix,
            `${tab.id} ${item.id} ${locale} label repeats a command in parentheses: ${label}`,
          );
        }
      }
    }
  }
});
