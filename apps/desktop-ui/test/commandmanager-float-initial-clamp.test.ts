// CommandManager float/dock: initial/mount viewport clamp for a restored
// floating position, including a locked one.
//
// The geometry and store are pure modules imported directly. The React band
// wiring is a source-level contract because the Node runner has no JSX loader.
// This round adds no command, IPC, storage key, i18n key or window listener.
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
  subscribeRibbonFloat,
  toggleRibbonFloat,
} from '../src/domains/ui/ribbon-float-store.ts';

const BAND = 'domains/ui/DomainRibbonBand.tsx';
const STORE = 'domains/ui/ribbon-float-store.ts';
const DRAG = 'domains/ui/ribbon-float-drag.ts';
const CSS = 'domains/ui/commandmanager-float.css';
const VIEWPORT = { width: 1024, height: 768 };
const BAND_SIZE = { width: 720, height: 400 };

beforeEach(() => resetRibbonFloat());
afterEach(() => resetRibbonFloat());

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

test('a restored off-screen floating origin is clamped with the measured band size', () => {
  assert.deepEqual(
    resizeRibbonFloatPosition({ x: -5, y: 9999 }, VIEWPORT, BAND_SIZE),
    { x: 0, y: 368 },
    'both axes are pulled into the viewport',
  );
  assert.deepEqual(
    resizeRibbonFloatPosition({ x: 24, y: 120 }, VIEWPORT, BAND_SIZE),
    null,
    'an already visible origin needs no write',
  );
});

test('the clamp write moves a floating position while locked and preserves both flags', () => {
  toggleRibbonFloat();
  setRibbonFloatPosition(-5, 9999);
  setRibbonFloatLock(true);
  let calls = 0;
  const unsubscribe = subscribeRibbonFloat(() => { calls += 1; });

  setRibbonFloatClampedPosition(0, 368);
  assert.equal(calls, 1, 'a real clamp publishes once');
  assert.deepEqual(ribbonFloatSnapshot(), {
    floating: true,
    locked: true,
    position: { x: 0, y: 368 },
  });
  assert.equal(Object.isFrozen(ribbonFloatSnapshot()), true);
  assert.equal(Object.isFrozen(ribbonFloatSnapshot().position), true);
  const clamped = ribbonFloatSnapshot();

  setRibbonFloatClampedPosition(0, 368);
  assert.equal(calls, 1, 'a repeated clamp is a no-op');
  assert.equal(ribbonFloatSnapshot(), clamped, 'the snapshot stays referentially stable');
  for (const [x, y] of [
    [Number.NaN, 10],
    [10, Number.POSITIVE_INFINITY],
  ]) {
    setRibbonFloatClampedPosition(x, y);
  }
  assert.equal(calls, 1, 'non-finite clamp coordinates are ignored');

  setRibbonFloatPosition(50, 50);
  assert.equal(calls, 1, 'ordinary locked position writes remain no-ops');
  assert.deepEqual(ribbonFloatSnapshot().position, { x: 0, y: 368 });

  setRibbonFloatLock(false);
  setRibbonFloat(false);
  const docked = ribbonFloatSnapshot();
  setRibbonFloatClampedPosition(12, 34);
  assert.equal(ribbonFloatSnapshot(), docked, 'a docked band ignores the clamp write');
  assert.deepEqual(ribbonFloatSnapshot().position, { x: 0, y: 368 });
  unsubscribe();
});

test('the initial clamp effect is floating-only, gated by a measurable root and document, and changes only the position', async () => {
  const source = await readModule(BAND);
  assert.ok(source.includes('setRibbonFloatClampedPosition,'), 'the band imports the clamp write');

  const effect = between(source, '// First float/mount:', '// Keep a floating band inside the viewport');
  for (const token of [
    'if (!floating || !shell.documentOpen) return;',
    'const root = rootRef.current;',
    'if (root === null) return;',
    'const bandRect = root.getBoundingClientRect();',
    'if (bandRect.width <= 0 || bandRect.height <= 0) return;',
    'const viewport = { width: window.innerWidth, height: window.innerHeight };',
    'if (viewport.width <= 0 || viewport.height <= 0) return;',
    'resizeRibbonFloatPosition(',
    '{ width: bandRect.width, height: bandRect.height },',
    'if (next !== null) setRibbonFloatClampedPosition(next.x, next.y);',
    '}, [floating, shell.documentOpen, ribbonFloat.position.x, ribbonFloat.position.y]);',
  ]) {
    assert.ok(effect.includes(token), `the initial clamp effect provides ${token}`);
  }
  assert.equal(effect.includes('ribbonFloat.locked'), false, 'the clamp runs regardless of the lock');
  assert.equal(effect.includes('setRibbonFloatPosition'), false, 'the clamp uses the clamp-only write');
  assert.equal(effect.includes('setRibbonFloatLock'), false, 'the clamp never changes the lock flag');
  assert.equal(effect.includes('toggleRibbonFloat'), false, 'the clamp never changes the floating flag');
  assert.equal(effect.includes('setRibbonFloat('), false, 'the clamp never sets the floating flag');
  for (const token of [
    'addEventListener',
    'setInterval',
    'setTimeout',
    'requestAnimationFrame',
    'setActiveId',
    'queueCadCommand',
    'dragRibbonFloatPosition',
    'keyboardRibbonFloatPosition',
  ]) {
    assert.equal(effect.includes(token), false, `the initial clamp effect must not use ${token}`);
  }
  assert.ok(
    effect.indexOf('if (!floating || !shell.documentOpen) return;') < effect.indexOf('const root = rootRef.current;'),
    'docked and document-less bands return before measuring',
  );
  assert.ok(
    effect.indexOf('resizeRibbonFloatPosition(') < effect.indexOf('setRibbonFloatClampedPosition('),
    'the helper decides whether the position really changed before writing',
  );
});

test('the store clamp write only accepts floating positions and leaves lock/floating untouched', async () => {
  const source = await readModule(STORE);
  const fn = between(
    source,
    'export function setRibbonFloatClampedPosition(x: number, y: number): void {',
    'export function resetRibbonFloat',
  );
  assert.ok(fn.includes('if (!snapshot.floating) return;'), 'docked bands ignore the clamp write');
  assert.ok(fn.includes('if (!Number.isFinite(x) || !Number.isFinite(y)) return;'));
  assert.ok(fn.includes('if (snapshot.position.x === x && snapshot.position.y === y) return;'));
  assert.equal(fn.includes('snapshot.locked'), false, 'the lock does not gate the clamp write');
  assert.equal(fn.includes('toggleRibbonFloat'), false);
  assert.equal(fn.includes('setRibbonFloatLock'), false);
  assert.ok(fn.includes('commit({ ...snapshot, position: Object.freeze({ x, y }) });'), 'only the position changes');
  assert.deepEqual(
    (source.match(/['"]yacr\.[^'"]*['"]/g) ?? []),
    ["'yacr.mechanical.ribbonFloat'"],
    'the store still references only its one storage key',
  );
});

test('window listeners stay exactly the tab chord, floating resize clamp and storage sync', async () => {
  const source = await readModule(BAND);
  assert.equal((source.match(/window\.addEventListener/g) ?? []).length, 3);
  assert.equal((source.match(/window\.removeEventListener/g) ?? []).length, 3);
  assert.equal((source.match(/window\.addEventListener\(\s*['"]keydown['"]/g) ?? []).length, 1);
  assert.equal((source.match(/window\.addEventListener\(\s*['"]resize['"]/g) ?? []).length, 1);
  assert.equal((source.match(/window\.addEventListener\(\s*['"]storage['"]/g) ?? []).length, 1);

  const resizeEffect = between(source, '// Keep a floating band inside the viewport', 'const customizeDialog');
  assert.ok(
    resizeEffect.includes('if (!floating || !shell.documentOpen) return undefined;'),
    'resize requires floating and a document, not an unlocked band',
  );
  assert.equal(resizeEffect.includes('ribbonFloat.locked'), false, 'resize does not depend on the lock');
  assert.ok(resizeEffect.includes("window.addEventListener('resize', onResize);"));
  assert.ok(resizeEffect.includes("return () => window.removeEventListener('resize', onResize);"));
  assert.ok(
    resizeEffect.includes('if (next !== null) setRibbonFloatClampedPosition(next.x, next.y);'),
    'resize uses the clamp-only write so a locked floating band stays reachable',
  );
  assert.equal(resizeEffect.includes('setRibbonFloatPosition'), false, 'resize does not use the lock-gated position write');
});

test('the round adds no command, IPC, storage or i18n and keeps the existing drag/keyboard/persist/menu wiring', async () => {
  const source = await readModule(BAND);
  for (const token of ['invoke(', 'queueCadCommand', 'localStorage', 'sessionStorage', 'indexedDB', 'cad_command', 'fetch(', '@tauri-apps']) {
    assert.equal(source.includes(token), false, `the band must not add ${token}`);
  }
  for (const token of [
    'const startRibbonFloatDrag',
    'const keyRibbonFloatMove',
    'dragRibbonFloatPosition(',
    'keyboardRibbonFloatPosition(',
    'withRibbonFloatItem([',
    'if (!floating || ribbonFloat.locked) return;',
    'if (next !== null) setRibbonFloatClampedPosition(next.x, next.y);',
  ]) {
    assert.ok(source.includes(token), `existing wiring is retained: ${token}`);
  }

  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  assert.deepEqual(Object.keys(zh).sort(), Object.keys(en).sort(), 'both catalogs keep the same key set');
  assert.equal(zh['ribbon.move_commandmanager'], '移动 CommandManager');
  assert.equal(en['ribbon.move_commandmanager'], 'Move CommandManager');
  assert.equal(RIBBON_FLOAT_STORAGE_KEY, 'yacr.mechanical.ribbonFloat');

  const css = await readModule(CSS);
  assert.ok(css.includes('ribbon-float-handle:focus-visible'), 'the existing focus ring is kept');
});

test('the initial-clamp suite and touched modules stay within the file-size gate', async () => {
  const files = [
    ['DomainRibbonBand.tsx', await readModule(BAND)],
    ['ribbon-float-store.ts', await readModule(STORE)],
    ['ribbon-float-drag.ts', await readModule(DRAG)],
    ['commandmanager-float.css', await readModule(CSS)],
    ['this suite', await readFile(new URL(import.meta.url), 'utf8')],
    ['commandmanager-float.test.ts', await readFile(new URL('./commandmanager-float.test.ts', import.meta.url), 'utf8')],
    ['commandmanager-float-keyboard.test.ts', await readFile(new URL('./commandmanager-float-keyboard.test.ts', import.meta.url), 'utf8')],
    ['commandmanager-float-persist.test.ts', await readFile(new URL('./commandmanager-float-persist.test.ts', import.meta.url), 'utf8')],
  ];
  for (const [label, text] of files) {
    const lines = physicalLines(text);
    assert.ok(lines > 0 && lines <= 1000, `${label} has ${lines} lines`);
  }
});
