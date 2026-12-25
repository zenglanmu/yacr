// CommandManager float/dock: keyboard movement on the real move handle and the
// floating window-resize clamp.
//
// The step/clamp arithmetic is a pure module imported directly. The React band
// wiring is a source-level contract because the Node runner has no JSX loader.
// No CAD command, IPC, storage key, i18n key or window keydown listener is
// added by this feature; the window listeners are the tab chord, the resize
// clamp and the float-preference storage sync.
import test, { afterEach, beforeEach } from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { readCatalog, readModule } from './helpers.ts';
import {
  RIBBON_FLOAT_HOME_POSITION,
  RIBBON_FLOAT_KEY_FAST_STEP,
  RIBBON_FLOAT_KEY_STEP,
  keyboardRibbonFloatPosition,
  resizeRibbonFloatPosition,
} from '../src/domains/ui/ribbon-float-drag.ts';
import {
  resetRibbonFloat,
  ribbonFloatSnapshot,
  setRibbonFloat,
  setRibbonFloatLock,
  setRibbonFloatPosition,
} from '../src/domains/ui/ribbon-float-store.ts';

const BAND = 'domains/ui/DomainRibbonBand.tsx';
const DRAG = 'domains/ui/ribbon-float-drag.ts';
const STORE = 'domains/ui/ribbon-float-store.ts';
const CSS = 'domains/ui/commandmanager-float.css';
const VIEWPORT = { width: 1024, height: 768 };
const BAND_SIZE = { width: 720, height: 400 };
const ORIGIN = { x: 100, y: 100 };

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

test('arrow keys move the handle 16px, Shift moves 64px, and other keys are left alone', () => {
  assert.equal(RIBBON_FLOAT_KEY_STEP, 16);
  assert.equal(RIBBON_FLOAT_KEY_FAST_STEP, 64);
  const move = (key, shiftKey = false, position = ORIGIN, viewport = VIEWPORT, band = BAND_SIZE) =>
    keyboardRibbonFloatPosition(position, key, shiftKey, viewport, band);

  assert.deepEqual(move('ArrowLeft'), { x: 84, y: 100 });
  assert.deepEqual(move('ArrowRight'), { x: 116, y: 100 });
  assert.deepEqual(move('ArrowUp'), { x: 100, y: 84 });
  assert.deepEqual(move('ArrowDown'), { x: 100, y: 116 });

  assert.deepEqual(move('ArrowLeft', true), { x: 36, y: 100 });
  assert.deepEqual(move('ArrowRight', true), { x: 164, y: 100 });
  assert.deepEqual(move('ArrowUp', true), { x: 100, y: 36 });
  assert.deepEqual(move('ArrowDown', true), { x: 100, y: 164 });

  assert.equal(move('Enter'), null, 'Enter is left to the button');
  assert.equal(move('Tab'), null, 'Tab keeps focus navigation');
  assert.equal(move('PageUp'), null, 'PageUp is not a move key');
  assert.deepEqual(ORIGIN, { x: 100, y: 100 }, 'the input point is not mutated');
  assert.equal(Object.isFrozen(move('ArrowLeft')), true, 'the clamped result is frozen');
});

test('Home returns to the default floating origin and is clamped to the viewport', () => {
  const home = keyboardRibbonFloatPosition(
    { x: 300, y: 300 },
    'Home',
    false,
    VIEWPORT,
    BAND_SIZE,
  );
  assert.deepEqual(home, { x: 24, y: 120 });
  assert.deepEqual(
    RIBBON_FLOAT_HOME_POSITION,
    ribbonFloatSnapshot().position,
    'Home matches the float store default position',
  );
  assert.deepEqual(
    keyboardRibbonFloatPosition(
      { x: 300, y: 300 },
      'Home',
      true,
      { width: 300, height: 400 },
      BAND_SIZE,
    ),
    { x: 0, y: 0 },
    'Home is clamped when the viewport is smaller than the band',
  );
  assert.deepEqual(
    keyboardRibbonFloatPosition(
      { x: 10, y: 10 },
      'Home',
      false,
      { width: 1024, height: 768 },
      { width: 0, height: 0 },
    ),
    { x: 24, y: 120 },
  );
});

test('keyboard movement clamps at every viewport edge and normalises an off-screen start', () => {
  const move = (key, shiftKey = false, position) =>
    keyboardRibbonFloatPosition(position, key, shiftKey, VIEWPORT, BAND_SIZE);
  const edge = { x: 304, y: 368 };

  assert.deepEqual(move('ArrowRight', false, { x: 300, y: 360 }), { x: 304, y: 360 });
  assert.deepEqual(move('ArrowDown', false, { x: 300, y: 360 }), { x: 300, y: 368 });
  assert.deepEqual(move('ArrowRight', true, { x: 300, y: 360 }), { x: 304, y: 360 });
  assert.deepEqual(move('ArrowDown', true, { x: 300, y: 360 }), { x: 300, y: 368 });
  assert.deepEqual(move('ArrowUp', false, { x: edge.x, y: edge.y }), { x: 304, y: 352 });
  assert.deepEqual(move('ArrowLeft', false, { x: edge.x, y: edge.y }), { x: 288, y: 368 });

  assert.deepEqual(
    move('ArrowLeft', false, { x: 9999, y: -50 }),
    { x: 288, y: 0 },
    'an off-screen start is clamped first, then moved',
  );
  assert.deepEqual(
    move('ArrowRight', false, { x: Number.NaN, y: Number.POSITIVE_INFINITY }),
    { x: 16, y: 0 },
    'non-finite positions start from the clamped origin',
  );
});

test('the resize clamp returns a new point only when the stored position no longer fits', () => {
  assert.equal(
    resizeRibbonFloatPosition({ x: 100, y: 100 }, VIEWPORT, BAND_SIZE),
    null,
    'an inside position needs no write',
  );
  assert.equal(
    resizeRibbonFloatPosition({ x: 304, y: 368 }, VIEWPORT, BAND_SIZE),
    null,
    'an already clamped edge needs no write',
  );

  const shrunk = resizeRibbonFloatPosition({ x: 300, y: 300 }, { width: 800, height: 600 }, BAND_SIZE);
  assert.deepEqual(shrunk, { x: 80, y: 200 }, 'shrinking the window pulls the band back inside');
  assert.equal(Object.isFrozen(shrunk), true);
  assert.deepEqual(
    resizeRibbonFloatPosition({ x: 300, y: 100 }, { width: 800, height: 600 }, BAND_SIZE),
    { x: 80, y: 100 },
    'only the out-of-range axis changes',
  );
  assert.deepEqual(
    resizeRibbonFloatPosition({ x: 50, y: 60 }, { width: 300, height: 400 }, BAND_SIZE),
    { x: 0, y: 0 },
    'a band larger than the viewport pins to the origin',
  );
});

test('the handle keeps its button/ARIA identity and handles move keys on its own keydown', async () => {
  const source = await readModule(BAND);
  assert.ok(source.includes('keyboardRibbonFloatPosition,'), 'the band imports the pure keyboard helper');
  assert.ok(source.includes('resizeRibbonFloatPosition,'), 'the band imports the pure resize clamp');

  const handle = between(
    source,
    '<button\n          type="button"\n          className="ribbon-float-handle"',
    '</button>',
  );
  for (const token of [
    'type="button"',
    "aria-label={t('ribbon.move_commandmanager')}",
    "title={t('ribbon.move_commandmanager')}",
    'aria-keyshortcuts="ArrowLeft ArrowRight ArrowUp ArrowDown Home"',
    'onKeyDown={keyRibbonFloatMove}',
    'onPointerDown={startRibbonFloatDrag}',
    'onClick={event => { event.stopPropagation(); }}',
  ]) {
    assert.ok(handle.includes(token), `the move handle provides ${token}`);
  }
  assert.equal(handle.includes('setActiveId'), false, 'the handle keeps no tab-switch wiring');
  assert.equal(handle.includes('queueCadCommand'), false, 'the handle runs no ribbon item');

  const handler = between(source, 'const keyRibbonFloatMove', '// One tab strip');
  const guard = 'if (!floating || ribbonFloat.locked) return;';
  assert.ok(handler.includes(guard), 'docked or locked bands ignore move keys');
  assert.ok(
    handler.indexOf(guard) < handler.indexOf('keyboardRibbonFloatPosition('),
    'the floating/unlocked guard runs before the move helper',
  );
  for (const token of [
    'ribbonFloatSnapshot().position,',
    'event.key,',
    'event.shiftKey,',
    'keyboardRibbonFloatPosition(',
    'rootRef.current?.getBoundingClientRect()',
    '{ width: window.innerWidth, height: window.innerHeight },',
    '{ width: bandRect?.width ?? 0, height: bandRect?.height ?? 0 },',
    'if (next === null) return;',
    'event.preventDefault();',
    'event.stopPropagation();',
    'setRibbonFloatPosition(next.x, next.y);',
  ]) {
    assert.ok(handler.includes(token), `the move handler provides ${token}`);
  }
  assert.ok(
    handler.indexOf('if (next === null) return;') < handler.indexOf('event.preventDefault();'),
    'unhandled keys keep their default browser action',
  );
  assert.ok(
    handler.indexOf('event.preventDefault();') < handler.indexOf('event.stopPropagation();'),
    'handled keys both prevent the default and stop bubbling',
  );
  assert.equal(handler.includes('setActiveId'), false, 'moving the band never switches tabs');
  assert.equal(handler.includes('toggleRibbonFloat'), false, 'moving the band never docks or floats it');
  assert.equal(handler.includes('queueCadCommand'), false, 'moving the band queues no CAD command');
});

test('the resize listener exists only while floating with a document, clamps even when locked and is removed on cleanup', async () => {
  const source = await readModule(BAND);
  const effect = between(source, '// Keep a floating band inside the viewport', 'const customizeDialog');

  const guard = 'if (!floating || !shell.documentOpen) return undefined;';
  assert.ok(effect.includes(guard), 'the effect is gated by floating and an open document, not the lock');
  assert.equal(effect.includes('ribbonFloat.locked'), false, 'the resize listener does not depend on the lock');
  assert.ok(effect.includes('const onResize = () => {'), 'a resize handler is defined');
  for (const token of [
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
  assert.equal(effect.includes('setRibbonFloatPosition'), false, 'the resize clamp uses the clamp-only write');
  assert.ok(
    effect.indexOf(guard) < effect.indexOf("window.addEventListener('resize', onResize);"),
    'the listener is not registered while docked or without a document',
  );
  assert.ok(
    effect.indexOf("window.addEventListener('resize', onResize);") < effect.indexOf("return () => window.removeEventListener('resize', onResize);"),
    'the listener is registered before its cleanup is returned',
  );
  for (const token of ['setInterval', 'setTimeout', 'requestAnimationFrame', 'setActiveId', 'toggleRibbonFloat', 'queueCadCommand', 'dragRibbonFloatPosition']) {
    assert.equal(effect.includes(token), false, `the resize effect must not use ${token}`);
  }

  assert.equal(
    (source.match(/window\.addEventListener/g) ?? []).length,
    3,
    'window listeners are exactly the existing tab chord, the resize clamp and the storage sync',
  );
  assert.equal(
    (source.match(/window\.removeEventListener/g) ?? []).length,
    3,
    'all three window listeners are removed',
  );
  assert.equal(
    (source.match(/window\.addEventListener\(\s*['"]keydown['"]/g) ?? []).length,
    1,
    'no second window keydown listener is introduced',
  );
  assert.equal(
    (source.match(/window\.addEventListener\(\s*['"]resize['"]/g) ?? []).length,
    1,
    'only one window resize listener is introduced',
  );
  assert.equal(
    (source.match(/window\.addEventListener\(\s*['"]storage['"]/g) ?? []).length,
    1,
    'only one window storage listener is introduced',
  );
  assert.doesNotMatch(
    source,
    /window\.addEventListener\(\s*['"](?:pointer|mouse)/,
    'no window pointer/mouse listener is introduced',
  );
});

test('the keyboard/resize path adds no command, IPC or storage and keeps the catalogs and focus ring', async () => {
  const source = await readModule(BAND);
  for (const token of [
    'invoke(',
    'queueCadCommand',
    'localStorage',
    'sessionStorage',
    'indexedDB',
    'cad_command',
    'fetch(',
    '@tauri-apps',
  ]) {
    assert.equal(source.includes(token), false, `the band must not add ${token}`);
  }

  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  assert.deepEqual(Object.keys(zh).sort(), Object.keys(en).sort(), 'both catalogs keep the same key set');
  assert.equal(zh['ribbon.move_commandmanager'], '移动 CommandManager');
  assert.equal(en['ribbon.move_commandmanager'], 'Move CommandManager');

  const css = await readModule(CSS);
  assert.ok(css.includes('ribbon-float-handle:focus-visible'), 'the existing keyboard focus ring is kept');
});

test('the float store still refuses position writes while locked', () => {
  setRibbonFloat(true);
  setRibbonFloatPosition(100, 100);
  setRibbonFloatLock(true);
  const locked = ribbonFloatSnapshot();
  setRibbonFloatPosition(116, 100);
  assert.deepEqual(ribbonFloatSnapshot().position, { x: 100, y: 100 }, 'locked move writes are no-ops');
  assert.equal(ribbonFloatSnapshot(), locked, 'the locked snapshot stays referentially stable');
  setRibbonFloatLock(false);
  setRibbonFloatPosition(116, 100);
  assert.deepEqual(ribbonFloatSnapshot().position, { x: 116, y: 100 }, 'unlocking allows the move again');
});

test('the keyboard/resize suite and touched modules stay within the file-size gate', async () => {
  const files = [
    ['DomainRibbonBand.tsx', await readModule(BAND)],
    ['ribbon-float-drag.ts', await readModule(DRAG)],
    ['ribbon-float-store.ts', await readModule(STORE)],
    ['commandmanager-float.css', await readModule(CSS)],
    ['commandmanager-float.test.ts', await readFile(new URL('./commandmanager-float.test.ts', import.meta.url), 'utf8')],
    ['commandmanager-float-persist.test.ts', await readFile(new URL('./commandmanager-float-persist.test.ts', import.meta.url), 'utf8')],
    ['commandmanager-float-resize-lock.test.ts', await readFile(new URL('./commandmanager-float-resize-lock.test.ts', import.meta.url), 'utf8')],
    ['this suite', await readFile(new URL(import.meta.url), 'utf8')],
  ];
  for (const [label, text] of files) {
    const lines = physicalLines(text);
    assert.ok(lines > 0 && lines <= 1000, `${label} has ${lines} lines`);
  }
});
