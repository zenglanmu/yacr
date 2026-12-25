// Mechanical Task Pane Recent Files content panel.
//
// The panel is a real entry, placed after File Info and before Resources,
// and it opens the new RecentFilesBody in the existing drawer. The body only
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

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');

const MODEL = 'domains/mechanical/taskpane.ts';
const BODY = 'domains/mechanical/RecentFilesBody.tsx';
const COMPONENT = 'domains/mechanical/MechanicalTaskPane.tsx';
const CSS = 'domains/mechanical/mechanical-taskpane-recent.css';
const SCOPE = ':root[data-domain="mechanical"]';

const ENTRY_IDS = [
  'view_palette',
  'appearance',
  'properties',
  'parameters',
  'fileinfo',
  'file_explorer',
  'recent',
  'resources',
  'options',
  'action_recorder',
  'diagnostics',
];

function physicalLines(text) {
  return text.endsWith('\n') ? text.slice(0, -1).split('\n').length : text.split('\n').length;
}

function scopedRules(css) {
  const clean = css.replace(/\/\*[\s\S]*?\*\//g, '');
  const out = [];
  for (const chunk of clean.split('}')) {
    const open = chunk.indexOf('{');
    if (open === -1) continue;
    const selector = chunk.slice(0, open).trim();
    if (selector === '') continue;
    out.push({ selector, body: chunk.slice(open + 1) });
  }
  return out;
}

test('recent stays after file explorer and before resources and options', () => {
  assert.deepEqual(MECHANICAL_TASKPANE_ENTRIES.map(entry => entry.id), ENTRY_IDS);
  const entry = taskPaneEntry('recent');
  assert.equal(entry.kind, 'content');
  assert.equal(entry.content, 'recent');
  assert.equal(entry.labelKey, 'mechanical.taskpane.recent');
  assert.equal(entry.icon, 'open');
  const ids = MECHANICAL_TASKPANE_ENTRIES.map(candidate => candidate.id);
  assert.equal(ids.indexOf('file_explorer'), ids.indexOf('fileinfo') + 1, 'file explorer follows file info');
  assert.equal(ids.indexOf('recent'), ids.indexOf('file_explorer') + 1, 'recent follows file explorer');
  assert.equal(ids.indexOf('resources'), ids.indexOf('recent') + 1, 'resources follows recent');
  assert.equal(ids.indexOf('resources'), ids.indexOf('options') - 1, 'resources precedes options');
  assert.equal(ENTRY_IDS.length, 11);
});

test('the recent entry toggles the drawer, runs no shell action and stays out of simplified mode', () => {
  assert.deepEqual(taskPaneClick(null, 'recent'), { content: 'recent', run: false });
  assert.deepEqual(taskPaneClick('recent', 'recent'), { content: null, run: false });
  assert.deepEqual(taskPaneClick('fileinfo', 'recent'), { content: 'recent', run: false });
  assert.deepEqual(taskPaneClick('recent', 'options'), { content: 'recent', run: true });
  const actions = [];
  runTaskPaneEntry('recent', { runAction: action => { actions.push(action); } });
  assert.deepEqual(actions, [], 'recent opens the drawer and forwards no shell action');

  assert.deepEqual([...MECHANICAL_TASKPANE_SIMPLIFIED_IDS], ['view_palette', 'appearance']);
  assert.equal(MECHANICAL_TASKPANE_SIMPLIFIED_IDS.length, 2);
  assert.equal(taskPaneEntryVisibleInSimplified('recent'), false);
  assert.equal(taskPaneContentInMode('recent', true), null);
  assert.equal(taskPaneContentInMode('recent', false), 'recent');
  assert.deepEqual(
    taskPaneVisibleEntryIds(ENTRY_IDS, new Set(), true),
    ['view_palette', 'appearance'],
    'the simplified rail still resolves to only the two real subset entries',
  );
  assert.deepEqual(
    taskPaneVisibleEntryIds(ENTRY_IDS, new Set(), false),
    ENTRY_IDS,
    'the full rail shows all eleven entries',
  );
});

test('the body uses the shipped recent hook and renders every real state', async () => {
  const body = await readModule(BODY);
  assert.ok(body.includes("from '../../files/recent.ts'"), 'the body reads the shipped recent module');
  assert.ok(body.includes('useRecentFiles()'), 'the body uses the real recent-files hook');
  assert.ok(body.includes('recentFileType(entry)'), 'the file type comes from the existing helper');
  assert.ok(body.includes('recentLastOpened(entry.openedAtMs)'), 'the opened time comes from the existing helper');
  assert.ok(body.includes('sortRecentEntries('), 'pinned rows sort first through the shared helper');
  assert.ok(body.includes('.slice(0, MAX_RECENT_ENTRIES)'), 'the list is capped at the real ten-row maximum');
  assert.ok(body.includes('entry.displayName'), 'the row shows the host display name');
  assert.ok(body.includes('entry.location'), 'the row shows the host location when present');
  assert.ok(body.includes('entry.openedAtMs'), 'the row renders the host opened tick');
  assert.equal(body.includes('new Date('), false, 'the body never formats a timestamp itself');
  assert.equal(body.includes('split('), false, 'the body never parses a path or name itself');
  for (const state of [
    "recent.state.kind === 'loading'",
    "recent.state.kind === 'unsupported'",
    "recent.state.kind === 'failed'",
    'entries.length === 0',
    'recent.state.reason',
  ]) {
    assert.ok(body.includes(state), `the body renders the real ${state} state`);
  }
  for (const token of [
    'recent.openError',
    'recent.pinError',
    "role=\"alert\"",
    "role=\"status\"",
    'aria-busy="true"',
    "name=\"spinner\"",
    "name=\"info\"",
    "name=\"alert\"",
    "name=\"drawing\"",
  ]) {
    assert.ok(body.includes(token), `the body keeps ${token}`);
  }
  assert.ok(body.includes('const openDisabled = shell.loading || !canOpen;'), 'open follows real admission');
  assert.ok(body.includes("shell.canCommand('OPEN')"), 'open checks the real OPEN admission');
  assert.ok(body.includes("unavailableReasonKey('OPEN'"), 'a held row carries the real refusal reason');
  assert.ok(body.includes('disabled={openDisabled}'), 'rows disable while loading or not admitted');
  assert.ok(body.includes('if (!openDisabled) recent.open(entry);'), 'open is guarded by real admission');
  assert.ok(body.includes('recent.open(entry)'), 'Open calls the existing recent.open wrapper');
  assert.ok(body.includes('recent.pin(entry, !entry.pinned)'), 'the pin toggle reuses recent.pin');
  assert.ok(body.includes('disabled={recent.pinBusy}'), 'the pin disables while a real pin write is in flight');
  assert.ok(body.includes('aria-pressed={entry.pinned}'), 'the pin reflects the host marker');
  assert.ok(body.includes("aria-label={t('mechanical.taskpane.recent')}"));
  assert.ok(body.includes("t('start.recent_open',"), 'the row label reuses the start recent-open copy');
  assert.ok(body.includes("t('start.recent_empty')"), 'the empty state reuses the start empty copy');
  assert.ok(body.includes("t('start.recent_unavailable')"), 'the unsupported state reuses the start copy');
  assert.ok(body.includes("t('start.recent_failed'"), 'failures reuse the start reason-bearing copy');
  for (const banned of [
    "'cad_command'",
    '"cad_command"',
    'invoke(',
    '@tauri-apps',
    'localStorage',
    'sessionStorage',
    'indexedDB',
    'queueCadCommand',
    'runCommand',
    'fetch(',
    'cad_recent_files',
    'cad_open_recent',
    'cad_set_recent_pinned',
  ]) {
    assert.equal(body.includes(banned), false, `the body must not add ${banned}`);
  }
  assert.doesNotMatch(body, /[\u3400-\u4dbf\u4e00-\u9fff]/, 'the body carries no raw copy');
  assert.ok(body.includes("import './mechanical-taskpane-recent.css';"), 'the body carries its own scoped stylesheet');
});

test('the refresh button remounts the inner recent body through a local nonce', async () => {
  const body = await readModule(BODY);
  assert.ok(body.includes('function RecentFilesContent('), 'the inner body is split out');
  assert.match(
    body,
    /function RecentFilesContent\([^)]*\)[\s\S]*?const recent = useRecentFiles\(\);/,
    'the inner body holds the shipped hook',
  );
  assert.ok(body.includes('key={refreshNonce}'), 'the nonce is the inner component key');
  assert.ok(body.includes('const [refreshNonce, setRefreshNonce] = useState(0);'), 'the nonce is local state');
  assert.ok(
    body.includes('onRefresh={() => setRefreshNonce(value => value + 1)}'),
    'the refresh prop only increments the local nonce',
  );
  assert.ok(body.includes('className="sw-taskpane__recent-head"'), 'the button sits in the panel header');
  assert.ok(body.includes('className="sw-taskpane__recent-refresh"'), 'the refresh button has its own class');
  assert.ok(body.includes('<Icon name="refresh" size={14} />'), 'the button uses the existing refresh icon');
  assert.ok(body.includes("title={t('mechanical.taskpane.recent_refresh')}"), 'the button carries the new label');
  assert.ok(
    body.includes("aria-label={t('mechanical.taskpane.recent_refresh')}"),
    'the button has an accessible name',
  );
  assert.ok(
    body.includes("const loading = recent.state.kind === 'loading';"),
    'the disabled state follows the real loading state',
  );
  assert.ok(
    body.includes('const refreshDisabled = loading || recent.pinBusy;'),
    'the button also disables while a real pin write is in flight',
  );
  assert.ok(body.includes('disabled={refreshDisabled}'), 'the button uses the real disabled state');
  assert.ok(body.includes('onClick={onRefresh}'), 'the click only reaches the nonce increment');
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
    assert.equal(body.includes(banned), false, `the refresh adds no ${banned}`);
  }
});

test('the recent body adds a local search input that filters the real supported list', async () => {
  const body = await readModule(BODY);
  assert.match(
    body,
    /export function RecentFilesBody\(\) \{[\s\S]*?const \[refreshNonce, setRefreshNonce\] = useState\(0\);[\s\S]*?const \[query, setQuery\] = useState\(''\);[\s\S]*?\n\}/,
    'the query state lives in the outer body so the refresh remount keeps it',
  );
  assert.ok(body.includes('query={query}'), 'the outer body passes the query to the inner body');
  assert.ok(body.includes('onQueryChange={setQuery}'), 'the inner body only updates the outer local query');
  assert.ok(body.includes('filterRecentEntries('), 'the body reuses the shipped filter helper');
  assert.ok(
    body.includes('filterRecentEntries(sortedEntries, query)'),
    'the query narrows only the already-sorted real list',
  );
  assert.ok(
    /const sortedEntries = recent\.state\.kind === 'supported'[\s\S]*?sortRecentEntries\(recent\.state\.entries\)\.slice\(0, MAX_RECENT_ENTRIES\)/.test(body),
    'the search input filters the same ten-row real list',
  );
  assert.ok(body.includes("const searchDisabled = recent.state.kind !== 'supported';"));
  assert.ok(body.includes('className="sw-taskpane__recent-search"'), 'the search field sits in the panel header');
  assert.ok(body.includes('className="sw-taskpane__recent-search-input"'), 'the input has its own class');
  assert.ok(body.includes('<Icon name="search" size={14} />'), 'the field uses the existing search icon');
  assert.ok(body.includes('type="search"'), 'the field is a real search input');
  assert.ok(body.includes('value={query}'), 'the input is controlled by the local query');
  assert.ok(
    body.includes("placeholder={t('start.recent_search')}"),
    'the placeholder reuses the shipped start search copy',
  );
  assert.ok(
    body.includes("aria-label={t('start.recent_search')}"),
    'the input has an accessible name from the shipped copy',
  );
  assert.ok(body.includes('disabled={searchDisabled}'), 'the input disables when the list state is not supported');
  assert.ok(
    body.includes('onChange={event => onQueryChange(event.target.value)}'),
    'typing only updates local state',
  );
  assert.ok(body.includes("sortedEntries.length === 0"), 'the truly empty list keeps its empty state');
  assert.ok(body.includes("t('start.recent_no_match')"), 'a filtered-out real list shows the no-match copy');
  assert.ok(body.includes("t('start.recent_empty')"), 'a host with no entries still shows the empty copy');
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
    assert.equal(body.includes(banned), false, `the search adds no ${banned}`);
  }
  assert.ok(body.includes('recent.open(entry)'), 'Open still calls the existing recent.open wrapper');
  assert.ok(body.includes('recent.pin(entry, !entry.pinned)'), 'the pin toggle still reuses recent.pin');
});

test('the local search matches real displayName and location case-insensitively and clearing restores it', () => {
  const rows = [
    {
      displayName: 'Plan-A.dwg',
      opaque: 'a',
      location: '/home/user/Projects/Plan-A.dwg',
      openedAtMs: 1000,
      pinned: false,
    },
    {
      displayName: 'Section.ymodel',
      opaque: 'b',
      location: null,
      openedAtMs: 2000,
      pinned: true,
    },
  ];
  assert.deepEqual(filterRecentEntries(rows, 'plan').map(row => row.opaque), ['a']);
  assert.deepEqual(filterRecentEntries(rows, 'PROJECTS').map(row => row.opaque), ['a']);
  assert.deepEqual(filterRecentEntries(rows, 'section').map(row => row.opaque), ['b']);
  assert.deepEqual(filterRecentEntries(rows, 'missing'), []);
  assert.equal(filterRecentEntries(rows, ''), rows, 'clearing the query restores the original list');
  assert.equal(filterRecentEntries(rows, '   '), rows, 'a blank query also restores the original list');
  assert.deepEqual(rows.map(row => row.opaque), ['a', 'b'], 'filtering never mutates the host list');
});

test('the recent body shows a real clear button only while the local query is non-empty', async () => {
  const body = await readModule(BODY);
  assert.match(
    body,
    /\{query !== '' \? \(\s*<button\s*type="button"\s*className="sw-taskpane__recent-clear"[\s\S]*?<\/button>\s*\) : null\}/,
    'the clear button is rendered only for a non-empty query',
  );
  assert.match(
    body,
    /<input[\s\S]*?\/>\s*\{query !== '' \? \([\s\S]*?<\/button>\s*\) : null\}\s*<\/div>\s*<button\s*type="button"\s*className="sw-taskpane__recent-refresh"/,
    'the clear button sits inside the search field after the input and before refresh',
  );
  assert.ok(body.includes('className="sw-taskpane__recent-clear"'), 'the clear button has its own class');
  assert.ok(
    body.includes("title={t('mechanical.taskpane.recent_clear_search')}"),
    'the clear button carries the new title label',
  );
  assert.ok(
    body.includes("aria-label={t('mechanical.taskpane.recent_clear_search')}"),
    'the clear button has a new accessible name',
  );
  assert.ok(body.includes('<Icon name="close" size={12} />'), 'the clear button uses the existing close icon');
  assert.ok(body.includes("onClick={() => onQueryChange('')}"), 'clicking only clears the local query');
  assert.ok(body.includes('disabled={searchDisabled}'), 'the clear button follows the search supported-state rule');
  assert.equal(
    (body.match(/className="sw-taskpane__recent-clear"/g) ?? []).length,
    1,
    'the clear button appears at exactly one controlled site',
  );
  assert.equal(body.includes('query !== \'\' ? ('), true, 'the visibility is gated by the real query');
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
    assert.equal(body.includes(banned), false, `the clear button adds no ${banned}`);
  }
  const rows = [
    { displayName: 'Plan-A.dwg', opaque: 'a', location: '/tmp/Plan-A.dwg', openedAtMs: 1, pinned: false },
    { displayName: 'Section.ymodel', opaque: 'b', location: null, openedAtMs: 2, pinned: true },
  ];
  const narrowed = filterRecentEntries(rows, 'plan');
  assert.deepEqual(narrowed.map(row => row.opaque), ['a'], 'a non-empty query narrows the real list');
  const restored = filterRecentEntries(rows, '');
  assert.equal(restored, rows, 'clearing the query restores the complete real list');
  assert.deepEqual(restored.map(row => row.opaque), ['a', 'b'], 'the restored order is the host order');
  assert.equal(rows.length, 2, 'the clear path fabricates no extra entry');
});

test('the recent body adds a local pinned-only toggle that narrows the real supported list', async () => {
  const body = await readModule(BODY);
  assert.match(
    body,
    /export function RecentFilesBody\(\) \{[\s\S]*?const \[query, setQuery\] = useState\(''\);[\s\S]*?const \[pinnedOnly, setPinnedOnly\] = useState\(false\);[\s\S]*?\n\}/,
    'the pinned-only flag defaults off in the outer body so the refresh remount keeps it',
  );
  assert.ok(body.includes('pinnedOnly={pinnedOnly}'), 'the outer body passes the local flag to the inner body');
  assert.ok(
    body.includes('onPinnedOnlyChange={setPinnedOnly}'),
    'the inner body only updates the outer local flag',
  );
  assert.ok(body.includes('readonly pinnedOnly: boolean;'), 'the inner body takes the local flag');
  assert.ok(
    body.includes('readonly onPinnedOnlyChange: (value: boolean) => void;'),
    'the inner body takes a local setter',
  );
  assert.ok(
    body.includes("const matchedEntries = recent.state.kind === 'supported'"),
    'the query still runs over the real supported list',
  );
  assert.ok(
    body.includes('matchedEntries.filter(entry => entry.pinned === true)'),
    'pinned-only checks the host boolean marker, never a fabricated flag',
  );
  assert.ok(
    body.includes('const hasPinnedEntries = sortedEntries.some(entry => entry.pinned === true);'),
    'the empty decision reads the real pinned markers',
  );
  assert.ok(body.includes('pinnedOnly && !hasPinnedEntries'), 'the explicit pinned-empty state is gated by the flag');
  assert.ok(
    body.includes("t('mechanical.taskpane.recent_pinned_empty')"),
    'pinned-only with no pinned row shows the new explicit empty copy',
  );
  assert.ok(
    body.includes("title={t('mechanical.taskpane.recent_pinned_only')}"),
    'the toggle carries the new title label',
  );
  assert.ok(
    body.includes("aria-label={t('mechanical.taskpane.recent_pinned_only')}"),
    'the toggle has a new accessible name',
  );
  assert.ok(body.includes('aria-pressed={pinnedOnly}'), 'the toggle reflects the local pressed state');
  assert.ok(body.includes('disabled={searchDisabled}'), 'the toggle follows the search supported-state rule');
  assert.ok(body.includes('<Icon name="pin" size={14} />'), 'the toggle reuses the existing pin glyph');
  assert.match(
    body,
    /<button\s*type="button"\s*className=\{pinnedOnly[\s\S]*?title=\{t\('mechanical\.taskpane\.recent_pinned_only'\)\}[\s\S]*?aria-pressed=\{pinnedOnly\}[\s\S]*?disabled=\{searchDisabled\}[\s\S]*?onClick=\{\(\) => onPinnedOnlyChange\(!pinnedOnly\)\}/,
    'the toggle is a real button that only flips the local flag',
  );
  assert.match(
    body,
    /className="sw-taskpane__recent-refresh"[\s\S]*?<\/button>\s*<button\s*type="button"\s*className=\{pinnedOnly/,
    'the toggle sits in the existing search/refresh header',
  );
  assert.equal(
    (body.match(/onPinnedOnlyChange\(!pinnedOnly\)/g) ?? []).length,
    1,
    'the toggle has exactly one controlled click site',
  );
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
    assert.equal(body.includes(banned), false, `the pinned toggle adds no ${banned}`);
  }
  assert.ok(body.includes('recent.open(entry)'), 'Open still calls the existing recent.open wrapper');
  assert.ok(body.includes('recent.pin(entry, !entry.pinned)'), 'the pin toggle still reuses recent.pin');
  assert.ok(body.includes("t('start.recent_no_match')"), 'a query that filters pinned rows still shows no-match');
  assert.ok(body.includes("t('start.recent_empty')"), 'a host with no entries keeps the original empty copy');
});

test('pinned-only filtering narrows real rows and composes with the local query', () => {
  const rows = [
    { displayName: 'Plan-A.dwg', opaque: 'a', location: '/tmp/Plan-A.dwg', openedAtMs: 3, pinned: false },
    { displayName: 'Section.ymodel', opaque: 'b', location: null, openedAtMs: 2, pinned: true },
    { displayName: 'Pinned-Plan.dwg', opaque: 'c', location: '/tmp/Pinned-Plan.dwg', openedAtMs: 1, pinned: true },
  ];
  const pinnedOnlyFilter = (list, pinnedOnly) =>
    pinnedOnly ? list.filter(entry => entry.pinned === true) : list;
  assert.deepEqual(
    pinnedOnlyFilter(rows, true).map(row => row.opaque),
    ['b', 'c'],
    'pinned-only keeps only rows whose host marker is true, in host order',
  );
  assert.equal(pinnedOnlyFilter(rows, false), rows, 'turning the filter off restores the original list');
  assert.deepEqual(
    filterRecentEntries(pinnedOnlyFilter(rows, true), 'plan').map(row => row.opaque),
    ['c'],
    'the local query composes with the pinned-only filter',
  );
  assert.deepEqual(
    filterRecentEntries(pinnedOnlyFilter(rows, true), '').map(row => row.opaque),
    ['b', 'c'],
    'clearing the query keeps the pinned-only narrowing',
  );
  assert.deepEqual(
    filterRecentEntries(pinnedOnlyFilter(rows, false), 'plan').map(row => row.opaque),
    ['a', 'c'],
    'turning the filter off restores the full matching list',
  );
  assert.deepEqual(filterRecentEntries(pinnedOnlyFilter(rows, true), 'missing'), []);
  const noPinnedRows = rows.map(row => ({ ...row, pinned: false }));
  assert.deepEqual(
    pinnedOnlyFilter(noPinnedRows, true),
    [],
    'pinned-only with no real pinned row is an explicit empty list, not a fabricated one',
  );
  assert.deepEqual(rows.map(row => row.opaque), ['a', 'b', 'c'], 'filtering never mutates the host list');
});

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
