// CommandManager float/dock: cross-restart persistence of the stored
// preference (floating, locked, position) under one versioned localStorage key
// `yacr.mechanical.ribbonFloat`. The store is pure and imported directly; the
// component/stylesheet contracts live in commandmanager-float.test.ts. No CAD
// command, IPC or DOM state is involved.
import test, { afterEach, beforeEach } from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { readModule } from './helpers.ts';
import {
  RIBBON_FLOAT_STORAGE_KEY,
  RIBBON_FLOAT_STORAGE_VERSION,
  hydrateRibbonFloat,
  parseRibbonFloatStorage,
  reloadRibbonFloatForTests,
  resetRibbonFloat,
  ribbonFloatSnapshot,
  setRibbonFloat,
  setRibbonFloatLock,
  setRibbonFloatPosition,
  setRibbonFloatStorageForTests,
  subscribeRibbonFloat,
  toggleRibbonFloat,
} from '../src/domains/ui/ribbon-float-store.ts';

const STORE = 'domains/ui/ribbon-float-store.ts';
const DEFAULT = { floating: false, locked: false, position: { x: 24, y: 120 } };

beforeEach(() => setRibbonFloatStorageForTests(null));
afterEach(() => setRibbonFloatStorageForTests(undefined));

function payload(value) {
  return JSON.stringify(value);
}

function stored(value) {
  return payload({ version: RIBBON_FLOAT_STORAGE_VERSION, ...value });
}

function memoryStorage(initial = {}) {
  const entries = new Map(Object.entries(initial));
  const storage = {
    entries,
    writes: 0,
    removes: 0,
    gets: 0,
    getItem: key => {
      storage.gets += 1;
      return entries.has(key) ? entries.get(key) : null;
    },
    setItem: (key, value) => {
      storage.writes += 1;
      entries.set(key, String(value));
    },
    removeItem: key => {
      storage.removes += 1;
      entries.delete(key);
    },
  };
  return storage;
}

function replaceLocalStorage(descriptor) {
  const previous = Object.getOwnPropertyDescriptor(globalThis, 'localStorage');
  Object.defineProperty(globalThis, 'localStorage', { configurable: true, ...descriptor });
  return () => {
    if (previous === undefined) delete globalThis.localStorage;
    else Object.defineProperty(globalThis, 'localStorage', previous);
  };
}

function withLocalStorage(descriptor, body) {
  const restore = replaceLocalStorage(descriptor);
  try {
    return body();
  } finally {
    restore();
  }
}

function injected(raw) {
  const storage = memoryStorage(raw === null ? {} : { [RIBBON_FLOAT_STORAGE_KEY]: raw });
  setRibbonFloatStorageForTests(storage);
  return storage;
}

function stripComments(source) {
  return source
    .replace(/\/\*[\s\S]*?\*\//g, '')
    .replace(/(^|[^:])\/\/[^\n]*/g, '$1');
}

function physicalLines(text) {
  return text.endsWith('\n') ? text.slice(0, -1).split('\n').length : text.split('\n').length;
}

test('the single versioned key is exported with the v1 parser accepting only the declared shape', () => {
  assert.equal(RIBBON_FLOAT_STORAGE_KEY, 'yacr.mechanical.ribbonFloat');
  assert.equal(RIBBON_FLOAT_STORAGE_VERSION, 1);

  const parsed = parseRibbonFloatStorage(stored({
    floating: true,
    locked: true,
    position: { x: 120, y: 80 },
  }));
  assert.deepEqual(parsed, { floating: true, locked: true, position: { x: 120, y: 80 } });
  assert.equal(Object.isFrozen(parsed), true);
  assert.equal(Object.isFrozen(parsed.position), true);

  const docked = parseRibbonFloatStorage(stored({
    floating: false,
    locked: false,
    position: { x: 0, y: 0 },
  }));
  assert.deepEqual(docked, { floating: false, locked: false, position: { x: 0, y: 0 } });

  const extra = parseRibbonFloatStorage(stored({
    floating: true,
    locked: false,
    position: { x: -5, y: 9999 },
    width: 720,
    height: 400,
    floatingRect: { x: 1 },
  }));
  assert.deepEqual(
    extra,
    { floating: true, locked: false, position: { x: -5, y: 9999 } },
    'unknown fields are ignored and finite coordinates are never clamped',
  );
});

test('absent, malformed, wrong-version, wrong-type and missing-field payloads fall back to the default without writing', () => {
  const bad = [
    null,
    '',
    '{',
    'null',
    '[]',
    'true',
    '"false"',
    '123',
    '{}',
    payload({ version: 1 }),
    payload({ version: 1, floating: true }),
    payload({ version: 1, floating: true, locked: false }),
    payload({ version: 1, floating: true, locked: false, position: { x: 1 } }),
    payload({ version: 1, floating: true, locked: false, position: { y: 2 } }),
    payload({ version: 1, floating: true, locked: false, position: null }),
    payload({ version: 1, floating: true, locked: false, position: [] }),
    payload({ version: 1, floating: true, locked: false, position: '1,2' }),
    payload({ version: 1, floating: 'true', locked: false, position: { x: 1, y: 2 } }),
    payload({ version: 1, floating: 1, locked: false, position: { x: 1, y: 2 } }),
    payload({ version: 1, floating: true, locked: 'false', position: { x: 1, y: 2 } }),
    payload({ version: 1, floating: true, locked: 0, position: { x: 1, y: 2 } }),
    payload({ version: 1, floating: true, locked: false, position: { x: '1', y: 2 } }),
    payload({ version: 1, floating: true, locked: false, position: { x: 1, y: null } }),
    '{"version":1,"floating":true,"locked":false,"position":{"x":1e999,"y":2}}',
    '{"version":1,"floating":true,"locked":false,"position":{"x":1,"y":-1e999}}',
    payload({ version: 0, floating: true, locked: false, position: { x: 1, y: 2 } }),
    payload({ version: 2, floating: true, locked: false, position: { x: 1, y: 2 } }),
    payload({ version: '1', floating: true, locked: false, position: { x: 1, y: 2 } }),
    payload({ floating: true, locked: false, position: { x: 1, y: 2 } }),
    payload({ version: 1, floating: true, locked: false, x: 1, y: 2 }),
  ];
  for (const raw of bad) {
    const storage = injected(raw);
    assert.deepEqual(
      parseRibbonFloatStorage(raw),
      null,
      `parser rejects: ${String(raw)}`,
    );
    assert.deepEqual(
      ribbonFloatSnapshot(),
      DEFAULT,
      `hydrate falls back to default: ${String(raw)}`,
    );
    assert.equal(Object.isFrozen(ribbonFloatSnapshot()), true);
    assert.equal(Object.isFrozen(ribbonFloatSnapshot().position), true);
    assert.equal(storage.writes, 0, 'hydration never writes');
    assert.equal(storage.removes, 0, 'hydration never removes');
  }
  assert.equal(parseRibbonFloatStorage('x'.repeat(4097)), null, 'oversized payloads are refused');
});

test('hydration restores a valid snapshot without clamping or writing and only notifies on a real change', () => {
  const storage = memoryStorage({
    [RIBBON_FLOAT_STORAGE_KEY]: stored({
      floating: true,
      locked: true,
      position: { x: -5, y: 9999 },
    }),
    'unrelated.key': 'keep',
  });
  setRibbonFloatStorageForTests(storage);
  assert.deepEqual(ribbonFloatSnapshot(), {
    floating: true,
    locked: true,
    position: { x: -5, y: 9999 },
  });
  assert.equal(Object.isFrozen(ribbonFloatSnapshot()), true);
  assert.equal(Object.isFrozen(ribbonFloatSnapshot().position), true);
  assert.equal(storage.gets, 1, 'hydration reads the one key once');
  assert.equal(storage.writes, 0, 'hydration writes nothing');
  assert.equal(storage.removes, 0, 'hydration removes nothing');
  assert.equal(storage.entries.size, 2, 'no other key is touched');

  let calls = 0;
  const unsubscribe = subscribeRibbonFloat(() => { calls += 1; });
  hydrateRibbonFloat();
  assert.equal(calls, 0, 'hydrating the same state publishes nothing');
  assert.equal(storage.writes, 0);
  unsubscribe();

  const second = memoryStorage();
  setRibbonFloatStorageForTests(second);
  let changes = 0;
  const stop = subscribeRibbonFloat(() => { changes += 1; });
  setRibbonFloat(true);
  assert.equal(changes, 1);
  second.entries.set(
    RIBBON_FLOAT_STORAGE_KEY,
    stored({ floating: false, locked: true, position: { x: 5, y: 6 } }),
  );
  hydrateRibbonFloat();
  assert.equal(changes, 2, 'hydrating a different persisted state publishes once');
  assert.equal(second.writes, 1, 'hydration itself writes nothing');
  assert.deepEqual(ribbonFloatSnapshot(), {
    floating: false,
    locked: true,
    position: { x: 5, y: 6 },
  });
  stop();
});

test('a real change writes exactly the one versioned key in the v1 field order and repeated or locked writes are no-ops', () => {
  const storage = memoryStorage();
  setRibbonFloatStorageForTests(storage);

  toggleRibbonFloat();
  assert.equal(storage.writes, 1);
  assert.equal(storage.entries.size, 1, 'only the single float key is written');
  const raw = storage.entries.get(RIBBON_FLOAT_STORAGE_KEY);
  assert.deepEqual(JSON.parse(raw), {
    version: 1,
    floating: true,
    locked: false,
    position: { x: 24, y: 120 },
  });
  assert.deepEqual(Object.keys(JSON.parse(raw)), ['version', 'floating', 'locked', 'position']);
  assert.deepEqual(Object.keys(JSON.parse(raw).position), ['x', 'y']);

  setRibbonFloat(true);
  assert.equal(storage.writes, 1, 'a repeated float flag writes nothing');

  setRibbonFloatLock(true);
  assert.equal(storage.writes, 2);
  assert.equal(JSON.parse(storage.entries.get(RIBBON_FLOAT_STORAGE_KEY)).locked, true);
  setRibbonFloatLock(true);
  assert.equal(storage.writes, 2, 'a repeated lock flag writes nothing');

  toggleRibbonFloat();
  setRibbonFloat(false);
  setRibbonFloatPosition(10, 10);
  assert.equal(storage.writes, 2, 'locked toggle/set/position write nothing');
  assert.deepEqual(ribbonFloatSnapshot(), {
    floating: true,
    locked: true,
    position: { x: 24, y: 120 },
  });

  setRibbonFloatLock(false);
  assert.equal(storage.writes, 3, 'unlocking is the one change allowed while locked');
  assert.equal(JSON.parse(storage.entries.get(RIBBON_FLOAT_STORAGE_KEY)).locked, false);

  setRibbonFloat(false);
  assert.equal(storage.writes, 4);
  assert.equal(JSON.parse(storage.entries.get(RIBBON_FLOAT_STORAGE_KEY)).floating, false);

  setRibbonFloatPosition(120.4, 80.6);
  assert.equal(storage.writes, 5);
  assert.deepEqual(JSON.parse(storage.entries.get(RIBBON_FLOAT_STORAGE_KEY)).position, {
    x: 120.4,
    y: 80.6,
  });
  setRibbonFloatPosition(120.4, 80.6);
  assert.equal(storage.writes, 5, 'a repeated position writes nothing');
  for (const [x, y] of [
    [Number.NaN, 10],
    [10, Number.NaN],
    [Number.POSITIVE_INFINITY, 10],
    [10, Number.NEGATIVE_INFINITY],
  ]) {
    setRibbonFloatPosition(x, y);
  }
  assert.equal(storage.writes, 5, 'non-finite coordinates write nothing');

  setRibbonFloatPosition(-5, 9999);
  assert.equal(storage.writes, 6, 'the store persists raw finite coordinates without clamping');
  assert.deepEqual(JSON.parse(storage.entries.get(RIBBON_FLOAT_STORAGE_KEY)).position, {
    x: -5,
    y: 9999,
  });
  assert.equal(storage.removes, 0);
});

test('reset removes only the float key, restores the default without writing and cleans a stale entry at the default', () => {
  const storage = memoryStorage({ 'unrelated.key': 'keep' });
  setRibbonFloatStorageForTests(storage);
  toggleRibbonFloat();
  setRibbonFloatPosition(220, 140);
  setRibbonFloatLock(true);
  const writes = storage.writes;
  assert.ok(writes >= 3);

  let calls = 0;
  const unsubscribe = subscribeRibbonFloat(() => { calls += 1; });
  resetRibbonFloat();
  assert.equal(calls, 1, 'reset publishes once from a non-default state');
  assert.deepEqual(ribbonFloatSnapshot(), DEFAULT);
  assert.equal(storage.removes, 1, 'reset removes the one key');
  assert.equal(storage.writes, writes, 'reset writes no default payload');
  assert.equal(storage.entries.has(RIBBON_FLOAT_STORAGE_KEY), false);
  assert.equal(storage.entries.get('unrelated.key'), 'keep', 'reset never touches other keys');
  unsubscribe();

  storage.entries.set(RIBBON_FLOAT_STORAGE_KEY, 'stale');
  resetRibbonFloat();
  assert.equal(storage.removes, 2, 'resetting the default still clears a stale entry');
  assert.equal(storage.writes, writes, 'the default is never written back');
  assert.equal(storage.entries.has(RIBBON_FLOAT_STORAGE_KEY), false);

  let again = 0;
  const stop = subscribeRibbonFloat(() => { again += 1; });
  resetRibbonFloat();
  assert.equal(again, 0, 'resetting the default publishes nothing');
  assert.equal(storage.removes, 3, 'each reset attempts to clear the one key');
  assert.equal(storage.entries.get('unrelated.key'), 'keep');
  stop();
});

test('a restart hydrates the persisted floating, locked and position preference and keeps it across dock/float', () => {
  const first = memoryStorage();
  setRibbonFloatStorageForTests(first);
  toggleRibbonFloat();
  setRibbonFloatPosition(220, 140);
  setRibbonFloatLock(true);
  const persisted = first.entries.get(RIBBON_FLOAT_STORAGE_KEY);
  assert.ok(persisted);

  setRibbonFloatStorageForTests(null);
  assert.deepEqual(ribbonFloatSnapshot(), DEFAULT, 'the in-memory store is back to default');

  const second = memoryStorage({ [RIBBON_FLOAT_STORAGE_KEY]: persisted });
  setRibbonFloatStorageForTests(second);
  assert.deepEqual(ribbonFloatSnapshot(), {
    floating: true,
    locked: true,
    position: { x: 220, y: 140 },
  });
  assert.equal(second.writes, 0, 'restoring the preference writes nothing');
  assert.equal(second.removes, 0);

  reloadRibbonFloatForTests();
  assert.deepEqual(ribbonFloatSnapshot(), {
    floating: true,
    locked: true,
    position: { x: 220, y: 140 },
  });

  setRibbonFloatLock(false);
  setRibbonFloat(false);
  assert.deepEqual(
    JSON.parse(second.entries.get(RIBBON_FLOAT_STORAGE_KEY)),
    { version: 1, floating: false, locked: false, position: { x: 220, y: 140 } },
    'docking keeps the persisted position for the next float',
  );
  toggleRibbonFloat();
  assert.equal(JSON.parse(second.entries.get(RIBBON_FLOAT_STORAGE_KEY)).floating, true);
  assert.deepEqual(JSON.parse(second.entries.get(RIBBON_FLOAT_STORAGE_KEY)).position, {
    x: 220,
    y: 140,
  });
});

test('absent, throwing or getter-throwing host storage falls back safely and keeps in-memory behaviour', () => {
  setRibbonFloatStorageForTests(undefined);
  withLocalStorage({ writable: true, value: undefined }, () => {
    assert.doesNotThrow(() => hydrateRibbonFloat());
    assert.deepEqual(ribbonFloatSnapshot(), DEFAULT);
    assert.doesNotThrow(() => toggleRibbonFloat());
    assert.equal(ribbonFloatSnapshot().floating, true, 'in-memory state still changes');
    assert.doesNotThrow(() => setRibbonFloatPosition(40, 50));
    assert.deepEqual(ribbonFloatSnapshot().position, { x: 40, y: 50 });
    assert.doesNotThrow(() => resetRibbonFloat());
    assert.deepEqual(ribbonFloatSnapshot(), DEFAULT);
  });

  setRibbonFloatStorageForTests(undefined);
  withLocalStorage({ get() { throw new Error('SecurityError'); } }, () => {
    assert.doesNotThrow(() => hydrateRibbonFloat());
    assert.deepEqual(ribbonFloatSnapshot(), DEFAULT);
    assert.doesNotThrow(() => setRibbonFloat(true));
    assert.equal(ribbonFloatSnapshot().floating, true);
    assert.doesNotThrow(() => setRibbonFloatLock(true));
    assert.equal(ribbonFloatSnapshot().locked, true);
    assert.doesNotThrow(() => setRibbonFloatPosition(7, 8));
    assert.deepEqual(
      ribbonFloatSnapshot().position,
      { x: 24, y: 120 },
      'a locked band ignores position writes even when storage throws',
    );
    assert.doesNotThrow(() => setRibbonFloatLock(false));
    assert.equal(ribbonFloatSnapshot().locked, false);
    assert.doesNotThrow(() => setRibbonFloatPosition(7, 8));
    assert.deepEqual(ribbonFloatSnapshot().position, { x: 7, y: 8 });
    assert.doesNotThrow(() => resetRibbonFloat());
    assert.deepEqual(ribbonFloatSnapshot(), DEFAULT);
  });

  for (const throwing of [
    {
      getItem() { throw new Error('denied'); },
      setItem() { throw new Error('denied'); },
      removeItem() { throw new Error('denied'); },
    },
    {
      getItem() { throw new Error('denied'); },
      setItem() {},
      removeItem() {},
    },
  ]) {
    setRibbonFloatStorageForTests(throwing);
    assert.doesNotThrow(() => hydrateRibbonFloat());
    assert.deepEqual(ribbonFloatSnapshot(), DEFAULT);
    assert.doesNotThrow(() => toggleRibbonFloat());
    assert.equal(ribbonFloatSnapshot().floating, true, 'the in-memory session still changes');
    assert.doesNotThrow(() => setRibbonFloatPosition(40, 50));
    assert.deepEqual(ribbonFloatSnapshot().position, { x: 40, y: 50 });
    assert.doesNotThrow(() => resetRibbonFloat());
    assert.deepEqual(ribbonFloatSnapshot(), DEFAULT);
  }
});

test('partial storage failures keep the in-memory session while successful halves still persist', () => {
  const readFails = {
    writes: 0,
    getItem() { throw new Error('denied'); },
    setItem() { this.writes += 1; },
    removeItem() {},
  };
  setRibbonFloatStorageForTests(readFails);
  assert.deepEqual(ribbonFloatSnapshot(), DEFAULT, 'a failed read hydrates the default');
  toggleRibbonFloat();
  assert.equal(ribbonFloatSnapshot().floating, true);
  assert.equal(readFails.writes, 1, 'a successful write still happens after a failed read');

  const writeFails = memoryStorage({
    [RIBBON_FLOAT_STORAGE_KEY]: stored({
      floating: true,
      locked: false,
      position: { x: 11, y: 22 },
    }),
  });
  writeFails.setItem = () => { throw new Error('QuotaExceededError'); };
  setRibbonFloatStorageForTests(writeFails);
  assert.deepEqual(ribbonFloatSnapshot(), {
    floating: true,
    locked: false,
    position: { x: 11, y: 22 },
  }, 'a working read still hydrates');
  assert.doesNotThrow(() => setRibbonFloatPosition(33, 44));
  assert.deepEqual(ribbonFloatSnapshot().position, { x: 33, y: 44 }, 'the in-memory change survives');
  assert.deepEqual(
    JSON.parse(writeFails.entries.get(RIBBON_FLOAT_STORAGE_KEY)).position,
    { x: 11, y: 22 },
    'a refused write leaves the old stored preference',
  );
  assert.doesNotThrow(() => resetRibbonFloat());
  assert.equal(writeFails.entries.has(RIBBON_FLOAT_STORAGE_KEY), false, 'reset can still clear');

  const removeFails = memoryStorage({
    [RIBBON_FLOAT_STORAGE_KEY]: stored({
      floating: true,
      locked: false,
      position: { x: 1, y: 2 },
    }),
  });
  removeFails.removeItem = () => { throw new Error('denied'); };
  setRibbonFloatStorageForTests(removeFails);
  assert.doesNotThrow(() => resetRibbonFloat());
  assert.deepEqual(ribbonFloatSnapshot(), DEFAULT, 'a refused remove still resets the session');
});

test('the store references exactly the one storage key and has no IPC, command, React, DOM or window', async () => {
  const source = stripComments(await readModule(STORE));
  for (const token of [
    'invoke(',
    'queueCadCommand',
    'sessionStorage',
    'indexedDB',
    'cad_',
    'cad_command',
    'fetch(',
    'XMLHttpRequest',
    '@tauri-apps',
    "from 'react'",
    "from 'react-dom'",
    'document.',
    'window',
    'getBoundingClientRect',
    'addEventListener',
  ]) {
    assert.equal(source.includes(token), false, `the store must not use ${token}`);
  }
  assert.deepEqual(
    source.match(/['"]yacr\.[^'"]*['"]/g) ?? [],
    ["'yacr.mechanical.ribbonFloat'"],
    'the store references exactly its one storage key',
  );
  assert.ok(source.includes('localStorage'), 'the store hydrates its preference from localStorage');
  assert.ok(source.includes('Object.freeze'), 'published snapshots are frozen');
  for (const name of [
    'hydrateRibbonFloat',
    'ribbonFloatSnapshot',
    'subscribeRibbonFloat',
    'toggleRibbonFloat',
    'setRibbonFloat',
    'setRibbonFloatLock',
    'setRibbonFloatPosition',
    'resetRibbonFloat',
    'setRibbonFloatStorageForTests',
    'reloadRibbonFloatForTests',
  ]) {
    assert.ok(source.includes(`export function ${name}`), `the store exports ${name}`);
  }
  assert.equal(source.includes('export const RIBBON_FLOAT_STORAGE_KEY'), true);
  assert.equal(source.includes('export const RIBBON_FLOAT_STORAGE_VERSION'), true);
  assert.doesNotMatch(source, /[\u3400-\u4dbf\u4e00-\u9fff]/, 'the store carries no raw copy');
});

test('the store, its suite and the float suite stay within the file-size gate', async () => {
  const files = [
    ['ribbon-float-store.ts', await readModule(STORE)],
    ['this suite', await readFile(new URL(import.meta.url), 'utf8')],
    ['commandmanager-float.test.ts', await readFile(new URL('./commandmanager-float.test.ts', import.meta.url), 'utf8')],
  ];
  for (const [label, text] of files) {
    const lines = physicalLines(text);
    assert.ok(lines > 0 && lines <= 1000, `${label} has ${lines} lines`);
  }
});
