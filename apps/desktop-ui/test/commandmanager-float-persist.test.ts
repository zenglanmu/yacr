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
import { DEFAULT, STORE, injected, memoryStorage, payload, physicalLines, replaceLocalStorage, stored, stripComments, withLocalStorage } from "./single-versioned.ts";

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
