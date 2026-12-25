// CommandManager float/dock: a locked floating band still clamps on window
// resize.
//
// The store, geometry and catalogs are imported directly. The React band wiring
// is a source-level contract because the Node runner has no JSX loader. Locking
// keeps blocking float/dock and manual drag/keyboard movement; it no longer
// disables the automatic viewport clamp. No CAD command, IPC, new storage key,
// i18n key, CSS rule or window listener is added by this round.
import test, { afterEach, beforeEach } from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { readCatalog, readModule } from './helpers.ts';
import { resizeRibbonFloatPosition } from '../src/domains/ui/ribbon-float-drag.ts';
import {
  RIBBON_FLOAT_STORAGE_KEY,
  resetRibbonFloat,
  ribbonFloatSnapshot,
  setRibbonFloat,
  setRibbonFloatClampedPosition,
  setRibbonFloatLock,
  setRibbonFloatPosition,
  setRibbonFloatStorageForTests,
  subscribeRibbonFloat,
  toggleRibbonFloat,
} from '../src/domains/ui/ribbon-float-store.ts';

const BAND = 'domains/ui/DomainRibbonBand.tsx';
const STORE = 'domains/ui/ribbon-float-store.ts';
const DRAG = 'domains/ui/ribbon-float-drag.ts';
const CSS = 'domains/ui/commandmanager-float.css';

beforeEach(() => resetRibbonFloat());
afterEach(() => {
  setRibbonFloatStorageForTests(undefined);
  resetRibbonFloat();
});

function memoryStorage(initial = {}) {
  const entries = new Map(Object.entries(initial));
  const storage = {
    entries,
    writes: [],
    getItem: key => (entries.has(key) ? entries.get(key) : null),
    setItem: (key, value) => {
      storage.writes.push([key, String(value)]);
      entries.set(key, String(value));
    },
    removeItem: key => {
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

test('a locked floating band clamps on resize, publishes the new position once and keeps both flags', () => {
  setRibbonFloat(true);
  setRibbonFloatPosition(300, 300);
  setRibbonFloatLock(true);
  const before = ribbonFloatSnapshot();
  let calls = 0;
  const unsubscribe = subscribeRibbonFloat(() => { calls += 1; });

  const next = resizeRibbonFloatPosition(
    before.position,
    { width: 800, height: 600 },
    { width: 720, height: 400 },
  );
  assert.deepEqual(next, { x: 80, y: 200 }, 'the resize helper returns the pulled-back origin');
  setRibbonFloatClampedPosition(next.x, next.y);

  assert.equal(calls, 1, 'a locked resize clamp publishes once');
  assert.deepEqual(ribbonFloatSnapshot(), {
    floating: true,
    locked: true,
    position: { x: 80, y: 200 },
  });
  assert.equal(ribbonFloatSnapshot().floating, before.floating, 'resize keeps the floating flag');
  assert.equal(ribbonFloatSnapshot().locked, before.locked, 'resize keeps the locked flag');
  assert.equal(Object.isFrozen(ribbonFloatSnapshot()), true);
  assert.equal(Object.isFrozen(ribbonFloatSnapshot().position), true);
  assert.deepEqual(before.position, { x: 300, y: 300 }, 'the previous snapshot is not mutated');
  const clamped = ribbonFloatSnapshot();

  setRibbonFloatClampedPosition(80, 200);
  assert.equal(calls, 1, 'a repeated clamp publishes nothing');
  assert.equal(ribbonFloatSnapshot(), clamped, 'the repeated clamp keeps the same snapshot');

  setRibbonFloatPosition(300, 300);
  assert.equal(calls, 1, 'ordinary locked position writes remain no-ops');
  assert.deepEqual(ribbonFloatSnapshot().position, { x: 80, y: 200 });

  toggleRibbonFloat();
  setRibbonFloat(false);
  assert.equal(calls, 1, 'float/dock remains locked');
  assert.equal(ribbonFloatSnapshot().floating, true, 'a locked floating band cannot dock');

  setRibbonFloatLock(false);
  assert.equal(ribbonFloatSnapshot().locked, false, 'unlocking still works');
  assert.equal(ribbonFloatSnapshot().floating, true, 'unlocking keeps the floating state');
  assert.deepEqual(ribbonFloatSnapshot().position, { x: 80, y: 200 }, 'unlocking keeps the clamped position');
  unsubscribe();
});

test('a docked band ignores the clamp write, and the clamp write ignores non-finite coordinates', () => {
  let calls = 0;
  const unsubscribe = subscribeRibbonFloat(() => { calls += 1; });
  const docked = ribbonFloatSnapshot();
  assert.equal(docked.floating, false, 'the store starts docked');

  setRibbonFloatClampedPosition(12, 34);
  assert.equal(calls, 0, 'a docked band publishes nothing');
  assert.equal(ribbonFloatSnapshot(), docked, 'a docked band keeps its snapshot');

  setRibbonFloat(true);
  assert.equal(calls, 1);
  setRibbonFloatClampedPosition(Number.NaN, 10);
  setRibbonFloatClampedPosition(10, Number.POSITIVE_INFINITY);
  assert.equal(calls, 1, 'non-finite clamp coordinates are ignored');
  assert.deepEqual(ribbonFloatSnapshot().position, { x: 24, y: 120 }, 'the default position is untouched');
  unsubscribe();
});

test('a locked resize clamp writes only the existing versioned key and repeated clamps do not write again', () => {
  const storage = memoryStorage({
    [RIBBON_FLOAT_STORAGE_KEY]: JSON.stringify({
      version: 1,
      floating: true,
      locked: true,
      position: { x: 300, y: 300 },
    }),
  });
  setRibbonFloatStorageForTests(storage);
  assert.deepEqual(ribbonFloatSnapshot(), {
    floating: true,
    locked: true,
    position: { x: 300, y: 300 },
  });
  let calls = 0;
  const unsubscribe = subscribeRibbonFloat(() => { calls += 1; });

  setRibbonFloatClampedPosition(80, 200);
  assert.equal(calls, 1, 'the locked clamp publishes once');
  assert.equal(storage.writes.length, 1, 'the locked clamp writes once');
  assert.equal(storage.writes[0][0], RIBBON_FLOAT_STORAGE_KEY, 'the existing key is used');
  assert.deepEqual(JSON.parse(storage.writes[0][1]), {
    version: 1,
    floating: true,
    locked: true,
    position: { x: 80, y: 200 },
  }, 'the persisted payload keeps floating/locked and carries the clamped position');
  assert.equal(storage.entries.size, 1, 'no second storage key is created');

  setRibbonFloatClampedPosition(80, 200);
  assert.equal(calls, 1, 'a repeated locked clamp publishes nothing');
  assert.equal(storage.writes.length, 1, 'a repeated locked clamp writes nothing');
  unsubscribe();
});

test('the band resize effect is floating/document gated, ignores the lock, uses the real root/viewport and clamp-only write', async () => {
  const source = await readModule(BAND);
  assert.ok(source.includes('setRibbonFloatClampedPosition,'), 'the band imports the clamp-only write');
  const effect = between(source, '// Keep a floating band inside the viewport', 'const customizeDialog');

  const guard = 'if (!floating || !shell.documentOpen) return undefined;';
  assert.ok(effect.includes(guard), 'resize is gated by floating and an open document, not the lock');
  assert.equal(effect.includes('ribbonFloat.locked'), false, 'the resize effect does not consult the lock');
  for (const token of [
    'const onResize = () => {',
    'ribbonFloatSnapshot().position,',
    'rootRef.current?.getBoundingClientRect()',
    'resizeRibbonFloatPosition(',
    '{ width: window.innerWidth, height: window.innerHeight },',
    '{ width: bandRect?.width ?? 0, height: bandRect?.height ?? 0 },',
    'if (next !== null) setRibbonFloatClampedPosition(next.x, next.y);',
    "window.addEventListener('resize', onResize);",
    "return () => window.removeEventListener('resize', onResize);",
    '}, [floating, shell.documentOpen]);',
  ]) {
    assert.ok(effect.includes(token), `the resize effect provides ${token}`);
  }
  assert.equal(effect.includes('setRibbonFloatPosition'), false, 'resize uses the clamp-only write');
  assert.equal(effect.includes('setRibbonFloatLock'), false, 'resize never changes the lock');
  assert.equal(effect.includes('toggleRibbonFloat'), false, 'resize never changes the floating flag');
  assert.equal(effect.includes('setRibbonFloat('), false, 'resize never sets the floating flag');
  assert.ok(
    effect.indexOf(guard) < effect.indexOf("window.addEventListener('resize', onResize);"),
    'docked and document-less bands return before registering the listener',
  );
  assert.ok(
    effect.indexOf('resizeRibbonFloatPosition(') < effect.indexOf('setRibbonFloatClampedPosition('),
    'the helper decides whether the position really changed before writing',
  );
  assert.ok(
    effect.indexOf("window.addEventListener('resize', onResize);") < effect.indexOf("return () => window.removeEventListener('resize', onResize);"),
    'the listener is registered before its cleanup is returned',
  );
  for (const token of [
    'setInterval',
    'setTimeout',
    'requestAnimationFrame',
    'setActiveId',
    'queueCadCommand',
    'dragRibbonFloatPosition',
    'keyboardRibbonFloatPosition',
  ]) {
    assert.equal(effect.includes(token), false, `the resize effect must not use ${token}`);
  }
});

test('locking still blocks manual drag, keyboard move and float/dock while resize clamps', async () => {
  const source = await readModule(BAND);
  assert.ok(source.includes('{floating && !ribbonFloat.locked ? ('), 'the move handle renders only while floating and unlocked');
  assert.ok(
    source.includes('if (event.button !== 0 || !floating || ribbonFloat.locked) return;'),
    'a locked band ignores drag start',
  );
  assert.ok(source.includes('if (!floating || ribbonFloat.locked) {'), 'a locked band ends an in-flight drag');
  assert.ok(source.includes('if (!floating || ribbonFloat.locked) return;'), 'a locked band ignores arrow/Home keys');
  assert.ok(
    source.includes('if (item.enabled && !ribbonFloat.locked) toggleRibbonFloat();'),
    'the float/dock menu row stays disabled while locked',
  );

  const handler = between(source, 'const keyRibbonFloatMove', '// One tab strip');
  assert.ok(
    handler.indexOf('if (!floating || ribbonFloat.locked) return;') < handler.indexOf('keyboardRibbonFloatPosition('),
    'the keyboard move guard is the existing one and runs before the move helper',
  );
});

test('the band keeps exactly one keydown, one resize and one storage window listener', async () => {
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
});

test('the locked resize clamp adds no command, IPC, storage key, i18n or CSS surface', async () => {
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

  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  assert.deepEqual(Object.keys(zh).sort(), Object.keys(en).sort(), 'both catalogs keep the same key set');
  assert.equal(zh['ribbon.move_commandmanager'], '移动 CommandManager');
  assert.equal(en['ribbon.move_commandmanager'], 'Move CommandManager');
  assert.equal(RIBBON_FLOAT_STORAGE_KEY, 'yacr.mechanical.ribbonFloat');

  const css = await readModule(CSS);
  assert.ok(css.includes('ribbon-float-handle:focus-visible'), 'the existing float focus ring is kept');
});

test('the resize-lock suite and touched modules stay within the file-size gate', async () => {
  const files = [
    ['DomainRibbonBand.tsx', await readModule(BAND)],
    ['ribbon-float-store.ts', await readModule(STORE)],
    ['ribbon-float-drag.ts', await readModule(DRAG)],
    ['commandmanager-float.css', await readModule(CSS)],
    ['this suite', await readFile(new URL(import.meta.url), 'utf8')],
    ['commandmanager-float.test.ts', await readFile(new URL('./commandmanager-float.test.ts', import.meta.url), 'utf8')],
    ['commandmanager-float-keyboard.test.ts', await readFile(new URL('./commandmanager-float-keyboard.test.ts', import.meta.url), 'utf8')],
    ['commandmanager-float-initial-clamp.test.ts', await readFile(new URL('./commandmanager-float-initial-clamp.test.ts', import.meta.url), 'utf8')],
    ['commandmanager-float-persist.test.ts', await readFile(new URL('./commandmanager-float-persist.test.ts', import.meta.url), 'utf8')],
    ['commandmanager-float-storage-sync.test.ts', await readFile(new URL('./commandmanager-float-storage-sync.test.ts', import.meta.url), 'utf8')],
  ];
  for (const [label, text] of files) {
    const lines = physicalLines(text);
    assert.ok(lines > 0 && lines <= 1000, `${label} has ${lines} lines`);
  }
});
