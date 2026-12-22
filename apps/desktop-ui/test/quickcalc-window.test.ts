// Contract tests for QuickCalc's floating-window geometry and official layout.
//
// QuickCalc is the one non-modal calculator float: `position: fixed` in viewport
// coordinates, dragged by its header, closable and reopenable without losing
// where the user put it. The pure arithmetic lives in
// `src/layout/quick-calc-window.ts`, so this suite pins it without a DOM:
//
//   * the first placement is a lower-right corner that is fully on-screen with
//     the promised 16px gutter (not the palette's left dock);
//   * a drag clamps at every edge, and the horizontal clamp still keeps 80px of
//     width visible so the header never becomes ungrabbable;
//   * a viewport too small for the card still keeps the header reachable;
//   * the palette width matches the stylesheet's `min(width, 100vw - 16px)`.
//
// `.ts` by filename only: Node's type stripping runs it, `tsc` never sees it.
import test from 'node:test';
import assert from 'node:assert/strict';

import { readCss, readModule } from './helpers.ts';
import {
  PALETTE_HEADER_HEIGHT,
  PALETTE_MIN_VISIBLE_WIDTH,
} from '../src/layout/palette-window.ts';
import {
  QUICKCALC_BASIC_HEIGHT,
  QUICKCALC_BASIC_WIDTH,
  QUICKCALC_EDGE_MARGIN,
  QUICKCALC_SCIENTIFIC_HEIGHT,
  QUICKCALC_SCIENTIFIC_WIDTH,
  clampQuickCalc,
  defaultQuickCalcGeometry,
  moveQuickCalc,
  normalizeViewport,
  quickCalcNominalHeight,
  quickCalcNominalWidth,
  quickCalcWidth,
} from '../src/layout/quick-calc-window.ts';

const VIEWPORT = { width: 1280, height: 800 };

test('the four function areas share one palette width and height', () => {
  assert.equal(QUICKCALC_BASIC_WIDTH, 280);
  assert.equal(QUICKCALC_SCIENTIFIC_WIDTH, QUICKCALC_BASIC_WIDTH);
  assert.equal(QUICKCALC_BASIC_HEIGHT, 720);
  assert.equal(QUICKCALC_SCIENTIFIC_HEIGHT, QUICKCALC_BASIC_HEIGHT);
  assert.equal(quickCalcNominalWidth('basic'), QUICKCALC_BASIC_WIDTH);
  assert.equal(quickCalcNominalWidth('scientific'), QUICKCALC_BASIC_WIDTH);
  assert.equal(quickCalcNominalHeight('basic'), QUICKCALC_BASIC_HEIGHT);
  assert.equal(quickCalcNominalHeight('scientific'), QUICKCALC_BASIC_HEIGHT);
});

test('the nominal height anchors the expanded palette near the lower-right corner', () => {
  const host = { width: 1920, height: 1011 };
  const placement = defaultQuickCalcGeometry(
    host,
    quickCalcWidth('basic', host.width),
    quickCalcNominalHeight('basic'),
  );
  assert.equal(placement.left + placement.width, host.width - QUICKCALC_EDGE_MARGIN);
  assert.equal(placement.top + QUICKCALC_BASIC_HEIGHT, host.height - QUICKCALC_EDGE_MARGIN);
  assert.ok(placement.top > 0, 'the anchor still opens below the header row');
});

test('the clamp width follows min(nominal, 100vw - 16px)', () => {
  // A desktop viewport gets the full palette width.
  assert.equal(quickCalcWidth('basic', VIEWPORT.width), QUICKCALC_BASIC_WIDTH);
  assert.equal(quickCalcWidth('scientific', VIEWPORT.width), QUICKCALC_BASIC_WIDTH);
  // The 280px floor is also the nominal width, so a narrower viewport keeps the
  // floor and the card stays usable.
  assert.equal(quickCalcWidth('scientific', 400), QUICKCALC_BASIC_WIDTH);
  assert.equal(quickCalcWidth('basic', 300), QUICKCALC_BASIC_WIDTH);
  assert.equal(quickCalcWidth('scientific', 200), 280);
  assert.equal(quickCalcWidth('basic', 200), 280);
  // No measurement is not an instruction: the nominal width is kept.
  assert.equal(quickCalcWidth('scientific', undefined), QUICKCALC_BASIC_WIDTH);
  assert.equal(quickCalcWidth('scientific', Number.NaN), QUICKCALC_BASIC_WIDTH);
  assert.equal(quickCalcWidth('basic', 0), QUICKCALC_BASIC_WIDTH);
});

test('the first placement is a lower-right corner inside the viewport', () => {
  const placement = defaultQuickCalcGeometry(VIEWPORT, quickCalcWidth('basic', VIEWPORT.width));
  assert.deepEqual(placement, { left: 984, top: 64, width: 280 });
  // Fully on-screen with the promised gutter on the right and at the bottom.
  assert.equal(placement.left + placement.width, VIEWPORT.width - QUICKCALC_EDGE_MARGIN);
  assert.equal(placement.top + QUICKCALC_BASIC_HEIGHT, VIEWPORT.height - QUICKCALC_EDGE_MARGIN);
  assert.ok(placement.left >= 0 && placement.top >= 0);
  // Right half, upper-middle: it never drifts to the palette's left dock.
  assert.ok(placement.left > VIEWPORT.width / 2);
  assert.ok(placement.top < VIEWPORT.height / 3);
});

test('a drag clamps at all four edges', () => {
  const start = defaultQuickCalcGeometry(VIEWPORT, quickCalcWidth('basic', VIEWPORT.width));
  // Left: the card may overhang, but 80px of its right edge stays inside.
  assert.equal(moveQuickCalc(start, -10000, 0, VIEWPORT).left, -(start.width - PALETTE_MIN_VISIBLE_WIDTH));
  // Right: 80px of its left edge stays inside.
  assert.equal(moveQuickCalc(start, 10000, 0, VIEWPORT).left, VIEWPORT.width - PALETTE_MIN_VISIBLE_WIDTH);
  // Top: the header can never be dragged above the viewport.
  assert.equal(moveQuickCalc(start, 0, -10000, VIEWPORT).top, 0);
  // Bottom: the whole header stays reachable inside the viewport.
  assert.equal(moveQuickCalc(start, 0, 10000, VIEWPORT).top, VIEWPORT.height - PALETTE_HEADER_HEIGHT);
  // An interior move is exact and never changes the width.
  assert.deepEqual(moveQuickCalc(start, -120, -40, VIEWPORT), { left: 864, top: 24, width: 280 });
});

test('a stored placement is re-clamped after the viewport changes', () => {
  const wide = defaultQuickCalcGeometry({ width: 1600, height: 900 }, QUICKCALC_BASIC_WIDTH);
  const narrow = clampQuickCalc(wide, { width: 640, height: 480 });
  assert.ok(narrow.left <= 640 - PALETTE_MIN_VISIBLE_WIDTH, 'the card is pulled back to the smaller viewport');
  assert.ok(narrow.top + PALETTE_HEADER_HEIGHT <= 480, 'the header stays visible');
  assert.ok(narrow.width <= 640);
});

test('a tiny viewport still keeps the header reachable', () => {
  const tiny = { width: 200, height: 120 };
  const placement = defaultQuickCalcGeometry(
    tiny,
    quickCalcWidth('basic', tiny.width),
    quickCalcNominalHeight('basic'),
  );
  // The floor width is kept (the card overhangs, but it stays usable) and the
  // header is pinned to the top so it can always be grabbed.
  assert.equal(placement.width, 280);
  assert.equal(placement.top, 0);
  assert.ok(placement.top + PALETTE_HEADER_HEIGHT <= tiny.height);
  assert.ok(placement.left >= -(placement.width - PALETTE_MIN_VISIBLE_WIDTH));
  assert.ok(placement.left <= tiny.width - PALETTE_MIN_VISIBLE_WIDTH);
});

test('a missing or non-finite viewport never produces NaN geometry', () => {
  assert.deepEqual(normalizeViewport({ width: Number.NaN, height: Number.POSITIVE_INFINITY }), { width: 0, height: 0 });
  assert.deepEqual(normalizeViewport({ width: -50, height: 100.4 }), { width: 0, height: 100 });
  const placement = defaultQuickCalcGeometry({ width: 0, height: 0 });
  for (const value of [placement.left, placement.top, placement.width]) {
    assert.ok(Number.isFinite(value), 'every placement component is a finite number');
  }
  assert.equal(placement.top, 0);
});

test('QuickCalc is a float, not a modal dialog', async () => {
  const source = await readModule('components/QuickCalcDialog.tsx');
  // No scrim, no modal semantics, no focus trap: the drawing stays usable.
  assert.ok(!source.includes('popup-overlay'));
  assert.doesNotMatch(source, /aria-modal=/);
  assert.ok(!source.includes('useConfirmDialogFocus'));
  // The shared non-modal hook owns Escape/focus restore, and the expression
  // field still gets the focus on open.
  assert.ok(source.includes("import { useSurfacePanelFocus } from './surface-focus.ts';"));
  assert.ok(source.includes('useSurfacePanelFocus(onClose)'));
  assert.ok(source.includes('inputRef.current?.focus'));
  // The dialog identity the router/automation looks for is unchanged.
  assert.ok(source.includes('data-yacr-dialog="quickcalc"'));
  assert.ok(source.includes('role="dialog"'));
  assert.ok(source.includes('tabIndex={-1}'));
});

test('the header drag reuses the shared predicate and pointer capture', async () => {
  const source = await readModule('components/QuickCalcDialog.tsx');
  assert.ok(source.includes("import { isDragHandleTarget } from '../layout/palette-window.ts';"));
  assert.ok(source.includes('isDragHandleTarget(event.target'));
  assert.ok(source.includes('setPointerCapture'));
  assert.ok(source.includes('releasePointerCapture'));
  assert.ok(source.includes('onPointerMove'));
  assert.ok(source.includes('onPointerUp'));
  assert.ok(source.includes('onPointerCancel'));
  // The drag maths goes through the pure helper, not inline arithmetic.
  assert.ok(source.includes('moveQuickCalc('));
  assert.ok(source.includes('clampQuickCalc('));
  assert.ok(source.includes('defaultQuickCalcGeometry('));
  // The position survives close/reopen through a module-level store.
  assert.ok(source.includes('let placement: Placement | null = null;'));
  assert.ok(source.includes('useSyncExternalStore(subscribePlacement'));
});

test('the palette follows the official toolbar, display and four-area order', async () => {
  const source = await readModule('components/QuickCalcDialog.tsx');
  // Toolbar order: Clear, Clear History, Paste, then the four geometry tools
  // and Help.
  const toolbar = [
    'quickcalc.clear',
    'quickcalc.history.clear',
    'quickcalc.paste_command_line',
    'quickcalc.tool.get_coordinates',
    'quickcalc.tool.distance',
    'quickcalc.tool.angle',
    'quickcalc.tool.intersection',
    'quickcalc.tool.help',
  ];
  const toolbarPositions = toolbar.map(key => source.indexOf(`t('${key}')`));
  assert.ok(toolbarPositions.every(position => position >= 0), 'every toolbar button is rendered');
  assert.deepEqual([...toolbarPositions].sort((a, b) => a - b), toolbarPositions,
    'the toolbar keeps the official icon order');
  assert.ok(source.includes('className="quickcalc__toolbar"'));
  assert.ok(source.includes("t('quickcalc.unavailable')"));
  assert.ok(source.includes('shell.setCommand(calcCopyText(calc, bindings))'));
  assert.ok(source.includes('shell.setCommandLineOpen(true)'));
  // History above the input, input above the mode bar, then the four areas.
  const history = source.indexOf('<QuickCalcHistoryPanel');
  const display = source.indexOf('quickcalc__display');
  const modebar = source.indexOf('quickcalc__modebar');
  const keys = source.indexOf('quickcalc__keys');
  const funcs = source.indexOf('quickcalc__funcs');
  const units = source.indexOf('<QuickCalcUnitsPanel');
  const variables = source.indexOf('<QuickCalcVariablesPanel');
  assert.ok(history >= 0 && history < display, 'History is above the input box');
  assert.ok(display < modebar && modebar < keys, 'the mode bar sits above the Number Pad');
  assert.ok(keys < funcs && funcs < units && units < variables,
    'Number Pad, Scientific, Units Conversion, Variables keep the official order');
  assert.ok(source.includes('className="quickcalc__modebar"'));
  assert.ok(source.includes("t('quickcalc.basic_mode')"));
  assert.ok(source.includes('aria-expanded={allOpen}'));
  // Collapsing is per area (four QuickCalcPanelHeader calls) and the More/Less
  // toggle covers all of them.
  assert.equal(source.split('<QuickCalcPanelHeader').length - 1, 2);
  assert.ok(source.includes('toggleAllPanels'));
});

test('the keypad keeps the official five-column rows and wires every key', async () => {
  const source = await readModule('components/QuickCalcDialog.tsx');
  for (const digit of ['7', '8', '9', '4', '5', '6', '1', '2', '3', '0']) {
    assert.ok(source.includes(`tokenKey('${digit}', null, '${digit}', 'digit')`), `digit ${digit} is unchanged`);
  }
  assert.ok(source.includes("tokenKey('.', 'quickcalc.decimal', '.')"));
  assert.ok(source.includes("tokenKey('/', 'quickcalc.divide', '/')"));
  assert.ok(source.includes("tokenKey('*', 'quickcalc.multiply', '*')"));
  assert.ok(source.includes("tokenKey('+', 'quickcalc.plus', '+')"));
  assert.ok(source.includes("tokenKey('-', 'quickcalc.minus', '-')"));
  assert.ok(source.includes("tokenKey('(', 'quickcalc.open_paren', '(')"));
  assert.ok(source.includes("tokenKey(')', 'quickcalc.close_paren', ')')"));
  assert.ok(source.includes("tokenKey('√', 'quickcalc.sci.sqrt', 'sqrt(', 'action')"));
  assert.ok(source.includes("fnKey('pi', 'quickcalc.sci.pi', 'pi')"));
  assert.ok(source.includes("key('=', 'quickcalc.equals', evaluateCalc, 'equals')"));
  assert.ok(source.includes("unaryKey('x²', 'quickcalc.sci.square', 'square')"));
  assert.ok(source.includes("unaryKey('x³', 'quickcalc.sci.cube', 'cube')"));
  assert.ok(source.includes("fnKey('x^y', 'quickcalc.sci.power', '^')"));
  assert.ok(source.includes("unaryKey('1/x', 'quickcalc.sci.inverse', 'inverse')"));
  assert.ok(source.includes("key('MS', 'quickcalc.memory_store', memoryStoreCalc, 'action')"));
  assert.ok(source.includes("key('M+', 'quickcalc.memory_add', memoryAddCalc, 'action')"));
  assert.ok(source.includes("key('MR', 'quickcalc.memory_recall', memoryRecallCalc, 'action')"));
  assert.ok(source.includes("key('MC', 'quickcalc.memory_clear', memoryClearCalc, 'action')"));
  // Every scientific key is implemented by the engine, never a placeholder.
  for (const [face, keyName, token] of [
    ['sin', 'quickcalc.sci.sin', 'sin('],
    ['cos', 'quickcalc.sci.cos', 'cos('],
    ['tan', 'quickcalc.sci.tan', 'tan('],
    ['log', 'quickcalc.sci.log', 'log('],
    ['10^', 'quickcalc.sci.ten_pow', '10^('],
    ['asin', 'quickcalc.sci.asin', 'asin('],
    ['acos', 'quickcalc.sci.acos', 'acos('],
    ['atan', 'quickcalc.sci.atan', 'atan('],
    ['ln', 'quickcalc.sci.ln', 'ln('],
    ['e^x', 'quickcalc.sci.exp', 'exp('],
    ['r2d', 'quickcalc.sci.r2d', 'r2d('],
    ['d2r', 'quickcalc.sci.d2r', 'd2r('],
    ['abs', 'quickcalc.sci.abs', 'abs('],
    ['rnd', 'quickcalc.sci.rnd', 'rnd('],
    ['trunc', 'quickcalc.sci.trunc', 'trunc('],
  ]) {
    assert.ok(
      source.includes(`fnKey('${face}', '${keyName}', '${token}')`),
      `${face} inserts the ${token} token`,
    );
  }
  assert.ok(source.includes('appendCalcToken(state, value)'), 'the function keys share one token transition');
  assert.ok(source.includes('applyCalcUnary(state, kind)'), 'the unary keys share one transform transition');
  assert.ok(source.includes('toggleCalcAngle(state)'), 'the DEG/RAD switch is wired');
  assert.ok(source.includes('inputMode="text"'));
  assert.ok(source.includes('aria-label={label}'));
});

test('the stylesheet stacks the float above quick-view and below the popup layer', async () => {
  const css = await readCss();
  const rule = selector => {
    const match = css.match(new RegExp(`${selector.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')}\\s*\\{([^}]*)\\}`));
    assert.ok(match, `${selector} rule exists`);
    return match[1];
  };
  const window = rule('.quickcalc-window');
  assert.match(window, /position:\s*fixed/);
  assert.match(window, /z-index:\s*55/);
  assert.match(window, /width:\s*min\(280px, calc\(100vw - 16px\)\)/);
  assert.match(window, /max-height:\s*calc\(100vh - var\(--quickcalc-top\) - 16px\)/);
  assert.match(window, /max-height:\s*calc\(100dvh - var\(--quickcalc-top\) - 16px\)/);
  // 55 is above `.quick-view` (50) and the palette layer (10), below `.popup-overlay` (60).
  const quickView = Number(/z-index:\s*(\d+)/.exec(rule('.quick-view'))[1]);
  const overlay = Number(/z-index:\s*(\d+)/.exec(rule('.popup-overlay'))[1]);
  const paletteLayer = Number(/z-index:\s*(\d+)/.exec(rule('.palette-layer'))[1]);
  const own = Number(/z-index:\s*(\d+)/.exec(window)[1]);
  assert.ok(own > quickView && own > paletteLayer, 'the float is above the drawing chrome');
  assert.ok(own < overlay, 'a modal still covers the float');
  // Both key areas use the same five-column module.
  assert.match(rule('.quickcalc__keys'), /repeat\(5, minmax\(0, 1fr\)\)/);
  assert.match(rule('.quickcalc__funcs'), /repeat\(5, minmax\(0, 1fr\)\)/);
  assert.doesNotMatch(rule('.quickcalc__funcs'), /grid-auto-flow:\s*column/);
  assert.ok(css.includes('.quickcalc__toolbar'));
  assert.ok(css.includes('.quickcalc__modebar'));
  assert.ok(css.includes('.quickcalc__section-toggle'));
  // Coarse pointers get 40px touch targets.
  assert.match(css, /@media \(pointer: coarse\) \{[\s\S]*?\.quickcalc__key \{ height: 40px; \}/);
  assert.match(rule('.quickcalc-window__head'), /cursor:\s*grab/);
  // The top edge travels as a variable so the viewport cap never uses `max(240px, …)`
  // to force overflow on a short screen.
  const source = await readModule('components/QuickCalcDialog.tsx');
  assert.ok(source.includes("'--quickcalc-top'"));
  assert.equal(source.includes('max(${MIN_WINDOW_HEIGHT}px'), false);
});
