// The start page owns the whole workspace while no drawing is visible.
//
// It is an opaque full-workspace overlay above the CAD partition (so the
// welcome page fills the screen and no blank canvas / crosshair shows through),
// while `.workspace__canvas` stays mounted underneath: its rect keeps the host
// session alive and its open/new capabilities admitted. Document-scoped chrome
// (domain toolbar/tray, navigation dock) is not rendered on the start page.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCss, readModule } from './helpers.ts';

test('the start page covers the workspace above the CAD partition', async () => {
  const workspace = await readModule('components/Workspace.tsx');
  assert.ok(workspace.includes('const showStart = !shell.documentVisible;'));
  assert.ok(workspace.includes('const leftOpen = showStart;'));
  // The partition remains mounted (the host needs its rect/session for
  // OPEN/NEW) but the start overlay paints above it.
  assert.ok(workspace.indexOf('"workspace__left"') < workspace.indexOf('"workspace__canvas"'));
  assert.ok(workspace.includes('{showStart ? <StartPanel /> : null}'));

  const css = await readCss();
  const left = css.match(/\.workspace__left\s*\{([^}]*)\}/);
  assert.ok(left, 'the start column base rule exists');
  assert.match(left[1], /background:\s*var\(--chrome-3\)/, 'the start page is opaque');
  const open = css.match(/\.workspace__left\.is-open\s*\{([^}]*)\}/);
  assert.ok(open, 'the open start page rule exists');
  assert.match(open[1], /position:\s*absolute/);
  assert.match(open[1], /inset:\s*0/);
  assert.match(open[1], /z-index:\s*8/);
  // Above the viewball (6) / dock (5) and below the floating palette layer (10).
  const palette = css.match(/\.palette-layer\s*\{([^}]*)\}/);
  assert.ok(palette && /z-index:\s*10/.test(palette[1]));
});

test('document chrome is absent on the start page', async () => {
  const workspace = await readModule('components/Workspace.tsx');
  assert.ok(workspace.includes('!viewer && !showStart ? <DomainToolbar /> : null'));
  assert.ok(workspace.includes("!showStart && traySide === 'left'"));
  assert.ok(workspace.includes("!showStart && traySide === 'right'"));
  assert.ok(workspace.includes('{showStart ? null : <NavigationDock />}'));
});

test('the start panel is a full-page two-column layout with a compact stack', async () => {
  const panel = await readModule('components/StartPanel.tsx');
  assert.ok(panel.includes('className="start-panel"'));
  assert.ok(panel.includes('start-panel__lead'));
  assert.ok(panel.includes('start-panel__lists'));
  const css = await readCss();
  const body = css.match(/\.start-panel__body\s*\{([^}]*)\}/);
  assert.ok(body && /grid-template-columns:/.test(body[1]));
  assert.ok(css.includes('@media (max-width: 900px)'));
  assert.ok(css.includes('grid-template-columns: minmax(0, 1fr)'));
});
