// CommandManager float/dock: multi-window sync of the stored preference.
//
// The store is imported directly to verify that re-hydrating after another
// window writes (or clears) the one versioned key publishes only a real change,
// leaves unrelated keys alone and never writes back. The React band wiring is a
// source-level contract because the Node test runner has no JSX loader. No CAD
// command, IPC, second storage key or poll is added.
import test, { afterEach, beforeEach } from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { readCatalog, readModule } from './helpers.ts';
import {
  RIBBON_FLOAT_STORAGE_KEY,
  RIBBON_FLOAT_STORAGE_VERSION,
  hydrateRibbonFloat,
  ribbonFloatSnapshot,
  setRibbonFloatStorageForTests,
  subscribeRibbonFloat,
} from '../src/domains/ui/ribbon-float-store.ts';

const BAND = 'domains/ui/DomainRibbonBand.tsx';
const STORE = 'domains/ui/ribbon-float-store.ts';
const CSS = 'domains/ui/commandmanager-float.css';
const DEFAULT = { floating: false, locked: false, position: { x: 24, y: 120 } };

beforeEach(() => setRibbonFloatStorageForTests(null));
afterEach(() => setRibbonFloatStorageForTests(undefined));

function stored(value) {
  return JSON.stringify({ version: RIBBON_FLOAT_STORAGE_VERSION, ...value });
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

function between(source, start, end) {
  const from = source.indexOf(start);
  assert.ok(from >= 0, `missing ${start}`);
  const to = source.indexOf(end, from);
  assert.ok(to > from, `missing ${end} after ${start}`);
  return source.slice(from, to);
}

function physicalLines(text) {
  return text.endsWith('\n') ? text.slice(0, -1).split('\n').length : text.split('\n').length;
}

test('re-hydrating after another window writes the float key publishes only the real change and never writes back', () => {
  const storage = memoryStorage({ 'unrelated.key': 'keep' });
  setRibbonFloatStorageForTests(storage);
  let calls = 0;
  const stop = subscribeRibbonFloat(() => { calls += 1; });
  assert.equal(storage.gets, 1, 'initial hydration reads the one key once');

  const next = stored({ floating: true, locked: true, position: { x: 140, y: 260 } });
  storage.entries.set(RIBBON_FLOAT_STORAGE_KEY, next);
  hydrateRibbonFloat();
  assert.equal(calls, 1, 'a different persisted state publishes once');
  assert.deepEqual(ribbonFloatSnapshot(), {
    floating: true,
    locked: true,
    position: { x: 140, y: 260 },
  });
  assert.equal(Object.isFrozen(ribbonFloatSnapshot()), true);
  assert.equal(storage.writes, 0, 're-hydrating a foreign write never writes back');
  assert.equal(storage.removes, 0, 're-hydrating a foreign write never removes');

  hydrateRibbonFloat();
  assert.equal(calls, 1, 're-hydrating the same stored state publishes nothing');
  assert.equal(storage.writes, 0);

  storage.entries.set('unrelated.key', 'changed');
  hydrateRibbonFloat();
  assert.equal(calls, 1, 'an unrelated key never changes the float snapshot');
  assert.equal(storage.entries.get('unrelated.key'), 'changed', 'an unrelated key is not rewritten');
  assert.equal(storage.entries.get(RIBBON_FLOAT_STORAGE_KEY), next, 'the float key still holds the foreign value');
  assert.equal(storage.writes, 0, 'no write happens for any of these reads');
  assert.equal(storage.gets, 4, 'each sync reads exactly the one float key');
  stop();
});

test('clearing the stored float key re-hydrates to the docked default without writing or removing', () => {
  const storage = memoryStorage({
    [RIBBON_FLOAT_STORAGE_KEY]: stored({ floating: true, locked: false, position: { x: 140, y: 260 } }),
  });
  setRibbonFloatStorageForTests(storage);
  assert.equal(ribbonFloatSnapshot().floating, true, 'the stored floating preference is restored first');
  let calls = 0;
  const stop = subscribeRibbonFloat(() => { calls += 1; });

  // `localStorage.clear()` from another window emits `event.key === null`
  // and leaves no entry; re-reading falls back to the docked default.
  storage.entries.clear();
  hydrateRibbonFloat();
  assert.equal(calls, 1, 'a cleared preference publishes once');
  assert.deepEqual(ribbonFloatSnapshot(), DEFAULT, 'a cleared preference returns to the docked default');
  assert.equal(storage.writes, 0, 'the default is never written back');
  assert.equal(storage.removes, 0, 're-hydrating a clear does not remove again');
  hydrateRibbonFloat();
  assert.equal(calls, 1, 're-hydrating the default publishes nothing');
  stop();
});

test('the band registers one mounted-only storage listener filtered to the float key or a clear', async () => {
  const source = await readModule(BAND);
  assert.ok(source.includes('RIBBON_FLOAT_STORAGE_KEY,'), 'the band imports the existing key constant');
  assert.ok(source.includes('hydrateRibbonFloat,'), 'the band reuses the store hydration entry point');
  assert.ok(source.includes("from './ribbon-float-store.ts';"), 'the key and hydration come from the float store');
  assert.equal(
    source.includes("'yacr.mechanical.ribbonFloat'"),
    false,
    'the band does not duplicate the key literal',
  );

  const effect = between(source, 'const onStorage = (event: StorageEvent) => {', '// First float/mount:');
  for (const token of [
    "if (event.key !== RIBBON_FLOAT_STORAGE_KEY && event.key !== null) return;",
    'hydrateRibbonFloat();',
    "window.addEventListener('storage', onStorage);",
    "return () => window.removeEventListener('storage', onStorage);",
    '}, []);',
  ]) {
    assert.ok(effect.includes(token), `the storage sync effect provides ${token}`);
  }
  assert.ok(
    effect.indexOf('const onStorage') < effect.indexOf("window.addEventListener('storage', onStorage);"),
    'the handler is defined before it is registered',
  );
  assert.ok(
    effect.indexOf("window.addEventListener('storage', onStorage);") < effect.indexOf("return () => window.removeEventListener('storage', onStorage);"),
    'the storage listener is registered before its cleanup is returned',
  );
  assert.equal(effect.includes('if (!floating'), false, 'the listener is not gated on the floating state');
  assert.equal(effect.includes('if (!below'), false, 'the listener is not gated on the below placement');
  assert.equal(effect.includes('return undefined'), false, 'the listener is registered unconditionally while mounted');
  for (const token of [
    'toggleRibbonFloat',
    'setRibbonFloatLock',
    'setRibbonFloat(',
    'setRibbonFloatPosition',
    'setRibbonFloatClampedPosition',
    'resetRibbonFloat',
    'localStorage',
    'sessionStorage',
    'indexedDB',
    'setInterval',
    'setTimeout',
    'requestAnimationFrame',
    'setActiveId',
    'queueCadCommand',
    'invoke(',
  ]) {
    assert.equal(effect.includes(token), false, `the storage sync effect must not use ${token}`);
  }
  assert.ok(
    source.includes("if (!floating || !shell.documentOpen) return undefined;"),
    'the resize clamp is floating/document gated and independent of the lock',
  );
  assert.ok(
    source.includes('if (next !== null) setRibbonFloatClampedPosition(next.x, next.y);'),
    'the resize clamp uses the clamp-only write that keeps locked/floating',
  );
  assert.ok(
    source.includes("if (!floating || !shell.documentOpen) return;"),
    'the initial clamp stays floating/document gated',
  );
});

test('the band window listeners are exactly the tab chord, resize clamp and storage sync', async () => {
  const source = await readModule(BAND);
  assert.equal((source.match(/window\.addEventListener/g) ?? []).length, 3, 'the band registers exactly three window listeners');
  assert.equal((source.match(/window\.removeEventListener/g) ?? []).length, 3, 'all three window listeners are removed');
  assert.equal(
    (source.match(/window\.addEventListener\(\s*['"]keydown['"]/g) ?? []).length,
    1,
    'the tab chord is the only window keydown listener',
  );
  assert.equal(
    (source.match(/window\.addEventListener\(\s*['"]resize['"]/g) ?? []).length,
    1,
    'the resize clamp is the only window resize listener',
  );
  assert.equal(
    (source.match(/window\.addEventListener\(\s*['"]storage['"]/g) ?? []).length,
    1,
    'the float sync is the only window storage listener',
  );
  assert.doesNotMatch(
    source,
    /window\.addEventListener\(\s*['"](?:pointer|mouse|keyup|keypress|wheel|scroll)/,
    'no pointer/mouse/other window listener is added',
  );
  assert.equal(
    source.includes("window.addEventListener('keydown', keyRibbonFloatMove"),
    false,
    'the move handle keydown stays on the element, not on the window',
  );
  const handle = between(
    source,
    '<button\n          type="button"\n          className="ribbon-float-handle"',
    '</button>',
  );
  assert.ok(handle.includes('onKeyDown={keyRibbonFloatMove}'), 'the move handle keeps its local keydown');
  assert.equal(handle.includes('window.'), false, 'the move handle has no window listener');
});

test('storage sync adds no command, IPC, storage write or i18n/CSS surface', async () => {
  const source = await readModule(BAND);
  for (const token of ['invoke(', 'queueCadCommand', 'localStorage', 'sessionStorage', 'indexedDB', 'cad_command', 'fetch(', '@tauri-apps']) {
    assert.equal(source.includes(token), false, `the band must not add ${token}`);
  }
  assert.equal(source.match(/['"]yacr\.[^'"]*['"]/g), null, 'the band adds no storage key literal');

  const store = await readModule(STORE);
  assert.deepEqual(
    store.match(/['"]yacr\.[^'"]*['"]/g) ?? [],
    ["'yacr.mechanical.ribbonFloat'"],
    'the store still owns exactly its one storage key',
  );
  for (const token of ['addEventListener', 'window.', 'document.', 'setInterval', 'setTimeout']) {
    assert.equal(store.includes(token), false, `the store must not add ${token}`);
  }

  for (const token of [
    'const startRibbonFloatDrag',
    'const keyRibbonFloatMove',
    'dragRibbonFloatPosition(',
    'keyboardRibbonFloatPosition(',
    'withRibbonFloatItem([',
    'setRibbonFloatClampedPosition(',
    "window.addEventListener('resize', onResize);",
    "if (!floating || !shell.documentOpen) return undefined;",
    'if (!floating || !shell.documentOpen) return;',
  ]) {
    assert.ok(source.includes(token), `existing float wiring is retained: ${token}`);
  }

  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  assert.deepEqual(Object.keys(zh).sort(), Object.keys(en).sort(), 'both catalogs keep the same key set');
  assert.equal(zh['ribbon.move_commandmanager'], '移动 CommandManager');
  assert.equal(en['ribbon.move_commandmanager'], 'Move CommandManager');
  assert.equal(RIBBON_FLOAT_STORAGE_KEY, 'yacr.mechanical.ribbonFloat');

  const css = await readModule(CSS);
  assert.ok(css.includes('ribbon-float-handle:focus-visible'), 'the existing float focus ring is kept');
});

test('the storage-sync suite and touched modules stay within the file-size gate', async () => {
  const files = [
    ['DomainRibbonBand.tsx', await readModule(BAND)],
    ['ribbon-float-store.ts', await readModule(STORE)],
    ['commandmanager-float.css', await readModule(CSS)],
    ['this suite', await readFile(new URL(import.meta.url), 'utf8')],
    ['commandmanager-float.test.ts', await readFile(new URL('./commandmanager-float.test.ts', import.meta.url), 'utf8')],
    ['commandmanager-float-keyboard.test.ts', await readFile(new URL('./commandmanager-float-keyboard.test.ts', import.meta.url), 'utf8')],
    ['commandmanager-float-initial-clamp.test.ts', await readFile(new URL('./commandmanager-float-initial-clamp.test.ts', import.meta.url), 'utf8')],
    ['commandmanager-float-persist.test.ts', await readFile(new URL('./commandmanager-float-persist.test.ts', import.meta.url), 'utf8')],
  ];
  for (const [label, text] of files) {
    const lines = physicalLines(text);
    assert.ok(lines > 0 && lines <= 1000, `${label} has ${lines} lines`);
  }
});
