// Mechanical FeatureManager tree options: preference persistence and UI wiring.
//
// One versioned localStorage key (`yacr.mechanical.treeOptions` v1
// `{version, scrollSelectedIntoView}`) holds the single preference. These tests
// exercise the store directly with injected storage and pin the component,
// design-tree wiring, stylesheet and catalog by reading the shipped source. No
// DOM, React or host is needed.
import test, { afterEach, beforeEach } from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { readCatalog, readModule } from './helpers.ts';
import {
  TREE_OPTIONS_STORAGE_KEY,
  TREE_OPTIONS_STORAGE_VERSION,
  hydrateTreeOptions,
  parseTreeOptionsStorage,
  reloadTreeOptionsForTests,
  resetTreeOptions,
  setTreeOptionsStorageForTests,
  setTreeScrollSelectedIntoView,
  subscribeTreeOptions,
  treeOptionsSnapshot,
} from '../src/domains/mechanical/tree-options-store.ts';

const STORE = 'domains/mechanical/tree-options-store.ts';
const MENU = 'domains/mechanical/TreeOptionsMenu.tsx';
const TREE = 'domains/mechanical/MechanicalTree.tsx';
const CSS = 'domains/mechanical/mechanical-tree-options.css';
const TREE_OPTION_KEYS = [
  'mechanical.tree.options',
  'mechanical.tree.option.scroll_selected',
];

beforeEach(() => {
  setTreeOptionsStorageForTests(null);
});
afterEach(() => {
  setTreeOptionsStorageForTests(null);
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
  setTreeOptionsStorageForTests(storage);
  try {
    return body(storage);
  } finally {
    setTreeOptionsStorageForTests(null);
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

function valid(scrollSelectedIntoView) {
  return JSON.stringify({ version: TREE_OPTIONS_STORAGE_VERSION, scrollSelectedIntoView });
}

test('defaults live under the single versioned key and only a real change writes or notifies', () => {
  const storage = memoryStorage();
  withInjected(storage, () => {
    assert.equal(TREE_OPTIONS_STORAGE_KEY, 'yacr.mechanical.treeOptions');
    assert.equal(TREE_OPTIONS_STORAGE_VERSION, 1);
    assert.deepEqual(treeOptionsSnapshot(), { scrollSelectedIntoView: true });
    assert.equal(Object.isFrozen(treeOptionsSnapshot()), true);
    assert.equal(storage.writes, 0, 'the default writes nothing');

    let calls = 0;
    const unsubscribe = subscribeTreeOptions(() => { calls += 1; });
    const initial = treeOptionsSnapshot();

    setTreeScrollSelectedIntoView(true);
    setTreeScrollSelectedIntoView('false');
    setTreeScrollSelectedIntoView(0);
    setTreeScrollSelectedIntoView(null);
    setTreeScrollSelectedIntoView(undefined);
    assert.equal(storage.writes, 0, 'repeated and invalid values write nothing');
    assert.equal(calls, 0, 'repeated and invalid values publish nothing');
    assert.equal(treeOptionsSnapshot(), initial, 'a no-op keeps the same reference');

    setTreeScrollSelectedIntoView(false);
    assert.equal(storage.writes, 1);
    assert.equal(storage.entries.size, 1, 'only the single tree options key is written');
    assert.deepEqual(JSON.parse(storage.entries.get(TREE_OPTIONS_STORAGE_KEY)), {
      version: 1,
      scrollSelectedIntoView: false,
    });
    assert.deepEqual(
      Object.keys(JSON.parse(storage.entries.get(TREE_OPTIONS_STORAGE_KEY))),
      ['version', 'scrollSelectedIntoView'],
      'the v1 write order is version, scrollSelectedIntoView',
    );
    assert.equal(calls, 1);
    assert.equal(Object.isFrozen(treeOptionsSnapshot()), true);
    assert.equal(initial.scrollSelectedIntoView, true, 'the previous snapshot is unchanged');
    assert.equal(treeOptionsSnapshot().scrollSelectedIntoView, false);

    setTreeScrollSelectedIntoView(false);
    assert.equal(storage.writes, 1, 'a repeated value writes nothing');
    assert.equal(calls, 1, 'a repeated value publishes nothing');

    setTreeScrollSelectedIntoView(true);
    assert.equal(storage.writes, 2);
    assert.deepEqual(JSON.parse(storage.entries.get(TREE_OPTIONS_STORAGE_KEY)), {
      version: 1,
      scrollSelectedIntoView: true,
    });
    assert.equal(calls, 2);

    storage.entries.set('unrelated.key', 'keep');
    setTreeScrollSelectedIntoView(false);
    assert.equal(storage.writes, 3);
    assert.equal(storage.entries.get('unrelated.key'), 'keep', 'other keys are never touched');
    assert.equal(storage.removes, 0);
    assert.ok(storage.keys.every(key => key === TREE_OPTIONS_STORAGE_KEY));

    unsubscribe();
    setTreeScrollSelectedIntoView(true);
    assert.equal(calls, 2, 'unsubscribing stops notifications');
    assert.equal(storage.writes, 4, 'the store still persists after unsubscribing');
  });
});

test('the parser accepts only a complete v1 boolean payload and ignores unknown fields', () => {
  for (const raw of [null, undefined, '', '{', 'null', 'true', '1', '[]', '"text"']) {
    assert.equal(parseTreeOptionsStorage(raw), null, `rejects ${String(raw)}`);
  }
  assert.equal(parseTreeOptionsStorage(JSON.stringify({ version: 2, scrollSelectedIntoView: false })), null);
  assert.equal(parseTreeOptionsStorage(JSON.stringify({ version: '1', scrollSelectedIntoView: false })), null);
  assert.equal(parseTreeOptionsStorage(JSON.stringify({ scrollSelectedIntoView: false })), null);
  assert.equal(parseTreeOptionsStorage(JSON.stringify({ version: 1 })), null, 'a missing field falls back to the default');
  assert.equal(parseTreeOptionsStorage(JSON.stringify({ version: 1, scrollSelectedIntoView: 'false' })), null);
  assert.equal(parseTreeOptionsStorage(JSON.stringify({ version: 1, scrollSelectedIntoView: null })), null);
  assert.equal(parseTreeOptionsStorage(JSON.stringify({ version: 1, scrollSelectedIntoView: 1 })), null);
  assert.equal(
    parseTreeOptionsStorage(JSON.stringify({ version: 1, scrollSelectedIntoView: true, note: 'x'.repeat(5000) })),
    null,
    'oversized payloads are refused',
  );

  const unknown = parseTreeOptionsStorage(JSON.stringify({
    version: 1,
    scrollSelectedIntoView: false,
    futureField: ['ignored'],
  }));
  assert.deepEqual(unknown, { scrollSelectedIntoView: false }, 'unknown fields are ignored');
  assert.equal(Object.isFrozen(unknown), true);
  assert.deepEqual(parseTreeOptionsStorage(valid(true)), { scrollSelectedIntoView: true });
  assert.deepEqual(parseTreeOptionsStorage(valid(false)), { scrollSelectedIntoView: false });
});

test('hydration falls back to the default without writing or removing storage and notifies only on change', () => {
  const storage = memoryStorage();
  withInjected(storage, () => {
    assert.deepEqual(treeOptionsSnapshot(), { scrollSelectedIntoView: true });
    assert.equal(storage.writes + storage.removes, 0, 'an absent key writes and removes nothing');
    assert.ok(storage.gets >= 1, 'injection hydration reads the key once');

    let calls = 0;
    const unsubscribe = subscribeTreeOptions(() => { calls += 1; });
    const before = treeOptionsSnapshot();

    hydrateTreeOptions();
    assert.equal(calls, 0, 'hydrating the same state publishes nothing');
    assert.equal(treeOptionsSnapshot(), before, 'hydrating an unchanged state keeps the reference');

    setTreeScrollSelectedIntoView(false);
    assert.equal(calls, 1);
    const writes = storage.writes;
    const removes = storage.removes;

    storage.entries.set(TREE_OPTIONS_STORAGE_KEY, '{bad json');
    hydrateTreeOptions();
    assert.deepEqual(treeOptionsSnapshot(), { scrollSelectedIntoView: true }, 'bad JSON defaults');
    assert.equal(calls, 2, 'a real hydration change notifies once');
    assert.equal(storage.writes, writes, 'hydration does not write');
    assert.equal(storage.removes, removes, 'hydration does not remove');

    storage.entries.set(TREE_OPTIONS_STORAGE_KEY, JSON.stringify({ version: 2, scrollSelectedIntoView: false }));
    hydrateTreeOptions();
    assert.deepEqual(treeOptionsSnapshot(), { scrollSelectedIntoView: true }, 'wrong version defaults');
    assert.equal(calls, 2, 'a hydration that keeps the default publishes nothing');

    storage.entries.set(TREE_OPTIONS_STORAGE_KEY, valid(false));
    hydrateTreeOptions();
    assert.deepEqual(treeOptionsSnapshot(), { scrollSelectedIntoView: false }, 'valid persisted state restores');
    assert.equal(calls, 3);
    assert.equal(Object.isFrozen(treeOptionsSnapshot()), true);
    assert.equal(storage.writes, writes, 'valid hydration does not write');
    assert.equal(storage.removes, removes, 'valid hydration does not remove');

    hydrateTreeOptions();
    assert.equal(calls, 3, 'repeating hydration of the same state stays silent');
    unsubscribe();
  });
});

test('a stored false restores on restart and another write or clear is re-hydrated without echo', () => {
  const storage = memoryStorage({ 'unrelated.key': 'keep' });
  withInjected(storage, () => {
    let calls = 0;
    const unsubscribe = subscribeTreeOptions(() => { calls += 1; });
    const writes = storage.writes;
    const removes = storage.removes;

    storage.entries.set(TREE_OPTIONS_STORAGE_KEY, valid(false));
    hydrateTreeOptions();
    assert.deepEqual(treeOptionsSnapshot(), { scrollSelectedIntoView: false }, 'a foreign write restores the preference');
    assert.equal(calls, 1, 'the foreign change publishes once');
    assert.equal(storage.writes, writes, 'a foreign write is never echoed back');
    assert.equal(storage.removes, removes, 'a foreign write is not removed');

    hydrateTreeOptions();
    assert.equal(calls, 1, 're-hydrating the same foreign state stays silent');

    storage.entries.delete(TREE_OPTIONS_STORAGE_KEY);
    hydrateTreeOptions();
    assert.deepEqual(treeOptionsSnapshot(), { scrollSelectedIntoView: true }, 'a clear returns to the default');
    assert.equal(calls, 2, 'the clear publishes once');
    assert.equal(storage.entries.get('unrelated.key'), 'keep', 'other keys are untouched');
    assert.equal(storage.writes, writes, 'a clear is not written back');

    setTreeScrollSelectedIntoView(false);
    assert.equal(storage.writes, writes + 1);
    reloadTreeOptionsForTests();
    assert.deepEqual(treeOptionsSnapshot(), { scrollSelectedIntoView: false }, 'a reload/restart restores the persisted value');
    assert.equal(Object.isFrozen(treeOptionsSnapshot()), true);
    const writesAfterReload = storage.writes;
    hydrateTreeOptions();
    assert.equal(storage.writes, writesAfterReload, 'restart hydration writes nothing');

    setTreeOptionsStorageForTests(storage);
    assert.deepEqual(treeOptionsSnapshot(), { scrollSelectedIntoView: false }, 'the storage-injection hook models a fresh launch');
    unsubscribe();
  });
});

test('reset restores the default and removes the key even when already at the default', () => {
  const storage = memoryStorage({ 'unrelated.key': 'keep' });
  withInjected(storage, () => {
    storage.entries.set(TREE_OPTIONS_STORAGE_KEY, valid(true));
    hydrateTreeOptions();
    assert.deepEqual(treeOptionsSnapshot(), { scrollSelectedIntoView: true });
    let calls = 0;
    const unsubscribe = subscribeTreeOptions(() => { calls += 1; });

    resetTreeOptions();
    assert.equal(storage.removes, 1, 'a stale entry is removed even at the defaults');
    assert.equal(storage.entries.has(TREE_OPTIONS_STORAGE_KEY), false);
    assert.equal(calls, 0, 'reset at the default publishes nothing');

    resetTreeOptions();
    assert.equal(storage.removes, 2, 'a second reset still cleans the key');
    assert.equal(calls, 0);

    setTreeScrollSelectedIntoView(false);
    assert.equal(calls, 1);
    const writes = storage.writes;
    resetTreeOptions();
    assert.deepEqual(treeOptionsSnapshot(), { scrollSelectedIntoView: true }, 'reset restores the default');
    assert.equal(calls, 2, 'reset from a non-default notifies once');
    assert.equal(storage.entries.has(TREE_OPTIONS_STORAGE_KEY), false);
    assert.equal(storage.entries.get('unrelated.key'), 'keep');
    assert.equal(storage.writes, writes, 'reset removes instead of writing');

    resetTreeOptions();
    assert.equal(calls, 2, 'a repeated reset stays silent');
    unsubscribe();
  });
});

test('blocked storage and throwing getter/getItem/setItem/removeItem never throw and keep the session state', () => {
  setTreeOptionsStorageForTests(null);
  const restore = replaceLocalStorage({
    get() { throw new Error('storage blocked'); },
  });
  try {
    setTreeOptionsStorageForTests(undefined);
    assert.deepEqual(treeOptionsSnapshot(), { scrollSelectedIntoView: true });
    assert.doesNotThrow(() => setTreeScrollSelectedIntoView(false));
    assert.equal(treeOptionsSnapshot().scrollSelectedIntoView, false, 'the in-memory change still applies');
    assert.doesNotThrow(() => resetTreeOptions());
    assert.deepEqual(treeOptionsSnapshot(), { scrollSelectedIntoView: true });
  } finally {
    restore();
    setTreeOptionsStorageForTests(null);
  }

  const blockedGet = {
    getItem() { throw new Error('denied'); },
    setItem() {},
    removeItem() {},
  };
  withInjected(blockedGet, () => {
    assert.deepEqual(treeOptionsSnapshot(), { scrollSelectedIntoView: true });
    assert.doesNotThrow(() => setTreeScrollSelectedIntoView(false));
    assert.equal(treeOptionsSnapshot().scrollSelectedIntoView, false);
    assert.doesNotThrow(() => resetTreeOptions());
  });

  const blockedSetStorage = memoryStorage();
  blockedSetStorage.setItem = () => {
    blockedSetStorage.writes += 1;
    throw new Error('quota');
  };
  withInjected(blockedSetStorage, () => {
    let calls = 0;
    const unsubscribe = subscribeTreeOptions(() => { calls += 1; });
    assert.doesNotThrow(() => setTreeScrollSelectedIntoView(false));
    assert.equal(treeOptionsSnapshot().scrollSelectedIntoView, false, 'the session keeps the change when persistence fails');
    assert.equal(calls, 1);
    assert.equal(blockedSetStorage.entries.size, 0);
    unsubscribe();
  });

  const blockedRemove = memoryStorage();
  blockedRemove.removeItem = () => {
    blockedRemove.removes += 1;
    throw new Error('denied');
  };
  withInjected(blockedRemove, () => {
    setTreeScrollSelectedIntoView(false);
    let calls = 0;
    const unsubscribe = subscribeTreeOptions(() => { calls += 1; });
    assert.doesNotThrow(() => resetTreeOptions());
    assert.deepEqual(treeOptionsSnapshot(), { scrollSelectedIntoView: true });
    assert.equal(calls, 1);
    assert.equal(blockedRemove.removes, 1);
    unsubscribe();
  });
});

test('TreeOptionsMenu renders an accessible menu item that toggles the persisted option', async () => {
  const menu = stripComments(await readModule(MENU));
  assert.match(menu, /import \{ useEffect, useRef, useState, useSyncExternalStore \} from 'react';/);
  assert.ok(menu.includes('useSyncExternalStore(subscribeTreeOptions, treeOptionsSnapshot, treeOptionsSnapshot)'));
  assert.ok(menu.includes("import './mechanical-tree-options.css';"));
  assert.ok(menu.includes('<Icon name="settings" size={12} />'));
  assert.ok(menu.includes('<Icon name="check" size={11} />'));

  assert.ok(menu.includes('aria-haspopup="menu"'));
  assert.ok(menu.includes('aria-expanded={open}'));
  assert.ok(menu.includes("title={t('mechanical.tree.options')}"));
  assert.ok(menu.includes("aria-label={t('mechanical.tree.options')}"));
  assert.ok(menu.includes('role="menu"'));
  assert.ok(menu.includes('role="menuitemcheckbox"'));
  assert.ok(menu.includes('aria-checked={options.scrollSelectedIntoView}'));
  assert.ok(menu.includes('data-tree-option="scroll-selected"'));
  assert.ok(menu.includes("t('mechanical.tree.option.scroll_selected')"));
  assert.ok(menu.includes('className={`sw-tree__options-item${options.scrollSelectedIntoView ? \' is-checked\' : \'\'}`}'));
  assert.ok(menu.includes('{open ? ('), 'the menu only renders while open');

  const toggleStart = menu.indexOf('const toggleScrollSelectedIntoView');
  const toggleEnd = menu.indexOf('return (', toggleStart);
  assert.ok(toggleStart > 0 && toggleEnd > toggleStart, 'the toggle handler is present');
  const toggle = menu.slice(toggleStart, toggleEnd);
  assert.ok(toggle.includes('setTreeScrollSelectedIntoView(!options.scrollSelectedIntoView);'), 'the item toggles the shared store');
  assert.ok(toggle.includes('setOpen(false);'), 'toggling closes the menu');

  assert.ok(menu.includes('if (!open) return undefined;'), 'listeners only exist while the menu is open');
  assert.ok(menu.includes("document.addEventListener('pointerdown', dismissOutside, true);"));
  assert.ok(menu.includes("document.addEventListener('keydown', dismissOnEscape, true);"));
  assert.ok(menu.includes("document.removeEventListener('pointerdown', dismissOutside, true);"));
  assert.ok(menu.includes("document.removeEventListener('keydown', dismissOnEscape, true);"));
  assert.ok(menu.includes("event.key !== 'Escape'"));
  assert.ok(menu.includes('root.contains(event.target)'), 'an outside press is judged against the menu root');

  assert.doesNotMatch(menu, /\binvoke\s*\(/);
  assert.doesNotMatch(menu, /cad_[a-z_]+/);
  assert.doesNotMatch(menu, /localStorage|sessionStorage|indexedDB|fetch\(|@tauri-apps/);
  assert.doesNotMatch(menu, /[\u3400-\u4dbf\u4e00-\u9fff]/);
  assert.doesNotMatch(menu, /\b(enum|namespace)\s+[A-Za-z]/);
  for (const match of menu.matchAll(/from '(\.[^']+)'/g)) {
    assert.match(match[1], /\.(ts|tsx)$/, `${match[1]} imports with an explicit extension`);
  }
});

test('MechanicalTree wires the options menu and gates auto-scroll on the preference', async () => {
  const tree = await readModule(TREE);
  const clean = stripComments(tree);

  assert.ok(clean.includes("import { TreeOptionsMenu } from './TreeOptionsMenu.tsx';"));
  assert.ok(clean.includes("import { subscribeTreeOptions, treeOptionsSnapshot } from './tree-options-store.ts';"));
  assert.ok(clean.includes('const treeOptions = useSyncExternalStore(subscribeTreeOptions, treeOptionsSnapshot, treeOptionsSnapshot);'));
  assert.ok(clean.includes('<TreeOptionsMenu />'), 'the tree renders the options menu');
  assert.ok(clean.includes('useSyncExternalStore'), 'the tree subscribes for effect gating');

  const filterStart = clean.indexOf('className="sw-tree__filter"');
  const filterEnd = clean.indexOf('</div>', filterStart);
  const menuAt = clean.indexOf('<TreeOptionsMenu />');
  assert.ok(filterStart > 0 && filterEnd > filterStart, 'the filter row is intact');
  assert.ok(menuAt > filterStart && menuAt < filterEnd, 'the options button lives inside the filter row');

  const start = tree.indexOf('Bring the effective selected row into view');
  const end = tree.indexOf('const rememberRowKey', start);
  assert.ok(start > 0 && end > start, 'the reveal effect is present');
  const reveal = tree.slice(start, end);
  assert.ok(reveal.includes('if (!treeOptions.scrollSelectedIntoView) return;'), 'auto-scroll is gated by the preference');
  assert.ok(reveal.includes("list.querySelectorAll<HTMLElement>('[data-row-key]')"));
  assert.ok(reveal.includes("node.scrollIntoView({ block: 'nearest' });"));
  assert.ok(reveal.includes("if (typeof node.scrollIntoView !== 'function') break;"));
  assert.ok(reveal.includes('if (selectedKey === null) return;'));
  assert.ok(reveal.includes('if (list === null) return;'));
  assert.ok(reveal.includes('}, [selectedKey, treeOptions.scrollSelectedIntoView]);'), 'the effect also reacts to a preference change');
  assert.ok(!reveal.includes('.focus('), 'revealing a row never focuses it');
  assert.ok(!reveal.includes('autoFocus'));

  const commands = [...new Set([...tree.matchAll(/invoke\('([^']+)'/g)].map(match => match[1]))].sort();
  assert.deepEqual(commands, ['cad_command', 'cad_select_entities'], 'the options menu adds no IPC command');
  assert.doesNotMatch(clean, /localStorage|sessionStorage|indexedDB|fetch\(|@tauri-apps/);
});

test('the tree-options stylesheet is mechanical-scoped and positions the menu over the tree', async () => {
  const css = await readModule(CSS);
  const stripped = stripComments(css);
  const selectors = stripped
    .split('}')
    .map(block => block.split('{')[0].trim())
    .filter(Boolean);

  assert.ok(selectors.length > 0, 'the stylesheet has rules');
  for (const selector of selectors) {
    for (const part of selector.split(',')) {
      assert.ok(
        part.trim().startsWith(':root[data-domain="mechanical"]'),
        `${part.trim()} is not scoped to the mechanical domain`,
      );
    }
  }
  assert.match(stripped, /\.sw-tree__options\s*\{[^}]*position:\s*relative;/);
  assert.match(stripped, /\.sw-tree__options-button\s*\{/);
  assert.match(stripped, /\.sw-tree__options-button:focus-visible\s*\{/);
  assert.match(stripped, /\.sw-tree__options-menu\s*\{[^}]*position:\s*absolute;/);
  assert.match(stripped, /\.sw-tree__options-menu\s*\{[^}]*z-index:\s*\d+;/);
  assert.match(stripped, /\.sw-tree__options-item\s*\{/);
  assert.match(stripped, /\.sw-tree__options-item:focus-visible\s*\{/);
  assert.match(stripped, /\.sw-tree__options-item\.is-checked\s+\.sw-tree__options-check\s*\{[^}]*visibility:\s*visible;/);
  assert.doesNotMatch(css, /solidworks|sketchup|revit|autocad|dassault|https?:\/\/|@import|url\(/i);
  assert.doesNotMatch(css, /未实现|pending|宿主|host/i);
});

test('both catalogs carry the tree option keys with paired copy', async () => {
  const [zh, en] = await Promise.all([readCatalog('zh-CN'), readCatalog('en')]);

  assert.deepEqual(Object.keys(zh).sort(), Object.keys(en).sort());
  for (const key of TREE_OPTION_KEYS) {
    assert.equal(typeof zh[key], 'string', `zh-CN is missing ${key}`);
    assert.equal(typeof en[key], 'string', `en is missing ${key}`);
    assert.ok(zh[key].length > 0 && en[key].length > 0, `${key} is empty`);
    for (const value of [zh[key], en[key]]) {
      assert.doesNotMatch(value, /solidworks|sketchup|revit|autocad/i);
      assert.doesNotMatch(value, /未实现|pending|宿主|host|not implemented/i);
    }
  }
  assert.equal(zh['mechanical.tree.options'], '树选项');
  assert.equal(en['mechanical.tree.options'], 'Tree options');
  assert.equal(zh['mechanical.tree.option.scroll_selected'], '滚动到选中项');
  assert.equal(en['mechanical.tree.option.scroll_selected'], 'Scroll selected item into view');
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
  assert.equal(source.split('yacr.mechanical.treeOptions').length - 1, 1, 'only one storage key');
  for (const access of ['storage.getItem(', 'storage.setItem(', 'storage.removeItem(']) {
    assert.equal(source.split(access).length - 1, 1, `one ${access.trim()} call site`);
  }
  assert.equal(source.includes('try {'), true, 'storage accesses are wrapped');
});

test('the touched tree option files stay under the code-file ceiling', async () => {
  const files = [
    ['tree-options-store.ts', await readModule(STORE)],
    ['TreeOptionsMenu.tsx', await readModule(MENU)],
    ['MechanicalTree.tsx', await readModule(TREE)],
    ['mechanical-tree-options.css', await readModule(CSS)],
    ['this suite', await readFile(new URL(import.meta.url), 'utf8')],
  ];
  for (const [name, text] of files) {
    const lines = physicalLines(text);
    assert.ok(lines > 0 && lines <= 1000, `${name} is ${lines} lines`);
  }
});
