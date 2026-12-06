// The BIM schedule tray's pure model and its registry kind.
//
// The schedule is a projection of the host's own `cad_bim_query` answer: the
// facet summary is the group list and a drill-down is a single-facet filter. The
// contracts here pin sorting, the single-field filter, the unset row values and
// the fact that the tray kind is registered (a `pending` panel would have hidden
// the live report).
import test from 'node:test';
import assert from 'node:assert/strict';
import {
  SCHEDULE_GROUPS,
  scheduleActiveKey,
  scheduleFilter,
  scheduleGroupLabelKey,
  scheduleGroups,
  scheduleRows,
} from '../src/domains/bim/schedule-model.ts';
import { BIM_TRAY } from '../src/domains/bim/tray.ts';
import {
  registerDomainUi,
  registerPluginUi,
  resetDomainUi,
  unregisterPluginUi,
  uiLayoutFor,
} from '../src/domains/ui/registry.ts';
import type { BimSummary } from '../src/bim/bim-query.ts';

const SUMMARY: BimSummary = {
  total: 7,
  byCategory: [
    { key: 'wall', name: 'Walls', count: 5 },
    { key: 'door', name: null, count: 2 },
  ],
  byLevel: [{ key: 'L1', name: 'Level 1', count: 7 }],
  byType: [],
  byMaterial: [{ key: 'concrete', name: 'Concrete', count: 3 }],
};

const ROW = {
  object: { kind: 'entity' as const, entityId: 4 },
  entityIds: [4],
  category: 'wall',
  name: null,
  levelName: 'Level 1',
  typeName: null,
  materialName: 'Concrete',
  source: null,
  evidence: 'declared',
  propertySummary: [],
};

test('the schedule groups are the four host facets in the fixed order', () => {
  assert.deepEqual(SCHEDULE_GROUPS, ['category', 'level', 'type', 'material']);
  assert.equal(scheduleGroupLabelKey('category'), 'bim.facet.category');
  assert.equal(scheduleGroupLabelKey('material'), 'bim.facet.material');
});

test('one group list is the host facets, biggest first, with no invented bucket', () => {
  const categories = scheduleGroups(SUMMARY, 'category');
  assert.deepEqual(categories.map(group => group.key), ['wall', 'door']);
  assert.deepEqual(categories.map(group => group.count), [5, 2]);
  assert.equal(categories[1].name, null, 'a host facet without a name stays unnamed');
  assert.deepEqual(scheduleGroups(SUMMARY, 'type'), [], 'an empty facet list is empty');
  assert.deepEqual(scheduleGroups(null, 'category'), [], 'no summary is no groups');
});

test('a drill-down is one facet and clears every other filter term', () => {
  const walls = scheduleFilter('category', 'wall');
  assert.deepEqual(walls, {
    categories: ['wall'],
    levels: [],
    types: [],
    materials: [],
    property: null,
    evidence: null,
  });
  assert.deepEqual(scheduleFilter('level', 'L1').levels, ['L1']);
  assert.deepEqual(scheduleFilter('type', null), scheduleFilter('category', null));
  assert.equal(scheduleActiveKey(walls, 'category'), 'wall');
  assert.equal(scheduleActiveKey(walls, 'level'), null);
  assert.equal(scheduleActiveKey(scheduleFilter('category', null), 'category'), null);
});

test('rows keep the host values and render an unset name as unset', () => {
  const [row] = scheduleRows([ROW], 'category');
  assert.equal(row.key, 'entity:4');
  assert.equal(row.group.unset, false);
  assert.equal(row.group.value, 'wall');
  assert.equal(row.view.name.unset, true, 'a null name is an explicit unset, not an empty cell');
  assert.equal(row.view.type.unset, true);
  assert.deepEqual(row.entityIds, [4]);
  assert.deepEqual(scheduleRows(null, 'category'), []);
});

test('the tray exposes a live schedule panel and the registry accepts its kind', () => {
  const panel = BIM_TRAY.find(entry => entry.id === 'bim.schedule_view');
  assert.equal(panel?.kind, 'bimSchedule', 'the schedule panel is not pending');
  assert.equal(panel?.pendingKey, undefined);

  resetDomainUi();
  try {
    registerPluginUi({
      id: 'test.bim-schedule',
      domain: 'bim',
      tray: [{ id: 'test.schedule', titleKey: 'bim.panel.schedules', kind: 'bimSchedule' }],
    });
    assert.deepEqual(
      uiLayoutFor('bim').tray?.map(entry => entry.kind),
      ['bimSchedule'],
    );
    assert.equal(unregisterPluginUi('test.bim-schedule'), true);
    assert.throws(
      () => registerPluginUi({
        id: 'test.bad-schedule',
        domain: 'bim',
        tray: [{ id: 'test.bad', titleKey: 'bim.panel.schedules', kind: 'not-a-kind' }],
      }),
      /domain\.ui: patch test\.bad-schedule/,
    );
  } finally {
    resetDomainUi();
  }
});
