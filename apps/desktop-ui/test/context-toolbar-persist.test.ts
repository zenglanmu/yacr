// Mechanical context toolbar preference persistence.
//
// All five preferences (`showOnSelection`, `showQuickConfigurations`,
// `showInShortcutMenu`, `showQuickMates`, `showFlipAlignmentLockRotation`) live
// in one versioned localStorage key
// (`yacr.mechanical.contextToolbar` v1
// `{version, showOnSelection, showQuickConfigurations, showInShortcutMenu,
// showQuickMates, showFlipAlignmentLockRotation}`).
// Real changes write only that key and preserve the other preferences; repeated
// or invalid values write nothing. Hydration is safe for absent/blocked
// storage, bad JSON, a wrong version, a non-object payload, a missing required
// field or a wrong-typed field (all fall back to true/true/true/true/true),
// accepts a legacy v1 payload missing `showInShortcutMenu`, `showQuickMates` or
// `showFlipAlignmentLockRotation` with each missing field defaulting to true,
// ignores unknown extra fields, never writes or removes storage and notifies
// only on a real change. Reset removes the key
// even when already at the defaults and notifies only on a real change. Every
// storage access is wrapped, so blocked/failing storage keeps the in-memory
// state. The store is imported and executed; no JSX loader is involved.
import test, { afterEach, beforeEach } from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { readModule } from './helpers.ts';
import {
  CONTEXT_TOOLBAR_STORAGE_KEY,
  CONTEXT_TOOLBAR_STORAGE_VERSION,
  contextToolbarSnapshot,
  hydrateContextToolbar,
  parseContextToolbarStorage,
  reloadContextToolbarForTests,
  resetContextToolbar,
  setContextToolbarStorageForTests,
  setShowFlipAlignmentLockRotation,
  setShowInShortcutMenu,
  setShowOnSelection,
  setShowQuickConfigurations,
  setShowQuickMates,
  subscribeContextToolbar,
} from '../src/domains/mechanical/context-toolbar-store.ts';

const STORE = 'domains/mechanical/context-toolbar-store.ts';

beforeEach(() => {
  setContextToolbarStorageForTests(null);
});
afterEach(() => {
  setContextToolbarStorageForTests(null);
});

function physicalLines(text) {
  return text.endsWith('\n') ? text.slice(0, -1).split('\n').length : text.split('\n').length;
}

function stripComments(source) {
  return source
    .replace(/\/\*[\s\S]*?\*\//g, '')
    .replace(/(^|[^:])\/\/[^\n]*/g, '$1');
}

function memoryStorage(initial = {}) {
  const entries = new Map(Object.entries(initial));
  const storage = {
    entries,
    writes: 0,
    removes: 0,
    gets: 0,
    keys: [],
    getItem: key => {
      storage.gets += 1;
      storage.keys.push(key);
      return entries.has(key) ? entries.get(key) : null;
    },
    setItem: (key, value) => {
      storage.writes += 1;
      storage.keys.push(key);
      entries.set(key, String(value));
    },
    removeItem: key => {
      storage.removes += 1;
      storage.keys.push(key);
      entries.delete(key);
    },
  };
  return storage;
}

function withInjected(storage, body) {
  setContextToolbarStorageForTests(storage);
  try {
    return body(storage);
  } finally {
    setContextToolbarStorageForTests(null);
  }
}

function replaceLocalStorage(descriptor) {
  const previous = Object.getOwnPropertyDescriptor(globalThis, 'localStorage');
  Object.defineProperty(globalThis, 'localStorage', { configurable: true, ...descriptor });
  return () => {
    if (previous === undefined) delete globalThis.localStorage;
    else Object.defineProperty(globalThis, 'localStorage', previous);
  };
}

const valid = (
  showOnSelection,
  showQuickConfigurations,
  showInShortcutMenu = true,
  showQuickMates = true,
  showFlipAlignmentLockRotation = true,
) => JSON.stringify({
  version: CONTEXT_TOOLBAR_STORAGE_VERSION,
  showOnSelection,
  showQuickConfigurations,
  showInShortcutMenu,
  showQuickMates,
  showFlipAlignmentLockRotation,
});

test('a real change writes only the single versioned key and preserves the other preference', () => {
  const storage = memoryStorage();
  withInjected(storage, () => {
    assert.equal(CONTEXT_TOOLBAR_STORAGE_KEY, 'yacr.mechanical.contextToolbar');
    assert.equal(CONTEXT_TOOLBAR_STORAGE_VERSION, 1);
    assert.deepEqual(
      contextToolbarSnapshot(),
      { showOnSelection: true, showQuickConfigurations: true, showInShortcutMenu: true, showQuickMates: true, showFlipAlignmentLockRotation: true },
    );
    assert.equal(storage.writes, 0, 'the defaults write nothing');

    let calls = 0;
    const unsubscribe = subscribeContextToolbar(() => { calls += 1; });
    const initial = contextToolbarSnapshot();

    setShowOnSelection(true);
    setShowOnSelection('false');
    setShowQuickConfigurations(0);
    setShowQuickConfigurations(null);
    setShowInShortcutMenu('false');
    setShowInShortcutMenu(null);
    setShowQuickMates('false');
    setShowQuickMates(null);
    setShowFlipAlignmentLockRotation('false');
    setShowFlipAlignmentLockRotation(null);
    assert.equal(storage.writes, 0, 'repeated and invalid values write nothing');
    assert.equal(calls, 0, 'repeated and invalid values publish nothing');
    assert.equal(contextToolbarSnapshot(), initial, 'a no-op keeps the same reference');

    setShowQuickConfigurations(false);
    assert.equal(storage.writes, 1);
    assert.equal(storage.entries.size, 1, 'only the single context toolbar key is written');
    assert.deepEqual(JSON.parse(storage.entries.get(CONTEXT_TOOLBAR_STORAGE_KEY)), {
      version: 1,
      showOnSelection: true,
      showQuickConfigurations: false,
      showInShortcutMenu: true,
      showQuickMates: true,
      showFlipAlignmentLockRotation: true,
    });
    assert.deepEqual(
      Object.keys(JSON.parse(storage.entries.get(CONTEXT_TOOLBAR_STORAGE_KEY))),
      ['version', 'showOnSelection', 'showQuickConfigurations', 'showInShortcutMenu', 'showQuickMates', 'showFlipAlignmentLockRotation'],
      'the v1 write order is version, showOnSelection, showQuickConfigurations, showInShortcutMenu, showQuickMates, showFlipAlignmentLockRotation',
    );
    assert.equal(calls, 1);
    assert.equal(Object.isFrozen(contextToolbarSnapshot()), true);
    assert.equal(initial.showQuickConfigurations, true, 'the previous snapshot is unchanged');

    setShowQuickConfigurations(false);
    assert.equal(storage.writes, 1, 'a repeated quick-configurations value writes nothing');

    setShowOnSelection(false);
    assert.equal(storage.writes, 2);
    assert.deepEqual(JSON.parse(storage.entries.get(CONTEXT_TOOLBAR_STORAGE_KEY)), {
      version: 1,
      showOnSelection: false,
      showQuickConfigurations: false,
      showInShortcutMenu: true,
      showQuickMates: true,
      showFlipAlignmentLockRotation: true,
    });
    assert.equal(calls, 2);

    storage.entries.set('unrelated.key', 'keep');
    setShowQuickConfigurations(true);
    assert.equal(storage.writes, 3);
    assert.deepEqual(JSON.parse(storage.entries.get(CONTEXT_TOOLBAR_STORAGE_KEY)), {
      version: 1,
      showOnSelection: false,
      showQuickConfigurations: true,
      showInShortcutMenu: true,
      showQuickMates: true,
      showFlipAlignmentLockRotation: true,
    });
    assert.equal(storage.entries.get('unrelated.key'), 'keep', 'other keys are never touched');
    assert.equal(storage.removes, 0);
    assert.ok(storage.keys.every(key => key === CONTEXT_TOOLBAR_STORAGE_KEY));
    unsubscribe();
  });
});

test('the parser accepts only a complete v1 boolean payload and ignores unknown fields', () => {
  assert.equal(parseContextToolbarStorage(null), null);
  assert.equal(parseContextToolbarStorage(undefined), null);
  assert.equal(parseContextToolbarStorage(''), null);
  assert.equal(parseContextToolbarStorage('{'), null);
  assert.equal(parseContextToolbarStorage('null'), null);
  assert.equal(parseContextToolbarStorage('true'), null);
  assert.equal(parseContextToolbarStorage('1'), null);
  assert.equal(parseContextToolbarStorage('[]'), null);
  assert.equal(parseContextToolbarStorage('"text"'), null);
  assert.equal(parseContextToolbarStorage(JSON.stringify({ version: 2, showOnSelection: false, showQuickConfigurations: false })), null);
  assert.equal(parseContextToolbarStorage(JSON.stringify({ version: '1', showOnSelection: false, showQuickConfigurations: false })), null);
  assert.equal(parseContextToolbarStorage(JSON.stringify({ showOnSelection: false, showQuickConfigurations: false, showInShortcutMenu: true })), null);
  assert.equal(parseContextToolbarStorage(JSON.stringify({ version: 1 })), null, 'missing both fields defaults');
  assert.equal(parseContextToolbarStorage(JSON.stringify({ version: 1, showOnSelection: false })), null, 'missing one field defaults');
  assert.equal(parseContextToolbarStorage(JSON.stringify({ version: 1, showQuickConfigurations: false })), null, 'missing one field defaults');
  assert.equal(parseContextToolbarStorage(JSON.stringify({ version: 1, showOnSelection: 1, showQuickConfigurations: false })), null);
  assert.equal(parseContextToolbarStorage(JSON.stringify({ version: 1, showOnSelection: false, showQuickConfigurations: 'false' })), null);
  assert.equal(parseContextToolbarStorage(JSON.stringify({ version: 1, showOnSelection: null, showQuickConfigurations: false })), null);
  assert.equal(
    parseContextToolbarStorage(JSON.stringify({ version: 1, showOnSelection: false, showQuickConfigurations: false, showInShortcutMenu: 'false' })),
    null,
    'a present but wrong-typed showInShortcutMenu rejects the whole payload',
  );
  assert.equal(
    parseContextToolbarStorage(JSON.stringify({ version: 1, showOnSelection: false, showQuickConfigurations: false, showInShortcutMenu: null })),
    null,
  );
  assert.equal(
    parseContextToolbarStorage(JSON.stringify({ version: 1, showOnSelection: false, showQuickConfigurations: false, showInShortcutMenu: 1 })),
    null,
  );
  assert.equal(
    parseContextToolbarStorage(JSON.stringify({ version: 1, showOnSelection: false, showQuickConfigurations: false, showQuickMates: 'false' })),
    null,
    'a present but wrong-typed showQuickMates rejects the whole payload',
  );
  assert.equal(
    parseContextToolbarStorage(JSON.stringify({ version: 1, showOnSelection: false, showQuickConfigurations: false, showQuickMates: null })),
    null,
  );
  assert.equal(
    parseContextToolbarStorage(JSON.stringify({ version: 1, showOnSelection: false, showQuickConfigurations: false, showQuickMates: 1 })),
    null,
  );
  assert.equal(
    parseContextToolbarStorage(JSON.stringify({ version: 1, showOnSelection: false, showQuickConfigurations: false, showFlipAlignmentLockRotation: 'false' })),
    null,
    'a present but wrong-typed showFlipAlignmentLockRotation rejects the whole payload',
  );
  assert.equal(
    parseContextToolbarStorage(JSON.stringify({ version: 1, showOnSelection: false, showQuickConfigurations: false, showFlipAlignmentLockRotation: null })),
    null,
  );
  assert.equal(
    parseContextToolbarStorage(JSON.stringify({ version: 1, showOnSelection: false, showQuickConfigurations: false, showFlipAlignmentLockRotation: 1 })),
    null,
  );
  assert.equal(parseContextToolbarStorage(JSON.stringify({ version: 1, showOnSelection: false, showQuickConfigurations: false, note: 'x'.repeat(5000) })), null, 'oversized payloads are refused');

  const unknown = parseContextToolbarStorage(JSON.stringify({
    version: 1,
    showOnSelection: false,
    showQuickConfigurations: true,
    futureField: ['ignored'],
  }));
  assert.deepEqual(
    unknown,
    { showOnSelection: false, showQuickConfigurations: true, showInShortcutMenu: true, showQuickMates: true, showFlipAlignmentLockRotation: true },
    'unknown fields are ignored and missing legacy showInShortcutMenu/showQuickMates default to true',
  );
  assert.equal(Object.isFrozen(unknown), true);
  assert.deepEqual(
    parseContextToolbarStorage(JSON.stringify({ version: 1, showOnSelection: false, showQuickConfigurations: false })),
    { showOnSelection: false, showQuickConfigurations: false, showInShortcutMenu: true, showQuickMates: true, showFlipAlignmentLockRotation: true },
    'a legacy v1 payload without showInShortcutMenu/showQuickMates keeps the other two values and defaults the new ones',
  );
  assert.deepEqual(
    parseContextToolbarStorage(valid(false, false)),
    { showOnSelection: false, showQuickConfigurations: false, showInShortcutMenu: true, showQuickMates: true, showFlipAlignmentLockRotation: true },
  );
  assert.deepEqual(
    parseContextToolbarStorage(valid(false, true, false)),
    { showOnSelection: false, showQuickConfigurations: true, showInShortcutMenu: false, showQuickMates: true, showFlipAlignmentLockRotation: true },
    'the values restore independently',
  );
  assert.deepEqual(
    parseContextToolbarStorage(valid(false, true, false, false)),
    { showOnSelection: false, showQuickConfigurations: true, showInShortcutMenu: false, showQuickMates: false, showFlipAlignmentLockRotation: true },
    'showQuickMates restores independently of the other three',
  );
  assert.deepEqual(
    parseContextToolbarStorage(valid(false, true, false, false, false)),
    { showOnSelection: false, showQuickConfigurations: true, showInShortcutMenu: false, showQuickMates: false, showFlipAlignmentLockRotation: false },
    'showFlipAlignmentLockRotation restores independently of the other four',
  );
  assert.deepEqual(
    parseContextToolbarStorage(valid(true, true)),
    { showOnSelection: true, showQuickConfigurations: true, showInShortcutMenu: true, showQuickMates: true, showFlipAlignmentLockRotation: true },
  );
});

test('hydration falls back to defaults without writing or removing storage and notifies only on change', () => {
  const storage = memoryStorage();
  withInjected(storage, () => {
    assert.deepEqual(contextToolbarSnapshot(), { showOnSelection: true, showQuickConfigurations: true, showInShortcutMenu: true, showQuickMates: true, showFlipAlignmentLockRotation: true });
    assert.equal(storage.writes + storage.removes, 0, 'an absent key writes and removes nothing');
    assert.ok(storage.gets >= 1, 'injection hydration reads the key once and writes nothing');

    let calls = 0;
    const unsubscribe = subscribeContextToolbar(() => { calls += 1; });
    const before = contextToolbarSnapshot();

    hydrateContextToolbar();
    assert.equal(calls, 0, 'hydrating the same state publishes nothing');
    assert.equal(contextToolbarSnapshot(), before, 'hydrating an unchanged state keeps the reference');

    setShowOnSelection(false);
    assert.equal(calls, 1);
    const writes = storage.writes;
    const removes = storage.removes;

    storage.entries.set(CONTEXT_TOOLBAR_STORAGE_KEY, '{bad json');
    hydrateContextToolbar();
    assert.deepEqual(contextToolbarSnapshot(), { showOnSelection: true, showQuickConfigurations: true, showInShortcutMenu: true, showQuickMates: true, showFlipAlignmentLockRotation: true }, 'bad JSON defaults');
    assert.equal(calls, 2, 'a real hydration change notifies once');
    assert.equal(storage.writes, writes, 'hydration does not write');
    assert.equal(storage.removes, removes, 'hydration does not remove');

    storage.entries.set(CONTEXT_TOOLBAR_STORAGE_KEY, JSON.stringify({ version: 2, showOnSelection: false, showQuickConfigurations: false }));
    hydrateContextToolbar();
    assert.deepEqual(contextToolbarSnapshot(), { showOnSelection: true, showQuickConfigurations: true, showInShortcutMenu: true, showQuickMates: true, showFlipAlignmentLockRotation: true }, 'wrong version defaults');
    assert.equal(calls, 2, 'a hydration that keeps the default publishes nothing');

    storage.entries.set(CONTEXT_TOOLBAR_STORAGE_KEY, valid(false, true));
    hydrateContextToolbar();
    assert.deepEqual(contextToolbarSnapshot(), { showOnSelection: false, showQuickConfigurations: true, showInShortcutMenu: true, showQuickMates: true, showFlipAlignmentLockRotation: true }, 'valid persisted state restores');
    assert.equal(calls, 3);
    assert.equal(Object.isFrozen(contextToolbarSnapshot()), true);
    assert.equal(storage.writes, writes, 'valid hydration does not write');
    assert.equal(storage.removes, removes, 'valid hydration does not remove');

    hydrateContextToolbar();
    assert.equal(calls, 3, 'repeating hydration of the same state stays silent');
    unsubscribe();
  });
});

test('another window writing or clearing the key re-hydrates without writing back', () => {
  const storage = memoryStorage({ 'unrelated.key': 'keep' });
  withInjected(storage, () => {
    let calls = 0;
    const unsubscribe = subscribeContextToolbar(() => { calls += 1; });
    const writes = storage.writes;
    const removes = storage.removes;

    storage.entries.set(CONTEXT_TOOLBAR_STORAGE_KEY, valid(false, true));
    hydrateContextToolbar();
    assert.deepEqual(
      contextToolbarSnapshot(),
      { showOnSelection: false, showQuickConfigurations: true, showInShortcutMenu: true, showQuickMates: true, showFlipAlignmentLockRotation: true },
      'a foreign write restores the persisted pair',
    );
    assert.equal(calls, 1, 'the foreign change publishes once');
    assert.equal(storage.writes, writes, 'a foreign write is never echoed back');
    assert.equal(storage.removes, removes, 'a foreign write is not removed');

    hydrateContextToolbar();
    assert.equal(calls, 1, 're-hydrating the same foreign state stays silent');

    storage.entries.delete(CONTEXT_TOOLBAR_STORAGE_KEY);
    hydrateContextToolbar();
    assert.deepEqual(
      contextToolbarSnapshot(),
      { showOnSelection: true, showQuickConfigurations: true, showInShortcutMenu: true, showQuickMates: true, showFlipAlignmentLockRotation: true },
      'a clear returns both preferences to the defaults',
    );
    assert.equal(calls, 2, 'the clear publishes once');
    assert.equal(storage.entries.get('unrelated.key'), 'keep', 'other keys are untouched');
    assert.equal(storage.writes, writes, 'a clear is not written back');
    assert.equal(storage.removes, removes, 'a clear is not removed again');
    unsubscribe();
  });
});

test('storage is injected/reloaded and a restart restores all five persisted preferences', () => {
  const storage = memoryStorage();
  withInjected(storage, () => {
    setShowOnSelection(false);
    setShowQuickConfigurations(false);
    setShowInShortcutMenu(false);
    setShowQuickMates(false);
    setShowFlipAlignmentLockRotation(false);
    assert.deepEqual(
      contextToolbarSnapshot(),
      { showOnSelection: false, showQuickConfigurations: false, showInShortcutMenu: false, showQuickMates: false, showFlipAlignmentLockRotation: false },
    );

    let calls = 0;
    const unsubscribe = subscribeContextToolbar(() => { calls += 1; });
    reloadContextToolbarForTests();
    assert.deepEqual(
      contextToolbarSnapshot(),
      { showOnSelection: false, showQuickConfigurations: false, showInShortcutMenu: false, showQuickMates: false, showFlipAlignmentLockRotation: false },
      'a reload/restart restores the persisted quintuple',
    );
    assert.equal(calls, 1, 'reload notifies only because the default snapshot really changed');
    assert.equal(Object.isFrozen(contextToolbarSnapshot()), true);
    const writes = storage.writes;
    hydrateContextToolbar();
    assert.equal(calls, 1);
    assert.equal(storage.writes, writes, 'restart hydration writes nothing');

    // The storage-injection hook itself forgets the cached snapshot and
    // hydrates again, so it models a fresh launch too.
    setContextToolbarStorageForTests(storage);
    assert.deepEqual(
      contextToolbarSnapshot(),
      { showOnSelection: false, showQuickConfigurations: false, showInShortcutMenu: false, showQuickMates: false, showFlipAlignmentLockRotation: false },
    );
    unsubscribe();
  });
});

test('showInShortcutMenu changes independently, persists all five values and restores by reset', () => {
  const storage = memoryStorage();
  withInjected(storage, () => {
    let calls = 0;
    const unsubscribe = subscribeContextToolbar(() => { calls += 1; });

    setShowInShortcutMenu(false);
    assert.equal(calls, 1);
    assert.deepEqual(
      contextToolbarSnapshot(),
      { showOnSelection: true, showQuickConfigurations: true, showInShortcutMenu: false, showQuickMates: true, showFlipAlignmentLockRotation: true },
      'the shortcut-menu preference changes alone',
    );
    assert.equal(storage.writes, 1);
    assert.deepEqual(JSON.parse(storage.entries.get(CONTEXT_TOOLBAR_STORAGE_KEY)), {
      version: 1,
      showOnSelection: true,
      showQuickConfigurations: true,
      showInShortcutMenu: false,
      showQuickMates: true,
      showFlipAlignmentLockRotation: true,
    });

    setShowInShortcutMenu(false);
    assert.equal(calls, 1, 'repeating false writes and publishes nothing');
    assert.equal(storage.writes, 1);

    setShowOnSelection(false);
    assert.equal(calls, 2);
    assert.deepEqual(JSON.parse(storage.entries.get(CONTEXT_TOOLBAR_STORAGE_KEY)), {
      version: 1,
      showOnSelection: false,
      showQuickConfigurations: true,
      showInShortcutMenu: false,
      showQuickMates: true,
      showFlipAlignmentLockRotation: true,
    }, 'a change to another preference preserves the hidden shortcut-menu preference');

    // A legacy payload (no showInShortcutMenu) restores the old two values and
    // defaults the new one to true without rewriting storage.
    const writes = storage.writes;
    storage.entries.set(
      CONTEXT_TOOLBAR_STORAGE_KEY,
      JSON.stringify({ version: 1, showOnSelection: false, showQuickConfigurations: false }),
    );
    hydrateContextToolbar();
    assert.equal(calls, 3);
    assert.deepEqual(
      contextToolbarSnapshot(),
      { showOnSelection: false, showQuickConfigurations: false, showInShortcutMenu: true, showQuickMates: true, showFlipAlignmentLockRotation: true },
      'a legacy persisted payload defaults only the new preference',
    );
    assert.equal(storage.writes, writes, 'legacy hydration writes nothing back');

    resetContextToolbar();
    assert.deepEqual(
      contextToolbarSnapshot(),
      { showOnSelection: true, showQuickConfigurations: true, showInShortcutMenu: true, showQuickMates: true, showFlipAlignmentLockRotation: true },
      'reset restores the third preference to true too',
    );
    assert.equal(calls, 4);
    assert.equal(storage.entries.has(CONTEXT_TOOLBAR_STORAGE_KEY), false);
    unsubscribe();
  });
});

test('showQuickMates changes independently, persists all five values and legacy payloads default it to true', () => {
  const storage = memoryStorage();
  withInjected(storage, () => {
    let calls = 0;
    const unsubscribe = subscribeContextToolbar(() => { calls += 1; });

    setShowQuickMates(false);
    assert.equal(calls, 1);
    assert.deepEqual(
      contextToolbarSnapshot(),
      { showOnSelection: true, showQuickConfigurations: true, showInShortcutMenu: true, showQuickMates: false, showFlipAlignmentLockRotation: true },
      'the quick mates preference changes alone',
    );
    assert.equal(storage.writes, 1);
    assert.deepEqual(JSON.parse(storage.entries.get(CONTEXT_TOOLBAR_STORAGE_KEY)), {
      version: 1,
      showOnSelection: true,
      showQuickConfigurations: true,
      showInShortcutMenu: true,
      showQuickMates: false,
      showFlipAlignmentLockRotation: true,
    });

    setShowQuickMates(false);
    assert.equal(calls, 1, 'repeating false writes and publishes nothing');
    assert.equal(storage.writes, 1);

    setShowOnSelection(false);
    assert.equal(calls, 2);
    assert.equal(contextToolbarSnapshot().showQuickMates, false, 'another preference preserves the hidden quick mates control');
    assert.deepEqual(JSON.parse(storage.entries.get(CONTEXT_TOOLBAR_STORAGE_KEY)), {
      version: 1,
      showOnSelection: false,
      showQuickConfigurations: true,
      showInShortcutMenu: true,
      showQuickMates: false,
      showFlipAlignmentLockRotation: true,
    });

    // A legacy payload from before showQuickMates existed restores the other
    // three values and defaults the missing one to true without writing back.
    const writes = storage.writes;
    storage.entries.set(
      CONTEXT_TOOLBAR_STORAGE_KEY,
      JSON.stringify({ version: 1, showOnSelection: false, showQuickConfigurations: false, showInShortcutMenu: false }),
    );
    hydrateContextToolbar();
    assert.equal(calls, 3);
    assert.deepEqual(
      contextToolbarSnapshot(),
      { showOnSelection: false, showQuickConfigurations: false, showInShortcutMenu: false, showQuickMates: true, showFlipAlignmentLockRotation: true },
      'a legacy persisted payload defaults only the new quick mates preference',
    );
    assert.equal(storage.writes, writes, 'legacy hydration writes nothing back');

    resetContextToolbar();
    assert.deepEqual(
      contextToolbarSnapshot(),
      { showOnSelection: true, showQuickConfigurations: true, showInShortcutMenu: true, showQuickMates: true, showFlipAlignmentLockRotation: true },
      'reset restores the quick mates preference to true too',
    );
    assert.equal(calls, 4);
    assert.equal(storage.entries.has(CONTEXT_TOOLBAR_STORAGE_KEY), false);
    unsubscribe();
  });
});

test('showFlipAlignmentLockRotation changes independently, persists all five values and legacy payloads default it to true', () => {
  const storage = memoryStorage();
  withInjected(storage, () => {
    let calls = 0;
    const unsubscribe = subscribeContextToolbar(() => { calls += 1; });

    setShowFlipAlignmentLockRotation(false);
    assert.equal(calls, 1);
    assert.deepEqual(
      contextToolbarSnapshot(),
      { showOnSelection: true, showQuickConfigurations: true, showInShortcutMenu: true, showQuickMates: true, showFlipAlignmentLockRotation: false },
      'the flip-alignment/lock-rotation follow-up preference changes alone',
    );
    assert.equal(storage.writes, 1);
    assert.deepEqual(JSON.parse(storage.entries.get(CONTEXT_TOOLBAR_STORAGE_KEY)), {
      version: 1,
      showOnSelection: true,
      showQuickConfigurations: true,
      showInShortcutMenu: true,
      showQuickMates: true,
      showFlipAlignmentLockRotation: false,
    });

    setShowFlipAlignmentLockRotation(false);
    assert.equal(calls, 1, 'repeating false writes and publishes nothing');
    assert.equal(storage.writes, 1);

    setShowOnSelection(false);
    assert.equal(calls, 2);
    assert.equal(
      contextToolbarSnapshot().showFlipAlignmentLockRotation,
      false,
      'another preference preserves the hidden follow-up setting',
    );
    assert.deepEqual(JSON.parse(storage.entries.get(CONTEXT_TOOLBAR_STORAGE_KEY)), {
      version: 1,
      showOnSelection: false,
      showQuickConfigurations: true,
      showInShortcutMenu: true,
      showQuickMates: true,
      showFlipAlignmentLockRotation: false,
    });

    // A legacy payload from before the follow-up preference existed restores
    // the other four values and defaults the missing one to true without
    // writing back.
    const writes = storage.writes;
    storage.entries.set(
      CONTEXT_TOOLBAR_STORAGE_KEY,
      JSON.stringify({
        version: 1,
        showOnSelection: false,
        showQuickConfigurations: false,
        showInShortcutMenu: false,
        showQuickMates: false,
      }),
    );
    hydrateContextToolbar();
    assert.equal(calls, 3);
    assert.deepEqual(
      contextToolbarSnapshot(),
      { showOnSelection: false, showQuickConfigurations: false, showInShortcutMenu: false, showQuickMates: false, showFlipAlignmentLockRotation: true },
      'a legacy persisted payload defaults only the new follow-up preference',
    );
    assert.equal(storage.writes, writes, 'legacy hydration writes nothing back');

    resetContextToolbar();
    assert.deepEqual(
      contextToolbarSnapshot(),
      { showOnSelection: true, showQuickConfigurations: true, showInShortcutMenu: true, showQuickMates: true, showFlipAlignmentLockRotation: true },
      'reset restores the follow-up preference to true too',
    );
    assert.equal(calls, 4);
    assert.equal(storage.entries.has(CONTEXT_TOOLBAR_STORAGE_KEY), false);
    unsubscribe();
  });
});

test('reset removes the key even at defaults, keeps other keys and notifies only on a real change', () => {
  const storage = memoryStorage({
    [CONTEXT_TOOLBAR_STORAGE_KEY]: valid(true, true),
    'unrelated.key': 'keep',
  });
  withInjected(storage, () => {
    assert.deepEqual(contextToolbarSnapshot(), { showOnSelection: true, showQuickConfigurations: true, showInShortcutMenu: true, showQuickMates: true, showFlipAlignmentLockRotation: true });
    let calls = 0;
    const unsubscribe = subscribeContextToolbar(() => { calls += 1; });

    resetContextToolbar();
    assert.equal(storage.entries.has(CONTEXT_TOOLBAR_STORAGE_KEY), false, 'a stale default key is still removed');
    assert.equal(storage.entries.get('unrelated.key'), 'keep', 'reset never touches other keys');
    assert.equal(storage.removes, 1);
    assert.equal(calls, 0, 'reset at the defaults publishes nothing');
    assert.equal(contextToolbarSnapshot().showOnSelection, true);
    assert.equal(contextToolbarSnapshot().showQuickConfigurations, true);

    setShowQuickConfigurations(false);
    setShowOnSelection(false);
    assert.equal(calls, 2);
    resetContextToolbar();
    assert.deepEqual(contextToolbarSnapshot(), { showOnSelection: true, showQuickConfigurations: true, showInShortcutMenu: true, showQuickMates: true, showFlipAlignmentLockRotation: true }, 'reset restores both defaults');
    assert.equal(calls, 3, 'reset from non-defaults notifies once');
    assert.equal(storage.entries.has(CONTEXT_TOOLBAR_STORAGE_KEY), false);
    assert.equal(storage.entries.get('unrelated.key'), 'keep');

    resetContextToolbar();
    assert.equal(calls, 3, 'a second reset at defaults stays silent');
    assert.equal(storage.entries.has(CONTEXT_TOOLBAR_STORAGE_KEY), false);
    unsubscribe();
  });
});

test('blocked storage, throwing getter/getItem/setItem/removeItem never throw and keep the session state', () => {
  // Blocked `localStorage` property read (private modes) with no override.
  setContextToolbarStorageForTests(null);
  const restore = replaceLocalStorage({
    get() { throw new Error('storage blocked'); },
  });
  try {
    setContextToolbarStorageForTests(undefined);
    assert.deepEqual(contextToolbarSnapshot(), { showOnSelection: true, showQuickConfigurations: true, showInShortcutMenu: true, showQuickMates: true, showFlipAlignmentLockRotation: true });
    assert.doesNotThrow(() => setShowOnSelection(false));
    assert.equal(contextToolbarSnapshot().showOnSelection, false, 'the in-memory change still applies');
    assert.doesNotThrow(() => resetContextToolbar());
    assert.deepEqual(contextToolbarSnapshot(), { showOnSelection: true, showQuickConfigurations: true, showInShortcutMenu: true, showQuickMates: true, showFlipAlignmentLockRotation: true });
  } finally {
    restore();
    setContextToolbarStorageForTests(null);
  }

  // Blocked `getItem`: hydration defaults, real changes still work.
  const blockedGet = {
    getItem() { throw new Error('denied'); },
    setItem() {},
    removeItem() {},
  };
  withInjected(blockedGet, () => {
    assert.deepEqual(contextToolbarSnapshot(), { showOnSelection: true, showQuickConfigurations: true, showInShortcutMenu: true, showQuickMates: true, showFlipAlignmentLockRotation: true });
    assert.doesNotThrow(() => setShowQuickConfigurations(false));
    assert.equal(contextToolbarSnapshot().showQuickConfigurations, false);
    assert.doesNotThrow(() => resetContextToolbar());
  });

  // Blocked `setItem`: an in-memory change persists nothing but still notifies.
  const blockedSetStorage = memoryStorage();
  blockedSetStorage.setItem = () => {
    blockedSetStorage.writes += 1;
    throw new Error('quota');
  };
  withInjected(blockedSetStorage, () => {
    let calls = 0;
    const unsubscribe = subscribeContextToolbar(() => { calls += 1; });
    assert.doesNotThrow(() => setShowOnSelection(false));
    assert.equal(contextToolbarSnapshot().showOnSelection, false, 'the session keeps the change when persistence fails');
    assert.equal(calls, 1);
    assert.equal(blockedSetStorage.entries.size, 0);
    unsubscribe();
  });

  // Blocked `removeItem`: reset still restores defaults and notifies.
  const blockedRemove = memoryStorage();
  blockedRemove.removeItem = () => {
    blockedRemove.removes += 1;
    throw new Error('denied');
  };
  withInjected(blockedRemove, () => {
    setShowOnSelection(false);
    let calls = 0;
    const unsubscribe = subscribeContextToolbar(() => { calls += 1; });
    assert.doesNotThrow(() => resetContextToolbar());
    assert.deepEqual(contextToolbarSnapshot(), { showOnSelection: true, showQuickConfigurations: true, showInShortcutMenu: true, showQuickMates: true, showFlipAlignmentLockRotation: true });
    assert.equal(calls, 1);
    assert.equal(blockedRemove.removes, 1);
    unsubscribe();
  });

  // Partial failure: setItem throws but a later valid read still restores.
  const partial = memoryStorage();
  partial.setItem = () => { throw new Error('quota'); };
  withInjected(partial, () => {
    setShowOnSelection(false);
    partial.entries.set(CONTEXT_TOOLBAR_STORAGE_KEY, valid(true, false));
    hydrateContextToolbar();
    assert.deepEqual(contextToolbarSnapshot(), { showOnSelection: true, showQuickConfigurations: false, showInShortcutMenu: true, showQuickMates: true, showFlipAlignmentLockRotation: true });
  });
});

test('every storage access addresses only the single context toolbar key', () => {
  const storage = memoryStorage();
  withInjected(storage, () => {
    setShowOnSelection(false);
    setShowQuickConfigurations(false);
    hydrateContextToolbar();
    setShowOnSelection(true);
    resetContextToolbar();
    hydrateContextToolbar();
  });
  assert.ok(storage.keys.length > 0);
  assert.ok(
    storage.keys.every(key => key === CONTEXT_TOOLBAR_STORAGE_KEY),
    'all getItem/setItem/removeItem calls use the one key',
  );
});

test('the persisted store stays free of IPC, commands, React, DOM/window and other storage', async () => {
  const source = stripComments(await readModule(STORE));
  for (const banned of [
    '@tauri-apps', 'sessionStorage', 'indexedDB', 'fetch(', 'XMLHttpRequest', 'invoke(',
    'queueCadCommand', 'runCommand', 'cad_command', "'cad_", 'createPortal', 'React',
    'useState', 'useEffect', 'useSyncExternalStore', 'document', 'window', 'setInterval',
    'setTimeout',
  ]) {
    assert.equal(source.includes(banned), false, `the store must not use ${banned}`);
  }
  assert.equal(source.split('localStorage').length - 1, 1, 'only the guarded host getter is referenced');
  assert.equal(source.split('yacr.mechanical.contextToolbar').length - 1, 1, 'only one storage key');
  for (const access of ['storage.getItem(', 'storage.setItem(', 'storage.removeItem(']) {
    assert.equal(source.split(access).length - 1, 1, `one ${access.trim()} call site`);
  }
  assert.equal(source.includes('try {'), true, 'storage accesses are wrapped');

  const files = [
    ['context-toolbar-store.ts', await readModule(STORE)],
    ['context-toolbar-preference.test.ts', await readFile(new URL('./context-toolbar-preference.test.ts', import.meta.url), 'utf8')],
    ['this suite', await readFile(new URL(import.meta.url), 'utf8')],
  ];
  for (const [name, text] of files) {
    const lines = physicalLines(text);
    assert.ok(lines > 0 && lines <= 1000, `${name} has ${lines} lines`);
  }
});
