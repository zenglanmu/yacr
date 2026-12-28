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

const HELP_KEYS = [
  'mechanical.menu.help_center',
  'mechanical.help.title',
  'mechanical.help.categories',
  'mechanical.help.category.all',
  'mechanical.help.search',
  'mechanical.help.search_placeholder',
  'mechanical.help.results',
  'mechanical.help.empty',
  'mechanical.help.run',
];

const BRAND_OR_DEV_COPY = /SolidWorks|Dassault|SketchUp|Revit|AutoCAD|2026|2027|未建模|尚未实现|not modelled|not modeled|not implemented|\bADR\b|\bcontract\b|\bstub\b|(?<!\.)\bpending\b/i;

function physicalLines(text: string): number {
  return text.endsWith('\n') ? text.slice(0, -1).split('\n').length : text.split('\n').length;
}

function localizer(catalog: Record<string, string>): (key: string) => string {
  return key => catalog[key] ?? key;
}

async function catalogs(): Promise<{ en: Record<string, string>; zh: Record<string, string> }> {
  return {
    en: await readCatalog('en') as Record<string, string>,
    zh: await readCatalog('zh-CN') as Record<string, string>,
  };
}

function expectedEntries() {
  const entries: Array<{
    id: string;
    labelKey: string;
    icon: string;
    hintKey: string | null;
    explicitHint: boolean;
    kind: string;
    value: string;
    category: string;
  }> = [];
  const seen = new Set<string>();
  const visitItem = (item: any, category: string) => {
    if (item.pendingKey === undefined) {
      let kind: 'command' | 'action' | null = null;
      let value = '';
      if (typeof item.command === 'string' && item.command.trim() !== '') {
        kind = 'command';
        value = item.command.trim().toUpperCase();
      } else if (typeof item.action === 'string' && item.action.trim() !== '') {
        kind = 'action';
        value = item.action.trim();
      }
      if (kind !== null) {
        const key = `${kind}:${value}`;
        if (!seen.has(key)) {
          seen.add(key);
          const explicitHint = typeof item.hintKey === 'string' && item.hintKey.trim().length > 0
            ? item.hintKey.trim()
            : null;
          entries.push({
            id: item.id,
            labelKey: item.labelKey,
            icon: item.icon,
            hintKey: explicitHint ?? (
              item.labelKey.endsWith('.hint') ? item.labelKey : `${item.labelKey}.hint`
            ),
            explicitHint: explicitHint !== null,
            kind,
            value,
            category,
          });
        }
      }
    }
    for (const variant of item.variants ?? []) visitItem(variant, category);
  };
  for (const tab of [
    ...MECHANICAL_RIBBON_TABS,
    ...(['part', 'assembly', 'drawing'] as const).flatMap(
      kind => [...MECHANICAL_SIMPLIFIED_RIBBON_TABS_BY_KIND[kind]],
    ),
    ...MECHANICAL_MENU,
  ]) {
    for (const panel of tab.panels) {
      for (const item of panel.items) {
        visitItem(item, tab.labelKey);
      }
    }
  }
  return entries;
}

test('help entries are exactly the real deduplicated command and action rows', () => {
  const expected = expectedEntries();
  assert.ok(expected.length >= 80, `expected the real mechanical catalog, got ${expected.length}`);
  assert.equal(expected.length, 178, 'the real catalog stays at 178 rows');
  assert.equal(MECHANICAL_HELP_ENTRIES.length, 178, 'the exported catalog keeps all 178 rows');
  const projected = MECHANICAL_HELP_ENTRIES.map(entry => ({
    id: entry.id,
    labelKey: entry.labelKey,
    icon: entry.icon,
    hintKey: entry.hintKey,
    kind: entry.kind,
    value: entry.kind === 'command' ? entry.command : entry.action,
    category: entry.category,
  }));
  assert.deepEqual(
    projected,
    expected.map(entry => ({
      id: entry.id,
      labelKey: entry.labelKey,
      icon: entry.icon,
      hintKey: entry.hintKey,
      kind: entry.kind,
      value: entry.value,
      category: entry.category,
    })),
    'the catalog adds no invented row and keeps the first occurrence',
  );

  const seen = new Set<string>();
  for (const entry of MECHANICAL_HELP_ENTRIES) {
    const value = entry.kind === 'command' ? entry.command : entry.action;
    const key = `${entry.kind}:${value}`;
    assert.equal(seen.has(key), false, `${key} appears once`);
    seen.add(key);
    assert.ok(entry.id.length > 0);
    assert.ok(entry.labelKey.length > 0);
    assert.ok(entry.icon.length > 0);
    assert.ok(
      entry.hintKey === null || entry.hintKey.length > 0,
      'hintKey is either a catalog key/candidate or null',
    );
    assert.ok(entry.category.length > 0);
    assert.ok(entry.search.includes(entry.id.toLowerCase()), 'the row id is searchable');
    assert.ok(entry.search.includes(entry.labelKey.toLowerCase()), 'the label key is searchable');
    assert.ok(entry.search.includes(value.toLowerCase()), 'the dispatch token is searchable');
    assert.ok(['command', 'action'].includes(entry.kind));
    assert.match(value, /^[A-Za-z0-9][A-Za-z0-9 .-]*$/);
  }

  const commands = MECHANICAL_HELP_ENTRIES.filter(entry => entry.kind === 'command');
  const actions = MECHANICAL_HELP_ENTRIES.filter(entry => entry.kind === 'action');
  assert.ok(commands.length >= 1);
  assert.ok(actions.length >= 1);

  const line = mechanicalHelpEntryFor('command', ' line ');
  assert.ok(line, 'lookup canonicalizes the command token');
  assert.equal(line.kind, 'command');
  assert.equal(line.kind === 'command' ? line.command : '', 'LINE');
  assert.equal(line.id, 'mechanical.line', 'the ribbon row wins over the menu row');
  assert.equal(line.labelKey, 'draw.kind.line');
  assert.equal(line.icon, 'line');
  assert.equal(
    line.hintKey,
    'draw.kind.line.hint',
    'a draw.kind label without a source hintKey yields the catalog naming candidate',
  );
  assert.equal(line.category, 'mechanical.tab.sketch');
  assert.equal(mechanicalHelpEntryFor('action', 'line'), null, 'dispatch kinds do not cross');
  assert.equal(
    MECHANICAL_HELP_ENTRIES.filter(entry => entry.kind === 'command' && entry.command === 'LINE').length,
    1,
    'the shared LINE row appears once',
  );
  const sketch = mechanicalHelpEntryFor('command', 'SKETCH');
  assert.ok(sketch, 'the simplified-only SKETCH command is a real row');
  assert.equal(sketch.id, 'mechanical.basic.sketch');
  assert.equal(sketch.labelKey, 'draw.kind.sketch');
  assert.equal(sketch.icon, 'spline');
  assert.equal(sketch.hintKey, 'draw.kind.sketch.hint');
  assert.equal(sketch.category, 'mechanical.tab.basic_modeling_tools');

  const materials = MECHANICAL_HELP_ENTRIES
    .filter(entry => entry.kind === 'command' && entry.command === 'MATERIALS');
  assert.equal(materials.length, 1, 'the shared MATERIALS command appears once');
  assert.equal(materials[0].id, 'mechanical.material', 'the first ribbon row wins');
  assert.equal(materials[0].icon, 'palette');

  const extrude = mechanicalHelpEntryFor('command', 'EXTRUDE');
  assert.ok(extrude, 'EXTRUDE is a real row');
  assert.equal(extrude.id, 'mechanical.extrude');
  assert.equal(extrude.hintKey, 'draw.kind.extrude.hint', 'the first occurrence supplies hintKey');
  const standardView = mechanicalHelpEntryFor('command', 'DRAWVIEW STANDARD');
  assert.ok(standardView, 'the standard three-view command is a real row');
  assert.equal(standardView.hintKey, 'mechanical.item.standard_3_view.hint');
  const filletEdge = mechanicalHelpEntryFor('command', 'FILLETEDGE');
  assert.ok(filletEdge, 'FILLETEDGE is a real row');
  assert.equal(filletEdge.labelKey, 'mechanical.item.filletedge');
  assert.equal(
    filletEdge.hintKey,
    'draw.kind.filletedge.hint',
    'an existing source hintKey wins over its own labelKey + .hint candidate',
  );
  assert.ok(
    MECHANICAL_HELP_ENTRIES.every(entry => entry.hintKey !== null),
    'every real row carries an explicit hint key or a naming candidate',
  );

  const about = mechanicalHelpEntryFor('action', 'about');
  assert.ok(about, 'the Help menu About action is a real row');
  assert.equal(about.kind, 'action');
  assert.equal(about.kind === 'action' ? about.action : '', 'about');
  assert.equal(about.labelKey, 'file.about');
  assert.equal(about.icon, 'app');
  assert.equal(
    about.hintKey,
    'file.about.hint',
    'an action row without a source hintKey still gets the naming candidate',
  );
  assert.equal(about.category, 'ribbon.file', 'first occurrence is the shared File panel row');

  const helpCenter = mechanicalHelpEntryFor('action', SHELL_ACTIONS.helpCenter);
  assert.ok(helpCenter, 'the Help Center chrome action is a real row');
  assert.equal(helpCenter.kind, 'action');
  assert.equal(helpCenter.kind === 'action' ? helpCenter.action : '', 'helpCenter');
  assert.equal(helpCenter.labelKey, 'mechanical.menu.help_center');
  assert.equal(helpCenter.icon, 'info');
  assert.equal(
    helpCenter.hintKey,
    'mechanical.menu.help_center.hint',
    'the Help Center action gets a naming candidate, not invented text',
  );
  assert.equal(helpCenter.category, 'mechanical.menu.help');

  const helpSearch = mechanicalHelpEntryFor('action', SHELL_ACTIONS.conceptSearch);
  assert.ok(helpSearch, 'the Help menu Search commands action is a real row');
  assert.equal(helpSearch.kind, 'action');
  assert.equal(helpSearch.kind === 'action' ? helpSearch.action : '', 'conceptSearch');
  assert.equal(helpSearch.labelKey, 'infocenter.search_label');
  assert.equal(helpSearch.icon, 'search');
  assert.equal(helpSearch.hintKey, 'infocenter.search_label.hint');
  assert.equal(helpSearch.category, 'mechanical.menu.help');

  assert.equal(
    MECHANICAL_HELP_ENTRIES.filter(entry => entry.kind === 'action' && entry.action === 'domainTray').length,
    1,
    'a repeated action token appears once',
  );
  for (const id of ['mechanical.new_part']) {
    assert.equal(
      MECHANICAL_HELP_ENTRIES.some(entry => entry.id === id),
      false,
      `${id} has no dispatch token and never becomes a help row`,
    );
  }
  const pierce = mechanicalHelpEntryFor('command', 'GEOMCONSTRAINT PIERCE');
  assert.ok(pierce, 'Pierce is a real GEOMCONSTRAINT command row');
  assert.equal(pierce.id, 'mechanical.pierce');
  assert.equal(mechanicalHelpEntryFor('command', 'NOT_A_REAL_COMMAND'), null);
  assert.equal(mechanicalHelpEntryFor('action', 'notARealAction'), null);
  assert.equal(mechanicalHelpEntryFor('command', '   '), null);
  assert.equal(mechanicalHelpEntryFor('action', null), null);
});

test('categories follow the first-use tab/menu label keys and filter the real rows', async () => {
  const expected = expectedEntries();
  const seen = new Set<string>();
  const categoryIds = [MECHANICAL_HELP_ALL, ...expected
    .map(entry => entry.category)
    .filter(category => {
      if (seen.has(category)) return false;
      seen.add(category);
      return true;
    })];
  assert.deepEqual(MECHANICAL_HELP_CATEGORIES.map(category => category.id), categoryIds);
  assert.equal(MECHANICAL_HELP_CATEGORIES[0].labelKey, 'mechanical.help.category.all');
  for (const category of MECHANICAL_HELP_CATEGORIES.slice(1)) {
    assert.equal(category.id, category.labelKey, 'a category reuses the real tab/menu label key');
  }

  const { en, zh } = await catalogs();
  const tEn = localizer(en);
  const tZh = localizer(zh);
  assert.equal(
    filterMechanicalHelpEntries(MECHANICAL_HELP_ENTRIES, MECHANICAL_HELP_ALL, '', tEn).length,
    MECHANICAL_HELP_ENTRIES.length,
  );
  for (const category of MECHANICAL_HELP_CATEGORIES.slice(1)) {
    const rows = filterMechanicalHelpEntries(MECHANICAL_HELP_ENTRIES, category.id, '', tEn);
    assert.ok(rows.length > 0, `${category.id} has real rows`);
    assert.ok(rows.every(row => tEn(row.category) === tEn(category.id)),
      `${category.id} filters every key with the same displayed category`);
  }

  const enGroups = mechanicalHelpCategoryGroups(MECHANICAL_HELP_CATEGORIES, tEn);
  assert.equal(enGroups[0].id, MECHANICAL_HELP_ALL);
  assert.deepEqual(enGroups[0].keys, [MECHANICAL_HELP_ALL]);
  assert.equal(
    new Set(enGroups.map(group => tEn(group.labelKey))).size,
    enGroups.length,
    'the dialog shows one button per displayed category text',
  );
  const viewGroup = enGroups.find(group => tEn(group.labelKey) === 'View');
  assert.ok(viewGroup, 'the ribbon and menu View categories collapse into one button');
  assert.deepEqual([...viewGroup.keys], ['mechanical.tab.view', 'mechanical.menu.view']);
  const viewFromMenu = filterMechanicalHelpEntries(
    MECHANICAL_HELP_ENTRIES, 'mechanical.menu.view', '', tEn,
  );
  const viewFromTab = filterMechanicalHelpEntries(
    MECHANICAL_HELP_ENTRIES, 'mechanical.tab.view', '', tEn,
  );
  assert.deepEqual(viewFromMenu, viewFromTab, 'either real key selects the whole displayed category');
  assert.ok(viewFromTab.some(row => row.category === 'mechanical.tab.view'));
  assert.ok(viewFromTab.some(row => row.category === 'mechanical.menu.view'));
  const zhGroups = mechanicalHelpCategoryGroups(MECHANICAL_HELP_CATEGORIES, tZh);
  const zhView = zhGroups.find(group => tZh(group.labelKey) === zh['mechanical.tab.view']);
  assert.ok(zhView, 'the localized category text also merges');
  assert.deepEqual([...zhView.keys], ['mechanical.tab.view', 'mechanical.menu.view']);

  const lower = filterMechanicalHelpEntries(MECHANICAL_HELP_ENTRIES, MECHANICAL_HELP_ALL, 'line', tEn);
  const upper = filterMechanicalHelpEntries(MECHANICAL_HELP_ENTRIES, MECHANICAL_HELP_ALL, 'LINE', tEn);
  assert.deepEqual(upper.map(entry => entry.id), lower.map(entry => entry.id));
  assert.ok(lower.some(entry => entry.kind === 'command' && entry.command === 'LINE'));

  const zhRows = filterMechanicalHelpEntries(
    MECHANICAL_HELP_ENTRIES,
    MECHANICAL_HELP_ALL,
    zh['draw.kind.line'],
    tZh,
  );
  assert.ok(zhRows.some(entry => entry.kind === 'command' && entry.command === 'LINE'),
    'the localized label is searchable');

  const commandRows = filterMechanicalHelpEntries(
    MECHANICAL_HELP_ENTRIES, MECHANICAL_HELP_ALL, 'extrude', tEn,
  );
  assert.ok(commandRows.some(entry => entry.kind === 'command' && entry.command === 'EXTRUDE'));

  const actionRows = filterMechanicalHelpEntries(
    MECHANICAL_HELP_ENTRIES, MECHANICAL_HELP_ALL, 'about', tEn,
  );
  assert.ok(actionRows.some(entry => entry.kind === 'action' && entry.action === 'about'));

  const categoryScoped = filterMechanicalHelpEntries(
    MECHANICAL_HELP_ENTRIES, 'mechanical.tab.sketch', 'about', tEn,
  );
  assert.deepEqual(categoryScoped, [], 'the selected category scopes the search');

  const empty = filterMechanicalHelpEntries(
    MECHANICAL_HELP_ENTRIES, MECHANICAL_HELP_ALL, '__no_such_command__', tEn,
  );
  assert.deepEqual(empty, []);

  const line = mechanicalHelpEntryFor('command', 'LINE');
  assert.ok(line);
  assert.equal(mechanicalHelpEntryMatches(line, '', tEn), true);
  assert.equal(mechanicalHelpEntryMatches(line, zh['draw.kind.line'], tZh), true);
  assert.equal(mechanicalHelpEntryMatches(line, '__no_such_command__', tEn), false);

  assert.equal(MECHANICAL_HELP_CATEGORIES[0].labelKey, 'mechanical.help.category.all');
  assert.equal(en[MECHANICAL_HELP_CATEGORIES[0].labelKey], 'All commands');
  assert.equal(zh[MECHANICAL_HELP_CATEGORIES[0].labelKey], '全部命令');
});

test('Run enablement uses the shared command admission and leaves real actions enabled', () => {
  const line = mechanicalHelpEntryFor('command', 'LINE');
  const about = mechanicalHelpEntryFor('action', 'about');
  assert.ok(line && about);
  assert.equal(mechanicalHelpEntryEnabled(line, () => true), true);
  assert.equal(mechanicalHelpEntryEnabled(line, () => false), false);
  assert.equal(mechanicalHelpEntryEnabled(about, () => false), true,
    'chrome-local actions have no command admission');
});

test('the Help Center store is session-only with no-op notifications and a test reset', async () => {
  resetHelpCenter();
  assert.deepEqual(helpCenterSnapshot(), { open: false });
  const first = helpCenterSnapshot();
  assert.equal(helpCenterSnapshot(), first, 'the snapshot is referentially stable');

  let calls = 0;
  const off = subscribeHelpCenter(() => { calls += 1; });
  try {
    openHelpCenter();
    assert.deepEqual(helpCenterSnapshot(), { open: true });
    assert.equal(calls, 1);
    openHelpCenter();
    assert.equal(calls, 1, 'opening an open window is a no-op');
    const opened = helpCenterSnapshot();
    toggleHelpCenter();
    assert.deepEqual(helpCenterSnapshot(), { open: false });
    assert.equal(calls, 2);
    assert.notEqual(helpCenterSnapshot(), opened, 'a change publishes a new snapshot');
    toggleHelpCenter();
    assert.equal(helpCenterSnapshot().open, true);
    assert.equal(calls, 3);
    closeHelpCenter();
    assert.deepEqual(helpCenterSnapshot(), { open: false });
    assert.equal(calls, 4);
    closeHelpCenter();
    assert.equal(calls, 4, 'closing a closed window is a no-op');
    off();
    openHelpCenter();
    assert.equal(calls, 4, 'unsubscribed listeners stop receiving notifications');
  } finally {
    off();
    resetHelpCenter();
  }
  assert.deepEqual(helpCenterSnapshot(), { open: false });

  const store = await readModule('domains/mechanical/help-center-store.ts');
  for (const forbidden of ['localStorage', 'sessionStorage', 'indexedDB', 'window.', 'document.', 'invoke(', 'react']) {
    assert.equal(store.includes(forbidden), false, `the store must not reference ${forbidden}`);
  }
});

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
