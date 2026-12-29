// Project Browser 2026 interactions: the pure model + source contracts.
//
// Covers the eight fixed tabs and their section mapping, the honestly empty
// Legends category, the cross-tab search scope, match highlighting, the
// flattened visible-row order used by keyboard navigation, active-row stepping,
// the real-target check for Enter, expand/collapse-all state, the right-click
// menu rows, Ctrl+wheel zoom bounds and the i18n fragment keys. The detailed
// cross-tab search, menu clamping and Home/End contracts live in
// `bim-project-browser-search.test.ts`.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { readCatalog } from './helpers.ts';
import { buildBrowserTree, filterBrowserTree } from '../src/domains/bim/dock-model.ts';
import {
  BROWSER_FONT_DEFAULT,
  BROWSER_FONT_MAX,
  BROWSER_FONT_MIN,
  BROWSER_TABS,
  DEFAULT_BROWSER_TAB,
  browserMenuItems,
  browserNodeIsActionable,
  browserNodeOpen,
  browserSectionOpen,
  browserSectionsForView,
  browserZoomMetrics,
  clampBrowserFont,
  collapseAllBrowser,
  expandAllBrowser,
  flattenVisibleRows,
  sectionsForTab,
  splitBrowserHighlight,
  stepBrowserActiveRow,
  stepBrowserFont,
} from '../src/domains/bim/project-browser-model.ts';

function fakeTranslate(key, params) {
  const table = {
    'bim.dock.tree.model_space': 'Model space',
    'bim.dock.tree.schedule_open': 'Open component schedule',
    'bim.dock.tree.member': 'Member {id}',
    'bim.dock.tree.unnamed_block': 'Unnamed block',
  };
  let out = table[key] ?? key;
  for (const [name, value] of Object.entries(params ?? {})) {
    out = out.replaceAll(`{${name}}`, String(value));
  }
  return out;
}

const TREE_STATUS = {
  documentLabel: 'Project.rvt',
  layouts: [
    { id: 0, name: 'Level 1', supported: true, reason: null, viewportCount: 1 },
  ],
  blocks: [{ name: 'Door', memberCount: 4, basePoint: null }],
  groups: [
    {
      name: 'Walls',
      memberCount: 1,
      members: [{ entityId: '10', instancePath: [] }],
    },
  ],
  references: [
    {
      name: 'Base.rvt',
      path: '/models/base.rvt',
      resolvedPath: null,
      status: 'loaded',
      reason: null,
      overlay: false,
      depth: 0,
    },
  ],
  views: [{ name: 'Front', is3d: true, space: 'model' }],
  sourceSurfaces: [
    {
      id: 20,
      kind: 'sheet',
      name: 'Mechanical',
      number: 'M100',
      parent: null,
      class: 'DBViewSheet',
      is3d: null,
      hasCamera: false,
      source: 'rvt',
      restore: null,
      hasView: false,
    },
  ],
};

function fixtureSections() {
  return [
    {
      key: 'views',
      titleKey: 'fake.views',
      emptyKey: 'fake.views.empty',
      nodes: [
        { key: 'view:model', kind: 'model', label: 'Model' },
        {
          key: 'view:a',
          kind: 'view',
          label: 'A',
          children: [{ key: 'view:a:child', kind: 'view', label: 'Child A' }],
        },
      ],
    },
    {
      key: 'legends',
      titleKey: 'fake.legends',
      emptyKey: 'fake.legends.empty',
      nodes: [],
    },
    {
      key: 'groups',
      titleKey: 'fake.groups',
      emptyKey: 'fake.groups.empty',
      nodes: [
        {
          key: 'group:1',
          kind: 'group',
          label: 'Walls',
          children: [
            { key: 'group:1:m1', kind: 'member', label: 'Member 1', entityIds: [10] },
            { key: 'group:1:m2', kind: 'member', label: 'Member 2' },
          ],
        },
      ],
    },
  ];
}

const NEW_KEYS = [
  'bim.dock.tabs.label',
  'bim.dock.tabs.all',
  'bim.dock.tabs.views',
  'bim.dock.tabs.legends',
  'bim.dock.tabs.schedules',
  'bim.dock.tabs.sheets',
  'bim.dock.tabs.families',
  'bim.dock.tabs.groups',
  'bim.dock.tabs.links',
  'bim.dock.tree.legends',
  'bim.dock.tree.legends.empty',
  'bim.dock.browser.menu',
  'bim.dock.browser.expand_selected',
  'bim.dock.browser.collapse_selected',
  'bim.dock.browser.expand_all',
  'bim.dock.browser.collapse_all',
  'bim.dock.browser.search_results',
];

test('the eight fixed tabs keep the 2026 order, stable ids and catalog labels', () => {
  assert.deepEqual(BROWSER_TABS.map(tab => tab.id), [
    'all', 'views', 'legends', 'schedules', 'sheets', 'families', 'groups', 'links',
  ]);
  assert.deepEqual(BROWSER_TABS.map(tab => tab.labelKey), [
    'bim.dock.tabs.all',
    'bim.dock.tabs.views',
    'bim.dock.tabs.legends',
    'bim.dock.tabs.schedules',
    'bim.dock.tabs.sheets',
    'bim.dock.tabs.families',
    'bim.dock.tabs.groups',
    'bim.dock.tabs.links',
  ]);
  assert.equal(DEFAULT_BROWSER_TAB, 'all', 'All is first and is the default tab');
  assert.equal(Object.isFrozen(BROWSER_TABS), true);
});

test('each tab maps onto its category and All shows every category', () => {
  const tree = buildBrowserTree(TREE_STATUS);
  assert.deepEqual(tree.map(section => section.key), [
    'views', 'legends', 'schedules', 'sheets', 'families', 'groups', 'links',
  ]);
  assert.deepEqual(sectionsForTab(tree, 'all').map(section => section.key), [
    'views', 'legends', 'schedules', 'sheets', 'families', 'groups', 'links',
  ]);
  const mapping = [
    ['views', ['views']],
    ['legends', ['legends']],
    ['schedules', ['schedules']],
    ['sheets', ['sheets']],
    ['families', ['families']],
    ['groups', ['groups']],
    ['links', ['links']],
  ];
  for (const [tab, keys] of mapping) {
    assert.deepEqual(sectionsForTab(tree, tab).map(section => section.key), keys, tab);
  }
});

test('the Legends category is always present and honestly empty', () => {
  for (const status of [TREE_STATUS, { documentLabel: null }]) {
    const tree = buildBrowserTree(status);
    const legends = tree.find(section => section.key === 'legends');
    assert.ok(legends, 'Legends exists even without host rows');
    assert.equal(legends.titleKey, 'bim.dock.tree.legends');
    assert.equal(legends.emptyKey, 'bim.dock.tree.legends.empty');
    assert.deepEqual(legends.nodes, [], 'no invented legend rows');
    assert.deepEqual(sectionsForTab(tree, 'legends'), [legends]);
  }
});

test('search spans every category regardless of the active tab', () => {
  const tree = buildBrowserTree(TREE_STATUS);
  const all = browserSectionsForView(tree, 'all', 'mechanical', fakeTranslate);
  assert.deepEqual(all.map(section => section.key), ['sheets']);
  assert.deepEqual(all[0].nodes.map(node => node.label), ['M100 · Mechanical']);

  const viewsTab = browserSectionsForView(tree, 'views', 'mechanical', fakeTranslate);
  assert.deepEqual(viewsTab.map(section => section.key), ['sheets']);
  assert.deepEqual(viewsTab[0].nodes.map(node => node.label), ['M100 · Mechanical'],
    'a sheet hit is found while the Views tab is active');

  const sheetsTab = browserSectionsForView(tree, 'sheets', 'mechanical', fakeTranslate);
  assert.deepEqual(sheetsTab.map(section => section.key), ['sheets']);
  assert.deepEqual(sheetsTab[0].nodes.map(node => node.label), ['M100 · Mechanical']);

  const legendsTab = browserSectionsForView(tree, 'legends', 'mechanical', fakeTranslate);
  assert.deepEqual(legendsTab.map(section => section.key), ['sheets'],
    'the Legends tab still finds matching rows in other categories');
  assert.equal(legendsTab.some(section => section.key === 'legends'), false,
    'the honestly empty Legends category has no hit of its own');

  const groupsTab = browserSectionsForView(tree, 'groups', 'member 10', fakeTranslate);
  assert.deepEqual(groupsTab.map(section => section.key), ['groups']);
  assert.equal(groupsTab[0].nodes[0].label, 'Walls');
  assert.deepEqual(groupsTab[0].nodes[0].children?.map(node => node.entityIds), [[10]]);

  // Clearing the query falls back to the active tab's categories.
  assert.deepEqual(
    browserSectionsForView(tree, 'views', '   ', fakeTranslate).map(section => section.key),
    ['views'],
  );
  assert.deepEqual(
    browserSectionsForView(tree, 'legends', '', fakeTranslate).map(section => section.key),
    ['legends'],
  );

  // The round-1 helpers stay compatible: filterBrowserTree filters only the
  // sections it is handed, and the tab mapping is unchanged.
  assert.deepEqual(filterBrowserTree(sectionsForTab(tree, 'views'), 'mechanical', fakeTranslate), []);
});

test('match highlighting splits the label case-insensitively into all occurrences', () => {
  assert.deepEqual(splitBrowserHighlight('A101 Sheet', 'a1'), [
    { text: 'A1', match: true },
    { text: '01 Sheet', match: false },
  ]);
  assert.deepEqual(splitBrowserHighlight('Level 1 level', 'LEVEL'), [
    { text: 'Level', match: true },
    { text: ' 1 ', match: false },
    { text: 'level', match: true },
  ]);
  assert.deepEqual(splitBrowserHighlight('Mechanical', '  chan  '), [
    { text: 'Me', match: false },
    { text: 'chan', match: true },
    { text: 'ical', match: false },
  ]);
  assert.deepEqual(splitBrowserHighlight('Walls', 'zz'), [{ text: 'Walls', match: false }]);
  assert.deepEqual(splitBrowserHighlight('Walls', '   '), [{ text: 'Walls', match: false }]);
  assert.deepEqual(splitBrowserHighlight('', 'walls'), []);
});

test('flattenVisibleRows mirrors the painted hierarchy and search expansion', () => {
  const sections = fixtureSections();
  const collapsed = flattenVisibleRows(sections, new Set(), new Set(), false);
  assert.deepEqual(collapsed.map(row => [row.key, row.depth, row.hasChildren]), [
    ['view:model', 0, false],
    ['view:a', 0, true],
    ['group:1', 0, true],
  ]);

  const expanded = flattenVisibleRows(sections, new Set(), new Set(['view:a', 'group:1']), false);
  assert.deepEqual(expanded.map(row => [row.key, row.depth]), [
    ['view:model', 0],
    ['view:a', 0],
    ['view:a:child', 1],
    ['group:1', 0],
    ['group:1:m1', 1],
    ['group:1:m2', 1],
  ]);

  const hiddenViews = flattenVisibleRows(sections, new Set(['views']), new Set(), false);
  assert.deepEqual(hiddenViews.map(row => row.key), ['group:1']);

  // Searching shows every matching branch expanded, ignoring the stored sets
  // but not mutating them.
  const hiddenSet = new Set(['views', 'groups']);
  const searching = flattenVisibleRows(sections, hiddenSet, new Set(), true);
  assert.deepEqual(searching.map(row => row.key), [
    'view:model', 'view:a', 'view:a:child',
    'group:1', 'group:1:m1', 'group:1:m2',
  ]);
  assert.deepEqual([...hiddenSet], ['views', 'groups']);
  assert.equal(browserSectionOpen('views', hiddenSet, true), true);
  assert.equal(browserSectionOpen('views', hiddenSet, false), false);
  assert.equal(browserNodeOpen(sections[0].nodes[1], new Set(), true), true);
  assert.equal(browserNodeOpen(sections[0].nodes[1], new Set(), false), false);
});

test('the active row steps through visible rows and clamps at the ends', () => {
  const rows = [{ key: 'a' }, { key: 'b' }, { key: 'c' }];
  assert.equal(stepBrowserActiveRow(rows, null, 'down'), 'a');
  assert.equal(stepBrowserActiveRow(rows, null, 'up'), 'c');
  assert.equal(stepBrowserActiveRow(rows, 'a', 'down'), 'b');
  assert.equal(stepBrowserActiveRow(rows, 'b', 'up'), 'a');
  assert.equal(stepBrowserActiveRow(rows, 'a', 'up'), 'a');
  assert.equal(stepBrowserActiveRow(rows, 'c', 'down'), 'c');
  assert.equal(stepBrowserActiveRow(rows, 'missing', 'down'), 'a');
  assert.equal(stepBrowserActiveRow(rows, 'missing', 'up'), 'c');
  assert.equal(stepBrowserActiveRow([], null, 'down'), null);
  assert.equal(stepBrowserActiveRow([], 'a', 'up'), null);
});

test('Enter only activates a row with a real host target', () => {
  assert.equal(browserNodeIsActionable({
    key: 'v', kind: 'view', label: 'Front', command: 'VIEW RESTORE Front',
  }), true);
  assert.equal(browserNodeIsActionable({
    key: 's', kind: 'schedule', label: 'Schedule', action: 'bimSchedule',
  }), true);
  assert.equal(browserNodeIsActionable({
    key: 'm', kind: 'member', label: 'Member 10', entityIds: [10],
  }), true);
  assert.equal(browserNodeIsActionable({
    key: 'm2', kind: 'member', label: 'Member 2', entityIds: [],
  }), false);
  assert.equal(browserNodeIsActionable({
    key: 'i', kind: 'model', label: 'Model space',
  }), false);
});

test('expand all opens every branch and collapse all stores every section', () => {
  const sections = fixtureSections();
  const expanded = expandAllBrowser(sections);
  assert.deepEqual([...expanded.collapsedSections], []);
  assert.deepEqual([...expanded.expandedNodes].sort(), ['group:1', 'view:a']);
  const collapsed = collapseAllBrowser(sections);
  assert.deepEqual([...collapsed.collapsedSections], ['views', 'legends', 'groups']);
  assert.deepEqual([...collapsed.expandedNodes], []);
});

test('context menu rows follow the target: selected pair plus whole-tree pair', () => {
  const blank = browserMenuItems({ kind: 'blank' }, false);
  assert.deepEqual(blank.map(item => item.id), ['expand-all', 'collapse-all']);
  assert.deepEqual(blank.map(item => item.startsGroup), [false, false]);
  assert.equal(blank.every(item => item.disabled === false), true);

  const section = browserMenuItems({ kind: 'section', key: 'views' }, true);
  assert.deepEqual(section.map(item => item.id), [
    'expand-selected', 'collapse-selected', 'expand-all', 'collapse-all',
  ]);
  assert.deepEqual(section.map(item => item.labelKey), [
    'bim.dock.browser.expand_selected',
    'bim.dock.browser.collapse_selected',
    'bim.dock.browser.expand_all',
    'bim.dock.browser.collapse_all',
  ]);
  assert.deepEqual(section.map(item => item.disabled), [false, false, false, false]);
  assert.deepEqual(section.map(item => item.startsGroup), [false, false, true, false]);

  const leaf = browserMenuItems({ kind: 'node', key: 'view:model' }, false);
  assert.deepEqual(leaf.map(item => item.disabled), [true, true, false, false]);
  const parent = browserMenuItems({ kind: 'node', key: 'view:a' }, true);
  assert.deepEqual(parent.map(item => item.disabled), [false, false, false, false]);
});

test('Ctrl+wheel zoom clamps the list font and derives the row height', () => {
  assert.deepEqual([BROWSER_FONT_MIN, BROWSER_FONT_DEFAULT, BROWSER_FONT_MAX], [8, 11, 20]);
  assert.equal(stepBrowserFont(BROWSER_FONT_DEFAULT, -100), 12);
  assert.equal(stepBrowserFont(BROWSER_FONT_DEFAULT, 100), 10);
  assert.equal(stepBrowserFont(BROWSER_FONT_MAX, -100), 20);
  assert.equal(stepBrowserFont(BROWSER_FONT_MIN, 100), 8);
  assert.equal(stepBrowserFont(11, 0), 11);
  assert.equal(stepBrowserFont(Number.NaN, -1), 12);
  assert.equal(clampBrowserFont(1), 8);
  assert.equal(clampBrowserFont(99), 20);
  assert.equal(clampBrowserFont(Number.NaN), 11);
  const metrics = browserZoomMetrics(11);
  assert.equal(metrics.fontSize, '11px');
  assert.equal(metrics.rowHeight, '20px');
  assert.equal(browserZoomMetrics(8).rowHeight, '16px');
  assert.equal(browserZoomMetrics(20).rowHeight, '36px');
});

test('the browser source wires tabs, search, keyboard, menu and Ctrl+wheel', async () => {
  const body = await readFile(
    new URL('../src/domains/bim/project-browser.tsx', import.meta.url),
    'utf8',
  );
  const rows = await readFile(
    new URL('../src/domains/bim/project-browser-rows.tsx', import.meta.url),
    'utf8',
  );
  const css = await readFile(
    new URL('../src/domains/bim/dock.css', import.meta.url),
    'utf8',
  );
  assert.ok(body.includes('role="tablist"'));
  assert.ok(body.includes('BROWSER_TABS.map'));
  assert.ok(body.includes('browserSectionsForView(sections, tab, query, t)'));
  assert.equal(body.includes('filterBrowserTree('), false,
    'search no longer filters only the active tab');
  assert.ok(body.includes('clampMenuPosition('));
  assert.ok(body.includes('useLayoutEffect'));
  assert.ok(body.includes('offsetWidth'));
  assert.ok(body.includes('window.innerWidth'));
  assert.ok(body.includes('window.innerHeight'));
  assert.ok(body.includes("event.key === 'Home'"));
  assert.ok(body.includes("event.key === 'End'"));
  assert.ok(body.includes('role="status"'));
  assert.ok(body.includes('aria-live="polite"'));
  assert.ok(body.includes('activateActive()'));
  const selectTabBody = /const selectTab = \(next: BrowserTabId\) => \{([\s\S]*?)\n  \};/
    .exec(body)?.[1] ?? '';
  assert.ok(selectTabBody.includes('setTab(next)'));
  assert.equal(selectTabBody.includes('setQuery'), false, 'switching tabs keeps the query');
  assert.ok(body.includes('aria-activedescendant={activeId}'));
  assert.ok(body.includes("event.key === 'ArrowDown'"));
  assert.ok(body.includes("event.key === 'ArrowUp'"));
  assert.ok(body.includes("event.key === 'Enter'"));
  assert.ok(body.includes("event.key === 'Escape'"));
  assert.ok(body.includes('event.ctrlKey'));
  assert.ok(body.includes('{ passive: false }'));
  assert.ok(body.includes('event.preventDefault()'));
  assert.ok(body.includes('stepBrowserFont(current, event.deltaY)'));
  assert.ok(body.includes('role="menu"'));
  assert.ok(body.includes('browserMenuItems(menu.target, menu.expandable)'));
  assert.ok(body.includes('expandAllBrowser(sections)'));
  assert.ok(body.includes('collapseAllBrowser(sections)'));
  assert.ok(body.includes('pointerdown'));
  assert.ok(rows.includes('role="treeitem"'));
  assert.ok(rows.includes('aria-selected={active}'));
  assert.ok(rows.includes('className="bim-dock__match"'));
  assert.ok(rows.includes('splitBrowserHighlight(text, query)'));
  assert.ok(css.includes('.bim-dock__tab.is-active'));
  assert.ok(css.includes('.bim-dock__node-row.is-active'));
  assert.ok(css.includes('.bim-dock__match'));
  assert.ok(css.includes('.bim-dock__menu'));
  assert.ok(css.includes('--bim-pb-font'));
  const model = await readFile(
    new URL('../src/domains/bim/project-browser-model.ts', import.meta.url),
    'utf8',
  );
  assert.equal(/Revit/i.test(body + rows + model), false,
    'no reference product name in the browser source');
  assert.ok(body.includes('buildBrowserTree(shell.status'),
    'the tree is derived from the host status, never a local fixture');
  assert.equal(/Math\.random|\bfake\b|\bmock\b|\bsample\b/i.test(body + model), false,
    'no fabricated data in the browser source');
});

test('the new catalog keys exist in the merged catalogs for both locales', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  assert.deepEqual(Object.keys(zh).sort(), Object.keys(en).sort());
  for (const key of NEW_KEYS) {
    assert.equal(typeof zh[key], 'string', `zh-CN missing ${key}`);
    assert.equal(typeof en[key], 'string', `en missing ${key}`);
    assert.ok(zh[key].trim().length > 0, key);
    assert.ok(en[key].trim().length > 0, key);
    assert.equal(/Revit/i.test(zh[key]), false, `no product name in ${key}`);
    assert.equal(/Revit/i.test(en[key]), false, `no product name in ${key}`);
  }
  const tabKeys = BROWSER_TABS.map(tab => tab.labelKey);
  for (const key of tabKeys) {
    assert.ok(NEW_KEYS.includes(key), `tab key ${key} is listed`);
  }
});
