// Contract tests for the ViewCube's host-derived facts and its canvas host.
//
// Three contracts, none of them pixels:
//
//   * the AutoCAD defaults fill an absent `navigation` block, and the visibility
//     rule is the host's `NAVVCUBEDISPLAY` class bit **and** the matching
//     `DISPLAYVIEWCUBEIN2D/3D` gate (with a `null` view falling into the 2D
//     class, exactly like the host's own default);
//   * the basis is the host camera in screen space (identity for the canonical
//     front view, the old `matrix3d` columns for top/right as axis triples), and
//     a degenerate/non-finite basis returns `null` — never a guessed orientation;
//   * the component is a 2D canvas plus six hidden real buttons and Home: one
//     volatile-store subscription (so an orbit does not re-render the shell),
//     standard views through `runStandardView`, the drag through `runOrbit`.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import {
  DEFAULT_NAVIGATION,
  navigationSettings,
  viewCubeBasis,
  viewCubeClass,
  viewCubeVisible,
} from '../src/cad/viewcube.ts';

const camera = (overrides = {}) => ({
  mode: '3d',
  projection: 'orthographic',
  eye: [0, 0, 10],
  target: [0, 0, 0],
  up: [0, 1, 0],
  ...overrides,
});

/** The basis axes as plain arrays, so a failure prints the numbers. */
const axesOf = basis => basis.axes.map(axis => [...axis]);

test('an absent navigation block keeps AutoCAD defaults; a present block is honoured', () => {
  assert.deepEqual(navigationSettings(undefined), DEFAULT_NAVIGATION);
  assert.deepEqual(navigationSettings(null), DEFAULT_NAVIGATION);
  assert.equal(DEFAULT_NAVIGATION.navbarVisible, true);
  assert.equal(DEFAULT_NAVIGATION.viewCubeDisplay, 3);
  assert.equal(DEFAULT_NAVIGATION.viewCubeIn2d, true);
  assert.equal(DEFAULT_NAVIGATION.viewCubeIn3d, true);
  const custom = { navbarVisible: false, viewCubeDisplay: 2, viewCubeIn2d: false, viewCubeIn3d: true };
  assert.deepEqual(navigationSettings(custom), custom);
  // A partial/typed-wrong block never produces `undefined` fields: a later
  // reader (the rail, the stylesheet decision) always gets a real boolean/bit.
  const fallback = navigationSettings({ navbarVisible: 'yes', viewCubeDisplay: 9 });
  assert.equal(fallback.navbarVisible, true);
  assert.equal(fallback.viewCubeDisplay, 3);
});

test('the cube class and the display bit follow the live view mode', () => {
  assert.equal(viewCubeClass(null), 2);
  assert.equal(viewCubeClass(camera({ mode: '2d' })), 2);
  assert.equal(viewCubeClass(camera({ mode: '3d' })), 3);

  // 3D styles only: display bit 1, 3D gate.
  const threeOnly = navigationSettings({ navbarVisible: true, viewCubeDisplay: 1, viewCubeIn2d: true, viewCubeIn3d: true });
  assert.equal(viewCubeVisible(camera({ mode: '3d' }), threeOnly), true);
  assert.equal(viewCubeVisible(camera({ mode: '2d' }), threeOnly), false);
  // The gate is independent of the bit.
  const threeGateOff = navigationSettings({ navbarVisible: true, viewCubeDisplay: 3, viewCubeIn2d: true, viewCubeIn3d: false });
  assert.equal(viewCubeVisible(camera({ mode: '3d' }), threeGateOff), false);
  assert.equal(viewCubeVisible(camera({ mode: '2d' }), threeGateOff), true);

  // 2D styles only: display bit 2, 2D gate.
  const twoOnly = navigationSettings({ navbarVisible: true, viewCubeDisplay: 2, viewCubeIn2d: true, viewCubeIn3d: true });
  assert.equal(viewCubeVisible(camera({ mode: '2d' }), twoOnly), true);
  assert.equal(viewCubeVisible(camera({ mode: '3d' }), twoOnly), false);
  const twoGateOff = navigationSettings({ navbarVisible: true, viewCubeDisplay: 3, viewCubeIn2d: false, viewCubeIn3d: true });
  assert.equal(viewCubeVisible(camera({ mode: '2d' }), twoGateOff), false);
  assert.equal(viewCubeVisible(camera({ mode: '3d' }), twoGateOff), true);

  // Display 0 hides both classes; an absent block shows both.
  const none = navigationSettings({ navbarVisible: true, viewCubeDisplay: 0, viewCubeIn2d: true, viewCubeIn3d: true });
  assert.equal(viewCubeVisible(camera(), none), false);
  assert.equal(viewCubeVisible(camera({ mode: '2d' }), none), false);
  assert.equal(viewCubeVisible(camera(), undefined), true);

  // A host that reports null still shows the unavailable cube when the 2D gate
  // allows it: the null stays visible instead of silently removing the control.
  assert.equal(viewCubeVisible(null, undefined), true);
  assert.equal(viewCubeVisible(null, twoGateOff), false, 'the null view takes the 2D gate');
  assert.equal(viewCubeVisible(null, navigationSettings({ navbarVisible: true, viewCubeDisplay: 3, viewCubeIn2d: true, viewCubeIn3d: false })), true);
  assert.equal(viewCubeVisible(null, navigationSettings({ navbarVisible: true, viewCubeDisplay: 2, viewCubeIn2d: false, viewCubeIn3d: true })), false);
});

test('the canonical front view is the identity basis', () => {
  // The host's FRONT is eye −Y with +Z up; the cube's front face (+Z local) faces
  // the reader and no axis is rotated or turned away.
  const basis = viewCubeBasis(camera({ eye: [0, -10, 0], up: [0, 0, 1] }));
  assert.deepEqual(axesOf(basis), [[1, 0, 0], [0, 1, 0], [0, 0, 1]]);
  assert.equal(basis.projection, 'orthographic');
});

test('top and right views put the host camera basis on screen, with CSS y inverted', () => {
  // These are the columns the old CSS `matrix3d(...)` produced, now as the images
  // of the three cube-local axes. TOP: the top face reaches the reader and the
  // front face projects down the screen ([0, 1, 0]).
  const top = viewCubeBasis(camera({ eye: [0, 0, 10], up: [0, 1, 0] }));
  assert.deepEqual(axesOf(top), [[1, 0, 0], [0, 0, -1], [0, 1, 0]]);
  // RIGHT: looking from +x makes the right face point at the viewer (+depth).
  const right = viewCubeBasis(camera({ eye: [10, 0, 0], up: [0, 0, 1] }));
  assert.deepEqual(axesOf(right), [[0, 0, 1], [0, 1, 0], [-1, 0, 0]]);
  // The host's lens is carried through, not guessed.
  assert.equal(viewCubeBasis(camera({ projection: 'perspective' })).projection, 'perspective');
  assert.equal(viewCubeBasis(camera({ projection: 'sideways' })).projection, 'orthographic');
});

test('a missing or degenerate basis never fabricates an orientation', () => {
  assert.equal(viewCubeBasis(null), null);
  assert.equal(viewCubeBasis(undefined), null);
  // eye == target: no direction.
  assert.equal(viewCubeBasis(camera({ eye: [0, 0, 0], target: [0, 0, 0] })), null);
  // up parallel to z: no right vector.
  assert.equal(viewCubeBasis(camera({ up: [0, 0, 1] })), null);
  // A non-finite value is refused (the status validator already rejects it; the
  // renderer must not turn NaN into a basis if a test double slips through).
  assert.equal(viewCubeBasis(camera({ eye: [Number.NaN, 0, 1] })), null);
});

test('the component is a cube canvas with hidden real directions, Home and an orbit drag for every domain', async () => {
  const source = await readModule('components/ViewCube.tsx');
  assert.ok(source.includes('useSyncExternalStore('), 'the orbit lives in the leaf');
  assert.ok(source.includes('volatileStatusStore.subscribe'));
  assert.ok(source.includes('volatileStatusStore.getView'));
  // A 2D canvas, sized in CSS px and scaled by the device pixel ratio.
  assert.ok(source.includes('className="viewcube__canvas"'));
  assert.ok(source.includes('aria-hidden="true"'), 'the canvas is decoration');
  assert.ok(source.includes("getContext('2d')"), 'a real 2D context, with an explicit failure state');
  assert.ok(source.includes('setTransform(ratio, 0, 0, ratio, 0, 0)'), 'the backing store follows devicePixelRatio');
  assert.ok(source.includes('ResizeObserver'), 'a size change redraws');
  assert.ok(source.includes('MutationObserver') && source.includes('THEME_ATTRIBUTE'), 'a theme switch re-reads the tokens');
  assert.ok(source.includes('readCubePalette'), 'the palette comes from the CSS tokens');
  assert.ok(source.includes("getPropertyValue('--font-ui')"), 'the label font is the chrome token, not the UA default');
  assert.equal(source.includes('requestAnimationFrame'), false, 'no permanent animation loop in the component');
  // One shape for every application domain: no domain branch, no sphere fallback.
  assert.ok(source.includes('data-shape="cube"'), 'the cube carries its shape marker');
  assert.equal(source.includes('currentDomain'), false, 'the shape is not chosen by application domain');
  assert.equal(source.includes('drawSphere'), false, 'the component never paints the sphere');
  assert.equal(source.includes('pickSphere'), false, 'the component never picks sphere caps');
  // Six directions + Home stay real, focusable controls.
  assert.ok(source.includes('SPHERE_DIRECTIONS.map'), 'the direction table is the single source');
  assert.ok(source.includes('className="sr-only"'), 'the directions are visually hidden, not removed');
  for (const face of ['front', 'back', 'left', 'right', 'top', 'bottom']) {
    assert.ok(source.includes(`'viewcube.face.${face}'`), `${face} has a catalog key`);
  }
  assert.ok(source.includes('shell.runStandardView(direction.view)'), 'a face is a standard view, never a camera write');
  assert.ok(source.includes("shell.runStandardView('isometric')"));
  assert.ok(source.includes('standardViewAvailable(shell, direction.view)'), 'shared admission, not a local guess');
  assert.ok(source.includes('standardViewUnavailableReasonKey'), 'a refusal keeps the shared reason key');
  // The pointer split: a click picks a face, a drag orbits through the coalescer.
  assert.ok(source.includes('pickCube('), 'a click hit-tests the visible cube faces');
  assert.ok(source.includes('drawCube('), 'the painter takes the host basis, not a stored mesh');
  assert.ok(source.includes('new OrbitDrag('), 'a drag goes through the one coalescer');
  assert.ok(source.includes('orbitDelta('), 'the drag uses the host-mirroring delta');
  assert.ok(source.includes('orbitRadiansPerPixel('), 'the drag rate comes from the sensitivity helper');
  assert.ok(source.includes('orbitDelta(from, to, orbitRate)'), 'the chosen rate is passed to the delta');
  // The rate is host truth from `cad_status.navigation`, with the documented
  // 100 % fallback for an older host: no localStorage, no second singleton.
  assert.ok(source.includes('navigation?.orbitSensitivityPercent'), 'the percentage is read from the status block');
  assert.ok(source.includes('?? 100'), 'an absent field keeps the base rate');
  assert.equal(source.includes('localStorage'), false, 'a setting is host truth, never a local copy');
  assert.ok(source.includes('orbitAvailable('), 'the carrier/view gate is shared, not local');
  assert.ok(source.includes('onLostPointerCapture') && source.includes('onPointerCancel'), 'a cancelled gesture ends without a camera move');
  // The honest states.
  assert.ok(source.includes("t('viewcube.orientation_unavailable')"), 'a null/degenerate view is explicit');
  assert.ok(source.includes("t('viewcube.render_unavailable')"), 'a canvas failure is explicit');
  assert.ok(source.includes("t('viewcube.standard_only')"), 'the standard-view limit is stated');
  assert.ok(source.includes("t('viewcube.orbit_hint')"), 'the drag is described');
  assert.ok(source.includes("'viewcube.orbit_needs_3d'"), 'the 2D refusal has the cube wording');
  assert.ok(
    source.includes('shell.reportError(orbitHint)'),
    'a drag that cannot orbit reports the shared reason instead of doing nothing',
  );
});

test('the cube canvas labels follow the active catalog and repaint on a language switch', async () => {
  const source = await readModule('components/ViewCube.tsx');
  for (const face of ['front', 'back', 'left', 'right', 'top', 'bottom']) {
    assert.ok(source.includes(`'viewcube.short.${face}'`), `${face} has a short painted-label key`);
    // The accessibility labels keep their full-name keys, not the short ones.
    assert.ok(source.includes(`'viewcube.face.${face}'`), `${face} keeps its accessible-name key`);
  }
  assert.match(
    source,
    /const\s*\{\s*t,\s*locale\s*\}\s*=\s*useI18n\(\)/,
    'the stage reads the active translator and locale',
  );
  assert.ok(source.includes('useMemo'), 'the labels are memoized, not rebuilt on every frame');
  assert.match(source, /labels:\s*faceLabels/, 'the painter receives the localized face labels');
  // The paint effect reruns when the language or the derived label map changes.
  assert.match(
    source,
    /drawCube\([\s\S]*?\},\s*\[[^\]]*locale[^\]]*faceLabels[^\]]*\]\);/,
    'the paint effect depends on the language and the label map',
  );
  // No hardcoded face copy: every painted label comes from the catalog.
  for (const literal of ['FRONT', 'RIGHT', 'TOP', 'LEFT', 'BACK', 'BOTTOM', '前面', '顶面']) {
    assert.equal(source.includes(`'${literal}'`), false, `no hardcoded '${literal}' label`);
  }
});

test('the ViewCube short face labels exist in both catalogs and stay unbranded', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  const expected = {
    front: ['前', 'FRONT'],
    back: ['后', 'BACK'],
    right: ['右', 'RIGHT'],
    left: ['左', 'LEFT'],
    top: ['顶', 'TOP'],
    bottom: ['底', 'BOTTOM'],
  };
  const banned = /AutoCAD|SolidWorks|SketchUp|Trimble|Revit|2026|2027|未建模|尚未实现|not modelled|not modeled|not implemented|\bADR\b|\bcontract\b|\bpending\b|宿主|\bhost\b/i;
  const zhKeys = Object.keys(zh).filter(key => key.startsWith('viewcube.short.')).sort();
  const enKeys = Object.keys(en).filter(key => key.startsWith('viewcube.short.')).sort();
  assert.deepEqual(zhKeys, enKeys, 'both catalogs declare the same short keys');
  assert.equal(zhKeys.length, 6, 'six face labels, no more');
  for (const [face, [zhText, enText]] of Object.entries(expected)) {
    const key = `viewcube.short.${face}`;
    assert.equal(zh[key], zhText, `zh-CN ${key}`);
    assert.equal(en[key], enText, `en ${key}`);
    assert.doesNotMatch(zh[key], banned, `zh-CN ${key} uses no brand or development wording`);
    assert.doesNotMatch(en[key], banned, `en ${key} uses no brand or development wording`);
  }
});

test('the cube stylesheet is its own layer, sized for the cube and compass, and not fixed', async () => {
  const css = await readModule('components/viewcube.css');
  const ruleFor = selector => {
    const start = css.indexOf(`${selector} {`);
    assert.ok(start >= 0, `${selector} has a rule`);
    return css.slice(start, css.indexOf('}', start));
  };
  assert.ok(ruleFor('.viewcube').includes('--viewball-size: 128px'), 'the cube size is a token');
  // The cube palette lives here (dark defaults + light override), not in style.css.
  const darkBlock = css.slice(css.indexOf(':root {'), css.indexOf('}', css.indexOf(':root {')));
  for (const token of ['--cube-face:', '--cube-face-top:', '--cube-face-side:', '--cube-edge:', '--cube-text:', '--cube-compass:']) {
    assert.ok(darkBlock.includes(token), `the dark cube palette declares ${token}`);
  }
  const lightStart = css.indexOf(':root[data-theme="light"]');
  assert.ok(lightStart >= 0, 'the light theme block exists');
  const lightBlock = css.slice(lightStart, css.indexOf('}', lightStart));
  for (const token of ['--cube-face:', '--cube-face-side:', '--cube-edge:', '--cube-text:', '--cube-compass:']) {
    assert.ok(lightBlock.includes(token), `the light cube palette re-declares ${token}`);
  }
  const layer = ruleFor('.viewball-layer');
  for (const declaration of ['position: absolute', 'inset: 0', 'z-index: 6', 'overflow: visible', 'pointer-events: none']) {
    assert.ok(layer.includes(declaration), `.viewball-layer keeps ${declaration}`);
  }
  const ball = ruleFor('.viewcube');
  assert.ok(ball.includes('position: absolute'), 'the ball floats over the drawing');
  assert.ok(ball.includes('top: 14px'), 'desktop: 14px below the drawing edge');
  assert.ok(ball.includes('right: calc(var(--navrail-w) + 14px)'), 'desktop: offset left of the rail');
  assert.ok(ball.includes('width: var(--viewball-size)'));
  assert.ok(ball.includes('pointer-events: none'), 'the card lets the drawing through');
  const canvas = ruleFor('.viewcube__canvas');
  for (const declaration of ['width: 100%', 'height: 100%', 'display: block', 'touch-action: none', 'pointer-events: auto', 'clip-path: circle(47%)']) {
    assert.ok(canvas.includes(declaration), `.viewcube__canvas keeps ${declaration}`);
  }
  // The Home button is a real adjacent target, not a caption inside the ball.
  assert.ok(ruleFor('.viewcube__home').includes('width: 24px'), 'a 24px desktop Home target');
  assert.equal(/position:\s*fixed/.test(css), false, 'the cube is an overlay in the workspace, never viewport-fixed');
  assert.equal(css.includes('.viewcube__face'), false, 'the faces are canvas paint, not DOM faces');
  // Cube styles stay in their own file; the shared sheet keeps the dock frame
  // and owns no canvas rule or cube token.
  const style = await readModule('style.css');
  assert.equal(style.includes('.viewcube__canvas'), false, 'no cube canvas rule in style.css');
  assert.ok(style.includes('.navdock'), 'the dock frame lives with the other regions');
  assert.ok(style.includes('--ball-surface:') && style.includes('--ball-rim:'), 'the legacy ball tokens remain for the sphere helpers');
  assert.equal(style.includes('--cube-'), false, 'the cube tokens live in viewcube.css, not the shared sheet');
  const styleLightStart = style.indexOf(':root[data-theme="light"]');
  const styleLightBlock = style.slice(styleLightStart, style.indexOf('\n}', styleLightStart));
  assert.ok(styleLightBlock.includes('--ball-surface:') && styleLightBlock.includes('--ball-highlight:'), 'the light theme re-reads the ball');
});
