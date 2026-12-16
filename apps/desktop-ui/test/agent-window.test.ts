// Contract tests for the AI Agent floating window: default placement math and
// the host wiring to the shared FloatingWindow (viewport container, both-axis
// resize, header drag handle, no docked flex space).
import test from 'node:test';
import assert from 'node:assert/strict';
import {
  AGENT_WINDOW_MAX_WIDTH,
  AGENT_WINDOW_MIN_HEIGHT,
  AGENT_WINDOW_MIN_WIDTH,
  AGENT_WINDOW_RIGHT_MARGIN,
  defaultAgentWindowGeometry,
} from '../src/layout/agent-window.ts';
import { readModule } from './helpers.ts';

test('the agent window opens on the right, inside the viewport, with resize limits', () => {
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
  // A small viewport clamps the window instead of producing off-screen size.
  const small = defaultAgentWindowGeometry({ width: 360, height: 360 });
  assert.ok(small.width >= 0);
  assert.ok(small.left >= 0);
  assert.ok(small.top >= 0);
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
