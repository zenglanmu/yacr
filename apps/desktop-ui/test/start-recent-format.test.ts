// Pure formatting/filtering for the start page's Recent table.
//
// File Type and Last Opened are derived only from what the host actually sent
// (`displayName`/`location` and `openedAtMs`); missing or unusable values show
// the neutral em dash instead of an invented type or time. The local search
// filter is case-insensitive over the name and the real location only, and the
// display sort puts pinned rows first without reordering either group.
import test from 'node:test';
import assert from 'node:assert/strict';
import {
  filterRecentEntries,
  recentFileType,
  recentLastOpened,
  recentRowDirectory,
  recentRowName,
  recentRowTitle,
  sortRecentEntries,
} from '../src/files/recent.ts';

const entry = (overrides = {}) => ({
  displayName: 'plan.dwg',
  opaque: 'opaque-1',
  location: '/home/user/plan.dwg',
  openedAtMs: 1_700_000_000_000,
  pinned: false,
  ...overrides,
});

test('file type comes from the display-name extension, then the real location', () => {
  assert.equal(recentFileType({ displayName: 'plan.dwg', location: '/home/user/plan.dwg' }), 'DWG');
  assert.equal(recentFileType({ displayName: 'site.dxf', location: null }), 'DXF');
  assert.equal(recentFileType({ displayName: 'model.ymodel', location: null }), 'YMODEL');
  assert.equal(recentFileType({ displayName: 'Plan.DWG', location: null }), 'DWG');
  assert.equal(recentFileType({ displayName: '  plan.stl  ', location: null }), 'STL');
  // No extension in the name: use the location's extension when one was sent.
  assert.equal(recentFileType({ displayName: 'plan', location: '/home/user/plan.dxf' }), 'DXF');
  assert.equal(recentFileType({ displayName: 'plan', location: 'C:\\work\\plan.skp' }), 'SKP');
  // Directory dots are not extensions; a display name is reduced to its base.
  assert.equal(recentFileType({ displayName: 'dir/plan.dwg', location: null }), 'DWG');
  assert.equal(recentFileType({ displayName: 'a.b.c', location: null }), 'C');
  // Unknown or unusable values are neutral, never guessed.
  assert.equal(recentFileType({ displayName: 'plan', location: '/home/user/plan' }), '—');
  assert.equal(recentFileType({ displayName: 'plan', location: null }), '—');
  assert.equal(recentFileType({ displayName: '.dwg', location: null }), '—');
  assert.equal(recentFileType({ displayName: 'plan.', location: null }), '—');
  assert.equal(recentFileType({ displayName: 'plan.d wg', location: null }), '—');
});

test('last opened is a bounded local format and never invents a time', () => {
  const local = new Date(2024, 4, 17, 9, 5).getTime();
  assert.equal(recentLastOpened(local), '2024-05-17 09:05');
  const text = recentLastOpened(1_700_000_000_000);
  assert.match(text, /^\d{4}-\d{2}-\d{2} \d{2}:\d{2}$/);
  assert.equal(text.length, 16);
  assert.ok(recentLastOpened(new Date(2001, 11, 13, 23, 59).getTime()).endsWith('23:59'));
  // Missing, non-finite, non-positive, non-numeric and out-of-range ticks are
  // the neutral em dash.
  for (const bad of [0, -1, Number.NaN, Number.POSITIVE_INFINITY, Number.NEGATIVE_INFINITY, 1e20, 'now', null, undefined]) {
    assert.equal(recentLastOpened(bad), '—', String(bad));
  }
  // Four-digit years only, so the format stays bounded.
  assert.equal(recentLastOpened(new Date(999, 0, 1, 12, 0).getTime()), '—');
});

test('a full-path display name shows the file name with its directory on the secondary line', () => {
  // Desktop hosts hand over the full path as the display name (and the parent
  // directory as the location hint): the row names the drawing, not its path.
  assert.equal(
    recentRowName({ displayName: '/home/user/drawings/plan.dwg', location: '/home/user/drawings' }),
    'plan.dwg',
  );
  assert.equal(
    recentRowDirectory({ displayName: '/home/user/drawings/plan.dwg', location: '/home/user/drawings' }),
    '/home/user/drawings',
  );
  assert.equal(
    recentRowTitle({ displayName: '/home/user/drawings/plan.dwg', location: '/home/user/drawings' }),
    '/home/user/drawings/plan.dwg',
    'the complete path stays available for the title',
  );
  assert.equal(
    recentRowName({ displayName: 'C:\\work\\site\\plan.dwg', location: 'C:\\work\\site' }),
    'plan.dwg',
  );
  assert.equal(
    recentRowDirectory({ displayName: 'C:\\work\\site\\plan.dwg', location: 'C:\\work\\site' }),
    'C:\\work\\site',
  );
  // A host label (no path) is unchanged and its real location becomes the
  // directory; a location that already names the file is not doubled.
  assert.equal(recentRowName({ displayName: 'plan.dwg', location: '/home/user' }), 'plan.dwg');
  assert.equal(recentRowDirectory({ displayName: 'plan.dwg', location: '/home/user' }), '/home/user');
  assert.equal(recentRowTitle({ displayName: 'plan.dwg', location: '/home/user' }), '/home/user/plan.dwg');
  assert.equal(recentRowDirectory({ displayName: 'plan.dwg', location: '/home/user/plan.dwg' }), '/home/user');
  assert.equal(recentRowTitle({ displayName: 'plan.dwg', location: '/home/user/plan.dwg' }), '/home/user/plan.dwg');
  // Roots keep their separator; a bare name with no location has no directory.
  assert.equal(recentRowName({ displayName: '/plan.dwg', location: null }), 'plan.dwg');
  assert.equal(recentRowDirectory({ displayName: '/plan.dwg', location: null }), '/');
  assert.equal(recentRowDirectory({ displayName: 'C:\\plan.dwg', location: null }), 'C:\\');
  assert.equal(recentRowTitle({ displayName: 'plan.dwg', location: null }), 'plan.dwg');
  assert.equal(recentRowDirectory({ displayName: 'plan.dwg', location: null }), '');
  // Trimming follows the rest of the module (a host value with padding).
  assert.equal(recentRowName({ displayName: '  /work/plan.dwg  ' }), 'plan.dwg');
  assert.equal(recentRowDirectory({ displayName: '/work/plan.dwg', location: '  ' }), '/work');
});

test('search still matches the complete path, not just the shown file name', () => {
  const rows = [
    entry({ opaque: 'a', displayName: '/work/projects/alpha/plan.dwg', location: '/work/projects/alpha' }),
    entry({ opaque: 'b', displayName: '/work/projects/beta/site.dxf', location: '/work/projects/beta' }),
  ];
  assert.deepEqual(filterRecentEntries(rows, 'alpha').map(row => row.opaque), ['a']);
  assert.deepEqual(filterRecentEntries(rows, 'projects/beta').map(row => row.opaque), ['b']);
  assert.deepEqual(filterRecentEntries(rows, '/work/').map(row => row.opaque), ['a', 'b']);
  assert.deepEqual(filterRecentEntries(rows, 'site').map(row => row.opaque), ['b']);
  assert.deepEqual(filterRecentEntries(rows, 'plan.dwg').map(row => row.opaque), ['a']);
});

test('the local search filters by name and real location without mutating rows', () => {
  const rows = [
    entry({ opaque: 'a', displayName: 'Plan-Draft.dwg', location: '/work/Plan-Draft.dwg' }),
    entry({ opaque: 'b', displayName: 'site.dxf', location: '/projects/site.dxf' }),
    entry({ opaque: 'c', displayName: 'notes.txt', location: null }),
  ];
  assert.deepEqual(filterRecentEntries(rows, '').map(row => row.opaque), ['a', 'b', 'c']);
  assert.deepEqual(filterRecentEntries(rows, '   ').map(row => row.opaque), ['a', 'b', 'c']);
  assert.deepEqual(filterRecentEntries(rows, 'plan').map(row => row.opaque), ['a']);
  assert.deepEqual(filterRecentEntries(rows, 'PROJECTS').map(row => row.opaque), ['b']);
  assert.deepEqual(filterRecentEntries(rows, 'dxf').map(row => row.opaque), ['b']);
  assert.deepEqual(filterRecentEntries(rows, 'missing'), []);
  // The input order and array are untouched.
  const snapshot = rows.map(row => row.opaque);
  filterRecentEntries(rows, 'plan');
  assert.deepEqual(rows.map(row => row.opaque), snapshot);
});

test('pinned rows come first and the search filter composes without reordering within groups', () => {
  const rows = [
    entry({ opaque: 'newest', displayName: 'Newest.dwg', openedAtMs: 40 }),
    entry({ opaque: 'pinned-old', displayName: 'Old-Pinned.dwg', openedAtMs: 10, pinned: true }),
    entry({ opaque: 'middle', displayName: 'Middle.dwg', openedAtMs: 30 }),
    entry({ opaque: 'pinned-new', displayName: 'New-Pinned.dwg', openedAtMs: 20, pinned: true }),
  ];
  // Display order: both pinned rows (their relative order unchanged), then the
  // unpinned rows in host order.
  assert.deepEqual(
    sortRecentEntries(rows).map(row => row.opaque),
    ['pinned-old', 'pinned-new', 'newest', 'middle'],
  );
  // Search first, then sort: a pinned row matches while its unpinned sibling
  // does not, and the filtered non-match disappears without disturbing order.
  const filtered = sortRecentEntries(filterRecentEntries(rows, 'dwg'));
  assert.deepEqual(filtered.map(row => row.opaque), ['pinned-old', 'pinned-new', 'newest', 'middle']);
  const narrowed = sortRecentEntries(filterRecentEntries(rows, 'pinned'));
  assert.deepEqual(narrowed.map(row => row.opaque), ['pinned-old', 'pinned-new']);
  const onlyLatest = sortRecentEntries(filterRecentEntries(rows, 'newest'));
  assert.deepEqual(onlyLatest.map(row => row.opaque), ['newest']);
  assert.equal(filterRecentEntries(rows, ''), rows, 'a blank query returns the same array');
  assert.deepEqual(rows.map(row => row.opaque), ['newest', 'pinned-old', 'middle', 'pinned-new'], 'input untouched');
  assert.deepEqual(sortRecentEntries([]), []);
});

test('both start catalogs expose the same new formatter keys', async () => {
  const { readCatalog } = await import('./helpers.ts');
  const en = await readCatalog('en');
  const zh = await readCatalog('zh-CN');
  for (const key of ['start.column_name', 'start.column_file_type', 'start.column_last_opened', 'start.column_pinned', 'start.recent_search', 'start.recent_no_match', 'start.nav', 'start.viewer_hint', 'start.pin', 'start.unpin', 'start.recent_pin_failed']) {
    assert.equal(typeof en[key], 'string', `en missing ${key}`);
    assert.equal(typeof zh[key], 'string', `zh-CN missing ${key}`);
  }
  assert.equal(en['start.column_pinned'], 'Pinned');
  assert.equal(zh['start.column_pinned'], '已固定');
  // Every new key keeps the same placeholder set across languages.
  for (const key of ['start.pin', 'start.unpin']) {
    assert.ok(en[key].includes('{name}'), key);
    assert.ok(zh[key].includes('{name}'), key);
  }
  for (const key of ['start.recent_pin_failed']) {
    for (const placeholder of ['{name}', '{reason}']) {
      assert.ok(en[key].includes(placeholder), `${key} en ${placeholder}`);
      assert.ok(zh[key].includes(placeholder), `${key} zh ${placeholder}`);
    }
  }
});
