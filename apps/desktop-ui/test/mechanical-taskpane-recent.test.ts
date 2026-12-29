// Mechanical Task Pane Recent Files content panel.
//
// The panel is a real entry, placed after File Info and before the Options
// action, and it opens the new RecentFilesBody in the existing drawer. The body only
// reads the shipped `useRecentFiles()` controller (the same hook the start
// panel uses), renders the host's real list/state and dispatches the existing
// `recent.open`/`recent.pin` IPC wrappers; it adds no command, IPC, storage key
// or fabricated file. These assertions import the pure model and execute the
// state transitions, then read the body/component/stylesheet/i18n contracts as
// source text (the house style for region contracts).
import test from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { readCatalog, readModule } from './helpers.ts';
import {
  MECHANICAL_TASKPANE_ENTRIES,
  MECHANICAL_TASKPANE_SIMPLIFIED_IDS,
  runTaskPaneEntry,
  taskPaneClick,
  taskPaneContentInMode,
  taskPaneEntry,
  taskPaneEntryVisibleInSimplified,
  taskPaneVisibleEntryIds,
} from '../src/domains/mechanical/taskpane.ts';
import {
  RECENT_LIST_COMMAND,
  RECENT_OPEN_COMMAND,
  RECENT_PIN_COMMAND,
  filterRecentEntries,
} from '../src/files/recent.ts';
import { BODY, COMPONENT, CSS, ENTRY_IDS, MODEL, SCOPE, en, physicalLines, scopedRules, zh } from "./stays-after.ts";

test('the recent body adds a real clear-filters button that clears both local filters', async () => {
  const body = await readModule(BODY);
  assert.match(
    body,
    /\{query !== '' \|\| pinnedOnly \? \(\s*<button\s*type="button"\s*className="sw-taskpane__recent-clear-filters"[\s\S]*?<\/button>\s*\) : null\}/,
    'the clear-filters button renders only while a local query or pinned-only filter is active',
  );
  assert.ok(
    body.includes("title={t('mechanical.taskpane.recent_clear_filters')}"),
    'the clear-filters button carries the new title label',
  );
  assert.ok(
    body.includes("aria-label={t('mechanical.taskpane.recent_clear_filters')}"),
    'the clear-filters button has a new accessible name',
  );
  assert.ok(
    /className="sw-taskpane__recent-clear-filters"[\s\S]*?<Icon name="close" size=\{14\} \/>/.test(body),
    'the clear-filters button reuses the existing close glyph',
  );
  assert.ok(
    /className="sw-taskpane__recent-clear-filters"[\s\S]*?disabled=\{searchDisabled\}/.test(body),
    'the clear-filters button follows the search supported-state rule',
  );
  assert.match(
    body,
    /className=\{pinnedOnly[\s\S]*?<\/button>\s*\{query !== '' \|\| pinnedOnly \? \(/,
    'the clear-filters button sits in the header after the pinned-only toggle',
  );
  assert.match(
    body,
    /onClick=\{\(\) => \{\s*onQueryChange\(''\);\s*onPinnedOnlyChange\(false\);\s*\}\}/,
    'clicking clears the local query and the pinned-only flag only',
  );
  assert.equal(
    (body.match(/className="sw-taskpane__recent-clear-filters"/g) ?? []).length,
    1,
    'the clear-filters button appears at exactly one controlled site',
  );
  assert.equal(
    (body.match(/onPinnedOnlyChange\(false\)/g) ?? []).length,
    1,
    'the clear-filters action is the only place that resets the pinned flag',
  );
  assert.ok(body.includes('onPinnedOnlyChange={setPinnedOnly}'));
  assert.ok(body.includes('onQueryChange={setQuery}'));
  for (const banned of [
    "'cad_command'",
    '"cad_command"',
    'invoke(',
    '@tauri-apps',
    'localStorage',
    'sessionStorage',
    'indexedDB',
    'fetch(',
    'cad_recent_files',
    'cad_open_recent',
    'cad_set_recent_pinned',
  ]) {
    assert.equal(body.includes(banned), false, `the clear-filters button adds no ${banned}`);
  }
  assert.ok(body.includes('recent.open(entry)'), 'Open still calls the existing recent.open wrapper');
  assert.ok(body.includes('recent.pin(entry, !entry.pinned)'), 'the pin toggle still reuses recent.pin');
});

test('clearing both local filters restores the complete real list and hides the button when both are off', () => {
  const rows = [
    { displayName: 'Plan-A.dwg', opaque: 'a', location: '/tmp/Plan-A.dwg', openedAtMs: 3, pinned: false },
    { displayName: 'Section.ymodel', opaque: 'b', location: null, openedAtMs: 2, pinned: true },
    { displayName: 'Pinned-Plan.dwg', opaque: 'c', location: '/tmp/Pinned-Plan.dwg', openedAtMs: 1, pinned: true },
  ];
  const clearFiltersVisible = (query, pinnedOnly) => query !== '' || pinnedOnly;
  const applyFilters = (list, query, pinnedOnly) => {
    const matched = filterRecentEntries(list, query);
    return pinnedOnly ? matched.filter(entry => entry.pinned === true) : matched;
  };
  assert.equal(clearFiltersVisible('', false), false, 'the button is hidden when both filters are off');
  assert.equal(clearFiltersVisible('plan', false), true, 'a non-empty query shows the button');
  assert.equal(clearFiltersVisible('', true), true, 'pinned-only shows the button');
  assert.equal(clearFiltersVisible('plan', true), true, 'both filters together show the button');
  assert.deepEqual(
    applyFilters(rows, 'plan', false).map(row => row.opaque),
    ['a', 'c'],
    'the query narrows the real list before clearing both filters',
  );
  assert.deepEqual(
    applyFilters(rows, '', true).map(row => row.opaque),
    ['b', 'c'],
    'pinned-only narrows the real list before clearing both filters',
  );
  assert.deepEqual(
    applyFilters(rows, 'plan', true).map(row => row.opaque),
    ['c'],
    'the two local filters compose before clearing',
  );
  const restored = applyFilters(rows, '', false);
  assert.equal(restored, rows, 'clearing both filters restores the original real list');
  assert.deepEqual(restored.map(row => row.opaque), ['a', 'b', 'c'], 'the restored list keeps host order');
  assert.equal(rows.length, 3, 'clearing filters fabricates no extra entry');
  assert.deepEqual(applyFilters([], '', false), [], 'a host with no entries still resolves to the empty list');
  assert.deepEqual(applyFilters(rows, 'missing', false), [], 'a non-matching query still resolves to empty');
});

test('the Task Pane opens the recent body under the existing content id and reuses IPC', async () => {
  const component = await readModule(COMPONENT);
  assert.ok(component.includes("import { RecentFilesBody } from './RecentFilesBody.tsx';"));
  assert.match(
    component,
    /openContent === 'fileinfo' \? \(\s*<FileInfoPalette \/>\s*\)\s*: openContent === 'recent' \? \(\s*<RecentFilesBody \/>\s*\)/,
    'the recent content opens the body in the existing drawer',
  );
  for (const kept of [
    'sw-taskpane__drawer',
    'sw-taskpane__drawer-body',
    'const outcome = taskPaneClick(openContent, entry.id);',
    'const railEntries = taskPaneVisibleEntryIds(tabs.orderIds, tabs.hiddenIds, simplified)',
    'TASK_PANE_WIDTH_MIN',
    'moveTaskPaneTab(',
    'togglePinned',
    'setTaskPaneFloating(',
  ]) {
    assert.ok(component.includes(kept), `the pane keeps ${kept}`);
  }
  for (const banned of ["'cad_command'", 'invoke(', '@tauri-apps', 'localStorage', 'sessionStorage', 'fetch(']) {
    assert.equal(component.includes(banned), false, `the pane must not add ${banned}`);
  }
  // The three wire names stay the shipped ones; the body never calls them
  // directly, so the panel adds no IPC and no command.
  assert.equal(RECENT_LIST_COMMAND, 'cad_recent_files');
  assert.equal(RECENT_OPEN_COMMAND, 'cad_open_recent');
  assert.equal(RECENT_PIN_COMMAND, 'cad_set_recent_pinned');
  const model = await readModule(MODEL);
  assert.equal(model.includes('recent'), true, 'the model names the recent entry');
  assert.equal(model.includes('cad_'), false, 'the model adds no IPC name');
  assert.equal(model.includes('invoke('), false, 'the model adds no IPC call');
  assert.equal(model.includes('localStorage'), false, 'the model adds no storage');
});

test('the recent key is in both catalogs and the reused start labels exist', () => {
  assert.deepEqual(Object.keys(zh).sort(), Object.keys(en).sort());
  assert.equal(zh['mechanical.taskpane.recent'], '最近文件');
  assert.equal(en['mechanical.taskpane.recent'], 'Recent Files');
  assert.equal(zh['mechanical.taskpane.recent_refresh'], '刷新最近文件');
  assert.equal(en['mechanical.taskpane.recent_refresh'], 'Refresh recent files');
  assert.equal(zh['mechanical.taskpane.recent_clear_filters'], '清除筛选');
  assert.equal(en['mechanical.taskpane.recent_clear_filters'], 'Clear filters');
  assert.equal(zh['mechanical.taskpane.recent_clear_search'], '清除搜索');
  assert.equal(en['mechanical.taskpane.recent_clear_search'], 'Clear search');
  assert.equal(zh['mechanical.taskpane.recent_pinned_only'], '仅固定');
  assert.equal(en['mechanical.taskpane.recent_pinned_only'], 'Pinned only');
  assert.equal(zh['mechanical.taskpane.recent_pinned_empty'], '没有固定的图纸');
  assert.equal(en['mechanical.taskpane.recent_pinned_empty'], 'No pinned drawings');
  for (const key of [
    'start.recent',
    'start.recent_empty',
    'start.recent_search',
    'start.recent_no_match',
    'start.recent_unavailable',
    'start.recent_open',
    'start.recent_failed',
    'start.recent_pin_failed',
    'start.pin',
    'start.unpin',
    'file.open',
  ]) {
    assert.equal(typeof zh[key], 'string', `zh-CN is missing ${key}`);
    assert.equal(typeof en[key], 'string', `en is missing ${key}`);
  }
  assert.equal(zh['start.recent_search'], '搜索');
  assert.equal(en['start.recent_search'], 'Search');
  assert.equal(zh['start.recent_no_match'], '没有匹配的图纸');
  assert.equal(en['start.recent_no_match'], 'No matching drawings');
  for (const value of [
    zh['mechanical.taskpane.recent'],
    en['mechanical.taskpane.recent'],
    zh['mechanical.taskpane.recent_clear_filters'],
    en['mechanical.taskpane.recent_clear_filters'],
    zh['mechanical.taskpane.recent_clear_search'],
    en['mechanical.taskpane.recent_clear_search'],
    zh['mechanical.taskpane.recent_pinned_only'],
    en['mechanical.taskpane.recent_pinned_only'],
    zh['mechanical.taskpane.recent_pinned_empty'],
    en['mechanical.taskpane.recent_pinned_empty'],
  ]) {
    assert.doesNotMatch(value, /solidworks|sketchup|revit|autocad/i);
    assert.doesNotMatch(value, /未实现|pending|not implemented/i);
  }
});

test('the recent stylesheet stays mechanical-scoped and styles the real states', async () => {
  const css = await readModule(CSS);
  const clean = css.replace(/\/\*[\s\S]*?\*\//g, '');
  const parsed = scopedRules(css);
  assert.ok(parsed.length >= 12, `expected the full recent coverage, got ${parsed.length} rules`);
  for (const { selector } of parsed) {
    for (const part of selector.split(',')) {
      assert.ok(part.trim().startsWith(SCOPE), `unscoped recent selector: ${part.trim()}`);
      assert.ok(part.includes('.sw-taskpane__recent'), `not a recent selector: ${part.trim()}`);
    }
  }
  for (const className of [
    'sw-taskpane__recent',
    'sw-taskpane__recent-head',
    'sw-taskpane__recent-search',
    'sw-taskpane__recent-search-input',
    'sw-taskpane__recent-clear',
    'sw-taskpane__recent-clear-filters',
    'sw-taskpane__recent-refresh',
    'sw-taskpane__recent-pinned-only',
    'sw-taskpane__recent-state',
    'sw-taskpane__recent-state--loading',
    'sw-taskpane__recent-state--error',
    'sw-taskpane__recent-list',
    'sw-taskpane__recent-item',
    'sw-taskpane__recent-row',
    'sw-taskpane__recent-icon',
    'sw-taskpane__recent-text',
    'sw-taskpane__recent-name',
    'sw-taskpane__recent-path',
    'sw-taskpane__recent-meta',
    'sw-taskpane__recent-type',
    'sw-taskpane__recent-opened',
    'sw-taskpane__recent-pin',
    'sw-taskpane__recent-error',
  ]) {
    assert.ok(clean.includes(className), `the stylesheet styles ${className}`);
  }
  assert.ok(clean.includes(`${SCOPE} .sw-taskpane__recent-row:disabled`), 'disabled rows are styled');
  assert.ok(clean.includes(`${SCOPE} .sw-taskpane__recent-row:focus-visible`), 'row focus is visible');
  assert.ok(clean.includes(`${SCOPE} .sw-taskpane__recent-pin.is-pinned`), 'the host pin marker is styled');
  assert.ok(clean.includes(`${SCOPE} .sw-taskpane__recent-pin:disabled`), 'busy pin is styled');
  assert.ok(clean.includes(`${SCOPE} .sw-taskpane__recent-refresh:disabled`), 'busy refresh is styled');
  assert.ok(clean.includes(`${SCOPE} .sw-taskpane__recent-refresh:focus-visible`), 'refresh focus is visible');
  assert.ok(clean.includes(`${SCOPE} .sw-taskpane__recent-search:focus-within`), 'search focus is visible');
  assert.ok(clean.includes(`${SCOPE} .sw-taskpane__recent-search-input:disabled`), 'disabled search is styled');
  assert.ok(clean.includes(`${SCOPE} .sw-taskpane__recent-clear:disabled`), 'disabled clear is styled');
  assert.ok(clean.includes(`${SCOPE} .sw-taskpane__recent-clear:focus-visible`), 'clear focus is visible');
  assert.ok(clean.includes(`${SCOPE} .sw-taskpane__recent-clear:hover:not(:disabled)`), 'clear hover is styled');
  assert.ok(
    clean.includes(`${SCOPE} .sw-taskpane__recent-clear-filters:hover:not(:disabled)`),
    'clear-filters hover is styled',
  );
  assert.ok(
    clean.includes(`${SCOPE} .sw-taskpane__recent-clear-filters:focus-visible`),
    'clear-filters focus is visible',
  );
  assert.ok(
    clean.includes(`${SCOPE} .sw-taskpane__recent-clear-filters:disabled`),
    'disabled clear-filters is styled',
  );
  assert.ok(
    clean.includes(`${SCOPE} .sw-taskpane__recent-pinned-only:hover:not(:disabled)`),
    'pinned-only hover is styled',
  );
  assert.ok(clean.includes(`${SCOPE} .sw-taskpane__recent-pinned-only:focus-visible`), 'pinned-only focus is visible');
  assert.ok(clean.includes(`${SCOPE} .sw-taskpane__recent-pinned-only:disabled`), 'disabled pinned-only is styled');
  assert.ok(clean.includes(`${SCOPE} .sw-taskpane__recent-pinned-only.is-active`), 'the active filter is styled');
  assert.doesNotMatch(clean, /https?:|url\(|@import|@font-face|@keyframes|position: fixed|z-index:/);
  assert.doesNotMatch(clean, /[\u3400-\u4dbf\u4e00-\u9fff]/, 'the stylesheet carries no raw copy');
});

test('the recent model, body, component, stylesheet and suite stay within the line gate', async () => {
  const files = [
    [MODEL, await readModule(MODEL)],
    [BODY, await readModule(BODY)],
    [COMPONENT, await readModule(COMPONENT)],
    [CSS, await readModule(CSS)],
    ['test/mechanical-taskpane-recent.test.ts', await readFile(new URL(import.meta.url), 'utf8')],
  ];
  for (const [label, text] of files) {
    const lines = physicalLines(text);
    assert.ok(lines > 0 && lines <= 1000, `${label} has ${lines} lines`);
  }
});
