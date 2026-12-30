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

/** Parsed declarations of every top-level rule that lists `selector`. */
function declarationsFor(css, selector) {
  const text = stripComments(css);
  const out = [];
  let depth = 0;
  let quote = null;
  let start = 0;
  let head = '';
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
        head = text.slice(start, index).trim();
      }
      depth += 1;
    } else if (char === '}') {
      depth -= 1;
      if (depth === 0) {
        if (head !== '' && !head.startsWith('@') && splitSelectors(head).includes(selector)) {
          const body = text.slice(text.indexOf('{', start) + 1, index);
          const declarations = {};
          for (const part of body.split(';')) {
            const colon = part.indexOf(':');
            if (colon < 0) continue;
            declarations[part.slice(0, colon).trim()] = part.slice(colon + 1).trim();
          }
          out.push(declarations);
        }
        start = index + 1;
        head = '';
      }
    }
  }
  return out;
}

function singleRule(css, selector) {
  const rules = declarationsFor(css, selector);
  assert.equal(rules.length, 1, `expected exactly one rule for ${selector}, found ${rules.length}`);
  return rules[0];
}

const px = value => Number.parseFloat(value ?? '0');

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
    '.drawing-sheets__toolbar',
    '.drawing-sheets__toolbar .sw-tree__count',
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
    '.drawing-sheet-format__grid',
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

test('the format row label and checkbox never stack vertically in either profile', async () => {
  const css = await readModule('style.css');
  for (const [domain, scope] of [['mechanical', SCOPE_MECHANICAL], ['bim', SCOPE_BIM]]) {
    const row = singleRule(css, `${scope}.drawing-sheet-format`);
    assert.equal(row.display, 'flex', `format row is flex in ${domain}`);
    assert.equal(row['flex-wrap'], 'wrap', `format row wraps its groups in ${domain}`);
    assert.equal(row['min-width'], '0', `format row can shrink in ${domain}`);

    const label = singleRule(css, `${scope}.drawing-sheet-format__label`);
    assert.equal(label['white-space'], 'nowrap', `format label stays on one line in ${domain}`);
    assert.equal(label['flex'], '0 0 auto', `format label does not shrink in ${domain}`);

    const apply = singleRule(css, `${scope}.drawing-sheet-format__apply`);
    assert.equal(apply['white-space'], 'nowrap', `apply-all label stays on one line in ${domain}`);
    assert.equal(apply['flex'], '0 0 auto', `apply-all label does not shrink in ${domain}`);

    const current = singleRule(css, `${scope}.drawing-sheet-format__current`);
    assert.equal(current['white-space'], 'nowrap', `current-format sentence stays on one line in ${domain}`);
  }
});

test('the ten format buttons use a five-column grid with readable touch targets', async () => {
  const css = await readModule('style.css');
  for (const [domain, scope] of [['mechanical', SCOPE_MECHANICAL], ['bim', SCOPE_BIM]]) {
    const grid = singleRule(css, `${scope}.drawing-sheet-format__grid`);
    assert.equal(grid.display, 'grid', `format buttons are a grid in ${domain}`);
    assert.equal(
      grid['grid-template-columns'],
      'repeat(5, minmax(0, 1fr))',
      `format buttons form two rows of five in ${domain}`,
    );
    assert.equal(grid['flex'], '1 0 100%', `button grid takes its own line in ${domain}`);
    assert.equal(grid['min-width'], '0', `button grid can shrink in ${domain}`);

    const button = singleRule(css, `${scope}.drawing-sheet-format__button`);
    assert.equal(button['min-width'], '0', `format button may shrink to its column in ${domain}`);
    assert.equal(button['white-space'], 'nowrap', `format button text stays on one line in ${domain}`);
    assert.equal(button.overflow, 'hidden', `format button text cannot spill in ${domain}`);
    assert.ok(px(button['min-height']) >= 22, `format button min-height >= 22px in ${domain}`);
    assert.ok(px(button.height) >= 22, `format button height >= 22px in ${domain}`);
  }
});

test('the sheet toolbar and row actions do not squeeze or wrap in either profile', async () => {
  const css = await readModule('style.css');
  for (const [domain, scope] of [['mechanical', SCOPE_MECHANICAL], ['bim', SCOPE_BIM]]) {
    const toolbar = singleRule(css, `${scope}.drawing-sheets__toolbar`);
    assert.equal(toolbar.display, 'flex', `sheet toolbar is a row in ${domain}`);
    assert.equal(toolbar['flex-wrap'], 'nowrap', `sheet toolbar keeps its controls on one line in ${domain}`);
    assert.equal(toolbar['min-width'], '0', `sheet toolbar can shrink in ${domain}`);

    const count = singleRule(css, `${scope}.drawing-sheets__toolbar .sw-tree__count`);
    assert.equal(count['white-space'], 'nowrap', `sheet count stays on one line in ${domain}`);
    assert.equal(count.overflow, 'hidden', `sheet count truncates instead of wrapping in ${domain}`);
    assert.equal(count['text-overflow'], 'ellipsis', `sheet count is ellipsized in ${domain}`);
    assert.equal(count['min-width'], '0', `sheet count can shrink in ${domain}`);

    const select = singleRule(css, `${scope}.drawing-sheets__format`);
    assert.equal(select['flex'], '0 0 auto', `format select keeps its width in ${domain}`);

    const newButton = singleRule(css, `${scope}.drawing-sheets__new`);
    assert.equal(newButton['flex'], '0 0 auto', `new-sheet button keeps its size in ${domain}`);
    assert.ok(px(newButton.width) >= 22, `new-sheet button width >= 22px in ${domain}`);
    assert.ok(px(newButton.height) >= 22, `new-sheet button height >= 22px in ${domain}`);

    const line = singleRule(css, `${scope}.drawing-sheets__line`);
    assert.equal(line['min-width'], '0', `sheet row line may shrink in ${domain}`);

    const actions = singleRule(css, `${scope}.drawing-sheets__actions`);
    assert.equal(actions['flex'], '0 0 auto', `row actions keep their width in ${domain}`);

    const action = singleRule(css, `${scope}.drawing-sheets__action`);
    assert.equal(action['flex'], '0 0 auto', `each row action keeps its size in ${domain}`);
    assert.ok(px(action.width) >= 22, `row action width >= 22px in ${domain}`);
    assert.ok(px(action.height) >= 22, `row action height >= 22px in ${domain}`);
    assert.ok(px(action['min-width']) >= 22, `row action min-width >= 22px in ${domain}`);
  }
});
