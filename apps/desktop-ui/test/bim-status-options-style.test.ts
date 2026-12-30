// BIM status bar + options bar style contract.
//
// The values pinned here are the measurements of the 2026 help "Status Bar"
// and "Options Bar" screenshots (used only as a visual reference; no official
// bitmap is shipped): a 24px status row on #f5f5f5 over a #c4c4c4 hairline,
// 12px #3c3c3c ink with #666666 readouts, 16px command glyphs in 20px cells,
// the pale-blue #ddeef6 hover wash, a 22px/11px workset chooser, and a 26px
// options band with 20px white controls on a #c9c9c9 edge and the #eaefe3
// contextual wash.
//
// Scope is part of the contract: `domain-statusbar.css` is the BIM-only
// `statusBar` slot renderer (only the BIM profile registers that slot; the
// drafting `StatusBar` never receives these classes), so every selector must
// stay under `.domain-statusbar`. `options-bar.css` is stricter still: every
// selector carries `:root[data-domain="bim"]`, so the drafting and mechanical
// chrome cannot inherit any of it.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readModule } from './helpers.ts';

const STATUS_CSS = 'components/domain-statusbar.css';
const OPTIONS_CSS = 'domains/bim/options-bar.css';
const BIM = ':root[data-domain="bim"]';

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

function rules(css) {
  const text = stripComments(css);
  const out = [];
  for (const chunk of text.split('}')) {
    const open = chunk.indexOf('{');
    if (open === -1) continue;
    const selectorList = chunk.slice(0, open).replace(/\s+/g, ' ').trim();
    if (selectorList === '') continue;
    for (const selector of splitSelectors(selectorList)) {
      out.push({ selector, body: chunk.slice(open + 1) });
    }
  }
  return out;
}

function rule(css, selector) {
  const needle = selector.replace(/\s+/g, ' ').trim();
  const found = rules(css).filter(entry => entry.selector === needle);
  assert.ok(found.length > 0, `missing rule: ${selector}`);
  // One selector can be named in a grouped rule and refined by a later rule
  // with the same selector (the shared 20px chip declarations come from the
  // grouped error/notice/progress rule, while the per-tone ink lives in the
  // standalone rule). The contract asserts the effective cascade, so every
  // matching rule body is merged in source order instead of stopping at the
  // first match.
  return found.map(entry => entry.body).join('\n');
}

function hasRule(css, selector) {
  const needle = selector.replace(/\s+/g, ' ').trim();
  return rules(css).some(entry => entry.selector === needle);
}

function declares(body, declaration) {
  assert.ok(body.includes(declaration), `missing declaration: ${declaration}`);
}

function lineCount(text) {
  return text.split('\n').length;
}

test('the status bar sheet stays inside the component own block', async () => {
  const css = await readModule(STATUS_CSS);
  const all = rules(css);
  assert.ok(all.length > 0, 'the status bar sheet styles at least one rule');
  for (const entry of all) {
    assert.match(
      entry.selector,
      /^\.domain-statusbar(?![-a-z0-9])/,
      `${entry.selector} must stay scoped to the domain-statusbar block`,
    );
  }
  // None of the drafting bar's classes or global resets are touched.
  for (const selector of all.map(entry => entry.selector)) {
    assert.equal(/(^|[\s,])\.statusbar(?!__|--)/.test(selector), false, `${selector} leaks to the drafting bar`);
    assert.equal(/^(\*|body|html|button|select|:root)/.test(selector), false, `${selector} is global`);
  }
});

test('the status bar geometry and ink follow the 2026 reference', async () => {
  const css = await readModule(STATUS_CSS);
  const bar = rule(css, '.domain-statusbar');
  declares(bar, 'height: 24px;');
  declares(bar, 'padding: 0 8px;');
  declares(bar, 'gap: 8px;');
  declares(bar, 'background: #f5f5f5;');
  declares(bar, 'border-top: 1px solid #c4c4c4;');
  declares(bar, 'color: #3c3c3c;');
  declares(bar, 'font-size: 12px;');
  declares(bar, 'line-height: 1;');

  const group = rule(css, '.domain-statusbar__group');
  declares(group, 'gap: 8px;');
  declares(rule(css, '.domain-statusbar__group--end'), 'gap: 2px;');
  declares(rule(css, '.domain-statusbar__hint'), 'color: #3c3c3c;');
  const readout = rule(css, '.domain-statusbar__readout');
  declares(readout, 'color: #666666;');
  declares(readout, 'font-variant-numeric: tabular-nums;');
});

test('the status bar commands use the 20px cell, 16px glyph and pale-blue states', async () => {
  const css = await readModule(STATUS_CSS);
  const item = rule(css, '.domain-statusbar__item');
  declares(item, 'height: 20px;');
  declares(item, 'gap: 4px;');
  declares(item, 'padding: 0 5px;');
  declares(item, 'font-size: 12px;');
  declares(item, 'color: #3c3c3c;');
  declares(item, 'border: 0;');
  declares(item, 'background: transparent;');

  const icon = rule(css, '.domain-statusbar__item .icon');
  declares(icon, 'width: 16px;');
  declares(icon, 'height: 16px;');

  const hover = rule(css, '.domain-statusbar__item:hover:not(:disabled)');
  declares(hover, 'background: #ddeef6;');
  declares(hover, 'color: #1a1a1a;');
  declares(rule(css, '.domain-statusbar__item:active:not(:disabled)'), 'background: #d3e2ef;');
  declares(rule(css, '.domain-statusbar__item:focus-visible'), 'outline: 1px solid var(--focus);');
  const disabled = rule(css, '.domain-statusbar__item:disabled');
  declares(disabled, 'color: #a6a6a6;');
  declares(disabled, 'cursor: default;');
});

test('the workset chooser is a compact 22px text-like select', async () => {
  const css = await readModule(STATUS_CSS);
  for (const selector of ['.domain-statusbar__workset-select', '.domain-statusbar select']) {
    const select = rule(css, selector);
    declares(select, 'height: 22px;');
    declares(select, 'font-size: 11px;');
    declares(select, 'border: 1px solid transparent;');
    declares(select, 'background: transparent;');
    declares(select, 'color: #3c3c3c;');
    declares(rule(css, `${selector}:hover:not(:disabled)`), 'background: #ddeef6;');
    declares(rule(css, `${selector}:hover:not(:disabled)`), 'border-color: #b9c8d9;');
    declares(rule(css, `${selector}:focus-visible`), 'outline: 1px solid var(--focus);');
    declares(rule(css, `${selector}:disabled`), 'color: #a6a6a6;');
  }
});

test('error, notice and progress share the 20px chip at the 12px text scale', async () => {
  const css = await readModule(STATUS_CSS);
  for (const selector of [
    '.domain-statusbar__error',
    '.domain-statusbar__notice',
    '.domain-statusbar__progress',
  ]) {
    const chip = rule(css, selector);
    declares(chip, 'height: 20px;');
    declares(chip, 'padding: 0 6px;');
    declares(chip, 'font-size: 12px;');
    declares(chip, 'gap: 5px;');
    declares(chip, 'min-width: 0;');
  }
  declares(rule(css, '.domain-statusbar__error'), 'color: var(--danger);');
  declares(rule(css, '.domain-statusbar__error .icon'), 'width: 14px;');
  declares(rule(css, '.domain-statusbar__notice .icon'), 'width: 14px;');
  declares(rule(css, '.domain-statusbar__notice--success'), 'color: var(--ok);');
  declares(rule(css, '.domain-statusbar__notice--notice'), 'color: var(--text-dim);');
  const progress = rule(css, '.domain-statusbar__progress');
  declares(progress, 'color: var(--accent-text);');
  declares(progress, 'font-variant-numeric: tabular-nums;');
});

test('the options bar sheet is scoped to the rendered BIM domain', async () => {
  const css = await readModule(OPTIONS_CSS);
  const all = rules(css);
  assert.ok(all.length > 0, 'the options bar sheet styles at least one rule');
  for (const entry of all) {
    assert.ok(
      entry.selector === BIM || entry.selector.startsWith(`${BIM} `),
      `${entry.selector} must carry the :root[data-domain="bim"] scope`,
    );
  }
  assert.ok(hasRule(css, BIM), 'the token block keeps the BIM scope');
  declares(rule(css, BIM), '--bim-optionsbar-h: 26px;');
  // No bare `.bim-optionsbar` rule may exist without the domain attribute.
  assert.equal(
    all.some(entry => entry.selector.startsWith('.bim-optionsbar')),
    false,
    'the strip selectors must be prefixed by the BIM domain scope',
  );
});

test('the options bar keeps the fixed compact strip in both mounts', async () => {
  const css = await readModule(OPTIONS_CSS);
  const bar = rule(css, `${BIM} .bim-optionsbar`);
  declares(bar, 'height: var(--bim-optionsbar-h, 26px);');
  declares(bar, 'padding: 0 8px;');
  declares(bar, 'background: var(--bim-band-bg, var(--chrome-3));');
  declares(bar, 'border-bottom: 1px solid var(--bim-edge, var(--line));');
  declares(bar, 'color: #3c3c3c;');
  declares(bar, 'font-size: 12px;');
  declares(bar, 'line-height: 1;');
  declares(bar, 'user-select: none;');

  // The bottom mount only flips the hairline; height, padding and fill are
  // inherited from the shared strip so both placements stay identical.
  const bottom = rule(css, `${BIM} .bim-optionsbar--bottom`);
  declares(bottom, 'border-bottom: 0;');
  declares(bottom, 'border-top: 1px solid var(--bim-edge, var(--line));');
  for (const shared of ['height:', 'padding:', 'background:', 'color:', 'font-size:']) {
    assert.equal(bottom.includes(shared), false, `the bottom mount must not redeclare ${shared}`);
  }

  declares(rule(css, `${BIM} .bim-optionsbar.is-context`), 'background: #eaefe3;');
  const row = rule(css, `${BIM} .bim-optionsbar__row`);
  declares(row, 'gap: 8px;');
  declares(row, 'height: 100%;');
  declares(row, 'overflow: hidden;');
});

test('the options bar row and buttons follow the sampled light-reference metrics', async () => {
  const css = await readModule(OPTIONS_CSS);
  declares(rule(css, `${BIM} .bim-optionsbar__title`), 'color: #3c3c3c;');
  declares(rule(css, `${BIM} .bim-optionsbar__title`), 'font-size: 12px;');
  const sep = rule(css, `${BIM} .bim-optionsbar__sep`);
  declares(sep, 'width: 1px;');
  declares(sep, 'height: 14px;');
  declares(sep, 'background: #c9c9c9;');
  const tool = rule(css, `${BIM} .bim-optionsbar__tool`);
  declares(tool, 'color: #3c3c3c;');
  declares(rule(css, `${BIM} .bim-optionsbar__tool .icon`), 'width: 14px;');

  const button = rule(css, `${BIM} .bim-optionsbar__button`);
  declares(button, 'height: 20px;');
  declares(button, 'padding: 0 7px;');
  declares(button, 'gap: 4px;');
  declares(button, 'border: 1px solid var(--bim-edge, #c9c9c9);');
  declares(button, 'border-radius: 2px;');
  declares(button, 'background: var(--bim-face, #ffffff);');
  declares(button, 'color: #2b2b2b;');
  declares(button, 'font-size: 12px;');
  declares(rule(css, `${BIM} .bim-optionsbar__button .icon`), 'width: 14px;');

  const hover = rule(css, `${BIM} .bim-optionsbar__button:hover:not(:disabled)`);
  declares(hover, 'background: var(--bim-hover-bg, var(--hover));');
  declares(hover, 'border-color: var(--bim-hover-edge, #b9c8d9);');
  declares(hover, 'color: #1a1a1a;');
  declares(
    rule(css, `${BIM} .bim-optionsbar__button:active:not(:disabled)`),
    'background: var(--bim-pressed-bg, var(--pressed));',
  );
  declares(rule(css, `${BIM} .bim-optionsbar__button:focus-visible`), 'outline: 2px solid var(--focus);');
  const disabled = rule(css, `${BIM} .bim-optionsbar__button:disabled`);
  declares(disabled, 'border-color: #d9d9d9;');
  declares(disabled, 'background: transparent;');
  declares(disabled, 'color: var(--bim-disabled-ink, #a6a6a6);');
  declares(disabled, 'cursor: default;');
});

test('the shared parameter chips stay legible in the options band without losing state colors', async () => {
  const css = await readModule(OPTIONS_CSS);
  const params = rule(css, `${BIM} .bim-optionsbar__params`);
  declares(params, 'flex: 1 1 0;');
  declares(params, 'overflow-x: auto;');
  declares(params, 'overflow-y: hidden;');
  declares(params, 'scrollbar-width: none;');
  assert.ok(css.includes('.bim-optionsbar__params::-webkit-scrollbar'));
  assert.ok(css.includes('.bim-optionsbar__params > * {'));

  const base = `${BIM} .bim-optionsbar__params`;
  for (const chip of [
    `${base} .status-stepper`,
    `${base} .status-choices`,
    `${base} .status-swatch`,
    `${base} .status-grid__trigger`,
  ]) {
    const body = rule(css, chip);
    declares(body, 'height: 20px;');
    declares(body, 'border-color: var(--bim-edge, #c9c9c9);');
    declares(body, 'background: var(--bim-face, #ffffff);');
    declares(body, 'color: #3c3c3c;');
  }
  // The ON toggle keeps its shared accent fill: only the OFF face is painted.
  assert.ok(hasRule(css, `${base} .status-toggle:not(.is-on)`), 'the toggle normalization must exclude the ON state');
  const off = rule(css, `${base} .status-toggle:not(.is-on)`);
  declares(off, 'background: var(--bim-face, #ffffff);');

  // Muted/pending states and refused values outrank the neutral base above.
  const muted = rule(css, `${base} .status-stepper.is-disabled`);
  declares(muted, 'color: var(--bim-disabled-ink, #a6a6a6);');
  declares(muted, 'background: transparent;');
  declares(
    rule(css, `${base} .status-choices.is-inactive .status-choices__label`),
    'color: var(--bim-disabled-ink, #a6a6a6);',
  );
  declares(rule(css, `${base} .status-stepper.is-invalid`), 'border-color: var(--danger);');
});

test('the component classes these sheets style are the ones the renderers paint', async () => {
  const statusCss = await readModule(STATUS_CSS);
  const statusSource = await readModule('components/DomainStatusBar.tsx');
  for (const name of [
    'domain-statusbar',
    'domain-statusbar__group',
    'domain-statusbar__hint',
    'domain-statusbar__readout',
    'domain-statusbar__spacer',
    'domain-statusbar__item',
    'domain-statusbar__error',
    'domain-statusbar__notice',
    'domain-statusbar__progress',
  ]) {
    assert.ok(statusSource.includes(name), `DomainStatusBar.tsx does not paint ${name}`);
    assert.ok(
      rules(statusCss).some(entry => entry.selector.includes(`.${name}`)),
      `domain-statusbar.css has no rule for ${name}`,
    );
  }
  assert.ok(statusSource.includes('domain-statusbar__notice--'), 'notice tone classes are built from the tone');
  assert.ok(statusSource.includes('domain-statusbar__group--end'), 'the end group class is painted');

  const optionsCss = await readModule(OPTIONS_CSS);
  const optionsSource = await readModule('domains/bim/BimOptionsBar.tsx');
  for (const name of [
    'bim-optionsbar',
    'bim-optionsbar__row',
    'bim-optionsbar__title',
    'bim-optionsbar__sep',
    'bim-optionsbar__tool',
    'bim-optionsbar__spacer',
    'bim-optionsbar__params',
    'bim-optionsbar__button',
  ]) {
    assert.ok(optionsSource.includes(name), `BimOptionsBar.tsx does not paint ${name}`);
    assert.ok(
      rules(optionsCss).some(entry => entry.selector.includes(`.${name}`)),
      `options-bar.css has no rule for ${name}`,
    );
  }
  assert.ok(optionsSource.includes('bim-optionsbar--${mount}'), 'the placement modifiers are painted');
  assert.ok(optionsSource.includes('is-context'), 'the contextual class is painted');
  assert.ok(optionsCss.includes('.bim-optionsbar--bottom'), 'the bottom modifier is styled');
  assert.ok(optionsCss.includes('.bim-optionsbar.is-context'), 'the contextual tint is styled');
});

test('the two sheets carry no product name, no important override and stay within the line gate', async () => {
  for (const name of [STATUS_CSS, OPTIONS_CSS]) {
    const css = await readModule(name);
    assert.equal(/Revit|Autodesk|AutoCAD/i.test(css), false, `${name} must not name a reference product`);
    assert.equal(css.includes('!important'), false, `${name} must not churn specificity with !important`);
    assert.ok(lineCount(css) <= 1000, `${name} must stay within the 1000-line gate`);
  }
});
