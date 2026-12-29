// Project Browser 2026: single-tree search, expansion restoration, keyboard
// traversal over search results and context-menu viewport clamping.
//
// Pure-model contract tests only: no React, no DOM and no host calls.
import test from 'node:test';
import assert from 'node:assert/strict';
import { browserTreeForQuery } from '../src/domains/bim/dock-model.ts';
import {
  browserEdgeActiveRow,
  browserNodeIsActionable,
  browserVisibleNodeCount,
  clampMenuPosition,
  flattenVisibleRows,
  stepBrowserActiveRow,
} from '../src/domains/bim/project-browser-model.ts';

function fakeTranslate(key, params) {
  const table = {
    'fake.views': 'Views',
    'fake.legends': 'Legends',
    'fake.schedules': 'Schedules',
    'fake.sheets': 'Sheets',
    'fake.families': 'Families',
    'fake.groups': 'Groups',
    'fake.links': 'Links',
    'fake.views.empty': 'No views.',
    'fake.legends.empty': 'No legends.',
    'fake.schedules.empty': 'No schedules.',
    'fake.sheets.empty': 'No sheets.',
    'fake.families.empty': 'No families.',
    'fake.groups.empty': 'No groups.',
    'fake.links.empty': 'No links.',
  };
  let out = table[key] ?? key;
  for (const [name, value] of Object.entries(params ?? {})) {
    out = out.replaceAll(`{${name}}`, String(value));
  }
  return out;
}

// Every fixed group with a hit for "plan" except the honestly empty Legends
// group, so the canonical group order and the "only hit groups" rule are both
// visible.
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

test('a query searches every group in canonical order and keeps only hit groups', () => {
  const found = browserTreeForQuery(PLAN_SECTIONS, 'plan', fakeTranslate);
  assert.deepEqual(found.map(section => section.key), [
    'views', 'schedules', 'sheets', 'families', 'groups', 'links',
  ]);
  assert.equal(found.some(section => section.key === 'legends'), false,
    'the empty Legends group never renders a hit of its own');
  assert.deepEqual(found.map(section => section.nodes.map(node => node.label)), [
    ['Plan View'],
    ['Plan Schedule'],
    ['Plan Sheet'],
    ['Plan Family'],
    ['Plan Group'],
    ['Plan Link'],
  ]);
  assert.deepEqual(found.map(section => section.nodes.length), [1, 1, 1, 1, 1, 1]);
  assert.deepEqual(found.map(section => section.nodes[0].key), [
    'view:plan', 'schedule:plan', 'sheet:plan', 'family:plan', 'group:plan', 'link:plan',
  ]);

  assert.deepEqual(browserTreeForQuery(PLAN_SECTIONS, 'nothing', fakeTranslate), []);
  assert.deepEqual(browserTreeForQuery(PLAN_SECTIONS, 'legend', fakeTranslate), [],
    'Legends has no host rows to match');
});

test('clearing the query restores the complete tree and the stored expansion', () => {
  const collapsedSections = new Set(['views', 'groups', 'links']);
  const expandedNodes = new Set();

  const found = browserTreeForQuery(TREE_SECTIONS, 'plan', fakeTranslate);
  assert.deepEqual(found.map(section => section.key), ['views', 'links']);
  const searchRows = flattenVisibleRows(found, collapsedSections, expandedNodes, true);
  assert.deepEqual(searchRows.map(row => [row.key, row.depth]), [
    ['views', 0],
    ['view:a', 1],
    ['view:a:child', 2],
    ['links', 0],
    ['link:1', 1],
  ], 'search results are forced open regardless of the stored collapse set');

  // The stored sets were read, never mutated.
  assert.deepEqual([...collapsedSections], ['views', 'groups', 'links']);
  assert.deepEqual([...expandedNodes], []);

  const cleared = browserTreeForQuery(TREE_SECTIONS, '', fakeTranslate);
  assert.deepEqual(cleared.map(section => section.key), [
    'views', 'legends', 'groups', 'links',
  ], 'clearing the query restores the complete canonical tree');
  assert.deepEqual(
    flattenVisibleRows(cleared, collapsedSections, expandedNodes, false).map(row => row.key),
    ['views', 'legends', 'groups', 'links'],
    'the stored collapse state applies again after the query is cleared',
  );
  assert.deepEqual(
    browserTreeForQuery(TREE_SECTIONS, '  ', fakeTranslate).map(section => section.key),
    ['views', 'legends', 'groups', 'links'],
  );
});

test('search results keep parents and children for keyboard traversal and Enter', () => {
  const visible = browserTreeForQuery(TREE_SECTIONS, 'member', fakeTranslate);
  assert.deepEqual(visible.map(section => section.key), ['groups']);
  assert.equal(visible[0].nodes[0].label, 'Walls');
  assert.deepEqual(visible[0].nodes[0].children?.map(node => node.label), ['Member 1', 'Member 2']);

  const rows = flattenVisibleRows(visible, new Set(['groups']), new Set(), true);
  assert.deepEqual(rows.map(row => row.key), [
    'groups', 'group:1', 'group:1:m1', 'group:1:m2',
  ]);
  assert.equal(rows[0].kind, 'group');
  assert.equal(browserVisibleNodeCount(rows), 3, 'the root group header is not an item');

  assert.equal(stepBrowserActiveRow(rows, null, 'down'), 'groups');
  assert.equal(stepBrowserActiveRow(rows, 'groups', 'down'), 'group:1');
  assert.equal(stepBrowserActiveRow(rows, 'group:1', 'down'), 'group:1:m1');
  assert.equal(stepBrowserActiveRow(rows, 'group:1:m1', 'down'), 'group:1:m2');
  assert.equal(stepBrowserActiveRow(rows, 'group:1:m2', 'down'), 'group:1:m2');
  assert.equal(stepBrowserActiveRow(rows, 'group:1:m2', 'up'), 'group:1:m1');
  assert.equal(browserEdgeActiveRow(rows, 'first'), 'groups');
  assert.equal(browserEdgeActiveRow(rows, 'last'), 'group:1:m2');
  assert.equal(browserEdgeActiveRow([], 'first'), null);
  assert.equal(browserEdgeActiveRow([], 'last'), null);

  // Enter targets are judged on the same filtered rows: Member 1 has real
  // entity ids, Member 2 has none, and the parent group has no target.
  const nodeRows = rows.filter(row => row.kind === 'node');
  assert.equal(browserNodeIsActionable(nodeRows[0].node), false);
  assert.equal(browserNodeIsActionable(nodeRows[1].node), true);
  assert.equal(browserNodeIsActionable(nodeRows[2].node), false);

  const planRows = flattenVisibleRows(
    browserTreeForQuery(TREE_SECTIONS, 'plan', fakeTranslate),
    new Set(),
    new Set(),
    true,
  );
  const planChild = planRows.find(row => row.key === 'view:a:child');
  assert.equal(planChild?.kind, 'node');
  assert.equal(planChild?.node.command, 'VIEW RESTORE Plan Child');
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
