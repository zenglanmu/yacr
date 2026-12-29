// Project Browser 2026: cross-tab search, expansion restoration, keyboard
// traversal over search results and context-menu viewport clamping.
//
// Pure-model contract tests only: no React, no DOM and no host calls.
import test from 'node:test';
import assert from 'node:assert/strict';
import {
  browserEdgeActiveRow,
  browserNodeIsActionable,
  browserSectionsForView,
  clampMenuPosition,
  flattenVisibleRows,
  stepBrowserActiveRow,
} from '../src/domains/bim/project-browser-model.ts';

function fakeTranslate(key, params) {
  const table = {
    'fake.views': 'Views',
    'fake.legends': 'Legends',
    'fake.groups': 'Groups',
    'fake.links': 'Links',
    'fake.views.empty': 'No views.',
    'fake.legends.empty': 'No legends.',
    'fake.groups.empty': 'No groups.',
    'fake.links.empty': 'No links.',
  };
  let out = table[key] ?? key;
  for (const [name, value] of Object.entries(params ?? {})) {
    out = out.replaceAll(`{${name}}`, String(value));
  }
  return out;
}

// Every fixed category with a hit for "plan" except the honestly empty Legends
// category, so the fixed category order and the "only hit categories" rule are
// both visible.
const PLAN_SECTIONS = [
  {
    key: 'views',
    titleKey: 'fake.views',
    emptyKey: 'fake.views.empty',
    nodes: [{ key: 'view:plan', kind: 'view', label: 'Plan View' }],
  },
  {
    key: 'legends',
    titleKey: 'fake.legends',
    emptyKey: 'fake.legends.empty',
    nodes: [],
  },
  {
    key: 'schedules',
    titleKey: 'fake.schedules',
    emptyKey: 'fake.schedules.empty',
    nodes: [{ key: 'schedule:plan', kind: 'schedule', label: 'Plan Schedule' }],
  },
  {
    key: 'sheets',
    titleKey: 'fake.sheets',
    emptyKey: 'fake.sheets.empty',
    nodes: [{ key: 'sheet:plan', kind: 'layout', label: 'Plan Sheet' }],
  },
  {
    key: 'families',
    titleKey: 'fake.families',
    emptyKey: 'fake.families.empty',
    nodes: [{ key: 'family:plan', kind: 'family', label: 'Plan Family' }],
  },
  {
    key: 'groups',
    titleKey: 'fake.groups',
    emptyKey: 'fake.groups.empty',
    nodes: [{ key: 'group:plan', kind: 'group', label: 'Plan Group' }],
  },
  {
    key: 'links',
    titleKey: 'fake.links',
    emptyKey: 'fake.links.empty',
    nodes: [{ key: 'link:plan', kind: 'link', label: 'Plan Link' }],
  },
];

const TREE_SECTIONS = [
  {
    key: 'views',
    titleKey: 'fake.views',
    emptyKey: 'fake.views.empty',
    nodes: [
      { key: 'view:model', kind: 'model', label: 'Model' },
      {
        key: 'view:a',
        kind: 'view',
        label: 'Plan A',
        children: [
          {
            key: 'view:a:child',
            kind: 'view',
            label: 'Plan Child',
            command: 'VIEW RESTORE Plan Child',
          },
        ],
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
  {
    key: 'links',
    titleKey: 'fake.links',
    emptyKey: 'fake.links.empty',
    nodes: [{ key: 'link:1', kind: 'link', label: 'Plan Base' }],
  },
];

test('a query searches every category in fixed order and keeps only hit categories', () => {
  const fromLegends = browserSectionsForView(PLAN_SECTIONS, 'legends', 'plan', fakeTranslate);
  assert.deepEqual(fromLegends.map(section => section.key), [
    'views', 'schedules', 'sheets', 'families', 'groups', 'links',
  ]);
  assert.equal(fromLegends.some(section => section.key === 'legends'), false,
    'the empty Legends category never renders a hit of its own');
  assert.deepEqual(fromLegends.map(section => section.nodes.map(node => node.label)), [
    ['Plan View'],
    ['Plan Schedule'],
    ['Plan Sheet'],
    ['Plan Family'],
    ['Plan Group'],
    ['Plan Link'],
  ]);

  // The query wins over the active tab: every tab sees the same result set.
  for (const tab of ['all', 'views', 'legends', 'schedules', 'sheets', 'families', 'groups', 'links']) {
    assert.deepEqual(
      browserSectionsForView(PLAN_SECTIONS, tab, 'plan', fakeTranslate).map(section => section.key),
      fromLegends.map(section => section.key),
      tab,
    );
  }

  assert.deepEqual(browserSectionsForView(PLAN_SECTIONS, 'views', 'nothing', fakeTranslate), []);
  assert.deepEqual(browserSectionsForView(PLAN_SECTIONS, 'legends', 'legend', fakeTranslate), [],
    'Legends has no host rows to match');
});

test('clearing the query returns to the active tab and restores the stored expansion', () => {
  const collapsedSections = new Set(['views', 'groups', 'links']);
  const expandedNodes = new Set();

  const found = browserSectionsForView(TREE_SECTIONS, 'views', 'plan', fakeTranslate);
  assert.deepEqual(found.map(section => section.key), ['views', 'links']);
  const searchRows = flattenVisibleRows(found, collapsedSections, expandedNodes, true);
  assert.deepEqual(searchRows.map(row => [row.key, row.depth]), [
    ['view:a', 0],
    ['view:a:child', 1],
    ['link:1', 0],
  ], 'search results are forced open regardless of the stored collapse set');

  // The stored sets were read, never mutated.
  assert.deepEqual([...collapsedSections], ['views', 'groups', 'links']);
  assert.deepEqual([...expandedNodes], []);

  const cleared = browserSectionsForView(TREE_SECTIONS, 'views', '', fakeTranslate);
  assert.deepEqual(cleared.map(section => section.key), ['views'],
    'clearing the query restores the active tab view');
  assert.deepEqual(
    flattenVisibleRows(cleared, collapsedSections, expandedNodes, false).map(row => row.key),
    [],
    'the stored collapse state applies again after the query is cleared',
  );
  const clearedOtherTab = browserSectionsForView(TREE_SECTIONS, 'groups', '  ', fakeTranslate);
  assert.deepEqual(clearedOtherTab.map(section => section.key), ['groups']);
});

test('search results keep parents and children for keyboard traversal and Enter', () => {
  const visible = browserSectionsForView(TREE_SECTIONS, 'views', 'member', fakeTranslate);
  assert.deepEqual(visible.map(section => section.key), ['groups']);
  assert.equal(visible[0].nodes[0].label, 'Walls');
  assert.deepEqual(visible[0].nodes[0].children?.map(node => node.label), ['Member 1', 'Member 2']);

  const rows = flattenVisibleRows(visible, new Set(['groups']), new Set(), true);
  assert.deepEqual(rows.map(row => row.key), ['group:1', 'group:1:m1', 'group:1:m2']);

  assert.equal(stepBrowserActiveRow(rows, null, 'down'), 'group:1');
  assert.equal(stepBrowserActiveRow(rows, 'group:1', 'down'), 'group:1:m1');
  assert.equal(stepBrowserActiveRow(rows, 'group:1:m1', 'down'), 'group:1:m2');
  assert.equal(stepBrowserActiveRow(rows, 'group:1:m2', 'down'), 'group:1:m2');
  assert.equal(stepBrowserActiveRow(rows, 'group:1:m2', 'up'), 'group:1:m1');
  assert.equal(browserEdgeActiveRow(rows, 'first'), 'group:1');
  assert.equal(browserEdgeActiveRow(rows, 'last'), 'group:1:m2');
  assert.equal(browserEdgeActiveRow([], 'first'), null);
  assert.equal(browserEdgeActiveRow([], 'last'), null);

  // Enter targets are judged on the same filtered rows: Member 1 has real
  // entity ids, Member 2 has none, and the parent group has no target.
  assert.equal(browserNodeIsActionable(rows[0].node), false);
  assert.equal(browserNodeIsActionable(rows[1].node), true);
  assert.equal(browserNodeIsActionable(rows[2].node), false);

  const planRows = flattenVisibleRows(
    browserSectionsForView(TREE_SECTIONS, 'views', 'plan', fakeTranslate),
    new Set(),
    new Set(),
    true,
  );
  assert.equal(planRows.find(row => row.key === 'view:a:child')?.node.command,
    'VIEW RESTORE Plan Child');
  assert.equal(browserNodeIsActionable({ key: 'x', kind: 'view', label: 'x' }), false);
});

test('clampMenuPosition keeps the fixed menu inside the viewport on every edge', () => {
  assert.deepEqual(clampMenuPosition(10, 20, 100, 80, 1000, 800), { x: 10, y: 20 });
  assert.deepEqual(clampMenuPosition(0, 0, 100, 80, 1000, 800), { x: 0, y: 0 });
  assert.deepEqual(clampMenuPosition(950, 780, 100, 80, 1000, 800), { x: 900, y: 720 },
    'right/bottom overflow slides the menu fully inside');
  assert.deepEqual(clampMenuPosition(900, 720, 100, 80, 1000, 800), { x: 900, y: 720 },
    'an exactly fitting position is unchanged');
  assert.deepEqual(clampMenuPosition(950, 10, 100, 80, 1000, 800), { x: 900, y: 10 });
  assert.deepEqual(clampMenuPosition(10, 780, 100, 80, 1000, 800), { x: 10, y: 720 });
  assert.deepEqual(clampMenuPosition(-50, -10, 100, 80, 1000, 800), { x: 0, y: 0 },
    'negative coordinates pin to the top-left edge');
  assert.deepEqual(clampMenuPosition(500, 500, 200, 100, 150, 90), { x: 0, y: 0 },
    'a viewport smaller than the menu pins to the origin instead of a negative slot');
  assert.deepEqual(clampMenuPosition(Number.NaN, Number.POSITIVE_INFINITY, 100, 80, 1000, 800),
    { x: 0, y: 0 }, 'non-finite input falls back to the origin');
  assert.deepEqual(clampMenuPosition(40, 40, 100, 80, 0, 0), { x: 0, y: 0 });
});
