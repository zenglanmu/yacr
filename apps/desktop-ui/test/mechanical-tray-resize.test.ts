// Mechanical manager right-edge resize + design-tree root basename.
//
// Two chrome-local round-3 changes are pinned here:
//
//   * the design-tree root row shows the document basename (same real label the
//     breadcrumb uses) while keeping the full document label in `title`;
//   * the mechanical left manager has a real vertical separator that changes
//     only its own DOM flex width (pointer capture + Arrow/Home/End keys),
//     clamped by a pure module and persisted through the separate versioned
//     `manager-width-store` entry (the tray itself never touches storage, a
//     command or IPC).
//
// The pure width arithmetic is imported and executed; the component,
// stylesheet and catalogs are checked as shipped source text. No DOM, browser
// or host is involved.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import {
  TRAY_WIDTH_DEFAULT,
  TRAY_WIDTH_MAX,
  TRAY_WIDTH_MIN,
  TRAY_WIDTH_STEP,
  clampTrayWidth,
  resizeTrayWidth,
  stepTrayWidth,
} from '../src/domains/mechanical/tray-resize.ts';
import {
  MANAGER_WIDTH_STORAGE_KEY,
  MANAGER_WIDTH_STORAGE_VERSION,
  managerWidthSnapshot,
  reloadManagerWidthForTests,
  setManagerWidthStorageForTests,
} from '../src/domains/mechanical/manager-width-store.ts';
import { documentBasename } from '../src/domains/mechanical/selection-breadcrumb.ts';

const TRAY = 'domains/ui/DomainTray.tsx';
const TREE = 'domains/mechanical/MechanicalTree.tsx';
const RESIZE = 'domains/mechanical/tray-resize.ts';
const CSS = 'domains/mechanical/mechanical-manager.css';
const SCOPE = ':root[data-domain="mechanical"]';

function physicalLines(text) {
  return text.endsWith('\n') ? text.slice(0, -1).split('\n').length : text.split('\n').length;
}

function placeholders(text) {
  return [...text.matchAll(/\{([A-Za-z_][A-Za-z0-9_]*)\}/g)].map(match => match[1]).sort();
}

function stripComments(text) {
  return text.replace(/\/\*[\s\S]*?\*\//g, '');
}

function scopedRules(css) {
  const clean = stripComments(css);
  const rules = [];
  for (const chunk of clean.split('}')) {
    const open = chunk.indexOf('{');
    if (open === -1) continue;
    const selector = chunk.slice(0, open).trim();
    if (selector === '') continue;
    rules.push({ selector, body: chunk.slice(open + 1) });
  }
  return rules;
}

function blockFor(css, selector) {
  const found = scopedRules(css).find(rule => rule.selector === selector);
  assert.ok(found, `missing rule: ${selector}`);
  return found.body;
}

function between(source, startNeedle, endNeedle) {
  const start = source.indexOf(startNeedle);
  const end = source.indexOf(endNeedle, start + startNeedle.length);
  assert.ok(start >= 0 && end > start, `missing slice ${startNeedle} .. ${endNeedle}`);
  return source.slice(start, end);
}

test('the width constants keep the shipped 286px manager inside a bounded range', () => {
  assert.equal(TRAY_WIDTH_DEFAULT, 286);
  assert.equal(TRAY_WIDTH_MIN, 220);
  assert.equal(TRAY_WIDTH_MAX, 520);
  assert.equal(TRAY_WIDTH_STEP, 16);
  assert.ok(TRAY_WIDTH_MIN < TRAY_WIDTH_DEFAULT && TRAY_WIDTH_DEFAULT < TRAY_WIDTH_MAX);
});

test('clampTrayWidth is strict at both ends and falls back for non-finite input', () => {
  assert.equal(clampTrayWidth(286), 286);
  assert.equal(clampTrayWidth(TRAY_WIDTH_MIN), 220);
  assert.equal(clampTrayWidth(TRAY_WIDTH_MAX), 520);
  assert.equal(clampTrayWidth(221), 221);
  assert.equal(clampTrayWidth(519), 519);
  assert.equal(clampTrayWidth(0), 220);
  assert.equal(clampTrayWidth(-500), 220);
  assert.equal(clampTrayWidth(9999), 520);
  assert.equal(clampTrayWidth(Number.NaN), 286);
  assert.equal(clampTrayWidth(Number.POSITIVE_INFINITY), 286);
  assert.equal(clampTrayWidth(Number.NEGATIVE_INFINITY), 286);
  // Whole pixels keep the inline width and aria-valuenow stable.
  assert.equal(clampTrayWidth(286.4), 286);
  assert.equal(clampTrayWidth(286.6), 287);
});

test('resizeTrayWidth applies the pointer delta from the captured start width', () => {
  assert.equal(resizeTrayWidth(286, 500, 500), 286);
  assert.equal(resizeTrayWidth(286, 500, 560), 346);
  assert.equal(resizeTrayWidth(286, 500, 440), 226);
  assert.equal(resizeTrayWidth(286, 500, 900), 520);
  assert.equal(resizeTrayWidth(286, 500, 0), 220);
  // A start width outside the range is clamped before the delta is applied.
  assert.equal(resizeTrayWidth(1000, 0, 0), 520);
  assert.equal(resizeTrayWidth(1000, 0, 100), 520);
  // Non-finite coordinates keep the width the drag started from.
  assert.equal(resizeTrayWidth(286, 500, Number.NaN), 286);
  assert.equal(resizeTrayWidth(286, Number.NaN, 500), 286);
  assert.equal(resizeTrayWidth(286, 500, Number.POSITIVE_INFINITY), 286);
  // A non-finite start width falls back to the default before the delta applies.
  assert.equal(resizeTrayWidth(Number.NaN, 500, 600), 386);
  assert.equal(resizeTrayWidth(Number.POSITIVE_INFINITY, 500, 600), 386);
  assert.equal(resizeTrayWidth(Number.NaN, Number.NaN, 600), 286);
});

test('stepTrayWidth moves by the delta and never leaves the range', () => {
  assert.equal(stepTrayWidth(286, 16), 302);
  assert.equal(stepTrayWidth(286, -16), 270);
  assert.equal(stepTrayWidth(220, -16), 220);
  assert.equal(stepTrayWidth(520, 16), 520);
  assert.equal(stepTrayWidth(214, 16), 236);
  assert.equal(stepTrayWidth(1000, -16), 504);
  // Non-finite delta keeps the current width; non-finite width uses the default.
  assert.equal(stepTrayWidth(286, Number.NaN), 286);
  assert.equal(stepTrayWidth(286, Number.POSITIVE_INFINITY), 286);
  assert.equal(stepTrayWidth(Number.NaN, 16), 302);
});

test('the resize helpers never mutate their inputs or the exported limits', () => {
  const limits = [TRAY_WIDTH_DEFAULT, TRAY_WIDTH_MIN, TRAY_WIDTH_MAX, TRAY_WIDTH_STEP];
  const input = { startWidth: 286, startX: 400, currentX: 450 };
  const snapshot = { ...input };

  assert.equal(resizeTrayWidth(input.startWidth, input.startX, input.currentX), 336);
  assert.equal(clampTrayWidth(TRAY_WIDTH_MAX + 1000), 520);
  assert.equal(stepTrayWidth(TRAY_WIDTH_DEFAULT, -TRAY_WIDTH_STEP), 270);
  assert.deepEqual(input, snapshot, 'the caller values are untouched');
  assert.deepEqual(
    [TRAY_WIDTH_DEFAULT, TRAY_WIDTH_MIN, TRAY_WIDTH_MAX, TRAY_WIDTH_STEP],
    limits,
    'the exported limits are untouched',
  );
});

test('the pure resize module has no DOM, storage, IPC, command or global state', async () => {
  const source = await readModule(RESIZE);
  const clean = stripComments(source).replace(/\/\/[^\n]*/g, '');
  assert.doesNotMatch(clean, /\b(invoke|fetch|navigator|globalThis)\b/);
  assert.doesNotMatch(clean, /\b(window|document|localStorage|sessionStorage|indexedDB)\s*[.[]/);
  assert.doesNotMatch(clean, /'cad_[a-z_]+'|@tauri-apps/);
  assert.ok(!clean.includes('XMLHttpRequest'));
});

test('DomainTray renders a real mechanical-only separator wired to pointer capture and keys', async () => {
  const source = await readModule(TRAY);

  assert.match(
    source,
    /import\s*\{\s*managerWidthSnapshot,\s*setManagerWidth,\s*subscribeManagerWidth,\s*\}\s*from '\.\.\/mechanical\/manager-width-store\.ts';/,
    'the tray reads and writes the persisted manager width through the shared store',
  );
  assert.match(
    source,
    /const trayWidth = useSyncExternalStore\(\s*subscribeManagerWidth,\s*\(\) => managerWidthSnapshot\(\)\.width,\s*\(\) => managerWidthSnapshot\(\)\.width,\s*\);/,
    'the tray width is a hydrated store snapshot, not mount-local state',
  );
  assert.equal(source.includes('setTrayWidth'), false, 'no local width setter remains');
  assert.equal(
    /const \[trayWidth, setTrayWidth\] = useState/.test(source),
    false,
    'the width is no longer mount-local',
  );
  const branch = between(source, "if (domain === 'mechanical' && side === 'left') {", "if (domain === 'concept') {");
  assert.ok(branch.includes('role="separator"'), 'the separator is a real ARIA separator');
  assert.ok(branch.includes('aria-orientation="vertical"'));
  assert.ok(branch.includes("aria-label={t('mechanical.tray.resize')}"));
  assert.ok(branch.includes('aria-valuemin={TRAY_WIDTH_MIN}'));
  assert.ok(branch.includes('aria-valuemax={TRAY_WIDTH_MAX}'));
  assert.ok(branch.includes('aria-valuenow={trayWidth}'));
  assert.ok(branch.includes('tabIndex={0}'));
  assert.ok(branch.includes('className="sw-tray__splitter"'));
  assert.ok(branch.includes('onPointerDown={startTrayResize}'));
  assert.ok(branch.includes('onPointerMove={moveTrayResize}'));
  assert.ok(branch.includes('onPointerUp={endTrayResize}'));
  assert.ok(branch.includes('onPointerCancel={endTrayResize}'));
  assert.ok(branch.includes('onLostPointerCapture={() => { resizeDrag.current = null; }}'));
  assert.ok(branch.includes('onKeyDown={keyTrayResize}'));
  // The aside itself is the flex column whose real width changes.
  assert.ok(
    branch.includes('style={{ width: trayWidth, flexBasis: trayWidth, flexGrow: 0, flexShrink: 0 }}'),
    'the aside carries the width/flex-basis inline style',
  );
  // Only the mechanical branch renders the separator.
  assert.equal(source.split('sw-tray__splitter').length - 1, 1);
  assert.ok(source.indexOf("if (domain === 'mechanical' && side === 'left') {") < source.indexOf('sw-tray__splitter'));
  assert.ok(source.indexOf('sw-tray__splitter') < source.indexOf("if (domain === 'concept') {"));

  // Pointer: capture on down, resize on move, release on up/cancel.
  const down = between(source, 'const startTrayResize', 'const moveTrayResize');
  assert.ok(down.includes('event.button !== 0'));
  assert.ok(down.includes('event.currentTarget.focus({ preventScroll: true })'));
  assert.ok(down.includes('event.currentTarget.setPointerCapture(event.pointerId)'));
  assert.ok(down.includes('startX: event.clientX'));
  assert.ok(down.includes('startWidth: trayWidth'));
  const move = between(source, 'const moveTrayResize', 'const keyTrayResize');
  assert.ok(move.includes('resizeTrayWidth(drag.startWidth, drag.startX, event.clientX)'));
  assert.ok(
    move.includes('setManagerWidth(resizeTrayWidth(drag.startWidth, drag.startX, event.clientX))'),
    'pointer moves persist the clamped width through the store',
  );
  assert.ok(move.includes('drag.pointerId !== event.pointerId'));
  const end = between(source, 'const endTrayResize', 'const startTrayResize');
  assert.ok(end.includes('hasPointerCapture(event.pointerId)'));
  assert.ok(end.includes('releasePointerCapture(event.pointerId)'));

  // Keyboard: 16px arrows, Home/End bounds, and preventDefault only in handled branches.
  const key = between(source, 'const keyTrayResize', 'if (hidden || !layout.tray');
  assert.ok(key.includes("'ArrowLeft'"));
  assert.ok(key.includes('stepTrayWidth(trayWidth, -TRAY_WIDTH_STEP)'));
  assert.ok(key.includes('setManagerWidth(stepTrayWidth(trayWidth, -TRAY_WIDTH_STEP))'));
  assert.ok(key.includes("'ArrowRight'"));
  assert.ok(key.includes('stepTrayWidth(trayWidth, TRAY_WIDTH_STEP)'));
  assert.ok(key.includes('setManagerWidth(stepTrayWidth(trayWidth, TRAY_WIDTH_STEP))'));
  assert.ok(key.includes("'Home'"));
  assert.ok(key.includes('clampTrayWidth(TRAY_WIDTH_MIN)'));
  assert.ok(key.includes('setManagerWidth(clampTrayWidth(TRAY_WIDTH_MIN))'));
  assert.ok(key.includes("'End'"));
  assert.ok(key.includes('clampTrayWidth(TRAY_WIDTH_MAX)'));
  assert.ok(key.includes('setManagerWidth(clampTrayWidth(TRAY_WIDTH_MAX))'));
  const keyBody = key.slice(key.indexOf('const keyTrayResize'));
  assert.equal((keyBody.match(/event\.preventDefault\(\)/g) ?? []).length, 4);
});

test('the persisted manager width reaches the store snapshot and the separator aria/inline width', async () => {
  const storage = {
    getItem(key) {
      return key === MANAGER_WIDTH_STORAGE_KEY
        ? JSON.stringify({ version: MANAGER_WIDTH_STORAGE_VERSION, width: 402 })
        : null;
    },
    setItem() {},
    removeItem() {},
  };
  setManagerWidthStorageForTests(storage);
  try {
    reloadManagerWidthForTests();
    assert.equal(managerWidthSnapshot().width, 402, 'a fresh launch hydrates the saved width');
    const source = await readModule(TRAY);
    const hydrated = between(source, 'const trayWidth = useSyncExternalStore(', 'const resizeDrag');
    assert.ok(hydrated.includes('managerWidthSnapshot().width'), 'the snapshot width feeds trayWidth');
    const branch = between(source, "if (domain === 'mechanical' && side === 'left') {", "if (domain === 'concept') {");
    assert.ok(branch.includes('aria-valuenow={trayWidth}'), 'the separator reports the hydrated width');
    assert.ok(
      branch.includes('style={{ width: trayWidth, flexBasis: trayWidth, flexGrow: 0, flexShrink: 0 }}'),
      'the manager column takes the hydrated width',
    );
  } finally {
    setManagerWidthStorageForTests(null);
    reloadManagerWidthForTests();
    setManagerWidthStorageForTests(null);
  }
});

test('the drag uses pointer capture, not window-level listeners or host conversion', async () => {
  const source = await readModule(TRAY);
  assert.doesNotMatch(source, /window\.addEventListener/);
  assert.doesNotMatch(
    source,
    /(window|document)\.addEventListener\(['"](pointermove|pointerup|pointercancel)['"]/,
  );
  // Host coordinate conversion stays banned across the whole component.
  assert.doesNotMatch(source, /clientToLocal|devicePixelRatio/);
  // The tray width resize handlers themselves stay pointer-capture-only and
  // never measure the DOM.
  const resizeHandlers = between(source, 'const endTrayResize', 'if (hidden || !layout.tray');
  assert.doesNotMatch(resizeHandlers, /getBoundingClientRect|clientToLocal|devicePixelRatio/);
  // The manager-tab drag midpoint is the one intentional bounding-rect user;
  // its exact before/after rule is asserted by mechanical-manager-drag tests.
  const managerDrag = between(source, 'const isBeforeManagerMidpoint', 'const clearManagerDrag');
  assert.ok(managerDrag.includes('getBoundingClientRect'));
  assert.ok(managerDrag.includes('event.clientY < rect.top + rect.height / 2'));
});

test('the mechanical manager stays chrome-only: no IPC, storage or new command', async () => {
  const source = await readModule(TRAY);
  const clean = source.replace(/\/\*[\s\S]*?\*\//g, '').replace(/\/\/[^\n]*/g, '');
  assert.doesNotMatch(clean, /invoke\(|@tauri-apps/);
  assert.doesNotMatch(clean, /cad_[a-z_]+/);
  assert.doesNotMatch(clean, /localStorage|sessionStorage|indexedDB/);
  assert.doesNotMatch(clean, /fetch\(/);
  // The round-2 manager behaviour is still wired.
  assert.ok(source.includes('role="tablist"'));
  assert.ok(source.includes('className="sw-tray__more-toggle"'));
  assert.ok(source.includes('aria-haspopup="menu"'));
  assert.ok(source.includes('role="menuitemradio"'));
});

test('the splitter stylesheet is mechanical-scoped, grabbable and self-contained', async () => {
  const css = await readModule(CSS);
  const rules = scopedRules(css);
  for (const { selector } of rules) {
    for (const part of selector.split(',')) {
      assert.ok(
        part.trim().startsWith(SCOPE),
        `${part.trim()} is not scoped to the mechanical domain`,
      );
    }
  }
  const splitter = blockFor(css, `${SCOPE} .sw-tray__splitter`);
  assert.match(splitter, /width:\s*6px;/);
  assert.match(splitter, /cursor:\s*col-resize;/);
  assert.match(splitter, /pointer-events:\s*auto;/);
  assert.match(splitter, /touch-action:\s*none;/);
  assert.match(css, /\.sw-tray__splitter:hover::before/);
  assert.match(css, /\.sw-tray__splitter:focus-visible/);
  const hover = blockFor(css, `${SCOPE} .sw-tray__splitter:hover::before,\n${SCOPE} .sw-tray__splitter:focus-visible::before`);
  assert.ok(hover.includes('background: var(--accent);'));
  assert.doesNotMatch(css, /solidworks|sketchup|revit|autocad|https?:\/\/|@import|url\(/i);
  assert.doesNotMatch(css, /未实现|pending|宿主|host/i);
});

test('both catalogs carry the resize label with matching keys and neutral copy', async () => {
  const [zh, en] = await Promise.all([readCatalog('zh-CN'), readCatalog('en')]);
  assert.deepEqual(Object.keys(zh).sort(), Object.keys(en).sort());
  const key = 'mechanical.tray.resize';
  assert.equal(typeof zh[key], 'string');
  assert.equal(typeof en[key], 'string');
  assert.ok(zh[key].length > 0 && en[key].length > 0);
  assert.deepEqual(placeholders(zh[key]), placeholders(en[key]));
  for (const value of [zh[key], en[key]]) {
    assert.doesNotMatch(value, /solidworks|sketchup|revit|autocad/i);
    assert.doesNotMatch(value, /未实现|pending|宿主|host|not implemented/i);
  }
});

test('the design-tree root shows the document basename and keeps the full label in title', async () => {
  const tree = await readModule(TREE);

  assert.ok(
    tree.includes("import { documentBasename } from './selection-breadcrumb.ts';"),
    'the tree reuses the breadcrumb basename helper',
  );
  const root = between(tree, 'className="sw-tree__folder sw-tree__root"', '</li>');
  assert.ok(root.includes('title={documentLabel}'), 'the full label stays available on hover');
  assert.ok(
    root.includes('{documentBasename(documentLabel) ?? documentLabel}'),
    'the visible name is the basename with a real fallback',
  );
  assert.ok(!root.includes('{documentLabel}</span>'), 'the root no longer prints the whole path');
  // Document identity and the real command/selection funnels are unchanged.
  assert.ok(tree.includes('const sameDocument = labelRef.current === documentLabel;'));
  assert.ok(tree.includes('labelRef.current = documentLabel;'));
  const commands = [...new Set([...tree.matchAll(/invoke\('([^']+)'/g)].map(match => match[1]))].sort();
  assert.deepEqual(commands, ['cad_command', 'cad_select_entities']);
  // Sanity-check the reused helper on both path separators.
  assert.equal(documentBasename('/home/user/projects/blade.dwg'), 'blade.dwg');
  assert.equal(documentBasename('C:\\work\\parts\\blade.dwg'), 'blade.dwg');
  assert.equal(documentBasename('blade.dwg'), 'blade.dwg');
});

test('the touched mechanical files stay under the code-file ceiling', async () => {
  const files = [
    ['tray-resize.ts', await readModule(RESIZE)],
    ['manager-width-store.ts', await readModule('domains/mechanical/manager-width-store.ts')],
    ['MechanicalTree.tsx', await readModule(TREE)],
    ['DomainTray.tsx', await readModule(TRAY)],
    ['mechanical-manager.css', await readModule(CSS)],
  ];
  for (const [name, text] of files) {
    const lines = physicalLines(text);
    assert.ok(lines > 0 && lines <= 1000, `${name} is ${lines} lines`);
  }
});
