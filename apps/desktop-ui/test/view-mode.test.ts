// The live 2D/3D mode readout: one host-derived mapping shared by the status-bar
// chip and the View tab's pressed toggles.
//
// The contract worth pinning: the word comes from `cad_status.view` only, a 2D
// view never claims a 3D projection, an unknown/missing view invents nothing,
// and both catalogs carry the copy. The ribbon toggles read the same facts, so
// "the chip says 3D" and "the 2D/3D button is pressed" cannot disagree.
import test from 'node:test';
import assert from 'node:assert/strict';
import type { CadViewOrientation } from '../src/cad/cad-status.ts';
import {
  VIEW_MODE_2D_KEY,
  VIEW_MODE_3D_ORTHOGRAPHIC_KEY,
  VIEW_MODE_3D_PERSPECTIVE_KEY,
  viewModeReadout,
} from '../src/cad/view-mode.ts';
import { ribbonItemActive, ribbonItemActiveKey } from '../src/ribbon/ribbon-active.ts';
import { VIEW_VISUALIZE_PANEL } from '../src/ribbon/panel-items.ts';
import { readCatalog, readModule } from './helpers.ts';

function view(
  mode: '2d' | '3d',
  projection: 'orthographic' | 'perspective',
): CadViewOrientation {
  return {
    mode,
    projection,
    eye: [0, 0, 1000],
    target: [0, 0, 0],
    up: [0, 1, 0],
  };
}

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');

test('the readout is the host view mode, never a guessed projection', () => {
  assert.equal(viewModeReadout(null), null);
  assert.equal(viewModeReadout(undefined), null);

  assert.deepEqual(viewModeReadout(view('2d', 'orthographic')), {
    mode: '2d',
    labelKey: VIEW_MODE_2D_KEY,
    titleKey: 'status.view.title.2d',
  });
  assert.deepEqual(viewModeReadout(view('3d', 'perspective')), {
    mode: '3d',
    labelKey: VIEW_MODE_3D_PERSPECTIVE_KEY,
    titleKey: 'status.view.title.3d_perspective',
  });
  assert.deepEqual(viewModeReadout(view('3d', 'orthographic')), {
    mode: '3d',
    labelKey: VIEW_MODE_3D_ORTHOGRAPHIC_KEY,
    titleKey: 'status.view.title.3d_orthographic',
  });

  // A 2D camera is always the orthographic plan: a hand-built "2d perspective"
  // combination still reads 2D, never `3D · Perspective`.
  assert.equal(viewModeReadout(view('2d', 'perspective'))?.mode, '2d');

  // An unknown mode/projection from another build is "unavailable", not a guess.
  assert.equal(
    viewModeReadout({ ...view('3d', 'perspective'), mode: 'wireframe' as never }),
    null,
  );
  assert.equal(
    viewModeReadout({ ...view('3d', 'perspective'), projection: 'isometric' as never }),
    null,
  );
});

test('both catalogs carry the mode labels, titles and accessible name', () => {
  for (const catalog of [zh, en]) {
    for (const key of [
      'status.view.aria',
      VIEW_MODE_2D_KEY,
      VIEW_MODE_3D_PERSPECTIVE_KEY,
      VIEW_MODE_3D_ORTHOGRAPHIC_KEY,
      'status.view.title.2d',
      'status.view.title.3d_perspective',
      'status.view.title.3d_orthographic',
    ]) {
      assert.ok(catalog[key], key);
    }
  }
});

test('the View tab toggles read the same view facts and are pressed in 3D', () => {
  const panel = VIEW_VISUALIZE_PANEL.items;
  const switchItem = panel.find(item => item.id === 'SWITCH2D3D');
  const projectionItem = panel.find(item => item.id === 'PROJECTION');
  assert.ok(switchItem, 'SWITCH2D3D is in the View tab');
  assert.ok(projectionItem, 'PROJECTION is in the View tab');
  assert.equal(switchItem.activeView, '3d');
  assert.equal(projectionItem.activeView, 'perspective');

  const top = { view: view('2d', 'orthographic') };
  const perspective = { view: view('3d', 'perspective') };
  const orthographic3d = { view: view('3d', 'orthographic') };
  assert.equal(ribbonItemActive(top, switchItem), false);
  assert.equal(ribbonItemActive(perspective, switchItem), true);
  assert.equal(ribbonItemActive(orthographic3d, switchItem), true);
  assert.equal(ribbonItemActive(top, projectionItem), false);
  assert.equal(ribbonItemActive(perspective, projectionItem), true);
  assert.equal(ribbonItemActive(orthographic3d, projectionItem), false);

  // No status / no view block is off, never a checked guess.
  assert.equal(ribbonItemActive(null, switchItem), false);
  assert.equal(ribbonItemActive({}, switchItem), false);
  assert.equal(ribbonItemActive({ view: null }, switchItem), false);
  // A toggle is still distinguishable from a one-shot command for `aria-pressed`.
  assert.equal(ribbonItemActiveKey(switchItem), 'activeView');
  assert.equal(ribbonItemActiveKey({ id: 'FIT' }), null);
});

test('the status bar renders the chip from the live volatile view', async () => {
  const bar = await readModule('components/StatusBar.tsx');
  assert.ok(bar.includes("volatileStatusStore.getView"), 'the chip reads the live view slice');
  assert.ok(bar.includes('viewModeReadout(liveView)'), 'the mapping is shared, not inlined');
  assert.ok(bar.includes('statusbar__view-mode'), 'the chip has its own stable class');
  assert.ok(bar.includes("aria-label={t('status.view.aria')}"), 'the chip is named');
});
