// Quick Access Toolbar location persistence.
//
// The placement (`menuBar` or `commandManager`) lives in one versioned
// localStorage key (`yacr.mechanical.qatLocation` v1 `{version, location}`).
// A real move writes only that key; repeated or invalid values write nothing.
// Hydration is safe for absent/blocked storage, bad JSON, a wrong version, a
// non-object payload and a missing or unknown-typed location (all fall back to
// `menuBar`), ignores unknown extra fields, never writes or removes storage
// and notifies only on a real change. Reset removes the key even when already
// at the default and notifies only on a real change. Every storage access is
// wrapped, so blocked/failing storage keeps the in-memory state. The store
// itself adds no storage event listener: cross-window sync lives in the
// always-mounted `QatLocationStorageSync.tsx` component, which calls the same
// `hydrateQatLocation()` entry point. The store is imported and executed; no
// JSX loader is involved.
import test, { afterEach, beforeEach } from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { readModule } from './helpers.ts';
import {
  QAT_LOCATION_STORAGE_KEY,
  QAT_LOCATION_STORAGE_VERSION,
  hydrateQatLocation,
  parseQatLocationStorage,
  qatLocationSnapshot,
  reloadQatLocationForTests,
  resetQatLocation,
  setQatLocation,
  setQatLocationStorageForTests,
  subscribeQatLocation,
} from '../src/domains/ui/qat-location-store.ts';

const STORE = 'domains/ui/qat-location-store.ts';
const SYNC = 'domains/ui/QatLocationStorageSync.tsx';
const WORKSPACE = 'components/Workspace.tsx';

beforeEach(() => {
  setQatLocationStorageForTests(null);
});
afterEach(() => {
  setQatLocationStorageForTests(null);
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
  setQatLocationStorageForTests(storage);
  try {
    return body(storage);
  } finally {
    setQatLocationStorageForTests(null);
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

const valid = location => JSON.stringify({
  version: QAT_LOCATION_STORAGE_VERSION,
  location,
});

test('a real move writes only the single versioned key and repeats or invalid values write nothing', () => {
  const storage = memoryStorage();
  withInjected(storage, () => {
    assert.equal(QAT_LOCATION_STORAGE_KEY, 'yacr.mechanical.qatLocation');
    assert.equal(QAT_LOCATION_STORAGE_VERSION, 1);
    assert.deepEqual(qatLocationSnapshot(), { location: 'menuBar' });
    assert.equal(storage.writes, 0, 'the default writes nothing');

    let calls = 0;
    const unsubscribe = subscribeQatLocation(() => { calls += 1; });
    const initial = qatLocationSnapshot();

    setQatLocation('menuBar');
    setQatLocation('titleBar');
    setQatLocation('CommandManager');
    setQatLocation('');
    setQatLocation(null);
    setQatLocation(1);
    setQatLocation(undefined);
    assert.equal(storage.writes, 0, 'repeated and invalid values write nothing');
    assert.equal(calls, 0, 'repeated and invalid values publish nothing');
    assert.equal(qatLocationSnapshot(), initial, 'a no-op keeps the same reference');

    setQatLocation('commandManager');
    assert.equal(storage.writes, 1);
    assert.equal(storage.entries.size, 1, 'only the single QAT location key is written');
    assert.deepEqual(JSON.parse(storage.entries.get(QAT_LOCATION_STORAGE_KEY)), {
      version: 1,
      location: 'commandManager',
    });
    assert.deepEqual(
      Object.keys(JSON.parse(storage.entries.get(QAT_LOCATION_STORAGE_KEY))),
      ['version', 'location'],
      'the v1 write order is version, location',
    );
    assert.equal(calls, 1);
    assert.equal(Object.isFrozen(qatLocationSnapshot()), true);
    assert.equal(initial.location, 'menuBar', 'the previous snapshot is unchanged');

    setQatLocation('commandManager');
    assert.equal(storage.writes, 1, 'a repeated placement writes nothing');

    storage.entries.set('unrelated.key', 'keep');
    setQatLocation('menuBar');
    assert.equal(storage.writes, 2);
    assert.deepEqual(JSON.parse(storage.entries.get(QAT_LOCATION_STORAGE_KEY)), {
      version: 1,
      location: 'menuBar',
    });
    assert.equal(storage.entries.get('unrelated.key'), 'keep', 'other keys are never touched');
    assert.equal(storage.removes, 0);
    assert.ok(storage.keys.every(key => key === QAT_LOCATION_STORAGE_KEY));
    unsubscribe();
  });
});

test('the parser accepts only a complete v1 location payload and ignores unknown fields', () => {
  assert.equal(parseQatLocationStorage(null), null);
  assert.equal(parseQatLocationStorage(undefined), null);
  assert.equal(parseQatLocationStorage(''), null);
  assert.equal(parseQatLocationStorage('{'), null);
  assert.equal(parseQatLocationStorage('null'), null);
  assert.equal(parseQatLocationStorage('true'), null);
  assert.equal(parseQatLocationStorage('1'), null);
  assert.equal(parseQatLocationStorage('[]'), null);
  assert.equal(parseQatLocationStorage('"menuBar"'), null);
  assert.equal(parseQatLocationStorage(JSON.stringify({ version: 2, location: 'commandManager' })), null);
  assert.equal(parseQatLocationStorage(JSON.stringify({ version: '1', location: 'commandManager' })), null);
  assert.equal(parseQatLocationStorage(JSON.stringify({ location: 'commandManager' })), null, 'missing version defaults');
  assert.equal(parseQatLocationStorage(JSON.stringify({ version: 1 })), null, 'missing location defaults');
  assert.equal(parseQatLocationStorage(JSON.stringify({ version: 1, location: null })), null);
  assert.equal(parseQatLocationStorage(JSON.stringify({ version: 1, location: 1 })), null);
  assert.equal(parseQatLocationStorage(JSON.stringify({ version: 1, location: true })), null);
  assert.equal(parseQatLocationStorage(JSON.stringify({ version: 1, location: 'MenuBar' })), null);
  assert.equal(parseQatLocationStorage(JSON.stringify({ version: 1, location: 'menubar' })), null);
  assert.equal(parseQatLocationStorage(JSON.stringify({ version: 1, location: 'titleBar' })), null);
  assert.equal(parseQatLocationStorage(JSON.stringify({ version: 1, location: 'commandManager', note: 'x'.repeat(5000) })), null, 'oversized payloads are refused');

  const unknown = parseQatLocationStorage(JSON.stringify({
    version: 1,
    location: 'commandManager',
    futureField: ['ignored'],
  }));
  assert.deepEqual(unknown, { location: 'commandManager' }, 'unknown fields are ignored');
  assert.equal(Object.isFrozen(unknown), true);
  assert.deepEqual(parseQatLocationStorage(valid('menuBar')), { location: 'menuBar' });
  assert.deepEqual(parseQatLocationStorage(valid('commandManager')), { location: 'commandManager' });
});

test('hydration falls back to defaults without writing or removing storage and notifies only on change', () => {
  const storage = memoryStorage();
  withInjected(storage, () => {
    assert.deepEqual(qatLocationSnapshot(), { location: 'menuBar' });
    assert.equal(storage.writes + storage.removes, 0, 'an absent key writes and removes nothing');
    assert.ok(storage.gets >= 1, 'injection hydration reads the key once and writes nothing');

    let calls = 0;
    const unsubscribe = subscribeQatLocation(() => { calls += 1; });
    const before = qatLocationSnapshot();

    hydrateQatLocation();
    assert.equal(calls, 0, 'hydrating the same state publishes nothing');
    assert.equal(qatLocationSnapshot(), before, 'hydrating an unchanged state keeps the reference');

    setQatLocation('commandManager');
    assert.equal(calls, 1);
    const writes = storage.writes;
    const removes = storage.removes;

    storage.entries.set(QAT_LOCATION_STORAGE_KEY, '{bad json');
    hydrateQatLocation();
    assert.deepEqual(qatLocationSnapshot(), { location: 'menuBar' }, 'bad JSON defaults');
    assert.equal(calls, 2, 'a real hydration change notifies once');
    assert.equal(storage.writes, writes, 'hydration does not write');
    assert.equal(storage.removes, removes, 'hydration does not remove');

    storage.entries.set(QAT_LOCATION_STORAGE_KEY, JSON.stringify({ version: 2, location: 'commandManager' }));
    hydrateQatLocation();
    assert.deepEqual(qatLocationSnapshot(), { location: 'menuBar' }, 'wrong version defaults');
    assert.equal(calls, 2, 'a hydration that keeps the default publishes nothing');

    storage.entries.set(QAT_LOCATION_STORAGE_KEY, JSON.stringify({ version: '1', location: 'commandManager' }));
    hydrateQatLocation();
    assert.deepEqual(qatLocationSnapshot(), { location: 'menuBar' }, 'wrong version type defaults');
    assert.equal(calls, 2);

    storage.entries.set(QAT_LOCATION_STORAGE_KEY, JSON.stringify({ version: 1, location: 'unknown' }));
    hydrateQatLocation();
    assert.deepEqual(qatLocationSnapshot(), { location: 'menuBar' }, 'unknown location defaults');
    assert.equal(calls, 2);

    storage.entries.set(QAT_LOCATION_STORAGE_KEY, valid('commandManager'));
    hydrateQatLocation();
    assert.deepEqual(qatLocationSnapshot(), { location: 'commandManager' }, 'valid persisted state restores');
    assert.equal(calls, 3);
    assert.equal(Object.isFrozen(qatLocationSnapshot()), true);
    assert.equal(storage.writes, writes, 'valid hydration does not write');
    assert.equal(storage.removes, removes, 'valid hydration does not remove');

    hydrateQatLocation();
    assert.equal(calls, 3, 'repeating hydration of the same state stays silent');
    unsubscribe();
  });
});

test('another window writing or clearing the key re-hydrates without writing back', () => {
  const storage = memoryStorage({ 'unrelated.key': 'keep' });
  withInjected(storage, () => {
    let calls = 0;
    const unsubscribe = subscribeQatLocation(() => { calls += 1; });
    const writes = storage.writes;
    const removes = storage.removes;

    storage.entries.set(QAT_LOCATION_STORAGE_KEY, valid('commandManager'));
    hydrateQatLocation();
    assert.deepEqual(
      qatLocationSnapshot(),
      { location: 'commandManager' },
      'a foreign write restores the persisted placement',
    );
    assert.equal(calls, 1, 'the foreign change publishes once');
    assert.equal(storage.writes, writes, 'a foreign write is never echoed back');
    assert.equal(storage.removes, removes, 'a foreign write is not removed');

    hydrateQatLocation();
    assert.equal(calls, 1, 're-hydrating the same foreign state stays silent');

    storage.entries.delete(QAT_LOCATION_STORAGE_KEY);
    hydrateQatLocation();
    assert.deepEqual(qatLocationSnapshot(), { location: 'menuBar' }, 'a clear returns to the default');
    assert.equal(calls, 2, 'the clear publishes once');
    assert.equal(storage.entries.get('unrelated.key'), 'keep', 'other keys are untouched');
    assert.equal(storage.writes, writes, 'a clear is not written back');
    assert.equal(storage.removes, removes, 'a clear is not removed again');
    unsubscribe();
  });
});

test('storage is injected/reloaded and a restart restores the persisted placement', () => {
  const storage = memoryStorage();
  withInjected(storage, () => {
    setQatLocation('commandManager');
    assert.deepEqual(qatLocationSnapshot(), { location: 'commandManager' });

    let calls = 0;
    const unsubscribe = subscribeQatLocation(() => { calls += 1; });
    reloadQatLocationForTests();
    assert.deepEqual(
      qatLocationSnapshot(),
      { location: 'commandManager' },
      'a reload/restart restores the persisted placement',
    );
    assert.equal(calls, 1, 'reload notifies only because the default snapshot really changed');
    assert.equal(Object.isFrozen(qatLocationSnapshot()), true);
    const writes = storage.writes;
    hydrateQatLocation();
    assert.equal(calls, 1);
    assert.equal(storage.writes, writes, 'restart hydration writes nothing');

    // The storage-injection hook itself forgets the cached snapshot and
    // hydrates again, so it models a fresh launch too.
    setQatLocationStorageForTests(storage);
    assert.deepEqual(qatLocationSnapshot(), { location: 'commandManager' });
    unsubscribe();
  });
});

test('reset removes the key even at defaults, keeps other keys and notifies only on a real change', () => {
  const stale = memoryStorage({
    [QAT_LOCATION_STORAGE_KEY]: valid('menuBar'),
    'unrelated.key': 'keep',
  });
  withInjected(stale, () => {
    assert.deepEqual(qatLocationSnapshot(), { location: 'menuBar' });
    let calls = 0;
    const unsubscribe = subscribeQatLocation(() => { calls += 1; });

    resetQatLocation();
    assert.equal(stale.entries.has(QAT_LOCATION_STORAGE_KEY), false, 'a stale default key is still removed');
    assert.equal(stale.entries.get('unrelated.key'), 'keep', 'reset never touches other keys');
    assert.equal(stale.removes, 1);
    assert.equal(calls, 0, 'reset at the defaults publishes nothing');
    assert.equal(qatLocationSnapshot().location, 'menuBar');
    unsubscribe();
  });

  const persisted = memoryStorage({
    [QAT_LOCATION_STORAGE_KEY]: valid('commandManager'),
    'unrelated.key': 'keep',
  });
  withInjected(persisted, () => {
    assert.deepEqual(qatLocationSnapshot(), { location: 'commandManager' }, 'a persisted placement is hydrated');
    let calls = 0;
    const unsubscribe = subscribeQatLocation(() => { calls += 1; });

    setQatLocation('menuBar');
    assert.equal(calls, 1);
    setQatLocation('commandManager');
    assert.equal(calls, 2);
    resetQatLocation();
    assert.deepEqual(qatLocationSnapshot(), { location: 'menuBar' }, 'reset restores the default');
    assert.equal(calls, 3, 'reset from a non-default notifies once');
    assert.equal(persisted.entries.has(QAT_LOCATION_STORAGE_KEY), false);
    assert.equal(persisted.entries.get('unrelated.key'), 'keep');

    resetQatLocation();
    assert.equal(calls, 3, 'a second reset at the default stays silent');
    assert.equal(persisted.entries.has(QAT_LOCATION_STORAGE_KEY), false);
    unsubscribe();
  });
});

test('blocked storage, throwing getter/getItem/setItem/removeItem never throw and keep the session state', () => {
  // Blocked `localStorage` property read (private modes) with no override.
  setQatLocationStorageForTests(null);
  const restore = replaceLocalStorage({
    get() { throw new Error('storage blocked'); },
  });
  try {
    setQatLocationStorageForTests(undefined);
    assert.deepEqual(qatLocationSnapshot(), { location: 'menuBar' });
    assert.doesNotThrow(() => setQatLocation('commandManager'));
    assert.equal(qatLocationSnapshot().location, 'commandManager', 'the in-memory change still applies');
    assert.doesNotThrow(() => resetQatLocation());
    assert.deepEqual(qatLocationSnapshot(), { location: 'menuBar' });
  } finally {
    restore();
    setQatLocationStorageForTests(null);
  }

  // Blocked `getItem`: hydration defaults, real changes still work.
  const blockedGet = {
    getItem() { throw new Error('denied'); },
    setItem() {},
    removeItem() {},
  };
  withInjected(blockedGet, () => {
    assert.deepEqual(qatLocationSnapshot(), { location: 'menuBar' });
    assert.doesNotThrow(() => setQatLocation('commandManager'));
    assert.equal(qatLocationSnapshot().location, 'commandManager');
    assert.doesNotThrow(() => resetQatLocation());
  });

  // Blocked `setItem`: an in-memory change persists nothing but still notifies.
  const blockedSetStorage = memoryStorage();
  blockedSetStorage.setItem = () => {
    blockedSetStorage.writes += 1;
    throw new Error('quota');
  };
  withInjected(blockedSetStorage, () => {
    let calls = 0;
    const unsubscribe = subscribeQatLocation(() => { calls += 1; });
    assert.doesNotThrow(() => setQatLocation('commandManager'));
    assert.equal(qatLocationSnapshot().location, 'commandManager', 'the session keeps the change when persistence fails');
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
    setQatLocation('commandManager');
    let calls = 0;
    const unsubscribe = subscribeQatLocation(() => { calls += 1; });
    assert.doesNotThrow(() => resetQatLocation());
    assert.deepEqual(qatLocationSnapshot(), { location: 'menuBar' });
    assert.equal(calls, 1);
    assert.equal(blockedRemove.removes, 1);
    unsubscribe();
  });

  // Partial failure: setItem throws but a later valid read still restores.
  const partial = memoryStorage();
  partial.setItem = () => { throw new Error('quota'); };
  withInjected(partial, () => {
    setQatLocation('commandManager');
    partial.entries.set(QAT_LOCATION_STORAGE_KEY, valid('menuBar'));
    hydrateQatLocation();
    assert.deepEqual(qatLocationSnapshot(), { location: 'menuBar' });
  });
});

test('every storage access addresses only the single QAT location key', () => {
  const storage = memoryStorage();
  withInjected(storage, () => {
    setQatLocation('commandManager');
    resetQatLocation();
    setQatLocation('menuBar');
    setQatLocation('commandManager');
    hydrateQatLocation();
    resetQatLocation();
    hydrateQatLocation();
  });
  assert.ok(storage.keys.length > 0);
  assert.ok(
    storage.keys.every(key => key === QAT_LOCATION_STORAGE_KEY),
    'all getItem/setItem/removeItem calls use the one key',
  );
});

test('the persisted store stays free of IPC, commands, React, DOM, window and storage events while the mounted sync owns the one listener', async () => {
  const source = stripComments(await readModule(STORE));
  for (const banned of [
    '@tauri-apps', 'sessionStorage', 'indexedDB', 'fetch(', 'XMLHttpRequest', 'invoke(',
    'queueCadCommand', 'runCommand', 'cad_command', "'cad_", 'createPortal', 'React',
    'useState', 'useEffect', 'useSyncExternalStore', 'document', 'window', 'setInterval',
    'setTimeout', 'addEventListener', "'storage'",
  ]) {
    assert.equal(source.includes(banned), false, `the store must not use ${banned}`);
  }
  assert.equal(source.split('localStorage').length - 1, 1, 'only the guarded host getter is referenced');
  assert.equal(source.split('yacr.mechanical.qatLocation').length - 1, 1, 'only one storage key');
  for (const access of ['storage.getItem(', 'storage.setItem(', 'storage.removeItem(']) {
    assert.equal(source.split(access).length - 1, 1, `one ${access.trim()} call site`);
  }
  assert.equal(source.includes('try {'), true, 'storage accesses are wrapped');
  assert.equal(source.includes('QAT_LOCATION_STORAGE_VERSION = 1'), true);

  const sync = stripComments(await readModule(SYNC));
  assert.ok(
    sync.includes("window.addEventListener('storage', onStorage);"),
    'the always-mounted QAT location sync owns the one storage listener',
  );
  assert.ok(
    sync.includes("window.removeEventListener('storage', onStorage)"),
    'the mounted QAT location sync removes its storage listener on unmount',
  );
  assert.equal(sync.includes('yacr.mechanical.qatLocation'), false, 'the sync reuses the store key constant');
  const workspace = await readModule(WORKSPACE);
  assert.equal(
    (workspace.match(/<QatLocationStorageSync\s*\/>/g) ?? []).length,
    1,
    'Workspace mounts the QAT location sync once',
  );

  const files = [
    ['qat-location-store.ts', await readModule(STORE)],
    ['QatLocationStorageSync.tsx', await readModule(SYNC)],
    ['Workspace.tsx', await readModule(WORKSPACE)],
    ['qat-location.test.ts', await readFile(new URL('./qat-location.test.ts', import.meta.url), 'utf8')],
    ['qat-location-persist.test.ts', await readFile(new URL(import.meta.url), 'utf8')],
  ];
  for (const [name, text] of files) {
    const lines = physicalLines(text);
    assert.ok(lines > 0 && lines <= 1000, `${name} has ${lines} lines`);
  }
});
