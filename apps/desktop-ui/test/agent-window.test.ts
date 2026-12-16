// Contract tests for the AI Agent floating window: default placement math and
// the host wiring to the shared FloatingWindow (viewport container, both-axis
// resize, header drag handle, no docked flex space).
import test from 'node:test';
import assert from 'node:assert/strict';
import {
  AGENT_WINDOW_DEFAULT_HEIGHT_SHARE,
  AGENT_WINDOW_DEFAULT_WIDTH,
  AGENT_WINDOW_DEFAULT_WIDTH_SHARE,
  AGENT_WINDOW_MAX_DEFAULT_HEIGHT,
  AGENT_WINDOW_MAX_DEFAULT_WIDTH,
  AGENT_WINDOW_MAX_WIDTH,
  AGENT_WINDOW_MIN_DEFAULT_HEIGHT,
  AGENT_WINDOW_MIN_HEIGHT,
  AGENT_WINDOW_MIN_WIDTH,
  AGENT_WINDOW_RIGHT_MARGIN,
  defaultAgentWindowGeometry,
} from '../src/layout/agent-window.ts';
import { readModule } from './helpers.ts';

test('the agent window opens on the right, responsive to the viewport, with resize limits', () => {
  const viewport = { width: 1280, height: 800 };
  const geometry = defaultAgentWindowGeometry(viewport);
  assert.ok(geometry.width >= AGENT_WINDOW_MIN_WIDTH);
  assert.ok(geometry.width <= AGENT_WINDOW_MAX_WIDTH);
  assert.ok(geometry.height >= AGENT_WINDOW_MIN_HEIGHT);
  assert.ok(geometry.left >= 0);
  assert.ok(geometry.top >= 0);
  assert.ok(geometry.left + geometry.width <= viewport.width);
  assert.ok(geometry.top + geometry.height <= viewport.height);
  assert.equal(geometry.left + geometry.width, viewport.width - AGENT_WINDOW_RIGHT_MARGIN);
  // The old 420px card was too narrow for settings; the default follows the
  // viewport share with a comfortable floor and stays within the max default.
  assert.equal(AGENT_WINDOW_DEFAULT_WIDTH_SHARE, 0.38);
  assert.equal(AGENT_WINDOW_DEFAULT_HEIGHT_SHARE, 0.86);
  assert.equal(AGENT_WINDOW_MAX_DEFAULT_WIDTH, 760);
  assert.equal(AGENT_WINDOW_MIN_DEFAULT_HEIGHT, 520);
  assert.equal(AGENT_WINDOW_MAX_DEFAULT_HEIGHT, 900);
  assert.equal(geometry.width, Math.max(AGENT_WINDOW_DEFAULT_WIDTH, Math.round(1280 * 0.38)));
  assert.equal(geometry.height, Math.round(800 * 0.86));
  // A wide viewport grows to the cap, and a small one still gives a comfortable
  // box inside the screen.
  const wide = defaultAgentWindowGeometry({ width: 2400, height: 1400 });
  assert.equal(wide.width, AGENT_WINDOW_MAX_DEFAULT_WIDTH);
  assert.equal(wide.height, AGENT_WINDOW_MAX_DEFAULT_HEIGHT);
  assert.ok(wide.left + wide.width <= 2400 && wide.top + wide.height <= 1400);
  const mid = defaultAgentWindowGeometry({ width: 1920, height: 1080 });
  assert.equal(mid.width, Math.round(1920 * 0.38));
  assert.equal(mid.height, AGENT_WINDOW_MAX_DEFAULT_HEIGHT);
  const compact = defaultAgentWindowGeometry({ width: 800, height: 600 });
  assert.equal(compact.width, AGENT_WINDOW_DEFAULT_WIDTH);
  assert.equal(compact.height, AGENT_WINDOW_MIN_DEFAULT_HEIGHT);
  // A small viewport clamps the window instead of producing off-screen size.
  const small = defaultAgentWindowGeometry({ width: 360, height: 360 });
  assert.ok(small.width >= 0 && small.width <= 360);
  assert.ok(small.height >= 0 && small.height <= 360);
  assert.ok(small.left >= 0);
  assert.ok(small.top >= 0);
  assert.ok(small.left + small.width <= 360);
  assert.ok(small.top + small.height <= 360);
  // A missing/zero viewport is non-negative and finite.
  assert.deepEqual(defaultAgentWindowGeometry({ width: 0, height: 0 }), { left: 0, top: 0, width: 0, height: 0 });
  for (const value of Object.values(defaultAgentWindowGeometry({ width: Number.NaN, height: -4 }))) {
    assert.ok(Number.isFinite(value));
  }
});

test('the plugin sidebar uses the shared viewport FloatingWindow with drag and both-axis resize', async () => {
  const sidebar = await readModule('components/PluginSidebar.tsx');
  assert.ok(sidebar.includes("from './FloatingWindow.tsx'"));
  assert.ok(sidebar.includes('container="viewport"'));
  assert.ok(sidebar.includes('dragHandle=".agent-sidebar__head"'));
  assert.ok(sidebar.includes('axes="both"'));
  assert.ok(sidebar.includes('windowKey="agent-sidebar"'));
  assert.ok(sidebar.includes('defaultGeometry={defaultAgentWindowGeometry}'));
  assert.ok(sidebar.includes("t('agent.resize')"));
  // Desktop no longer reserves a flex column for the agent; compact keeps its
  // overlay class instead.
  const workspace = await readModule('components/Workspace.tsx');
  assert.ok(workspace.includes('mobileSidebarOpen'));
  assert.ok(workspace.includes("shell.mobile && activeSidebar !== null"));
});
