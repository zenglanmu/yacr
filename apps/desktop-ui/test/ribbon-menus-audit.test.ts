// Ribbon dropdown / menu audit.
//
// Covers the current-layer, current-colour, dimension-style, text-style and
// visual-style galleries plus the collapsed ribbon menubar, its menu surface and
// the ribbon-tab context menu: host-projected current values and stored rows,
// real command builders / dispatch, disabled and pending reasons, keyboard
// focus (arrows / Home / End / Escape / Tab / IME), ARIA roles, long-name
// ellipsis + title, narrow-window placement, >=22px menu touch targets, source
// hygiene (no hardcoded CJK/product copy, no extra I/O or shell-status writes,
// no new catalog keys) and CSS scoping.
//
// Source and pure-model assertions only: no DOM mount and no compile/test
// command is run by this suite.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readCss, readModule } from './helpers.ts';
import {
  GALLERY_MENU_MARGIN,
  colorPickIsCurrent,
  dimStyleGalleryView,
  galleryMenuPlacement,
  textHeightSetCommand,
  textHeightText,
  textStyleGalleryView,
  textStyleSetCommand,
} from '../src/ribbon/gallery.ts';
import { dimStyleSetCommand } from '../src/properties/dimension-style.ts';
import {
  VISUAL_STYLE_CARDS,
  activeVisualStyleCard,
  visualStyleCommand,
} from '../src/ribbon/visual-styles-gallery.ts';
import { RIBBON_TAB_MENU_IDS, ribbonTabMenu } from '../src/ribbon/ribbon-tab-menu.ts';
import {
  RIBBON_MENU_MIN_HEIGHT,
  placeRibbonMenuLevel,
  ribbonMenuMaxHeight,
} from '../src/ribbon/ribbon-menu.ts';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');

const CJK = /[\u3400-\u4dbf\u4e00-\u9fff\u3000-\u303f\uff00-\uffef]/;
const PRODUCT = /\b(?:AutoCAD|Revit|SolidWorks|ArchiCAD|BricsCAD|YACR|2024)\b/i;
const IO = /\b(?:fetch|XMLHttpRequest|localStorage|sessionStorage|indexedDB|WebSocket)\b|@tauri-apps|\binvoke\s*\(|node:fs|\breadFile\b|\bwriteFile\b|host\/invoke/;
const STATUS_WRITE = /shell\.status(?:\.[A-Za-z0-9_]+)?\s*(?:=(?!=)|\+\+|--)/;
const DEV_NOTE = /\b(?:TODO|FIXME|XXX|HACK)\b/;

function stripComments(source) {
  return source
    .replace(/\/\*[\s\S]*?\*\//g, '')
    .replace(/^\s*\/\/.*$/gm, '');
}

function placeholders(value) {
  return [...String(value).matchAll(/\{([A-Za-z_][A-Za-z0-9_]*)\}/g)]
    .map(match => match[1])
    .sort();
}

function block(css, selector) {
  const match = css.match(new RegExp(`${selector}\\s*\\{([^}]*)\\}`));
  assert.ok(match, `expected a rule for ${selector}`);
  return match[1];
}

function px(value) {
  const match = /^(-?[\d.]+)px$/.exec(value ?? '');
  return match === null ? Number.NaN : Number(match[1]);
}

function declarations(css, selector) {
  const code = stripComments(css);
  const out = {};
  const pattern = /([^{}]+)\{([^{}]*)\}/g;
  let match;
  while ((match = pattern.exec(code)) !== null) {
    const selectors = match[1].split(',').map(part => part.replace(/\s+/g, ' ').trim());
    if (!selectors.includes(selector)) continue;
    for (const part of match[2].split(';')) {
      const colon = part.indexOf(':');
      if (colon < 0) continue;
      out[part.slice(0, colon).trim()] = part.slice(colon + 1).trim();
    }
  }
  return out;
}

function selectorsOf(css) {
  const code = stripComments(css);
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

test('gallery placement shrinks to a narrow or short window without overflowing', () => {
  assert.equal(GALLERY_MENU_MARGIN, 8);
  const normal = galleryMenuPlacement({
    anchor: { left: 100, bottom: 26 },
    preferredWidth: 232,
    viewport: { width: 1280, height: 800 },
  });
  assert.deepEqual(normal, { left: 100, top: 30, width: 232, maxHeight: 762 });

  const right = galleryMenuPlacement({
    anchor: { left: 1200, bottom: 26 },
    preferredWidth: 232,
    viewport: { width: 1280, height: 800 },
  });
  assert.ok(right.left + right.width <= 1280 - 8, 'clamped off the right edge');

  for (const [viewport, anchor] of [
    [{ width: 150, height: 120 }, { left: 40, bottom: 26 }],
    [{ width: 320, height: 180 }, { left: 290, bottom: 160 }],
    [{ width: 80, height: 240 }, { left: 0, bottom: 20 }],
  ]) {
    for (const preferredWidth of [200, 232, 300]) {
      const placed = galleryMenuPlacement({ anchor, preferredWidth, viewport });
      assert.ok(placed.width >= 0, 'width is non-negative');
      assert.ok(placed.left >= GALLERY_MENU_MARGIN, `${viewport.width}: left keeps the margin`);
      assert.ok(placed.left + placed.width <= viewport.width - GALLERY_MENU_MARGIN,
        `${viewport.width}: plane stays inside the right edge`);
      assert.ok(placed.top >= GALLERY_MENU_MARGIN, `${viewport.height}: top keeps the margin`);
      assert.ok(placed.maxHeight >= 0, 'maxHeight is non-negative');
      assert.ok(placed.top + placed.maxHeight <= viewport.height - GALLERY_MENU_MARGIN,
        `${viewport.height}: menu stays inside the bottom edge`);
    }
  }
});

test('a short window caps the menubar level budget and still places inside the viewport', () => {
  const anchor = { left: 40, right: 104, top: 0, bottom: 26 };
  const viewport = { width: 320, height: 120 };
  const budget = ribbonMenuMaxHeight({ anchor, depth: 0, viewport });
  assert.ok(budget > 0, 'a short window still opens a scrolling level');
  assert.ok(budget < RIBBON_MENU_MIN_HEIGHT, 'the floor is capped to the viewport, not 160px');
  const placed = placeRibbonMenuLevel({
    anchor,
    depth: 0,
    size: { width: 240, height: budget },
    viewport,
  });
  assert.ok(placed.left >= 8 && placed.left + 240 <= viewport.width - 8,
    'horizontal clamp stays inside the window');
  assert.ok(placed.top >= 8, 'top keeps the viewport margin');
  assert.ok(placed.top + budget <= viewport.height - 8,
    'the capped level never overflows the bottom edge');
});

test('picking the already-current colour closes without another COLOR write', () => {
  assert.equal(colorPickIsCurrent(3, 'aci:3'), true);
  assert.equal(colorPickIsCurrent(256, 'ByLayer'), true);
  assert.equal(colorPickIsCurrent(256, 'aci:256'), true);
  assert.equal(colorPickIsCurrent(0, 'ByBlock'), true);
  assert.equal(colorPickIsCurrent(0, 'aci:0'), true);
  assert.equal(colorPickIsCurrent(3, 'aci:4'), false);
  assert.equal(colorPickIsCurrent(3, 'ByLayer'), false);
  assert.equal(colorPickIsCurrent(256, 'ByBlock'), false);
  assert.equal(colorPickIsCurrent(3, '#ff0000'), false);
  assert.equal(colorPickIsCurrent(Number.NaN, 'aci:3'), false);
  assert.equal(colorPickIsCurrent(3, ''), false);
});

test('stored rows, current values and commands stay host-driven', () => {
  const loaded = { documentLabel: 'fixture.dwg', loading: false };
  const dim = dimStyleGalleryView({
    ...loaded,
    dimStyle: 'Detail',
    dimStyles: [
      { name: 'Standard' },
      { name: 'Detail', current: true },
      { name: 'Bad"Name' },
    ],
  });
  assert.ok(dim);
  assert.equal(dim.current, 'Detail');
  assert.deepEqual(dim.rows.map(row => [row.name, row.current, row.selectable]), [
    ['Standard', false, true],
    ['Detail', true, true],
    ['Bad"Name', false, false],
  ]);
  assert.equal(dimStyleSetCommand('Detail'), 'DIMSTYLE SET Detail');
  assert.equal(dimStyleSetCommand('Bad"Name'), null);
  assert.equal(dimStyleGalleryView({ ...loaded, loading: true, dimStyle: 'Detail', dimStyles: [{ name: 'Detail' }] }), null);
  assert.equal(dimStyleGalleryView({ ...loaded, dimStyle: 'Detail', dimStyles: [] }), null);

  const text = textStyleGalleryView({
    ...loaded,
    currentProperties: {
      textStyle: 'Title',
      textStyleOptions: ['Standard', 'Title', 'Bad\nName'],
      textHeight: 2.5,
    },
  });
  assert.ok(text);
  assert.equal(text.current, 'Title');
  assert.deepEqual(text.rows.map(row => [row.name, row.current, row.selectable]), [
    ['Standard', false, true],
    ['Title', true, true],
    ['Bad\nName', false, false],
  ]);
  assert.equal(textStyleSetCommand('Title'), 'SETVAR TEXTSTYLE Title');
  assert.equal(textStyleSetCommand('Bad\nName'), null);
  assert.equal(textHeightText(2.5), '2.5000');
  assert.equal(textHeightSetCommand('2.5'), 'SETVAR TEXTSIZE 2.5');
  assert.equal(textHeightSetCommand('-1'), null);
  assert.equal(textStyleGalleryView({ ...loaded, currentProperties: { textStyle: 'Title', textStyleOptions: [] } }), null);

  const live = VISUAL_STYLE_CARDS.filter(card => card.kind === 'live');
  const pending = VISUAL_STYLE_CARDS.filter(card => card.kind === 'pending');
  assert.deepEqual(live.map(card => card.command), [
    visualStyleCommand('WIREFRAME'),
    visualStyleCommand('SHADED'),
    visualStyleCommand('XRAY'),
  ]);
  for (const card of pending) {
    assert.equal(card.command, null, `${card.id}: pending card never dispatches`);
    assert.equal(card.token, null, `${card.id}: pending card has no token`);
    assert.equal(typeof zh[card.labelKey], 'string');
    assert.equal(typeof en[card.labelKey], 'string');
    assert.equal(typeof zh[card.pendingKey], 'string');
    assert.equal(typeof en[card.pendingKey], 'string');
  }
  assert.equal(activeVisualStyleCard('X-RAY')?.id, 'xray');
  assert.equal(activeVisualStyleCard('SKETCHY'), null);
});

test('the ribbon-tab menu keeps its real toggle and RIBBONCLOSE rows', () => {
  const expanded = ribbonTabMenu(false, true);
  const expandedItems = expanded.sections.flatMap(section => section.items);
  assert.deepEqual(expandedItems.map(item => [item.id, item.key, item.command, item.enabled]), [
    [RIBBON_TAB_MENU_IDS.toggleCollapsed, 'ribbon.collapse', null, true],
    [RIBBON_TAB_MENU_IDS.close, 'ribbon.close', 'RIBBONCLOSE', true],
  ]);
  assert.equal(ribbonTabMenu(true, true).sections[0].items[0].key, 'ribbon.expand');
  assert.equal(ribbonTabMenu(false, false).sections[1].items[0].enabled, false);
});

test('every gallery restores focus on Escape/Tab, guards IME and publishes title names', async () => {
  const dimStyle = await readModule('components/RibbonDimStyle.tsx');
  const layerGallery = await readModule('components/RibbonLayerGallery.tsx');
  const textStyle = await readModule('components/RibbonTextStyle.tsx');
  const visualStyles = await readModule('components/RibbonVisualStylesGallery.tsx');

  for (const [name, source] of [
    ['RibbonDimStyle', dimStyle],
    ['RibbonLayerGallery', layerGallery],
    ['RibbonTextStyle', textStyle],
    ['RibbonVisualStylesGallery', visualStyles],
  ]) {
    assert.ok(source.includes('aria-haspopup="menu"'), `${name}: trigger aria-haspopup`);
    assert.ok(source.includes('aria-expanded={open}'), `${name}: trigger aria-expanded`);
    assert.ok(source.includes('role="menu"'), `${name}: menu role`);
    assert.ok(source.includes('role="menuitemradio"'), `${name}: row role`);
    assert.ok(source.includes('aria-checked='), `${name}: row checked state`);
    assert.ok(source.includes('createPortal'), `${name}: portalled popover`);
    assert.ok(source.includes('galleryMenuPlacement('), `${name}: shared narrow-window placement`);
    assert.ok(source.includes("event.key === 'Escape' || event.key === 'Tab'"),
      `${name}: Escape/Tab close the menu`);
    assert.ok(source.includes('event.nativeEvent.isComposing || event.keyCode === 229'),
      `${name}: IME composition owns its keys`);
    assert.ok(source.includes('triggerRef.current?.focus?.({ preventScroll: true })'),
      `${name}: keyboard close restores trigger focus`);
    assert.ok(source.includes('current && !current.disabled ? current : null'),
      `${name}: open focus never lands on a disabled current row`);
    assert.ok(!source.includes('invoke('), `${name}: no direct I/O`);
  }

  assert.ok(layerGallery.includes('title={layer.name}'), 'layer rows tooltip their full name');
  assert.ok(layerGallery.includes('current.name} — ${t(\'layers.gallery.label\')}'),
    'layer trigger tooltip keeps the full current name');
  assert.ok(layerGallery.includes('role="menuitem"'), 'manager row is a menu item');
  assert.ok(layerGallery.includes('.ribbon-gallery__row:not(:disabled), .ribbon-gallery__manager'),
    'arrow navigation reaches the manager row and skips busy rows');
  assert.ok(layerGallery.includes('await store.setActive(name)'), 'layer write uses the shared store');
  assert.ok(layerGallery.includes('if (ack.kind === \'ok\') {'), 'only the host ack closes');
  assert.ok(layerGallery.includes('closeAndFocus();'), 'successful write restores trigger focus');

  assert.ok(dimStyle.includes('${view.current} — ${t(\'ribbon.current_dim_style\')}'),
    'dimension trigger tooltip keeps the full current name');
  assert.ok(dimStyle.includes('? row.name'), 'dimension rows tooltip their full name');
  assert.ok(dimStyle.includes("dim_style.error.invalid_name"), 'disabled dimension rows word the reason');
  assert.ok(dimStyle.includes('if (!row.current)'), 'selecting the current style sends nothing');
  assert.ok(dimStyle.includes("t('ribbon.current_dim_style.current', { style: view.current })"),
    'dimension trigger accessible name echoes the current style');

  assert.ok(textStyle.includes('${view.current} — ${t(\'ribbon.current_text_style\')}'),
    'text-style trigger tooltip keeps the full current name');
  assert.ok(textStyle.includes('? row.name'), 'text-style rows tooltip their full name');
  assert.ok(textStyle.includes("ribbon.current_text_style.invalid_name"),
    'disabled text-style rows word the reason');
  assert.ok(textStyle.includes('if (!row.current)'), 'selecting the current style sends nothing');
  assert.ok(textStyle.includes("t('ribbon.current_text_style.current', { style: view.current })"),
    'text-style trigger accessible name echoes the current style');
  assert.ok(textStyle.includes('findCommand(findText)'), 'Find text uses the real FIND builder');
  assert.ok(textStyle.includes('shell.canCommand(line)'), 'Find text asks shared admission');
  assert.ok(textStyle.includes('textHeightSetCommand(draft)'), 'height uses the real TEXTSIZE builder');
  assert.ok(textStyle.includes('onBlur={submitHeight}'), 'height commits on blur');
  assert.ok((textStyle.match(/event\.nativeEvent\.isComposing \|\| event\.keyCode === 229/g) ?? []).length >= 3,
    'menu, Find and height all guard IME composition');
  assert.ok(textStyle.includes("event.stopPropagation(); setFindText('')"),
    'Escape clears Find without also closing the ribbon menu');
  assert.ok(textStyle.includes("event.stopPropagation(); setHeightDraft(null)"),
    'Escape reverts the height draft without closing the ribbon menu');

  assert.ok(visualStyles.includes('title={reason(card)}'), 'disabled/pending cards tooltip their reason');
  assert.ok(visualStyles.includes('t(card.pendingKey'), 'pending cards word their missing capability');
  assert.ok(visualStyles.includes('shell.canCommand(card.command)'), 'live cards ask shared admission');
  assert.ok(visualStyles.includes('disabled={!isEnabled}'), 'disabled cards are really disabled');
  assert.ok(visualStyles.includes("if (!isEnabled || card.kind !== 'live') return;"),
    'pending cards never dispatch');
  assert.ok(visualStyles.includes('shell.runCommand(card.command)'), 'live cards send VSCURRENT');
  assert.ok(visualStyles.includes('triggerName} — ${t(\'view.gallery.visual_styles\')}'),
    'visual-style trigger tooltip keeps the full current name');
  assert.ok(visualStyles.includes('closeAndFocus();'), 'choosing a card restores trigger focus');
});

test('the current-colour combo echoes the host value and skips an unchanged COLOR', async () => {
  const component = await readModule('components/RibbonCurrentColor.tsx');
  assert.ok(component.includes('shell.status?.currentProperties'));
  assert.ok(component.includes('if (aci === null) return null;'));
  assert.ok(component.includes('currentColorValue(aci)'));
  assert.ok(component.includes('currentColorLabel(t, aci)'));
  assert.ok(component.includes("aria-label={`${t('ribbon.current_color')} ${label}`}"),
    'trigger accessible name carries the real current value');
  assert.ok(component.includes('aria-haspopup="dialog"'));
  assert.ok(component.includes('aria-expanded={open}'));
  assert.ok(component.includes('<ColorChooser'));
  assert.ok(component.includes('createPortal'));
  assert.ok(component.includes('colorPickIsCurrent(aci, picked)'),
    'picking the current colour is skipped');
  assert.ok(component.includes('currentColorCommand(picked)'));
  assert.ok(component.includes('void shell.submitCommand(command)'));
  assert.ok(component.includes('currentLinetypeCommand(event.target.value)'));
  assert.ok(component.includes('currentLineweightCommand(event.target.value)'));
  assert.ok(component.includes('linetypeOptions.map(option =>'));
  assert.ok(component.includes('lineweightOptions.map(option =>'));
  assert.ok(component.includes("t('ribbon.current_linetype.hint')"));
  assert.ok(component.includes("t('ribbon.current_lineweight.hint')"));
  assert.equal(component.includes('custom='), false, 'no free-form entry the COLOR grammar refuses');
  assert.equal(component.includes('invoke('), false);
});

test('the menubar, menu surface and tab context menu keep roles, focus and real dispatch', async () => {
  const menuBar = await readModule('components/RibbonMenuBar.tsx');
  const menuSurface = await readModule('components/RibbonMenuSurface.tsx');
  const views = await readModule('components/ribbon-menu-views.ts');
  const tabMenu = await readModule('components/RibbonTabContextMenu.tsx');

  for (const marker of [
    'role="menubar"',
    'role="menu"',
    'role="menuitem"',
    'aria-haspopup="menu"',
    'aria-expanded',
    'aria-disabled',
    'aria-activedescendant',
    'aria-checked={view.checked === undefined ? undefined : view.checked}',
    'aria-keyshortcuts={view.shortcut}',
    'tabIndex={-1}',
    "data-yacr-ribbon-menu=\"collapsed\"",
  ]) {
    assert.ok(menuBar.includes(marker) || menuSurface.includes(marker), `expected ${marker}`);
  }
  assert.ok(menuBar.includes("if (event.isComposing || event.keyCode === 229) return;"),
    'menubar menu owns IME keys');
  assert.ok(menuBar.includes("case 'Escape'"), 'Escape closes one level');
  assert.ok(menuBar.includes("case 'Tab'"), 'Tab closes the menu');
  assert.ok(menuBar.includes('focusTrigger(tabIndex)'), 'closing restores trigger focus');
  assert.ok(menuBar.includes("window.addEventListener('keydown', onKeyDown, true)"),
    'menu keys are captured before the shell');
  assert.ok(menuBar.includes('title={entry.label ?? t(entry.labelKey)}'),
    'menubar triggers tooltip their full name');
  assert.ok(menuBar.includes('runItem(shell, view.item)'), 'activation uses the band funnel');
  assert.ok(views.includes('itemEnabled(shell, row.item)'), 'enablement uses the shared helper');
  assert.equal(menuBar.includes('canCommand('), false, 'menubar does not re-derive admission');
  assert.ok(views.includes('label = view.label ?? t(view.labelKey)'),
    'row tooltip falls back to the full label for panels/captions');
  assert.ok(views.includes('if (!view.enabled) return unavailable(t, item, shell);'),
    'only an inoperable row words a refusal');
  assert.ok(views.includes('return hint === undefined ? label : `${label} — ${hint}`;'),
    'operable rows keep their full name plus their own hint');
  assert.ok(menuSurface.includes('title={rowTitle(t, shell, view)}'));
  assert.ok(menuSurface.includes('aria-haspopup={view.hasSubmenu ? \'menu\' : undefined}'));
  assert.ok(menuSurface.includes('aria-expanded={view.hasSubmenu ? expanded : undefined}'));

  assert.ok(tabMenu.includes("import { ContextMenu } from './ContextMenu.tsx'"));
  assert.ok(tabMenu.includes('openerRef.current = event.currentTarget'),
    'the right-clicked trigger is remembered');
  assert.ok(tabMenu.includes('restoreFocus === true'), 'keyboard dismissal asks for focus restoration');
  assert.ok(tabMenu.includes('openerRef.current?.focus?.({ preventScroll: true })'),
    'Escape/Tab returns focus to the ribbon trigger');
  assert.ok(tabMenu.includes("shell.canCommand('RIBBONCLOSE')"));
  assert.ok(tabMenu.includes('shell.setRibbonCollapsed(value => !value)'));
  assert.ok(tabMenu.includes('shell.runCommand(item.command)'));
});

test('target sources stay free of CJK, product copy, extra I/O, status writes and dev notes', async () => {
  const files = [
    'components/RibbonCurrentColor.tsx',
    'components/RibbonDimStyle.tsx',
    'components/RibbonLayerGallery.tsx',
    'components/RibbonTextStyle.tsx',
    'components/RibbonVisualStylesGallery.tsx',
    'components/RibbonMenuBar.tsx',
    'components/RibbonMenuSurface.tsx',
    'components/RibbonTabContextMenu.tsx',
    'components/ribbon-menu-views.ts',
    'ribbon/gallery.ts',
    'ribbon/visual-styles-gallery.ts',
    'ribbon/ribbon-tab-menu.ts',
    'ribbon/ribbon-menu.ts',
  ];
  for (const file of files) {
    const source = await readModule(file);
    const code = stripComments(source).replace(/data-yacr-[a-z-]+/g, 'data-attr');
    assert.equal(CJK.test(code), false, `${file}: hardcoded CJK`);
    assert.equal(PRODUCT.test(code), false, `${file}: product name in shipped copy`);
    assert.equal(IO.test(code), false, `${file}: direct I/O or storage`);
    assert.equal(STATUS_WRITE.test(code), false, `${file}: shell status write`);
    assert.equal(DEV_NOTE.test(code), false, `${file}: development note marker`);
    assert.equal(code.includes('setShell'), false, `${file}: shell state write`);
    assert.equal(code.includes('recordHistory'), false, `${file}: history write`);
  }
});

test('every catalog key used by the target modules exists in both locales with matching placeholders', async () => {
  const files = [
    'components/RibbonCurrentColor.tsx',
    'components/RibbonDimStyle.tsx',
    'components/RibbonLayerGallery.tsx',
    'components/RibbonTextStyle.tsx',
    'components/RibbonVisualStylesGallery.tsx',
    'components/RibbonMenuBar.tsx',
    'components/RibbonMenuSurface.tsx',
    'components/RibbonTabContextMenu.tsx',
    'components/ribbon-menu-views.ts',
    'ribbon/gallery.ts',
    'ribbon/visual-styles-gallery.ts',
    'ribbon/ribbon-tab-menu.ts',
    'ribbon/ribbon-menu.ts',
  ];
  const used = new Set();
  for (const file of files) {
    const code = stripComments(await readModule(file));
    for (const match of code.matchAll(/\bt\(\s*'([^']+)'/g)) used.add(match[1]);
    for (const match of code.matchAll(/\b(?:labelKey|hintKey|pendingKey)\s*[:=]\s*'([^']+)'/g)) used.add(match[1]);
    for (const match of code.matchAll(/\bPENDING_KEY\s*=\s*'([^']+)'/g)) used.add(match[1]);
  }
  for (const key of ['ribbon.expand', 'ribbon.collapse', 'ribbon.close']) used.add(key);
  assert.ok(used.has('ribbon.current_dim_style.current'));
  assert.ok(used.has('ribbon.current_text_style.current'));
  assert.ok(used.has('layers.gallery.current'));
  assert.ok(used.has('view.gallery.visual_styles.pending'));
  assert.ok(used.has('dim_style.error.invalid_name'));
  for (const key of used) {
    assert.match(key, /^(?:ribbon|layers|view\.gallery|dim_style|properties|host|command|color)\./,
      `unexpected catalog namespace for ${key}`);
    for (const [locale, catalog] of [['zh-CN', zh], ['en', en]]) {
      assert.equal(typeof catalog[key], 'string', `${locale} missing ${key}`);
      assert.ok(catalog[key].trim().length > 0, `${locale} empty ${key}`);
      assert.equal(PRODUCT.test(catalog[key]), false, `${locale} ${key}: product name`);
    }
    assert.deepEqual(placeholders(en[key]), placeholders(zh[key]), key);
  }
});

test('menu CSS stays scoped, ellipsizes long names and keeps >=22px touch targets', async () => {
  const css = await readCss();
  const targetClasses = [
    'ribbon-gallery',
    'ribbon-dstyle',
    'ribbon-tstyle',
    'ribbon-vstyle',
    'ribbon-color',
    'ribbon-props',
    'ribbon-menu',
    'ribbon-menubar',
  ];
  const targetClass = new RegExp(`\\.(?:${targetClasses.join('|')})(?=[_\\-\\[:.\\s,>]|$)`);
  for (const selector of selectorsOf(css)) {
    if (!targetClass.test(selector)) continue;
    assert.ok(
      selector.startsWith('.ribbon-')
      || selector.startsWith('.domain-menubar')
      || selector.startsWith(':root[data-domain='),
      `ribbon menu selector escaped its scope: ${selector}`,
    );
  }

  const galleryMenu = block(css, '\\.ribbon-gallery__menu');
  assert.match(galleryMenu, /position:\s*fixed/);
  assert.match(galleryMenu, /overflow-y:\s*auto/);
  assert.match(galleryMenu, /max-width:\s*calc\(100vw - 16px\)/);

  const menu = block(css, '\\.ribbon-menu');
  assert.match(menu, /position:\s*fixed/);
  assert.match(menu, /overflow-y:\s*auto/);
  assert.match(menu, /min-width:\s*min\(216px, calc\(100vw - 16px\)\)/,
    'a narrow window shrinks the menu instead of overflowing');
  assert.match(menu, /max-width:\s*min\(320px, calc\(100vw - 16px\)\)/);
  assert.match(menu, /max-height:\s*calc\(100vh - 16px\)/);
  assert.match(block(css, '\\.ribbon-vstyle__menu'), /grid-template-columns:\s*repeat\(2/);
  assert.match(block(css, '\\.ribbon-dstyle__menu'), /min-width:\s*min\(180px, calc\(100vw - 16px\)\)/);
  assert.match(block(css, '\\.ribbon-tstyle__menu'), /min-width:\s*min\(180px, calc\(100vw - 16px\)\)/);

  for (const selector of [
    '.ribbon-gallery__row',
    '.ribbon-gallery__manager',
    '.ribbon-menu__row',
    '.ribbon-vstyle__card',
    '.ribbon-gallery__trigger',
    '.ribbon-dstyle__trigger',
    '.ribbon-vstyle__trigger',
  ]) {
    const style = declarations(css, selector);
    const height = px(style['min-height'] ?? style.height);
    assert.ok(height >= 22, `${selector} touch target is ${height}px, expected >=22px`);
  }
  assert.ok(px(declarations(css, '.context-menu__item')['min-height']) >= 22,
    'shared context-menu rows stay >=22px');

  for (const selector of [
    '.ribbon-gallery__name',
    '.ribbon-gallery__row-name',
    '.ribbon-dstyle__name',
    '.ribbon-tstyle__name',
    '.ribbon-vstyle__name',
    '.ribbon-color__value',
    '.ribbon-menu__label',
    '.ribbon-menu__caption',
  ]) {
    const style = declarations(css, selector);
    assert.equal(style.overflow, 'hidden', `${selector} clips long names`);
    assert.equal(style['text-overflow'], 'ellipsis', `${selector} ellipsizes long names`);
    assert.equal(style['white-space'], 'nowrap', `${selector} keeps one line`);
  }
  assert.equal(declarations(css, '.ribbon-menubar__item')['text-overflow'], 'ellipsis',
    'menubar triggers ellipsize long names');
});
