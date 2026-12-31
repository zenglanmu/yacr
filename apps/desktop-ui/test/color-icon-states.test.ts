// Contracts for the shared chrome icons' state treatment.
//
// Every shared glyph now paints its own fills and strokes, so a button's
// `color` no longer reaches the artwork. The stylesheet therefore talks to the
// glyph directly: disabled glyphs flatten and dim, hover lifts brightness and
// saturation, a press settles the glyph, and selected/toggled/open glyphs keep
// an accent halo that survives a disabled control. These tests pin the rule
// set, its coverage of the real chrome selectors, and the limits of the
// treatment (no new colours, no box changes, no external assets, no product
// copy).
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCss, readModule } from './helpers.ts';

const BEGIN = '/* Color-icon state rules (begin)';
const END = '/* Color-icon state rules (end) */';
const COLOR_GLYPH = '.icon:has([fill^="#"], [stroke^="#"])';

function stripComments(css) {
  return css.replace(/\/\*[\s\S]*?\*\//g, '');
}

function rules(text) {
  const out = [];
  for (const chunk of stripComments(text).split('}')) {
    const open = chunk.indexOf('{');
    if (open === -1) continue;
    const selector = chunk.slice(0, open).trim();
    if (selector === '') continue;
    out.push({ selector, body: chunk.slice(open + 1) });
  }
  return out;
}

function splitSelectors(selectorList) {
  const out = [];
  let depth = 0;
  let quote = null;
  let start = 0;
  for (let index = 0; index < selectorList.length; index += 1) {
    const char = selectorList[index];
    if (quote !== null) {
      if (char === '\\') index += 1;
      else if (char === quote) quote = null;
      continue;
    }
    if (char === '"' || char === "'") quote = char;
    else if (char === '(' || char === '[') depth += 1;
    else if (char === ')' || char === ']') depth -= 1;
    else if (char === ',' && depth === 0) {
      out.push(selectorList.slice(start, index).trim());
      start = index + 1;
    }
  }
  out.push(selectorList.slice(start).trim());
  return out.filter(selector => selector !== '');
}

function stateBlock(css) {
  const start = css.indexOf(BEGIN);
  const end = css.indexOf(END);
  assert.ok(start >= 0, 'the shared color-icon state block starts');
  assert.ok(end > start, 'the shared color-icon state block ends');
  return css.slice(start, end + END.length);
}

function ruleWith(block, declaration) {
  const found = rules(block).find(rule => rule.body.includes(declaration));
  assert.ok(found, `missing state rule with: ${declaration}`);
  return found;
}

test('the shared state block exists and every rule is state-gated and color-glyph-only', async () => {
  const css = await readCss();
  const block = stateBlock(css);
  const parsed = rules(block);
  assert.ok(parsed.length >= 6, 'hover, disabled, compensation, selected, press and selected+disabled rules exist');

  const stateToken = /(:disabled|\[aria-disabled="true"\]|\.is-disabled|:hover|:active|\.is-active|\.is-on|\.is-selected|\.ui-icon-button--active|\[aria-pressed="true"\]|\[aria-checked="true"\]|\[aria-selected="true"\]|\[aria-expanded="true"\])/;
  for (const rule of parsed) {
    const selectors = splitSelectors(rule.selector);
    assert.ok(selectors.length > 0);
    for (const selector of selectors) {
      assert.ok(selector.endsWith(COLOR_GLYPH), `selector targets the explicit-paint glyph: ${selector}`);
      assert.match(selector, stateToken, `selector is state-gated: ${selector}`);
    }
  }
});

test('disabled color glyphs dim and flatten across buttons, QAT, status bar, rail and menus', async () => {
  const css = await readCss();
  const block = stateBlock(css);
  const disabled = ruleWith(block, 'opacity: .45;');
  assert.ok(disabled.body.includes('filter: grayscale(.35);'));
  const selectors = splitSelectors(disabled.selector);
  for (const fragment of [
    '.ui-button:disabled',
    '.ui-button[aria-disabled="true"]',
    '.ui-icon-button:disabled',
    '.ui-icon-button[aria-disabled="true"]',
    '.ribbon-button:disabled',
    '.ribbon-button[aria-disabled="true"]',
    '.ribbon-button.is-disabled',
    '.navrail__button:disabled',
    '.navrail__button[aria-disabled="true"]',
    '.ribbon-menu__row.is-disabled',
    '.ribbon-menu__row[aria-disabled="true"]',
    '.ribbon-menu-item.is-disabled',
    '.ribbon-menu-item:disabled',
    '.context-menu__item.is-disabled',
    '.context-menu__item[aria-disabled="true"]',
    '.layout-tab.is-disabled',
    '.layout-tab:disabled',
    '.status-toggle.is-disabled',
    '.status-toggle:disabled',
    'button:disabled',
    'button[aria-disabled="true"]',
  ]) {
    assert.ok(selectors.some(selector => selector.startsWith(fragment)), `disabled rule covers ${fragment}`);
  }
  // QAT and the status-bar icon buttons are shared `IconButton`s, so the
  // `.ui-button`/`.ui-icon-button` selectors above are what reaches them.
  const primitives = await readModule('components/primitives.tsx');
  assert.ok(primitives.includes("className=\"ui-icon-button\""));
  assert.ok(primitives.includes("'ui-button'"));
  assert.ok(primitives.includes("disabled={disabled}"));
  assert.ok(primitives.includes('aria-disabled={disabled || undefined}'));
});

test('hover and press feedback target the glyph without touching box metrics', async () => {
  const css = await readCss();
  const block = stateBlock(css);
  const hover = ruleWith(block, 'filter: brightness(1.1) saturate(1.08);');
  const hoverSelectors = splitSelectors(hover.selector);
  for (const fragment of [
    '.ui-button:hover',
    '.ribbon-button:hover',
    '.navrail__button:hover',
    '.navdock__toggle:hover',
    '.ribbon-menu__row:hover',
    '.ribbon-menu-item:hover',
    '.context-menu__item:hover',
    '.layout-tab:hover',
    '.status-toggle:hover',
    'button:hover',
  ]) {
    assert.ok(hoverSelectors.some(selector => selector.startsWith(fragment)), `hover rule covers ${fragment}`);
  }

  const press = ruleWith(block, 'transform: scale(.94);');
  assert.ok(press.body.includes('filter: brightness(.9) saturate(1.06);'));
  const pressSelectors = splitSelectors(press.selector);
  for (const fragment of [
    '.ui-button:active',
    '.ribbon-button:active',
    '.navrail__button:active',
    '.navdock__toggle:active',
    '.ribbon-menu__row:active',
    '.ribbon-menu-item:active',
    '.context-menu__item:active',
    '.layout-tab:active',
    'button:active',
  ]) {
    assert.ok(pressSelectors.some(selector => selector.startsWith(fragment)), `press rule covers ${fragment}`);
  }
  assert.ok(pressSelectors.every(selector => selector.includes(':not(:disabled)') || selector.includes(':not([aria-disabled="true"])') || selector.startsWith('.navdock__toggle') || selector.startsWith('.ribbon-menu__row')),
    'press never paints a disabled control');

  for (const rule of [hover, press]) {
    assert.equal(/\b(?:width|height|padding|margin|background|border|color)\s*:/.test(rule.body), false,
      'icon state feedback leaves the button box and its ink alone');
  }
});

test('selected, toggled and open glyphs keep an accent halo and stay readable when disabled', async () => {
  const css = await readCss();
  const block = stateBlock(css);
  const active = ruleWith(block, 'drop-shadow(0 0 1px var(--focus))');
  assert.ok(active.body.includes('saturate(1.12)'));
  const activeSelectors = splitSelectors(active.selector);
  for (const fragment of [
    '.ui-button.is-active',
    '.ui-button.is-on',
    '.ui-button[aria-pressed="true"]',
    '.ui-button[aria-checked="true"]',
    '.ui-icon-button--active',
    '.ribbon-button.is-active',
    '.ribbon-button[aria-pressed="true"]',
    '.navrail__button.is-on',
    '.navrail__button[aria-pressed="true"]',
    '.ribbon-menu__row.is-active',
    '.ribbon-menu__row[aria-checked="true"]',
    '.ribbon-menu__row[aria-expanded="true"]',
    '.context-menu__item.is-active',
    '.context-menu__item[aria-checked="true"]',
    '.layout-tab.is-active',
    '.status-toggle.is-on',
    'button.is-active',
    'button.is-selected',
    'button[aria-pressed="true"]',
    'button[aria-checked="true"]',
    'button[aria-selected="true"]',
    'button[aria-expanded="true"]',
  ]) {
    assert.ok(activeSelectors.some(selector => selector.startsWith(fragment)), `selected rule covers ${fragment}`);
  }

  const both = ruleWith(block, 'opacity: .65;');
  assert.ok(both.body.includes('grayscale(.15)'));
  assert.ok(both.body.includes('drop-shadow(0 0 1px var(--focus))'));
  const bothSelectors = splitSelectors(both.selector);
  for (const fragment of [
    '.ui-button.is-active:disabled',
    '.ui-button.is-on[aria-disabled="true"]',
    '.ui-button[aria-pressed="true"]:disabled',
    '.ui-button[aria-checked="true"][aria-disabled="true"]',
    '.ui-icon-button--active:disabled',
    '.ribbon-button.is-active:disabled',
    '.ribbon-button[aria-pressed="true"][aria-disabled="true"]',
    '.navrail__button.is-on:disabled',
    '.ribbon-menu__row.is-active.is-disabled',
    '.context-menu__item.is-active[aria-disabled="true"]',
    '.layout-tab.is-active.is-disabled',
    '.status-toggle.is-on:disabled',
    'button.is-active:disabled',
    'button[aria-pressed="true"]:disabled',
    'button[aria-checked="true"][aria-disabled="true"]',
    'button[aria-selected="true"]:disabled',
  ]) {
    assert.ok(bothSelectors.some(selector => selector.startsWith(fragment)), `selected+disabled rule covers ${fragment}`);
  }
  for (const selector of bothSelectors) {
    assert.ok(
      selector.includes(':disabled') || selector.includes('[aria-disabled="true"]') || selector.includes('.is-disabled'),
      `selected+disabled selector carries a disabled state: ${selector}`,
    );
    assert.ok(
      /(?:\.is-active|\.is-on|\.is-selected|--active|aria-pressed="true"|aria-checked="true"|aria-selected="true")/.test(selector),
      `selected+disabled selector carries a selected state: ${selector}`,
    );
  }

  // Cascade order inside the block: disabled beats hover, selected beats
  // disabled, press beats selected, and the combined rule wins over both.
  const hoverAt = block.indexOf('filter: brightness(1.1)');
  const disabledAt = block.indexOf('opacity: .45;');
  const selectedAt = block.indexOf('saturate(1.12)');
  const pressAt = block.indexOf('transform: scale(.94);');
  const bothAt = block.indexOf('opacity: .65;');
  assert.ok(hoverAt >= 0 && disabledAt > hoverAt, 'disabled is declared after hover');
  assert.ok(selectedAt > disabledAt, 'selected is declared after disabled');
  assert.ok(pressAt > selectedAt, 'press is declared after selected');
  assert.ok(bothAt > pressAt, 'selected+disabled is declared last');
});

test('the state treatment adds no colour, no external resource and no product copy', async () => {
  const css = await readCss();
  const block = stateBlock(css);
  assert.equal(/#[0-9a-fA-F]{3,8}\b/.test(block), false, 'no literal colour values');
  assert.equal(/\b(?:rgb|rgba|hsl|hsla)\s*\(/.test(block), false, 'no colour functions');
  assert.equal(/url\s*\(|https?:|data:|<img\b/i.test(block), false, 'no external asset');
  const variables = new Set([...block.matchAll(/var\((--[a-z0-9-]+)\)/g)].map(match => match[1]));
  assert.ok(variables.size > 0, 'the halo uses an existing theme token');
  const outside = css.replace(block, '');
  for (const name of variables) {
    assert.match(outside, new RegExp(`${name}\\s*:`), `${name} is defined by the theme tokens`);
  }
  const productNames = [['Auto', 'CAD'].join(''), ['Rev', 'it'].join(''), ['Solid', 'Works'].join('')];
  for (const name of productNames) {
    assert.equal(block.toLowerCase().includes(name.toLowerCase()), false, 'the state block names no product');
  }
});

test('the shared components expose the attributes the state selectors match', async () => {
  const navrail = await readModule('components/NavRail.tsx');
  assert.ok(navrail.includes('className="navrail__button"'));
  assert.ok(navrail.includes('disabled={!enabled}'));
  assert.ok(navrail.includes("open ? 'is-on' : ''"));
  assert.ok(navrail.includes('aria-pressed={open}'));

  const ribbon = await readModule('components/RibbonMenuSurface.tsx');
  assert.ok(ribbon.includes("'ribbon-menu__row'"));
  assert.ok(ribbon.includes("aria-checked={view.checked === undefined ? undefined : view.checked}"));
  assert.ok(ribbon.includes("aria-disabled={view.enabled ? undefined : 'true'}"));
  assert.ok(ribbon.includes("index === activeIndex ? 'is-active' : ''"));

  const contextMenu = await readModule('components/ContextMenu.tsx');
  assert.ok(contextMenu.includes("'context-menu__item'"));
  assert.ok(contextMenu.includes("aria-disabled={disabled ? 'true' : undefined}"));
  assert.ok(contextMenu.includes("aria-checked={item.checked === undefined ? undefined : item.checked}"));
  assert.ok(contextMenu.includes("index === activeIndex ? 'is-active' : ''"));

  const layoutTabs = await readModule('components/LayoutTabs.tsx');
  assert.ok(layoutTabs.includes("'layout-tab'"));
  assert.ok(layoutTabs.includes('disabled={disabled}'));
  assert.ok(layoutTabs.includes('aria-selected={tab.active}'));
  assert.ok(layoutTabs.includes("tab.active ? 'is-active' : ''"));

  const primitives = await readModule('components/primitives.tsx');
  assert.ok(primitives.includes("className={['ribbon-button'"));
  assert.ok(primitives.includes("active || (toggle && pressed) ? 'is-active' : ''"));
  assert.ok(primitives.includes('aria-pressed={isToggle ? pressed : undefined}'));
  assert.ok(primitives.includes("aria-pressed={toggle ? pressed : undefined}"));
  assert.ok(primitives.includes('aria-disabled={disabled || undefined}'));
});

test('the busy layer grid does not stack the shared icon dimming twice', async () => {
  const layers = await readModule('layers-palette.css');
  assert.ok(layers.includes(
    '.layers.is-busy .layers__eye .icon:has([fill^="#"]),\n'
    + '.layers.is-busy .layers__eye .icon:has([stroke^="#"]),\n'
    + '.layers.is-busy .layers__flag .icon:has([fill^="#"]),\n'
    + '.layers.is-busy .layers__flag .icon:has([stroke^="#"]) { opacity: 1; }',
  ), 'busy controls keep the shared glyph dimming from stacking a second time');
});
