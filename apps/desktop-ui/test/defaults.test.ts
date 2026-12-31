// The webview-default guards: the native context menu (except in text fields),
// the browser reload/print/page-zoom accelerators, Ctrl+wheel page zoom, and the
// single CAD shortcut-menu hook (which builds the menu model, not a window).
import test from 'node:test';
import assert from 'node:assert/strict';
import {
  CAD_PARTITION_SELECTOR,
  bindBrowserDefaults,
  browserCommandForKey,
  cadContextMenuRequest,
  cadContextMenuState,
  isBrowserZoomWheel,
  isTextEntryTarget,
} from '../src/defaults.ts';
import { bindProbeInput } from '../src/cad/input.ts';
import {
  IDLE_RIGHT_CLICK,
  RIGHT_CLICK_DRAG_THRESHOLD,
  beginRightClick,
  cancelRightClick,
  clearRightClickMenuSuppression,
  endRightClick,
  moveRightClick,
} from '../src/cad/right-click-gesture.ts';
import { readAppSource, readModule } from './helpers.ts';

function fakeTarget() {
  class Target {
    handlers = new Map();
    addEventListener(type, callback) { this.handlers.set(type, callback); }
    removeEventListener(type) { this.handlers.delete(type); }
    emit(type, event = {}) { this.handlers.get(type)?.(event); }
  }
  return new Target();
}

function fakeEnvironment() {
  const env = fakeTarget();
  Object.assign(env, {
    innerWidth: 800,
    innerHeight: 600,
    devicePixelRatio: 1,
    requestAnimationFrame: () => 1,
    cancelAnimationFrame: () => {},
    setTimeout: () => 1,
    clearTimeout: () => {},
    matchMedia: () => fakeTarget(),
    ResizeObserver: class { observe() {} disconnect() {} },
  });
  return env;
}

function contextMenuEvent(target, clientX, clientY) {
  const event = { target, clientX, clientY, prevented: 0, preventDefault() { event.prevented++; } };
  return event;
}

function cadTarget(rect = { left: 100, top: 50, width: 800, height: 600 }) {
  return {
    rect,
    closest(selector) { return selector === CAD_PARTITION_SELECTOR ? this : null; },
    getBoundingClientRect() { return this.rect; },
  };
}

function chromeTarget() {
  return { closest: () => null };
}

test('the context menu is suppressed on chrome and the CAD partition, but not in text fields', () => {
  const env = fakeEnvironment();
  const calls = [];
  bindBrowserDefaults(env, { onContextMenu: detail => calls.push(detail) });

  const outside = contextMenuEvent(chromeTarget(), 10, 10);
  env.emit('contextmenu', outside);
  assert.equal(outside.prevented, 1, 'chrome right-click is prevented');
  assert.equal(calls.length, 0, 'only the CAD partition owns the hook');

  const cad = contextMenuEvent(cadTarget(), 130, 70);
  env.emit('contextmenu', cad);
  assert.equal(cad.prevented, 1, 'the CAD right-click is prevented');
  assert.equal(calls.length, 1, 'the CAD hook fires once');

  // The command line (and the tool text step) keep WebKit's native menu so
  // copy/paste works. The CAD hook never fires for a text target.
  for (const target of [
    { tagName: 'INPUT' },
    { tagName: 'TEXTAREA' },
    { tagName: 'SPAN', closest: selector => (selector === '[contenteditable]' ? {} : null) },
    { tagName: 'DIV', isContentEditable: true },
  ]) {
    const event = contextMenuEvent(target, 130, 70);
    env.emit('contextmenu', event);
    assert.equal(event.prevented, 0, `native menu stays for ${target.tagName}`);
  }
  assert.equal(calls.length, 1, 'no text-entry right-click reaches the CAD hook');
});

test('the CAD hook carries the point relative to the partition plus selection and tool', () => {
  const env = fakeEnvironment();
  const selection = { count: 1, empty: false, rows: [{ handle: 7 }], mixedKeys: [] };
  const tool = { key: 'LINE', step: 2 };
  const calls = [];
  bindBrowserDefaults(env, {
    context: () => ({ selection, tool }),
    onContextMenu: detail => calls.push(detail),
  });

  const event = contextMenuEvent(cadTarget({ left: 100, top: 50, width: 800, height: 600 }), 130, 70);
  env.emit('contextmenu', event);

  assert.equal(event.prevented, 1);
  assert.equal(calls.length, 1, 'exactly one call per right-click');
  assert.deepEqual(calls[0], {
    point: { x: 30, y: 20 },
    selection,
    tool,
  });

  // The shipped hook answers with the pure menu model and nothing else: no DOM,
  // no IPC, no host mutation. Every section is present even when no slice is
  // known, and every item that cannot run is disabled rather than omitted.
  const model = cadContextMenuRequest(calls[0]);
  assert.deepEqual(model.sections.map(section => section.id), [
    'capture', 'repeat', 'recent', 'clipboard', 'selection', 'visibility', 'view', 'history', 'cancel',
  ]);
  const flat = model.sections.flatMap(section => section.items);
  // The detail has an active tool: the contextual Confirm row is offered.
  assert.equal(flat.find(item => item.id === 'capture.confirm').enabled, true);
  // The detail has no `lastCommand`/`history`/`canFit`/`hasDocument`, so those
  // items are disabled; the detail's active tool disables the clipboard items.
  assert.equal(flat.find(item => item.id === 'repeat.last').enabled, false);
  assert.equal(flat.find(item => item.id === 'recent.empty').enabled, false);
  assert.equal(flat.find(item => item.id === 'view.fit').enabled, false);
  assert.equal(flat.find(item => item.id === 'clipboard.copy').enabled, false);
  assert.equal(flat.find(item => item.id === 'selection.all').enabled, true);
  // A live tool is proof that Escape has something to cancel.
  assert.equal(flat.find(item => item.id === 'cancel.command').enabled, true);
  // An empty detail is the same honest model, never a throw.
  assert.equal(cadContextMenuRequest().sections.length, 8);
});

test('reload, print and page-zoom accelerators are blocked even with a text field focused', () => {
  const blocked = [
    [{ key: 'r', ctrlKey: true }, 'reload'],
    [{ key: 'R', ctrlKey: true, shiftKey: true }, 'reload'],
    [{ key: 'F5' }, 'reload'],
    [{ key: 'F5', ctrlKey: true, shiftKey: true }, 'reload'],
    [{ key: '=', ctrlKey: true }, 'zoom-in'],
    [{ key: '+', ctrlKey: true, shiftKey: true }, 'zoom-in'],
    [{ key: '=', ctrlKey: true, code: 'NumpadAdd' }, 'zoom-in'],
    [{ key: '-', ctrlKey: true }, 'zoom-out'],
    [{ key: '_', ctrlKey: true, shiftKey: true }, 'zoom-out'],
    [{ key: '0', ctrlKey: true }, 'zoom-reset'],
    [{ key: ')', ctrlKey: true, shiftKey: true }, 'zoom-reset'],
    [{ key: 'p', ctrlKey: true }, 'print'],
    [{ key: 'P', ctrlKey: true, shiftKey: true }, 'print'],
  ];
  for (const [props, expected] of blocked) {
    const env = fakeEnvironment();
    const seen = [];
    bindBrowserDefaults(env, { onBlocked: command => seen.push(command) });
    const event = { target: { tagName: 'INPUT' }, preventDefault() { event.prevented = true; }, ...props };
    env.emit('keydown', event);
    assert.equal(event.prevented, true, `${props.key} default is prevented`);
    assert.deepEqual(seen, [expected], `${props.key} reports ${expected}`);
  }
});

test('ordinary typing, Enter/Escape, F2/F3 and other chords are not swallowed', () => {
  const env = fakeEnvironment();
  const seen = [];
  bindBrowserDefaults(env, { onBlocked: command => seen.push(command) });
  const allowed = [
    { key: 'a' },
    { key: 'r' },
    { key: 'p' },
    { key: 'Enter' },
    { key: 'Escape', isComposing: true },
    { key: 'F2' },
    { key: 'F3' },
    { key: '0', ctrlKey: false },
    { key: '9', ctrlKey: true },
    { key: 'z', ctrlKey: true, shiftKey: true },
    { key: 'r', altKey: true },
  ];
  for (const props of allowed) {
    const event = { target: { tagName: 'INPUT' }, preventDefault() { event.prevented = true; }, ...props };
    env.emit('keydown', event);
    assert.notEqual(event.prevented, true, `${props.key} is left alone`);
  }
  assert.deepEqual(seen, [], 'no browser command was reported');
});

test('Ctrl+wheel page zoom is blocked; a plain wheel is not', () => {
  const env = fakeEnvironment();
  const seen = [];
  bindBrowserDefaults(env, { onBlocked: command => seen.push(command) });

  const zoom = { ctrlKey: true, preventDefault() { zoom.prevented = true; } };
  env.emit('wheel', zoom);
  assert.equal(zoom.prevented, true);
  assert.deepEqual(seen, ['zoom']);
  assert.equal(isBrowserZoomWheel(zoom), true);

  const pan = { ctrlKey: false, shiftKey: true, preventDefault() { pan.prevented = true; } };
  env.emit('wheel', pan);
  assert.notEqual(pan.prevented, true);
  assert.equal(isBrowserZoomWheel(pan), false);
  assert.deepEqual(seen, ['zoom']);
});

test('WebKit DOM pinch gestures are cancelled so the page never scales', () => {
  // The Safari/WKWebView route: `gesturestart`/`gesturechange`/`gestureend` are
  // the only DOM evidence of a pinch there, and the page must not scale. The CAD
  // zoom is the host's own (Linux: `gtk_bridge::pinch`); this guard never claims
  // to produce it.
  const env = fakeEnvironment();
  const seen = [];
  const binding = bindBrowserDefaults(env, { onBlocked: command => seen.push(command) });

  for (const type of ['gesturestart', 'gesturechange', 'gestureend']) {
    const event = { scale: 1.1, prevented: 0, preventDefault() { event.prevented++; } };
    env.emit(type, event);
    assert.equal(event.prevented, 1, `${type} is prevented`);
  }
  assert.deepEqual(seen, ['zoom', 'zoom', 'zoom'], 'each gesture reports the zoom being blocked');

  // A disposer removes every one of them: no listener outlives the binding.
  binding.dispose();
  for (const type of ['gesturestart', 'gesturechange', 'gestureend', 'wheel']) {
    assert.equal(env.handlers.has(type), false, `${type} listener removed`);
  }
});

test('a right-click still forwards pointer_down as button 2 and a drag as button 1', () => {
  const env = fakeEnvironment();
  const element = fakeTarget();
  element.rect = { left: 0, top: 0, width: 800, height: 600 };
  element.getBoundingClientRect = () => element.rect;
  element.closest = () => null;
  element.parentElement = null;
  let captured = null;
  element.setPointerCapture = id => { captured = id; };
  element.hasPointerCapture = id => captured === id;
  element.releasePointerCapture = id => { captured = null; };
  const inputs = [];
  const lane = { canStart: () => true, push: input => inputs.push(input) };
  const binding = bindProbeInput(element, lane, env);
  bindBrowserDefaults(env, {});

  element.emit('pointerdown', { pointerId: 1, clientX: 5, clientY: 6, button: 2 });
  element.emit('pointerup', { pointerId: 1, clientX: 5, clientY: 6, button: 2 });
  element.emit('pointerdown', { pointerId: 2, clientX: 7, clientY: 8, button: 1 });
  element.emit('pointerup', { pointerId: 2, clientX: 7, clientY: 8, button: 1 });

  const downs = inputs.filter(input => input.kind === 'pointer_down');
  assert.deepEqual(downs.map(input => input.button), [2, 1]);
  assert.deepEqual(downs[0], { kind: 'pointer_down', x: 5, y: 6, button: 2, shift: false, control: false });

  // The context-menu guard never touches the input lane.
  const before = inputs.length;
  const cad = contextMenuEvent(cadTarget(), 10, 10);
  env.emit('contextmenu', cad);
  assert.equal(cad.prevented, 1);
  assert.equal(inputs.length, before, 'right-click suppression adds no input');
  binding.dispose();
});

function menuBinding() {
  const env = fakeEnvironment();
  const calls = [];
  const guard = bindBrowserDefaults(env, { onContextMenu: detail => calls.push(detail) });
  return { env, calls, guard };
}

function rightPointer(event, props = {}) {
  return { target: event, button: 2, pointerId: 1, clientX: 130, clientY: 70, ...props };
}

test('right-click drag classification uses the 4px host threshold and a one-shot suppression', () => {
  assert.equal(RIGHT_CLICK_DRAG_THRESHOLD, 4, 'the same logical-pixel threshold the host uses for drags');
  const armed = beginRightClick(IDLE_RIGHT_CLICK, 10, 10);
  assert.equal(armed.active, true);
  assert.equal(armed.dragged, false);
  assert.equal(moveRightClick(armed, 13.9, 10).dragged, false, '3.9px is still inside the disc');
  assert.equal(moveRightClick(armed, 13.9, 13.9).dragged, true, 'the Euclidean distance is what counts');
  const dragged = moveRightClick(armed, 14, 10);
  assert.equal(dragged.dragged, true, '4px crosses the threshold');
  const released = endRightClick(dragged);
  assert.equal(released.active, false);
  assert.equal(released.dragged, false);
  assert.equal(released.suppressNextMenu, true, 'a drag leaves one late contextmenu to swallow');
  assert.equal(clearRightClickMenuSuppression(released).suppressNextMenu, false);
  const clicked = endRightClick(beginRightClick(IDLE_RIGHT_CLICK, 10, 10));
  assert.equal(clicked.suppressNextMenu, false, 'a click never suppresses the menu');
  const cancelled = cancelRightClick(beginRightClick(IDLE_RIGHT_CLICK, 10, 10));
  assert.equal(cancelled.active, false);
  assert.equal(cancelled.suppressNextMenu, true, 'a cancelled press never opens a late menu');
  // Non-finite coordinates never fabricate a drag.
  assert.equal(moveRightClick(beginRightClick(IDLE_RIGHT_CLICK, 0, 0), Number.NaN, 100).dragged, false);
  assert.equal(beginRightClick(IDLE_RIGHT_CLICK, Number.NaN, Number.NaN).startX, 0);
});

test('a quick secondary release opens the menu whichever side of the release contextmenu arrives', () => {
  // The event arrives after pointerup (the WebKitGTK/Chromium release order).
  {
    const { env, calls } = menuBinding();
    const cad = cadTarget();
    env.emit('pointerdown', rightPointer(cad));
    env.emit('pointerup', rightPointer(cad));
    const event = contextMenuEvent(cad, 130, 70);
    env.emit('contextmenu', event);
    assert.equal(event.prevented, 1, 'the webview menu is still suppressed');
    assert.equal(calls.length, 1, 'the click opens the CAD menu');
    assert.deepEqual(calls[0].point, { x: 30, y: 20 });
  }
  // The event arrives while the button is still down (the press order): the
  // press is held until release so a later drag can still discard it.
  {
    const { env, calls } = menuBinding();
    const cad = cadTarget();
    env.emit('pointerdown', rightPointer(cad));
    const event = contextMenuEvent(cad, 130, 70);
    env.emit('contextmenu', event);
    assert.equal(event.prevented, 1);
    assert.equal(calls.length, 0, 'a press is not a click until it is released');
    env.emit('pointerup', rightPointer(cad));
    assert.equal(calls.length, 1, 'release turns the held press into one click menu');
    assert.deepEqual(calls[0].point, { x: 30, y: 20 });
  }
  // A sub-threshold wobble is still a click: only crossing the threshold drags.
  {
    const { env, calls } = menuBinding();
    const cad = cadTarget();
    env.emit('pointerdown', rightPointer(cad, { clientX: 130, clientY: 70 }));
    env.emit('pointermove', { target: cad, pointerId: 1, clientX: 133, clientY: 70 });
    const event = contextMenuEvent(cad, 133, 70);
    env.emit('contextmenu', event);
    env.emit('pointerup', rightPointer(cad, { clientX: 133, clientY: 70 }));
    assert.equal(calls.length, 1, 'a 3px move stays a click');
    assert.deepEqual(calls[0].point, { x: 33, y: 20 });
  }
});

test('a secondary drag past the threshold never opens the menu and leaves the pointer stream alone', () => {
  {
    // Press-order contextmenu, then the drag crosses the 4px threshold.
    const { env, calls } = menuBinding();
    const cad = cadTarget();
    env.emit('pointerdown', rightPointer(cad));
    env.emit('contextmenu', contextMenuEvent(cad, 130, 70));
    env.emit('pointermove', { target: cad, pointerId: 1, clientX: 134, clientY: 70 });
    env.emit('pointerup', rightPointer(cad, { clientX: 134, clientY: 70 }));
    assert.equal(calls.length, 0, 'a held press that becomes a drag is discarded');
    env.emit('contextmenu', contextMenuEvent(cad, 134, 70));
    assert.equal(calls.length, 0, 'a late contextmenu after the drag is swallowed');
  }
  {
    // Release-order contextmenu: the drag is already complete when it arrives.
    const { env, calls } = menuBinding();
    const cad = cadTarget();
    env.emit('pointerdown', rightPointer(cad));
    env.emit('pointermove', { target: cad, pointerId: 1, clientX: 140, clientY: 70 });
    env.emit('pointerup', rightPointer(cad, { clientX: 140, clientY: 70 }));
    const event = contextMenuEvent(cad, 140, 70);
    env.emit('contextmenu', event);
    assert.equal(event.prevented, 1, 'the native menu is still prevented for a drag');
    assert.equal(calls.length, 0, 'the drawing-area menu never opens for a drag');
    // The next real right-click is a click again.
    env.emit('pointerdown', rightPointer(cad, { pointerId: 2 }));
    env.emit('pointerup', rightPointer(cad, { pointerId: 2 }));
    env.emit('contextmenu', contextMenuEvent(cad, 130, 70));
    assert.equal(calls.length, 1, 'suppression is one-shot, not sticky');
  }
  // A left-button gesture (or a right press outside the partition) never arms
  // the guard: its contextmenu is an ordinary click.
  {
    const { env, calls } = menuBinding();
    const cad = cadTarget();
    env.emit('pointerdown', { target: cad, button: 0, pointerId: 5, clientX: 130, clientY: 70 });
    env.emit('pointermove', { target: cad, pointerId: 5, clientX: 200, clientY: 70 });
    env.emit('pointerup', { target: cad, button: 0, pointerId: 5, clientX: 200, clientY: 70 });
    env.emit('contextmenu', contextMenuEvent(cad, 130, 70));
    assert.equal(calls.length, 1);

    env.emit('pointerdown', rightPointer(chromeTarget()));
    env.emit('pointermove', { target: chromeTarget(), pointerId: 1, clientX: 200, clientY: 70 });
    env.emit('pointerup', rightPointer(chromeTarget(), { clientX: 200, clientY: 70 }));
    env.emit('contextmenu', contextMenuEvent(cad, 130, 70));
    assert.equal(calls.length, 2, 'a drag outside the drawing area does not suppress the drawing-area menu');
  }
  // A cancelled press (pointer cancel or window blur) drops the held menu.
  for (const interrupt of ['pointercancel', 'blur']) {
    const { env, calls } = menuBinding();
    const cad = cadTarget();
    env.emit('pointerdown', rightPointer(cad));
    env.emit('contextmenu', contextMenuEvent(cad, 130, 70));
    env.emit(interrupt, { target: cad, pointerId: 1 });
    env.emit('pointerup', rightPointer(cad));
    env.emit('contextmenu', contextMenuEvent(cad, 130, 70));
    assert.equal(calls.length, 0, `${interrupt} cancels the held press without a late menu`);
  }
});

test('no open drawing yields no drawing-area shortcut menu, with document actions and Cancel gated from status', () => {
  const beforeFirstStatus = cadContextMenuState(
    { point: { x: 10, y: 10 } },
    { status: null, history: [], node: null },
  );
  assert.equal(beforeFirstStatus, null, 'no status yet means no menu');

  const welcome = cadContextMenuState(
    { point: { x: 10, y: 10 } },
    { status: { documentLabel: null, canFit: false, selection: { count: 0 }, tool: null }, history: [], node: null },
  );
  assert.equal(welcome, null, 'the start page has no drawing-area menu');

  const active = cadContextMenuState(
    { point: { x: 10, y: 10 } },
    {
      status: {
        documentLabel: 'Drawing1',
        canFit: true,
        selection: { count: 1 },
        tool: { key: 'LINE', step: 1 },
        gripDrag: false,
      },
      history: ['LINE', 'CIRCLE'],
      node: null,
    },
  );
  assert.ok(active);
  assert.deepEqual(active.point, { x: 10, y: 10 }, 'a missing node keeps the reported point');
  const activeItems = Object.fromEntries(active.menu.sections.flatMap(section => section.items).map(item => [item.id, item]));
  assert.equal(activeItems['repeat.last'].enabled, true);
  assert.equal(activeItems['repeat.last'].command, 'CIRCLE', 'repeat reads the newest real history entry');
  assert.equal(activeItems['recent.0'].command, 'CIRCLE');
  assert.equal(activeItems['recent.1'].command, 'LINE');
  assert.equal(activeItems['cancel.command'].enabled, true, 'a live tool enables Cancel');
  assert.equal(activeItems['cancel.command'].command, 'CANCEL');
  assert.equal(activeItems['clipboard.copy'].enabled, false, 'a capture still blocks the clipboard');

  const idle = cadContextMenuState(
    { point: { x: 10, y: 10 } },
    {
      status: {
        documentLabel: 'Drawing1',
        canFit: true,
        selection: { count: 1 },
        tool: null,
        gripDrag: false,
        gripSession: null,
        pendingPrompt: null,
      },
      history: ['LINE'],
      node: null,
    },
  );
  assert.ok(idle);
  const idleItems = Object.fromEntries(idle.menu.sections.flatMap(section => section.items).map(item => [item.id, item]));
  assert.equal(idleItems['cancel.command'].enabled, false, 'nothing owns input, so Cancel is disabled');
  assert.equal(typeof idleItems['cancel.command'].pendingKey, 'string');
  assert.equal(idleItems['clipboard.paste'].enabled, true, 'without a published clipboard fact paste stays enabled for the host to accept or refuse');
  // The status above publishes no `clipboard` block (an older host), so
  // `clipboardHasContent` stays undefined and paste is never gated on a locally
  // guessed empty clipboard.

  // A published empty clipboard (a live session's `clipboard: { length: 0 }`)
  // disables the three paste rows with the catalog's clipboard-empty sentence,
  // while copy/cut still depend only on the selection.
  const empty = cadContextMenuState(
    { point: { x: 10, y: 10 }, selection: { count: 1 } },
    {
      status: {
        documentLabel: 'Drawing1',
        canFit: true,
        selection: { count: 1 },
        tool: null,
        gripDrag: false,
        gripSession: null,
        pendingPrompt: null,
        clipboard: { length: 0 },
      },
      history: ['LINE'],
      node: null,
    },
  );
  assert.ok(empty);
  const emptyItems = Object.fromEntries(empty.menu.sections.flatMap(section => section.items).map(item => [item.id, item]));
  for (const id of ['clipboard.paste', 'clipboard.pasteorig', 'clipboard.pasteblock']) {
    assert.equal(emptyItems[id].enabled, false, `${id} with an empty clipboard`);
    assert.equal(emptyItems[id].pendingKey, 'draw.error.clipboard_empty', `${id} reports the empty clipboard`);
  }
  assert.equal(emptyItems['clipboard.copy'].enabled, true, 'copy still needs only a selection');
  assert.equal(emptyItems['clipboard.cut'].enabled, true, 'cut still needs only a selection');

  // A published non-empty clipboard enables all three paste rows.
  const filled = cadContextMenuState(
    { point: { x: 10, y: 10 }, selection: { count: 1 } },
    {
      status: {
        documentLabel: 'Drawing1',
        canFit: true,
        selection: { count: 1 },
        tool: null,
        gripDrag: false,
        gripSession: null,
        pendingPrompt: null,
        clipboard: { length: 2 },
      },
      history: ['LINE'],
      node: null,
    },
  );
  assert.ok(filled);
  const filledItems = Object.fromEntries(filled.menu.sections.flatMap(section => section.items).map(item => [item.id, item]));
  for (const id of ['clipboard.paste', 'clipboard.pasteorig', 'clipboard.pasteblock']) {
    assert.equal(filledItems[id].enabled, true, `${id} with entries on the clipboard`);
    assert.equal(filledItems[id].pendingKey, undefined, `${id} has no refusal with entries on the clipboard`);
  }
});

test('the hook context carries the status clipboard fact to the paste rows', () => {
  // The hook's `context` slice is what the production `use-context-menu` feeds
  // from `statusRef`; `bindBrowserDefaults` forwards it unchanged into the menu
  // builder, which turns an empty clipboard into the three disabled pastes.
  const env = fakeEnvironment();
  const calls = [];
  bindBrowserDefaults(env, {
    context: () => ({ selection: { count: 1 }, tool: null, clipboardHasContent: false }),
    onContextMenu: detail => calls.push(detail),
  });
  env.emit('contextmenu', contextMenuEvent(cadTarget(), 130, 70));
  assert.equal(calls.length, 1);
  assert.equal(calls[0].clipboardHasContent, false, 'the context slice is forwarded unchanged');
  const items = Object.fromEntries(
    cadContextMenuRequest({ ...calls[0], hasDocument: true, canFit: true })
      .sections.flatMap(section => section.items).map(item => [item.id, item]),
  );
  for (const id of ['clipboard.paste', 'clipboard.pasteorig', 'clipboard.pasteblock']) {
    assert.equal(items[id].enabled, false, `${id} is gated by the hook's clipboard fact`);
    assert.equal(items[id].pendingKey, 'draw.error.clipboard_empty');
  }
  assert.equal(items['clipboard.copy'].enabled, true, 'copy is not gated by the clipboard fact');
});

test('disposing the guards removes every listener', () => {
  const env = fakeEnvironment();
  const guard = bindBrowserDefaults(env, {});
  assert.deepEqual(
    [...env.handlers.keys()].sort(),
    ['blur', 'contextmenu', 'gesturechange', 'gestureend', 'gesturestart', 'keydown', 'pointercancel', 'pointerdown', 'pointermove', 'pointerup', 'wheel'],
  );
  guard.dispose();
  assert.equal(env.handlers.size, 0);
});

test('the app shell installs the guards after its shortcuts, with status context', async () => {
  // The shortcut handler and the guard are two seams now; `App.tsx` calls the
  // shortcut hook first, so read them in that composition order.
  const app = `${await readModule('shell/use-shell-shortcuts.ts')}\n${await readModule('shell/use-context-menu.ts')}`;
  assert.ok(app.includes("import { bindBrowserDefaults, cadContextMenuState } from '../defaults.ts';"));
  assert.ok(app.includes("import { isTextEntryTarget } from '../defaults.ts';"));
  assert.ok(app.includes('bindBrowserDefaults(window, {'));
  assert.ok(app.includes('selection: current?.selection ?? null'));
  assert.ok(app.includes('tool: current?.tool ?? null'));
  assert.ok(app.includes("import { clipboardHasContentOf } from '../cad/cad-status.ts';"));
  assert.ok(app.includes('clipboardHasContent: clipboardHasContentOf(current)'), 'the hook reads the status clipboard fact');
  // Ctrl+0 is both the app's clean-screen toggle and WebKit's zoom reset: the
  // app owns it before its `defaultPrevented` check, so listener order with the
  // guard cannot disable clean screen.
  assert.ok(app.indexOf("!event.altKey && event.key === '0'")
    < app.indexOf('bindBrowserDefaults(window, {'));
  assert.ok(browserCommandForKey({ key: '0', ctrlKey: true }) === 'zoom-reset');
  assert.ok(isTextEntryTarget({ tagName: 'INPUT' }));
});
