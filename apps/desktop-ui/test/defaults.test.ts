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
  isBrowserZoomWheel,
  isTextEntryTarget,
} from '../src/defaults.ts';
import { bindProbeInput } from '../src/cad/input.ts';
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
    'capture', 'repeat', 'clipboard', 'selection', 'view', 'history',
  ]);
  const flat = model.sections.flatMap(section => section.items);
  // The detail has an active tool: the contextual Confirm row is offered.
  assert.equal(flat.find(item => item.id === 'capture.confirm').enabled, true);
  // The detail has no `lastCommand`/`canFit`/`hasDocument`, so those items are
  // disabled; the detail's active tool disables the clipboard items.
  assert.equal(flat.find(item => item.id === 'repeat.last').enabled, false);
  assert.equal(flat.find(item => item.id === 'view.fit').enabled, false);
  assert.equal(flat.find(item => item.id === 'clipboard.copy').enabled, false);
  assert.equal(flat.find(item => item.id === 'selection.all').enabled, true);
  // An empty detail is the same honest model, never a throw.
  assert.equal(cadContextMenuRequest().sections.length, 5);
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

test('disposing the guards removes every listener', () => {
  const env = fakeEnvironment();
  const guard = bindBrowserDefaults(env, {});
  assert.deepEqual(
    [...env.handlers.keys()].sort(),
    ['contextmenu', 'gesturechange', 'gestureend', 'gesturestart', 'keydown', 'wheel'],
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
  assert.ok(app.includes('selection: current?.selection ?? null, tool: current?.tool ?? null'));
  // Ctrl+0 is both the app's clean-screen toggle and WebKit's zoom reset: the
  // app owns it before its `defaultPrevented` check, so listener order with the
  // guard cannot disable clean screen.
  assert.ok(app.indexOf("!event.altKey && event.key === '0'")
    < app.indexOf('bindBrowserDefaults(window, {'));
  assert.ok(browserCommandForKey({ key: '0', ctrlKey: true }) === 'zoom-reset');
  assert.ok(isTextEntryTarget({ tagName: 'INPUT' }));
});
