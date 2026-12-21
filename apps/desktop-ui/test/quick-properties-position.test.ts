// QPLOCATION Quick Properties placement: pure pointer->clamped geometry for the
// four quadrants and pixel distance, 0/1/missing mapping, passive pointer
// tracking and the window source contract.
import test from 'node:test';
import assert from 'node:assert/strict';
import {
  quickPropertiesGeometry,
  quickPropertiesWidth,
} from '../src/properties/quick-properties.ts';
import {
  DEFAULT_QUICK_PROPERTIES_CONFIG,
  type QuickPropertiesConfig,
} from '../src/cad/quick-properties-config.ts';
import {
  QUICK_PROPERTIES_CURSOR_HEIGHT,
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

const layer = { width: 1200, height: 800 };

function config(quadrant: QuickPropertiesConfig['quadrant'], distancePx: number): QuickPropertiesConfig {
  return { ...DEFAULT_QUICK_PROPERTIES_CONFIG, quadrant, distancePx };
}

test('QPLOCATION maps 0 to cursor placement and 1 / missing to the fixed default', () => {
  assert.equal(quickPropertiesPlacementMode(0), 'cursor');
  assert.equal(quickPropertiesPlacementMode(1), 'static');
  assert.equal(quickPropertiesPlacementMode(null), 'static');
  const pointer = { x: 300, y: 600 };
  // Default preference: above-right quadrant, 50 px from the pointer.
  const cursor = quickPropertiesGeometryForLocation(0, pointer, layer);
  assert.equal(cursor.left, 300 + 50);
  assert.equal(cursor.top, 600 - 50 - QUICK_PROPERTIES_CURSOR_HEIGHT);
  assert.equal(cursor.width, 268);
  assert.equal(DEFAULT_QUICK_PROPERTIES_CONFIG.quadrant, 'top-right');
  assert.equal(DEFAULT_QUICK_PROPERTIES_CONFIG.distancePx, 50);
  assert.deepEqual(quickPropertiesGeometryForLocation(1, pointer, layer), quickPropertiesGeometry(1200));
  assert.deepEqual(quickPropertiesGeometryForLocation(null, pointer, layer), quickPropertiesGeometry(1200));
  // Cursor-dependent with no known pointer yet falls back to the fixed default.
  assert.deepEqual(quickPropertiesGeometryForLocation(0, null, layer), quickPropertiesGeometry(1200));
  assert.deepEqual(quickPropertiesGeometryForLocation(0, { x: Number.NaN, y: 10 }, layer), quickPropertiesGeometry(1200));
});

test('cursor placement consumes the configured quadrant and pixel distance', () => {
  const pointer = { x: 500, y: 600 };
  const width = 268;
  const height = QUICK_PROPERTIES_CURSOR_HEIGHT;
  // A tall viewport so none of the four placements is clamped: this pins the
  // real quadrant/distance consumption itself.
  const tallLayer = { width: 1200, height: 1200 };
  const expected: Record<string, { left: number; top: number }> = {
    'top-right': { left: 500 + 40, top: 600 - 40 - height },
    'top-left': { left: 500 - 40 - width, top: 600 - 40 - height },
    'bottom-right': { left: 500 + 40, top: 600 + 40 },
    'bottom-left': { left: 500 - 40 - width, top: 600 + 40 },
  };
  for (const quadrant of ['top-right', 'top-left', 'bottom-right', 'bottom-left'] as const) {
    const placed = quickPropertiesCursorGeometry(pointer, tallLayer, config(quadrant, 40));
    assert.deepEqual({ left: placed.left, top: placed.top }, expected[quadrant], quadrant);
  }
  // On the 1200x800 viewport the bottom quadrants would put the palette past
  // the bottom reserve, so they clamp to `viewport - margin - height` while the
  // left/right edges still come from the quadrant and distance.
  const maxTop = 800 - QUICK_PROPERTIES_VIEWPORT_MARGIN - height;
  const bottomRight = quickPropertiesCursorGeometry(pointer, layer, config('bottom-right', 40));
  assert.deepEqual({ left: bottomRight.left, top: bottomRight.top }, { left: 500 + 40, top: maxTop });
  const bottomLeft = quickPropertiesCursorGeometry(pointer, layer, config('bottom-left', 40));
  assert.deepEqual({ left: bottomLeft.left, top: bottomLeft.top }, { left: 500 - 40 - width, top: maxTop });
  // Distance 0 puts the palette edge exactly at the pointer.
  const zero = quickPropertiesCursorGeometry({ x: 300, y: 500 }, layer, config('top-right', 0));
  assert.equal(zero.left, 300);
  assert.equal(zero.top, 500 - height);
  // Static placement ignores the quadrant/distance preference entirely.
  assert.deepEqual(
    quickPropertiesGeometryForLocation(1, pointer, layer, config('bottom-left', 400)),
    quickPropertiesGeometry(1200),
  );
});

test('cursor placement clamps inside the viewport with a margin', () => {
  // Default top-right: near the top-left the box clamps to the margin, near the
  // right edge it clamps to `viewport - margin - width`.
  const topLeft = quickPropertiesCursorGeometry({ x: 10, y: 100 }, layer);
  assert.equal(topLeft.left, 10 + 50);
  assert.equal(topLeft.top, QUICK_PROPERTIES_VIEWPORT_MARGIN);
  const right = quickPropertiesCursorGeometry({ x: 1190, y: 500 }, layer);
  assert.equal(right.left, 1200 - QUICK_PROPERTIES_VIEWPORT_MARGIN - 268);
  assert.ok(right.left + right.width <= 1200 - QUICK_PROPERTIES_VIEWPORT_MARGIN);
  // bottom-right at a huge distance clamps both axes.
  const bottom = quickPropertiesCursorGeometry({ x: 1150, y: 790 }, layer, config('bottom-right', 400));
  assert.equal(bottom.left, 1200 - QUICK_PROPERTIES_VIEWPORT_MARGIN - 268);
  assert.equal(bottom.top, 800 - QUICK_PROPERTIES_VIEWPORT_MARGIN - QUICK_PROPERTIES_CURSOR_HEIGHT);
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
  const fallback = quickPropertiesCursorGeometry({ x: 10, y: 500 }, undefined);
  assert.equal(fallback.width, quickPropertiesWidth(undefined));
  assert.equal(fallback.left, 10 + 50);
  assert.equal(fallback.top, 500 - 50 - QUICK_PROPERTIES_CURSOR_HEIGHT);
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
  const release = startQuickPropertiesPointerTracking(target);
  assert.equal(listeners.size, 1);
  const [listener] = [...listeners];
  listener({ clientX: 520, clientY: 700 });
  assert.deepEqual(lastQuickPropertiesPointer(), { x: 520, y: 700 });
  const viewport = { width: 1853, height: 900 };
  const first = quickPropertiesGeometryForLocation(0, lastQuickPropertiesPointer(), viewport);
  assert.equal(first.left, 520 + 50);
  assert.equal(first.top, 700 - 50 - QUICK_PROPERTIES_CURSOR_HEIGHT);
  assert.equal(first.width, 268);
  assert.notDeepEqual(first, quickPropertiesGeometry(viewport.width));
  listener({ clientX: 1850, clientY: 890 });
  const clamped = quickPropertiesGeometryForLocation(0, lastQuickPropertiesPointer(), viewport);
  assert.ok(clamped.left >= QUICK_PROPERTIES_VIEWPORT_MARGIN);
  assert.ok(clamped.left + clamped.width <= viewport.width - QUICK_PROPERTIES_VIEWPORT_MARGIN);
  assert.ok(clamped.top >= QUICK_PROPERTIES_VIEWPORT_MARGIN);
  assert.ok(clamped.top + QUICK_PROPERTIES_CURSOR_HEIGHT <= viewport.height - QUICK_PROPERTIES_VIEWPORT_MARGIN);
  // QPLOCATION=1 (static) ignores the pointer and the quadrant preference.
  assert.deepEqual(
    quickPropertiesGeometryForLocation(1, lastQuickPropertiesPointer(), viewport, config('bottom-left', 400)),
    quickPropertiesGeometry(viewport.width),
  );
  release();
  assert.equal(listeners.size, 0);
  stopQuickPropertiesPointerTracking();
  resetQuickPropertiesPointer();
});

test('QuickPropertiesWindow reads qpLocation/qpConfig and relies on module-level pointer tracking', async () => {
  const window = await readModule('components/QuickPropertiesWindow.tsx');
  assert.ok(window.includes('useShell'));
  assert.ok(window.includes('statusQpLocation(shell.status)'));
  assert.ok(window.includes('statusQuickPropertiesConfig(shell.status)'));
  assert.equal(window.includes('startQuickPropertiesPointerTracking'), false,
    'tracking must not wait for the window to mount');
  assert.ok(window.includes('quickPropertiesGeometryForLocation('));
  assert.ok(window.includes('lastQuickPropertiesPointer()'));
  assert.ok(window.includes('defaultGeometry={layer =>'));
  assert.ok(window.includes('qpConfig'));
  assert.ok(window.includes('quick-properties-placement-'));
  assert.ok(window.includes("windowKey=\"quick-properties\""));
  assert.ok(window.includes('container="viewport"'));
  assert.ok(window.includes('<PropertiesPalette variant="quick" onClose={closeQuickPropertiesPanel} />'));
  assert.equal(/[\u3400-\u4dbf\u4e00-\u9fff\u3000-\u303f\uff00-\uffef]/.test(window), false);
  const position = await readModule('properties/quick-properties-position.ts');
  assert.match(position, /\nensureQuickPropertiesPointerTracking\(\);\n?$/);
  assert.ok(position.includes("resolved.addEventListener('pointermove', listener, { passive: true })"));
  assert.ok(position.includes("resolved.removeEventListener('pointermove', listener)"));
  assert.ok(position.includes('ensureQuickPropertiesPointerTracking();'));
  assert.ok(position.includes('recordQuickPropertiesPointer'));
  assert.equal(position.includes('useState'), false, 'pointer moves never drive React state');
  assert.equal(position.includes('notify'), false, 'pointer moves never publish store updates');
  assert.equal(/[\u3400-\u4dbf\u4e00-\u9fff\u3000-\u303f\uff00-\uffef]/.test(position), false);
});

test('QPLOCATION controls write SETVAR and the Quick Properties preferences are real controls', async () => {
  const dialog = [
    await readModule('components/DraftingSettingsDialog.tsx'),
    await readModule('components/drafting-settings-quick-properties-tab.tsx'),
  ].join('\n');
  assert.ok(dialog.includes("shell.canCommand('SETVAR QPLOCATION 0')"));
  assert.ok(dialog.includes('`SETVAR QPLOCATION ${location}`'));
  assert.ok(dialog.includes('selectQuickPropertiesLocation(location)'));
  assert.ok(dialog.includes('onSelectLocation(0)'));
  assert.ok(dialog.includes('onSelectLocation(1)'));
  assert.ok(dialog.includes('if (qpLocationDisabled || qpLocation === location) return;'));
  assert.ok(dialog.includes('checked={qpLocation === 0}'));
  assert.ok(dialog.includes('checked={qpLocation === 1}'));
  assert.ok(dialog.includes('id="drafting-settings-qp-cursor-dependent"'));
  assert.ok(dialog.includes('id="drafting-settings-qp-static"'));
  // The four palette preferences are real controls written with cad_set_setting.
  assert.ok(dialog.includes('id="drafting-settings-qp-quadrant"'));
  assert.ok(dialog.includes('id="drafting-settings-qp-distance"'));
  assert.ok(dialog.includes('id="drafting-settings-qp-collapse"'));
  assert.ok(dialog.includes('id="drafting-settings-qp-min-rows"'));
  assert.ok(dialog.includes("writeSetting(invoke, key, value)"));
  assert.ok(dialog.includes("'qpQuadrant'"));
  assert.ok(dialog.includes("'qpDistancePx'"));
  assert.ok(dialog.includes("'qpAutoCollapse'"));
  assert.ok(dialog.includes("'qpMinRows'"));
  assert.ok(dialog.includes('QUICK_PROPERTIES_QUADRANT_OPTIONS.map'));
  assert.ok(dialog.includes('checked={qpAutoCollapse}'));
  assert.ok(dialog.includes('qpAutoCollapse={qpConfig?.autoCollapse ?? false}'));
  // Old host without uiConfig disables the preference controls and gives them
  // the short neutral reason in their title.
  assert.ok(dialog.includes('qpConfigKnown={qpConfig !== null}'));
  assert.ok(dialog.includes('title={!qpConfigKnown ? unavailable : undefined}'));
  for (const key of [
    'drafting_settings.error.qp_distance_invalid',
    'drafting_settings.error.qp_min_rows_invalid',
    'drafting_settings.qp.quadrant.top_right',
    'drafting_settings.qp.quadrant.top_left',
    'drafting_settings.qp.quadrant.bottom_right',
    'drafting_settings.qp.quadrant.bottom_left',
  ]) {
    for (const catalog of [en, zh]) {
      assert.equal(typeof catalog[key], 'string', key);
      assert.ok(catalog[key].trim().length > 0, key);
    }
  }
});
