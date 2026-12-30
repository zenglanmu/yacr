// Project Browser single-tree interactions: the pure model + source contracts.
//
// Covers the seven root groups in canonical order, the honestly empty Legends
// group, search across the whole single tree, match highlighting, the
// flattened visible-row order (group headers included) used by keyboard
// navigation, active-row stepping, the real-target check for Enter,
// expand/collapse-all state, the right-click menu rows, Ctrl+wheel zoom bounds
// and the i18n fragment keys. The detailed search, menu clamping and Home/End
// contracts live in `bim-project-browser-search.test.ts`; the single-tree
// structure and icon contracts live in `bim-project-browser-tree.test.ts`.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { readCatalog } from './helpers.ts';
import {
  BROWSER_SECTION_ORDER,
  browserSectionCount,
  browserTreeForQuery,
  buildBrowserTree,
  filterBrowserTree,
} from '../src/domains/bim/dock-model.ts';
import {
  BROWSER_FONT_DEFAULT,
  BROWSER_FONT_MAX,
  BROWSER_FONT_MIN,
  browserMenuItems,
  browserNodeIsActionable,
  browserNodeOpen,
  browserSectionOpen,
  browserVisibleNodeCount,
  browserZoomMetrics,
  clampBrowserFont,
  collapseAllBrowser,
  expandAllBrowser,
  flattenVisibleRows,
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
  'bim.dock.tree.views',
  'bim.dock.tree.views.empty',
  'bim.dock.tree.legends',
  'bim.dock.tree.legends.empty',
  'bim.dock.tree.schedules',
  'bim.dock.tree.schedules.empty',
  'bim.dock.tree.sheets',
  'bim.dock.tree.sheets.empty',
  'bim.dock.tree.families',
  'bim.dock.tree.families.empty',
  'bim.dock.tree.groups',
  'bim.dock.tree.groups.empty',
  'bim.dock.tree.links',
  'bim.dock.tree.links.empty',
  'bim.dock.tree.expand',
  'bim.dock.tree.collapse',
  'bim.dock.browser.search',
  'bim.dock.browser.no_document',
  'bim.dock.browser.no_match',
  'bim.dock.browser.menu',
  'bim.dock.browser.expand_selected',
  'bim.dock.browser.collapse_selected',
  'bim.dock.browser.expand_all',
  'bim.dock.browser.collapse_all',
  'bim.dock.browser.search_results',
];

test('the single tree keeps the seven root groups in the canonical order', () => {
  assert.deepEqual([...BROWSER_SECTION_ORDER], [
    'views', 'legends', 'schedules', 'sheets', 'families', 'groups', 'links',
  ]);
  const tree = buildBrowserTree(TREE_STATUS);
  assert.deepEqual(tree.map(section => section.key), [...BROWSER_SECTION_ORDER]);
});

test('the group counts match the direct host rows', () => {
  const tree = buildBrowserTree(TREE_STATUS);
  assert.deepEqual(
    tree.map(section => [section.key, browserSectionCount(section)]),
    [
      ['views', 3],
      ['legends', 0],
      ['schedules', 1],
      ['sheets', 2],
      ['families', 1],
      ['groups', 1],
      ['links', 1],
    ],
  );
});

test('the Legends group is always present and honestly empty', () => {
  for (const status of [TREE_STATUS, { documentLabel: null }]) {
    const tree = buildBrowserTree(status);
    const legends = tree.find(section => section.key === 'legends');
    assert.ok(legends, 'Legends exists even without host rows');
    assert.equal(legends.titleKey, 'bim.dock.tree.legends');
    assert.equal(legends.emptyKey, 'bim.dock.tree.legends.empty');
    assert.deepEqual(legends.nodes, [], 'no invented legend rows');
    assert.equal(browserSectionCount(legends), 0);
  }
});

test('search spans every root group and keeps the canonical order', () => {
  const tree = buildBrowserTree(TREE_STATUS);
  const mechanical = browserTreeForQuery(tree, 'mechanical', fakeTranslate);
  assert.deepEqual(mechanical.map(section => section.key), ['sheets']);
  assert.deepEqual(mechanical[0].nodes.map(node => node.label), ['M100 · Mechanical']);

  const base = browserTreeForQuery(tree, 'BASE', fakeTranslate);
  assert.deepEqual(base.map(section => section.key), ['links']);

  const groupMember = browserTreeForQuery(tree, 'member 10', fakeTranslate);
  assert.deepEqual(groupMember.map(section => section.key), ['groups']);
  assert.equal(groupMember[0].nodes[0].label, 'Walls');
  assert.deepEqual(groupMember[0].nodes[0].children?.map(node => node.entityIds), [[10]]);

  // Clearing the query returns the complete tree in canonical order.
  assert.deepEqual(
    browserTreeForQuery(tree, '   ', fakeTranslate).map(section => section.key),
    [...BROWSER_SECTION_ORDER],
  );
  assert.deepEqual(browserTreeForQuery(tree, 'not-present', fakeTranslate), []);

  // The round-1 helper stays compatible: filterBrowserTree filters only the
  // sections it is handed.
  assert.deepEqual(filterBrowserTree(tree, 'mechanical', fakeTranslate).map(section => section.key), ['sheets']);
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
  assert.deepEqual(collapsed.map(row => [row.kind, row.key, row.depth, row.hasChildren]), [
    ['group', 'views', 0, true],
    ['node', 'view:model', 1, false],
    ['node', 'view:a', 1, true],
    ['group', 'legends', 0, false],
    ['group', 'groups', 0, true],
    ['node', 'group:1', 1, true],
  ]);

  const expanded = flattenVisibleRows(sections, new Set(), new Set(['view:a', 'group:1']), false);
  assert.deepEqual(expanded.map(row => [row.key, row.depth]), [
    ['views', 0],
    ['view:model', 1],
    ['view:a', 1],
    ['view:a:child', 2],
    ['legends', 0],
    ['groups', 0],
    ['group:1', 1],
    ['group:1:m1', 2],
    ['group:1:m2', 2],
  ]);
  assert.equal(browserVisibleNodeCount(expanded), 6, 'group headers are not item rows');

  const hiddenViews = flattenVisibleRows(sections, new Set(['views']), new Set(), false);
  assert.deepEqual(hiddenViews.map(row => row.key), [
    'views', 'legends', 'groups', 'group:1',
  ], 'a collapsed group keeps its header row and hides only its children');

  // Searching shows every matching branch expanded, ignoring the stored sets
  // but not mutating them.
  const hiddenSet = new Set(['views', 'groups']);
  const searching = flattenVisibleRows(sections, hiddenSet, new Set(), true);
  assert.deepEqual(searching.map(row => row.key), [
    'views', 'view:model', 'view:a', 'view:a:child',
    'legends',
    'groups', 'group:1', 'group:1:m1', 'group:1:m2',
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

test('expand all opens every branch and collapse all stores every group', () => {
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

test('the browser source wires the single tree, search, keyboard, menu and Ctrl+wheel', async () => {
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
  assert.equal(body.includes('role="tablist"'), false, 'no text tab strip remains');
  assert.equal(body.includes('role="tabpanel"'), false);
  assert.equal(body.includes('BROWSER_TABS'), false);
  assert.equal(body.includes('bim-dock__tabs'), false);
  assert.equal(css.includes('.bim-dock__tab'), false, 'the tab stylesheet is gone');
  assert.ok(body.includes('role="tree"'));
  assert.ok(body.includes('browserTreeForFilter(sections, filter, query, t)'));
  assert.ok(body.includes('flattenVisibleRows('));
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
  assert.ok(body.includes("row.kind === 'group'"));
  assert.ok(body.includes('toggleSection(row.section.key)'));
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
  assert.ok(rows.includes('aria-expanded={open}'));
  assert.ok(rows.includes('aria-level={depth + 1}'));
  assert.ok(rows.includes('aria-selected={active}'));
  assert.ok(rows.includes('className="bim-dock__match"'));
  assert.ok(rows.includes('splitBrowserHighlight(text, query)'));
  assert.ok(css.includes('.bim-dock__group-line'));
  assert.ok(css.includes('.bim-dock__node-line'));
  assert.ok(css.includes('.bim-dock__node-row.is-active > .bim-dock__node-line'));
  assert.ok(css.includes('.bim-dock__match'));
  assert.ok(css.includes('.bim-dock__menu'));
  assert.ok(css.includes('--bim-pb-font'));
  const model = await readFile(
    new URL('../src/domains/bim/project-browser-model.ts', import.meta.url),
    'utf8',
  );
  const treeModel = await readFile(
    new URL('../src/domains/bim/dock-model.ts', import.meta.url),
    'utf8',
  );
  assert.equal(/Revit/i.test(body + rows + model + treeModel), false,
    'no reference product name in the browser source');
  assert.ok(body.includes('buildBrowserTree(shell.status'),
    'the tree is derived from the host status, never a local fixture');
  assert.equal(/Math\.random|\bfake\b|\bmock\b|\bsample\b/i.test(body + model), false,
    'no fabricated data in the browser source');
});

test('the tree catalog keys exist in the merged catalogs for both locales', async () => {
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
});
