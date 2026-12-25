// Mechanical Context Toolbar: multi-window sync of the persisted preference.
//
// The store is imported directly to verify that re-hydrating after another
// window writes (or clears) the one versioned key publishes only a real change,
// leaves unrelated keys alone and never writes back. The always-mounted React
// wiring is a source-level contract because the Node test runner has no JSX
// loader. No CAD command, IPC, second storage key or poll is added.
import test, { afterEach, beforeEach } from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { readModule } from './helpers.ts';
import {
  CONTEXT_TOOLBAR_STORAGE_KEY,
  CONTEXT_TOOLBAR_STORAGE_VERSION,
  contextToolbarSnapshot,
  hydrateContextToolbar,
  setContextToolbarStorageForTests,
  subscribeContextToolbar,
} from '../src/domains/mechanical/context-toolbar-store.ts';

const SYNC = 'domains/mechanical/ContextToolbarStorageSync.tsx';
const WORKSPACE = 'components/Workspace.tsx';
const STORE = 'domains/mechanical/context-toolbar-store.ts';
const SELECTION_TOOLBAR = 'domains/mechanical/SelectionContextToolbar.tsx';
const FEATURE_TOOLBAR = 'domains/mechanical/FeatureContextToolbar.tsx';
const QUICK_CONFIG = 'domains/mechanical/SelectionQuickConfigurations.tsx';
const QUICK_MATES = 'domains/mechanical/SelectionQuickMates.tsx';
const BREADCRUMBS = 'domains/mechanical/SelectionBreadcrumbs.tsx';
const DEFAULT = {
  showOnSelection: true,
  showQuickConfigurations: true,
  showInShortcutMenu: true,
  showQuickMates: true,
  showFlipAlignmentLockRotation: true,
};

beforeEach(() => setContextToolbarStorageForTests(null));
afterEach(() => setContextToolbarStorageForTests(null));

function stored(
  showOnSelection,
  showQuickConfigurations,
  showInShortcutMenu = true,
  showQuickMates = true,
  showFlipAlignmentLockRotation = true,
) {
  return JSON.stringify({
    version: CONTEXT_TOOLBAR_STORAGE_VERSION,
    showOnSelection,
    showQuickConfigurations,
    showInShortcutMenu,
    showQuickMates,
    showFlipAlignmentLockRotation,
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

test('a foreign write of the context toolbar key publishes a real change and never writes back', () => {
  const storage = memoryStorage({ 'unrelated.key': 'keep' });
  setContextToolbarStorageForTests(storage);
  let calls = 0;
  const stop = subscribeContextToolbar(() => { calls += 1; });
  assert.equal(storage.gets, 1, 'initial hydration reads the one context toolbar key once');

  const next = stored(false, false, false, true, false);
  storage.entries.set(CONTEXT_TOOLBAR_STORAGE_KEY, next);
  hydrateContextToolbar();
  assert.equal(calls, 1, 'a different persisted state publishes once');
  assert.deepEqual(
    contextToolbarSnapshot(),
    { showOnSelection: false, showQuickConfigurations: false, showInShortcutMenu: false, showQuickMates: true, showFlipAlignmentLockRotation: false },
  );
  assert.equal(Object.isFrozen(contextToolbarSnapshot()), true);
  assert.equal(storage.writes, 0, 're-hydrating a foreign write never writes back');
  assert.equal(storage.removes, 0, 're-hydrating a foreign write never removes');

  hydrateContextToolbar();
  assert.equal(calls, 1, 're-hydrating the same stored state publishes nothing');
  assert.equal(storage.writes, 0);

  storage.entries.set('unrelated.key', 'changed');
  hydrateContextToolbar();
  assert.equal(calls, 1, 'an unrelated key never changes the context toolbar snapshot');
  assert.equal(storage.entries.get('unrelated.key'), 'changed', 'an unrelated key is not rewritten');
  assert.equal(storage.entries.get(CONTEXT_TOOLBAR_STORAGE_KEY), next, 'the context toolbar key still holds the foreign value');
  assert.equal(storage.writes, 0, 'no write happens for any of these reads');
  assert.equal(storage.gets, 4, 'each sync reads exactly the one context toolbar key');
  stop();
});

test('clearing the stored context toolbar key re-hydrates to the defaults without writing or removing', () => {
  const storage = memoryStorage({
    [CONTEXT_TOOLBAR_STORAGE_KEY]: stored(false, false),
  });
  setContextToolbarStorageForTests(storage);
  assert.deepEqual(
    contextToolbarSnapshot(),
    { showOnSelection: false, showQuickConfigurations: false, showInShortcutMenu: true, showQuickMates: true, showFlipAlignmentLockRotation: true },
    'the stored preferences are restored first',
  );
  let calls = 0;
  const stop = subscribeContextToolbar(() => { calls += 1; });

  // `localStorage.clear()` from another window emits `event.key === null`
  // and leaves no entry; re-reading falls back to the defaults.
  storage.entries.clear();
  hydrateContextToolbar();
  assert.equal(calls, 1, 'a cleared preference publishes once');
  assert.deepEqual(contextToolbarSnapshot(), DEFAULT, 'a cleared preference returns to the defaults');
  assert.equal(storage.writes, 0, 'the defaults are never written back');
  assert.equal(storage.removes, 0, 're-hydrating a clear does not remove again');
  hydrateContextToolbar();
  assert.equal(calls, 1, 're-hydrating the defaults publishes nothing');
  stop();
});

test('the always-mounted component registers one mounted-only storage listener filtered to the key or a clear', async () => {
  const source = await readModule(SYNC);
  assert.ok(source.includes('CONTEXT_TOOLBAR_STORAGE_KEY,'), 'the component imports the existing key constant');
  assert.ok(source.includes('hydrateContextToolbar,'), 'the component reuses the existing hydration entry point');
  assert.ok(source.includes("from './context-toolbar-store.ts';"), 'the key and hydration come from the store');
  assert.equal(
    source.includes("'yacr.mechanical.contextToolbar'"),
    false,
    'the component does not duplicate the key literal',
  );

  const effect = between(source, 'useEffect(() => {', '}, []);');
  for (const token of [
    'const onStorage = (event: StorageEvent) => {',
    'if (event.key !== CONTEXT_TOOLBAR_STORAGE_KEY && event.key !== null) return;',
    'hydrateContextToolbar();',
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
    'viewerMode',
    'simplified',
    'expanded',
    'selection',
    'domain',
    'active',
  ]) {
    assert.equal(clean.includes(token), false, `the listener is not gated on ${token}`);
  }
  for (const token of [
    'setShowOnSelection',
    'setShowQuickConfigurations',
    'resetContextToolbar',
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
  assert.equal(clean.includes('window.addEventListener(\'keydown\''), false);
});

test('Workspace mounts the sync once and unconditionally; it adds no window listener itself', async () => {
  const workspace = await readModule(WORKSPACE);
  assert.ok(workspace.includes(
    "import { ContextToolbarStorageSync } from '../domains/mechanical/ContextToolbarStorageSync.tsx';",
  ));
  assert.equal(
    (workspace.match(/<ContextToolbarStorageSync\s*\/>/g) ?? []).length,
    1,
    'the sync is mounted exactly once in the shipped tree',
  );
  const mountLine = workspace.split('\n').find(line => line.includes('<ContextToolbarStorageSync'));
  assert.equal(mountLine.trim(), '<ContextToolbarStorageSync />', 'the mount is not wrapped in a conditional expression');
  assert.doesNotMatch(
    workspace,
    /\?\s*(?:null\s*:\s*)?<ContextToolbarStorageSync/,
    'the mount is not gated by a ternary',
  );
  assert.doesNotMatch(
    workspace,
    /&&\s*<ContextToolbarStorageSync/,
    'the mount is not gated by a conjunction',
  );
  assert.equal((workspace.match(/window\.addEventListener/g) ?? []).length, 0, 'Workspace adds no window listener itself');
  assert.equal((workspace.match(/window\.removeEventListener/g) ?? []).length, 0, 'Workspace adds no window listener cleanup');
  assert.ok(workspace.includes('<SelectionBreadcrumbs />'), 'the existing selection breadcrumb mount stays');
  assert.ok(workspace.includes('<MechanicalHelpCenter />'), 'the existing always-mounted chrome stays');
});

test('the existing toolbar consumers keep their store subscriptions and add no storage listener', async () => {
  for (const name of [SELECTION_TOOLBAR, FEATURE_TOOLBAR, QUICK_CONFIG, QUICK_MATES]) {
    const source = stripComments(await readModule(name));
    assert.ok(
      source.includes('subscribeContextToolbar'),
      `${name} still receives hydrated snapshots through the existing store subscription`,
    );
    assert.ok(
      source.includes('contextToolbarSnapshot'),
      `${name} still reads the shared snapshot`,
    );
    assert.equal(
      source.includes("addEventListener('storage'"),
      false,
      `${name} does not own a second cross-window listener`,
    );
    assert.equal(
      source.includes("'yacr.mechanical.contextToolbar'"),
      false,
      `${name} does not duplicate the storage key`,
    );
  }
  const breadcrumbs = stripComments(await readModule(BREADCRUMBS));
  assert.equal(
    breadcrumbs.includes("addEventListener('storage'"),
    false,
    'the breadcrumbs overlay does not own the sync listener',
  );
  assert.equal(
    breadcrumbs.includes("'yacr.mechanical.contextToolbar'"),
    false,
    'the breadcrumbs overlay does not read the persisted key itself',
  );
});

test('the sync component keeps the store as the only storage owner and adds no command/IPC surface', async () => {
  const source = stripComments(await readModule(SYNC));
  for (const token of [
    '@tauri-apps', 'invoke(', 'queueCadCommand', 'runCommand', 'cad_command', "'cad_",
    'localStorage', 'sessionStorage', 'indexedDB', 'fetch(', 'XMLHttpRequest',
  ]) {
    assert.equal(source.includes(token), false, `the component must not add ${token}`);
  }
  assert.equal(source.match(/['"]yacr\.[^'"]*['"]/g), null, 'the component adds no storage key literal');

  const store = await readModule(STORE);
  assert.deepEqual(
    store.match(/['"]yacr\.[^'"]*['"]/g) ?? [],
    ["'yacr.mechanical.contextToolbar'"],
    'the store still owns exactly its one storage key',
  );
  assert.ok(
    store.includes('export const CONTEXT_TOOLBAR_STORAGE_KEY'),
    'the store keeps the exported key constant the component imports',
  );
  assert.equal(store.includes('addEventListener'), false, 'the store still owns no window listener');
});

test('the storage-sync suite and touched modules stay within the file-size gate', async () => {
  const files = [
    ['ContextToolbarStorageSync.tsx', await readModule(SYNC)],
    ['SelectionQuickMates.tsx', await readModule(QUICK_MATES)],
    ['Workspace.tsx', await readModule(WORKSPACE)],
    ['context-toolbar-store.ts', await readModule(STORE)],
    ['this suite', await readFile(new URL(import.meta.url), 'utf8')],
    ['context-toolbar-persist.test.ts', await readFile(new URL('./context-toolbar-persist.test.ts', import.meta.url), 'utf8')],
    ['context-toolbar-preference.test.ts', await readFile(new URL('./context-toolbar-preference.test.ts', import.meta.url), 'utf8')],
    ['mechanical-selection-quick-configurations.test.ts', await readFile(new URL('./mechanical-selection-quick-configurations.test.ts', import.meta.url), 'utf8')],
  ];
  for (const [label, text] of files) {
    const lines = physicalLines(text);
    assert.ok(lines > 0 && lines <= 1000, `${label} has ${lines} lines`);
  }
});
