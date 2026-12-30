// BIM ribbon glyph states: the color palette is carried by the glyph itself,
// so a disabled row has to flatten it in CSS. The same stylesheet keeps the
// colored glyphs on the 2026 reference scale — 32px large tiles, 16px small
// rows — while the shared `RibbonButton` keeps its 26px default for the other
// profiles (the BIM scope overrides the box in CSS).
import test from 'node:test';
import assert from 'node:assert/strict';
import { readModule } from './helpers.ts';

const CSS = 'domains/bim/ribbon.css';

function stripComments(css) {
  return css.replace(/\/\*[\s\S]*?\*\//g, '');
}

function rules(css) {
  const text = stripComments(css);
  const out = [];
  for (const chunk of text.split('}')) {
    const open = chunk.indexOf('{');
    if (open === -1) continue;
    const selector = chunk.slice(0, open).trim();
    if (selector === '') continue;
    out.push({ selector, body: chunk.slice(open + 1) });
  }
  return out;
}

function ruleContaining(css, fragment) {
  const found = rules(css).find(rule => rule.selector.includes(fragment));
  assert.ok(found, `missing rule containing: ${fragment}`);
  return found;
}

// Split a selector list on top-level commas only: a comma inside `:has(...)`
// or an attribute value stays part of its selector.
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

test('the BIM color glyph sizes are 32px on large tiles and 16px on small rows', async () => {
  const css = await readModule(CSS);
  const large = ruleContaining(css, '.ribbon-panel__group.is-large .ribbon-button .icon');
  assert.ok(large.body.includes('width: 32px;'));
  assert.ok(large.body.includes('height: 32px;'));
  assert.ok(large.selector.includes(':root[data-domain="bim"]'), 'the 32px override stays BIM-scoped');
  const small = ruleContaining(css, '.ribbon-panel__group.is-small .ribbon-button .icon');
  assert.ok(small.body.includes('width: 16px;'));
  assert.ok(small.body.includes('height: 16px;'));

  const button = await readModule('components/primitives.tsx');
  assert.ok(button.includes('<Icon name={icon} size={26} />'), 'the shared RibbonButton keeps its 26px default for other domains');
});

test('disabled ribbon color glyphs are flattened to grey without touching live icons', async () => {
  const css = await readModule(CSS);
  const rule = ruleContaining(css, '.ribbon-button:disabled .icon:has(');
  assert.ok(rule.body.includes('filter: grayscale(1);'));
  assert.ok(rule.body.includes('opacity: .45;'));

  const selectors = splitSelectors(rule.selector);
  assert.ok(selectors.some(selector => selector.includes('.ribbon-button:disabled')));
  assert.ok(selectors.some(selector => selector.includes('.ribbon-button[aria-disabled="true"]')));
  assert.ok(selectors.some(selector => selector.includes('.ribbon-menu-item.is-disabled')));
  // Only disabled states select color glyphs, never a live or monochrome icon.
  for (const selector of selectors) {
    assert.ok(
      selector.includes(':disabled') || selector.includes('[aria-disabled="true"]') || selector.includes('.is-disabled'),
      `disabled state required: ${selector}`,
    );
    assert.ok(selector.includes('.icon:has('), `only color glyphs are flattened: ${selector}`);
  }
  assert.ok(rule.selector.includes('[fill^="#"]'));
  assert.ok(rule.selector.includes('[stroke^="#"]'));

  // The renderer exposes both the disabled attribute and aria-disabled on the
  // ribbon button that carries these glyphs.
  const button = await readModule('components/primitives.tsx');
  assert.ok(button.includes('disabled={disabled}'));
  assert.ok(button.includes('aria-disabled={disabled || undefined}'));
});
