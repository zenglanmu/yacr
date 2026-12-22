// Persistent concept toolbar preferences and custom toolbar definitions.
//
// The stores are exercised directly with an injected storage. The React
// surfaces already source-checked by the Toolbars suites read the same
// `snapshot` / `subscribe` pair through `useSyncExternalStore`, so a restored
// snapshot is what those components receive on their first render. Storage is
// treated as hostile: absent, throwing, corrupt, stale or oversized values
// must fall back without breaking the session.
import test from 'node:test';
import assert from 'node:assert/strict';
import {
  CONCEPT_TOOLBAR_CUSTOM_STORAGE_KEY,
  CONCEPT_TOOLBAR_PREFS_STORAGE_KEY,
  CONCEPT_TOOLBAR_STORAGE_MAX_CHARS,
  CONCEPT_TOOLBAR_STORAGE_VERSION,
  parseConceptToolbarEnvelope,
  serializeConceptToolbarEnvelope,
} from '../src/domains/concept/concept-toolbar-storage.ts';
import {
  conceptToolbarPrefsSnapshot,
  conceptToolbarVisible,
  defaultConceptToolbarPrefs,
  loadConceptToolbarPrefs,
  normalizeConceptToolbarPrefs,
  parseConceptToolbarPrefs,
  reloadConceptToolbarPrefsForTests,
  resetConceptToolbarVisibility,
  saveConceptToolbarPrefs,
  serializeConceptToolbarPrefs,
  setConceptToolbarLargeIcons,
  setConceptToolbarPrefsStorageForTests,
  setConceptToolbarTooltips,
  setConceptToolbarVisible,
  subscribeConceptToolbarPrefs,
} from '../src/domains/concept/toolbar-prefs.ts';
import {
  CONCEPT_CUSTOM_TOOLBAR_TOOLS,
  createCustomToolbar,
  customToolbarsSnapshot,
  deleteCustomToolbar,
  isCustomToolbarVisible,
  loadCustomToolbars,
  normalizeCustomToolbarsSnapshot,
  parseCustomToolbars,
  reloadCustomToolbarsForTests,
  removeCustomToolbarTool,
  renameCustomToolbar,
  resetCustomToolbarVisibility,
  resetCustomToolbars,
  saveCustomToolbars,
  serializeCustomToolbars,
  setCustomToolbarStorageForTests,
  setCustomToolbarTools,
  setCustomToolbarVisible,
  subscribeCustomToolbars,
} from '../src/domains/concept/custom-toolbars.ts';
import { resetConceptWorkspace } from '../src/domains/concept/preferences-draft.ts';

/** A `Storage` stand-in that records every write. */
function memoryStorage(initial = {}) {
  const entries = new Map(Object.entries(initial));
  const writes = [];
  return {
    entries,
    writes,
    getItem(key) { return entries.has(key) ? entries.get(key) : null; },
    setItem(key, value) {
      writes.push([key, String(value)]);
      entries.set(key, String(value));
    },
  };
}

function throwingStorage() {
  return {
    getItem() { throw new Error('denied'); },
    setItem() { throw new Error('denied'); },
  };
}

/** Return the stores to the plain in-memory session used by the other suites. */
function resetStores() {
  setConceptToolbarPrefsStorageForTests(null);
  setCustomToolbarStorageForTests(null);
}

test('the storage envelope is versioned and rejects corrupt, old or oversized values', () => {
  assert.equal(CONCEPT_TOOLBAR_PREFS_STORAGE_KEY, 'yacr.concept.toolbars');
  assert.equal(CONCEPT_TOOLBAR_CUSTOM_STORAGE_KEY, 'yacr.concept.custom-toolbars');
  assert.equal(CONCEPT_TOOLBAR_STORAGE_VERSION, 1);

  const raw = serializeConceptToolbarEnvelope({ largeIcons: true });
  assert.deepEqual(JSON.parse(raw), { version: 1, data: { largeIcons: true } });
  assert.deepEqual(parseConceptToolbarEnvelope(raw), { largeIcons: true });

  for (const bad of [
    null,
    undefined,
    42,
    '',
    '###',
    'null',
    '[]',
    '{}',
    JSON.stringify({ version: 0, data: {} }),
    JSON.stringify({ version: 2, data: {} }),
    JSON.stringify({ version: 1 }),
    JSON.stringify({ version: 1, data: {} }).padEnd(CONCEPT_TOOLBAR_STORAGE_MAX_CHARS + 1, ' '),
  ]) {
    assert.equal(parseConceptToolbarEnvelope(bad), null, `rejects ${String(bad).slice(0, 24)}`);
  }
});

test('toolbar preference parsing drops stale ids and fills missing fields with defaults', () => {
  const defaults = defaultConceptToolbarPrefs();
  assert.deepEqual(defaults, { hidden: [], largeIcons: false, tooltips: true });

  const parsed = parseConceptToolbarPrefs(serializeConceptToolbarEnvelope({
    hidden: ['concept.views', 'concept.gone', 'concept.drawing', 'concept.drawing', 7],
    largeIcons: true,
    tooltips: 'no',
  }));
  assert.deepEqual(parsed, {
    hidden: ['concept.drawing', 'concept.views'],
    largeIcons: true,
    tooltips: true,
  });
  assert.deepEqual(
    normalizeConceptToolbarPrefs({ largeIcons: true }),
    { hidden: [], largeIcons: true, tooltips: true },
  );
  assert.deepEqual(
    normalizeConceptToolbarPrefs({ hidden: ['gettingStarted'], tooltips: false }),
    { hidden: ['gettingStarted'], largeIcons: false, tooltips: false },
  );
  for (const bad of [null, undefined, [], 'text', 4]) {
    assert.equal(normalizeConceptToolbarPrefs(bad), defaults);
  }
  assert.equal(parseConceptToolbarPrefs('###'), defaults);
  assert.equal(
    parseConceptToolbarPrefs(JSON.stringify({ version: 99, data: { largeIcons: true } })),
    defaults,
  );
  assert.equal(parseConceptToolbarPrefs(serializeConceptToolbarEnvelope('nope')), defaults);

  const serialized = serializeConceptToolbarPrefs({
    hidden: ['largeToolSet'],
    largeIcons: false,
    tooltips: false,
  });
  assert.equal(JSON.parse(serialized).version, 1);
  assert.deepEqual(JSON.parse(serialized).data, {
    hidden: ['largeToolSet'],
    largeIcons: false,
    tooltips: false,
  });
});

test('toolbar preferences round-trip through storage and storage failures are silent', () => {
  const storage = memoryStorage();
  const prefs = normalizeConceptToolbarPrefs({
    hidden: ['gettingStarted', 'concept.edit'],
    largeIcons: true,
    tooltips: false,
  });
  assert.equal(saveConceptToolbarPrefs(prefs, storage), true);
  assert.equal(storage.entries.size, 1);
  assert.equal(storage.writes.length, 1);
  assert.deepEqual(loadConceptToolbarPrefs(storage), prefs);

  assert.equal(saveConceptToolbarPrefs(prefs, null), false);
  assert.deepEqual(loadConceptToolbarPrefs(null), defaultConceptToolbarPrefs());
  const throwing = throwingStorage();
  assert.deepEqual(loadConceptToolbarPrefs(throwing), defaultConceptToolbarPrefs());
  assert.equal(saveConceptToolbarPrefs(prefs, throwing), false);
  assert.deepEqual(
    loadConceptToolbarPrefs(memoryStorage({ [CONCEPT_TOOLBAR_PREFS_STORAGE_KEY]: '###' })),
    defaultConceptToolbarPrefs(),
  );
});

test('the preference store loads on first access, writes every real change and skips no-ops', () => {
  resetStores();
  const storage = memoryStorage();
  setConceptToolbarPrefsStorageForTests(storage);
  const initial = conceptToolbarPrefsSnapshot();
  assert.equal(initial, defaultConceptToolbarPrefs());
  assert.equal(storage.writes.length, 0, 'reading never writes');

  let calls = 0;
  const off = subscribeConceptToolbarPrefs(() => { calls += 1; });
  setConceptToolbarVisible('concept.drawing', false);
  assert.equal(calls, 1);
  assert.equal(storage.writes.length, 1);
  assert.deepEqual(loadConceptToolbarPrefs(storage), conceptToolbarPrefsSnapshot());

  const changed = conceptToolbarPrefsSnapshot();
  setConceptToolbarVisible('concept.drawing', false);
  setConceptToolbarVisible('concept.missing', false);
  assert.equal(calls, 1);
  assert.equal(storage.writes.length, 1, 'no-op and unknown writes do not touch storage');
  assert.equal(conceptToolbarPrefsSnapshot(), changed, 'the snapshot keeps its identity');

  setConceptToolbarLargeIcons(true);
  assert.equal(storage.writes.length, 2);
  setConceptToolbarLargeIcons(true);
  assert.equal(storage.writes.length, 2);
  setConceptToolbarTooltips(false);
  assert.equal(storage.writes.length, 3);
  setConceptToolbarTooltips(false);
  assert.equal(storage.writes.length, 3);
  assert.equal(calls, 3);
  const saved = conceptToolbarPrefsSnapshot();
  assert.deepEqual(loadConceptToolbarPrefs(storage), saved);
  off();

  // A fresh load reads the same state; a listener reading the snapshot during
  // its notification sees the updated value, matching what
  // `useSyncExternalStore` reads on a change.
  reloadConceptToolbarPrefsForTests();
  assert.deepEqual(conceptToolbarPrefsSnapshot(), saved);
  let observed = null;
  const offRestored = subscribeConceptToolbarPrefs(() => {
    observed = conceptToolbarPrefsSnapshot();
  });
  resetConceptToolbarVisibility();
  assert.deepEqual(observed, { hidden: [], largeIcons: true, tooltips: false });
  assert.equal(storage.writes.length, 4);
  resetConceptToolbarVisibility();
  assert.equal(storage.writes.length, 4, 'an already visible list is not rewritten');
  offRestored();
  resetStores();
});

test('a refusing or unavailable preference storage keeps the session in memory', () => {
  resetStores();
  setConceptToolbarPrefsStorageForTests(throwingStorage());
  assert.deepEqual(conceptToolbarPrefsSnapshot(), defaultConceptToolbarPrefs());
  setConceptToolbarVisible('concept.views', false);
  setConceptToolbarLargeIcons(true);
  setConceptToolbarTooltips(false);
  assert.deepEqual(conceptToolbarPrefsSnapshot(), {
    hidden: ['concept.views'],
    largeIcons: true,
    tooltips: false,
  });
  assert.equal(conceptToolbarVisible('concept.views'), false);

  setConceptToolbarPrefsStorageForTests(null);
  assert.deepEqual(conceptToolbarPrefsSnapshot(), defaultConceptToolbarPrefs());
  setConceptToolbarLargeIcons(true);
  assert.equal(conceptToolbarPrefsSnapshot().largeIcons, true);
  resetStores();
});

test('Reset Workspace persists the toolbar defaults it restores', () => {
  resetStores();
  const storage = memoryStorage();
  setConceptToolbarPrefsStorageForTests(storage);
  setConceptToolbarVisible('concept.edit', false);
  setConceptToolbarLargeIcons(true);
  setConceptToolbarTooltips(false);
  const before = storage.writes.length;
  resetConceptWorkspace();
  assert.deepEqual(conceptToolbarPrefsSnapshot(), defaultConceptToolbarPrefs());
  assert.equal(storage.writes.length, before + 3, 'visibility, icons and tooltips each persist their reset');
  assert.deepEqual(loadConceptToolbarPrefs(storage), defaultConceptToolbarPrefs());
  resetStores();
});

test('without injected storage the Node default stays usable in memory', () => {
  setConceptToolbarPrefsStorageForTests(undefined);
  setCustomToolbarStorageForTests(undefined);
  assert.deepEqual(conceptToolbarPrefsSnapshot(), defaultConceptToolbarPrefs());
  assert.deepEqual(customToolbarsSnapshot(), { toolbars: [], hidden: [] });
  setConceptToolbarLargeIcons(true);
  assert.equal(conceptToolbarPrefsSnapshot().largeIcons, true);
  const created = createCustomToolbar('Session', ['LINE']);
  assert.equal(created.ok, true);
  resetStores();
});

test('stored custom toolbar data filters fake or duplicate entries and keeps real tools', () => {
  const real = CONCEPT_CUSTOM_TOOLBAR_TOOLS.map(tool => tool.id);
  assert.ok(real.includes('LINE'));
  const snapshot = normalizeCustomToolbarsSnapshot({
    toolbars: [
      { id: 'custom.2', name: '  Mine  ', tools: ['LINE', 'NOT_A_TOOL', 'LINE', 'CIRCLE', 7] },
      { id: 'custom.2', name: 'Duplicate id', tools: ['ARC'] },
      { id: 'custom.01', name: 'Leading zero', tools: ['ARC'] },
      { id: 'custom.0', name: 'Zero', tools: ['ARC'] },
      { id: 'other.3', name: 'Other', tools: ['ARC'] },
      { id: 'custom.4', name: 'mine', tools: ['ARC'] },
      { id: 'custom.5', name: 'x'.repeat(65), tools: ['ARC'] },
      { id: 'custom.6', name: 'bad\u0000name', tools: ['ARC'] },
      { id: 'custom.7', name: 'Empty', tools: [] },
      { id: 'custom.8', name: 'Bad tools', tools: 'LINE' },
      { id: 'custom.9', name: 'Removed', tools: ['ARC', 'CIRCLE', 'ARC'] },
      null,
      4,
    ],
    hidden: ['custom.2', 'custom.404', 'custom.2', 'custom.7'],
  });
  assert.deepEqual(snapshot, {
    toolbars: [
      { id: 'custom.2', name: 'Mine', tools: ['LINE', 'CIRCLE'] },
      { id: 'custom.7', name: 'Empty', tools: [] },
      { id: 'custom.8', name: 'Bad tools', tools: [] },
      { id: 'custom.9', name: 'Removed', tools: ['ARC', 'CIRCLE'] },
    ],
    hidden: ['custom.2', 'custom.7'],
  });
  assert.equal(Object.isFrozen(snapshot), true);
  assert.equal(Object.isFrozen(snapshot.toolbars), true);
  assert.equal(Object.isFrozen(snapshot.toolbars[0]), true);
  assert.equal(Object.isFrozen(snapshot.toolbars[0].tools), true);
  assert.deepEqual(normalizeCustomToolbarsSnapshot(null), { toolbars: [], hidden: [] });
  assert.deepEqual(normalizeCustomToolbarsSnapshot({ toolbars: [] }), { toolbars: [], hidden: [] });
  assert.deepEqual(normalizeCustomToolbarsSnapshot({ toolbars: 'nope' }), { toolbars: [], hidden: [] });
  assert.deepEqual(
    normalizeCustomToolbarsSnapshot({ toolbars: [{ id: 'custom.1', name: 'Empty', tools: ['NOT_A_TOOL'] }] }),
    { toolbars: [{ id: 'custom.1', name: 'Empty', tools: [] }], hidden: [] },
    'a stored fake tool is dropped rather than restored',
  );
});

test('oversized custom toolbar lists are capped', () => {
  const many = Array.from({ length: 150 }, (_, index) => ({
    id: `custom.${index + 1}`,
    name: `Toolbar ${index + 1}`,
    tools: ['LINE'],
  }));
  const snapshot = normalizeCustomToolbarsSnapshot({ toolbars: many, hidden: [] });
  assert.equal(snapshot.toolbars.length, 100);
  assert.equal(snapshot.toolbars[99].id, 'custom.100');
  const hidden = Array.from({ length: 5000 }, (_, index) => `custom.${index + 1}`);
  const hiddenSnapshot = normalizeCustomToolbarsSnapshot({
    toolbars: many.slice(0, 3),
    hidden,
  });
  assert.deepEqual(hiddenSnapshot.hidden, ['custom.1', 'custom.2', 'custom.3']);
});

test('custom toolbars round-trip and a fresh load restores order, visibility, names and tools', () => {
  resetStores();
  const storage = memoryStorage();
  const saved = normalizeCustomToolbarsSnapshot({
    toolbars: [
      { id: 'custom.3', name: 'Second', tools: ['LINE'] },
      { id: 'custom.1', name: 'First', tools: ['CIRCLE', 'GONE'] },
    ],
    hidden: ['custom.1'],
  });
  assert.equal(saveCustomToolbars(saved, storage), true);
  assert.equal(JSON.parse(storage.entries.get(CONCEPT_TOOLBAR_CUSTOM_STORAGE_KEY)).version, 1);
  assert.equal(JSON.parse(serializeCustomToolbars(saved)).version, 1);
  storage.writes.length = 0;

  setCustomToolbarStorageForTests(storage);
  let calls = 0;
  const off = subscribeCustomToolbars(() => { calls += 1; });
  assert.deepEqual(customToolbarsSnapshot(), {
    toolbars: [
      { id: 'custom.3', name: 'Second', tools: ['LINE'] },
      { id: 'custom.1', name: 'First', tools: ['CIRCLE'] },
    ],
    hidden: ['custom.1'],
  });
  assert.equal(calls, 0, 'loading does not notify subscribers');
  assert.equal(isCustomToolbarVisible('custom.1'), false);
  assert.equal(isCustomToolbarVisible('custom.3'), true);

  const created = createCustomToolbar('Third', []);
  assert.equal(created.ok, true);
  assert.equal(created.id, 'custom.4', 'the next id continues after the highest restored id');
  assert.equal(storage.writes.length, 1);
  assert.deepEqual(loadCustomToolbars(storage).toolbars[2], {
    id: 'custom.4',
    name: 'Third',
    tools: [],
  });

  reloadCustomToolbarsForTests();
  assert.deepEqual(customToolbarsSnapshot(), loadCustomToolbars(storage));
  assert.equal(calls, 1, 'reloading does not notify on its own');
  off();
  resetStores();
});

test('every custom toolbar change persists and no-op writes leave storage unchanged', () => {
  resetStores();
  const storage = memoryStorage();
  setCustomToolbarStorageForTests(storage);
  assert.deepEqual(customToolbarsSnapshot(), { toolbars: [], hidden: [] });
  assert.equal(storage.writes.length, 0);

  let calls = 0;
  const off = subscribeCustomToolbars(() => { calls += 1; });
  const created = createCustomToolbar('Mine', ['LINE', 'CIRCLE']);
  assert.equal(created.ok, true);
  assert.equal(storage.writes.length, 1);
  const id = created.id;

  assert.deepEqual(renameCustomToolbar(id, '  Mine  '), { ok: true });
  assert.deepEqual(setCustomToolbarTools(id, ['LINE', 'CIRCLE']), { ok: true });
  assert.deepEqual(removeCustomToolbarTool(id, 'ARC'), { ok: true });
  setCustomToolbarVisible(id, true);
  resetCustomToolbarVisibility();
  assert.equal(storage.writes.length, 1);
  assert.equal(calls, 1, 'identical writes never notify');
  assert.deepEqual(customToolbarsSnapshot(), loadCustomToolbars(storage));

  assert.deepEqual(renameCustomToolbar(id, 'Renamed'), { ok: true });
  assert.equal(storage.writes.length, 2);
  setCustomToolbarVisible(id, false);
  assert.equal(storage.writes.length, 3);
  assert.deepEqual(loadCustomToolbars(storage).hidden, [id]);
  assert.deepEqual(setCustomToolbarTools(id, ['CIRCLE', 'LINE']), { ok: true });
  assert.equal(storage.writes.length, 4);
  assert.deepEqual(loadCustomToolbars(storage).toolbars[0].tools, ['CIRCLE', 'LINE']);
  assert.deepEqual(removeCustomToolbarTool(id, 'CIRCLE'), { ok: true });
  assert.equal(storage.writes.length, 5);
  assert.deepEqual(loadCustomToolbars(storage).toolbars[0].tools, ['LINE']);

  assert.deepEqual(renameCustomToolbar(id, ' '), { ok: false, error: 'name_required' });
  assert.deepEqual(setCustomToolbarTools(id, ['NOPE']), { ok: false, error: 'tool_unknown' });
  assert.deepEqual(setCustomToolbarTools(id, ['LINE', 'LINE']), { ok: false, error: 'tool_duplicate' });
  assert.equal(deleteCustomToolbar('custom.404'), false);
  assert.equal(storage.writes.length, 5, 'refused writes never touch storage');

  resetCustomToolbarVisibility();
  assert.equal(storage.writes.length, 6);
  assert.deepEqual(loadCustomToolbars(storage).hidden, []);
  assert.equal(loadCustomToolbars(storage).toolbars.length, 1, 'visibility reset keeps custom toolbars');
  resetCustomToolbarVisibility();
  assert.equal(storage.writes.length, 6);
  setCustomToolbarVisible(id, false);
  assert.equal(storage.writes.length, 7);
  setCustomToolbarVisible(id, true);
  assert.equal(storage.writes.length, 8);

  assert.equal(deleteCustomToolbar(id), true);
  assert.equal(storage.writes.length, 9);
  assert.deepEqual(loadCustomToolbars(storage), { toolbars: [], hidden: [] });

  const second = createCustomToolbar('Second', []);
  assert.equal(second.ok, true);
  assert.equal(storage.writes.length, 10);
  resetCustomToolbars();
  assert.equal(storage.writes.length, 11);
  assert.deepEqual(loadCustomToolbars(storage), { toolbars: [], hidden: [] });
  resetCustomToolbars();
  assert.equal(storage.writes.length, 11);

  off();
  resetStores();
});

test('custom toolbar storage failures and corrupt entries keep the session usable', () => {
  resetStores();
  setCustomToolbarStorageForTests(throwingStorage());
  assert.deepEqual(customToolbarsSnapshot(), { toolbars: [], hidden: [] });
  const created = createCustomToolbar('Mine', ['LINE']);
  assert.equal(created.ok, true);
  assert.equal(customToolbarsSnapshot().toolbars[0].name, 'Mine');
  setCustomToolbarVisible(created.id, false);
  assert.equal(isCustomToolbarVisible(created.id), false);
  setCustomToolbarTools(created.id, ['CIRCLE']);
  assert.deepEqual(customToolbarsSnapshot().toolbars[0].tools, ['CIRCLE']);

  const throwing = throwingStorage();
  assert.deepEqual(loadCustomToolbars(throwing), { toolbars: [], hidden: [] });
  assert.equal(saveCustomToolbars(customToolbarsSnapshot(), throwing), false);
  assert.equal(saveCustomToolbars(customToolbarsSnapshot(), null), false);

  for (const raw of [
    '###',
    'null',
    JSON.stringify({ version: 0, data: { toolbars: [] } }),
    serializeConceptToolbarEnvelope({ toolbars: 'nope' }),
  ]) {
    const storage = memoryStorage({ [CONCEPT_TOOLBAR_CUSTOM_STORAGE_KEY]: raw });
    assert.deepEqual(loadCustomToolbars(storage), { toolbars: [], hidden: [] });
    assert.deepEqual(parseCustomToolbars(raw), { toolbars: [], hidden: [] });
  }
  const fake = parseCustomToolbars(serializeConceptToolbarEnvelope({
    toolbars: [{ id: 'custom.1', name: 'Fake', tools: ['NOT_A_TOOL'] }],
  }));
  assert.deepEqual(fake, {
    toolbars: [{ id: 'custom.1', name: 'Fake', tools: [] }],
    hidden: [],
  });

  setCustomToolbarStorageForTests(null);
  assert.deepEqual(customToolbarsSnapshot(), { toolbars: [], hidden: [] });
  const session = createCustomToolbar('Session', ['LINE']);
  assert.equal(session.ok, true);
  assert.equal(customToolbarsSnapshot().toolbars[0].id, 'custom.1');
  resetStores();
});
