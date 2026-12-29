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
import { STORE, memoryStorage, physicalLines, replaceLocalStorage, stripComments, valid, withInjected } from "./real-change.ts";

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
