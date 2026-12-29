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
import { CSS, MENU, STORE, TREE, TREE_OPTION_KEYS, memoryStorage, physicalLines, replaceLocalStorage, stripComments, valid, withInjected } from "./defaults-live.ts";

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
