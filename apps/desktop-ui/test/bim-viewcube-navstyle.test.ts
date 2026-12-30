// Visual-style contract for the ViewCube and the right-edge navigation bar.
//
// These are structural style checks, not pixel tests: they pin the dimensions,
// palette tokens, hover/active treatment and component scoping introduced for
// the view chrome, while the existing `viewcube*.test.ts` and
// `navigation-dock.test.ts` suites keep the interaction, DOM, accessibility and
// collapse contracts. No product name, external asset or global selector may
// enter either stylesheet.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readModule } from './helpers.ts';
import {
  COMPASS_LABEL_RATIO,
  COMPASS_RADIUS_RATIO,
} from '../src/cad/viewcube-canvas.ts';

/** The declaration block of the first exact `selector {` rule in `css`. */
function ruleFor(css, selector) {
  const start = css.indexOf(`${selector} {`);
  assert.ok(start >= 0, `${selector} has a rule`);
  return css.slice(start, css.indexOf('}', start));
}

/** All selectors in a comment-free stylesheet (comma lists split apart). */
function selectorsOf(css) {
  const clean = css.replace(/\/\*[\s\S]*?\*\//g, '');
  const found = [];
  const pattern = /([^{}]+)\{/g;
  let match;
  while ((match = pattern.exec(clean))) {
    for (const part of match[1].split(',')) {
      const selector = part.trim().replace(/\s+/g, ' ');
      if (selector) found.push(selector);
    }
  }
  return found;
}

const BRAND = /AutoCAD|SolidWorks|SketchUp|Trimble|Revit|Inventor|Navisworks|2026|2027/i;

test('ViewCube palette, surface and Home follow the reference proportions in both themes', async () => {
  const css = await readModule('components/viewcube.css');
  assert.ok(ruleFor(css, '.viewcube').includes('--viewball-size: 128px'), 'the 128px box token survives');

  const darkStart = css.indexOf(':root {');
  const darkBlock = css.slice(darkStart, css.indexOf('}', darkStart));
  for (const declaration of [
    '--cube-face: #d8dbe0;',
    '--cube-face-top: #f1f3f6;',
    '--cube-face-side: #b6bcc5;',
    '--cube-face-hover: #c4cad2;',
    '--cube-bevel: rgba(255, 255, 255, .55);',
    '--cube-edge: #3a424d;',
    '--cube-text: #2f3640;',
    '--cube-compass: #6f7b8a;',
    '--cube-compass-label: #b9c3cf;',
  ]) {
    assert.ok(darkBlock.includes(declaration), `dark cube palette declares ${declaration}`);
  }
  const lightStart = css.indexOf(':root[data-theme="light"]');
  const lightBlock = css.slice(lightStart, css.indexOf('}', lightStart));
  for (const declaration of [
    '--cube-face: #e2e4e8;',
    '--cube-face-side: #c3c8d0;',
    '--cube-face-hover: #c4cad2;',
    '--cube-edge: #6a737f;',
    '--cube-text: #333a44;',
    '--cube-compass: #c4cad2;',
    '--cube-compass-label: #5c6673;',
  ]) {
    assert.ok(lightBlock.includes(declaration), `light cube palette declares ${declaration}`);
  }

  // The inactive cube is slightly translucent and becomes opaque under the
  // pointer or when a hidden direction button takes focus.
  const canvas = ruleFor(css, '.viewcube__canvas');
  for (const declaration of [
    'width: 100%', 'height: 100%', 'display: block', 'touch-action: none',
    'user-select: none', 'cursor: grab', 'pointer-events: auto',
    'clip-path: circle(47%)', 'opacity: .9',
  ]) {
    assert.ok(canvas.includes(declaration), `.viewcube__canvas keeps ${declaration}`);
  }
  const hoverStart = css.indexOf('.viewcube__canvas:hover');
  assert.ok(hoverStart >= 0, 'the hover rule exists');
  assert.ok(css.slice(hoverStart, css.indexOf('}', hoverStart)).includes('opacity: 1'));
  assert.ok(css.includes(':focus-within .viewcube__canvas { opacity: 1; }'));
  assert.ok(css.includes('.viewcube__canvas:active { cursor: grabbing; }'));

  // A soft token-driven shadow belongs to the stage, never the clipped canvas.
  const stage = ruleFor(css, '.viewcube__stage');
  assert.ok(stage.includes('drop-shadow(0 3px 9px rgba(var(--shadow-rgb), .38))'));

  // Home is the small transparent house at the upper-left corner, not a framed
  // row under the cube.
  const home = ruleFor(css, '.viewcube__home');
  for (const declaration of [
    'position: absolute', 'top: 2px', 'left: 2px', 'width: 24px', 'height: 24px',
    'background: transparent', 'border: 0', 'display: grid', 'place-items: center',
  ]) {
    assert.ok(home.includes(declaration), `.viewcube__home declares ${declaration}`);
  }
  const homeHover = ruleFor(css, '.viewcube__home:hover:not(:disabled)');
  assert.ok(homeHover.includes('background: var(--hover)'));
  assert.ok(homeHover.includes('opacity: 1'));
  assert.equal(home.includes('box-shadow'), false, 'the Home glyph does not wear a card shadow');

  // Compact layout keeps the 44px touch target and returns it to flow under the
  // cube so it cannot cover the compass ring or a face.
  const mobile = await readModule('mobile.css');
  const mobileHome = ruleFor(mobile, ':root[data-layout="mobile"] .viewcube__home');
  assert.ok(mobileHome.includes('position: static'));
  assert.ok(mobileHome.includes('width: 44px') && mobileHome.includes('height: 44px'));
});

test('compass and face painting use the reference ratios without inventing camera data', async () => {
  assert.equal(COMPASS_RADIUS_RATIO, 0.4, 'the compass ring is 40% of the box radius');
  assert.equal(COMPASS_LABEL_RATIO, 0.37, 'the cardinal letters sit just inside the ring');
  const compass = await readModule('cad/half-ratio.ts');
  assert.ok(compass.includes('Math.min(13, Math.round(size * 0.095))'), 'the compass letters are taller');
  assert.ok(compass.includes('ctx.font = `700 ${fontSize}px ${fontFamily}`;'), 'compass letters are bold');
  const cube = await readModule('cad/viewcube-cube.ts');
  assert.ok(cube.includes('Math.max(1.5, size * 0.03)'), 'the cube corners are softly rounded');
  assert.ok(cube.includes('Math.min(12, Math.round(size * 0.086))'), 'the face labels stay subordinate to the compass');
  assert.ok(cube.includes('ctx.font = `700 ${fontSize}px ${fontFamily}`;'), 'face labels are bold');
  // The canvas contract itself is untouched: a real 2D painter over the host
  // basis, no animation loop, no stored mesh.
  const view = await readModule('components/ViewCube.tsx');
  for (const hook of [
    'className="viewcube__canvas"', 'aria-hidden="true"', 'aria-label={title}',
    'role="group"', 'data-shape="cube"', 'className="viewcube__home"',
    "shell.runStandardView('isometric')", 'onContextMenu={cubeMenu.onContextMenu}',
  ]) {
    assert.ok(view.includes(hook), `ViewCube keeps ${hook}`);
  }
});

test('the navigation bar is a translucent rounded card with quiet icons and clear states', async () => {
  const css = await readModule('components/navigation-dock.css');
  const card = ruleFor(css, '.navdock.navdock');
  for (const declaration of [
    'background: var(--navdock-bg)',
    'border: 1px solid var(--navdock-border)',
    'border-radius: 10px',
    'box-shadow: var(--navdock-shadow)',
    'backdrop-filter: blur(6px)',
  ]) {
    assert.ok(card.includes(declaration), `.navdock declares ${declaration}`);
  }
  const darkStart = css.indexOf(':root {');
  const darkBlock = css.slice(darkStart, css.indexOf('}', darkStart));
  for (const declaration of [
    '--navdock-bg: rgba(34, 41, 52, .82);',
    '--navdock-border: rgba(255, 255, 255, .14);',
    '--navdock-divider: rgba(255, 255, 255, .10);',
    '--navdock-icon: rgba(226, 232, 242, .78);',
    '--navdock-icon-hover-bg: rgba(255, 255, 255, .14);',
    '--navdock-icon-active-bg: rgba(0, 0, 0, .22);',
  ]) {
    assert.ok(darkBlock.includes(declaration), `dark nav tokens declare ${declaration}`);
  }
  const lightStart = css.indexOf(':root[data-theme="light"]');
  const lightBlock = css.slice(lightStart, css.indexOf('}', lightStart));
  for (const declaration of [
    '--navdock-bg: rgba(241, 244, 248, .88);',
    '--navdock-border: rgba(59, 72, 90, .20);',
    '--navdock-icon: rgba(49, 60, 76, .74);',
  ]) {
    assert.ok(lightBlock.includes(declaration), `light nav tokens declare ${declaration}`);
  }

  const rail = ruleFor(css, '.navrail.navrail');
  for (const declaration of ['gap: 3px', 'padding: 5px 0 7px', 'background: transparent', 'border-top: 1px solid var(--navdock-divider)']) {
    assert.ok(rail.includes(declaration), `.navrail declares ${declaration}`);
  }
  const button = ruleFor(css, '.navrail__button.navrail__button');
  for (const declaration of ['width: 34px', 'height: 34px', 'border-radius: 6px', 'color: var(--navdock-icon)']) {
    assert.ok(button.includes(declaration), `.navrail__button declares ${declaration}`);
  }
  assert.ok(ruleFor(css, '.navrail__button.navrail__button svg').includes('width: 20px'));
  assert.ok(ruleFor(css, '.navdock__toggle.navdock__toggle svg').includes('width: 16px'));
  assert.ok(ruleFor(css, '.navrail__button.navrail__button:hover:not(:disabled)').includes('background: var(--navdock-icon-hover-bg)'));
  assert.ok(ruleFor(css, '.navrail__button.navrail__button:active:not(:disabled)').includes('background: var(--navdock-icon-active-bg)'));
  const on = ruleFor(css, '.navrail__button.navrail__button.is-on');
  assert.ok(on.includes('background: var(--on)'));
  assert.ok(on.includes('color: var(--on-text)'));
  const rule = ruleFor(css, '.navrail__rule.navrail__rule');
  assert.ok(rule.includes('width: 22px') && rule.includes('background: var(--navdock-divider)'));

  // The component still owns the same DOM, aria and collapse behavior; only the
  // stylesheet import is new.
  const dock = await readModule('components/NavigationDock.tsx');
  for (const hook of [
    "import './navigation-dock.css';",
    'className="navdock app-region"',
    "data-rail={open ? 'open' : 'closed'}",
    'aria-expanded={open}',
    'aria-label={label}',
    'onClick={toggle}',
    'useNavRailState()',
    'open ? \'chevronUp\' : \'chevronDown\'',
    '<NavRail open={open} />',
  ]) {
    assert.ok(dock.includes(hook), `NavigationDock keeps ${hook}`);
  }
  const railSource = await readModule('components/NavRail.tsx');
  for (const hook of [
    'export function NavRail({ open }: NavRailProps)',
    'if (!open) return null;',
    'role="toolbar"',
    "aria-label={t('shell.nav')}",
    "const NAV_ITEMS = ['FIT', 'ZOOMIN', 'ZOOMOUT', 'PAN', 'ORBIT'];",
    'aria-pressed={open}',
    'shell.runCommand(id)',
  ]) {
    assert.ok(railSource.includes(hook), `NavRail keeps ${hook}`);
  }
  const state = await readModule('layout/nav-rail-state.ts');
  assert.ok(state.includes('navigation.navbarVisible'), 'desktop collapse remains host truth');
  assert.ok(state.includes("shell.runCommand('NAVBAR')"), 'the toggle still issues the real command');
  assert.ok(state.includes('useState(false)'), 'compact startup state is unchanged');
  assert.equal(css.includes('display: none'), false, 'the polish never hides the rail or its controls');

  // Existing geometry tests pin style.css; the compact and mechanical profiles
  // keep their own higher-specificity rules untouched.
  const mobile = await readModule('mobile.css');
  assert.ok(ruleFor(mobile, ':root[data-layout="mobile"] .navrail__button').includes('width: 44px'));
  const style = await readModule('style.css');
  assert.ok(style.includes(':root[data-domain="mechanical"] .navdock'));
});

test('the two stylesheets stay component-scoped and carry no brand or external asset', async () => {
  const cubeCss = await readModule('components/viewcube.css');
  const navCss = await readModule('components/navigation-dock.css');

  for (const selector of selectorsOf(cubeCss)) {
    if (selector.startsWith(':root')) continue;
    assert.match(selector, /^\.(viewcube|viewball-layer)/, `ViewCube selector is component-scoped: ${selector}`);
  }
  for (const selector of selectorsOf(navCss)) {
    if (selector.startsWith(':root')) continue;
    assert.match(selector, /^\.(navdock|navrail)/, `navigation selector is component-scoped: ${selector}`);
  }
  assert.equal(cubeCss.includes('.navdock'), false, 'ViewCube CSS does not style the dock');
  assert.equal(navCss.includes('.viewcube'), false, 'navigation CSS does not style the cube');
  assert.equal(cubeCss.includes('--navdock-'), false, 'nav tokens never leak into the cube sheet');
  assert.equal(navCss.includes('--cube-'), false, 'cube tokens never leak into the nav sheet');
  const cubeCode = cubeCss.replace(/\/\*[\s\S]*?\*\//g, '');
  const navCode = navCss.replace(/\/\*[\s\S]*?\*\//g, '');
  assert.equal(cubeCode.includes('[data-domain'), false, 'the cube styling is not domain-branched');
  assert.equal(navCode.includes('[data-domain='), false, 'the nav polish leaves the mechanical rule to style.css');
  assert.equal(cubeCss.includes('url('), false, 'no external image in the cube sheet');
  assert.equal(navCss.includes('url('), false, 'no external image in the nav sheet');

  const sources = [
    cubeCss,
    navCss,
    await readModule('components/ViewCube.tsx'),
    await readModule('components/NavigationDock.tsx'),
    await readModule('components/NavRail.tsx'),
    await readModule('cad/half-ratio.ts'),
    await readModule('cad/viewcube-cube.ts'),
  ];
  for (const source of sources) {
    assert.doesNotMatch(source, BRAND, 'no product name in the view chrome sources');
    assert.doesNotMatch(source, /https?:\/\//, 'no external URL in the view chrome sources');
  }
  // No hardcoded copy was added to the stylesheets or components: the face and
  // tool labels still come from the catalog.
  for (const css of [cubeCss, navCss]) {
    assert.doesNotMatch(css, /content:\s*['"]/, 'stylesheets carry no text content');
  }
});
