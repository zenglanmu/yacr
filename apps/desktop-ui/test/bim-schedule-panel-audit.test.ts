// BIM Schedules panel audit.
//
// The panel is a report over the same `cad_bim_query` answer the browse panel
// reads: groups come from the host facet summary, a drill-down is one facet
// filter, a row press asks the host to select that component's geometry ids.
// This suite pins the visible state matrix (no document / loading / waiting /
// unsupported / error / stale / empty / filtered-empty / ready), the
// accessibility attributes and disabled gates, the stable host-derived keys,
// the single query/selection seam (no second IPC path, no status writes, no
// file I/O, no new catalog key, no hard-coded copy), and the scoped CSS
// conventions (touch targets, narrow-tray overflow).
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import { createBimStore } from '../src/bim/bim-store.ts';
import { BIM_QUERY_COMMAND } from '../src/bim/bim-query.ts';
import { BIM_SELECT_COMMAND } from '../src/bim/selection.ts';
import {
  scheduleActiveKey,
  scheduleFilter,
  scheduleGroups,
  schedulePanelPhase,
  scheduleRows,
} from '../src/domains/bim/schedule-model.ts';

const CJK = /[\u3400-\u4dbf\u4e00-\u9fff\u3000-\u303f\uff00-\uffef]/;
const PRODUCT = /\b(?:Revit|AutoCAD|YACR|SolidWorks|ArchiCAD)\b/i;
const FILE_IO = /\bfetch\s*\(|\bXMLHttpRequest\b|localStorage|sessionStorage|@tauri-apps|node:fs|\breadFile\b|\bwriteFile\b/;
const STATUS_WRITE = /shell\.status(?:\.[A-Za-z0-9_]+)?\s*(?:=(?!=)|\+\+|--)/;

function stripComments(text) {
  return text.replace(/\/\*[\s\S]*?\*\//g, '').replace(/^\s*\/\/.*$/gm, '');
}

function keyClosure(text) {
  return [...new Set([...text.matchAll(/\bt\(\s*'([^']+)'/g)].map(match => match[1]))].sort();
}

function escapeRegExp(text) {
  return text.replace(/[.*+?^${}()|[\]\\]/g, '\\$&');
}

function declarations(css, selector) {
  const pattern = new RegExp(`(?:^|\\n)\\s*${escapeRegExp(selector)}\\s*\\{([^}]*)\\}`, 'g');
  const out = {};
  let match;
  while ((match = pattern.exec(css)) !== null) {
    const body = match[1].replace(/\/\*[\s\S]*?\*\//g, '');
    for (const part of body.split(';')) {
      const colon = part.indexOf(':');
      if (colon < 0) continue;
      out[part.slice(0, colon).trim()] = part.slice(colon + 1).replace(/\s+/g, ' ').trim();
    }
  }
  return out;
}

function px(value) {
  const match = /^(-?[\d.]+)px$/.exec(value ?? '');
  return match === null ? Number.NaN : Number(match[1]);
}

function selectorsOf(css) {
  const code = css.replace(/\/\*[\s\S]*?\*\//g, '');
  const out = [];
  const pattern = /([^{}]+)\{/g;
  let match;
  while ((match = pattern.exec(code)) !== null) {
    for (const part of match[1].split(',')) {
      const selector = part.trim();
      if (selector !== '') out.push(selector);
    }
  }
  return out;
}

function wireRow(overrides = {}) {
  return {
    object: { kind: 'source', connector: 'ifc', documentId: 'doc', id: 'g1' },
    entityIds: [7],
    category: 'IfcWall',
    name: 'Basic Wall',
    levelName: 'Level 1',
    typeName: 'Basic Wall',
    materialName: 'Concrete',
    source: { connector: 'ifc', documentId: 'doc', id: 'g1', nativeId: '22' },
    evidence: 'declared',
    propertySummary: [{ name: 'Pset_WallCommon', count: 3 }],
    ...overrides,
  };
}

function wireSummary(overrides = {}) {
  return {
    total: 1,
    byCategory: [{ key: 'ifcwall', name: 'IfcWall', count: 1 }],
    byLevel: [{ key: 'Level 1', name: 'Level 1', count: 1 }],
    byType: [],
    byMaterial: [{ key: 'Concrete', name: 'Concrete', count: 1 }],
    ...overrides,
  };
}

function page(overrides = {}) {
  return {
    databaseId: 1,
    revision: 1,
    total: 1,
    offset: 0,
    limit: 100,
    stale: false,
    rows: [wireRow()],
    summary: wireSummary(),
    ...overrides,
  };
}

function fakeInvoke(handler) {
  const calls = [];
  const invoke = async (command, args) => {
    calls.push({ command, args });
    return handler(command, args, calls);
  };
  return { calls, invoke };
}

function deferred() {
  let resolve;
  let reject;
  const promise = new Promise((res, rej) => { resolve = res; reject = rej; });
  return { promise, resolve, reject };
}

function panelPhaseOf(store, documentOpen = true) {
  const state = store.getState();
  return schedulePanelPhase({
    documentOpen,
    phase: state.phase,
    page: state.page,
    summary: state.summary,
    rows: state.rows,
  });
}

test('the Schedules panel state matrix follows the real store phases', async () => {
  // No document is a shell fact, never inferred from an empty answer.
  assert.equal(
    schedulePanelPhase({ documentOpen: false, phase: 'idle', page: null, summary: null, rows: [] }),
    'no-document',
  );
  assert.equal(
    schedulePanelPhase({
      documentOpen: false,
      phase: 'ready',
      page: { stale: false },
      summary: wireSummary(),
      rows: [wireRow()],
    }),
    'no-document',
    'a cached document state never claims to describe a closed document',
  );

  // Loading: the first read owns the loading state and stays busy until the
  // host answers.
  {
    const pending = deferred();
    const { invoke } = fakeInvoke(() => pending.promise);
    const store = createBimStore(invoke, { schedule: run => run(), cancel: () => {} });
    const loading = store.load();
    assert.equal(store.getState().phase, 'loading');
    assert.equal(store.getState().page, null);
    assert.equal(panelPhaseOf(store), 'loading');
    pending.resolve(page());
    await loading;
    assert.equal(panelPhaseOf(store), 'ready');
    assert.equal(store.getState().rows.length, 1);
  }

  // Waiting: `cad_waiting` is a live "still loading" state, not an empty drawing.
  {
    const { invoke } = fakeInvoke(() => { throw new Error('cad_waiting'); });
    const store = createBimStore(invoke);
    await store.load();
    assert.equal(panelPhaseOf(store), 'waiting');
    assert.equal(store.getState().error, null);
  }

  // Unsupported: the carrier has no BIM query channel.
  {
    const { invoke } = fakeInvoke(() => { throw new Error('unsupported-runtime: bimQuery'); });
    const store = createBimStore(invoke);
    await store.load();
    assert.equal(panelPhaseOf(store), 'unsupported');
    assert.equal(store.getState().error?.reason, 'unsupported-runtime: bimQuery');
  }

  // Error with nothing to show.
  {
    const { invoke } = fakeInvoke(() => { throw new Error('host exploded'); });
    const store = createBimStore(invoke);
    await store.load();
    assert.equal(panelPhaseOf(store), 'error');
    assert.equal(store.getState().error?.reason, 'host exploded');
  }

  // Empty drawing: the host answered a real zero-component page.
  {
    const { invoke } = fakeInvoke(() => page({
      total: 0,
      rows: [],
      summary: wireSummary({ total: 0, byCategory: [], byLevel: [], byType: [], byMaterial: [] }),
    }));
    const store = createBimStore(invoke);
    await store.load();
    assert.equal(panelPhaseOf(store), 'empty');
  }

  // Filtered empty: a drill-down matched nothing while the document facet
  // summary still lists the drawing's values.
  {
    const { invoke } = fakeInvoke((command, args) => {
      if (args?.filter?.categories?.length === 1) {
        return page({
          total: 0,
          rows: [],
          summary: wireSummary({ total: 0, byCategory: [], byLevel: [], byType: [], byMaterial: [] }),
        });
      }
      return page();
    });
    const store = createBimStore(invoke, { schedule: run => run(), cancel: () => {} });
    await store.load();
    assert.equal(panelPhaseOf(store), 'ready');
    store.setFilter(scheduleFilter('category', 'door'));
    await new Promise(resolve => setImmediate(resolve));
    assert.equal(store.getState().phase, 'filtered-empty');
    assert.equal(panelPhaseOf(store), 'filtered-empty');
    assert.equal(store.getState().summary?.total, 1, 'facet list still describes the drawing');
  }

  // A host stale flag stays `ready` and the panel marks the page stale.
  {
    const { invoke } = fakeInvoke(() => page({ stale: true }));
    const store = createBimStore(invoke);
    await store.load();
    assert.equal(panelPhaseOf(store), 'ready');
    assert.equal(store.getState().page?.stale, true);
  }

  // A `bim.stale` refusal keeps the last good rows and turns the stale banner
  // on; it is not an error with the table blanked out.
  {
    let stale = false;
    const { invoke } = fakeInvoke(() => {
      if (stale) throw new Error('bim.stale: the query document is not the open document');
      return page();
    });
    const store = createBimStore(invoke);
    await store.load();
    stale = true;
    await store.refresh();
    const state = store.getState();
    assert.equal(state.phase, 'ready');
    assert.equal(state.page?.stale, true);
    assert.equal(state.rows.length, 1, 'stale refusal keeps the last good rows');
    assert.equal(state.error, null);
    assert.equal(panelPhaseOf(store), 'ready');
  }

  // A later refresh failure keeps the old rows visible AND publishes the
  // error beside them, so the panel must not hide it while rows exist.
  {
    let fail = false;
    const { invoke } = fakeInvoke(() => {
      if (fail) throw new Error('refresh failed');
      return page();
    });
    const store = createBimStore(invoke);
    await store.load();
    fail = true;
    await store.refresh();
    const state = store.getState();
    assert.equal(panelPhaseOf(store), 'ready', 'old rows stay visible');
    assert.equal(state.rows.length, 1);
    assert.equal(state.error?.reason, 'refresh failed');
  }
});

test('the Schedules panel renders every state branch, including stale and errors beside old rows', async () => {
  const source = await readModule('domains/bim/BimSchedule.tsx');
  for (const branch of [
    'schedulePanelPhase({',
    "panelPhase === 'no-document'",
    "panelPhase === 'unsupported'",
    "panelPhase === 'loading' || panelPhase === 'waiting'",
    "panelPhase === 'empty' || panelPhase === 'filtered-empty'",
    "state.error !== null && panelPhase !== 'unsupported' && panelPhase !== 'no-document'",
    'state.page?.stale ?',
    "t('bim.stale')",
    "t('bim.stale_refresh')",
    "t('bim.dock.browser.no_document')",
    "t('bim.read_failed'",
  ]) assert.ok(source.includes(branch), `missing state branch ${branch}`);

  // No document issued no query: the shell fact gates both the mount read and
  // the document-switch reload.
  assert.match(source, /if \(documentLabel !== null\) void store\.load\(\);/);
  assert.match(source, /store\.reset\(\);\s*\n\s*if \(documentLabel !== null\) void store\.load\(\);/);
  assert.match(source, /disabled=\{busy \|\| documentLabel === null\}/);
  assert.match(source, /disabled=\{busy\}/, 'the stale refresh is busy-gated');
  assert.match(source, /role="status"/);
  assert.match(source, /role="alert"/);
  assert.match(source, /disabled=\{!canExport\}/);
  assert.match(source, /disabled=\{!canWriteTable\}/);
  // The pager only lists a page that belongs to the current filter.
  assert.match(source, /const pageIsCurrent = sameBimFilter\(state\.filter, state\.queriedFilter\);/);
  assert.match(source, /\{info\.total > 0 && pageIsCurrent \? \(/);
});

test('the Schedules panel keeps accessibility, stable keys and the one host seam', async () => {
  const source = await readModule('domains/bim/BimSchedule.tsx');
  assert.match(source, /role="group" aria-label=\{t\(scheduleGroupLabelKey\(kind\)\)\}/);
  assert.match(source, /aria-pressed=\{active === null\}/);
  assert.match(source, /aria-pressed=\{on\}/);
  assert.match(source, /title=\{t\(on \? 'bim\.facet\.remove' : 'bim\.facet\.filter_hint', \{ name \}\)\}/);
  assert.match(source, /key=\{group\.key\}/);
  assert.match(source, /key=\{row\.key\}/);
  assert.doesNotMatch(source, /key=\{index\}|key=\{i\}/);
  assert.match(source, /title=\{t\('bim\.row\.select_hint'\)\}/);
  assert.match(source, /aria-label=\{`\$\{t\('bim\.schedule\.select'\)\} \$\{fieldText\(t, row\.view\.name\)\}`\}/);
  assert.match(source, /disabled=\{row\.entityIds\.length === 0\}/);
  assert.match(source, /onClick=\{\(\) => \{ void store\.select\(row\.entityIds\); \}\}/);
  assert.match(source, /disabled=\{busy \|\| !info\.hasPrev\}/);
  assert.match(source, /disabled=\{busy \|\| !info\.hasNext\}/);
  assert.match(source, /title=\{t\('bim\.refresh'\)\}/);
  assert.match(source, /title=\{t\('bim\.stale_refresh'\)\}/);
  assert.match(source, /title=\{fieldText\(t, row\.view\.name\)\}/);

  // One data path: the shared query store reads `cad_bim_query` and selects
  // through `cad_select_entities`; the panel never invokes a second channel.
  assert.match(source, /createBimStore\(invoke\)/);
  assert.equal(source.includes("invoke('cad_command'"), false, 'no second command channel');
  assert.match(source, /shell\.runCommand\(exportCommand\)/);
  assert.match(source, /shell\.runCommand\(tableCommand\)/);
  assert.doesNotMatch(source, FILE_IO);
  assert.doesNotMatch(source, STATUS_WRITE);
  assert.doesNotMatch(source, /shell\.status\s*=/);
  assert.equal(CJK.test(source), false, 'no hard-coded CJK in the panel');
  assert.doesNotMatch(stripComments(source), PRODUCT, 'no reference product name');

  // The query/selection walk really uses the two host seams with the host's
  // own values.
  const { calls, invoke } = fakeInvoke((command, args) => {
    if (command === BIM_SELECT_COMMAND) return { accepted: true };
    return page();
  });
  const store = createBimStore(invoke, { schedule: run => run(), cancel: () => {} });
  await store.load();
  assert.equal(calls[0].command, BIM_QUERY_COMMAND);
  assert.deepEqual(calls[0].args.filter, {
    categories: [], levels: [], types: [], materials: [], property: null, evidence: null,
  });
  const rows = scheduleRows(store.getState().rows, 'category');
  assert.equal(rows.length, 1);
  assert.deepEqual(rows[0].entityIds, [7]);
  const result = await store.select(rows[0].entityIds);
  assert.equal(result.kind, 'ok');
  assert.equal(calls[1].command, BIM_SELECT_COMMAND);
  assert.deepEqual(calls[1].args, { entityIds: [7] });
});

test('the Schedules panel uses only existing catalog keys and no new copy', async () => {
  const source = await readModule('domains/bim/BimSchedule.tsx');
  assert.deepEqual(keyClosure(source), [
    'bim.dock.browser.no_document',
    'bim.empty',
    'bim.empty_hint',
    'bim.no_match',
    'bim.no_match_hint',
    'bim.page.next',
    'bim.page.prev',
    'bim.page.range',
    'bim.read_failed',
    'bim.refresh',
    'bim.row.select_hint',
    'bim.schedule.all',
    'bim.schedule.export',
    'bim.schedule.export_empty',
    'bim.schedule.export_hint',
    'bim.schedule.export_no_document',
    'bim.schedule.export_path',
    'bim.schedule.export_path_invalid',
    'bim.schedule.export_placeholder',
    'bim.schedule.export_unavailable',
    'bim.schedule.group_by',
    'bim.schedule.hint',
    'bim.schedule.select',
    'bim.schedule.table',
    'bim.schedule.table_empty',
    'bim.schedule.table_hint',
    'bim.schedule.table_invalid',
    'bim.schedule.table_no_document',
    'bim.schedule.table_no_sheet',
    'bim.schedule.table_unavailable',
    'bim.schedule.table_x',
    'bim.schedule.table_y',
    'bim.schedule.unsupported',
    'bim.schedule.waiting',
    'bim.select_failed',
    'bim.stale',
    'bim.stale_refresh',
    'bim.summary.matched',
    'bim.summary.total',
  ]);
  const model = await readModule('domains/bim/schedule-model.ts');
  assert.deepEqual(
    [...new Set([...model.matchAll(/'((?:bim|domain|tool|plot|host)\.[A-Za-z0-9_.]+)'/g)].map(match => match[1]))].sort(),
    ['bim.facet.category', 'bim.facet.level', 'bim.facet.material', 'bim.facet.type'],
  );
  assert.doesNotMatch(model, /from ['"]react|require\s*\(|invoke\(|fetch\(|node:fs/);

  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  for (const key of keyClosure(source)) {
    assert.equal(typeof zh[key], 'string', `zh ${key}`);
    assert.equal(typeof en[key], 'string', `en ${key}`);
    assert.ok(zh[key].trim() !== '', `zh ${key}`);
    assert.ok(en[key].trim() !== '', `en ${key}`);
  }
});

test('the Schedules panel rules are scoped, narrow-tray safe and keep 22px touch targets', async () => {
  const dockCss = await readModule('domains/bim/dock.css');
  const start = dockCss.indexOf('/* The live component schedule');
  const end = dockCss.indexOf('/* The BIM level manager');
  assert.ok(start >= 0 && end > start, 'the schedule CSS block exists');
  const css = dockCss.slice(start, end);
  assert.equal(CJK.test(css), false, 'schedule CSS has no CJK');
  assert.doesNotMatch(css, PRODUCT, 'schedule CSS has no product name');
  const selectors = selectorsOf(css);
  assert.ok(selectors.length > 0);
  for (const selector of selectors) {
    assert.ok(
      selector.startsWith('.bim-schedule') || selector.startsWith('.bim-dock .bim-schedule'),
      `schedule selector ${selector} is not scoped to .bim-schedule`,
    );
    if (/\.(?:concept-panel__|concept-rows)/.test(selector)) {
      assert.ok(
        selector.startsWith('.bim-dock '),
        `shared tray class must be nested under the dock: ${selector}`,
      );
    }
  }
  // The group rows are real buttons, not text: at least 22px tall.
  const groupRow = declarations(css, '.bim-schedule__group-row');
  assert.ok(px(groupRow['min-height']) >= 22, 'group row touch target');
  assert.equal(groupRow['min-width'], '0');
  assert.match(css, /\.bim-schedule__group-row > span:first-child \{[^}]*min-width:\s*0;[^}]*text-overflow:\s*ellipsis;/);
  // Long host names and values ellipsize instead of widening the tray.
  assert.equal(declarations(css, '.bim-schedule__rows')['min-width'], '0');
  const row = declarations(css, '.bim-schedule__rows li');
  assert.equal(row['min-width'], '0');
  assert.match(row['grid-template-columns'], /minmax\(0, 1fr\)/);
  assert.match(css, /\.bim-dock \.bim-schedule__rows \.concept-rows__label,\s*\.bim-dock \.bim-schedule__rows \.concept-rows__value \{[^}]*min-width:\s*0;[^}]*overflow:\s*hidden;[^}]*text-overflow:\s*ellipsis;/);
  // The stale banner, pager and export rows wrap rather than overflow.
  assert.equal(declarations(css, '.bim-schedule__stale')['flex-wrap'], 'wrap');
  assert.equal(declarations(css, '.bim-schedule__export')['flex-wrap'], 'wrap');
  assert.equal(declarations(css, '.bim-schedule__head')['flex-wrap'], 'wrap');
  assert.equal(declarations(css, '.bim-schedule__pager')['flex-wrap'], 'wrap');
  assert.match(
    declarations(css, '.bim-dock .bim-schedule__stale .concept-panel__hint')['overflow-wrap'] ?? '',
    /anywhere/,
  );
  assert.match(
    declarations(css, '.bim-dock .bim-schedule__pager .concept-panel__hint')['overflow-wrap'] ?? '',
    /anywhere/,
  );
  // No fixed width above the dock's inner width.
  const widthPattern = /[^{}]*\{([^}]*)\}/g;
  let rule;
  while ((rule = widthPattern.exec(css.replace(/\/\*[\s\S]*?\*\//g, ''))) !== null) {
    const width = /(?:^|;)\s*width:\s*([\d.]+)rem/.exec(rule[1]);
    if (width === null) continue;
    const rem = Number(width[1]);
    if (rem * 16 <= 274) continue;
    assert.match(rule[1], /max-width:\s*100%/, `${rem}rem width needs max-width:100%`);
  }
});
