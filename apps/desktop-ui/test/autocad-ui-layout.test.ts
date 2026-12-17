// Reproducible AutoCAD-style layout/colour baseline.
//
// The fixture is our own measured target derived from the AutoCAD 2024 desktop
// anatomy (region stack, proportions, dark theme colours); it is **not** a
// licensed-screenshot pixel diff. The test keeps the CSS token values and the
// key grid/region rules locked to that fixture so a later UI edit cannot drift
// silently. The real-host screenshot path (`scripts/capture-full.sh`) and the
// pointer probe (`scripts/autocad-ui-probe.cjs`) remain the visual/behavioural
// evidence; this file is the static contract they can be compared against.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { readCss, readModule } from './helpers.ts';
import { PALETTE_MAX_WIDTH, PALETTE_MIN_WIDTH } from '../src/layout/palette-window.ts';

const FIXTURE = new URL('./fixtures/autocad-ui-layout.json', import.meta.url);

function token(css, name) {
  const match = css.match(new RegExp(`${name}:\\s*([^;]+);`));
  assert.ok(match, `expected token ${name}`);
  return match[1].trim();
}

function rule(css, selector) {
  const escaped = selector.replace(/[.*+?^${}()|[\]\\]/g, '\\$&');
  const match = css.match(new RegExp(`${escaped}\\s*\\{([^}]*)\\}`));
  assert.ok(match, `expected rule ${selector}`);
  return match[1];
}

test('the AutoCAD layout fixture matches the chrome geometry tokens', async () => {
  const fixture = JSON.parse(await readFile(FIXTURE, 'utf8'));
  const css = await readCss();
  const viewcube = await readModule('components/viewcube.css');
  const { geometry } = fixture;

  assert.equal(token(css, '--ribbon-bar-h'), `${geometry.ribbonBarHeightPx}px`);
  assert.equal(token(css, '--ribbon-h'), `${geometry.ribbonHeightPx}px`);
  assert.equal(token(css, '--navrail-w'), `${geometry.navrailWidthPx}px`);
  assert.match(rule(css, '.titlebar'), new RegExp(`height:\\s*${geometry.titlebarHeightPx}px`));
  assert.match(rule(css, '.doctabs'), new RegExp(`height:\\s*${geometry.docTabsHeightPx}px`));
  assert.match(rule(css, '.layouttabs'), new RegExp(`height:\\s*${geometry.layoutTabsHeightPx}px`));
  assert.match(rule(css, '.statusbar'), new RegExp(`height:\\s*${geometry.statusbarHeightPx}px`));
  assert.match(rule(css, '.palette__head'), new RegExp(`height:\\s*${geometry.paletteHeaderHeightPx}px`));
  assert.match(rule(css, '.commandline__input'), new RegExp(`height:\\s*${geometry.commandRowHeightPx}px`));
  assert.match(viewcube, new RegExp(`--viewball-size:\\s*${geometry.viewcubeSizePx}px`));

  const navdock = rule(css, '.navdock');
  assert.match(navdock, new RegExp(`top:\\s*${geometry.navdockTopPx}px`));
  assert.match(navdock, new RegExp(`right:\\s*${geometry.navdockRightPx}px`));
  assert.match(navdock, new RegExp(`bottom:\\s*auto`));
  assert.match(navdock, new RegExp(`border-radius:\\s*${geometry.navdockRadiusPx}px`));
  assert.match(navdock, /width:\s*var\(--navrail-w\)/);

  assert.equal(PALETTE_MIN_WIDTH, geometry.paletteMinWidthPx);
  assert.equal(PALETTE_MAX_WIDTH, geometry.paletteMaxWidthPx);
  assert.ok(css.includes('defaultWidth={640}') || (await readModule('components/Workspace.tsx')).includes('defaultWidth={640}'),
    'the layers palette keeps its wider default');
});

test('the layer and properties table grids match the fixture', async () => {
  const fixture = JSON.parse(await readFile(FIXTURE, 'utf8'));
  const css = await readCss();
  const layers = await readModule('layers-palette.css');
  const properties = await readModule('properties-palette.css');

  assert.ok(layers.includes(`--layers-grid: ${fixture.layout.layersGridTemplate};`));
  const header = rule(layers, '.layers__columns');
  assert.match(header, new RegExp(`height:\\s*${fixture.geometry.layerHeaderHeightPx}px`));
  assert.match(header, /grid-template-columns:\s*var\(--layers-grid\)/);
  assert.ok(layers.includes('position: sticky; top: 0;'));
  const row = rule(layers, '.layers__row');
  assert.match(row, new RegExp(`min-height:\\s*${fixture.geometry.layerRowMinHeightPx}px`));
  assert.match(row, /grid-template-columns:\s*var\(--layers-grid\)/);

  const propRow = rule(properties, '.properties__row');
  assert.match(propRow, new RegExp(`grid-template-columns:\\s*${fixture.layout.propertiesGridColumns.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')}`));
  assert.match(propRow, new RegExp(`min-height:\\s*${fixture.geometry.propertiesRowMinHeightPx}px`));
  assert.ok(css.includes('.properties__readonly'));
});

test('the dark and light chrome palettes match the fixture colours', async () => {
  const fixture = JSON.parse(await readFile(FIXTURE, 'utf8'));
  const css = await readCss();
  const dark = fixture.colorsDark;
  assert.equal(token(css, '--canvas'), dark.canvas);
  assert.equal(token(css, '--chrome'), dark.chrome);
  assert.equal(token(css, '--chrome-2'), dark.chrome2);
  assert.equal(token(css, '--chrome-3'), dark.chrome3);
  assert.equal(token(css, '--accent'), dark.accent);
  assert.equal(token(css, '--on'), dark.on);
  assert.equal(token(css, '--text'), dark.text);

  const lightStart = css.indexOf(':root[data-theme="light"]');
  assert.ok(lightStart > 0);
  const lightBlock = css.slice(lightStart, css.indexOf('\n}', lightStart));
  const light = fixture.colorsLight;
  assert.match(lightBlock, new RegExp(`--chrome:\\s*${light.chrome};`));
  assert.match(lightBlock, new RegExp(`--chrome-2:\\s*${light.chrome2};`));
  assert.match(lightBlock, new RegExp(`--chrome-3:\\s*${light.chrome3};`));
  assert.match(lightBlock, new RegExp(`--accent:\\s*${light.accent};`));
});

test('the layout anatomy: centered panel titles, cube ViewCube, columns present', async () => {
  const fixture = JSON.parse(await readFile(FIXTURE, 'utf8'));
  const css = await readCss();
  const title = rule(css, '.ribbon-panel__title');
  assert.match(title, /justify-content:\s*center/);
  const launcher = rule(css, '.ribbon-panel__title .ui-icon-button');
  assert.match(launcher, /position:\s*absolute/);
  assert.match(launcher, /right:\s*0/);
  assert.match(launcher, /bottom:\s*1px/);

  const cube = await readModule('cad/viewcube-cube.ts');
  for (const label of fixture.layout.viewcubeCompass) {
    assert.ok(cube.includes(`'${label}'`) || cube.includes(`N${label}`) || cube.includes(`= '${label}'`), `compass label ${label}`);
  }
  // The ViewCube paints the cube (all domains), never the legacy sphere.
  const view = await readModule('components/ViewCube.tsx');
  assert.ok(view.includes('drawCube'));
  assert.ok(view.includes("shape = 'cube'") || view.includes("data-shape=\"cube\"") || view.includes("shape: 'cube'"));
  assert.equal(view.includes('drawSphere('), false, 'the rendered ViewCube no longer paints the sphere');

  const layersSource = await readModule('components/LayersPalette.tsx');
  for (const column of fixture.layout.layerColumns) {
    assert.ok(
      layersSource.includes(`column--${column}`) || layersSource.includes(`'${column}'`) || layersSource.includes(`"${column}"`),
      `layer column ${column}`,
    );
  }
});
