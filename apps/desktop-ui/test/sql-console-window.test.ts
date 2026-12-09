// Contract tests for the floating SQL console's geometry.
//
// The console is a non-modal `position: fixed` viewport window: the title bar
// drags it, the edges/corner resize it in both axes, and the placement is
// remembered for the document's lifetime. The pure arithmetic lives in
// `src/layout/sql-console-window.ts`, so this suite pins it without a DOM:
//
//   * the first placement matches the old docked card (lower-right, 24px right,
//     64px bottom) and stays fully on-screen;
//   * a drag clamps at every edge while keeping the size;
//   * both axes resize within their min/max bounds;
//   * a stored placement re-clamps after the viewport shrinks.
//
// `.ts` by filename only: Node's type stripping runs it, `tsc` never sees it.
import test from 'node:test';
import assert from 'node:assert/strict';

import {
  PALETTE_MIN_VISIBLE_WIDTH,
} from '../src/layout/palette-window.ts';
import { readCss, readModule } from './helpers.ts';
import {
  SQL_CONSOLE_DEFAULT_WIDTH,
  SQL_CONSOLE_EDGE_MARGIN,
  SQL_CONSOLE_BOTTOM_MARGIN,
  SQL_CONSOLE_MAX_WIDTH,
  SQL_CONSOLE_MIN_HEIGHT,
  SQL_CONSOLE_MIN_WIDTH,
  clampSqlConsoleGeometry,
  defaultSqlConsoleGeometry,
  moveSqlConsoleGeometry,
  resizeSqlConsoleGeometry,
} from '../src/layout/sql-console-window.ts';

const VIEWPORT = { width: 1280, height: 800 };

test('the first placement keeps the old docked lower-right card', () => {
  const placement = defaultSqlConsoleGeometry(VIEWPORT);
  assert.deepEqual(placement, {
    left: VIEWPORT.width - SQL_CONSOLE_EDGE_MARGIN - SQL_CONSOLE_DEFAULT_WIDTH,
    top: VIEWPORT.height - SQL_CONSOLE_BOTTOM_MARGIN - 560,
    width: SQL_CONSOLE_DEFAULT_WIDTH,
    height: 560,
  });
  // Fully on-screen with the promised gutters on the right and at the bottom.
  assert.equal(placement.left + placement.width, VIEWPORT.width - SQL_CONSOLE_EDGE_MARGIN);
  assert.equal(placement.top + placement.height, VIEWPORT.height - SQL_CONSOLE_BOTTOM_MARGIN);
  assert.ok(placement.left >= 0 && placement.top >= 0);
});

test('a drag clamps at all four edges and never changes the size', () => {
  const start = defaultSqlConsoleGeometry(VIEWPORT);
  const left = moveSqlConsoleGeometry(start, -10000, 0, VIEWPORT);
  assert.equal(left.left, -(start.width - PALETTE_MIN_VISIBLE_WIDTH));
  const right = moveSqlConsoleGeometry(start, 10000, 0, VIEWPORT);
  assert.equal(right.left, VIEWPORT.width - PALETTE_MIN_VISIBLE_WIDTH);
  assert.equal(moveSqlConsoleGeometry(start, 0, -10000, VIEWPORT).top, 0);
  assert.equal(
    moveSqlConsoleGeometry(start, 0, 10000, VIEWPORT).top,
    VIEWPORT.height - start.height,
    'a both-axis window keeps its bottom edge (and grips) on-screen',
  );
  const interior = moveSqlConsoleGeometry(start, -120, -80, VIEWPORT);
  assert.equal(interior.left, start.left - 120);
  assert.equal(interior.top, start.top - 80);
  assert.equal(interior.width, start.width);
  assert.equal(interior.height, start.height);
});

test('both axes resize within their bounds', () => {
  const start = defaultSqlConsoleGeometry(VIEWPORT);
  assert.equal(resizeSqlConsoleGeometry(start, 10000, 10000, VIEWPORT).width, SQL_CONSOLE_MAX_WIDTH);
  assert.equal(resizeSqlConsoleGeometry(start, 10000, 10000, VIEWPORT).height, VIEWPORT.height);
  assert.equal(resizeSqlConsoleGeometry(start, 10, 10, VIEWPORT).width, SQL_CONSOLE_MIN_WIDTH);
  assert.equal(resizeSqlConsoleGeometry(start, 10, 10, VIEWPORT).height, SQL_CONSOLE_MIN_HEIGHT);
  const grown = resizeSqlConsoleGeometry(start, 900, 480, VIEWPORT);
  assert.equal(grown.width, 900);
  assert.equal(grown.height, 480);
  assert.equal(grown.left, start.left);
  assert.equal(grown.top, start.top);
});

test('a stored placement is re-clamped after the viewport shrinks', () => {
  const wide = defaultSqlConsoleGeometry({ width: 1600, height: 900 });
  const narrow = clampSqlConsoleGeometry(wide, { width: 640, height: 480 });
  assert.ok(narrow.width <= 640);
  assert.ok(narrow.height <= 480);
  assert.ok(narrow.left <= 640 - PALETTE_MIN_VISIBLE_WIDTH, 'the console is pulled back inside the viewport');
  assert.equal(narrow.top, 0, 'the console is pulled fully inside the viewport');
  assert.ok(narrow.top + narrow.height <= 480, 'bottom grips stay reachable');
});

test('a missing or non-finite viewport never produces NaN geometry', () => {
  const placement = defaultSqlConsoleGeometry({ width: Number.NaN, height: Number.POSITIVE_INFINITY });
  for (const value of [placement.left, placement.top, placement.width, placement.height]) {
    assert.ok(Number.isFinite(value), 'every placement component is a finite number');
  }
  assert.ok(placement.width >= SQL_CONSOLE_MIN_WIDTH);
  assert.ok(placement.height >= SQL_CONSOLE_MIN_HEIGHT);
});

test('the console delegates window behaviour to the shared container', async () => {
  const source = await readModule('sql/SqlConsole.tsx');
  // No hand-rolled window logic in the panel: placement, drag, resize and the
  // store all live in the shared container.
  assert.ok(source.includes("import { FloatingWindow } from '../components/FloatingWindow.tsx';"));
  assert.ok(source.includes('container="viewport"'));
  assert.ok(source.includes('axes="both"'));
  assert.ok(source.includes('dragHandle=".sql-console__header"'));
  assert.ok(source.includes('defaultGeometry={defaultSqlConsoleGeometry}'));
  for (const forbidden of ['setPointerCapture', 'onPointerMove', 'onPointerUp', 'useSyncExternalStore']) {
    assert.equal(source.includes(forbidden), false, `the console must not own ${forbidden}`);
  }
  const container = await readModule('components/FloatingWindow.tsx');
  assert.ok(container.includes('setPointerCapture'));
  assert.ok(container.includes('releasePointerCapture'));
  assert.ok(container.includes('onPointerMove'));
  assert.ok(container.includes('onPointerUp'));
  assert.ok(container.includes('onPointerCancel'));
  assert.ok(container.includes('moveFloatingGeometry('));
  assert.ok(container.includes('resizeFloatingGeometry('));
  // Both-axis frames render the three grips; the corner is keyboard-live.
  assert.ok(container.includes('__resize--east'));
  assert.ok(container.includes('__resize--south'));
  assert.ok(container.includes('__resize--southeast'));
  assert.ok(container.includes('onKeyDown={onKeyDown}'));
  // The placement survives close/reopen through the keyed module store.
  assert.ok(container.includes('const STATES = new Map<string, WindowState>();'));
  assert.ok(container.includes('useSyncExternalStore'));
});

test('the stylesheet floats the console and paints the resize grips', async () => {
  const css = await readCss();
  const rule = selector => {
    const match = css.match(new RegExp(`${selector.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')}\\s*\\{([^}]*)\\}`));
    assert.ok(match, `${selector} rule exists`);
    return match[1];
  };
  const panel = rule('.sql-console');
  assert.match(panel, /position:\s*fixed/);
  assert.match(panel, /box-sizing:\s*border-box/);
  assert.doesNotMatch(panel, /right:\s*24px/, 'placement comes from the geometry store, not the dock edge');
  assert.doesNotMatch(panel, /bottom:\s*64px/);
  assert.match(rule('.sql-console__header'), /cursor:\s*grab/);
  assert.match(rule('.sql-console__body'), /flex-direction:\s*row/);
  assert.match(rule('.sql-console__body'), /overflow:\s*hidden/);
  assert.match(rule('.sql-console__main'), /overflow:\s*auto/);
  assert.match(rule('.sql-console__resize--east'), /cursor:\s*ew-resize/);
  assert.match(rule('.sql-console__resize--south'), /cursor:\s*ns-resize/);
  assert.match(rule('.sql-console__resize--southeast'), /cursor:\s*nwse-resize/);
});
