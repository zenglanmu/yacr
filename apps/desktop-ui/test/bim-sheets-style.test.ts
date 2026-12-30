// BIM sheet/title panel style contracts: the shared SheetList and DrawingFields
// bodies render inside the BIM left dock (`.bim-dock__more-body`) as well as
// the mechanical Drawing tab, so the shared panel rules are scoped to both
// `:root[data-domain="mechanical"]` and `:root[data-domain="bim"]`. The
// concept Make2D panel keeps its own default-tray fields override.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readModule } from './helpers.ts';

function stripComments(css) {
  return css.replace(/\/\*[\s\S]*?\*\//g, '');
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

/** Every individual selector of the stylesheet's top-level style rules. */
function topLevelSelectors(css) {
  const text = stripComments(css);
  const out = [];
  let depth = 0;
  let quote = null;
  let start = 0;
  for (let index = 0; index < text.length; index += 1) {
    const char = text[index];
    if (quote !== null) {
      if (char === '\\') index += 1;
      else if (char === quote) quote = null;
      continue;
    }
    if (char === '"' || char === "'") {
      quote = char;
      continue;
    }
    if (char === '{') {
      if (depth === 0) {
        const head = text.slice(start, index).trim();
        if (head !== '' && !head.startsWith('@')) {
          for (const selector of splitSelectors(head)) out.push(selector);
        }
      }
      depth += 1;
    } else if (char === '}') {
      depth -= 1;
      if (depth === 0) start = index + 1;
    }
  }
  return out;
}

const SCOPE_MECHANICAL = ':root[data-domain="mechanical"] ';
const SCOPE_BIM = ':root[data-domain="bim"] ';
// The concept Make2D panel renders `drawing-fields__field` inside its own
// default tray; that override belongs to concept and is not a shared panel rule.
const CONCEPT_MAKE2D_OVERRIDE = '.concept-tray--default .drawing-fields__field';

function sharedPanelSelectors(css) {
  return topLevelSelectors(css).filter(selector =>
    selector.includes('.drawing-sheet') || selector.includes('.drawing-fields'),
  );
}

test('every shared drawing sheet and title panel rule is scoped to mechanical and BIM', async () => {
  const css = await readModule('style.css');
  const selectors = sharedPanelSelectors(css).filter(selector => selector !== CONCEPT_MAKE2D_OVERRIDE);
  assert.ok(selectors.length >= 50, `expected the shared panel rules, found ${selectors.length}`);
  for (const selector of selectors) {
    assert.ok(
      selector.startsWith(SCOPE_MECHANICAL) || selector.startsWith(SCOPE_BIM),
      `shared drawing selector escaped the mechanical/BIM scope: ${selector}`,
    );
  }
});

test('the BIM scope covers the sheet list, format row and title/dimension fields', async () => {
  const css = await readModule('style.css');
  const selectors = topLevelSelectors(css);
  const keys = [
    '.drawing-sheets__row',
    '.drawing-sheets__select',
    '.drawing-sheets__format',
    '.drawing-sheets__new',
    '.drawing-sheets__action',
    '.drawing-sheets__editor input',
    '.drawing-sheets__confirm .concept-panel__hint',
    '.drawing-sheet-format',
    '.drawing-sheet-format__label',
    '.drawing-sheet-format__apply',
    '.drawing-sheet-format__apply input',
    '.drawing-sheet-format__button',
    '.drawing-sheet-format__button.is-active',
    '.drawing-sheet-format__current',
    '.drawing-fields',
    '.drawing-fields__field',
    '.drawing-fields__row input',
    '.drawing-fields__coords',
    '.drawing-fields__coord input',
  ];
  for (const selector of keys) {
    for (const [domain, scope] of [['mechanical', SCOPE_MECHANICAL], ['bim', SCOPE_BIM]]) {
      assert.ok(
        selectors.includes(`${scope}${selector}`),
        `${selector} is missing from the ${domain} scope`,
      );
    }
  }
});

test('the drawing format row never leaks into the concept or drafting profiles', async () => {
  const css = await readModule('style.css');
  for (const selector of topLevelSelectors(css)) {
    if (!selector.includes('.drawing-sheet-format')) continue;
    assert.ok(
      selector.startsWith(SCOPE_MECHANICAL) || selector.startsWith(SCOPE_BIM),
      `format row selector escaped mechanical/BIM: ${selector}`,
    );
  }
  assert.equal(
    /\[data-domain="(?:cad2d|concept)"\][^{]*\.drawing-(?:sheet|fields)/.test(stripComments(css)),
    false,
    'no drawing sheet/fields rule is keyed to the drafting or concept profile',
  );
});

test('the shared panel stylesheet stays free of product names and external assets', async () => {
  const css = await readModule('style.css');
  const start = css.indexOf('/* Shared drawing sheet/title panels');
  const end = css.indexOf(':root[data-domain="mechanical"] .drawing-detail__rect');
  assert.ok(start >= 0 && end > start, 'the shared drawing panel block is delimited');
  const block = css.slice(start, end);
  assert.equal(
    /(?:Autodesk|Revit|RVT|AutoCAD|SolidWorks|SketchUp|Trimble|Inventor)/i.test(block),
    false,
    'no product name in the shared panel styles',
  );
  assert.equal(/https?:\/\//.test(block), false, 'no external URL');
  assert.equal(/url\(/.test(block), false, 'no external image or font asset');
  assert.equal(/@import/.test(block), false, 'no imported stylesheet');
});

test('the concept Make2D fields override stays on the default tray', async () => {
  const css = await readModule('style.css');
  assert.ok(
    topLevelSelectors(css).includes(CONCEPT_MAKE2D_OVERRIDE),
    'concept Make2D keeps its own drawing-fields__field override',
  );
});
