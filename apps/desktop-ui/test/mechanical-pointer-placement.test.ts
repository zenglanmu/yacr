// The reference's D-key placement for the mechanical overlays: the pure clamp
// math, the key guard, the toggle transition, the shared hook's source contract
// and the two overlay call sites. No DOM/React test runner is involved: the
// hook is pinned by reading the shipped source, while the pure helpers are
// imported and executed under plain Node.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readModule } from './helpers.ts';
import {
  POINTER_PLACEMENT_OFFSET,
  clampPointerAnchor,
  isPointerPlacementKey,
  nextPointerPlacement,
} from '../src/domains/mechanical/pointer-placement.ts';

const PLACEMENT = 'domains/mechanical/pointer-placement.ts';
const CORNER = 'domains/mechanical/MechanicalConfirmationCorner.tsx';
const BREADCRUMBS = 'domains/mechanical/SelectionBreadcrumbs.tsx';

const VIEWPORT = Object.freeze({ width: 1024, height: 768 });
const SIZE = Object.freeze({ width: 40, height: 30 });

function stripComments(text) {
  return text.replace(/\/\*[\s\S]*?\*\//g, '').replace(/\/\/[^\n]*/g, '');
}

function physicalLines(text) {
  return text.endsWith('\n') ? text.slice(0, -1).split('\n').length : text.split('\n').length;
}

test('clampPointerAnchor places the overlay at the pointer plus the offset', () => {
  assert.equal(POINTER_PLACEMENT_OFFSET, 12);
  assert.deepEqual(
    clampPointerAnchor(100, 50, VIEWPORT, SIZE),
    { left: 112, top: 62 },
    'default gap is 12 CSS px on both axes',
  );
  assert.deepEqual(
    clampPointerAnchor(100, 50, VIEWPORT, SIZE, 5),
    { left: 105, top: 55 },
    'an explicit gap replaces the default',
  );
  assert.deepEqual(
    clampPointerAnchor(100, 50, VIEWPORT, SIZE, 0),
    { left: 100, top: 50 },
    'a zero gap anchors exactly at the pointer',
  );
});

test('clampPointerAnchor keeps the measured element inside the viewport', () => {
  assert.deepEqual(
    clampPointerAnchor(1020, 760, VIEWPORT, SIZE),
    { left: 984, top: 738 },
    'the right and bottom edges stay inside the viewport',
  );
  assert.deepEqual(
    clampPointerAnchor(90, 80, { width: 40, height: 30 }, { width: 100, height: 50 }),
    { left: 0, top: 0 },
    'an element larger than the viewport pins to the top-left',
  );
  assert.deepEqual(
    clampPointerAnchor(-100, -100, { width: 200, height: 100 }, SIZE),
    { left: 0, top: 0 },
    'a pointer outside the top-left is clamped to zero',
  );
  assert.deepEqual(
    clampPointerAnchor(0, 0, SIZE, SIZE),
    { left: 0, top: 0 },
    'an exact fit leaves no room for the gap',
  );
  assert.deepEqual(
    clampPointerAnchor(10, 10, VIEWPORT, SIZE, -4),
    { left: 10, top: 10 },
    'a negative gap is treated as zero',
  );
});

test('clampPointerAnchor falls back safely for non-finite input', () => {
  assert.deepEqual(
    clampPointerAnchor(
      Number.NaN,
      Number.POSITIVE_INFINITY,
      { width: Number.NaN, height: Number.POSITIVE_INFINITY },
      { width: Number.NaN, height: -10 },
      Number.NaN,
    ),
    { left: 0, top: 0 },
    'invalid viewport/size/point/gap all resolve to finite zero anchors',
  );
  assert.deepEqual(
    clampPointerAnchor(Number.NaN, Number.NaN, VIEWPORT, { width: Number.NaN, height: Number.NaN }),
    { left: 12, top: 12 },
    'an unknown pointer uses the safe origin plus the default gap',
  );
  assert.deepEqual(
    clampPointerAnchor(100, 50, VIEWPORT, { width: Number.NaN, height: Number.NaN }),
    { left: 112, top: 62 },
    'an unmeasured element contributes zero size but stays clamped',
  );
  for (const anchor of [
    clampPointerAnchor(Number.NaN, 0, VIEWPORT, SIZE),
    clampPointerAnchor(0, Number.NaN, VIEWPORT, SIZE),
    clampPointerAnchor(0, 0, { width: Number.NaN, height: Number.NaN }, SIZE),
    clampPointerAnchor(0, 0, VIEWPORT, { width: Number.NaN, height: Number.NaN }),
  ]) {
    assert.ok(Number.isFinite(anchor.left) && Number.isFinite(anchor.top));
    assert.ok(anchor.left >= 0 && anchor.top >= 0);
  }
});

test('nextPointerPlacement toggles between the pointer and the fixed slot', () => {
  const point = { x: 50, y: 60 };
  const viewport = { width: 800, height: 600 };
  assert.deepEqual(
    nextPointerPlacement(false, point, viewport, SIZE),
    { atPointer: true, left: 62, top: 72 },
    'the first press computes a fresh anchor',
  );
  assert.deepEqual(
    nextPointerPlacement(true, point, viewport, SIZE),
    { atPointer: false, left: null, top: null },
    'the second press clears the anchor so CSS placement returns',
  );
  assert.deepEqual(
    nextPointerPlacement(false, { x: Number.NaN, y: Number.NaN }, viewport, SIZE),
    { atPointer: true, left: 12, top: 12 },
    'a missing pointer sample still yields a finite anchor',
  );
});

test('isPointerPlacementKey accepts only a plain first D press', () => {
  assert.equal(isPointerPlacementKey({ key: 'd' }), true);
  assert.equal(isPointerPlacementKey({ key: 'D' }), true);
  for (const event of [
    { key: 'd', ctrlKey: true },
    { key: 'd', altKey: true },
    { key: 'd', metaKey: true },
    { key: 'd', shiftKey: true },
    { key: 'd', repeat: true },
    { key: 'd', defaultPrevented: true },
    { key: 'd', isComposing: true },
    { key: 'a' },
    { key: 'dd' },
    { key: ' ' },
    { key: '' },
    {},
    null,
    undefined,
  ]) {
    assert.equal(
      isPointerPlacementKey(event),
      false,
      `${JSON.stringify(event)} must not toggle the placement`,
    );
  }
});

test('the hook samples the pointer in a ref and toggles on a guarded D', async () => {
  const source = stripComments(await readModule(PLACEMENT));
  assert.match(source, /import \{ useEffect, useRef, useState \} from 'react';/);
  assert.match(source, /import type \{ CSSProperties, RefObject \} from 'react';/);
  assert.match(source, /import \{ isTextEntryTarget \} from '\.\.\/\.\.\/defaults\.ts';/);
  assert.match(source, /export function usePointerPlacement<T extends HTMLElement = HTMLElement>\(\{/);
  assert.match(source, /export function clampPointerAnchor\(/);
  assert.match(source, /export function isPointerPlacementKey\(/);
  assert.match(source, /export function nextPointerPlacement\(/);

  // Both window listeners are installed only while enabled and not blocked,
  // and both are removed by the same cleanup.
  assert.match(source, /if \(!enabled \|\| blocked\) \{/);
  assert.match(
    source,
    /placementRef\.current = IDLE_PLACEMENT;\s*setPlacement\(IDLE_PLACEMENT\);\s*return undefined;/,
    'disabled or blocked resets the transient placement and installs nothing',
  );
  assert.match(source, /window\.addEventListener\('pointermove', onPointerMove\);/);
  assert.match(source, /window\.addEventListener\('keydown', onKeyDown, true\);/);
  assert.match(source, /window\.removeEventListener\('pointermove', onPointerMove\);/);
  assert.match(source, /window\.removeEventListener\('keydown', onKeyDown, true\);/);
  assert.match(source, /\}, \[enabled, blocked\]\);/);

  // The pointermove handler only updates the latest sample: no state write and
  // therefore no render per mouse move.
  const moveStart = source.indexOf('const onPointerMove =');
  const moveEnd = source.indexOf('};', moveStart);
  assert.ok(moveStart > 0 && moveEnd > moveStart);
  const moveBody = source.slice(moveStart, moveEnd);
  assert.match(moveBody, /pointerRef\.current\.x = event\.clientX;/);
  assert.match(moveBody, /pointerRef\.current\.y = event\.clientY;/);
  assert.doesNotMatch(moveBody, /setPlacement\(|setState\(|setAnchor\(/);
  assert.equal(
    (source.match(/setPlacement\(/g) ?? []).length,
    2,
    'only the D toggle and the disable/block reset write placement state',
  );

  // Key guards: helper, targets, active element, consumed events and repeat.
  assert.match(source, /if \(!isPointerPlacementKey\(event\)\) return;/);
  assert.match(
    source,
    /if \(isTextEntryTarget\(event\.target\) \|\| isTextEntryTarget\(document\.activeElement\)\) return;/,
    'typing in a text entry never reaches the toggle',
  );
  assert.match(source, /if \(event\.defaultPrevented === true\) return false;/);
  assert.match(source, /if \(event\.repeat === true\) return false;/);
  assert.match(
    source,
    /if \(event\.ctrlKey === true \|\| event\.altKey === true \|\| event\.metaKey === true\) return false;/,
    'ctrl, alt and meta chords never toggle the placement',
  );
  assert.match(
    source,
    /if \(event\.shiftKey === true\) return false;/,
    'shift chords never toggle the placement',
  );
  assert.match(source, /event\.preventDefault\(\);\s*event\.stopPropagation\(\);/);

  // The anchor uses the latest sampled pointer, the measured root and the
  // viewport; the inline style is fixed-only and cleared without a pointer.
  assert.match(source, /measuredSize\(ref\.current\)/);
  assert.match(source, /element\.getBoundingClientRect\(\)/);
  assert.match(source, /window\.innerWidth/);
  assert.match(source, /window\.innerHeight/);
  assert.match(
    source,
    /\{ position: 'fixed', left: placement\.left, top: placement\.top, right: 'auto' \}/,
  );
  assert.match(source, /:\s*undefined;/);
  assert.match(source, /return \{ ref, style, atPointer: placement\.atPointer \};/);

  assert.doesNotMatch(
    source,
    /invoke\(|'cad_[a-z_]+'|localStorage|sessionStorage|indexedDB|fetch\(|XMLHttpRequest|@tauri-apps|new KeyboardEvent|new Event\(|dispatchEvent/,
    'the hook adds no host call, storage, event synthesis or command name',
  );
  assert.equal((source.match(/\bt\(/g) ?? []).length, 0, 'no new translation key');
});

test('both overlays call the shared hook before their early return and bind ref/style', async () => {
  const corner = stripComments(await readModule(CORNER));
  const cornerEarly = corner.indexOf("if (pattern === 'none') return null;");
  const cornerHook = corner.indexOf('usePointerPlacement<HTMLDivElement>(');
  assert.ok(corner.includes("import { usePointerPlacement } from './pointer-placement.ts';"));
  assert.ok(cornerHook > 0 && cornerHook < cornerEarly,
    'the corner hook runs unconditionally before the pattern early return');
  assert.match(
    corner,
    /const placement = usePointerPlacement<HTMLDivElement>\(\{\s*enabled: pattern !== 'none',\s*blocked: shell\.popupOpen,\s*\}\);/,
  );
  assert.match(
    corner,
    /<div\s+ref=\{placement\.ref\}\s+style=\{placement\.style\}\s+className="sw-confirmation-corner"/,
  );

  const breadcrumbs = stripComments(await readModule(BREADCRUMBS));
  const breadcrumbsEarly = breadcrumbs.indexOf('if (!active || trail === null) return null;');
  const breadcrumbsHook = breadcrumbs.indexOf('usePointerPlacement<HTMLElement>(');
  assert.ok(breadcrumbs.includes("import { usePointerPlacement } from './pointer-placement.ts';"));
  assert.ok(breadcrumbsHook > 0 && breadcrumbsHook < breadcrumbsEarly,
    'the trail hook runs unconditionally before the trail early return');
  assert.match(
    breadcrumbs,
    /const placement = usePointerPlacement<HTMLElement>\(\{\s*enabled: active && trail !== null,\s*blocked: shell\.popupOpen,\s*\}\);/,
    'no trail or a live popup disables placement',
  );
  assert.match(
    breadcrumbs,
    /<nav\s+ref=\{placement\.ref\}\s+style=\{placement\.style\}\s+className="sw-breadcrumbs"/,
  );
});

test('the pointer placement lane adds no command, IPC, storage or copy', async () => {
  const placement = stripComments(await readModule(PLACEMENT));
  const corner = stripComments(await readModule(CORNER));
  const breadcrumbs = stripComments(await readModule(BREADCRUMBS));

  for (const [name, clean] of [
    ['pointer-placement.ts', placement],
    ['MechanicalConfirmationCorner.tsx', corner],
    ['SelectionBreadcrumbs.tsx', breadcrumbs],
  ]) {
    for (const banned of ['@tauri-apps', 'localStorage', 'sessionStorage', 'indexedDB', 'fetch(', 'XMLHttpRequest']) {
      assert.equal(clean.includes(banned), false, `${name} must not add ${banned}`);
    }
  }

  assert.deepEqual(placement.match(/'cad_[a-z_]+'/g), null, 'the helper names no command');
  assert.deepEqual(corner.match(/'cad_[a-z_]+'/g), null, 'the corner names no command');
  assert.deepEqual(breadcrumbs.match(/'cad_[a-z_]+'/g), ["'cad_select_entities'"],
    'the trail keeps only the existing selection seam');
  assert.equal((corner.match(/invoke\(/g) ?? []).length, 0, 'the corner adds no host call');
  assert.equal((breadcrumbs.match(/invoke\(/g) ?? []).length, 1, 'the trail keeps its one selection call');

  // The existing bilingual key lists are unchanged by the placement import.
  const cornerKeys = [...new Set([...corner.matchAll(/\bt\('([^']+)'\)/g)].map(match => match[1]))].sort();
  assert.deepEqual(cornerKeys, [
    'mechanical.tree.edit_apply',
    'mechanical.tree.menu.label',
    'tool.cancel',
    'tool.prompt.cancel',
    'tool.prompt.confirm',
  ]);
  const breadcrumbKeys = [...new Set([...breadcrumbs.matchAll(/\bt\('([^']+)'\)/g)].map(match => match[1]))].sort();
  assert.deepEqual(breadcrumbKeys, [
    'mechanical.breadcrumbs.label',
    'mechanical.tree.select_failed',
  ]);
});

test('the placement module stays under the code-file ceiling', async () => {
  const source = await readModule(PLACEMENT);
  assert.ok(physicalLines(source) <= 1000);
});
