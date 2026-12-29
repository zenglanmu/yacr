// BIM top-chrome style contract: title row, Quick Access Toolbar, InfoCenter
// search well, tab strip, File block and ribbon panel frame.
//
// The values below are the measurements taken from the official Autodesk Revit
// 2026 help "Parts of the User Interface" / "Ribbon" screenshots (used only as
// a visual reference; no official bitmap is shipped): a 22px tab strip (2px air
// line + 20px tabs), a 97px panel band, neutral #d9d9d9 strip/band edges, a
// #d8d8d8 panel separator, #3c3c3c panel captions, full-height File/tab cells,
// a flat blue app mark, 22px QAT cells and the recessed grey InfoCenter field.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCss, readModule } from './helpers.ts';

const CSS = 'domains/bim/ribbon.css';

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
  const found = rules(css).find(entry => entry.selector === needle);
  assert.ok(found, `missing rule: ${selector}`);
  return found.body;
}

function declares(body, declaration) {
  assert.ok(body.includes(declaration), `missing declaration: ${declaration}`);
}

test('the BIM scope uses the 22px tab strip and 97px band without changing the drafting geometry', async () => {
  const css = await readModule(CSS);
  const vars = rule(css, ':root[data-domain="bim"]');
  declares(vars, '--ribbon-bar-h: 22px;');
  declares(vars, '--ribbon-h: 97px;');
  declares(vars, '--bim-panel-rule: #d8d8d8;');
  declares(vars, '--bim-band-rule: #d9d9d9;');
  declares(vars, '--bim-strip-bg: #d9d9d9;');
  declares(vars, '--bim-band-bg: #f5f5f5;');

  // The shared drafting chrome keeps its own geometry tokens and title row.
  const base = await readCss();
  assert.match(base, /--ribbon-bar-h:\s*26px;/);
  assert.match(base, /--ribbon-h:\s*92px;/);
  assert.match(base, /\.titlebar\s*\{[^}]*height:\s*30px;/);
});

test('every BIM chrome rule stays scoped to the BIM profile', async () => {
  const css = await readModule(CSS);
  for (const entry of rules(css)) {
    assert.ok(
      entry.selector.includes(':root[data-domain="bim"]'),
      `rule escaped the BIM scope: ${entry.selector}`,
    );
  }
});

test('the title row is the neutral strip grey with a flat blue mark and compact QAT', async () => {
  const css = await readModule(CSS);
  const bar = rule(css, ':root[data-domain="bim"] .shell > .titlebar');
  declares(bar, 'height: 31px;');
  declares(bar, 'background: var(--bim-strip-bg);');
  declares(bar, 'border-bottom-color: var(--bim-strip-bg);');
  declares(bar, 'gap: 4px;');

  const mark = rule(css, ':root[data-domain="bim"] .titlebar .app-mark');
  declares(mark, 'width: 24px;');
  declares(mark, 'height: 24px;');
  declares(mark, 'background: var(--bim-file-bg);');
  declares(mark, 'border-radius: 2px;');
  declares(mark, 'color: #ffffff;');

  const qatButton = rule(css, ':root[data-domain="bim"] .titlebar .qat .ui-icon-button');
  declares(qatButton, 'width: 22px;');
  declares(qatButton, 'height: 22px;');
  declares(qatButton, 'color: #3c3c3c;');
  const qatIcon = rule(css, ':root[data-domain="bim"] .titlebar .qat .ui-icon-button .icon');
  declares(qatIcon, 'width: 16px;');
  declares(qatIcon, 'height: 16px;');
  const qatRule = rule(css, ':root[data-domain="bim"] .titlebar .qat__rule');
  declares(qatRule, 'height: 16px;');
  declares(qatRule, 'background: #b8b8b8;');
  const qatHover = rule(css, ':root[data-domain="bim"] .titlebar .qat .ui-icon-button:hover:not(:disabled)');
  declares(qatHover, 'background: rgba(255, 255, 255, .68);');
  declares(qatHover, 'border-color: #b9b9b9;');
  const qatDisabled = rule(css, ':root[data-domain="bim"] .titlebar .qat .ui-icon-button:disabled');
  declares(qatDisabled, 'color: var(--bim-disabled-ink);');

  // The wordmark is product copy; the BIM title row drops it like the
  // mechanical menu-bar profile does.
  const brand = rule(css, ':root[data-domain="bim"] .titlebar .titlebar__brand');
  declares(brand, 'display: none;');

  const workspace = rule(css, ':root[data-domain="bim"] .titlebar .titlebar__workspace');
  declares(workspace, 'height: 22px;');
  declares(workspace, 'max-width: 180px;');
  declares(workspace, 'background: transparent;');
  declares(workspace, 'border-color: transparent;');
  declares(workspace, 'color: #2b2b2b;');
  declares(workspace, 'font-size: 12px;');

  const utility = rule(css, ':root[data-domain="bim"] .titlebar__utilities .ui-icon-button');
  declares(utility, 'width: 22px;');
  declares(utility, 'height: 22px;');
  const utilityOn = rule(css, ':root[data-domain="bim"] .titlebar__utilities .ui-icon-button.is-on');
  declares(utilityOn, 'background: var(--on);');
  declares(utilityOn, 'border-color: var(--on);');
  declares(utilityOn, 'color: var(--on-text);');
  const select = rule(css, ':root[data-domain="bim"] .titlebar__language .select');
  declares(select, 'height: 22px;');
  declares(select, 'background: #ffffff;');
  declares(select, 'border-color: #b9b9b9;');
});

test('the InfoCenter field is the recessed grey well and turns white on focus', async () => {
  const css = await readModule(CSS);
  const field = rule(css, ':root[data-domain="bim"] .infocenter__field');
  declares(field, 'height: 22px;');
  declares(field, 'background: linear-gradient(180deg, #cacaca, #c5c5c5);');
  declares(field, 'border: 1px solid #b2b2b2;');
  declares(field, 'border-radius: 2px;');
  const hover = rule(css, ':root[data-domain="bim"] .infocenter__field:hover');
  declares(hover, 'background: linear-gradient(180deg, #d3d3d3, #cccccc);');
  const focus = rule(css, ':root[data-domain="bim"] .infocenter__field:focus-within');
  declares(focus, 'background: #ffffff;');
  declares(focus, 'border-color: var(--bim-active-edge);');
  const placeholder = rule(css, ':root[data-domain="bim"] .infocenter__input::placeholder');
  declares(placeholder, 'color: #454545;');
});

test('the tab strip has no bottom hairline and the tabs/File block fill the 20px row', async () => {
  const css = await readModule(CSS);
  const strip = rule(css, ':root[data-domain="bim"] .domain-ribbon .ribbon__tabs');
  declares(strip, 'padding: 2px 8px 0 3px;');
  declares(strip, 'background: var(--bim-strip-bg);');
  declares(strip, 'border-bottom: 0;');
  assert.equal(strip.includes('var(--bim-edge)'), false, 'no dark hairline under the strip');

  const tab = rule(css, ':root[data-domain="bim"] .domain-ribbon .ribbon-tab');
  declares(tab, 'border-radius: 0;');
  declares(tab, 'font-size: 12px;');
  declares(tab, 'font-weight: 400;');
  declares(tab, 'padding: 0 10px;');

  const active = rule(css, ':root[data-domain="bim"] .domain-ribbon .ribbon-tab.is-active');
  declares(active, 'background: var(--bim-band-bg);');
  declares(active, 'box-shadow: none;');
  declares(active, 'color: var(--bim-tab-ink-active);');

  const file = rule(css, ':root[data-domain="bim"] .domain-ribbon .ribbon-tab.is-accent');
  declares(file, 'margin-right: 0;');
  declares(file, 'padding: 0 12px;');
  declares(file, 'border-radius: 0;');
  declares(file, 'align-self: stretch;');
  declares(file, 'height: 100%;');
  declares(file, 'background: var(--bim-file-bg);');
  declares(file, 'font-weight: 600;');
  assert.equal(file.includes('calc(100% - 2px)'), false, 'the File block no longer floats inside the row');

  const contextualActive = rule(css, ':root[data-domain="bim"] .domain-ribbon .ribbon-tab.is-contextual.is-active');
  declares(contextualActive, 'background: var(--bim-contextual-bg);');
  declares(contextualActive, 'box-shadow: none;');
  declares(contextualActive, 'color: #1b2a10;');

  const ribbon = rule(css, ':root[data-domain="bim"] .domain-ribbon');
  declares(ribbon, 'border-bottom-color: var(--bim-band-rule);');
});

test('panel frame, captions and tool labels follow the reference ink and spacing', async () => {
  const css = await readModule(CSS);
  const panels = rule(css, ':root[data-domain="bim"] .domain-ribbon .ribbon__panels');
  declares(panels, 'padding: 2px 4px 0;');
  declares(panels, 'gap: 0;');
  declares(panels, 'box-shadow: none;');

  const panel = rule(css, ':root[data-domain="bim"] .domain-ribbon .ribbon-panel');
  declares(panel, 'padding: 0 10px;');
  declares(panel, 'border-right: 1px solid var(--bim-panel-rule);');

  const title = rule(css, ':root[data-domain="bim"] .domain-ribbon .ribbon-panel__title');
  declares(title, 'min-height: 20px;');
  declares(title, 'padding: 1px 20px 2px;');
  declares(title, 'color: #3c3c3c;');
  declares(title, 'font-size: 11px;');

  const largeLabel = rule(css, ':root[data-domain="bim"] .domain-ribbon .ribbon-panel__group.is-large .ribbon-button__label');
  declares(largeLabel, 'color: #3c3c3c;');
  declares(largeLabel, 'font-size: 11.5px;');
  declares(largeLabel, 'line-height: 1.2;');

  const smallLabel = rule(css, ':root[data-domain="bim"] .domain-ribbon .ribbon-panel__group.is-small .ribbon-button__label');
  declares(smallLabel, 'color: #3c3c3c;');
  declares(smallLabel, 'font-size: 11.5px;');
  declares(smallLabel, 'line-height: 1.15;');

  const largeButton = rule(css, ':root[data-domain="bim"] .domain-ribbon .ribbon-panel__group.is-large .ribbon-button');
  declares(largeButton, 'border-radius: 2px;');
  const smallButton = rule(css, ':root[data-domain="bim"] .domain-ribbon .ribbon-panel__group.is-small .ribbon-button');
  declares(smallButton, 'border-radius: 2px;');
});
