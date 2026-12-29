// Mechanical Help Center (rounds 21 and 25).
//
// The catalog is checked against the real command/action-bearing ribbon and
// menu rows, the session store, the Help menu row and the shell action are
// pinned, and the window itself is source-checked because this suite runs plain
// Node with no DOM. Run goes through the shared shell (`runCommand` behind
// `canCommand`, `runAction` for chrome-local actions) and closes the window.
// Round 25 added the `draw.kind.*` hintKey naming fallback; round 26 extends
// the same `labelKey + '.hint'` candidate to every row while still hiding a
// candidate the real catalog does not carry.
// Round 272 moved the hint-fallback and dialog/F1/stylesheet tests to sibling
// suites without changing any test name or assertion.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { readCatalog, readModule } from './helpers.ts';
import {
  MECHANICAL_RIBBON_TABS,
  MECHANICAL_SIMPLIFIED_RIBBON_TABS_BY_KIND,
} from '../src/domains/mechanical/ribbon.ts';
import { MECHANICAL_MENU } from '../src/domains/mechanical/menu.ts';
import {
  MECHANICAL_HELP_ALL,
  MECHANICAL_HELP_CATEGORIES,
  MECHANICAL_HELP_ENTRIES,
  filterMechanicalHelpEntries,
  mechanicalHelpCategoryGroups,
  mechanicalHelpEntryEnabled,
  mechanicalHelpEntryFor,
  mechanicalHelpEntryMatches,
  mechanicalHelpHintText,
} from '../src/domains/mechanical/mechanical-help.ts';
import {
  closeHelpCenter,
  helpCenterSnapshot,
  openHelpCenter,
  resetHelpCenter,
  subscribeHelpCenter,
  toggleHelpCenter,
} from '../src/domains/mechanical/help-center-store.ts';
import { SHELL_ACTIONS } from '../src/ribbon/actions.ts';
import { BRAND_OR_DEV_COPY, HELP_KEYS, catalogs, expectedEntries, localizer, physicalLines } from "./entries-exactly-real.ts";

test('the mechanical Help menu adds Search commands, keeps Help Center and About, and reuses the search action', async () => {
  const helpTab = MECHANICAL_MENU.find(tab => tab.id === 'mechanical.menu.help');
  assert.ok(helpTab, 'the mechanical Help menu exists');
  const panel = helpTab.panels.find(entry => entry.id === 'mechanical.menu.help_app');
  assert.ok(panel, 'the Help menu app panel exists');
  assert.deepEqual(panel.items.map(item => item.id), [
    'mechanical.menu.help_search',
    'mechanical.menu.help_center',
    'mechanical.menu.about',
  ]);
  const search = panel.items[0];
  assert.equal(search.labelKey, 'infocenter.search_label');
  assert.equal(search.icon, 'search');
  assert.equal(search.action, SHELL_ACTIONS.conceptSearch);
  assert.equal(search.action, 'conceptSearch');
  assert.equal(search.command, undefined);
  assert.equal(search.pendingKey, undefined, 'the row is a real action, not a pending placeholder');

  const row = panel.items[1];
  assert.equal(row.labelKey, 'mechanical.menu.help_center');
  assert.equal(row.icon, 'info');
  assert.equal(row.action, SHELL_ACTIONS.helpCenter);
  assert.equal(row.action, 'helpCenter');
  assert.equal(row.command, undefined);
  assert.equal(row.pendingKey, undefined, 'the row is a real action, not a pending placeholder');
  const about = panel.items[2];
  assert.equal(about.labelKey, 'file.about');
  assert.equal(about.action, SHELL_ACTIONS.about);
  assert.equal(about.command, undefined);

  const { en, zh } = await catalogs();
  assert.equal(en['infocenter.search_label'], 'Search commands');
  assert.equal(zh['infocenter.search_label'], '搜索命令');
  assert.equal(en['mechanical.menu.help_center'], 'Help Center');
  assert.equal(zh['mechanical.menu.help_center'], '帮助中心');

  const actions = await readModule('ribbon/actions.ts');
  assert.ok(actions.includes("conceptSearch: 'conceptSearch'"));
  assert.equal((actions.match(/conceptSearch\s*:/g) ?? []).length, 1,
    'the search row reuses the one existing action token');
  assert.ok(actions.includes("helpCenter: 'helpCenter'"));
  const shellValue = await readModule('shell/shell-value.ts');
  assert.ok(shellValue.includes(
    "import { toggleHelpCenter } from '../domains/mechanical/help-center-store.ts';",
  ));
  assert.ok(shellValue.includes("else if (action === 'helpCenter') toggleHelpCenter();"));
  assert.ok(shellValue.includes(
    "import { focusInfoCenterSearch } from '../components/InfoCenter.tsx';",
  ));
  const searchStart = shellValue.indexOf("else if (action === 'conceptSearch')");
  const searchEnd = shellValue.indexOf('// Suspend the CAD pointer lane', searchStart);
  assert.ok(searchStart > 0 && searchEnd > searchStart, 'the conceptSearch branch exists');
  const searchBranch = shellValue.slice(searchStart, searchEnd);
  assert.ok(searchBranch.includes('focusInfoCenterSearch();'),
    'the search action focuses InfoCenter immediately');
  assert.ok(searchBranch.includes('setTimeout(() => { focusInfoCenterSearch(); }, 0);'),
    'it focuses again after RibbonMenuBar closeAll(true) restores focus to the trigger');
  assert.equal(
    (searchBranch.match(/focusInfoCenterSearch\(\)/g) ?? []).length,
    2,
    'only the immediate and the deferred focus calls exist',
  );
  assert.equal(searchBranch.includes('helpCenter'), false,
    'Search commands focuses InfoCenter and never opens the Help Center');
  for (const forbidden of [
    'invoke(',
    "'cad_command'",
    'submitCommand',
    'runCommand',
    'localStorage',
    'sessionStorage',
    'indexedDB',
  ]) {
    assert.equal(
      searchBranch.includes(forbidden),
      false,
      `Search commands must not reference ${forbidden}`,
    );
  }
  const infoCenter = await readModule('components/InfoCenter.tsx');
  assert.ok(infoCenter.includes('export function focusInfoCenterSearch(): boolean'));
  assert.ok(infoCenter.includes('input.focus();'));
  assert.ok(infoCenter.includes('input.select();'));
});

test('the Help Center copy is bilingual, catalog-backed and resolves every row label', async () => {
  const { en, zh } = await catalogs();
  for (const [locale, catalog] of [['en', en], ['zh-CN', zh]] as const) {
    for (const key of HELP_KEYS) {
      assert.equal(typeof catalog[key], 'string', `${locale} is missing ${key}`);
      assert.ok(catalog[key].trim().length > 0, `${locale} ${key} is empty`);
      assert.doesNotMatch(catalog[key], BRAND_OR_DEV_COPY, `${locale} ${key}`);
    }
    for (const category of MECHANICAL_HELP_CATEGORIES) {
      assert.equal(typeof catalog[category.labelKey], 'string',
        `${locale} is missing ${category.labelKey}`);
      assert.doesNotMatch(catalog[category.labelKey], BRAND_OR_DEV_COPY);
    }
    for (const entry of MECHANICAL_HELP_ENTRIES) {
      assert.equal(typeof catalog[entry.labelKey], 'string',
        `${locale} is missing ${entry.labelKey}`);
      const hint = mechanicalHelpHintText(localizer(catalog), entry);
      if (hint !== null) {
        assert.equal(typeof catalog[entry.hintKey as string], 'string',
          `${locale} is missing the visible hint ${entry.hintKey}`);
        assert.ok(hint.trim().length > 0, `${locale} hint ${entry.hintKey} is empty`);
        assert.doesNotMatch(hint, BRAND_OR_DEV_COPY, `${locale} hint ${entry.hintKey}`);
      }
    }
  }
  assert.equal(en['mechanical.help.title'], 'Help Center');
  assert.equal(zh['mechanical.help.title'], '帮助中心');
  assert.equal(en['mechanical.help.search'], 'Search commands');
  assert.equal(zh['mechanical.help.search'], '搜索命令');
  assert.equal(en['mechanical.help.empty'], 'No commands match your search.');
  assert.equal(zh['mechanical.help.empty'], '没有匹配的命令。');
  assert.equal(en['mechanical.help.run'], 'Run');
  assert.equal(zh['mechanical.help.run'], '运行');
});

test('the new Help Center files stay under the 1000-line code ceiling', async () => {
  for (const file of [
    'domains/mechanical/mechanical-help.ts',
    'domains/mechanical/help-center-store.ts',
    'domains/mechanical/help-shortcut.ts',
    'domains/mechanical/menu.ts',
    'domains/mechanical/MechanicalHelpCenter.tsx',
    'domains/mechanical/mechanical-help-center.css',
  ]) {
    const source = await readModule(file);
    assert.ok(physicalLines(source) <= 1000, `${file} has ${physicalLines(source)} lines`);
  }
  const suite = await readFile(new URL(import.meta.url), 'utf8');
  assert.ok(physicalLines(suite) <= 1000, `the suite has ${physicalLines(suite)} lines`);
});
