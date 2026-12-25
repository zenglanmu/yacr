// Quick Access Toolbar location: multi-window sync of the persisted preference.
//
// Another same-origin window can write or clear the one versioned QAT location
// key. The store is imported directly to verify that re-hydrating publishes
// only a real change, ignores unrelated keys and never writes back. The
// always-mounted React wiring is a source-level contract because the Node test
// runner has no JSX loader. No CAD command, IPC, second storage key, i18n key
// or poll is added.
import test, { afterEach, beforeEach } from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { readModule } from './helpers.ts';
import {
  QAT_LOCATION_STORAGE_KEY,
  QAT_LOCATION_STORAGE_VERSION,
  hydrateQatLocation,
  qatLocationSnapshot,
  qatShownInCommandManager,
  qatShownInTitleBar,
  setQatLocationStorageForTests,
  subscribeQatLocation,
} from '../src/domains/ui/qat-location-store.ts';

const SYNC = 'domains/ui/QatLocationStorageSync.tsx';
const WORKSPACE = 'components/Workspace.tsx';
const STORE = 'domains/ui/qat-location-store.ts';
const QAT = 'components/QuickAccessToolbar.tsx';
const TITLEBAR = 'components/TitleBar.tsx';
const BAND = 'domains/ui/DomainRibbonBand.tsx';
const DIALOG = 'domains/ui/CommandManagerCustomizeDialog.tsx';
const CJK = /[\u3400-\u4dbf\u4e00-\u9fff\u3000-\u303f\uff00-\uffef]/;

beforeEach(() => setQatLocationStorageForTests(null));
afterEach(() => setQatLocationStorageForTests(null));

function valid(location) {
  return JSON.stringify({
    version: QAT_LOCATION_STORAGE_VERSION,
    location,
  });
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

function stripComments(source) {
  return source
    .replace(/\/\*[\s\S]*?\*\//g, '')
    .replace(/(^|[^:])\/\/[^\n]*/g, '$1');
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

test('a foreign write of the QAT location key publishes a real change and never writes back', () => {
  const storage = memoryStorage({ 'unrelated.key': 'keep' });
  setQatLocationStorageForTests(storage);
  let calls = 0;
  const stop = subscribeQatLocation(() => { calls += 1; });
  assert.equal(storage.gets, 1, 'initial hydration reads the one QAT location key once');

  const next = valid('commandManager');
  storage.entries.set(QAT_LOCATION_STORAGE_KEY, next);
  hydrateQatLocation();
  assert.equal(calls, 1, 'a different persisted placement publishes once');
  assert.deepEqual(qatLocationSnapshot(), { location: 'commandManager' });
  assert.equal(Object.isFrozen(qatLocationSnapshot()), true);
  assert.equal(storage.writes, 0, 're-hydrating a foreign write never writes back');
  assert.equal(storage.removes, 0, 're-hydrating a foreign write never removes');

  hydrateQatLocation();
  assert.equal(calls, 1, 're-hydrating the same stored placement publishes nothing');
  assert.equal(storage.writes, 0);

  storage.entries.set('unrelated.key', 'changed');
  hydrateQatLocation();
  assert.equal(calls, 1, 'an unrelated key never changes the QAT location snapshot');
  assert.equal(storage.entries.get('unrelated.key'), 'changed', 'an unrelated key is not rewritten');
  assert.equal(storage.entries.get(QAT_LOCATION_STORAGE_KEY), next, 'the QAT location key still holds the foreign value');
  assert.equal(storage.writes, 0, 'no write happens for any of these reads');
  assert.equal(storage.gets, 4, 'each sync reads exactly the one QAT location key');
  stop();
});

test('clearing the stored QAT location key re-hydrates to menuBar without writing or removing', () => {
  const storage = memoryStorage({
    [QAT_LOCATION_STORAGE_KEY]: valid('commandManager'),
  });
  setQatLocationStorageForTests(storage);
  assert.deepEqual(qatLocationSnapshot(), { location: 'commandManager' }, 'the stored placement is restored first');
  let calls = 0;
  const stop = subscribeQatLocation(() => { calls += 1; });

  // `localStorage.clear()` from another window emits `event.key === null`
  // and leaves no entry; re-reading falls back to `menuBar`.
  storage.entries.clear();
  hydrateQatLocation();
  assert.equal(calls, 1, 'a cleared placement publishes once');
  assert.deepEqual(qatLocationSnapshot(), { location: 'menuBar' }, 'a cleared placement returns to the default');
  assert.equal(storage.writes, 0, 'the default placement is never written back');
  assert.equal(storage.removes, 0, 're-hydrating a clear does not remove again');
  hydrateQatLocation();
  assert.equal(calls, 1, 're-hydrating the default publishes nothing');
  stop();
});

test('both placement hosts still resolve from the shared store after a foreign write', () => {
  const storage = memoryStorage();
  setQatLocationStorageForTests(storage);
  const placement = {
    mechanical: true,
    ribbonVisible: true,
    commandManagerEnabled: true,
    viewer: false,
  };
  const seen = [];
  const stop = subscribeQatLocation(() => {
    const { location } = qatLocationSnapshot();
    seen.push({
      location,
      title: qatShownInTitleBar({ ...placement, location }),
      band: qatShownInCommandManager({ ...placement, location }),
    });
  });

  storage.entries.set(QAT_LOCATION_STORAGE_KEY, valid('commandManager'));
  hydrateQatLocation();
  storage.entries.set(QAT_LOCATION_STORAGE_KEY, valid('menuBar'));
  hydrateQatLocation();

  assert.deepEqual(seen, [
    { location: 'commandManager', title: false, band: true },
    { location: 'menuBar', title: true, band: false },
  ], 'the title row and the CommandManager host swap on the shared store change');
  assert.equal(storage.writes, 0, 'the foreign placement is never echoed back');
  stop();
});

test('the always-mounted component registers one mounted-only storage listener filtered to the key or a clear', async () => {
  const source = await readModule(SYNC);
  assert.ok(source.includes('QAT_LOCATION_STORAGE_KEY,'), 'the component imports the existing key constant');
  assert.ok(source.includes('hydrateQatLocation,'), 'the component reuses the existing hydration entry point');
  assert.ok(source.includes("from './qat-location-store.ts';"), 'the key and hydration come from the store');
  assert.equal(
    source.includes("'yacr.mechanical.qatLocation'"),
    false,
    'the component does not duplicate the key literal',
  );

  const effect = between(source, 'useEffect(() => {', '}, []);');
  for (const token of [
    'const onStorage = (event: StorageEvent) => {',
    'if (event.key !== QAT_LOCATION_STORAGE_KEY && event.key !== null) return;',
    'hydrateQatLocation();',
    "window.addEventListener('storage', onStorage);",
    "return () => window.removeEventListener('storage', onStorage);",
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
  assert.ok(source.includes('}, []);'), 'the effect has empty dependencies, so it registers once per mount');
  assert.ok(source.includes('return null;'), 'the component renders no DOM');

  const clean = stripComments(source);
  for (const token of [
    'useShell',
    'useRenderedDomain',
    'useSyncExternalStore',
    'showStart',
    'toolbarVisible',
    'viewerMode',
    'simplified',
    'expanded',
    'selection',
    'domain',
    'active',
    'ribbonVisible',
    'commandManagerEnabled',
    'mechanical',
  ]) {
    assert.equal(clean.includes(token), false, `the listener is not gated on ${token}`);
  }
  for (const token of [
    'setQatLocation',
    'resetQatLocation',
    'persist(',
    'localStorage',
    'sessionStorage',
    'indexedDB',
    'setInterval',
    'setTimeout',
    'requestAnimationFrame',
    'runCommand',
    'queueCadCommand',
    'invoke(',
    'cad_command',
  ]) {
    assert.equal(clean.includes(token), false, `the storage sync must not use ${token}`);
  }
});

test('the component window listeners are exactly one storage add and one matching remove', async () => {
  const clean = stripComments(await readModule(SYNC));
  assert.equal((clean.match(/window\.addEventListener/g) ?? []).length, 1, 'the component registers exactly one window listener');
  assert.equal((clean.match(/window\.removeEventListener/g) ?? []).length, 1, 'the one window listener is removed');
  assert.equal(
    (clean.match(/window\.addEventListener\(\s*['"]storage['"]/g) ?? []).length,
    1,
    'the storage sync is the only window listener',
  );
  assert.doesNotMatch(
    clean,
    /window\.addEventListener\(\s*['"](?:keydown|keyup|keypress|pointer|pointerdown|pointermove|mousedown|mouseup|click|resize|wheel|scroll)/,
    'no key/pointer/resize/scroll window listener is added',
  );
  assert.equal(clean.includes('document.addEventListener'), false, 'no document listener is added');
});

test('Workspace mounts the sync once and unconditionally; it adds no window listener itself', async () => {
  const workspace = await readModule(WORKSPACE);
  assert.ok(workspace.includes(
    "import { QatLocationStorageSync } from '../domains/ui/QatLocationStorageSync.tsx';",
  ));
  assert.equal(
    (workspace.match(/<QatLocationStorageSync\s*\/>/g) ?? []).length,
    1,
    'the sync is mounted exactly once in the shipped tree',
  );
  const mountLine = workspace.split('\n').find(line => line.includes('<QatLocationStorageSync'));
  assert.equal(mountLine.trim(), '<QatLocationStorageSync />', 'the mount is not wrapped in a conditional expression');
  assert.doesNotMatch(
    workspace,
    /\?\s*(?:null\s*:\s*)?<QatLocationStorageSync/,
    'the mount is not gated by a ternary',
  );
  assert.doesNotMatch(
    workspace,
    /&&\s*<QatLocationStorageSync/,
    'the mount is not gated by a conjunction',
  );
  assert.equal((workspace.match(/window\.addEventListener/g) ?? []).length, 0, 'Workspace adds no window listener itself');
  assert.equal((workspace.match(/window\.removeEventListener/g) ?? []).length, 0, 'Workspace adds no window listener cleanup');
  assert.equal(
    (workspace.match(/<ContextToolbarStorageSync\s*\/>/g) ?? []).length,
    1,
    'the existing always-mounted Context Toolbar sync stays',
  );
  assert.ok(workspace.includes('<SelectionBreadcrumbs />'), 'the existing selection breadcrumb mount stays');
  assert.ok(workspace.includes('<MechanicalHelpCenter />'), 'the existing always-mounted chrome stays');
});

test('the existing QAT consumers keep their store subscriptions and add no second storage listener', async () => {
  const qat = stripComments(await readModule(QAT));
  assert.equal(qat.includes('addEventListener'), false, 'the shared QAT component owns no window listener');

  const titlebar = stripComments(await readModule(TITLEBAR));
  assert.equal(titlebar.includes('addEventListener'), false, 'TitleBar owns no window listener');
  assert.ok(
    titlebar.includes('useSyncExternalStore(subscribeQatLocation, qatLocationSnapshot, qatLocationSnapshot)'),
    'TitleBar still re-renders from the shared QAT location store',
  );

  const band = stripComments(await readModule(BAND));
  assert.ok(
    band.includes('useSyncExternalStore(subscribeQatLocation, qatLocationSnapshot, qatLocationSnapshot)'),
    'DomainRibbonBand still re-renders from the shared QAT location store',
  );
  assert.equal(
    (band.match(/window\.addEventListener/g) ?? []).length,
    3,
    'the band keeps exactly its three pre-existing window listeners',
  );
  assert.equal(
    (band.match(/addEventListener/g) ?? []).length,
    5,
    'the band keeps exactly its five pre-existing total listeners',
  );
  assert.equal(
    band.includes('QAT_LOCATION_STORAGE_KEY'),
    false,
    'the band does not own the QAT location sync listener',
  );
  assert.equal(
    band.includes('yacr.mechanical.qatLocation'),
    false,
    'the band does not read the QAT location key itself',
  );

  const dialog = stripComments(await readModule(DIALOG));
  assert.equal(
    dialog.includes("addEventListener('storage'"),
    false,
    'the Customize dialog does not own the sync listener',
  );
  assert.equal(
    dialog.includes('yacr.mechanical.qatLocation'),
    false,
    'the dialog does not read the QAT location key itself',
  );
});

test('the sync component keeps the store as the only storage owner and adds no command/IPC/i18n/CSS surface', async () => {
  const source = stripComments(await readModule(SYNC));
  for (const token of [
    '@tauri-apps', 'invoke(', 'queueCadCommand', 'runCommand', 'cad_command', "'cad_",
    'localStorage', 'sessionStorage', 'indexedDB', 'fetch(', 'XMLHttpRequest',
    'useI18n', 'className', '.css',
  ]) {
    assert.equal(source.includes(token), false, `the component must not add ${token}`);
  }
  assert.equal(source.match(/\bt\(/g), null, 'the component adds no i18n lookup');
  assert.equal(source.match(/['"]yacr\.[^'"]*['"]/g), null, 'the component adds no storage key literal');
  assert.equal(CJK.test(await readModule(SYNC)), false, 'the sync component has no hardcoded CJK');

  const store = stripComments(await readModule(STORE));
  assert.deepEqual(
    store.match(/['"]yacr\.[^'"]*['"]/g) ?? [],
    ["'yacr.mechanical.qatLocation'"],
    'the store still owns exactly its one storage key',
  );
  assert.ok(
    store.includes('export const QAT_LOCATION_STORAGE_KEY'),
    'the store keeps the exported key constant the component imports',
  );
  assert.equal(store.includes('addEventListener'), false, 'the store still owns no window listener');
  assert.equal(store.includes("'storage'"), false, 'the store still owns no storage event listener');
});

test('the storage-sync suite and touched modules stay within the file-size gate', async () => {
  const files = [
    ['QatLocationStorageSync.tsx', await readModule(SYNC)],
    ['Workspace.tsx', await readModule(WORKSPACE)],
    ['qat-location-store.ts', await readModule(STORE)],
    ['qat-location.test.ts', await readFile(new URL('./qat-location.test.ts', import.meta.url), 'utf8')],
    ['qat-location-persist.test.ts', await readFile(new URL('./qat-location-persist.test.ts', import.meta.url), 'utf8')],
    ['this suite', await readFile(new URL(import.meta.url), 'utf8')],
  ];
  for (const [label, text] of files) {
    const lines = physicalLines(text);
    assert.ok(lines > 0 && lines <= 1000, `${label} has ${lines} lines`);
  }
});
