// Shared shortcut-menu audit: viewport placement (flip then clamp), the
// enabled-row keyboard model (arrows/Home/End/Enter/Space/Escape/Tab, IME and
// modifier chords), focus hand-back, ARIA roles/disabled/title, flat sections
// and separators, optional icons and the repeat command, long-label/narrow-
// viewport CSS, touch targets, scoping and presentation-only hygiene.
//
// Pure helpers are executed; the React overlay is audited as source text
// because these tests run in plain Node without a DOM mount.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readCss, readMobileCss, readModule } from './helpers.ts';
import {
  CONTEXT_MENU_MARGIN,
  CONTEXT_MENU_SECTIONS,
  buildContextMenu,
  edgeEnabledIndex,
  menuItems,
  nextEnabledIndex,
  placeContextMenu,
} from '../src/commands/context-menu.ts';

const CJK = /[\u3400-\u4dbf\u4e00-\u9fff\u3000-\u303f\uff00-\uffef]/;
const PRODUCT = /\b(?:AutoCAD|Revit|YACR|SolidWorks|ArchiCAD|SketchUp|2024)\b/i;
const DEV_NOTE = /\b(?:TODO|FIXME|XXX)\b/;
const DIRECT_IO = /\b(?:fetch|XMLHttpRequest|localStorage|sessionStorage|indexedDB|WebSocket)\b|@tauri-apps|\binvoke\s*\(|node:fs|\breadFile\b|\bwriteFile\b/;
const SHELL_OR_STATUS = /\b(?:setStatus|writeStatus|updateStatus|queueCadCommand|setContextMenu|runCommand|useShell)\b|\bshell\s*\.|\binvoke\s*\(/;

const READY = Object.freeze({
  selection: { count: 1 },
  tool: null,
  lastCommand: 'LINE',
  canFit: true,
  hasDocument: true,
});

function stripComments(source) {
  return source
    .replace(/\/\*[\s\S]*?\*\//g, '')
    .replace(/^\s*\/\/.*$/gm, '');
}

function stripCssComments(css) {
  return css.replace(/\/\*[\s\S]*?\*\//g, '');
}

function selectorsOf(css) {
  const code = stripCssComments(css);
  const out = [];
  const pattern = /([^{}]+)\{/g;
  let match;
  while ((match = pattern.exec(code)) !== null) {
    for (const part of match[1].split(',')) {
      const selector = part.replace(/\s+/g, ' ').trim();
      if (selector !== '' && !selector.startsWith('@')) out.push(selector);
    }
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
      out[part.slice(0, colon).trim()] = part.slice(colon + 1).replace(/\s+/g, ' ').trim();
    }
  }
  return out;
}

function px(value) {
  const match = /^(-?[\d.]+)px$/.exec(String(value ?? '').trim());
  return match === null ? Number.NaN : Number(match[1]);
}

test('placement opens down-right, flips at the far edges, clamps inside the window and never yields NaN', () => {
  assert.equal(CONTEXT_MENU_MARGIN, 8);
  const viewport = { width: 800, height: 600 };
  const size = { width: 208, height: 260 };

  // Interior: opens down-right of the press.
  assert.deepEqual(placeContextMenu({ anchor: { x: 100, y: 100 }, size, viewport }), { left: 100, top: 100 });
  // Right edge: flips to the left of the press.
  assert.deepEqual(placeContextMenu({ anchor: { x: 700, y: 100 }, size, viewport }), { left: 492, top: 100 });
  // One past the exact right-edge fit: the flip starts.
  assert.deepEqual(placeContextMenu({ anchor: { x: 585, y: 100 }, size, viewport }), { left: 377, top: 100 });
  // Bottom edge: flips above the press.
  assert.deepEqual(placeContextMenu({ anchor: { x: 100, y: 500 }, size, viewport }), { left: 100, top: 240 });
  // Both edges at once.
  assert.deepEqual(placeContextMenu({ anchor: { x: 790, y: 590 }, size, viewport }), { left: 582, top: 330 });
  // A window smaller than the menu pins it to the margin instead of going off-screen.
  assert.deepEqual(
    placeContextMenu({ anchor: { x: 300, y: 300 }, size, viewport: { width: 200, height: 200 } }),
    { left: CONTEXT_MENU_MARGIN, top: CONTEXT_MENU_MARGIN },
  );
  // An anchor outside the top/left corner clamps back to the margin.
  assert.deepEqual(placeContextMenu({ anchor: { x: -40, y: -30 }, size, viewport }), { left: 8, top: 8 });
  // Missing/NaN anchor or viewport still returns finite in-window coordinates.
  assert.deepEqual(placeContextMenu({ anchor: { x: Number.NaN, y: Number.NaN }, size, viewport }), { left: 8, top: 8 });
  assert.deepEqual(placeContextMenu(), { left: 8, top: 8 });
  assert.deepEqual(placeContextMenu({ anchor: { x: 10, y: 10 }, size }), { left: 8, top: 8 });
  // The gap is configurable and still respected at a corner.
  assert.deepEqual(placeContextMenu({ anchor: { x: 0, y: 0 }, size, viewport, margin: 4 }), { left: 4, top: 4 });
  // Fractional anchors round to CSS pixels inside the clamp.
  assert.deepEqual(
    placeContextMenu({ anchor: { x: 100.6, y: 50.4 }, size: { width: 100, height: 100 }, viewport }),
    { left: 101, top: 50 },
  );
  // A zero-size measurement has no overflow, so the anchor itself is kept.
  assert.deepEqual(
    placeContextMenu({ anchor: { x: 700, y: 500 }, size: { width: 0, height: 0 }, viewport }),
    { left: 700, top: 500 },
  );
});

test('navigation walks enabled rows only, wraps at both ends and Home/End land on the edge rows', () => {
  const items = [
    { id: 'a', enabled: false },
    { id: 'b', enabled: true },
    { id: 'c', enabled: false },
    { id: 'd', enabled: true },
  ];
  assert.equal(nextEnabledIndex(items, -1, 1), 1, 'Down from nothing lands on the first enabled row');
  assert.equal(nextEnabledIndex(items, -1, -1), 3, 'Up from nothing lands on the last enabled row');
  assert.equal(nextEnabledIndex(items, 1, 1), 3, 'a disabled row is skipped');
  assert.equal(nextEnabledIndex(items, 3, 1), 1, 'Down wraps');
  assert.equal(nextEnabledIndex(items, 1, -1), 3, 'Up wraps');
  assert.equal(nextEnabledIndex(items, 3, -1), 1, 'Up skips the disabled row');
  assert.equal(nextEnabledIndex(items, 99, 1), 1, 'an out-of-range index wraps safely');
  assert.equal(nextEnabledIndex(items, -99, -1), 3, 'a negative index wraps safely');
  assert.equal(edgeEnabledIndex(items, 'first'), 1);
  assert.equal(edgeEnabledIndex(items, 'last'), 3);
  assert.equal(nextEnabledIndex(items, 1, 0), -1);
  assert.equal(nextEnabledIndex([], -1, 1), -1);
  assert.equal(nextEnabledIndex([{ enabled: false }], -1, 1), -1);
  assert.equal(nextEnabledIndex(null, 0, 1), -1);
  assert.equal(edgeEnabledIndex(null, 'first'), -1);

  // The shipped menu's own order: with no selection the first Down lands on
  // repeat, and every enabled row is reachable while no disabled row is.
  const flat = menuItems(buildContextMenu({ ...READY, selection: null }));
  assert.equal(flat[nextEnabledIndex(flat, -1, 1)].id, 'repeat.last');
  const visited = new Set();
  let index = -1;
  for (let step = 0; step < flat.length; step += 1) {
    index = nextEnabledIndex(flat, index, 1);
    visited.add(flat[index].id);
  }
  assert.deepEqual(
    [...visited].sort(),
    flat.filter(item => item.enabled).map(item => item.id).sort(),
  );
  assert.equal(CONTEXT_MENU_SECTIONS[0], 'grip');
  assert.equal(CONTEXT_MENU_SECTIONS[1], 'capture');
});

test('menuItems flattens sections in order and tolerates absent or malformed sections', () => {
  const a = { id: 'a', key: 'menu.repeat', command: null, enabled: true };
  const b = { id: 'b', key: 'menu.view.pan', command: 'PAN', enabled: true };
  const menu = {
    sections: [
      { id: 'one', items: [a] },
      null,
      { id: 'two', items: [b] },
      { id: 'three', items: null },
    ],
  };
  assert.deepEqual(menuItems(menu), [a, b]);
  assert.deepEqual(menuItems(null), []);
  assert.deepEqual(menuItems(undefined), []);
  assert.deepEqual(menuItems({}), []);
});

test('the overlay owns keyboard focus and implements arrows/Home/End/Enter/Escape/Tab with IME and chord guards', async () => {
  const component = stripComments(await readModule('components/ContextMenu.tsx'));

  // Focus starts on the root; items are driven by aria-activedescendant and
  // stay out of the Tab order.
  assert.ok(component.includes('rootRef.current?.focus?.({ preventScroll: true })'));
  assert.ok(component.includes('tabIndex={-1}'));
  assert.ok(component.includes('aria-activedescendant={activeId}'));
  assert.ok(component.includes("window.addEventListener('keydown', onKeyDown, true)"));
  assert.ok(component.includes("window.removeEventListener('keydown', onKeyDown, true)"));
  assert.ok(component.includes('id={`${ITEM_ID_PREFIX}${item.id}`}'));
  assert.ok(component.includes("window.addEventListener('blur', dismiss)"));
  assert.ok(component.includes("window.addEventListener('resize', dismiss)"));
  assert.ok(component.includes("document.addEventListener('pointerdown', onPointerDown, true)"));
  assert.ok(component.includes("window.addEventListener('scroll', onScroll, true)"));
  assert.ok(component.includes('const onPointerDown = (event: PointerEvent) => { if (!contains(event.target)) dismiss(); };'));
  assert.ok(component.includes('const onScroll = (event: Event) => { if (!contains(event.target)) dismiss(); };'));
  assert.ok(component.includes('onDismiss({ restoreFocus: false })'));
  assert.ok(component.includes("const dismiss = () => onDismiss({ restoreFocus: false });"));

  // IME composition owns the key before any menu handler runs.
  const imeAt = component.indexOf('if (event.isComposing || event.keyCode === 229) return;');
  assert.ok(imeAt > 0, 'IME keys are ignored');
  assert.ok(imeAt < component.indexOf("key === 'Escape'"), 'IME guard runs before Escape');
  assert.ok(imeAt < component.indexOf("key === 'ArrowDown'"), 'IME guard runs before arrows');
  assert.ok(imeAt < component.indexOf("key === 'Enter'"), 'IME guard runs before Enter');

  // Escape and Tab close through the capture listener, prevent the shell's own
  // Escape, and ask the owner to restore focus.
  assert.ok(component.includes("if (key === 'Escape' || key === 'Tab') {"));
  const closeAt = component.indexOf('const close = () => {');
  assert.ok(closeAt > 0);
  const closeBlock = component.slice(closeAt, component.indexOf("if (key === 'Escape'", closeAt));
  assert.ok(closeBlock.includes('event.preventDefault();'));
  assert.ok(closeBlock.includes('event.stopPropagation();'));
  assert.ok(closeBlock.includes('onDismiss({ restoreFocus: true });'));
  assert.ok(component.includes('onDismiss({ restoreFocus: true })'));

  // Ctrl/Alt/Meta chords close without swallowing the key so the shell/browser
  // shortcut still runs. A bare modifier press is not a chord.
  const chordAt = component.indexOf('(event.ctrlKey || event.altKey || event.metaKey)');
  assert.ok(chordAt > 0, 'modifier chords are recognised');
  assert.ok(component.includes('!MODIFIER_KEYS.has(key)'), 'bare modifier keys are exempt');
  for (const name of ['Alt', 'AltGraph', 'Control', 'Meta', 'OS']) {
    assert.ok(component.includes(`'${name}'`), `modifier key list keeps ${name}`);
  }
  const chordBlock = component.slice(chordAt, component.indexOf("key === 'ArrowDown'", chordAt));
  assert.ok(chordBlock.includes('onDismiss({ restoreFocus: true });'));
  assert.equal(chordBlock.includes('event.preventDefault'), false, 'the chord key is not swallowed');
  assert.equal(chordBlock.includes('event.stopPropagation'), false, 'the chord reaches its real handler');
  assert.ok(chordAt > component.indexOf("key === 'Escape'"), 'Escape still wins over chords');

  // A header popup portal owns its keys; a header button keeps native
  // Enter/Space while the menu still owns arrows and Escape/Tab.
  assert.ok(component.includes("target.closest('[data-context-menu-child]') !== null"));
  assert.ok(component.includes("target.closest('[data-context-menu-leading]') !== null"));
  assert.ok(component.includes("(key === 'Enter' || key === ' ' || key === 'Spacebar')"));
  assert.ok(component.indexOf("target.closest('[data-context-menu-leading]')") > chordAt);

  // Arrows/Home/End move over enabled rows; Enter/Space run an enabled row only.
  assert.ok(component.includes("key === 'ArrowDown' || key === 'ArrowUp'"));
  assert.ok(component.includes('nextEnabledIndex(items, index, key === \'ArrowDown\' ? 1 : -1)'));
  assert.ok(component.includes("key === 'Home' || key === 'End'"));
  assert.ok(component.includes('edgeEnabledIndex(items, key === \'Home\' ? \'first\' : \'last\')'));
  assert.ok(component.includes("if (key === 'Enter' || key === ' ' || key === 'Spacebar')"));
  assert.ok(component.includes('const item = items[activeIndex];'));
  assert.ok(component.includes('if (item?.enabled === true) onRun(item);'));
  assert.ok(component.includes('if (!disabled) onRun(item);'));
  assert.ok(component.includes('if (!disabled) setActiveIndex(index);'));

  // A replaced menu resets the active row; equivalent parent re-renders do not.
  assert.ok(component.includes('const itemStateKey = items'));
  assert.ok(component.includes('setActiveIndex(-1);'));
  assert.ok(component.includes('[itemStateKey]'));
  // Keyboard navigation scrolls the active row into view in a long menu.
  assert.ok(component.includes("document.getElementById(activeId)?.scrollIntoView({ block: 'nearest' })"));
  assert.ok(component.includes('[activeId]'));
});

test('ARIA keeps a flat menu/menuitem model with disabled state, separators, optional icon and the repeat command', async () => {
  const component = stripComments(await readModule('components/ContextMenu.tsx'));

  // One root menu; no nested menu/submenu is invented for the flat model.
  assert.equal((component.match(/role="menu"/g) ?? []).length, 1);
  assert.equal(component.includes('aria-haspopup'), false);
  assert.equal(component.includes('submenu'), false);
  assert.equal(component.includes('aria-keyshortcuts'), false);
  assert.equal((component.match(/role="separator"/g) ?? []).length, 2, 'header separator + inter-section separators');
  assert.ok(component.includes('{sections.length > 0 ? <div className="context-menu__separator" role="separator" /> : null}'));
  assert.ok(component.includes('{sectionIndex > 0 ? <div className="context-menu__separator" role="separator" /> : null}'));

  // Item roles, checked state, disabled state and ids.
  assert.ok(component.includes('type="button"'));
  assert.ok(component.includes("role={item.checked === undefined ? 'menuitem' : 'menuitemcheckbox'}"));
  assert.ok(component.includes('aria-checked={item.checked === undefined ? undefined : item.checked}'));
  assert.ok(component.includes("aria-disabled={disabled ? 'true' : undefined}"));
  assert.ok(component.includes('const disabled = item.enabled !== true;'));
  assert.ok(component.includes('className={['));
  assert.equal((component.match(/tabIndex=\{-1\}/g) ?? []).length, 2, 'root and items are programmatic focus targets');

  // Only a pending reason becomes the title/data hook; disabled rows without a
  // pending key do not receive a fabricated tooltip.
  assert.ok(component.includes('const pending = item.pendingKey ? t(item.pendingKey) : undefined;'));
  assert.ok(component.includes('title={pending}'));
  assert.ok(component.includes('data-pending-key={item.pendingKey}'));
  assert.equal(/title=\{(?:disabled|item\.label|item\.key|t\(item\.key\))/.test(component), false);
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  for (const pendingKey of ['layers.menu.pending.show_filters_in_layer_list']) {
    for (const [locale, catalog] of [['zh-CN', zh], ['en', en]]) {
      assert.equal(typeof catalog[pendingKey], 'string', `${locale} has the pending reason ${pendingKey}`);
      assert.ok(catalog[pendingKey].trim().length > 0);
    }
  }

  // Check cell, optional icon, label fallback and the repeat command.
  assert.ok(component.includes("{item.checked === undefined ? null : ("));
  assert.ok(component.includes('className="context-menu__check" aria-hidden="true"'));
  assert.ok(component.includes("{item.icon ? <Icon name={item.icon} size={14} className=\"context-menu__icon\" /> : null}"));
  assert.ok(component.includes('<span className="context-menu__label">{item.label ?? t(item.key)}</span>'));
  assert.ok(component.includes("{item.id === 'repeat.last' && item.command ? ("));
  assert.ok(component.includes('<span className="context-menu__command" title={item.command}>{item.command}</span>'));
});

test('menu CSS stays inside the viewport, ellipsizes long text and keeps touch targets at least 22px', async () => {
  const css = await readCss();
  const mobile = await readMobileCss();

  const base = declarationsFor(css, '.context-menu');
  assert.equal(base.position, 'fixed');
  assert.equal(base['overflow-y'], 'auto');
  assert.equal(base['overscroll-behavior'], 'contain');
  assert.match(base['min-width'], /min\(208px,\s*calc\(100vw - 16px\)\)/);
  assert.match(base['max-width'], /min\(300px,\s*calc\(100vw - 16px\)\)/);
  assert.match(base['max-height'], /calc\(100vh - 16px\)/);

  const item = declarationsFor(css, '.context-menu__item');
  assert.equal(item.display, 'flex');
  assert.equal(item.flex, 'none', 'rows never shrink instead of scrolling');
  assert.ok(px(item['min-height']) >= 22, 'desktop rows keep a 22px touch target');
  assert.equal(item.width, '100%');
  const label = declarationsFor(css, '.context-menu__label');
  assert.equal(label.flex, '1 1 auto');
  assert.equal(label['min-width'], '0');
  assert.equal(label.overflow, 'hidden');
  assert.equal(label['text-overflow'], 'ellipsis');
  assert.equal(label['white-space'], 'nowrap');
  const command = declarationsFor(css, '.context-menu__command');
  assert.equal(command['min-width'], '0');
  assert.equal(command.overflow, 'hidden');
  assert.equal(command['text-overflow'], 'ellipsis');
  assert.equal(command['white-space'], 'nowrap');
  assert.match(command.flex, /^0 1 auto$/);
  assert.ok(command['max-width'].endsWith('%'));
  assert.ok(Number.parseFloat(command['max-width']) > 0 && Number.parseFloat(command['max-width']) <= 50);
  assert.equal(declarationsFor(css, '.context-menu.is-unplaced').visibility, 'hidden');
  assert.equal(declarationsFor(css, '.context-menu__separator').flex, 'none');
  assert.equal(declarationsFor(css, '.context-menu__leading').flex, 'none');
  assert.equal(declarationsFor(css, '.context-menu__icon').flex, '0 0 14px');
  assert.equal(declarationsFor(css, '.context-menu__icon').width, '14px');
  assert.equal(declarationsFor(css, '.context-menu__icon').height, '14px');
  assert.equal(declarationsFor(css, '.context-menu__check').width, '12px');

  const mobileMenu = declarationsFor(mobile, ':root[data-layout="mobile"] .context-menu');
  assert.match(mobileMenu['max-width'], /calc\(100vw - 16px\)/);
  assert.match(mobileMenu['max-height'], /calc\(100dvh - 16px\)/);
  const mobileItem = declarationsFor(mobile, ':root[data-layout="mobile"] .context-menu__item');
  assert.ok(px(mobileItem['min-height']) >= 44, 'compact rows are finger-sized');
});

test('context-menu CSS is scoped, has no backdrop/overlay leak and carries no CJK or product copy', async () => {
  const css = await readCss();
  const mobile = await readMobileCss();
  const style = await readModule('style.css');
  const start = style.indexOf('/* CAD shortcut menu');
  const end = style.indexOf('/* Color chooser', start);
  assert.ok(start >= 0 && end > start, 'the shortcut-menu block exists');
  const block = stripCssComments(style.slice(start, end));
  assert.equal(CJK.test(block), false, 'no hard-coded CJK in the menu rules');
  assert.equal(PRODUCT.test(block), false, 'no product name in the menu rules');
  assert.equal(DEV_NOTE.test(block), false, 'no unfinished note in the menu rules');

  for (const selector of selectorsOf(css).filter(selector => selector.includes('context-menu'))) {
    assert.ok(selector.startsWith('.context-menu'), `selector escaped the menu scope: ${selector}`);
  }
  for (const selector of selectorsOf(mobile).filter(selector => selector.includes('context-menu'))) {
    assert.ok(
      selector.startsWith(':root[data-layout="mobile"] .context-menu'),
      `compact selector escaped the compact scope: ${selector}`,
    );
  }
  assert.equal(stripCssComments(css).includes('.context-menu-backdrop'), false);
  assert.equal(stripCssComments(css).includes('.context-menu__backdrop'), false);

  // Overrides elsewhere stay anchored to their own component layer.
  for (const [file, prefix] of [
    ['components/dimension-style.css', '.dim-style__menu-layer .context-menu'],
    ['components/layer-walk.css', '.layer-walk__menu-layer .context-menu'],
    ['components/ucs-manager.css', '.ucs-manager__menu-layer .context-menu'],
    ['layers-palette.css', '.context-menu__item[id^="cad-context-item-layer_filter.'],
  ]) {
    for (const selector of selectorsOf(await readModule(file)).filter(selector => selector.includes('context-menu'))) {
      assert.ok(selector.startsWith(prefix), `${file} leaked an unscoped selector: ${selector}`);
    }
  }
});

test('the shared menu stays presentation-only: no I/O, shell/status writes, hardcoded keys, CJK or product copy', async () => {
  const component = stripComments(await readModule('components/ContextMenu.tsx'));
  const model = stripComments(await readModule('commands/context-menu.ts'));

  for (const [name, source] of [['component', component], ['model', model]]) {
    assert.equal(CJK.test(source), false, `${name}: hard-coded CJK`);
    assert.equal(DEV_NOTE.test(source), false, `${name}: unfinished note`);
    assert.equal(DIRECT_IO.test(source), false, `${name}: direct I/O`);
    assert.equal(SHELL_OR_STATUS.test(source), false, `${name}: shell/status write`);
  }
  assert.equal(PRODUCT.test(component.replace(/data-yacr-context-menu/g, '')), false, 'component: product name');
  assert.equal(PRODUCT.test(model), false, 'model: product name');
  assert.equal(/\bWebviewWindow\b|createPortal|@tauri-apps/.test(component), false);
  assert.equal(component.includes('localStorage') || component.includes('sessionStorage'), false);
  assert.equal(/\bt\('|\bt\("/.test(component), false, 'labels/titles arrive from item keys, never a new literal key');
  assert.equal(/\b(?:document|window)\b/.test(model), false, 'the model is DOM-free');
  assert.doesNotMatch(model, /Math\.random|Date\.now|new Date\(/);
  assert.equal(/\buse[A-Z]/.test(model), false, 'the model owns no component hooks');
  assert.equal(/\b(?:shell|store|invoke)\b/.test(component), false, 'the overlay owns no shell/store/invoke access');

  // Every key the shipped model asks for resolves in both catalogs; no new key
  // or asymmetric catalog was added for this menu.
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  assert.equal(Object.keys(zh).length, Object.keys(en).length);
  for (const item of menuItems(buildContextMenu(READY))) {
    for (const [locale, catalog] of [['zh-CN', zh], ['en', en]]) {
      assert.equal(typeof catalog[item.key], 'string', `${locale} missing ${item.key}`);
      assert.ok(catalog[item.key].trim().length > 0, `${locale} has an empty ${item.key}`);
    }
  }
});
