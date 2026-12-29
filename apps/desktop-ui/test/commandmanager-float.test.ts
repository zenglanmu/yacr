// CommandManager float/dock (partial official subset).
//
// The store, menu row and cross-section merge are pure modules and imported
// directly. The React band wiring is a source-level contract because the Node
// test runner has no JSX loader. No CAD command, IPC or DOM state is added by
// this feature; the store owns exactly one versioned localStorage key.
import test, { afterEach, beforeEach } from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { readCatalog, readModule } from './helpers.ts';
import {
  resetRibbonFloat,
  ribbonFloatSnapshot,
  setRibbonFloat,
  setRibbonFloatLock,
  setRibbonFloatPosition,
  subscribeRibbonFloat,
  toggleRibbonFloat,
} from '../src/domains/ui/ribbon-float-store.ts';
import {
  clampRibbonFloatPosition,
  dragRibbonFloatPosition,
} from '../src/domains/ui/ribbon-float-drag.ts';
import {
  RIBBON_COMMANDMANAGER_SECTION_ID,
  RIBBON_DOCK_COMMANDMANAGER_KEY,
  RIBBON_FLOAT_COMMANDMANAGER_KEY,
  RIBBON_FLOAT_ITEM_ID,
  ribbonFloatItem,
  withRibbonFloatItem,
} from '../src/domains/ui/ribbon-tab-float.ts';
import { BAND, CSS, DRAG, ROW, STORE, between, physicalLines, stripComments } from "./store-defaults.ts";

test('the floating band applies the stored position inline and renders only a real pointer-capture move handle', async () => {
  const source = await readModule(BAND);
  assert.ok(source.includes("from './ribbon-float-drag.ts';"), 'the band imports the pure drag geometry');
  assert.ok(source.includes('setRibbonFloatPosition,'), 'the band writes the stored position');
  assert.ok(source.includes('const rootRef = useRef<HTMLDivElement | null>(null);'), 'the root is measured for clamping');
  assert.ok(source.includes('const floatDrag = useRef<RibbonFloatDrag | null>(null);'), 'the drag session lives in a ref');
  assert.ok(source.includes('ref={rootRef}'), 'the root ref is attached');
  assert.ok(
    source.includes('style={floating ? { left: `${ribbonFloat.position.x}px`, top: `${ribbonFloat.position.y}px` } : undefined}'),
    'floating applies the store position inline as px and docked leaves the style undefined',
  );
  assert.ok(
    source.includes('{floating && !ribbonFloat.locked ? ('),
    'the move handle is rendered only while floating and unlocked',
  );
  assert.ok(source.includes('onClick={() => { setOpenMenu(null); setActiveId(entry.id); }}'), 'tab clicks keep their original behavior');

  const tabStrip = between(source, 'const tabStrip = (', '// One band');
  assert.equal(tabStrip.includes('ribbon-float-handle'), false, 'the move handle is not a tab');

  const handle = between(
    source,
    '<button\n          type="button"\n          className="ribbon-float-handle"',
    '</button>',
  );
  for (const token of [
    'type="button"',
    "aria-label={t('ribbon.move_commandmanager')}",
    "title={t('ribbon.move_commandmanager')}",
    'onPointerDown={startRibbonFloatDrag}',
    'onPointerMove={moveRibbonFloatDrag}',
    'onPointerUp={endRibbonFloatDrag}',
    'onPointerCancel={endRibbonFloatDrag}',
    'onLostPointerCapture={endRibbonFloatDrag}',
    '<Icon name="move" size={14} />',
  ]) {
    assert.ok(handle.includes(token), `the move handle provides ${token}`);
  }
  assert.equal(handle.includes('setActiveId'), false, 'the handle never switches tabs');

  const start = between(source, 'const startRibbonFloatDrag', 'const endRibbonFloatDrag');
  for (const token of [
    'event.button !== 0 || !floating || ribbonFloat.locked',
    'const position = ribbonFloatSnapshot().position;',
    'event.preventDefault();',
    'event.stopPropagation();',
    'pointerId: event.pointerId,',
    'startX: event.clientX,',
    'startY: event.clientY,',
    'originX: position.x,',
    'originY: position.y,',
    'event.currentTarget.setPointerCapture(event.pointerId);',
  ]) {
    assert.ok(start.includes(token), `the drag start provides ${token}`);
  }
  assert.equal(start.includes('setActiveId'), false, 'starting a drag does not switch tabs');
  assert.equal(start.includes('toggleRibbonFloat'), false, 'starting a drag does not toggle float');

  const end = between(source, 'const endRibbonFloatDrag', 'const moveRibbonFloatDrag');
  for (const token of [
    'drag === null || drag.pointerId !== event.pointerId',
    'floatDrag.current = null;',
    'event.currentTarget.hasPointerCapture(event.pointerId)',
    'event.currentTarget.releasePointerCapture(event.pointerId);',
  ]) {
    assert.ok(end.includes(token), `the drag end provides ${token}`);
  }

  const move = between(source, 'const moveRibbonFloatDrag', '// One tab strip');
  for (const token of [
    'drag === null || drag.pointerId !== event.pointerId',
    '!floating || ribbonFloat.locked',
    'rootRef.current?.getBoundingClientRect()',
    'dragRibbonFloatPosition(',
    '{ width: window.innerWidth, height: window.innerHeight }',
    '{ width: bandRect?.width ?? 0, height: bandRect?.height ?? 0 }',
    'setRibbonFloatPosition(next.x, next.y);',
    'if (event.cancelable) event.preventDefault();',
  ]) {
    assert.ok(move.includes(token), `the drag move provides ${token}`);
  }
  assert.equal(move.includes('setActiveId'), false, 'dragging does not switch tabs');
  assert.equal(move.includes('queueCadCommand'), false, 'dragging queues no CAD command');

  assert.equal(
    (source.match(/window\.addEventListener/g) ?? []).length,
    3,
    'the window listeners are the existing rectangle-tab shortcut, the floating resize clamp and the float storage sync',
  );
  assert.equal(
    (source.match(/window\.addEventListener\(\s*['"]keydown['"]/g) ?? []).length,
    1,
    'keyboard moving adds no second window keydown listener',
  );
  assert.equal(
    (source.match(/window\.addEventListener\(\s*['"]resize['"]/g) ?? []).length,
    1,
    'the floating band adds exactly one window resize listener',
  );
  assert.equal(
    (source.match(/window\.addEventListener\(\s*['"]storage['"]/g) ?? []).length,
    1,
    'the float preference adds exactly one window storage listener',
  );
  assert.doesNotMatch(
    source,
    /window\.addEventListener\(\s*['"](?:pointer|mouse)/,
    'the drag stays on the captured handle instead of a window listener',
  );
  assert.equal(source.includes('document.addEventListener(\'pointermove\''), false, 'no document drag listener is added');
  for (const token of ['invoke(', 'queueCadCommand', 'localStorage', 'sessionStorage', 'indexedDB', 'cad_command', 'fetch(', '@tauri-apps']) {
    assert.equal(source.includes(token), false, `the drag path must not add ${token}`);
  }
  assert.ok(source.includes('aria-selected={entry.id === active.id}'), 'tab ARIA is preserved');
  assert.ok(source.includes('onContextMenu={event => {'), 'right-click menu wiring is preserved');
});

test('the floating stylesheet is mechanical-scoped, fixed, handles drag and never changes docked geometry', async () => {
  const css = await readModule(CSS);
  const clean = stripComments(css);
  const selectors = [];
  for (const match of clean.matchAll(/([^{}]+)\{/g)) selectors.push(match[1].trim());
  assert.ok(selectors.length > 0, 'the stylesheet has a floating rule');
  for (const selector of selectors) {
    assert.ok(selector.startsWith(':root[data-domain="mechanical"]'), `every selector is mechanical-scoped: ${selector}`);
    assert.ok(selector.includes('.domain-ribbon--floating'), `every selector requires the floating class: ${selector}`);
  }
  assert.ok(clean.includes('.domain-ribbon--tabs-below.domain-ribbon--floating'));
  assert.ok(clean.includes('position: fixed;'));
  assert.ok(clean.includes('top: 120px;'));
  assert.ok(clean.includes('left: 24px;'));
  assert.ok(clean.includes('width: min(720px, calc(100vw - 48px));'));
  assert.ok(clean.includes('max-height:'), 'the floating rectangle stays inside the viewport');
  assert.ok(clean.includes('z-index:'));
  assert.ok(clean.includes('box-shadow:'));
  assert.ok(clean.includes('overflow: auto;'), 'the tab strip and panels keep a scroll affordance');
  assert.ok(clean.includes('.domain-ribbon--floating .ribbon-float-handle'));
  assert.ok(clean.includes('cursor: move;'), 'the handle shows a move cursor');
  assert.ok(clean.includes('touch-action: none;'), 'touch dragging stays with the handle');
  assert.ok(clean.includes('user-select: none;'), 'dragging the handle never selects text');
  assert.ok(clean.includes('ribbon-float-handle:focus-visible'), 'the keyboard-focusable handle has a focus ring');
  assert.ok(clean.includes('ribbon-float-handle:hover'), 'the handle has hover feedback');
  assert.equal(/--ribbon-[a-z0-9-]+\s*:/.test(clean), false, 'no shared ribbon token is redefined');
  for (const token of ['getBoundingClientRect', 'addEventListener', 'pointerdown', 'mousedown', 'dragstart', 'window.', 'document.']) {
    assert.equal(clean.includes(token), false, `no drag or DOM listener is added: ${token}`);
  }
});

test('both catalogs carry the new float/dock labels with identical key sets', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  assert.equal(zh['ribbon.float_commandmanager'], '浮动 CommandManager');
  assert.equal(en['ribbon.float_commandmanager'], 'Float CommandManager');
  assert.equal(zh['ribbon.dock_commandmanager'], '停靠 CommandManager');
  assert.equal(en['ribbon.dock_commandmanager'], 'Dock CommandManager');
  assert.equal(zh['ribbon.lock_commandmanager'], '锁定 CommandManager 和工具栏');
  assert.equal(en['ribbon.lock_commandmanager'], 'Lock CommandManager and toolbars');
  assert.equal(zh['ribbon.move_commandmanager'], '移动 CommandManager');
  assert.equal(en['ribbon.move_commandmanager'], 'Move CommandManager');
  assert.equal(RIBBON_FLOAT_COMMANDMANAGER_KEY, 'ribbon.float_commandmanager');
  assert.equal(RIBBON_DOCK_COMMANDMANAGER_KEY, 'ribbon.dock_commandmanager');
  assert.deepEqual(Object.keys(zh).sort(), Object.keys(en).sort(), 'both catalogs keep the same key set');
});

test('the float store, row, stylesheet, band and this suite stay within the file-size gate', async () => {
  const files = [
    ['DomainRibbonBand.tsx', await readModule(BAND)],
    ['ribbon-float-store.ts', await readModule(STORE)],
    ['ribbon-float-drag.ts', await readModule(DRAG)],
    ['ribbon-tab-float.ts', await readModule(ROW)],
    ['commandmanager-float.css', await readModule(CSS)],
    ['this suite', await readFile(new URL(import.meta.url), 'utf8')],
    ['commandmanager-float-persist.test.ts', await readFile(new URL('./commandmanager-float-persist.test.ts', import.meta.url), 'utf8')],
  ];
  for (const [label, text] of files) {
    const lines = physicalLines(text);
    assert.ok(lines > 0 && lines <= 1000, `${label} has ${lines} lines`);
  }
});
