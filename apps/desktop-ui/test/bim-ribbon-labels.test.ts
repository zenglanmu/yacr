// BIM Manage ribbon small-button labels: concise official-style copy with the
// command name kept in the hint, not repeated in parentheses inside the label.
//
// These four catalog keys are shared with other ribbons and menus, so the
// shortened text is pinned in both locales and the old command-suffixed labels
// must not survive anywhere in either catalog. The Manage fit arithmetic stays
// in `bim-ribbon-manage-fit.test.ts`; here we also prove the shorter copy does
// not make the panel wider and that both locales still fit 1920.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog } from './helpers.ts';
import { BIM_RIBBON_TABS } from '../src/domains/bim/ribbon.ts';
import { offeredPanels } from '../src/ribbon/ribbon-model.ts';
import { bimRibbonMetrics, labelWidth, panelsWidth } from './helpers-bim-ribbon.ts';

const EXPECTED = {
  'draw.kind.purge': { zh: '清理未使用项', en: 'Purge Unused', command: 'PURGE' },
  'draw.kind.sysvdlg': { zh: '系统变量', en: 'System Variables', command: 'SYSVDLG' },
  'draw.kind.block_list': { zh: '块定义列表', en: 'Block List', command: 'BLOCK?' },
  'draw.kind.dimstyle': { zh: '标注样式', en: 'Dimension Style', command: 'DIMSTYLE' },
};

const OLD = {
  'draw.kind.purge': {
    zh: '清理未使用命名对象 (PURGE)',
    en: 'Purge Unused Named Objects (PURGE)',
  },
  'draw.kind.sysvdlg': {
    zh: '系统变量（SYSVDLG）',
    en: 'System Variables (SYSVDLG)',
  },
  'draw.kind.block_list': {
    zh: '列出块定义（BLOCK?）',
    en: 'List block definitions (BLOCK?)',
  },
  'draw.kind.dimstyle': {
    zh: '标注样式（DIMSTYLE）',
    en: 'Dimension style (DIMSTYLE)',
  },
};

const HINT_COMMANDS = {
  'draw.kind.sysvdlg': 'SYSVDLG',
  'draw.kind.block_list': 'BLOCK?',
  'draw.kind.dimstyle': 'DIMSTYLE',
};

function manageTab() {
  const tab = BIM_RIBBON_TABS.find(entry => entry.id === 'bim.manage');
  assert.ok(tab, 'the Manage tab is registered');
  return tab;
}

test('the four Manage ribbon labels use concise zh-CN/en copy without command names', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  for (const [key, expected] of Object.entries(EXPECTED)) {
    assert.equal(zh[key], expected.zh, `${key} zh-CN`);
    assert.equal(en[key], expected.en, `${key} en`);
    for (const [locale, catalog] of [['zh-CN', zh], ['en', en]]) {
      const oldKey = locale === 'zh-CN' ? 'zh' : 'en';
      const value = catalog[key];
      assert.equal(value.includes(expected.command), false, `${locale} ${key} repeats ${expected.command}: ${value}`);
      assert.doesNotMatch(value, /[()（）]/, `${locale} ${key} keeps a parenthetical: ${value}`);
      assert.notEqual(value, OLD[key][oldKey], `${locale} ${key} still uses the old label`);
    }
  }
});

test('the old command-suffixed labels are gone from both catalogs', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  for (const key of Object.keys(EXPECTED)) {
    assert.equal(Object.values(zh).includes(OLD[key].zh), false, `old zh-CN label survives: ${OLD[key].zh}`);
    assert.equal(Object.values(en).includes(OLD[key].en), false, `old en label survives: ${OLD[key].en}`);
  }
});

test('the command prompt stays available in the hint copy', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  for (const [key, command] of Object.entries(HINT_COMMANDS)) {
    for (const [locale, catalog] of [['zh-CN', zh], ['en', en]]) {
      const hint = catalog[`${key}.hint`];
      assert.equal(typeof hint, 'string', `${locale} missing ${key}.hint`);
      assert.ok(hint.includes(command), `${locale} ${key}.hint keeps ${command}: ${hint}`);
    }
  }
});

test('the shortened labels are narrower and the Manage tab still fits 1920 in both locales', async () => {
  const m = await bimRibbonMetrics();
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  const panels = offeredPanels(manageTab().panels, true);
  const labelKeys = panels.flatMap(panel => panel.items.map(item => item.labelKey));
  for (const key of Object.keys(EXPECTED)) {
    assert.ok(labelKeys.includes(key), `Manage tab still renders ${key}`);
    const fontSize = key === 'draw.kind.dimstyle' ? m.largeFont : m.smallFont;
    for (const [locale, catalog] of [['zh-CN', zh], ['en', en]]) {
      const oldKey = locale === 'zh-CN' ? 'zh' : 'en';
      const newer = labelWidth(catalog[key], fontSize);
      const older = labelWidth(OLD[key][oldKey], fontSize);
      assert.ok(newer < older, `${locale} ${key} is shorter: ${newer}px < ${older}px`);
    }
  }
  for (const [locale, catalog] of [['zh-CN', zh], ['en', en]]) {
    const { total } = panelsWidth(panels, catalog, m);
    assert.ok(total <= 1920, `${locale} Manage tab needs ${total}px at 1920`);
    assert.ok(1920 - total >= 100, `${locale} Manage tab keeps margin: ${1920 - total}px`);
  }
  assert.equal(panelsWidth(panels, zh, m).total, 1047.5, 'zh-CN Manage width after the shorter Dimension Style tile');
});
