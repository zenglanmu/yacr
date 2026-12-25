// Mechanical manager width persistence (round 37): the mechanical left
// manager's resized width is remembered in one versioned localStorage entry so
// a restart reopens at the same width (286 by default), bounded by the shipped
// 220..520 range. Pure store tests import the modules directly and inject an
// in-memory storage fake; TSX wiring is checked as source because the Node test
// runner has no JSX loader. No DOM or host is touched.
import test, { afterEach, beforeEach } from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { readModule } from './helpers.ts';
import {
  TRAY_WIDTH_DEFAULT,
  TRAY_WIDTH_MAX,
  TRAY_WIDTH_MIN,
} from '../src/domains/mechanical/tray-resize.ts';
import {
  MANAGER_WIDTH_STORAGE_KEY,
  MANAGER_WIDTH_STORAGE_VERSION,
  managerWidthSnapshot,
  parseManagerWidthStorage,
  reloadManagerWidthForTests,
  resetManagerWidth,
  setManagerWidth,
  setManagerWidthStorageForTests,
  subscribeManagerWidth,
} from '../src/domains/mechanical/manager-width-store.ts';

const STORE = 'domains/mechanical/manager-width-store.ts';
const TRAY = 'domains/ui/DomainTray.tsx';

beforeEach(() => {
  setManagerWidthStorageForTests(null);
  resetManagerWidth();
});

afterEach(() => {
  setManagerWidthStorageForTests(null);
  resetManagerWidth();
  setManagerWidthStorageForTests(undefined);
});

function memoryStorage(initial = {}) {
  const entries = new Map(Object.entries(initial));
  const writes = [];
  const removes = [];
  return {
    entries,
    writes,
    removes,
    getItem(key) {
      return entries.has(key) ? entries.get(key) : null;
    },
    setItem(key, value) {
      writes.push({ key, value });
      entries.set(key, value);
    },
    removeItem(key) {
      removes.push(key);
      entries.delete(key);
    },
  };
}

function stripComments(source) {
  return source
    .replace(/\/\*[\s\S]*?\*\//g, '')
    .replace(/(^|[^:])\/\/[^\n]*/g, '$1');
}

function physicalLines(text) {
  return text.endsWith('\n') ? text.slice(0, -1).split('\n').length : text.split('\n').length;
}

function payload(width) {
  return JSON.stringify({ version: MANAGER_WIDTH_STORAGE_VERSION, width });
}

test('the manager width defaults to 286 and the snapshot stays frozen and stable', () => {
  resetManagerWidth();
  const initial = managerWidthSnapshot();
  assert.equal(TRAY_WIDTH_DEFAULT, 286);
  assert.equal(initial.width, 286);
  assert.equal(Object.isFrozen(initial), true);
  assert.equal(initial, managerWidthSnapshot(), 'the snapshot stays referentially stable');
});

test('hydrate reads a saved width, clamps out-of-range values and never writes back', () => {
  const cases = [
    [220, 220],
    [286, 286],
    [399, 399],
    [520, 520],
    // Finite out-of-range values clamp to the legal bounds.
    [0, 220],
    [100, 220],
    [9999, 520],
    // Fractions round to whole pixels with the same clamp rule.
    [286.4, 286],
    [286.6, 287],
  ];
  for (const [storedWidth, expected] of cases) {
    const storage = memoryStorage({ [MANAGER_WIDTH_STORAGE_KEY]: payload(storedWidth) });
    setManagerWidthStorageForTests(storage);
    const snapshot = managerWidthSnapshot();
    assert.equal(snapshot.width, expected, `stored ${storedWidth} hydrates to ${expected}`);
    assert.equal(Object.isFrozen(snapshot), true);
    assert.equal(storage.writes.length, 0, 'hydration never writes');
    assert.equal(storage.removes.length, 0, 'hydration never removes');
  }

  const empty = memoryStorage();
  setManagerWidthStorageForTests(empty);
  assert.equal(managerWidthSnapshot().width, 286, 'a missing key hydrates to the default');
  assert.equal(empty.writes.length, 0);
});

test('setManagerWidth writes the single versioned key only on a real change', () => {
  const storage = memoryStorage();
  setManagerWidthStorageForTests(storage);
  assert.equal(managerWidthSnapshot().width, 286);
  assert.equal(storage.writes.length, 0);

  let calls = 0;
  const unsubscribe = subscribeManagerWidth(() => { calls += 1; });
  setManagerWidth(400);
  assert.equal(managerWidthSnapshot().width, 400);
  assert.equal(calls, 1);
  assert.equal(storage.writes.length, 1);
  assert.equal(storage.writes[0].key, MANAGER_WIDTH_STORAGE_KEY);
  const first = JSON.parse(storage.writes[0].value);
  assert.deepEqual(Object.keys(first).sort(), ['version', 'width']);
  assert.equal(first.version, 1);
  assert.equal(first.width, 400);
  assert.equal(Object.isFrozen(managerWidthSnapshot()), true);

  setManagerWidth(400);
  assert.equal(calls, 1, 'repeating the width does not notify');
  assert.equal(storage.writes.length, 1, 'repeating the width does not write');
  // 400.4 clamps/rounds to the already-current 400: still no write.
  setManagerWidth(400.4);
  assert.equal(calls, 1);
  assert.equal(storage.writes.length, 1);

  // Pointer/keyboard requests are clamped before persisting.
  setManagerWidth(0);
  assert.equal(managerWidthSnapshot().width, 220);
  assert.equal(calls, 2);
  assert.equal(JSON.parse(storage.writes[1].value).width, 220);
  setManagerWidth(9999);
  assert.equal(managerWidthSnapshot().width, 520);
  assert.equal(calls, 3);
  assert.equal(JSON.parse(storage.writes[2].value).width, 520);
  setManagerWidth(286.6);
  assert.equal(managerWidthSnapshot().width, 287);
  assert.equal(calls, 4);
  assert.equal(JSON.parse(storage.writes[3].value).width, 287);

  // A non-finite request falls back to the default instead of reaching storage.
  setManagerWidth(Number.NaN);
  assert.equal(managerWidthSnapshot().width, 286);
  assert.equal(calls, 5);
  assert.equal(JSON.parse(storage.writes[4].value).width, 286);
  setManagerWidth(Number.POSITIVE_INFINITY);
  assert.equal(calls, 5, 'an infinite request already at the default does not write');
  assert.equal(storage.writes.length, 5);

  assert.deepEqual([...storage.entries.keys()], [MANAGER_WIDTH_STORAGE_KEY], 'only the one key exists');
  assert.equal(storage.removes.length, 0);
  unsubscribe();
});

test('a fresh launch hydrates the stored width after a restart', () => {
  const storage = memoryStorage();
  setManagerWidthStorageForTests(storage);
  setManagerWidth(384);
  assert.equal(storage.writes.length, 1);
  assert.equal(storage.entries.has(MANAGER_WIDTH_STORAGE_KEY), true);

  reloadManagerWidthForTests();
  assert.equal(managerWidthSnapshot().width, 384);
  assert.equal(storage.writes.length, 1, 'reloading never writes');
  assert.equal(storage.removes.length, 0);
});

test('unreadable, wrong-version, non-number or non-finite payloads fall back to 286', () => {
  const unusable = [
    '',
    'not json {',
    'null',
    '[]',
    '400',
    '"400"',
    '{"version":2,"width":400}',
    '{"version":0,"width":400}',
    '{"version":1}',
    '{"version":1,"width":null}',
    '{"version":1,"width":"400"}',
    '{"version":1,"width":true}',
    '{"version":1,"width":{}}',
    '{"version":1,"width":[400]}',
    // JSON.parse yields Infinity for an overflowing literal; non-finite falls back.
    '{"version":1,"width":1e999}',
    // Oversized payload is refused even when its JSON would otherwise be valid.
    `${payload(400)}${' '.repeat(5000)}`,
    'x'.repeat(5000),
  ];
  for (const raw of unusable) {
    const storage = memoryStorage({ [MANAGER_WIDTH_STORAGE_KEY]: raw });
    setManagerWidthStorageForTests(storage);
    assert.equal(
      managerWidthSnapshot().width,
      286,
      `payload ${JSON.stringify(raw.slice(0, 40))} falls back to the default`,
    );
    assert.equal(storage.writes.length, 0);
    assert.equal(storage.removes.length, 0);
  }

  assert.equal(parseManagerWidthStorage(''), null);
  assert.equal(parseManagerWidthStorage('not json {'), null);
  assert.equal(parseManagerWidthStorage(JSON.stringify({ version: 2, width: 400 })), null);
  assert.equal(parseManagerWidthStorage(JSON.stringify({ version: 1, width: '400' })), null);
  assert.equal(parseManagerWidthStorage('{"version":1,"width":1e999}'), null);
  assert.equal(parseManagerWidthStorage(JSON.stringify({ version: 1, width: 400 })), 400);
  assert.equal(parseManagerWidthStorage(JSON.stringify({ version: 1, width: 0 })), TRAY_WIDTH_MIN);
  assert.equal(parseManagerWidthStorage(JSON.stringify({ version: 1, width: 9999 })), TRAY_WIDTH_MAX);
  assert.equal(parseManagerWidthStorage(JSON.stringify({ version: 1, width: 286.6 })), 287);
  assert.equal(parseManagerWidthStorage(JSON.stringify({ version: 1, width: null })), null);
});

test('a blocked or throwing storage never breaks the manager width store', () => {
  const throwing = {
    getItem() { throw new Error('private mode'); },
    setItem() { throw new Error('quota'); },
    removeItem() { throw new Error('refused'); },
  };
  setManagerWidthStorageForTests(throwing);
  assert.equal(managerWidthSnapshot().width, 286, 'a throwing getItem hydrates to the default');
  let calls = 0;
  const unsubscribe = subscribeManagerWidth(() => { calls += 1; });
  assert.doesNotThrow(() => setManagerWidth(400));
  assert.equal(managerWidthSnapshot().width, 400, 'state still changes in memory');
  assert.equal(calls, 1);
  assert.doesNotThrow(() => resetManagerWidth());
  assert.equal(managerWidthSnapshot().width, 286);
  assert.equal(calls, 2);
  unsubscribe();

  setManagerWidthStorageForTests(null);
  assert.doesNotThrow(() => setManagerWidth(340));
  assert.equal(managerWidthSnapshot().width, 340, 'no storage still works in memory');
  resetManagerWidth();
  assert.equal(managerWidthSnapshot().width, 286);

  const original = Object.getOwnPropertyDescriptor(globalThis, 'localStorage');
  try {
    Object.defineProperty(globalThis, 'localStorage', {
      configurable: true,
      get() { throw new Error('blocked'); },
    });
    setManagerWidthStorageForTests(undefined);
    assert.equal(
      managerWidthSnapshot().width,
      286,
      'a throwing localStorage getter hydrates to the default',
    );
    assert.doesNotThrow(() => setManagerWidth(420));
    assert.equal(managerWidthSnapshot().width, 420);
  } finally {
    if (original === undefined) delete globalThis.localStorage;
    else Object.defineProperty(globalThis, 'localStorage', original);
    setManagerWidthStorageForTests(null);
  }
});

test('reset removes the stored key and returns to 286', () => {
  const storage = memoryStorage({ [MANAGER_WIDTH_STORAGE_KEY]: payload(400) });
  setManagerWidthStorageForTests(storage);
  assert.equal(managerWidthSnapshot().width, 400);
  let calls = 0;
  const unsubscribe = subscribeManagerWidth(() => { calls += 1; });
  resetManagerWidth();
  assert.equal(calls, 1, 'reset publishes the change');
  assert.equal(managerWidthSnapshot().width, 286);
  assert.equal(Object.isFrozen(managerWidthSnapshot()), true);
  assert.equal(storage.entries.has(MANAGER_WIDTH_STORAGE_KEY), false, 'reset removes the key');
  assert.deepEqual(storage.removes, [MANAGER_WIDTH_STORAGE_KEY]);
  assert.equal(storage.writes.length, 0, 'reset never writes the default back');

  resetManagerWidth();
  assert.equal(calls, 1, 'reset at the default publishes nothing');
  assert.deepEqual(
    storage.removes,
    [MANAGER_WIDTH_STORAGE_KEY, MANAGER_WIDTH_STORAGE_KEY],
    'reset clears the key even when already at the default',
  );
  reloadManagerWidthForTests();
  assert.equal(managerWidthSnapshot().width, 286, 'a restart after reset stays at the default');
  unsubscribe();

  // A stale/malformed entry is cleared too, without notifying.
  const stale = memoryStorage({ [MANAGER_WIDTH_STORAGE_KEY]: '{"version":0,"width":400}' });
  setManagerWidthStorageForTests(stale);
  assert.equal(managerWidthSnapshot().width, 286);
  let staleCalls = 0;
  const stop = subscribeManagerWidth(() => { staleCalls += 1; });
  resetManagerWidth();
  assert.equal(staleCalls, 0, 'nothing changed in memory, so no listener is notified');
  assert.equal(stale.entries.has(MANAGER_WIDTH_STORAGE_KEY), false, 'a stale entry is still cleared');
  stop();

  // A valid stored default is cleared by reset without a redundant publish.
  const atDefault = memoryStorage({ [MANAGER_WIDTH_STORAGE_KEY]: payload(286) });
  setManagerWidthStorageForTests(atDefault);
  assert.equal(managerWidthSnapshot().width, 286);
  let defaultCalls = 0;
  const done = subscribeManagerWidth(() => { defaultCalls += 1; });
  resetManagerWidth();
  assert.equal(defaultCalls, 0);
  assert.equal(atDefault.entries.has(MANAGER_WIDTH_STORAGE_KEY), false);
  done();
});

test('the width store owns exactly one localStorage key and no IPC, command or React path', async () => {
  const store = stripComments(await readModule(STORE));
  for (const banned of [
    'invoke(',
    '@tauri-apps',
    'sessionStorage',
    'indexedDB',
    'fetch(',
    "'cad_command'",
    '"cad_command"',
    "from 'react'",
    'document.',
    'window.',
    '.css',
    'useSyncExternalStore',
  ]) {
    assert.equal(store.includes(banned), false, `the store must not add ${banned}`);
  }
  const imports = [...store.matchAll(/^import .*$/gm)].map(match => match[0]);
  assert.deepEqual(
    imports,
    ["import { TRAY_WIDTH_DEFAULT, clampTrayWidth } from './tray-resize.ts';"],
    'the only import is the pure width arithmetic',
  );
  assert.equal(MANAGER_WIDTH_STORAGE_KEY, 'yacr.mechanical.managerWidth');
  assert.equal(MANAGER_WIDTH_STORAGE_VERSION, 1);
  assert.equal(
    (store.match(/\.localStorage/g) ?? []).length,
    1,
    'the only host surface is one localStorage lookup',
  );
  assert.doesNotMatch(
    store,
    /\blocalStorage\.(getItem|setItem|removeItem)\(/,
    'the store goes through the resolved handle',
  );
  const keyLiterals = [...store.matchAll(/'(yacr\.[^']+)'/g)].map(match => match[1]);
  assert.deepEqual(keyLiterals, [MANAGER_WIDTH_STORAGE_KEY], 'the store names one yacr.* key');
  assert.ok(store.includes('storage.getItem(MANAGER_WIDTH_STORAGE_KEY)'), 'reads go through the single key');
  assert.ok(store.includes('storage.setItem(MANAGER_WIDTH_STORAGE_KEY'), 'writes go through the single key');
  assert.ok(store.includes('storage.removeItem(MANAGER_WIDTH_STORAGE_KEY)'), 'reset clears the same key');
  for (const bannedStorageCall of ['storage.clear(', 'storage.key(', 'Storage.key']) {
    assert.equal(store.includes(bannedStorageCall), false, `the store must not call ${bannedStorageCall}`);
  }
  assert.doesNotMatch(store, /[\u4e00-\u9fff]/, 'the store carries no hard-coded Chinese copy');
  assert.match(store, /export interface ManagerWidthSnapshot \{/);
  assert.ok(store.includes('readonly width: number;'), 'the snapshot carries the width');
  for (const exported of [
    'managerWidthSnapshot',
    'subscribeManagerWidth',
    'setManagerWidth',
    'resetManagerWidth',
    'parseManagerWidthStorage',
  ]) {
    assert.match(store, new RegExp(`export function ${exported}\\(`), `${exported} stays exported`);
  }
  assert.match(
    store,
    /if \(next === snapshot\.width\) return;/,
    'repeated widths are no-ops',
  );
  const setBody = store.slice(
    store.indexOf('export function setManagerWidth('),
    store.indexOf('export function resetManagerWidth('),
  );
  assert.ok(setBody.length > 0, 'the setter body is present');
  assert.match(
    setBody,
    /snapshot = Object\.freeze\(\{ width: next \}\);\s*persistWidth\(next\);\s*for \(const listener of \[\.\.\.LISTENERS\]\) listener\(\);/,
    'a real change publishes, persists and then notifies',
  );
  assert.equal(
    (setBody.match(/\bpersistWidth\(/g) ?? []).length,
    1,
    'the setter has exactly one persist call after the no-op guard',
  );
  const persistHelper = store.slice(
    store.indexOf('function persistWidth('),
    store.indexOf('function clearPersisted('),
  );
  assert.ok(persistHelper.length > 0, 'the persist helper is present');
  assert.match(
    persistHelper,
    /storage\.setItem\(MANAGER_WIDTH_STORAGE_KEY, serializeWidth\(width\)\);/,
    'the persist helper writes the single versioned key',
  );
  const serializeHelper = store.slice(
    store.indexOf('function serializeWidth('),
    store.indexOf('function persistWidth('),
  );
  assert.match(
    serializeHelper,
    /JSON\.stringify\(\{ version: MANAGER_WIDTH_STORAGE_VERSION, width \}\);/,
    'the payload is exactly version + width',
  );
});

test('the tray reads the width store and never touches storage or adds keys', async () => {
  const tray = await readModule(TRAY);
  assert.match(
    tray,
    /import\s*\{\s*managerWidthSnapshot,\s*setManagerWidth,\s*subscribeManagerWidth,\s*\}\s*from '\.\.\/mechanical\/manager-width-store\.ts';/,
    'the tray imports the same snapshot/setter/subscription contract',
  );
  const trayCode = stripComments(tray);
  assert.doesNotMatch(
    trayCode,
    /localStorage|sessionStorage|indexedDB|yacr\.mechanical\.managerWidth/,
    'the tray chrome never touches storage or the width key directly',
  );
  assert.match(
    tray,
    /const trayWidth = useSyncExternalStore\(\s*subscribeManagerWidth,\s*\(\) => managerWidthSnapshot\(\)\.width,\s*\(\) => managerWidthSnapshot\(\)\.width,\s*\);/,
    'the tray width comes from the hydrated store snapshot',
  );
  assert.ok(tray.includes('setManagerWidth(resizeTrayWidth('), 'pointer moves persist through the store');
  assert.ok(tray.includes('setManagerWidth(stepTrayWidth(trayWidth, -TRAY_WIDTH_STEP))'), 'ArrowLeft persists');
  assert.ok(tray.includes('setManagerWidth(stepTrayWidth(trayWidth, TRAY_WIDTH_STEP))'), 'ArrowRight persists');
  assert.ok(tray.includes('setManagerWidth(clampTrayWidth(TRAY_WIDTH_MIN))'), 'Home persists');
  assert.ok(tray.includes('setManagerWidth(clampTrayWidth(TRAY_WIDTH_MAX))'), 'End persists');
});

test('the width store adds no i18n key, stylesheet or host command', async () => {
  const store = stripComments(await readModule(STORE));
  assert.equal(store.includes('.css'), false, 'no stylesheet is imported');
  assert.doesNotMatch(store, /\bt\('/, 'no i18n lookup is referenced');
  assert.doesNotMatch(store, /[\u3400-\u9fff\uf900-\ufaff]/, 'no hard-coded copy is added');
});

test('the touched width files stay under the code-file ceiling', async () => {
  const files = [
    ['manager-width-store.ts', await readModule(STORE)],
    ['DomainTray.tsx', await readModule(TRAY)],
    ['this suite', await readFile(new URL(import.meta.url), 'utf8')],
  ];
  for (const [label, text] of files) {
    const lines = physicalLines(text);
    assert.ok(lines > 0 && lines <= 1000, `${label} has ${lines} lines`);
  }
});
