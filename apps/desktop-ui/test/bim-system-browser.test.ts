// The BIM System Browser panel: its pure grouping model, its bounded paged
// loader, the live tray panel kind, its ribbon action and the catalog keys.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import {
  SYSTEM_BROWSER_CATEGORIES,
  SYSTEM_DISCIPLINES,
  systemBrowserGroups,
  systemDisciplineOf,
} from '../src/domains/bim/system-browser-model.ts';
import {
  loadSystemBrowserRows,
  MAX_SYSTEM_BROWSER_ROWS,
} from '../src/domains/bim/system-browser-load.ts';
import { BIM_TRAY } from '../src/domains/bim/tray.ts';
import { BIM_RIBBON_TABS } from '../src/domains/bim/ribbon.ts';
import { SHELL_ACTIONS } from '../src/ribbon/actions.ts';
import { PANEL_ACTIONS } from '../src/chrome/panel-actions.ts';
import { domainStoreSnapshot, resetDomainStore } from '../src/domains/store.ts';
import { readCatalog } from './helpers.ts';
import {
  registerPluginUi, resetDomainUi, uiLayoutFor, unregisterPluginUi,
} from '../src/domains/ui/registry.ts';

function row(category: string | null, name: string | null, entityIds: number[]) {
  return {
    object: { kind: 'entity' as const, entityId: entityIds[0] ?? 0 },
    entityIds,
    category,
    name,
    levelName: null,
    typeName: null,
    materialName: null,
    source: null,
    evidence: 'declared',
    propertySummary: [],
  };
}

function answer(
  rows: unknown[],
  total: number,
  offset: number,
  limit: number,
  revision = 1,
) {
  return {
    databaseId: 1,
    revision,
    total,
    offset,
    limit,
    stale: false,
    rows,
    summary: { total, byCategory: [], byLevel: [], byType: [], byMaterial: [] },
  };
}

test('the browser has exactly three disciplines and the 11 MEP categories in host order', () => {
  assert.deepEqual(SYSTEM_DISCIPLINES.map(entry => entry.id), ['mechanical', 'plumbing', 'electrical']);
  assert.deepEqual(
    SYSTEM_DISCIPLINES.map(entry => entry.labelKey),
    ['bim.panel.mechanical', 'bim.system_browser.plumbing', 'bim.panel.electrical'],
  );
  assert.deepEqual(SYSTEM_BROWSER_CATEGORIES, [
    'duct', 'duct_fitting', 'mechanical_equipment', 'hvac_zone',
    'pipe', 'pipe_fitting', 'plumbing_fixture',
    'cable_tray', 'conduit', 'electrical_equipment', 'lighting_fixture',
  ]);
  assert.equal(systemDisciplineOf('duct'), 'mechanical');
  assert.equal(systemDisciplineOf('Duct'), 'mechanical', 'category matching folds case');
  assert.equal(systemDisciplineOf(' hvac_zone '), 'mechanical', 'trimmed category');
  assert.equal(systemDisciplineOf('pipe_fitting'), 'plumbing');
  assert.equal(systemDisciplineOf('lighting_fixture'), 'electrical');
  assert.equal(systemDisciplineOf('wall'), null);
  assert.equal(systemDisciplineOf(null), null);
});

test('rows are grouped into the fixed categories, deduped and non-MEP rows ignored', () => {
  const groups = systemBrowserGroups([
    row('duct', '  D1 ', [10]),
    row('pipe', null, [11, 12]),
    row('duct', '', [13]),
    row('Duct', 'Case D2', [18]),
    row('duct', 'Duplicate D1', [10]),
    row('wall', 'W1', [14]),
    row('mechanical_equipment', 'AHU 1', [15]),
    row('conduit', 'C1', [16]),
    row('hvac_zone', 'Zone A', [17]),
  ]);
  const mechanical = groups.find(group => group.id === 'mechanical');
  assert.equal(mechanical?.count, 5);
  assert.deepEqual(mechanical?.categories.map(entry => entry.category), [
    'duct', 'mechanical_equipment', 'hvac_zone',
  ]);
  const duct = mechanical?.categories.find(entry => entry.category === 'duct');
  assert.equal(duct?.labelKey, 'bim.item.duct');
  assert.equal(duct?.count, 3, 'the duplicate entity row is shown once');
  assert.equal(duct?.rows[0].name, 'D1', 'the name is trimmed');
  assert.equal(duct?.rows[1].name, null, 'a blank name stays unset');
  assert.equal(duct?.rows[2].name, 'Case D2');
  assert.equal(duct?.rows[0].key, 'entity:10');
  const plumbing = groups.find(group => group.id === 'plumbing');
  assert.equal(plumbing?.count, 1);
  assert.equal(plumbing?.categories[0].rows[0].name, null);
  assert.deepEqual(plumbing?.categories[0].rows[0].entityIds, [11, 12]);
  const electrical = groups.find(group => group.id === 'electrical');
  assert.equal(electrical?.count, 1);
  assert.deepEqual(electrical?.categories.map(entry => entry.category), ['conduit']);
});

test('an empty or non-MEP row set yields three empty disciplines', () => {
  for (const rows of [[], [row('wall', 'W1', [1])]]) {
    const groups = systemBrowserGroups(rows);
    assert.deepEqual(groups.map(group => group.id), ['mechanical', 'plumbing', 'electrical']);
    assert.ok(groups.every(group => group.count === 0 && group.categories.length === 0));
  }
});

test('the loader asks only for MEP categories and pages by the answer window', async () => {
  const calls: { offset: number; limit: number; categories: readonly string[] }[] = [];
  const invoke = async (_command: string, args?: Record<string, unknown>) => {
    const request = args as { offset: number; limit: number; filter: { categories: string[] } };
    calls.push({
      offset: request.offset,
      limit: request.limit,
      categories: request.filter.categories,
    });
    const offset = request.offset;
    if (offset === 0) return answer([row('duct', 'D1', [1]), row('duct', 'D2', [2])], 5, 0, 2);
    if (offset === 2) return answer([row('pipe', 'P1', [3]), row('pipe', 'P2', [4])], 5, 2, 2);
    return answer([], 5, offset, 2);
  };
  const result = await loadSystemBrowserRows(invoke, { maxRows: 3, pageSize: 2 });
  assert.equal(result.phase, 'ready');
  assert.equal(result.total, 5);
  assert.equal(result.rows.length, 3);
  assert.equal(result.truncated, true);
  assert.deepEqual(result.rows.map(entry => entry.name), ['D1', 'D2', 'P1']);
  assert.deepEqual(calls.map(call => [call.offset, call.limit]), [[0, 2], [2, 2]]);
  for (const call of calls) assert.deepEqual(call.categories, SYSTEM_BROWSER_CATEGORIES);
});

test('the loader advances by offset+limit when a malformed row is skipped', async () => {
  const offsets: number[] = [];
  const invoke = async (_command: string, args?: Record<string, unknown>) => {
    const request = args as { offset: number; limit: number };
    offsets.push(request.offset);
    if (request.offset === 0) {
      return answer([
        row('duct', 'D1', [1]),
        { object: { kind: 'entity', entityId: 'bad' } },
      ], 2, 0, 2);
    }
    return answer([], 2, request.offset, 2);
  };
  const result = await loadSystemBrowserRows(invoke, { maxRows: 10, pageSize: 2 });
  assert.deepEqual(offsets, [0, 2], 'the skipped row must not pull the next offset back to 1');
  assert.equal(result.phase, 'ready');
  assert.equal(result.rows.length, 1);
  assert.equal(result.total, 2);
  assert.equal(result.truncated, true);
});

test('the loader reports empty, stale, unsupported, waiting, invalid and thrown failures', async () => {
  const empty = await loadSystemBrowserRows(async () => answer([], 0, 0, 100));
  assert.equal(empty.phase, 'empty');
  assert.equal(empty.rows.length, 0);

  let page = 0;
  const stale = await loadSystemBrowserRows(async () => {
    page += 1;
    return page === 1
      ? answer([row('duct', 'D1', [1])], 2, 0, 1, 1)
      : answer([row('duct', 'D2', [2])], 2, 1, 1, 2);
  }, { maxRows: 10, pageSize: 1 });
  assert.equal(stale.phase, 'stale');
  assert.equal(stale.reason, 'bim.stale');

  const cases: [() => Promise<unknown>, string][] = [
    [async () => { throw new Error('unsupported-runtime: bimQuery'); }, 'unsupported'],
    [async () => { throw new Error('cad_waiting'); }, 'waiting'],
    [async () => ({}), 'error'],
    [async () => { throw new Error('boom'); }, 'error'],
  ];
  for (const [invoke, phase] of cases) {
    const result = await loadSystemBrowserRows(invoke);
    assert.equal(result.phase, phase);
    assert.ok(result.reason !== null && result.reason.length > 0);
  }
});

test('the loader stops before the next request once cancellation is requested', async () => {
  let calls = 0;
  let stopped = false;
  const result = await loadSystemBrowserRows(async () => {
    calls += 1;
    stopped = true;
    return answer([row('duct', 'D1', [1])], 5, 0, 1);
  }, { maxRows: 10, pageSize: 1, isCancelled: () => stopped });
  assert.equal(calls, 1);
  assert.equal(result.phase, 'empty');
  assert.equal(MAX_SYSTEM_BROWSER_ROWS, 1000);
});

test('the tray exposes the live browser panel and its ribbon row is the action', () => {
  const panel = BIM_TRAY.find(entry => entry.id === 'bim.system_browser');
  assert.equal(panel?.kind, 'bimSystemBrowser');
  assert.equal(panel?.pendingKey, undefined);
  assert.equal(panel?.titleKey, 'bim.item.system_browser');
  const systems = BIM_RIBBON_TABS.find(tab => tab.id === 'bim.systems');
  const item = systems?.panels.flatMap(entry => [...entry.items])
    .find(entry => entry.id === 'bim.system_browser');
  assert.equal(item?.action, SHELL_ACTIONS.systemBrowser);
  assert.equal(item?.command, undefined);
  assert.equal(item?.pendingKey, undefined);
  resetDomainStore();
  PANEL_ACTIONS.systemBrowser();
  assert.equal(domainStoreSnapshot().focusedPanel, 'bim.system_browser');
  assert.equal(domainStoreSnapshot().trayHidden, false);
  resetDomainStore();
});

test('the registry accepts the browser panel kind and rejects an unknown one', () => {
  resetDomainUi();
  try {
    registerPluginUi({
      id: 'test.bim-system-browser',
      domain: 'bim',
      tray: [{ id: 'test.browser', titleKey: 'bim.item.system_browser', kind: 'bimSystemBrowser' }],
    });
    assert.deepEqual(uiLayoutFor('bim').tray?.map(entry => entry.kind), ['bimSystemBrowser']);
    assert.equal(unregisterPluginUi('test.bim-system-browser'), true);
    assert.throws(
      () => registerPluginUi({
        id: 'test.bad-browser',
        domain: 'bim',
        tray: [{ id: 'test.bad', titleKey: 'bim.item.system_browser', kind: 'not-a-kind' }],
      }),
      /domain\.ui: patch test\.bad-browser/,
    );
  } finally {
    resetDomainUi();
  }
});

test('the panel uses the loader, distinguishes every state and selects through the host', async () => {
  const source = await readFile(
    new URL('../src/domains/bim/BimSystemBrowser.tsx', import.meta.url), 'utf8',
  );
  for (const token of [
    'loadSystemBrowserRows', 'systemBrowserGroups', 'selectBimEntities',
    'MAX_SYSTEM_BROWSER_ROWS', 'isCancelled: () => cancelled',
    "state.phase === 'unsupported'", "state.phase === 'error'", "state.phase === 'stale'",
    "state.phase === 'empty'", "state.phase === 'no-document'", 'state.truncated',
    'bim.system_browser.hint', 'bim.system_browser.empty', 'bim.system_browser.truncated',
    'bim.select_failed', 'bim.read_failed', 'bim.refresh', 'bim.stale',
    'bim.dock.browser.no_document', 'bim.schedule.unsupported',
    'disabled={selecting || row.entityIds.length === 0}', 'row.entityIds',
  ]) assert.ok(source.includes(token), `BimSystemBrowser.tsx is missing ${token}`);
  const loader = await readFile(
    new URL('../src/domains/bim/system-browser-load.ts', import.meta.url), 'utf8',
  );
  for (const token of [
    'SYSTEM_BROWSER_CATEGORIES', 'BIM_QUERY_COMMAND', 'buildBimQuery(filter, offset, pageSize)',
    'parseBimQueryAnswer', 'bimRowKey', 'parsed.offset + parsed.limit',
    'databaseId', 'revision', 'isCancelled', 'MAX_SYSTEM_BROWSER_ROWS',
  ]) assert.ok(loader.includes(token), `system-browser-load.ts is missing ${token}`);
});

test('the four browser keys resolve in both catalogs with the real templates', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  assert.equal(zh['bim.system_browser.plumbing'], '管道');
  assert.equal(en['bim.system_browser.plumbing'], 'Plumbing');
  assert.ok(zh['bim.system_browser.empty'].includes('MEP'));
  assert.ok(en['bim.system_browser.empty'].includes('MEP'));
  assert.ok(zh['bim.system_browser.hint'].includes('选择'));
  assert.ok(en['bim.system_browser.hint'].includes('Select'));
  assert.ok(zh['bim.system_browser.truncated'].includes('{loaded}'));
  assert.ok(zh['bim.system_browser.truncated'].includes('{total}'));
  assert.ok(zh['bim.system_browser.truncated'].includes('MEP'));
  assert.ok(en['bim.system_browser.truncated'].includes('{loaded}'));
  assert.ok(en['bim.system_browser.truncated'].includes('{total}'));
  assert.ok(zh['bim.dock.browser.no_document'].length > 0);
  assert.ok(zh['bim.stale'].length > 0);
  assert.ok(zh['bim.refresh'].length > 0);
});
