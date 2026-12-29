// Split out of `headsup-customize.test.ts` (piece 2) to keep both files within the 500-line gate.
import test, { afterEach, beforeEach } from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { readCatalog, readModule } from './helpers.ts';
import {
  MECHANICAL_HEADSUP_ITEMS,
  headsupEntries,
  headsupOrderedItems,
} from '../src/domains/mechanical/headsup.ts';
import {
  HEADSUP_DEFAULT_ORDER,
  headsupOrderSnapshot,
  moveHeadsUpItem,
  resetHeadsUpOrder,
} from '../src/domains/mechanical/headsup-order-store.ts';
import {
  HEADSUP_HIDDEN_STORAGE_KEY,
  HEADSUP_HIDDEN_STORAGE_VERSION,
  headsupHiddenSnapshot,
  hydrateHeadsUpHidden,
  parseHeadsUpHiddenStorage,
  resetHeadsUpHidden,
  setHeadsUpItemVisible,
  subscribeHeadsUpHidden,
} from '../src/domains/mechanical/headsup-hidden-store.ts';
import {
  headsupVisibleSnapshot,
  resetHeadsUpVisibleState,
  toggleHeadsUpVisible,
} from '../src/domains/mechanical/headsup-visible-store.ts';
import { COMMAND_CATALOG } from '../src/commands/catalog.ts';


const HIDDEN_STORE = 'domains/mechanical/headsup-hidden-store.ts';
const DIALOG = 'domains/mechanical/HeadsUpCustomizeDialog.tsx';
const TOOLBAR = 'domains/mechanical/HeadsUpToolbar.tsx';
const CSS = 'domains/mechanical/mechanical-headsup-customize.css';
const SCOPE = ':root[data-domain="mechanical"]';

const IDS = MECHANICAL_HEADSUP_ITEMS.map(item => item.id);
const FIT = 'mechanical.headsup.fit';
const PREVIOUS = 'mechanical.headsup.previous';
const SECTION = 'mechanical.headsup.section';
const ORIENTATION = 'mechanical.headsup.isometric';
const HIDE_SHOW = 'mechanical.headsup.hide_show';
const VIEW_SETTINGS = 'mechanical.headsup.view_settings';
const ZOOMOUT = 'mechanical.headsup.zoomout';

beforeEach(() => {
  resetHeadsUpOrder();
  resetHeadsUpHidden();
  resetHeadsUpVisibleState();
});

afterEach(() => {
  resetHeadsUpOrder();
  resetHeadsUpHidden();
  resetHeadsUpVisibleState();
});

function physicalLines(text) {
  return text.endsWith('\n') ? text.slice(0, -1).split('\n').length : text.split('\n').length;
}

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

function replaceLocalStorage(descriptor) {
  const previous = Object.getOwnPropertyDescriptor(globalThis, 'localStorage');
  Object.defineProperty(globalThis, 'localStorage', { configurable: true, ...descriptor });
  return () => {
    if (previous === undefined) delete globalThis.localStorage;
    else Object.defineProperty(globalThis, 'localStorage', previous);
  };
}

function withLocalStorage(storage, body) {
  const restore = replaceLocalStorage({ writable: true, value: storage });
  try {
    return body();
  } finally {
    restore();
  }
}

function hiddenArray() {
  return [...headsupHiddenSnapshot().hiddenIds];
}

function visibleIds() {
  const hiddenIds = headsupHiddenSnapshot().hiddenIds;
  return headsupOrderedItems(headsupOrderSnapshot().order)
    .filter(item => !hiddenIds.has(item.id))
    .map(item => item.id);
}

function rules(css) {
  const clean = css.replace(/\/\*[\s\S]*?\*\//g, '');
  const out = [];
  for (const chunk of clean.split('}')) {
    const open = chunk.indexOf('{');
    if (open === -1) continue;
    const selector = chunk.slice(0, open).trim();
    if (selector === '') continue;
    out.push({ selector, body: chunk.slice(open + 1) });
  }
  return out;
}

test('the hidden store defaults to all 13 rows visible and publishes immutable snapshots', () => {
  assert.equal(HEADSUP_HIDDEN_STORAGE_KEY, 'yacr.mechanical.headsupHidden');
  assert.equal(HEADSUP_HIDDEN_STORAGE_VERSION, 1);
  const first = headsupHiddenSnapshot();
  assert.equal(first.hiddenIds.size, 0, 'nothing is hidden by default');
  assert.equal(Object.isFrozen(first), true, 'the published snapshot is frozen');
  assert.equal(headsupHiddenSnapshot(), first, 'an unchanged store keeps its snapshot');
  assert.notEqual(first.hiddenIds, undefined);
});

test('hiding and showing one real row publishes once, persists one versioned key and keeps order', () => {
  const storage = memoryStorage();
  withLocalStorage(storage, () => {
    hydrateHeadsUpHidden();
    assert.deepEqual(storage.writes, [], 'hydrating an empty store writes nothing');

    let calls = 0;
    const unsubscribe = subscribeHeadsUpHidden(() => { calls += 1; });
    assert.equal(setHeadsUpItemVisible(FIT, false), true, 'hiding a real row changes the state');
    assert.equal(calls, 1);
    assert.deepEqual(hiddenArray(), [FIT]);
    assert.equal(storage.writes.length, 1);
    assert.equal(storage.writes[0].key, HEADSUP_HIDDEN_STORAGE_KEY);
    assert.deepEqual(JSON.parse(storage.writes[0].value), {
      version: HEADSUP_HIDDEN_STORAGE_VERSION,
      hidden: [FIT],
    });
    assert.equal(storage.entries.size, 1, 'only the hidden key is written');

    assert.equal(setHeadsUpItemVisible(FIT, false), false, 'repeating hidden is a no-op');
    assert.equal(calls, 1, 'a refused no-op publishes nothing');
    assert.equal(storage.writes.length, 1, 'a refused no-op writes nothing');
    assert.equal(setHeadsUpItemVisible('mechanical.headsup.unknown', false), false, 'unknown ids are refused');
    assert.equal(storage.writes.length, 1);

    assert.equal(setHeadsUpItemVisible(FIT, true), true, 'showing the row changes the state');
    assert.equal(calls, 2);
    assert.deepEqual(hiddenArray(), []);
    assert.deepEqual(JSON.parse(storage.writes[1].value), {
      version: HEADSUP_HIDDEN_STORAGE_VERSION,
      hidden: [],
    });
    assert.equal(setHeadsUpItemVisible(FIT, true), false, 'repeating visible is a no-op');
    assert.equal(calls, 2);

    unsubscribe();
    assert.equal(setHeadsUpItemVisible(PREVIOUS, false), true);
    assert.equal(calls, 2, 'unsubscribed listeners stay silent');

    resetHeadsUpHidden();
    assert.deepEqual(hiddenArray(), [], 'reset returns to the all-visible default');
    assert.deepEqual(storage.removes, [HEADSUP_HIDDEN_STORAGE_KEY], 'reset removes only the hidden key');
    assert.equal(storage.entries.has(HEADSUP_HIDDEN_STORAGE_KEY), false);
  });
});

test('hiding the last visible row is refused without publishing or writing', () => {
  const storage = memoryStorage();
  withLocalStorage(storage, () => {
    resetHeadsUpHidden();
    for (const id of IDS.slice(0, IDS.length - 1)) {
      assert.equal(setHeadsUpItemVisible(id, false), true, `hide ${id}`);
    }
    const beforeSnapshot = headsupHiddenSnapshot();
    const writesBefore = storage.writes.length;
    const last = IDS[IDS.length - 1];
    assert.equal(setHeadsUpItemVisible(last, false), false, 'the last visible row cannot be hidden');
    assert.equal(storage.writes.length, writesBefore, 'the refused hide writes nothing');
    assert.equal(headsupHiddenSnapshot(), beforeSnapshot, 'the refused hide keeps the snapshot');
    assert.equal(visibleIds().length, 1, 'one real row always stays visible');
    assert.deepEqual(visibleIds(), [last]);
    assert.deepEqual(hiddenArray(), IDS.slice(0, IDS.length - 1));
  });
});

test('unknown and duplicate stored ids are ignored and the payload is canonicalised', () => {
  assert.deepEqual(
    parseHeadsUpHiddenStorage(JSON.stringify({ version: 1, hidden: ['unknown', ZOOMOUT, ZOOMOUT, FIT] })),
    [FIT, ZOOMOUT],
    'unknown and duplicate ids are dropped and real ids follow registered order',
  );
  assert.deepEqual(parseHeadsUpHiddenStorage(JSON.stringify({ version: 1, hidden: [FIT] })), [FIT]);
  assert.equal(parseHeadsUpHiddenStorage(null), null);
  assert.equal(parseHeadsUpHiddenStorage('null'), null);
});

test('bad JSON, wrong versions, wrong shapes and an all-hidden payload fall back to all visible', () => {
  const allHidden = JSON.stringify({ version: 1, hidden: [...IDS] });
  const rawCases = [
    '',
    'not json',
    '{',
    'null',
    '[]',
    '"fit"',
    JSON.stringify({ hidden: [FIT] }),
    JSON.stringify({ version: 0, hidden: [FIT] }),
    JSON.stringify({ version: 2, hidden: [FIT] }),
    JSON.stringify({ version: '1', hidden: [FIT] }),
    JSON.stringify({ version: 1 }),
    JSON.stringify({ version: 1, hidden: 'fit' }),
    JSON.stringify({ version: 1, hidden: null }),
    allHidden,
    JSON.stringify({ version: 1, hidden: [...IDS, 'unknown'] }),
  ];
  for (const raw of rawCases) {
    resetHeadsUpHidden();
    setHeadsUpItemVisible(FIT, false);
    const storage = memoryStorage({ [HEADSUP_HIDDEN_STORAGE_KEY]: raw });
    withLocalStorage(storage, () => {
      hydrateHeadsUpHidden();
      assert.deepEqual(hiddenArray(), [], `${raw}: invalid payload defaults to all visible`);
      assert.equal(storage.writes.length, 0, `${raw}: invalid payload is never rewritten`);
      assert.equal(storage.removes.length, 0, `${raw}: invalid payload is never removed`);
    });
  }
  assert.equal(parseHeadsUpHiddenStorage(allHidden), null);
  assert.equal(parseHeadsUpHiddenStorage('bad'), null);
});

test('a fresh launch hydrates the stored hidden rows without writing and a restart sees them again', () => {
  const storage = memoryStorage();
  withLocalStorage(storage, () => {
    setHeadsUpItemVisible(FIT, false);
    setHeadsUpItemVisible(ZOOMOUT, false);
    const persisted = storage.entries.get(HEADSUP_HIDDEN_STORAGE_KEY);
    assert.deepEqual(JSON.parse(persisted), {
      version: HEADSUP_HIDDEN_STORAGE_VERSION,
      hidden: [FIT, ZOOMOUT],
    });

    resetHeadsUpHidden();
    assert.deepEqual(hiddenArray(), [], 'reset drops the in-memory choice');
    assert.equal(storage.entries.has(HEADSUP_HIDDEN_STORAGE_KEY), false);

    storage.setItem(HEADSUP_HIDDEN_STORAGE_KEY, persisted);
    const writesBefore = storage.writes.length;
    hydrateHeadsUpHidden();
    assert.deepEqual(hiddenArray(), [FIT, ZOOMOUT], 'restart hydrates the stored hidden rows');
    assert.equal(storage.writes.length, writesBefore, 'hydrate never rewrites a valid payload');
  });
});

test('blocked or throwing storage keeps the in-memory hidden state and never throws', () => {
  const restoreGetter = replaceLocalStorage({
    get() {
      throw new Error('storage blocked');
    },
  });
  try {
    resetHeadsUpHidden();
    hydrateHeadsUpHidden();
    assert.deepEqual(hiddenArray(), [], 'a blocked property hydrates to all visible');
    assert.equal(setHeadsUpItemVisible(FIT, false), true, 'the in-memory change still applies');
    assert.deepEqual(hiddenArray(), [FIT]);
    resetHeadsUpHidden();
    assert.deepEqual(hiddenArray(), [], 'reset still restores the in-memory default');
  } finally {
    restoreGetter();
  }

  const throwing = {
    getItem() { throw new Error('get denied'); },
    setItem() { throw new Error('set denied'); },
    removeItem() { throw new Error('remove denied'); },
  };
  withLocalStorage(throwing, () => {
    hydrateHeadsUpHidden();
    assert.doesNotThrow(() => hydrateHeadsUpHidden());
    assert.equal(setHeadsUpItemVisible(FIT, false), true);
    assert.deepEqual(hiddenArray(), [FIT], 'throwing setItem keeps the in-memory hidden row');
    assert.doesNotThrow(() => resetHeadsUpHidden());
    assert.deepEqual(hiddenArray(), []);
  });
});

test('the hidden store is one versioned key with no command, IPC, React or DOM', async () => {
  const source = await readModule(HIDDEN_STORE);
  for (const name of [
    'headsupHiddenSnapshot',
    'subscribeHeadsUpHidden',
    'hydrateHeadsUpHidden',
    'setHeadsUpItemVisible',
    'resetHeadsUpHidden',
    'parseHeadsUpHiddenStorage',
  ]) {
    assert.ok(source.includes(`export function ${name}`), `the store exports ${name}`);
  }
  assert.ok(source.includes("localStorage"), 'the store reads the browser preference');
  assert.ok(source.includes('storage.getItem(HEADSUP_HIDDEN_STORAGE_KEY)'), 'reads use the one key');
  assert.ok(source.includes('storage.removeItem(HEADSUP_HIDDEN_STORAGE_KEY)'), 'reset clears the same key');
  assert.ok(source.includes('version: HEADSUP_HIDDEN_STORAGE_VERSION'), 'the payload carries the version');
  assert.deepEqual(
    [...new Set(source.match(/yacr\.[A-Za-z0-9._-]+/g) ?? [])],
    [HEADSUP_HIDDEN_STORAGE_KEY],
    'the hidden store names no other key',
  );
  for (const banned of [
    'invoke(',
    '@tauri-apps',
    'sessionStorage',
    'indexedDB',
    "'cad_command'",
    '"cad_command"',
    'queueCadCommand',
    'fetch(',
    'storage.clear(',
    'storage.key(',
    "from 'react'",
    "from 'react-dom'",
    'document.',
    'window.',
    'useState',
  ]) {
    assert.equal(source.includes(banned), false, `the hidden store must not add ${banned}`);
  }
  assert.ok(source.includes('try {'), 'every storage access is guarded');
  assert.ok(source.includes('catch {'), 'blocked storage is swallowed, not thrown');
  assert.equal(/[\u3400-\u9fff\uf900-\ufaff]/.test(source), false, 'no hardcoded CJK');
  assert.ok(physicalLines(source) <= 1000, 'the store stays under the code-file ceiling');
});

test('the dialog is a portalled modal that lists real rows in order with real labels, glyphs and checkboxes', async () => {
  const source = await readModule(DIALOG);
  assert.match(
    source,
    /import \{[\s\S]*?\bheadsupOrderedItems\b[\s\S]*?\} from '\.\/headsup\.ts';/,
  );
  assert.match(
    source,
    /import \{[\s\S]*?\bheadsupOrderSnapshot\b[\s\S]*?\bsubscribeHeadsUpOrder\b[\s\S]*?\} from '\.\/headsup-order-store\.ts';/,
  );
  assert.match(
    source,
    /import \{[\s\S]*?\bheadsupHiddenSnapshot\b[\s\S]*?\bsetHeadsUpItemVisible\b[\s\S]*?\bsubscribeHeadsUpHidden\b[\s\S]*?\} from '\.\/headsup-hidden-store\.ts';/,
  );
  assert.ok(source.includes('export function HeadsUpCustomizeDialog({ onClose }: HeadsUpCustomizeDialogProps)'));
  assert.ok(source.includes('role="dialog"'));
  assert.ok(source.includes('aria-modal="true"'));
  assert.ok(source.includes('aria-labelledby="headsup-customize-title"'));
  assert.ok(source.includes('id="headsup-customize-title"'));
  assert.ok(source.includes("t('mechanical.headsup.customize_title')"));
  assert.ok(source.includes("label={t('layers.close')}"));
  assert.ok(source.includes('tabIndex={-1}'));
  assert.ok(source.includes('data-testid="headsup-customize-dialog"'));
  assert.ok(source.includes("import { createPortal } from 'react-dom'"));
  assert.ok(source.includes('document.body'));

  assert.ok(source.includes('const orderedItems = headsupOrderedItems(orderSnapshot.order);'));
  assert.ok(source.includes('orderedItems.map(item => {'));
  assert.ok(source.includes('const checked = !hiddenIds.has(item.id);'));
  assert.ok(source.includes('const disabled = checked && visibleCount <= 1;'));
  assert.ok(source.includes('type="checkbox"'));
  assert.ok(source.includes('checked={checked}'));
  assert.ok(source.includes('disabled={disabled}'));
  assert.ok(source.includes('setHeadsUpItemVisible(item.id, event.target.checked);'));
  assert.ok(source.includes('htmlFor={checkboxId}'));
  assert.ok(source.includes('id={checkboxId}'));
  assert.ok(source.includes('t(item.labelKey)'));
  assert.ok(source.includes('<Icon name={item.icon} size={15}'));
  assert.ok(source.includes('draggable={isHidden}'), 'hidden rows are drag sources for drag-in');
  assert.ok(source.includes('const isHidden = !checked;'), 'only hidden rows are draggable');
  assert.equal(source.includes('moveHeadsUpItem'), false, 'the dialog does not reorder rows');
  assert.equal(source.includes('runCommand'), false, 'the dialog runs no command');
  assert.equal(source.includes('localStorage'), false, 'the dialog reads no storage directly');

  // Focus enters the dialog, Escape/backdrop/close dismiss it, and focus is
  // restored to the opener while that element is still connected.
  assert.ok(source.includes('previousFocus.current = document.activeElement;'));
  assert.ok(source.includes('dialogRef.current?.focus?.({ preventScroll: true });'));
  assert.ok(source.includes('if (previous instanceof HTMLElement && previous.isConnected) previous.focus({ preventScroll: true });'));
  assert.ok(source.includes("if (event.key !== 'Escape' || event.isComposing) return;"));
  assert.ok(source.includes("window.addEventListener('keydown', onKeyDown, true);"));
  assert.ok(source.includes('onPointerDown={event => { if (event.target === event.currentTarget) onClose(); }}'));

  assert.equal(/[\u3400-\u9fff\uf900-\ufaff]/.test(source), false, 'no hardcoded CJK');
  for (const banned of ['invoke(', '@tauri-apps', "'cad_command'", '"cad_command"', 'queueCadCommand', 'fetch(']) {
    assert.equal(source.includes(banned), false, `the dialog must not add ${banned}`);
  }
  assert.ok(physicalLines(source) <= 1000, 'the dialog stays under the code-file ceiling');
});
export { CSS, DIALOG, FIT, HIDDEN_STORE, HIDE_SHOW, IDS, ORIENTATION, PREVIOUS, SCOPE, SECTION, TOOLBAR, VIEW_SETTINGS, ZOOMOUT, hiddenArray, memoryStorage, physicalLines, replaceLocalStorage, rules, visibleIds, withLocalStorage };
