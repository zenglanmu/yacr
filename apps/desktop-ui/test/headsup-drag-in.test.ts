// Mechanical heads-up view toolbar drag in: dragging a hidden real row from
// the Customize dialog onto the floating `.sw-headsup` toolbar shows that row
// again through the existing hidden-row store.
//
// The pure decision module answers whether a dialog drop may show; the dialog
// records the hidden real row id on drag start, lets the backdrop accept the
// drag, measures the real `.sw-headsup` rect on drop and applies the decision
// through the existing store. Showing keeps the order slot, persists the
// existing one hidden-store key, leaves the dialog open so the checkbox
// updates, and suppresses a click trailing the drag so the checkbox is not
// toggled accidentally. No new command, IPC, i18n key, storage key or external
// drag source is added. Pure data/source checks plus the real stores with
// injected localStorage: no DOM and no browser.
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
  resetHeadsUpHidden,
  setHeadsUpItemVisible,
  subscribeHeadsUpHidden,
} from '../src/domains/mechanical/headsup-hidden-store.ts';
import { headsupDragInId } from '../src/domains/mechanical/headsup-drag-in.ts';
import { COMMAND_CATALOG } from '../src/commands/catalog.ts';

const DRAG_IN = 'domains/mechanical/headsup-drag-in.ts';
const DRAG_OUT = 'domains/mechanical/headsup-drag-out.ts';
const DIALOG = 'domains/mechanical/HeadsUpCustomizeDialog.tsx';
const TOOLBAR = 'domains/mechanical/HeadsUpToolbar.tsx';
const HIDDEN_STORE = 'domains/mechanical/headsup-hidden-store.ts';
const ORDER_STORE = 'domains/mechanical/headsup-order-store.ts';
const CSS = 'domains/mechanical/mechanical-headsup-customize.css';
const DATA = 'domains/mechanical/headsup.ts';
const SCOPE = ':root[data-domain="mechanical"]';

const FIT = 'mechanical.headsup.fit';
const SECTION = 'mechanical.headsup.section';

const RECT = { left: 100, top: 20, right: 200, bottom: 44 };
const INSIDE = { x: 150, y: 30 };
const OUTSIDE = { x: 40, y: 120 };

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

function dragInSession(overrides = {}) {
  return {
    sourceId: FIT,
    hiddenIds: new Set([FIT]),
    point: INSIDE,
    toolbarRect: RECT,
    ...overrides,
  };
}

test('headsupDragInId shows only a hidden real row released inside the closed toolbar rect', () => {
  assert.equal(headsupDragInId(dragInSession()), FIT, 'a hidden real row on the toolbar');
  assert.equal(headsupDragInId(dragInSession({ point: { x: 100, y: 20 } })), FIT, 'top-left edge');
  assert.equal(headsupDragInId(dragInSession({ point: { x: 200, y: 44 } })), FIT, 'bottom-right edge');
  assert.equal(headsupDragInId(dragInSession({ point: { x: 100, y: 44 } })), FIT, 'bottom-left edge');
  assert.equal(headsupDragInId(dragInSession({ point: { x: 200, y: 20 } })), FIT, 'top-right edge');
  assert.equal(headsupDragInId(dragInSession({ point: { x: 99.9, y: 30 } })), null, 'left of the rect');
  assert.equal(headsupDragInId(dragInSession({ point: { x: 200.1, y: 30 } })), null, 'right of the rect');
  assert.equal(headsupDragInId(dragInSession({ point: { x: 150, y: 19.9 } })), null, 'above the rect');
  assert.equal(headsupDragInId(dragInSession({ point: { x: 150, y: 44.1 } })), null, 'below the rect');
  assert.equal(headsupDragInId(dragInSession({ point: OUTSIDE })), null, 'outside the toolbar');

  assert.equal(headsupDragInId(dragInSession({ hiddenIds: new Set() })), null, 'a visible row never shows');
  assert.equal(
    headsupDragInId(dragInSession({ hiddenIds: new Set([SECTION]) })),
    null,
    'a row that is not hidden never shows',
  );
  assert.equal(
    headsupDragInId(dragInSession({
      sourceId: 'mechanical.headsup.unknown',
      hiddenIds: new Set(['mechanical.headsup.unknown']),
    })),
    null,
    'unknown ids never show',
  );
  assert.equal(headsupDragInId(dragInSession({ sourceId: null })), null, 'no drag source');
  assert.equal(headsupDragInId(dragInSession({ point: null })), null, 'missing drop coordinates');
  assert.equal(
    headsupDragInId(dragInSession({ point: { x: Number.NaN, y: 30 } })),
    null,
    'non-finite x never shows',
  );
  assert.equal(
    headsupDragInId(dragInSession({ point: { x: 150, y: Number.POSITIVE_INFINITY } })),
    null,
    'non-finite y never shows',
  );
  assert.equal(headsupDragInId(dragInSession({ toolbarRect: null })), null, 'an unmeasured toolbar never shows');
  assert.equal(
    headsupDragInId(dragInSession({ toolbarRect: { ...RECT, right: Number.POSITIVE_INFINITY } })),
    null,
    'a non-finite toolbar rect never shows',
  );
  assert.equal(
    headsupDragInId(dragInSession({ toolbarRect: { ...RECT, top: Number.NaN } })),
    null,
    'a NaN toolbar edge never shows',
  );

  for (const item of MECHANICAL_HEADSUP_ITEMS) {
    assert.equal(
      headsupDragInId(dragInSession({ sourceId: item.id, hiddenIds: new Set([item.id]) })),
      item.id,
      `${item.id} hidden row can be dragged back in`,
    );
  }
});

test('a hidden row dropped on the toolbar shows again in the real store, keeps order and persists the existing key', () => {
  const storage = memoryStorage();
  withLocalStorage(storage, () => {
    resetHeadsUpOrder();
    resetHeadsUpHidden();
    const orderBefore = [...headsupOrderSnapshot().order];
    assert.equal(setHeadsUpItemVisible(FIT, false), true, 'hide fit');
    assert.equal(setHeadsUpItemVisible(SECTION, false), true, 'hide section');
    assert.equal(storage.entries.size, 1, 'only the existing hidden key is written');
    assert.equal(storage.entries.has(HEADSUP_HIDDEN_STORAGE_KEY), true);

    const decision = headsupDragInId(dragInSession({
      sourceId: SECTION,
      hiddenIds: headsupHiddenSnapshot().hiddenIds,
    }));
    assert.equal(decision, SECTION);
    assert.equal(setHeadsUpItemVisible(decision, true), true);

    assert.equal(visibleIds().includes(SECTION), true, 'the dropped row is shown again');
    assert.equal(visibleIds().includes(FIT), false, 'only the dropped row shows');
    assert.equal(visibleIds().length, 12);
    assert.deepEqual(
      [...headsupOrderSnapshot().order],
      orderBefore,
      'showing never rewrites the order',
    );
    assert.deepEqual(JSON.parse(storage.entries.get(HEADSUP_HIDDEN_STORAGE_KEY)), {
      version: HEADSUP_HIDDEN_STORAGE_VERSION,
      hidden: [FIT],
    });

    assert.equal(setHeadsUpItemVisible(FIT, true), true, 'the remaining row shows');
    assert.deepEqual(visibleIds(), [...HEADSUP_DEFAULT_ORDER], 'rows return to their slots');
    const visibleItems = headsupOrderedItems(headsupOrderSnapshot().order)
      .filter(item => !headsupHiddenSnapshot().hiddenIds.has(item.id));
    assert.equal(
      headsupEntries(visibleItems).filter(entry => entry.kind === 'button').length,
      13,
      'separators are recomputed for all 13 visible rows',
    );
    assert.deepEqual(JSON.parse(storage.entries.get(HEADSUP_HIDDEN_STORAGE_KEY)), {
      version: HEADSUP_HIDDEN_STORAGE_VERSION,
      hidden: [],
    });
  });
});

test('a re-shown row returns to its persisted order slot after a move', () => {
  const storage = memoryStorage();
  withLocalStorage(storage, () => {
    resetHeadsUpOrder();
    resetHeadsUpHidden();
    assert.equal(moveHeadsUpItem(FIT, null), true);
    const orderAfterMove = [...headsupOrderSnapshot().order];
    assert.equal(orderAfterMove[orderAfterMove.length - 1], FIT);
    assert.equal(setHeadsUpItemVisible(FIT, false), true);

    const decision = headsupDragInId(dragInSession({
      sourceId: FIT,
      hiddenIds: headsupHiddenSnapshot().hiddenIds,
    }));
    assert.equal(decision, FIT);
    assert.equal(setHeadsUpItemVisible(decision, true), true);
    assert.deepEqual([...headsupOrderSnapshot().order], orderAfterMove, 'the moved order is untouched');
    assert.equal(visibleIds()[visibleIds().length - 1], FIT, 'the row returns to its moved slot');
  });
});

test('dropping a visible row or a non-dialog source leaves the hidden store untouched', () => {
  const storage = memoryStorage();
  withLocalStorage(storage, () => {
    resetHeadsUpOrder();
    resetHeadsUpHidden();
    assert.equal(setHeadsUpItemVisible(SECTION, false), true);
    const snapshotBefore = headsupHiddenSnapshot();
    const writesBefore = storage.writes.length;
    let calls = 0;
    const unsubscribe = subscribeHeadsUpHidden(() => { calls += 1; });
    const sessions = [
      ['visible real row', dragInSession({ sourceId: FIT, hiddenIds: headsupHiddenSnapshot().hiddenIds })],
      ['not hidden row', dragInSession({ sourceId: FIT, hiddenIds: new Set([SECTION]) })],
      ['unknown row', dragInSession({
        sourceId: 'mechanical.headsup.unknown',
        hiddenIds: new Set(['mechanical.headsup.unknown']),
      })],
      ['no drag source', dragInSession({ sourceId: null })],
      ['outside toolbar', dragInSession({
        sourceId: SECTION,
        hiddenIds: headsupHiddenSnapshot().hiddenIds,
        point: OUTSIDE,
      })],
      ['no point', dragInSession({
        sourceId: SECTION,
        hiddenIds: headsupHiddenSnapshot().hiddenIds,
        point: null,
      })],
      ['no toolbar rect', dragInSession({
        sourceId: SECTION,
        hiddenIds: headsupHiddenSnapshot().hiddenIds,
        toolbarRect: null,
      })],
    ];
    for (const [label, session] of sessions) {
      const id = headsupDragInId(session);
      assert.equal(id, null, label);
      if (id !== null) setHeadsUpItemVisible(id, true);
    }
    unsubscribe();
    assert.equal(calls, 0, 'no rejected drop published anything');
    assert.equal(headsupHiddenSnapshot(), snapshotBefore, 'the hidden snapshot is unchanged');
    assert.equal(storage.writes.length, writesBefore, 'no rejected drop wrote storage');
    assert.deepEqual([...headsupHiddenSnapshot().hiddenIds], [SECTION]);
  });
});

test('the dialog wires hidden-row drag start, backdrop dragover/drop and the existing show setter', async () => {
  const source = await readModule(DIALOG);
  assert.match(
    source,
    /import \{[\s\S]*?\bheadsupHiddenSnapshot\b[\s\S]*?\bsetHeadsUpItemVisible\b[\s\S]*?\bsubscribeHeadsUpHidden\b[\s\S]*?\} from '\.\/headsup-hidden-store\.ts';/,
    'the dialog keeps the existing hidden-store subscription and setter',
  );
  assert.ok(source.includes("import { headsupDragPoint } from './headsup-drag-out.ts';"));
  assert.ok(source.includes("import { headsupDragInId } from './headsup-drag-in.ts';"));
  for (const token of [
    'const dragSourceIdRef = useRef<string | null>(null);',
    'const dragPointRef = useRef<',
    'const suppressClickUntil = useRef(0);',
    'const checked = !hiddenIds.has(item.id);',
    'const isHidden = !checked;',
    'draggable={isHidden}',
    'onDragStart={event => {',
    'if (!isHidden) return;',
    "event.dataTransfer.effectAllowed = 'move';",
    "event.dataTransfer.setData('text/plain', item.id);",
    'dragSourceIdRef.current = item.id;',
    'suppressClickUntil.current = Number.POSITIVE_INFINITY;',
    'onDragEnd={() => {',
    'suppressClickUntil.current = Date.now() + 150;',
    'onDragOver={event => {',
    'if (dragSourceIdRef.current === null) return;',
    'event.preventDefault();',
    "event.dataTransfer.dropEffect = 'move';",
    'dragPointRef.current = headsupDragPoint(event.clientX, event.clientY);',
    'onDrop={event => {',
    "const transferred = event.dataTransfer.getData('text/plain');",
    "document.querySelector('.sw-headsup')",
    'toolbar.getBoundingClientRect()',
    'const id = headsupDragInId({',
    'hiddenIds: headsupHiddenSnapshot().hiddenIds,',
    'if (id !== null) setHeadsUpItemVisible(id, true);',
  ]) {
    assert.ok(source.includes(token), `the dialog wires drag in: ${token}`);
  }

  // Hidden rows are the only drag sources: the guard sits inside drag start
  // before the dataTransfer write, and only hidden rows are draggable.
  const dragStartAt = source.indexOf('onDragStart={event => {');
  const guardAt = source.indexOf('if (!isHidden) return;', dragStartAt);
  const setDataAt = source.indexOf("event.dataTransfer.setData('text/plain', item.id);", dragStartAt);
  assert.ok(dragStartAt > 0 && guardAt > dragStartAt && setDataAt > guardAt, 'visible rows are not drag sources');

  // The drop reads the transferred id and coordinates, measures the real
  // toolbar through the helper, then gates the existing show setter on the
  // helper result. A non-dialog drag has no recorded source and is ignored.
  const dropAt = source.indexOf('onDrop={event => {');
  const dropSourceAt = source.indexOf('const sourceId = dragSourceIdRef.current;', dropAt);
  const dropGuardAt = source.indexOf('if (sourceId === null) return;', dropAt);
  const dropPreventAt = source.indexOf('event.preventDefault();', dropAt);
  const helperAt = source.indexOf('headsupDragInId({', dropAt);
  const showAt = source.indexOf('if (id !== null) setHeadsUpItemVisible(id, true);', dropAt);
  assert.ok(dropAt > 0 && dropSourceAt > dropAt && dropGuardAt > dropSourceAt && dropPreventAt > dropAt);
  assert.ok(helperAt > dropGuardAt && showAt > helperAt, 'the helper result gates the show setter');

  // The drop does not dismiss the dialog, so the checkbox can update in place.
  const dropMatch = source.match(/onDrop=\{event => \{([\s\S]*?)\n      \}\}/);
  assert.ok(dropMatch !== null, 'the backdrop wires a drop handler');
  assert.equal(dropMatch[1].includes('onClose'), false, 'showing a row keeps the dialog open');

  // A click trailing the drag is suppressed before the checkbox can toggle.
  const rowClickAt = source.indexOf('onClick={event => {');
  const clickGuardAt = source.indexOf('if (Date.now() >= suppressClickUntil.current) return;', rowClickAt);
  const clickPreventAt = source.indexOf('event.preventDefault();', rowClickAt);
  assert.ok(rowClickAt > 0 && clickGuardAt > rowClickAt && clickPreventAt > clickGuardAt);
  const changeAt = source.indexOf('onChange={event => {');
  const changeSuppressAt = source.indexOf('if (Date.now() < suppressClickUntil.current) {', changeAt);
  const changeSetterAt = source.indexOf('setHeadsUpItemVisible(item.id, event.target.checked);', changeAt);
  assert.ok(changeAt > 0 && changeSuppressAt > changeAt && changeSetterAt > changeSuppressAt);

  assert.equal(source.includes('moveHeadsUpItem'), false, 'the dialog does not reorder rows');
  assert.equal(source.includes('headsupDragOutId'), false, 'the dialog adds no drag-out logic');
  assert.equal(source.match(/yacr\.[A-Za-z0-9._-]+/g), null, 'the dialog names no storage key');
  for (const banned of [
    'localStorage',
    'sessionStorage',
    'indexedDB',
    'invoke(',
    '@tauri-apps',
    "'cad_command'",
    '"cad_command"',
    'queueCadCommand',
    'fetch(',
  ]) {
    assert.equal(source.includes(banned), false, `the dialog must not add ${banned}`);
  }
  assert.equal(/[\u3400-\u9fff\uf900-\ufaff]/.test(source), false, 'the dialog: no hardcoded CJK');
  assert.ok(physicalLines(source) <= 1000, 'the dialog stays under the code-file ceiling');
});

test('the dialog keeps checkbox, close, focus, Escape and backdrop behavior', async () => {
  const source = await readModule(DIALOG);
  for (const token of [
    'const checked = !hiddenIds.has(item.id);',
    'const disabled = checked && visibleCount <= 1;',
    'type="checkbox"',
    'checked={checked}',
    'disabled={disabled}',
    'setHeadsUpItemVisible(item.id, event.target.checked);',
    'htmlFor={checkboxId}',
    'id={checkboxId}',
    'role="dialog"',
    'aria-modal="true"',
    'aria-labelledby="headsup-customize-title"',
    'id="headsup-customize-title"',
    'tabIndex={-1}',
    'data-testid="headsup-customize-dialog"',
    'onPointerDown={event => { if (event.target === event.currentTarget) onClose(); }}',
    'previousFocus.current = document.activeElement;',
    'dialogRef.current?.focus?.({ preventScroll: true });',
    "if (previous instanceof HTMLElement && previous.isConnected) previous.focus({ preventScroll: true });",
    "if (event.key !== 'Escape' || event.isComposing) return;",
    "window.addEventListener('keydown', onKeyDown, true);",
    "import { createPortal } from 'react-dom'",
    'document.body',
    "<IconButton icon=\"close\" size=\"xs\" label={t('layers.close')} onClick={onClose} />",
  ]) {
    assert.ok(source.includes(token), `the dialog keeps ${token}`);
  }
});

test('the pure drag-in module has no DOM, React, storage, IPC, command or CJK', async () => {
  const source = await readModule(DRAG_IN);
  assert.ok(source.includes('export function headsupDragInId'));
  assert.ok(source.includes('export interface HeadsUpDragInSession'));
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
    assert.equal(source.includes(banned), false, `the drag-in decision must not add ${banned}`);
  }
  assert.equal(source.match(/yacr\.[A-Za-z0-9._-]+/g), null, 'the decision names no storage key');
  assert.equal(/[\u3400-\u9fff\uf900-\ufaff]/.test(source), false, 'no hardcoded CJK');
  assert.ok(physicalLines(source) <= 1000, 'the pure module stays under the code-file ceiling');
});

test('drag in adds no command, IPC, storage key, i18n key or stylesheet bleed', async () => {
  const catalogs = COMMAND_CATALOG.map(command => command.id);
  for (const name of [
    'HEADSUPDRAGIN',
    'HEADSUpDRAGIN',
    'headsupDragIn',
    'HEADSUPDROPIN',
    'headsupDropIn',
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

  const hiddenSource = await readModule(HIDDEN_STORE);
  assert.deepEqual(
    [...new Set(hiddenSource.match(/yacr\.[A-Za-z0-9._-]+/g) ?? [])],
    [HEADSUP_HIDDEN_STORAGE_KEY],
    'the hidden store keeps its one key',
  );

  const css = await readModule(CSS);
  const clean = css.replace(/\/\*[\s\S]*?\*\//g, '');
  for (const chunk of clean.split('}')) {
    const open = chunk.indexOf('{');
    if (open === -1) continue;
    const selector = chunk.slice(0, open).trim();
    if (selector === '') continue;
    for (const part of selector.split(',')) {
      assert.ok(part.trim().startsWith(SCOPE), `unscoped selector: ${part.trim()}`);
    }
  }
  for (const token of [
    ".sw-headsup-customize__row[draggable='true']",
    'cursor: grab;',
    'cursor: grabbing;',
  ]) {
    assert.ok(clean.includes(token), `the stylesheet provides ${token}`);
  }
  assert.equal(/display:\s*none/.test(clean), false, 'nothing hides a real row via CSS');
  assert.equal(/https?:|@import|url\(/.test(clean), false, 'no external resource');
});

test('the 13 rows, order, hidden, toolbar drag out and Corner invariants stay intact', async () => {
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
  assert.ok(toolbar.includes('headsupDragOutId,'));
  assert.ok(toolbar.includes('if (sourceId !== null) setHeadsUpItemVisible(sourceId, false);'));
  const dragOut = await readModule(DRAG_OUT);
  assert.ok(dragOut.includes('export function headsupDragOutId'));
  assert.ok(dragOut.includes('export function headsupPointInRect'));
});

test('the drag-in files stay within the code-file size gate', async () => {
  const files = [
    [DRAG_IN, await readModule(DRAG_IN)],
    [DIALOG, await readModule(DIALOG)],
    [TOOLBAR, await readModule(TOOLBAR)],
    [HIDDEN_STORE, await readModule(HIDDEN_STORE)],
    [ORDER_STORE, await readModule(ORDER_STORE)],
    [CSS, await readModule(CSS)],
    [DATA, await readModule(DATA)],
    ['test/headsup-drag-in.test.ts', await readFile(new URL(import.meta.url), 'utf8')],
  ];
  for (const [label, text] of files) {
    const lines = physicalLines(text);
    assert.ok(lines > 0 && lines <= 1000, `${label} has ${lines} lines`);
  }
});
