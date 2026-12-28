// The drawing View Palette tray panel contract.
//
// The panel is the mechanical drawing surface's standard-view inserter, modelled
// on the reference's Task Pane View Palette. This build has no drag-placement
// model, so a click dispatches the existing `DRAWVIEW` spelling and the host's
// fixed layout decides the position. The source-view section mirrors the BIM
// browser's command mapping over `cad_status.sourceSurfaces[]`: a restored named
// view wins over a derived 2D view, and a row with neither stays informational.
import test from 'node:test';
import assert from 'node:assert/strict';
import {
  VIEW_PALETTE_ITEMS,
  sourceViewCommand,
  viewPaletteCommand,
} from '../src/domains/drawing/view-palette.ts';
import { MECHANICAL_TRAY } from '../src/domains/mechanical/tray.ts';
import { MECHANICAL_MENU } from '../src/domains/mechanical/menu.ts';
import { SHELL_ACTIONS } from '../src/ribbon/actions.ts';
import { readCatalog } from './helpers.ts';

/** One source-surface row with the host's wire defaults. */
function sourceRow(overrides = {}) {
  return {
    id: 7,
    kind: 'view',
    name: 'Level 1',
    number: null,
    parent: null,
    class: null,
    is3d: false,
    hasCamera: false,
    source: 'rvt',
    restore: null,
    hasView: false,
    ...overrides,
  };
}

test('the palette lists exactly the nine standard DRAWVIEW spellings', () => {
  assert.deepEqual(
    VIEW_PALETTE_ITEMS.map(item => item.command),
    [
      'DRAWVIEW FRONT',
      'DRAWVIEW RIGHT',
      'DRAWVIEW LEFT',
      'DRAWVIEW BACK',
      'DRAWVIEW BOTTOM',
      'DRAWVIEW ISO',
      'DRAWVIEW DIMETRIC',
      'DRAWVIEW TRIMETRIC',
      'DRAWVIEW STANDARD',
    ],
  );
  const ids = new Set();
  for (const item of VIEW_PALETTE_ITEMS) {
    assert.ok(typeof item.id === 'string' && item.id.length > 0, 'every row has an id');
    assert.ok(typeof item.labelKey === 'string' && item.labelKey.length > 0, `${item.id}: labelKey`);
    assert.ok(typeof item.icon === 'string' && item.icon.length > 0, `${item.id}: icon`);
    assert.ok(!ids.has(item.id), `${item.id}: duplicate id`);
    ids.add(item.id);
  }
});

test('the nine grid tiles keep their reference order, labels and icons', () => {
  assert.ok(Object.isFrozen(VIEW_PALETTE_ITEMS), 'the item list is frozen');
  assert.deepEqual(
    VIEW_PALETTE_ITEMS.map(item => [item.id, item.labelKey, item.icon]),
    [
      ['view.front', 'view.standard.front', 'viewFront'],
      ['view.right', 'view.standard.right', 'viewRight'],
      ['view.left', 'view.standard.left', 'viewLeft'],
      ['view.back', 'view.standard.back', 'viewBack'],
      ['view.bottom', 'view.standard.bottom', 'viewBottom'],
      ['view.iso', 'view.standard.isometric', 'viewIsometric'],
      ['view.dimetric', 'view.standard.dimetric', 'viewIsometric'],
      ['view.trimetric', 'view.standard.trimetric', 'viewIsometric'],
      ['view.standard_3_view', 'mechanical.item.standard_3_view', 'viewTop'],
    ],
  );
});

test('a source view row maps onto the command the BIM browser already uses', () => {
  assert.equal(sourceViewCommand(sourceRow({ restore: 'Level 1' })), 'VIEW RESTORE Level 1');
  // A row that restores a named view wins over its derived 2D view, exactly like
  // the project browser's mapping.
  assert.equal(
    sourceViewCommand(sourceRow({ restore: 'Plan A', hasView: true })),
    'VIEW RESTORE Plan A',
  );
  assert.equal(sourceViewCommand(sourceRow({ hasView: true })), 'VIEWSOURCE 7');
  assert.equal(sourceViewCommand(sourceRow()), null);
  assert.equal(sourceViewCommand(sourceRow({ hasCamera: true })), null);
});

test('viewPaletteCommand composes the default and scaled DRAWVIEW lines', () => {
  assert.equal(viewPaletteCommand('FRONT'), 'DRAWVIEW FRONT');
  assert.equal(viewPaletteCommand('FRONT', ''), 'DRAWVIEW FRONT');
  assert.equal(viewPaletteCommand('FRONT', '   '), 'DRAWVIEW FRONT');
  assert.equal(viewPaletteCommand('FRONT', '2'), 'DRAWVIEW FRONT SCALE 2');
  assert.equal(viewPaletteCommand('FRONT', '0.5'), 'DRAWVIEW FRONT SCALE 0.5');
  assert.equal(viewPaletteCommand('STANDARD', '0.5'), 'DRAWVIEW STANDARD SCALE 0.5');
  assert.equal(viewPaletteCommand('RIGHT', '1'), 'DRAWVIEW RIGHT SCALE 1');
  assert.equal(viewPaletteCommand('ISO', '2'), 'DRAWVIEW ISO SCALE 2');
  assert.equal(viewPaletteCommand(' iso ', '0.5'), 'DRAWVIEW ISO SCALE 0.5');
  assert.equal(viewPaletteCommand('DIMETRIC', '2'), 'DRAWVIEW DIMETRIC SCALE 2');
  assert.equal(viewPaletteCommand(' trimetric ', '0.5'), 'DRAWVIEW TRIMETRIC SCALE 0.5');
  // The number is canonicalised through Number: case-insensitive direction,
  // surrounding whitespace dropped, trailing zeros removed.
  assert.equal(viewPaletteCommand(' front ', ' 2.50 '), 'DRAWVIEW FRONT SCALE 2.5');
  assert.equal(viewPaletteCommand('STANDARD', '1000'), 'DRAWVIEW STANDARD SCALE 1000');
  assert.equal(viewPaletteCommand('FRONT', '1e3'), 'DRAWVIEW FRONT SCALE 1000');
  // Non-numeric, non-finite, non-positive and out-of-range text is refused
  // locally (the component then shows its field error and dispatches nothing).
  for (const bad of ['0', '-1', '-0.5', 'abc', 'NaN', 'Infinity', '1000.1', '2x']) {
    assert.equal(viewPaletteCommand('FRONT', bad), null, bad);
  }
  assert.equal(viewPaletteCommand('', '2'), null, 'an empty direction has no command');
});

test('viewPaletteCommand appends a finite rotation after the scale', () => {
  assert.equal(
    viewPaletteCommand('FRONT', '', '90'),
    'DRAWVIEW FRONT ROTATE 90',
    'a rotation without a scale follows the direction directly',
  );
  assert.equal(
    viewPaletteCommand('FRONT', '2', '30'),
    'DRAWVIEW FRONT SCALE 2 ROTATE 30',
    'canonical order is SCALE before ROTATE',
  );
  assert.equal(viewPaletteCommand('ISO', '', '-30'), 'DRAWVIEW ISO ROTATE -30');
  assert.equal(
    viewPaletteCommand('FRONT', '2.50', ' 2.50 '),
    'DRAWVIEW FRONT SCALE 2.5 ROTATE 2.5',
    'both numbers are canonicalised through Number',
  );
  assert.equal(viewPaletteCommand('FRONT', '', '0'), 'DRAWVIEW FRONT ROTATE 0');
  assert.equal(viewPaletteCommand('FRONT', '', '-0'), 'DRAWVIEW FRONT ROTATE 0');
  assert.equal(
    viewPaletteCommand('STANDARD', '', '30'),
    'DRAWVIEW STANDARD ROTATE 30',
    'the helper is a syntax layer; STANDARD rotation is refused by the host',
  );
  assert.equal(viewPaletteCommand(' iso ', '0.5', ' 1e2 '), 'DRAWVIEW ISO SCALE 0.5 ROTATE 100');
  // Empty or whitespace-only rotation adds nothing: the old outputs are unchanged.
  assert.equal(viewPaletteCommand('FRONT', '', ''), 'DRAWVIEW FRONT');
  assert.equal(viewPaletteCommand('FRONT', '2', ''), 'DRAWVIEW FRONT SCALE 2');
  assert.equal(viewPaletteCommand('FRONT', '2', '   '), 'DRAWVIEW FRONT SCALE 2');
  assert.equal(viewPaletteCommand('FRONT'), 'DRAWVIEW FRONT');
});

test('viewPaletteCommand refuses non-finite rotation text', () => {
  for (const bad of ['abc', 'NaN', 'Infinity', '-Infinity', '1e999', '90x']) {
    assert.equal(viewPaletteCommand('FRONT', '', bad), null, `rotation only: ${bad}`);
    assert.equal(viewPaletteCommand('FRONT', '2', bad), null, `scale + rotation: ${bad}`);
  }
  // A bad scale still refuses even when the rotation is valid.
  assert.equal(viewPaletteCommand('FRONT', '0', '30'), null);
  assert.equal(viewPaletteCommand('FRONT', 'abc', '30'), null);
  assert.equal(viewPaletteCommand('', '', '30'), null, 'an empty direction has no command');
});

test('every palette row carries the direction its command is composed from', () => {
  for (const item of VIEW_PALETTE_ITEMS) {
    assert.equal(
      viewPaletteCommand(item.direction, ''),
      item.command,
      `${item.id}: the default command matches the direction`,
    );
  }
});

test('the axonometric tiles carry the dimetric and trimetric catalog labels', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  assert.equal(zh['view.standard.dimetric'], '二轴测');
  assert.equal(en['view.standard.dimetric'], 'Dimetric');
  assert.equal(zh['view.standard.trimetric'], '三轴测');
  assert.equal(en['view.standard.trimetric'], 'Trimetric');
});

test('the mechanical tray carries a live View Palette panel', () => {
  const panel = MECHANICAL_TRAY.find(entry => entry.id === 'drawing.view_palette');
  assert.ok(panel, 'the tray lists drawing.view_palette');
  assert.equal(panel.kind, 'drawingViewPalette');
  assert.equal(panel.pendingKey, undefined, 'the palette is no longer a pending placeholder');
});

test('the Insert > Model View menu row opens the View Palette panel', () => {
  const items = MECHANICAL_MENU.flatMap(tab => tab.panels.flatMap(panel => [...panel.items]));
  const item = items.find(entry => entry.id === 'mechanical.menu.model_view');
  assert.ok(item, 'the Model View row exists');
  assert.equal(item.action, SHELL_ACTIONS.viewPalette);
  assert.equal(item.pendingKey, undefined, 'the row is no longer a pending placeholder');
  assert.equal(item.command, undefined, 'the row must not invent a router command');
});
