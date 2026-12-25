// Mechanical heads-up view toolbar drag out: dragging a real row off the
// floating toolbar hides that row through the existing hidden-row store.
//
// The pure decision module answers whether a finished drag may hide; the
// toolbar records the source id on drag start, marks a drop on another button
// handled (reorder only), cancels on Escape, and applies the decision on drag
// end. Hiding keeps the order slot, leaves at least one visible row, persists
// the existing one hidden-store key and is reversible from the existing
// Customize dialog. No new command, IPC, i18n key or storage key is added.
// Pure data/source checks plus the real stores with injected localStorage: no
// DOM and no browser.
import test, { afterEach, beforeEach } from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { readCatalog, readModule } from './helpers.ts';
import {
  MECHANICAL_HEADSUP_HIDE_SHOW_ID,
  MECHANICAL_HEADSUP_ITEMS,
  MECHANICAL_HEADSUP_ORIENTATION_ID,
  MECHANICAL_HEADSUP_VIEW_SETTINGS_ID,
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
  resetHeadsUpHidden,
  setHeadsUpItemVisible,
  subscribeHeadsUpHidden,
} from '../src/domains/mechanical/headsup-hidden-store.ts';
import {
  headsupDragMoved,
  headsupDragOutId,
  headsupDragPoint,
  headsupPointInRect,
  isHeadsUpDragId,
} from '../src/domains/mechanical/headsup-drag-out.ts';
import { COMMAND_CATALOG } from '../src/commands/catalog.ts';

const DRAG_OUT = 'domains/mechanical/headsup-drag-out.ts';
const TOOLBAR = 'domains/mechanical/HeadsUpToolbar.tsx';
const HIDDEN_STORE = 'domains/mechanical/headsup-hidden-store.ts';
const ORDER_STORE = 'domains/mechanical/headsup-order-store.ts';
const DIALOG = 'domains/mechanical/HeadsUpCustomizeDialog.tsx';
const DATA = 'domains/mechanical/headsup.ts';

const FIT = 'mechanical.headsup.fit';
const SECTION = 'mechanical.headsup.section';
const SCENE = 'mechanical.headsup.scene';
const ZOOMOUT = 'mechanical.headsup.zoomout';

const RECT = { left: 100, top: 20, right: 200, bottom: 44 };
const OUTSIDE = { x: 40, y: 120 };
const INSIDE = { x: 150, y: 30 };

beforeEach(() => {
  resetHeadsUpOrder();
  resetHeadsUpHidden();
});

afterEach(() => {
  resetHeadsUpOrder();
  resetHeadsUpHidden();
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

function visibleIds() {
  const hiddenIds = headsupHiddenSnapshot().hiddenIds;
  return headsupOrderedItems(headsupOrderSnapshot().order)
    .filter(item => !hiddenIds.has(item.id))
    .map(item => item.id);
}

function visibleEntries() {
  const hiddenIds = headsupHiddenSnapshot().hiddenIds;
  const visible = headsupOrderedItems(headsupOrderSnapshot().order)
    .filter(item => !hiddenIds.has(item.id));
  return headsupEntries(visible);
}

function dragSession(overrides = {}) {
  return {
    sourceId: FIT,
    handled: false,
    cancelled: false,
    moved: true,
    point: OUTSIDE,
    toolbarRect: RECT,
    ...overrides,
  };
}

test('the toolbar rect check is inclusive on the edges and rejects non-finite input', () => {
  assert.equal(headsupPointInRect({ x: 100, y: 20 }, RECT), true, 'top-left corner is inside');
  assert.equal(headsupPointInRect({ x: 200, y: 44 }, RECT), true, 'bottom-right corner is inside');
  assert.equal(headsupPointInRect(INSIDE, RECT), true);
  assert.equal(headsupPointInRect({ x: 99.9, y: 30 }, RECT), false, 'left of the rect');
  assert.equal(headsupPointInRect({ x: 200.1, y: 30 }, RECT), false, 'right of the rect');
  assert.equal(headsupPointInRect({ x: 150, y: 19.9 }, RECT), false, 'above the rect');
  assert.equal(headsupPointInRect({ x: 150, y: 44.1 }, RECT), false, 'below the rect');
  assert.equal(headsupPointInRect({ x: Number.NaN, y: 30 }, RECT), false);
  assert.equal(headsupPointInRect({ x: 150, y: Number.POSITIVE_INFINITY }, RECT), false);
  assert.equal(
    headsupPointInRect(INSIDE, { ...RECT, right: Number.POSITIVE_INFINITY }),
    false,
    'a non-finite rect side cannot contain the pointer',
  );
  assert.equal(
    headsupPointInRect(INSIDE, { ...RECT, top: Number.NaN }),
    false,
  );

  assert.deepEqual(headsupDragPoint(120, 30), { x: 120, y: 30 });
  assert.equal(headsupDragPoint(Number.NaN, 30), null);
  assert.equal(headsupDragPoint(120, Number.POSITIVE_INFINITY), null);
  assert.equal(headsupDragMoved({ x: 120, y: 30 }, { x: 120, y: 30 }), false, 'same point is no movement');
  assert.equal(headsupDragMoved({ x: 120, y: 30 }, { x: 121, y: 30 }), true);
  assert.equal(headsupDragMoved(null, { x: 1, y: 1 }), false);
  assert.equal(headsupDragMoved({ x: 1, y: 1 }, null), false);
});

test('only an unhandled, cancelled-free, moved drag outside the rect names its real row', () => {
  assert.equal(headsupDragOutId(dragSession()), FIT, 'a real drag released outside the toolbar');
  assert.equal(headsupDragOutId(dragSession({ point: INSIDE })), null, 'released inside the toolbar');
  assert.equal(headsupDragOutId(dragSession({ point: { x: 200, y: 44 } })), null, 'released on the edge');
  assert.equal(headsupDragOutId(dragSession({ handled: true })), null, 'a drop on a toolbar button is a reorder');
  assert.equal(headsupDragOutId(dragSession({ cancelled: true })), null, 'Escape cancellation never hides');
  assert.equal(headsupDragOutId(dragSession({ moved: false })), null, 'no movement never hides');
  assert.equal(headsupDragOutId(dragSession({ sourceId: null })), null, 'a click or no-drag session has no source');
  assert.equal(headsupDragOutId(dragSession({ sourceId: 'mechanical.headsup.unknown' })), null, 'unknown ids never hide');
  assert.equal(headsupDragOutId(dragSession({ point: null })), null, 'missing pointer coordinates');
  assert.equal(headsupDragOutId(dragSession({ toolbarRect: null })), null, 'an unmeasured toolbar stays safe');
  assert.equal(
    headsupDragOutId(dragSession({ point: { x: Number.NaN, y: Number.NaN } })),
    null,
    'non-finite coordinates never hide',
  );
  assert.equal(
    headsupDragOutId(dragSession({ toolbarRect: { ...RECT, right: Number.POSITIVE_INFINITY } })),
    null,
    'a non-finite toolbar rect never hides',
  );

  for (const item of MECHANICAL_HEADSUP_ITEMS) {
    assert.equal(isHeadsUpDragId(item.id), true, `${item.id} is a real row`);
    assert.equal(
      headsupDragOutId(dragSession({ sourceId: item.id })),
      item.id,
      `${item.id} can be dragged out`,
    );
  }
  assert.equal(isHeadsUpDragId('mechanical.headsup.unknown'), false);

  // Menu, action and standard-view buttons open menus/run on click; a click
  // never starts a drag session, so it cannot hide any of them.
  for (const id of [
    MECHANICAL_HEADSUP_ORIENTATION_ID,
    MECHANICAL_HEADSUP_HIDE_SHOW_ID,
    MECHANICAL_HEADSUP_VIEW_SETTINGS_ID,
    SCENE,
  ]) {
    assert.equal(
      headsupDragOutId(dragSession({ sourceId: null, moved: false, point: OUTSIDE })),
      null,
      `${id}: a click without a drag session never hides`,
    );
    assert.equal(
      headsupDragOutId(dragSession({ sourceId: null, moved: true, point: OUTSIDE })),
      null,
      `${id}: a pointer move without a drag source never hides`,
    );
  }
});

test('a drag out hides the dragged row in the real store, keeps order and is restorable', () => {
  const storage = memoryStorage();
  withLocalStorage(storage, () => {
    resetHeadsUpOrder();
    resetHeadsUpHidden();
    const orderBefore = [...headsupOrderSnapshot().order];
    assert.equal(visibleIds().length, 13);
    assert.deepEqual(visibleIds(), [...HEADSUP_DEFAULT_ORDER]);

    const hiddenId = headsupDragOutId(dragSession({ sourceId: SECTION }));
    assert.equal(hiddenId, SECTION);
    assert.equal(setHeadsUpItemVisible(hiddenId, false), true);

    assert.equal(visibleIds().length, 12, 'one row disappears from the toolbar');
    assert.equal(visibleIds().includes(SECTION), false);
    assert.deepEqual([...headsupOrderSnapshot().order], orderBefore, 'hiding never rewrites the order');
    const entries = visibleEntries();
    assert.equal(entries.filter(entry => entry.kind === 'button').length, 12);
    const visibleItems = headsupOrderedItems(headsupOrderSnapshot().order)
      .filter(item => !headsupHiddenSnapshot().hiddenIds.has(item.id));
    assert.equal(
      entries.filter(entry => entry.kind === 'separator').length,
      visibleItems.slice(1)
        .filter((item, index) => visibleItems[index].group !== item.group).length,
      'separators are recomputed for the 12 visible rows',
    );

    assert.equal(storage.entries.size, 1, 'only the existing hidden key is written');
    assert.equal(storage.entries.has(HEADSUP_HIDDEN_STORAGE_KEY), true);
    assert.deepEqual(JSON.parse(storage.entries.get(HEADSUP_HIDDEN_STORAGE_KEY)), {
      version: HEADSUP_HIDDEN_STORAGE_VERSION,
      hidden: [SECTION],
    });

    // The existing Customize dialog restores the row through the same setter;
    // the row returns to its persisted order slot.
    assert.equal(setHeadsUpItemVisible(SECTION, true), true);
    assert.deepEqual(visibleIds(), [...HEADSUP_DEFAULT_ORDER]);
    assert.deepEqual([...headsupOrderSnapshot().order], orderBefore);
    assert.equal(headsupHiddenSnapshot().hiddenIds.size, 0);
  });
});

test('a handled drop on a toolbar button reorders only and never writes the hidden key', () => {
  const storage = memoryStorage();
  withLocalStorage(storage, () => {
    resetHeadsUpOrder();
    resetHeadsUpHidden();
    const orderBefore = [...headsupOrderSnapshot().order];
    assert.equal(moveHeadsUpItem(ZOOMOUT, FIT), true);
    assert.notDeepEqual([...headsupOrderSnapshot().order], orderBefore);

    const handled = headsupDragOutId(dragSession({ sourceId: ZOOMOUT, handled: true }));
    assert.equal(handled, null, 'a valid drop is marked handled and does not hide');
    assert.equal(headsupHiddenSnapshot().hiddenIds.size, 0);
    assert.equal(storage.entries.has(HEADSUP_HIDDEN_STORAGE_KEY), false);
    assert.equal(storage.entries.size, 1, 'only the order key is written');
    assert.equal([...headsupOrderSnapshot().order][0], ZOOMOUT);
  });
});

test('drag out of the last visible row is refused by the hidden store without publishing or writing', () => {
  const storage = memoryStorage();
  withLocalStorage(storage, () => {
    resetHeadsUpOrder();
    resetHeadsUpHidden();
    for (const item of MECHANICAL_HEADSUP_ITEMS.slice(0, -1)) {
      assert.equal(setHeadsUpItemVisible(item.id, false), true, `hide ${item.id}`);
    }
    const last = MECHANICAL_HEADSUP_ITEMS[MECHANICAL_HEADSUP_ITEMS.length - 1].id;
    assert.deepEqual(visibleIds(), [last]);
    const hiddenBefore = headsupHiddenSnapshot();
    const writesBefore = storage.writes.length;

    const decision = headsupDragOutId(dragSession({ sourceId: last }));
    assert.equal(decision, last, 'the pure decision names the real dragged row');
    assert.equal(setHeadsUpItemVisible(decision, false), false, 'the store refuses the last visible row');
    assert.equal(visibleIds().length, 1, 'one row always stays visible');
    assert.equal(headsupHiddenSnapshot(), hiddenBefore, 'the refused hide keeps the snapshot');
    assert.equal(storage.writes.length, writesBefore, 'the refused hide writes nothing');
    assert.equal(headsupHiddenSnapshot().hiddenIds.size, 12);
  });
});

test('cancelled, unmoved, unknown and click-like sessions leave the hidden store untouched', () => {
  const storage = memoryStorage();
  withLocalStorage(storage, () => {
    resetHeadsUpHidden();
    let calls = 0;
    const unsubscribe = subscribeHeadsUpHidden(() => { calls += 1; });
    const sessions = [
      ['cancelled', dragSession({ cancelled: true })],
      ['unmoved', dragSession({ moved: false })],
      ['unknown source', dragSession({ sourceId: 'mechanical.headsup.unknown' })],
      ['no source', dragSession({ sourceId: null, moved: false })],
      ['inside toolbar', dragSession({ point: INSIDE })],
      ['handled drop', dragSession({ handled: true })],
    ];
    for (const [label, session] of sessions) {
      const id = headsupDragOutId(session);
      assert.equal(id, null, label);
      if (id !== null) setHeadsUpItemVisible(id, false);
    }
    unsubscribe();
    assert.equal(calls, 0, 'no session hid or published anything');
    assert.equal(headsupHiddenSnapshot().hiddenIds.size, 0);
    assert.equal(storage.writes.length, 0);
    assert.equal(storage.entries.size, 0);
    assert.deepEqual(visibleIds(), [...HEADSUP_DEFAULT_ORDER]);
  });
});

test('the toolbar wires drag start, handled drop, escape cancel and drag-out hide through refs', async () => {
  const source = await readModule(TOOLBAR);
  assert.ok(
    source.includes('setHeadsUpItemVisible,'),
    'the toolbar imports the existing hidden-store setter',
  );
  assert.match(
    source,
    /import \{[\s\S]*?\bheadsupHiddenSnapshot\b[\s\S]*?\bsetHeadsUpItemVisible\b[\s\S]*?\bsubscribeHeadsUpHidden\b[\s\S]*?\} from '\.\/headsup-hidden-store\.ts';/,
  );
  for (const token of [
    "headsupDragMoved,",
    "headsupDragOutId,",
    "headsupDragPoint,",
    'const toolbarRef = useRef<HTMLDivElement | null>(null);',
    'const dragSourceIdRef = useRef<string | null>(null);',
    'const dragStartPointRef = useRef<',
    'const dragEndPointRef = useRef<',
    'const dragHandledRef = useRef(false);',
    'const dragCancelledRef = useRef(false);',
    'dragSourceIdRef.current = button.id;',
    'dragStartPointRef.current = headsupDragPoint(event.clientX, event.clientY);',
    'dragHandledRef.current = false;',
    'dragCancelledRef.current = false;',
    'dragHandledRef.current = true;',
    'onDragEndCapture={event => {',
    'dragEndPointRef.current = headsupDragPoint(event.clientX, event.clientY);',
    'moved: headsupDragMoved(dragStartPointRef.current, dragEndPointRef.current),',
    'toolbarRect: rect === null',
    'if (sourceId !== null) setHeadsUpItemVisible(sourceId, false);',
    'const rect = toolbar !== null ? toolbar.getBoundingClientRect() : null;',
    'ref={toolbarRef}',
    "if (event.key === 'Escape') dragCancelledRef.current = true;",
    "window.addEventListener('keydown', onKeyDown, true);",
  ]) {
    assert.ok(source.includes(token), `the toolbar wires drag out: ${token}`);
  }

  // Escape cancellation is a window listener only while a drag is active.
  assert.match(
    source,
    /if \(draggingId === null\) return;\s*const onKeyDown = \(event: KeyboardEvent\) => \{\s*if \(event\.key === 'Escape'\) dragCancelledRef\.current = true;\s*\};/,
    'the Escape listener is installed only while dragging',
  );
  // A drop on a real button marks the drag handled and still reorders through
  // the existing order store before the drag end decision.
  const dropAt = source.indexOf('onDrop={event => {');
  const moveAt = source.indexOf('moveHeadsUpItem(', dropAt);
  const handledAt = source.indexOf('dragHandledRef.current = true;', dropAt);
  assert.ok(dropAt > 0 && moveAt > dropAt && handledAt > moveAt, 'the handled drop marks after the reorder call');
  // The drag-out store write sits after the drag end hook and before the shared
  // clear transition; the drag state cleanup stays in the two existing spots.
  const endAt = source.indexOf('onDragEnd={() => {');
  const finishAt = source.indexOf('finishDrag();');
  const hideAt = source.indexOf('setHeadsUpItemVisible(sourceId, false);');
  assert.ok(endAt > 0 && finishAt > endAt && hideAt > 0, 'drag end reaches the hidden-store setter');
  assert.equal(source.split('clearDrag();').length - 1, 2, 'drop and drag end keep the two clear transitions');

  // The click that trails a drag is suppressed before every menu/command
  // branch, so a drag out or reorder never opens a menu or runs an action.
  const suppressAt = source.indexOf('if (Date.now() < suppressDragClickUntil.current) {');
  const orientationAt = source.indexOf('if (isOrientation) {', suppressAt);
  const hideShowAt = source.indexOf('if (isHideShow) {', suppressAt);
  const viewSettingsAt = source.indexOf('if (isViewSettings) {', suppressAt);
  const standardAt = source.indexOf('if (button.standardView) shell.runStandardView(button.standardView);', suppressAt);
  const commandAt = source.indexOf('else if (button.command) shell.runCommand(button.command);', suppressAt);
  const actionAt = source.indexOf('else if (button.action) shell.runAction(button.action);', suppressAt);
  assert.ok(suppressAt > 0 && orientationAt > suppressAt && hideShowAt > suppressAt && viewSettingsAt > suppressAt);
  assert.ok(standardAt > suppressAt && commandAt > suppressAt && actionAt > suppressAt);
  assert.ok(source.includes('shell.runStandardView(button.standardView)'));
  assert.ok(source.includes('shell.runCommand(button.command)'));
  assert.ok(source.includes('shell.runAction(button.action)'));

  // Existing reorder contract stays in place.
  for (const token of [
    'draggable',
    'data-headsup-id={button.id}',
    'moveHeadsUpItem(',
    'dropBeforeId(button.id, isBeforeMidpoint(event))',
    'is-dragging',
    'is-drop-before',
    'is-drop-after',
    'suppressDragClickUntil.current = Number.POSITIVE_INFINITY;',
    'suppressDragClickUntil.current = Date.now() + 150;',
  ]) {
    assert.ok(source.includes(token), `the toolbar keeps reorder: ${token}`);
  }
  for (const banned of [
    'localStorage',
    'sessionStorage',
    'indexedDB',
    "'cad_command'",
    '"cad_command"',
    'invoke(',
    '@tauri-apps',
    'queueCadCommand',
    'fetch(',
  ]) {
    assert.equal(source.includes(banned), false, `the toolbar must not add ${banned}`);
  }
  assert.equal(source.match(/yacr\.[A-Za-z0-9._-]+/g), null, 'the toolbar names no storage key');
  assert.equal(/[\u3400-\u9fff\uf900-\ufaff]/.test(source), false, 'the toolbar: no hardcoded CJK');
  assert.ok(physicalLines(source) <= 1000, 'the toolbar stays under the code-file ceiling');
});

test('the pure drag-out module has no DOM, React, storage, IPC, command or CJK', async () => {
  const source = await readModule(DRAG_OUT);
  for (const name of [
    'isHeadsUpDragId',
    'headsupDragPoint',
    'headsupDragMoved',
    'headsupPointInRect',
    'headsupDragOutId',
  ]) {
    assert.ok(source.includes(`export function ${name}`), `the module exports ${name}`);
  }
  for (const banned of [
    "from 'react'",
    "from 'react-dom'",
    'document.',
    'window.',
    'localStorage',
    'sessionStorage',
    'indexedDB',
    'invoke(',
    '@tauri-apps',
    "'cad_command'",
    '"cad_command"',
    'queueCadCommand',
    'fetch(',
    'setHeadsUpItemVisible',
  ]) {
    assert.equal(source.includes(banned), false, `the drag-out decision must not add ${banned}`);
  }
  assert.equal(source.match(/yacr\.[A-Za-z0-9._-]+/g), null, 'the decision names no storage key');
  assert.equal(/[\u3400-\u9fff\uf900-\ufaff]/.test(source), false, 'no hardcoded CJK');
  assert.ok(physicalLines(source) <= 1000, 'the pure module stays under the code-file ceiling');
});

test('the hidden store stays the only hidden preference and the dialog still restores rows', async () => {
  const hiddenSource = await readModule(HIDDEN_STORE);
  assert.deepEqual(
    [...new Set(hiddenSource.match(/yacr\.[A-Za-z0-9._-]+/g) ?? [])],
    [HEADSUP_HIDDEN_STORAGE_KEY],
    'the hidden store keeps its one key',
  );
  const orderSource = await readModule(ORDER_STORE);
  assert.equal(
    orderSource.includes('headsup-hidden-store'),
    false,
    'the order store stays independent of the hidden preference',
  );
  const dialogSource = await readModule(DIALOG);
  assert.ok(dialogSource.includes('setHeadsUpItemVisible(item.id, event.target.checked);'));
  assert.ok(dialogSource.includes('const checked = !hiddenIds.has(item.id);'));
  assert.ok(dialogSource.includes('orderedItems.map(item => {'), 'the dialog lists hidden rows too');
  assert.equal(dialogSource.includes('headsupDragOutId'), false, 'the dialog adds no drag-out logic');
});

test('drag out adds no command, IPC, storage key or i18n key', async () => {
  const catalogs = COMMAND_CATALOG.map(command => command.id);
  for (const name of [
    'HEADSUPHIDEOUT',
    'HEADSUPDRAGOUT',
    'HEADSUpDRAGOUT',
    'headsupDragOut',
    'HEADSUPHIDDEN',
    'headsupHidden',
  ]) {
    assert.equal(catalogs.includes(name), false, `${name} is not a CAD command`);
  }
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  assert.deepEqual(Object.keys(zh).sort(), Object.keys(en).sort());
  for (const catalog of [zh, en]) {
    assert.deepEqual(
      Object.keys(catalog).filter(key => key.startsWith('mechanical.headsup.')).sort(),
      [
        'mechanical.headsup.customize',
        'mechanical.headsup.customize_title',
        'mechanical.headsup.label',
        'mechanical.headsup.view_settings',
      ],
      'no new heads-up i18n key is added',
    );
  }
});

test('the 13 rows, order, hidden and Corner invariants stay intact', async () => {
  assert.equal(MECHANICAL_HEADSUP_ITEMS.length, 13);
  assert.equal(HEADSUP_DEFAULT_ORDER.length, 13);
  assert.equal(new Set(HEADSUP_DEFAULT_ORDER).size, 13);
  assert.equal(headsupOrderSnapshot().order.length, 13);
  const toolbar = await readModule(TOOLBAR);
  assert.ok(toolbar.includes('const orderedItems = headsupOrderedItems(orderSnapshot.order);'));
  assert.ok(toolbar.includes('const hiddenIds = hiddenSnapshot.hiddenIds;'));
  assert.ok(toolbar.includes('const visibleItems = orderedItems.filter(item => !hiddenIds.has(item.id));'));
  assert.ok(toolbar.includes('{headsupEntries(renderedItems).map(entry => {'));
  assert.ok(toolbar.includes('const toolbarVisible = headsUpVisible && shellVisible;'));
  const gateStart = toolbar.indexOf('{toolbarVisible ? (');
  const gateEnd = toolbar.indexOf(') : null}', gateStart);
  const render = toolbar.indexOf('headsupEntries(renderedItems)');
  const corner = toolbar.indexOf('<MechanicalConfirmationCorner />');
  assert.ok(gateStart > 0 && render > gateStart && gateEnd > render, 'rows stay inside the toolbar-only gate');
  assert.ok(corner > gateEnd, 'the Confirmation Corner stays outside the toolbar gate');
  assert.ok(toolbar.includes('<HeadsUpCustomizeDialog onClose={() => setCustomizeOpen(false)} />'));
  assert.ok(toolbar.includes('onContextMenu={openCustomizeMenu}'));
});

test('the drag-out files stay within the code-file size gate', async () => {
  const files = [
    [DRAG_OUT, await readModule(DRAG_OUT)],
    [TOOLBAR, await readModule(TOOLBAR)],
    [HIDDEN_STORE, await readModule(HIDDEN_STORE)],
    [ORDER_STORE, await readModule(ORDER_STORE)],
    [DIALOG, await readModule(DIALOG)],
    [DATA, await readModule(DATA)],
    ['test/headsup-drag-out.test.ts', await readFile(new URL(import.meta.url), 'utf8')],
  ];
  for (const [label, text] of files) {
    const lines = physicalLines(text);
    assert.ok(lines > 0 && lines <= 1000, `${label} has ${lines} lines`);
  }
});
