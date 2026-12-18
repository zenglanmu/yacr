// QPLOCATION Quick Properties placement: pure pointer->clamped geometry,
// 0/1/missing mapping, passive pointer tracking and the window source contract.
import test from 'node:test';
import assert from 'node:assert/strict';
import {
  quickPropertiesGeometry,
  quickPropertiesWidth,
} from '../src/properties/quick-properties.ts';
import {
  QUICK_PROPERTIES_CURSOR_HEIGHT,
  QUICK_PROPERTIES_CURSOR_OFFSET,
  QUICK_PROPERTIES_VIEWPORT_MARGIN,
  lastQuickPropertiesPointer,
  quickPropertiesCursorGeometry,
  quickPropertiesGeometryForLocation,
  quickPropertiesPlacementMode,
  recordQuickPropertiesPointer,
  resetQuickPropertiesPointer,
  startQuickPropertiesPointerTracking,
  stopQuickPropertiesPointerTracking,
} from '../src/properties/quick-properties-position.ts';
import { readCatalog, readModule } from './helpers.ts';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');

test('QPLOCATION maps 0 to cursor placement and 1 / missing to the fixed default', () => {
  assert.equal(quickPropertiesPlacementMode(0), 'cursor');
  assert.equal(quickPropertiesPlacementMode(1), 'static');
  assert.equal(quickPropertiesPlacementMode(null), 'static');
  const layer = { width: 1200, height: 800 };
  const pointer = { x: 300, y: 200 };
  const cursor = quickPropertiesGeometryForLocation(0, pointer, layer);
  assert.equal(cursor.left, 300 + QUICK_PROPERTIES_CURSOR_OFFSET);
  assert.equal(cursor.top, 200 + QUICK_PROPERTIES_CURSOR_OFFSET);
  assert.equal(cursor.width, 268);
  assert.deepEqual(quickPropertiesGeometryForLocation(1, pointer, layer), quickPropertiesGeometry(1200));
  assert.deepEqual(quickPropertiesGeometryForLocation(null, pointer, layer), quickPropertiesGeometry(1200));
  // Cursor-dependent with no known pointer yet falls back to the fixed default.
  assert.deepEqual(quickPropertiesGeometryForLocation(0, null, layer), quickPropertiesGeometry(1200));
  assert.deepEqual(quickPropertiesGeometryForLocation(0, { x: Number.NaN, y: 10 }, layer), quickPropertiesGeometry(1200));
});

test('cursor placement flips and clamps inside the viewport with a margin', () => {
  const layer = { width: 1200, height: 800 };
  // Near the bottom-right: flip to the left/above the pointer, then clamp.
  const corner = quickPropertiesCursorGeometry({ x: 1150, y: 780 }, layer);
  assert.equal(corner.left, 1150 - QUICK_PROPERTIES_CURSOR_OFFSET - 268);
  assert.equal(corner.top, 780 - QUICK_PROPERTIES_CURSOR_OFFSET - QUICK_PROPERTIES_CURSOR_HEIGHT);
  assert.ok(corner.left >= QUICK_PROPERTIES_VIEWPORT_MARGIN);
  assert.ok(corner.left + corner.width <= 1200 - QUICK_PROPERTIES_VIEWPORT_MARGIN);
  assert.ok(corner.top >= QUICK_PROPERTIES_VIEWPORT_MARGIN);
  assert.ok(corner.top + QUICK_PROPERTIES_CURSOR_HEIGHT <= 800 - QUICK_PROPERTIES_VIEWPORT_MARGIN);
  // Beyond either edge (negative or huge pointer) clamps to the margins.
  const low = quickPropertiesCursorGeometry({ x: -500, y: -400 }, layer);
  assert.equal(low.left, QUICK_PROPERTIES_VIEWPORT_MARGIN);
  assert.equal(low.top, QUICK_PROPERTIES_VIEWPORT_MARGIN);
  const high = quickPropertiesCursorGeometry({ x: 5000, y: 5000 }, layer);
  assert.equal(high.left, 1200 - QUICK_PROPERTIES_VIEWPORT_MARGIN - 268);
  assert.equal(high.top, 800 - QUICK_PROPERTIES_VIEWPORT_MARGIN - QUICK_PROPERTIES_CURSOR_HEIGHT);
  // A tiny viewport caps the width and still keeps the box inside.
  const tiny = quickPropertiesCursorGeometry({ x: 100, y: 50 }, { width: 200, height: 100 });
  assert.equal(tiny.width, 200);
  assert.equal(tiny.left, QUICK_PROPERTIES_VIEWPORT_MARGIN);
  assert.equal(tiny.top, QUICK_PROPERTIES_VIEWPORT_MARGIN);
  // Missing viewport size uses the same 1280x800 fallback as the static default.
  const fallback = quickPropertiesCursorGeometry({ x: 10, y: 10 }, undefined);
  assert.equal(fallback.width, quickPropertiesWidth(undefined));
  assert.equal(fallback.left, 10 + QUICK_PROPERTIES_CURSOR_OFFSET);
  assert.equal(fallback.top, 10 + QUICK_PROPERTIES_CURSOR_OFFSET);
});

test('the pointer tracker records finite positions and releases safely without a window', () => {
  resetQuickPropertiesPointer();
  assert.equal(lastQuickPropertiesPointer(), null);
  recordQuickPropertiesPointer({ clientX: 300, clientY: 200 });
  assert.deepEqual(lastQuickPropertiesPointer(), { x: 300, y: 200 });
  recordQuickPropertiesPointer({ clientX: Number.NaN, clientY: 10 });
  recordQuickPropertiesPointer({ clientX: 10, clientY: Number.POSITIVE_INFINITY });
  assert.deepEqual(lastQuickPropertiesPointer(), { x: 300, y: 200 }, 'non-finite moves are ignored');
  const release = startQuickPropertiesPointerTracking();
  assert.equal(typeof release, 'function');
  release();
  release();
  resetQuickPropertiesPointer();
  assert.equal(lastQuickPropertiesPointer(), null);
});

test('module-level pointer tracking starts before mount so the first display anchors at the pointer', () => {
  // Simulate the browser window that receives pointer moves before
  // QuickPropertiesWindow is mounted (e.g. before SELECTALL auto-shows it).
  stopQuickPropertiesPointerTracking();
  resetQuickPropertiesPointer();
  const listeners = new Set();
  const target = {
    addEventListener(type, listener, options) {
      assert.equal(type, 'pointermove');
      assert.deepEqual(options, { passive: true });
      listeners.add(listener);
    },
    removeEventListener(type, listener) {
      assert.equal(type, 'pointermove');
      listeners.delete(listener);
    },
  };
  // This is what the module-load lazy start does in a browser, before any
  // component mounts.
  const release = startQuickPropertiesPointerTracking(target);
  assert.equal(listeners.size, 1);
  const [listener] = [...listeners];
  listener({ clientX: 520, clientY: 340 });
  assert.deepEqual(lastQuickPropertiesPointer(), { x: 520, y: 340 });
  // First display: QPLOCATION=0 with the pointer recorded before mount must be
  // near the cursor, not the static upper-right default.
  const viewport = { width: 1853, height: 900 };
  const first = quickPropertiesGeometryForLocation(0, lastQuickPropertiesPointer(), viewport);
  assert.equal(first.left, 520 + QUICK_PROPERTIES_CURSOR_OFFSET);
  assert.equal(first.top, 340 + QUICK_PROPERTIES_CURSOR_OFFSET);
  assert.equal(first.width, 268);
  assert.notDeepEqual(first, quickPropertiesGeometry(viewport.width));
  // Still clamped when the recorded pointer sits near the viewport edge.
  listener({ clientX: 1850, clientY: 890 });
  const clamped = quickPropertiesGeometryForLocation(0, lastQuickPropertiesPointer(), viewport);
  assert.ok(clamped.left >= QUICK_PROPERTIES_VIEWPORT_MARGIN);
  assert.ok(clamped.left + clamped.width <= viewport.width - QUICK_PROPERTIES_VIEWPORT_MARGIN);
  assert.ok(clamped.top >= QUICK_PROPERTIES_VIEWPORT_MARGIN);
  assert.ok(clamped.top + QUICK_PROPERTIES_CURSOR_HEIGHT <= viewport.height - QUICK_PROPERTIES_VIEWPORT_MARGIN);
  // QPLOCATION=1 (static) ignores the pointer entirely.
  assert.deepEqual(
    quickPropertiesGeometryForLocation(1, lastQuickPropertiesPointer(), viewport),
    quickPropertiesGeometry(viewport.width),
  );
  release();
  assert.equal(listeners.size, 0);
  stopQuickPropertiesPointerTracking();
  resetQuickPropertiesPointer();
});

test('QuickPropertiesWindow reads qpLocation and relies on module-level pointer tracking', async () => {
  const window = await readModule('components/QuickPropertiesWindow.tsx');
  assert.ok(window.includes('useShell'));
  assert.ok(window.includes('statusQpLocation(shell.status)'));
  assert.equal(window.includes('startQuickPropertiesPointerTracking'), false,
    'tracking must not wait for the window to mount');
  assert.ok(window.includes('quickPropertiesGeometryForLocation('));
  assert.ok(window.includes('lastQuickPropertiesPointer()'));
  assert.ok(window.includes('defaultGeometry={layer =>'));
  assert.ok(window.includes('quick-properties-placement-'));
  assert.ok(window.includes("windowKey=\"quick-properties\""));
  assert.ok(window.includes('container="viewport"'));
  assert.ok(window.includes('<PropertiesPalette variant="quick" onClose={closeQuickPropertiesPanel} />'));
  assert.equal(/[\u3400-\u4dbf\u4e00-\u9fff\u3000-\u303f\uff00-\uffef]/.test(window), false);
  const position = await readModule('properties/quick-properties-position.ts');
  // The module starts the listener at load (top-level call) and the getter
  // ensures a late browser attaches too.
  assert.match(position, /\nensureQuickPropertiesPointerTracking\(\);\n?$/);
  assert.ok(position.includes("resolved.addEventListener('pointermove', listener, { passive: true })"));
  assert.ok(position.includes("resolved.removeEventListener('pointermove', listener)"));
  assert.ok(position.includes('ensureQuickPropertiesPointerTracking();'));
  assert.ok(position.includes('recordQuickPropertiesPointer'));
  assert.equal(position.includes('useState'), false, 'pointer moves never drive React state');
  assert.equal(position.includes('notify'), false, 'pointer moves never publish store updates');
  assert.equal(/[\u3400-\u4dbf\u4e00-\u9fff\u3000-\u303f\uff00-\uffef]/.test(position), false);
});

test('QPLOCATION controls write SETVAR while Quadrant and Distance stay disabled placeholders', async () => {
  const dialog = await readModule('components/DraftingSettingsDialog.tsx');
  assert.ok(dialog.includes("shell.canCommand('SETVAR QPLOCATION 0')"));
  assert.ok(dialog.includes('`SETVAR QPLOCATION ${location}`'));
  assert.ok(dialog.includes('selectQuickPropertiesLocation(0)'));
  assert.ok(dialog.includes('selectQuickPropertiesLocation(1)'));
  assert.ok(dialog.includes('if (qpLocationDisabled || qpLocation === location) return;'));
  assert.ok(dialog.includes('checked={qpLocation === 0}'));
  assert.ok(dialog.includes('checked={qpLocation === 1}'));
  assert.ok(dialog.includes('id="drafting-settings-qp-cursor-dependent"'));
  assert.ok(dialog.includes('id="drafting-settings-qp-static"'));
  // Quadrant and Distance rows stay disabled + pending.
  const quadrant = dialog.slice(
    dialog.indexOf('id="drafting-settings-qp-quadrant"'),
    dialog.indexOf('id="drafting-settings-qp-distance"'),
  );
  assert.ok(quadrant.includes('disabled'));
  assert.ok(quadrant.includes('data-pending="true"'));
  assert.ok(quadrant.includes('value="Top-Right"'));
  const distance = dialog.slice(
    dialog.indexOf('id="drafting-settings-qp-distance"'),
    dialog.indexOf('id="drafting-settings-qp-static"'),
  );
  assert.ok(distance.includes('disabled'));
  assert.ok(distance.includes('data-pending="true"'));
  assert.ok(distance.includes('value="50"'));
  for (const key of ['drafting_settings.qp.pending_location', 'drafting_settings.unmodelled.quick_properties']) {
    for (const catalog of [en, zh]) {
      assert.equal(typeof catalog[key], 'string', key);
      assert.ok(catalog[key].trim().length > 0, key);
    }
  }
  assert.match(en['drafting_settings.qp.pending_location'], /QPLOCATION/);
  assert.match(zh['drafting_settings.qp.pending_location'], /QPLOCATION/);
});
