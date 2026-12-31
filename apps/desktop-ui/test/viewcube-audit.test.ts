// ViewCube + ViewCube context menu audit.
//
// Source and pure-model contracts (no DOM mount, no pixel evidence): every
// direction is a real standard-view request, Home is the isometric reset, the
// menu routes the same views and the two real mode commands, accessible names
// and disabled reasons come from existing catalogs, keyboard users can open the
// menu and get focus back, long painted labels stay inside their face, the
// controls keep a >=22px touch target and the floating cube stays out of the
// drawing/dock stacking order. No new catalog key, direct host I/O or status
// write is introduced.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import {
  standardViewForMenuId,
  VIEWCUBE_MENU_IDS,
  VIEWCUBE_SECTION_IDS,
  VIEWCUBE_STANDARD_VIEW_IDS,
  viewCubeMenu,
  viewCubeMenuAnchor,
  viewCubeMenuKey,
} from '../src/cad/viewcube-menu.ts';
import { STANDARD_VIEW_KEYS, STANDARD_VIEWS } from '../src/cad/view3d.ts';
import { SPHERE_DIRECTIONS } from '../src/cad/viewcube-canvas.ts';
import { placeContextMenu } from '../src/commands/context-menu.ts';
import { COMMAND_CATALOG } from '../src/commands/catalog.ts';

const CJK = /[\u3400-\u4dbf\u4e00-\u9fff\u3000-\u303f\uff00-\uffef]/;
const PRODUCT = /\b(?:AutoCAD|Revit|SolidWorks|SketchUp|Trimble|Inventor|Navisworks|YACR)\b/i;
const DIRECT_IO = /\b(?:fetch|XMLHttpRequest|localStorage|sessionStorage|indexedDB|WebSocket|invoke)\b|@tauri-apps|node:fs|\breadFile\b|\bwriteFile\b/;

// The exact existing ViewCube catalog surface. Pinning the set (not the
// catalog's overall size) catches a new key sneaking into this feature.
const VIEWCUBE_KEYS = [
  'viewcube.face.back',
  'viewcube.face.bottom',
  'viewcube.face.front',
  'viewcube.face.left',
  'viewcube.face.right',
  'viewcube.face.top',
  'viewcube.hidden_by_display',
  'viewcube.home',
  'viewcube.orbit_hint',
  'viewcube.orbit_needs_3d',
  'viewcube.orientation_unavailable',
  'viewcube.render_unavailable',
  'viewcube.short.back',
  'viewcube.short.bottom',
  'viewcube.short.front',
  'viewcube.short.left',
  'viewcube.short.right',
  'viewcube.short.top',
  'viewcube.standard_only',
  'viewcube.title',
];

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');

function stripComments(source) {
  return source
    .replace(/\/\*[\s\S]*?\*\//g, '')
    .replace(/(^|[^:])\/\/[^\n]*/g, '$1');
}

function ruleFor(css, selector) {
  const start = css.indexOf(`${selector} {`);
  assert.ok(start >= 0, `${selector} has a rule`);
  return css.slice(start, css.indexOf('}', start));
}

function selectorsOf(css) {
  const clean = css.replace(/\/\*[\s\S]*?\*\//g, '');
  const out = [];
  const pattern = /([^{}]+)\{/g;
  let match;
  while ((match = pattern.exec(clean)) !== null) {
    for (const part of match[1].split(',')) {
      const selector = part.replace(/\s+/g, ' ').trim();
      if (selector !== '' && !selector.startsWith('@')) out.push(selector);
    }
  }
  return out;
}

function px(value) {
  const match = /^(\d+(?:\.\d+)?)px$/.exec(value ?? '');
  return match ? Number(match[1]) : NaN;
}

test('every cube face, Home and the seven menu rows reach the real standard-view channel', async () => {
  const view = await readModule('components/ViewCube.tsx');
  const hook = await readModule('components/ViewCubeContextMenu.tsx');

  // Six painted faces map one-to-one to the six non-isometric machine keys.
  assert.deepEqual(SPHERE_DIRECTIONS.map(direction => direction.view), [
    'front', 'back', 'right', 'left', 'top', 'bottom',
  ]);
  for (const direction of SPHERE_DIRECTIONS) {
    assert.equal(direction.view, direction.id, `${direction.id} sends its own machine key`);
    assert.ok(STANDARD_VIEW_KEYS.includes(direction.view), `${direction.view} is a standard view`);
  }
  assert.ok(STANDARD_VIEW_KEYS.includes('isometric'), 'Home owns the isometric view');

  // A canvas click picks a visible face and dispatches through the shared
  // admission + standard-view channel, never a name-only command or camera write.
  assert.ok(view.includes('const direction = DIRECTION_BY_ID.get(id);'));
  assert.ok(view.includes('shell.runStandardView(direction.view);'));
  assert.ok(view.includes('standardViewAvailable(shell, direction.view)'));
  const pointerUpStart = view.indexOf('const handlePointerUp =');
  const pointerUpEnd = view.indexOf('const endGesture', pointerUpStart);
  assert.ok(pointerUpStart >= 0 && pointerUpEnd > pointerUpStart);
  const pointerUp = view.slice(pointerUpStart, pointerUpEnd);
  assert.ok(pointerUp.includes('if (gesture.dragging)'), 'a drag stays a navigation gesture');
  assert.ok(
    pointerUp.indexOf('if (gesture.dragging)') < pointerUp.indexOf('pickCube(basis'),
    'the drag branch returns before a face is picked',
  );
  assert.ok(pointerUp.includes('shell.runStandardView(direction.view);'), 'a click reaches the standard view');

  // A drag goes to the coalesced orbit channel, never to a standard view.
  const pointerMoveStart = view.indexOf('const handlePointerMove =');
  const pointerMoveEnd = view.indexOf('const handlePointerUp =', pointerMoveStart);
  const pointerMove = view.slice(pointerMoveStart, pointerMoveEnd);
  assert.ok(pointerMove.includes('gesture.orbit.push(delta.yaw, delta.pitch)'));
  assert.ok(pointerMove.includes('orbitDelta(from, to, orbitRate)'));
  assert.equal(pointerMove.includes('runStandardView'), false);
  assert.ok(view.includes("shell.runStandardView('isometric')"), 'Home resets to isometric');
  assert.equal(
    /runStandardView\((?!direction\.view\)|'isometric'\)|view\))/.test(view),
    false,
    'ViewCube only sends a face direction or Home',
  );

  // The menu model exposes Home, the seven standard views and the two real
  // mode commands; only the mode rows carry a command token.
  const menu = viewCubeMenu(true, true, true, () => true);
  const standardRows = menu.sections.find(section => section.id === VIEWCUBE_SECTION_IDS.standardViews).items;
  assert.deepEqual(standardRows.map(row => row.id), STANDARD_VIEWS.map(entry => VIEWCUBE_STANDARD_VIEW_IDS[entry.standardView]));
  assert.ok(standardRows.every(row => row.command === null));
  for (const entry of STANDARD_VIEWS) {
    assert.equal(standardViewForMenuId(VIEWCUBE_STANDARD_VIEW_IDS[entry.standardView]), entry.standardView);
  }
  assert.equal(standardViewForMenuId(VIEWCUBE_MENU_IDS.home), null);
  const modeRows = menu.sections.find(section => section.id === VIEWCUBE_SECTION_IDS.mode).items;
  assert.deepEqual(modeRows.map(row => [row.id, row.command]), [
    [VIEWCUBE_MENU_IDS.switch23, 'SWITCH2D3D'],
    [VIEWCUBE_MENU_IDS.projection, 'PROJECTION'],
  ]);
  for (const row of modeRows) {
    assert.ok(COMMAND_CATALOG.some(entry => entry.id === row.command), `${row.command} is a real command`);
  }
  assert.ok(hook.includes("shell.canCommand('SWITCH2D3D')"));
  assert.ok(hook.includes("shell.canCommand('PROJECTION')"));
  assert.ok(hook.includes('const view = standardViewForMenuId(item.id);'));
  assert.ok(hook.includes('shell.runStandardView(view);'));
  assert.ok(hook.includes('item.id === VIEWCUBE_MENU_IDS.home'));
  assert.ok(hook.includes("shell.runStandardView('isometric')"));
  assert.ok(hook.includes('if (item.command !== null) shell.runCommand(item.command)'));
});

test('the menu keeps disabled rows visible with the shared admission answer', () => {
  const denied = viewCubeMenu(false, false, false, () => false);
  assert.equal(denied.sections.length, 3);
  assert.equal(denied.sections.flatMap(section => section.items).length, 10);
  assert.ok(denied.sections.flatMap(section => section.items).every(row => row.enabled === false));
  const onlyLeft = viewCubeMenu(false, true, false, view => view === 'left');
  const views = onlyLeft.sections.find(section => section.id === VIEWCUBE_SECTION_IDS.standardViews).items;
  assert.equal(views.length, 7, 'an unavailable view is disabled, never removed');
  assert.deepEqual(views.map(row => [row.id, row.enabled]), [
    ['viewcube.view.top', false],
    ['viewcube.view.bottom', false],
    ['viewcube.view.front', false],
    ['viewcube.view.back', false],
    ['viewcube.view.left', true],
    ['viewcube.view.right', false],
    ['viewcube.view.isometric', false],
  ]);
  assert.deepEqual(
    onlyLeft.sections.find(section => section.id === VIEWCUBE_SECTION_IDS.mode).items.map(row => [row.id, row.enabled]),
    [['viewcube.switch_2d_3d', true], ['viewcube.projection', false]],
  );
});

test('accessible names, titles, disabled reasons and the explicit fallback are sourced from existing keys', async () => {
  const view = await readModule('components/ViewCube.tsx');
  assert.equal((view.match(/role="group"/g) ?? []).length, 2, 'both cube states are labelled groups');
  assert.equal((view.match(/aria-label=\{title\}/g) ?? []).length, 2);
  assert.ok(view.includes("const title = t('viewcube.title');"));
  assert.ok(view.includes("const groupTitle = `${title} — ${orbitHint} — ${t('viewcube.standard_only')}`;"));
  assert.ok(view.includes('title={groupTitle}'));
  assert.ok(view.includes('aria-hidden="true"'), 'the canvas is decoration, never the accessible name');
  assert.ok(view.includes('role="img"'));
  assert.ok(view.includes('aria-label={message}'));
  assert.ok(view.includes('title={message}'));
  assert.equal((view.match(/disabled=\{!enabled\}/g) ?? []).length, 2, 'Home and every direction carry disabled');
  assert.equal((view.match(/aria-label=\{label\}/g) ?? []).length, 2);
  assert.equal((view.match(/`\$\{label\} — \$\{refusal\}`/g) ?? []).length, 2,
    'enabled controls show the label and disabled controls show the refusal');
  assert.equal((view.match(/const refusal = t\(standardViewUnavailableReasonKey\(shell,/g) ?? []).length, 2);
  assert.equal((view.match(/title=\{enabled \? label :/g) ?? []).length, 2);
  assert.ok(view.includes('standardViewUnavailableReasonKey(shell, direction.view)'));
  assert.ok(view.includes('standardViewUnavailableReasonKey(shell, \'isometric\')'));

  // Every literal catalog key in the component, plus the dynamic direction /
  // short-name tables and the menu rows' label keys, exists in both catalogs.
  // The menu row ids (`viewcube.view.*`) are stable item identifiers, not
  // catalog keys; the label keys above are `view.standard.*`.
  const referenced = new Set([
    ...[...view.matchAll(/'((?:viewcube|view)\.[a-z0-9_.]+)'/g)].map(match => match[1]),
    ...STANDARD_VIEWS.map(entry => entry.labelKey),
    ...viewCubeMenu(true, true, true, () => true).sections.flatMap(section => section.items.map(row => row.key)),
  ]);
  for (const key of referenced) {
    assert.equal(typeof zh[key], 'string', `zh-CN ${key}`);
    assert.equal(typeof en[key], 'string', `en ${key}`);
    assert.ok(zh[key].trim().length > 0, `zh-CN ${key} is non-empty`);
    assert.ok(en[key].trim().length > 0, `en ${key} is non-empty`);
  }
});

test('ContextMenu or Shift+F10 opens the menu at the real cube box and restores focus on dismiss', () => {
  assert.equal(viewCubeMenuKey('ContextMenu'), 'context-menu');
  assert.equal(viewCubeMenuKey('F10', { shift: true }), 'shift-f10');
  assert.equal(viewCubeMenuKey('F10'), null);
  assert.equal(viewCubeMenuKey('ContextMenu', { shift: true }), null);
  for (const modifier of ['ctrl', 'alt', 'meta']) {
    assert.equal(viewCubeMenuKey('ContextMenu', { [modifier]: true }), null, `${modifier}+ContextMenu`);
    assert.equal(viewCubeMenuKey('F10', { shift: true, [modifier]: true }), null, `Shift+${modifier}+F10`);
  }
  assert.equal(viewCubeMenuKey('ContextMenu', {}, true), null, 'IME composition keeps the key');
  assert.equal(viewCubeMenuKey('F10', { shift: true }, true), null);
  for (const key of ['Escape', 'Enter', ' ', 'ArrowDown', 'Tab', 'F2', 'ContextMenu2']) {
    assert.equal(viewCubeMenuKey(key), null, key);
  }

  assert.deepEqual(viewCubeMenuAnchor({ left: 120, bottom: 180 }), { x: 120, y: 180 });
  const anchor = viewCubeMenuAnchor({ left: 320, bottom: 300 });
  const placed = placeContextMenu({
    anchor,
    size: { width: 208, height: 260 },
    viewport: { width: 320, height: 300 },
  });
  assert.ok(placed.left >= 8 && placed.left + 208 <= 320 - 8, 'the narrow viewport clamps horizontally');
  assert.ok(placed.top >= 8 && placed.top + 260 <= 300 - 8, 'the narrow viewport clamps vertically');
});

test('keyboard menu wiring anchors on the cube, restores the focused trigger and closes when hidden', async () => {
  const hook = await readModule('components/ViewCubeContextMenu.tsx');
  const view = await readModule('components/ViewCube.tsx');

  assert.ok(hook.includes('viewCubeMenuKey('));
  assert.ok(hook.includes('viewCubeMenuAnchor('));
  assert.ok(hook.includes('focusedControl(event.currentTarget)'));
  assert.ok(hook.includes('event.currentTarget.getBoundingClientRect()'));
  assert.ok(hook.includes('triggerRef'));
  assert.ok(hook.includes('trigger.focus({ preventScroll: true })'));
  assert.ok(hook.includes('if (options?.restoreFocus) restoreTrigger();'));
  assert.ok(hook.includes('restoreTrigger();'), 'running an item also returns focus');
  assert.ok(hook.includes('if (visible) return;'));
  assert.ok(hook.includes('setAnchor(null)'));
  assert.ok(hook.includes('const onKeyDown ='));
  assert.ok(hook.includes('const onMenuClick ='));
  assert.ok(hook.includes('return { onContextMenu, onKeyDown, onMenuClick, menu };'));

  assert.ok(view.includes('const visible = Boolean(shell.status)'));
  assert.ok(view.includes('shell.documentVisible'));
  assert.ok(view.includes('viewCubeVisible(view, navigationSettings(shell.status?.navigation))'));
  assert.ok(view.includes('const cubeMenu = useViewCubeContextMenu(visible);'));
  assert.ok(view.includes('onKeyDown={cubeMenu.onKeyDown}'));
  assert.ok(view.includes('onKeyDown={menu.onKeyDown}'));

  // Focused direction buttons highlight a face and leave the accessible name
  // on the real button; the canvas itself is hidden from assistive technology.
  assert.ok(view.includes('onFocus={() => setFocus(direction.id)}'));
  assert.ok(view.includes('onBlur={() => setFocus(current => (current === direction.id ? null : current))}'));
  const paintStart = view.indexOf('drawCube(ctx, basis, size, palette, {');
  const paintEnd = view.indexOf('});', paintStart);
  assert.ok(paintStart >= 0 && paintEnd > paintStart);
  assert.ok(view.slice(paintStart, paintEnd).includes('focus,'));
  assert.ok(view.includes('className="sr-only"'));
  assert.ok(view.includes('SPHERE_DIRECTIONS.map'));
});

test('long painted face labels are clipped inside the face polygon', async () => {
  const painter = await readModule('cad/viewcube-cube.ts');
  const start = painter.indexOf('const maxWidth = shortestEdge(face.polygon)');
  const end = painter.indexOf('ctx.fillText(label', start);
  assert.ok(start >= 0 && end > start, 'the label draw block exists');
  const labelDraw = painter.slice(start, end);
  assert.ok(labelDraw.includes('traceRoundedPolygon(ctx, face.polygon, cornerRadius)'));
  assert.ok(labelDraw.includes('ctx.clip()'));
  assert.ok(labelDraw.indexOf('ctx.clip()') < labelDraw.indexOf('ctx.font'), 'clipping is active before painting');
  assert.ok(painter.includes('const label = state.labels?.[face.id] ?? face.label;'));
  assert.ok(painter.includes('fitLabelFont(ctx, label, baseFont, maxWidth, fontFamily)'));

  // The fallback frame is still a real pointer/title target.
  const css = await readModule('components/viewcube.css');
  const unavailable = ruleFor(css, '.viewcube__unavailable');
  assert.ok(unavailable.includes('pointer-events: auto'));
  assert.ok(css.includes('.viewcube:focus-within .viewcube__unavailable {'));
  assert.ok(ruleFor(css, '.viewcube:focus-within .viewcube__unavailable').includes('outline: 2px solid var(--focus)'));
});

test('the stylesheet stays scoped, touch-sized and positioned inside the drawing corner', async () => {
  const css = await readModule('components/viewcube.css');
  const mobile = await readModule('mobile.css');
  const code = css.replace(/\/\*[\s\S]*?\*\//g, '');

  for (const selector of selectorsOf(css)) {
    if (selector.startsWith(':root')) continue;
    assert.match(selector, /^\.(viewcube|viewball-layer)/, `component-scoped selector: ${selector}`);
  }
  assert.equal(code.includes('[data-domain'), false, 'no domain-branched cube styling');
  assert.equal(css.includes('url('), false, 'no external asset');
  assert.equal(css.includes('content:'), false, 'no stylesheet copy');
  assert.equal(/position:\s*fixed/.test(css), false, 'the cube floats inside the workspace, never fixed');

  const layer = ruleFor(css, '.viewball-layer');
  for (const declaration of ['position: absolute', 'inset: 0', 'z-index: 6', 'overflow: visible', 'pointer-events: none']) {
    assert.ok(layer.includes(declaration), `.viewball-layer keeps ${declaration}`);
  }
  const cube = ruleFor(css, '.viewcube');
  for (const declaration of [
    'position: absolute', 'top: 14px', 'right: calc(var(--navrail-w) + 14px)',
    'width: var(--viewball-size)', '--viewball-size: 128px', 'pointer-events: none',
  ]) {
    assert.ok(cube.includes(declaration), `.viewcube keeps ${declaration}`);
  }
  const unavailable = ruleFor(css, '.viewcube--unavailable');
  assert.ok(unavailable.includes('top: 14px'));
  assert.ok(unavailable.includes('right: calc(var(--navrail-w) + 14px)'));

  const canvas = ruleFor(css, '.viewcube__canvas');
  for (const declaration of [
    'width: 100%', 'height: 100%', 'display: block', 'touch-action: none',
    'pointer-events: auto', 'clip-path: circle(47%)',
  ]) {
    assert.ok(canvas.includes(declaration), `.viewcube__canvas keeps ${declaration}`);
  }
  const home = ruleFor(css, '.viewcube__home');
  assert.ok(home.includes('pointer-events: auto'));
  assert.ok(px(home.match(/width:\s*([^;]+);/)[1]) >= 22, 'the desktop Home target is >=22px');
  assert.ok(px(home.match(/height:\s*([^;]+);/)[1]) >= 22, 'the desktop Home target is >=22px tall');
  assert.ok(css.includes('.viewcube__home:focus-visible'));
  assert.ok(css.includes('.viewcube:focus-within .viewcube__canvas { opacity: 1; }'));

  // Compact placement keeps the same top-right corner left of the dock card
  // (the card footprint is inset + frame + column = navrail + 18) and grows
  // Home to a finger-sized target below the smaller cube.
  const mobileCube = ruleFor(mobile, ':root[data-layout="mobile"] .viewcube');
  for (const declaration of [
    '--viewball-size: 96px', 'top: calc(8px + env(safe-area-inset-top))',
    'right: calc(var(--navrail-w) + 18px)', 'left: auto',
  ]) {
    assert.ok(mobileCube.includes(declaration), `mobile .viewcube keeps ${declaration}`);
  }
  const mobileUnavailable = ruleFor(mobile, ':root[data-layout="mobile"] .viewcube--unavailable');
  assert.ok(mobileUnavailable.includes('top: calc(8px + env(safe-area-inset-top))'));
  assert.ok(mobileUnavailable.includes('right: calc(var(--navrail-w) + 18px)'));
  const mobileHome = ruleFor(mobile, ':root[data-layout="mobile"] .viewcube__home');
  assert.ok(mobileHome.includes('position: static'));
  assert.ok(mobileHome.includes('width: 44px') && mobileHome.includes('height: 44px'));

  // The shared menu's compact rules let the same rows fit a narrow viewport.
  assert.ok(ruleFor(mobile, ':root[data-layout="mobile"] .context-menu').includes('max-width: calc(100vw - 16px)'));
  assert.ok(ruleFor(mobile, ':root[data-layout="mobile"] .context-menu__item').includes('min-height: 44px'));
});

test('ViewCube files add no CJK, product name, catalog key, direct I/O or status write', async () => {
  const view = await readModule('components/ViewCube.tsx');
  const hook = await readModule('components/ViewCubeContextMenu.tsx');
  const model = await readModule('cad/viewcube-menu.ts');
  const painter = await readModule('cad/viewcube-cube.ts');
  const css = await readModule('components/viewcube.css');

  assert.deepEqual(Object.keys(zh).filter(key => key.startsWith('viewcube.')).sort(), VIEWCUBE_KEYS);
  assert.deepEqual(Object.keys(en).filter(key => key.startsWith('viewcube.')).sort(), VIEWCUBE_KEYS);

  for (const [name, source] of [
    ['ViewCube.tsx', view],
    ['ViewCubeContextMenu.tsx', hook],
    ['viewcube-menu.ts', model],
    ['viewcube-cube.ts', painter],
  ]) {
    const code = stripComments(source);
    assert.doesNotMatch(source, CJK, `${name}: no hardcoded CJK`);
    assert.doesNotMatch(code, CJK, `${name}: no hardcoded CJK in code`);
    assert.doesNotMatch(code, PRODUCT, `${name}: no competitor product name`);
    assert.doesNotMatch(code, DIRECT_IO, `${name}: no direct host I/O`);
    assert.equal(code.includes('cad_status'), false, `${name}: no direct status access`);
  }
  assert.doesNotMatch(css, CJK, 'viewcube.css: no hardcoded CJK');
  assert.doesNotMatch(stripComments(css), PRODUCT, 'viewcube.css: no product name');

  // Only the existing read/action channels are used; no status setter or
  // direct invoke is added.
  const shellCalls = source => [...stripComments(source).matchAll(/\bshell\.([A-Za-z0-9_]+)/g)].map(match => match[1]);
  assert.deepEqual([...new Set(shellCalls(view))].sort(), [
    'documentVisible', 'reportError', 'runOrbit', 'runStandardView', 'status',
  ]);
  assert.deepEqual([...new Set(shellCalls(hook))].sort(), [
    'canCommand', 'runCommand', 'runStandardView',
  ]);
  const storeCalls = [...stripComments(view).matchAll(/volatileStatusStore\.([A-Za-z0-9_]+)/g)].map(match => match[1]);
  assert.deepEqual([...new Set(storeCalls)].sort(), ['getView', 'subscribe']);
  assert.equal(/\bshell\.status\s*=/.test(stripComments(view)), false);
  assert.equal(/\bsetStatus\s*\(/.test(stripComments(view)), false);
  assert.equal(/\bsetStatus\s*\(/.test(stripComments(hook)), false);
});
