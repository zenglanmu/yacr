// UCS icon overlay hardening audit.
//
// Source and pure-model assertions only: no DOM mount and no compile/test
// command is run by this suite. The overlay is display-only: it renders only
// when a real status, a visible document and the host's own `UCSICON` flag
// (`cad_status.ucs.iconVisible`) all agree, projects the host UCS axes through
// the live camera, and never takes pointer or keyboard input. Toggling stays on
// the existing `UCSICON ON|OFF` command path (the UCS Manager Settings switch
// and the view-set menus); this component neither dispatches a command nor
// writes status.
//
// Covered:
//   * visibility gates (missing status, no visible document, missing UCS block,
//     `iconVisible` false) and the live-view subscription/fallback;
//   * the non-interactive contract (pointer-transparent, no click/key/focus
//     target, no disabled control to manage) and unchanged `UCSICON` command
//     semantics;
//   * accessible decoration (aria-hidden, presentation SVG, focusable=false,
//     full-name title), no CJK/product names/new catalog keys, no extra I/O or
//     status writes;
//   * pure projection fallbacks for missing/degenerate UCS/view inputs and
//     label bounds;
//   * scoped CSS, stacking below palettes, safe-area placement, the
//     narrow-window width bound and >=22px painted size.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCss, readMobileCss, readModule } from './helpers.ts';
import {
  UCS_ICON_AXIS_LENGTH,
  UCS_ICON_CENTER,
  UCS_ICON_EDGE_ON_EPSILON,
  UCS_ICON_LABEL_RADIUS,
  UCS_ICON_SIZE,
  ucsIconGeometry,
} from '../src/cad/ucs-icon.ts';
import { ucsIconCommand, ucsIconVisible } from '../src/cad/ucs-manager.ts';

const CJK = /[\u3400-\u4dbf\u4e00-\u9fff\u3000-\u303f\uff00-\uffef]/;
const PRODUCT = /\b(?:AutoCAD|Revit|YACR|SolidWorks|ArchiCAD|Fusion 360|BricsCAD|ZWCAD|GstarCAD|2024)\b/i;
const DEV_NOTE = /\b(?:TODO|FIXME|XXX|HACK)\b/;
const EXTRA_IO = /\b(?:fetch|XMLHttpRequest|localStorage|sessionStorage|indexedDB|WebSocket)\b|@tauri-apps|node:fs|\breadFile\b|\bwriteFile\b/;
const DIRECT_INVOKE = /\binvoke\s*\(/;
const STATUS_WRITE = /shell\.status(?:\.[A-Za-z0-9_]+)?\s*(?:=(?!=)|\+\+|--)/;
const ALLOWED_UCSCSS = /^(?:\.ucs-icon(?:__[A-Za-z0-9-]+)?|:root\[data-(?:theme|domain|layout)="[^"]+"\]\s+\.ucs-icon(?:__[A-Za-z0-9-]+)?)$/;

const WORLD_UCS = {
  name: 'World',
  origin: [0, 0, 0],
  xAxis: [1, 0, 0],
  yAxis: [0, 1, 0],
  zAxis: [0, 0, 1],
  iconVisible: true,
};

const topView = {
  mode: '2d',
  projection: 'orthographic',
  eye: [0, 0, 10],
  target: [0, 0, 0],
  up: [0, 1, 0],
};

const approx = (actual, expected, epsilon = 1e-6, message = '') => {
  assert.ok(
    Number.isFinite(actual) && Math.abs(actual - expected) <= epsilon,
    `${message}: expected ${expected}, got ${actual}`,
  );
};

const assertFiniteGeometry = geometry => {
  assert.equal(Number.isFinite(geometry.center[0]), true);
  assert.equal(Number.isFinite(geometry.center[1]), true);
  for (const axis of geometry.axes) {
    assert.equal(Number.isFinite(axis.direction[0]), true, `${axis.id} dx`);
    assert.equal(Number.isFinite(axis.direction[1]), true, `${axis.id} dy`);
    assert.equal(Number.isFinite(axis.projected[0]), true, `${axis.id} px`);
    assert.equal(Number.isFinite(axis.projected[1]), true, `${axis.id} py`);
    assert.equal(Number.isFinite(axis.length), true, `${axis.id} length`);
  }
  for (const label of geometry.labels) {
    assert.equal(Number.isFinite(label.x), true, `${label.id} label x`);
    assert.equal(Number.isFinite(label.y), true, `${label.id} label y`);
  }
};

function stripComments(source) {
  return source
    .replace(/\/\*[\s\S]*?\*\//g, '')
    .replace(/(^|[^:])\/\/[^\n]*/g, '$1');
}

function stripCssComments(css) {
  return css.replace(/\/\*[\s\S]*?\*\//g, '');
}

function rulesOf(css) {
  const code = stripCssComments(css);
  const out = [];
  const pattern = /([^{}]+)\{([^{}]*)\}/g;
  let match;
  while ((match = pattern.exec(code)) !== null) {
    const selectors = match[1]
      .split(',')
      .map(part => part.replace(/\s+/g, ' ').trim())
      .filter(part => part !== '' && !part.startsWith('@'));
    if (selectors.length > 0) out.push({ selectors, body: match[2] });
  }
  return out;
}

function declarationsFor(css, selector) {
  const code = stripCssComments(css);
  const out = {};
  const pattern = /([^{}]+)\{([^{}]*)\}/g;
  let match;
  while ((match = pattern.exec(code)) !== null) {
    const selectors = match[1].split(',').map(part => part.replace(/\s+/g, ' ').trim());
    if (!selectors.includes(selector)) continue;
    for (const part of match[2].split(';')) {
      const colon = part.indexOf(':');
      if (colon < 0) continue;
      const name = part.slice(0, colon).trim();
      if (name === '') continue;
      out[name] = part.slice(colon + 1).trim();
    }
  }
  return out;
}

function px(value) {
  const match = /^(-?[\d.]+)px$/.exec(String(value ?? '').trim());
  return match === null ? Number.NaN : Number(match[1]);
}

test('missing, malformed or degenerate UCS/view inputs fall back to finite geometry', () => {
  const cases = [
    [undefined, undefined],
    [null, null],
    [undefined, topView],
    [WORLD_UCS, null],
    [{}, undefined],
    [WORLD_UCS, {}],
    [WORLD_UCS, { ...topView, eye: [0, 0, 0] }],
    [WORLD_UCS, { ...topView, eye: [Number.NaN, 0, 1] }],
    [WORLD_UCS, { ...topView, up: [0, 0, 1] }],
    [WORLD_UCS, { ...topView, target: [0, 0, Number.POSITIVE_INFINITY] }],
  ];
  for (const [ucs, view] of cases) {
    const geometry = ucsIconGeometry(ucs, view);
    assertFiniteGeometry(geometry);
    for (const label of geometry.labels) {
      assert.ok(label.x >= 0 && label.x <= UCS_ICON_SIZE, `${label.id} label x inside the viewBox`);
      assert.ok(label.y >= 0 && label.y <= UCS_ICON_SIZE, `${label.id} label y inside the viewBox`);
    }
  }
  // A view-less call with a UCS source still uses the XY fallback basis.
  const axesOnly = ucsIconGeometry(WORLD_UCS);
  assert.equal(axesOnly.fallback, true);
  approx(axesOnly.axes[0].direction[0], 1, 1e-9, 'axes-only X dx');
  // The projection never mutates its inputs.
  const ucsInput = { ...WORLD_UCS, xAxis: [1, 0, 0] };
  const viewInput = { ...topView };
  const before = JSON.stringify([ucsInput, viewInput]);
  ucsIconGeometry(ucsInput, viewInput);
  assert.equal(JSON.stringify([ucsInput, viewInput]), before);
});

test('the fixed viewBox geometry keeps the three axis labels inside the icon', () => {
  assert.equal(UCS_ICON_SIZE, 72);
  assert.deepEqual([...UCS_ICON_CENTER], [36, 36]);
  assert.ok(UCS_ICON_AXIS_LENGTH > 0 && UCS_ICON_AXIS_LENGTH < UCS_ICON_SIZE / 2);
  assert.ok(UCS_ICON_LABEL_RADIUS > UCS_ICON_AXIS_LENGTH);
  assert.ok(UCS_ICON_LABEL_RADIUS <= UCS_ICON_CENTER[0]);
  assert.ok(UCS_ICON_LABEL_RADIUS <= UCS_ICON_CENTER[1]);
  assert.ok(UCS_ICON_EDGE_ON_EPSILON > 0 && UCS_ICON_EDGE_ON_EPSILON < 0.1);

  const geometry = ucsIconGeometry(WORLD_UCS, topView);
  assert.deepEqual(geometry.labels.map(label => label.text), ['X', 'Y', 'Z']);
  for (const label of geometry.labels) {
    assert.ok(label.x > 0 && label.x < UCS_ICON_SIZE, `${label.id} x`);
    assert.ok(label.y > 0 && label.y < UCS_ICON_SIZE, `${label.id} y`);
  }
  // The view-parallel Z axis is the edge-on marker (a square, not an arrow).
  assert.equal(geometry.axes[2].edgeOn, true);
  assert.equal(geometry.axes[2].direction[0], 0);
  assert.equal(geometry.axes[2].direction[1], 0);
});

test('the overlay hides for missing status, no visible document, missing UCS block or OFF flag', async () => {
  const source = await readModule('components/UcsIcon.tsx');
  const code = stripComments(source);
  const flat = code.replace(/\s+/g, ' ');

  assert.ok(flat.includes('const ucs = shell.status?.ucs as CadUcs | undefined;'));
  assert.ok(flat.includes('if (!shell.status || !shell.documentVisible) return null;'));
  assert.ok(flat.includes('if (ucs?.iconVisible !== true) return null;'));
  assert.ok(flat.includes('const view = liveView ?? (shell.status.view as CadViewOrientation | null | undefined) ?? null;'));
  assert.ok(flat.includes('const geometry = ucsIconGeometry(ucs, view);'));

  const docGate = code.indexOf('if (!shell.status || !shell.documentVisible) return null;');
  const flagGate = code.indexOf('if (ucs?.iconVisible !== true) return null;');
  const geometryAt = code.indexOf('ucsIconGeometry(ucs, view)');
  const renderAt = code.indexOf('return (');
  assert.ok(docGate >= 0, 'the status/document gate exists');
  assert.ok(flagGate > docGate, 'the host flag gate follows the status/document gate');
  assert.ok(geometryAt > flagGate, 'geometry is only built after both gates pass');
  assert.ok(renderAt > geometryAt, 'nothing renders before geometry is ready');

  assert.equal((code.match(/iconVisible/g) ?? []).length, 1,
    'the host flag is the only visibility source');
  assert.equal(code.includes('documentLabel'), false,
    'document visibility comes from documentVisible, not a local label guess');
  assert.equal(code.includes('useState'), false, 'visibility is not mirrored in local state');
  assert.equal(code.includes('viewer'), false, 'the Workspace owns the read-only viewer gate');

  // The camera basis arrives on the volatile per-frame lane, with the status
  // view as fallback; only this leaf re-renders on an orbit.
  assert.ok(flat.includes('useSyncExternalStore( volatileStatusStore.subscribe'));
  assert.equal((flat.match(/volatileStatusStore\.getView/g) ?? []).length, 2);
  assert.ok(flat.includes('const view = liveView'));
});

test('the icon is display-only and never steals input; UCSICON command semantics stay unchanged', async () => {
  const source = await readModule('components/UcsIcon.tsx');
  const code = stripComments(source);

  for (const token of [
    'onClick', 'onPointerDown', 'onPointerUp', 'onKeyDown', 'onKeyUp', 'tabIndex',
    'role="button"', '<button', '<a ', '<input', '<select', '<textarea',
    'contentEditable', 'autoFocus', 'disabled', 'aria-disabled', 'useState', 'useEffect',
  ]) {
    assert.equal(code.includes(token), false, `UcsIcon must not contain ${token}`);
  }
  for (const call of [
    'submitCommand', 'runCommand', 'runAction', 'sendCadCommand', 'stepToolParameter',
    'invoke(', 'UCSICON', 'ucsIconCommand', 'cad_command', 'cad_set_',
  ]) {
    assert.equal(code.includes(call), false, `UcsIcon must not dispatch ${call}`);
  }
  assert.equal(/\bt\s*\(/.test(code), false, 'the icon has no catalog lookup');
  assert.equal(code.includes('useI18n'), false);

  // The real toggle stays the existing `UCSICON ON|OFF` command path; the
  // overlay merely reads that host flag.
  assert.equal(ucsIconCommand(true), 'UCSICON ON');
  assert.equal(ucsIconCommand(false), 'UCSICON OFF');
  assert.equal(ucsIconVisible({ ucs: WORLD_UCS }), true);
  assert.equal(ucsIconVisible({ ucs: { ...WORLD_UCS, iconVisible: false } }), false);
  assert.equal(ucsIconVisible({ ucs: { ...WORLD_UCS, iconVisible: 'yes' } }), null);
  assert.equal(ucsIconVisible({}), null);
  assert.equal(ucsIconVisible({ ucs: null }), null);
  assert.equal(ucsIconVisible(null), null);
});

test('the overlay is aria-hidden decoration with a presentation SVG and a full-name title', async () => {
  const source = await readModule('components/UcsIcon.tsx');

  assert.ok(source.includes('className="ucs-icon"'));
  assert.ok(source.includes('data-ucs-name={ucs.name}'));
  assert.ok(source.includes('viewBox={`0 0 ${UCS_ICON_SIZE} ${UCS_ICON_SIZE}`}'));
  assert.ok(source.includes('className="ucs-icon__svg"'));
  assert.ok(source.includes('role="presentation"'));
  assert.equal((source.match(/aria-hidden="true"/g) ?? []).length, 2,
    'the root and the SVG are both hidden from assistive technology');
  assert.equal((source.match(/role=/g) ?? []).length, 1,
    'the SVG is presentation only; no interactive role is invented');
  assert.equal((source.match(/focusable="false"/g) ?? []).length, 1);
  assert.ok(source.includes('<span className="ucs-icon__name" title={ucs.name}>{ucs.name}</span>'));
  assert.equal((source.match(/title=/g) ?? []).length, 1,
    'the full UCS name is the only hover title');
  assert.equal((source.match(/aria-label|aria-describedby/g) ?? []).length, 0);
  assert.equal((source.match(/tabIndex/g) ?? []).length, 0);
  assert.equal((source.match(/\.focus\(/g) ?? []).length, 0);
});

test('the overlay and model add no CJK, product copy, catalog key, extra I/O or status write', async () => {
  const component = await readModule('components/UcsIcon.tsx');
  const model = await readModule('cad/ucs-icon.ts');
  const componentCode = stripComments(component);
  const modelCode = stripComments(model);

  for (const [name, source, code] of [
    ['UcsIcon.tsx', component, componentCode],
    ['ucs-icon.ts', model, modelCode],
  ]) {
    assert.equal(CJK.test(source), false, `${name}: no hardcoded CJK`);
    assert.equal(CJK.test(code), false, `${name}: no hardcoded CJK in code`);
    assert.equal(PRODUCT.test(code), false, `${name}: no product name`);
    assert.equal(DEV_NOTE.test(code), false, `${name}: no development note`);
    assert.equal(EXTRA_IO.test(code), false, `${name}: no extra I/O`);
    assert.equal(DIRECT_INVOKE.test(code), false, `${name}: no direct invoke`);
    assert.equal(STATUS_WRITE.test(code), false, `${name}: never writes shell.status`);
    assert.equal(code.includes('sendCadCommand'), false, `${name}: no raw command send`);
    assert.equal(code.includes('stepToolParameter'), false, `${name}: no tool-parameter write`);
    assert.equal(code.includes('cad_command'), false, `${name}: no direct command IPC`);
    assert.equal(code.includes('cad_set_'), false, `${name}: no direct host setter`);
    assert.equal(code.includes('setStatus'), false, `${name}: no status setter`);
  }

  // The component reads only real shell fields and the volatile view lane.
  const shellFields = [...new Set(
    [...componentCode.matchAll(/\bshell\.([A-Za-z0-9_]+)/g)].map(match => match[1]),
  )].sort();
  assert.deepEqual(shellFields, ['documentVisible', 'status']);
  const storeCalls = [...new Set(
    [...componentCode.matchAll(/volatileStatusStore\.([A-Za-z0-9_]+)/g)].map(match => match[1]),
  )].sort();
  assert.deepEqual(storeCalls, ['getView', 'subscribe']);

  // No new catalog key: neither file references an i18n key literal.
  for (const [name, code] of [['UcsIcon.tsx', componentCode], ['ucs-icon.ts', modelCode]]) {
    const literalKeys = [...new Set(
      [...code.matchAll(/'([a-z][a-z0-9_]*\.[A-Za-z0-9_.]+)'/g)].map(match => match[1]),
    )].sort();
    assert.deepEqual(literalKeys, [], `${name}: introduces no catalog key`);
  }

  // The model stays pure data: no React and no DOM.
  assert.equal(/from ['"]react/.test(modelCode), false);
  assert.equal(/\b(?:window|document)\./.test(modelCode), false);
});

test('the stylesheet stays scoped, pointer-transparent, narrow-window safe and >=22px', async () => {
  const style = await readCss();
  const mobile = await readMobileCss();

  const ucsRules = rulesOf(style).filter(rule => rule.selectors.some(selector => selector.includes('ucs-icon')));
  assert.ok(ucsRules.length >= 8, 'the global UCS icon rules exist');
  for (const rule of ucsRules) {
    assert.equal(CJK.test(rule.body), false, 'UCS icon CSS has no CJK copy');
    assert.equal(PRODUCT.test(rule.body), false, 'UCS icon CSS names no product');
    assert.equal(DEV_NOTE.test(rule.body), false, 'UCS icon CSS has no development note');
    assert.equal(rule.body.includes('url('), false, 'UCS icon CSS loads no external asset');
    for (const selector of rule.selectors.filter(part => part.includes('ucs-icon'))) {
      assert.match(selector, ALLOWED_UCSCSS, `scoped selector ${selector}`);
    }
  }

  const mobileRules = rulesOf(mobile).filter(rule => rule.selectors.some(selector => selector.includes('ucs-icon')));
  assert.ok(mobileRules.length >= 2, 'the compact UCS icon rules exist');
  for (const rule of mobileRules) {
    for (const selector of rule.selectors.filter(part => part.includes('ucs-icon'))) {
      assert.match(selector, /^:root\[data-layout="mobile"\]\s+\.ucs-icon(?:__[A-Za-z0-9-]+)?$/,
        `compact selector ${selector}`);
    }
  }

  // Bottom-left corner of the drawing area, inside the stacking order, and
  // never a hit target.
  const icon = declarationsFor(style, '.ucs-icon');
  assert.equal(icon.position, 'absolute');
  assert.equal(icon.left, '12px');
  assert.equal(icon.bottom, '12px');
  assert.equal(icon['z-index'], '4');
  assert.equal(icon.display, 'flex');
  assert.equal(icon['flex-direction'], 'column');
  assert.equal(icon['align-items'], 'center');
  assert.equal(icon.gap, '2px');
  assert.equal(icon['--ucs-icon-size'], '72px');
  assert.equal(icon.width, 'var(--ucs-icon-size)');
  assert.equal(icon['max-width'], 'calc(100% - 24px)');
  assert.equal(icon.color, 'var(--text)');
  assert.equal(icon['pointer-events'], 'none');
  assert.equal(icon['user-select'], 'none');
  assert.equal(icon['-webkit-user-select'], 'none');
  assert.equal(icon.cursor, undefined, 'no pointer cursor on the display-only overlay');
  assert.equal(
    ucsRules.some(rule => rule.selectors.some(selector => /:(?:hover|active|focus|focus-visible)\b/.test(selector))),
    false,
    'the overlay has no interactive state styling',
  );

  const paletteLayer = declarationsFor(style, '.palette-layer');
  assert.equal(paletteLayer['z-index'], '10');
  assert.ok(Number(icon['z-index']) < Number(paletteLayer['z-index']),
    'floating palettes still paint above the icon');

  const svg = declarationsFor(style, '.ucs-icon__svg');
  assert.equal(svg.display, 'block');
  assert.equal(svg.width, '100%');
  assert.equal(svg.height, 'auto');
  assert.equal(svg['aspect-ratio'], '1');
  assert.equal(svg.overflow, 'visible');
  assert.equal(svg['pointer-events'], 'none');

  const name = declarationsFor(style, '.ucs-icon__name');
  assert.equal(name['max-width'], '100%');
  assert.equal(name.overflow, 'hidden');
  assert.equal(name['text-overflow'], 'ellipsis');
  assert.equal(name['white-space'], 'nowrap');
  assert.equal(name['pointer-events'], 'none');

  const label = declarationsFor(style, '.ucs-icon__label');
  assert.equal(label.fill, 'currentColor');
  assert.equal(label.stroke, 'none');
  assert.equal(label['pointer-events'], 'none');

  for (const axis of ['x', 'y', 'z']) {
    assert.equal(
      declarationsFor(style, `.ucs-icon__axis--${axis}`).color,
      `var(--ucs-axis-${axis})`,
      `${axis} axis color`,
    );
    assert.equal(
      declarationsFor(style, `.ucs-icon__label--${axis}`).color,
      `var(--ucs-axis-${axis})`,
      `${axis} label color`,
    );
  }
  const light = declarationsFor(style, ':root[data-theme="light"] .ucs-icon');
  assert.equal(light['--ucs-axis-x'], '#c62828');
  assert.equal(light['--ucs-axis-y'], '#1b7f3a');
  assert.equal(light['--ucs-axis-z'], '#1163c7');
  assert.notEqual(light['--ucs-axis-x'], icon['--ucs-axis-x'], 'light and dark hues differ');

  // The BIM View Control Bar owns the lower-left corner on desktop; the icon
  // lifts above it instead of painting on top of the bar.
  const bim = declarationsFor(style, ':root[data-domain="bim"] .ucs-icon');
  assert.equal(bim.bottom, '50px');

  // Compact placement keeps clear of the safe-area insets; the overlay is not
  // an interactive control, and its painted box is still >=22px.
  const mobileIcon = declarationsFor(mobile, ':root[data-layout="mobile"] .ucs-icon');
  assert.equal(mobileIcon['--ucs-icon-size'], '56px');
  assert.equal(mobileIcon.left, 'max(8px, env(safe-area-inset-left))');
  assert.equal(mobileIcon.bottom, 'max(8px, env(safe-area-inset-bottom))');
  assert.equal(mobileIcon['pointer-events'], undefined, 'compact layout inherits pointer transparency');
  const mobileName = declarationsFor(mobile, ':root[data-layout="mobile"] .ucs-icon__name');
  assert.equal(mobileName['font-size'], '8.5px');
  assert.equal(mobileName['pointer-events'], undefined, 'compact name stays pointer-transparent');

  const desktopSize = px(icon['--ucs-icon-size']);
  const compactSize = px(mobileIcon['--ucs-icon-size']);
  assert.ok(desktopSize >= 22, `desktop painted size ${desktopSize}px, expected >=22px`);
  assert.ok(compactSize >= 22, `compact painted size ${compactSize}px, expected >=22px`);
  assert.equal(desktopSize, UCS_ICON_SIZE);
  assert.ok(compactSize < desktopSize);
});

test('Workspace mounts the icon inside the CAD partition, under palettes, and out of the viewer', async () => {
  const workspace = await readModule('components/Workspace.tsx');

  assert.ok(workspace.includes("import { UcsIcon } from './UcsIcon.tsx';"));
  assert.equal((workspace.match(/<UcsIcon \/>/g) ?? []).length, 1);
  const canvasAt = workspace.indexOf('<div className="workspace__canvas">');
  const workplaneAt = workspace.indexOf('<WorkPlaneOverlay />');
  const iconAt = workspace.indexOf('{viewer ? null : <UcsIcon />}');
  const paletteAt = workspace.indexOf('<div className="palette-layer">');
  assert.ok(canvasAt >= 0, 'the CAD partition exists');
  assert.ok(workplaneAt > canvasAt, 'the work-plane overlay mounts in the partition');
  assert.ok(iconAt > workplaneAt, 'the icon paints above the work-plane overlay');
  assert.ok(paletteAt > iconAt, 'the floating palette layer comes after the icon');
  assert.ok(workspace.includes('{viewer ? null : <UcsIcon />}'),
    'the read-only viewer never mounts the icon');
});
