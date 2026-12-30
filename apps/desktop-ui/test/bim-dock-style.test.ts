// BIM dock style contracts for the 2026 light palette restoration.
//
// The desktop UI tests do not load a CSS engine, so this suite reads the dock
// stylesheets as text and pins the pixel decisions that make the Properties
// palette, the Project Browser and the remaining tray panels match the measured
// 2026 reference: 20px title bars (#d9d9d9 / #bbbbbb), 11px titles, a 26px Type
// Selector with a CSS caret, 22px property rows with a 52% label column, a 25px
// browser search field, 22px group lines, 20px item rows and compact 21px inputs.
// It also guards the scope: every rule must stay on the dock's own BEM block,
// a BIM-only panel prefix, or a shared class explicitly nested under `.bim-dock`.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readModule } from './helpers.ts';

function escapeRegExp(text) {
  return text.replace(/[.*+?^${}()|[\]\\]/g, '\\$&');
}

/** Parse declarations of every rule whose selector ends on its own line.
 *  A selector can appear both in a selector group (the dock scrollbar rules
 *  group `.bim-dock__more` on the last line) and as its own rule; merging in
 *  source order gives the final cascade for the tested properties. */
function declarations(css, selector) {
  const pattern = new RegExp(`(?:^|\\n)\\s*${escapeRegExp(selector)}\\s*\\{([^}]*)\\}`, 'g');
  const out = {};
  let match;
  while ((match = pattern.exec(css)) !== null) {
    // A declaration may carry an explanatory comment before the next property
    // (the Type Selector's comment contains a semicolon in its prose), so strip
    // block comments before splitting the rule body into declarations.
    const body = match[1].replace(/\/\*[\s\S]*?\*\//g, '');
    for (const part of body.split(';')) {
      const colon = part.indexOf(':');
      if (colon < 0) continue;
      out[part.slice(0, colon).trim()] = part.slice(colon + 1).replace(/\s+/g, ' ').trim();
    }
  }
  return out;
}

/** Every individual selector in a stylesheet, comments stripped. */
function selectors(css) {
  const stripped = css.replace(/\/\*[\s\S]*?\*\//g, '');
  const out = [];
  for (const chunk of stripped.split('}')) {
    const brace = chunk.indexOf('{');
    if (brace < 0) continue;
    const head = chunk.slice(0, brace).trim();
    if (head === '' || head.startsWith('@')) continue;
    for (const part of head.split(',')) out.push(part.trim());
  }
  return out;
}

const BIM_PREFIXES = [
  '.bim-dock',
  '.bim-schedule',
  '.bim-levels',
  '.bim-system-browser',
];

function isBimSelector(selector) {
  return BIM_PREFIXES.some(prefix => selector.startsWith(prefix));
}

test('the dock tokens keep the sampled 2026 light palette', async () => {
  const css = await readModule('domains/bim/dock.css');
  const tokens = declarations(css, '.bim-dock');
  assert.equal(tokens['--bim-dock-head-bg'], '#d9d9d9');
  assert.equal(tokens['--bim-dock-head-rule'], '#bbbbbb');
  assert.equal(tokens['--bim-dock-head-ink'], '#3c3c3c');
  assert.equal(tokens['--bim-dock-body-bg'], '#f5f5f5');
  assert.equal(tokens['--bim-dock-ink'], '#1f1f1f');
  assert.equal(tokens['--bim-dock-muted'], '#666666');
  assert.equal(tokens['--bim-dock-rule'], '#ececec');
  assert.equal(tokens['--bim-dock-field-edge'], '#a6a6a6');
  assert.equal(tokens['--bim-dock-category-bg'], '#e6e6e6');
  assert.equal(tokens['--bim-dock-accent'], '#0078d4');
  assert.equal(tokens['--bim-dock-scroll-track'], '#f2f2f2');
  assert.equal(tokens['--bim-dock-scroll-thumb'], '#9a9a9a');
});

test('palette title bars are 20px with 11px titles and an active focus edge', async () => {
  const css = await readModule('domains/bim/dock.css');
  const head = declarations(css, '.bim-dock__palette-head');
  assert.equal(head['min-height'], '20px');
  assert.equal(head.padding, '0 2px 0 0');
  assert.equal(head['border-bottom'], '1px solid var(--bim-dock-head-rule)');
  assert.equal(head.background, 'var(--bim-dock-head-bg)');
  assert.equal(head.color, 'var(--bim-dock-head-ink)');

  const toggle = declarations(css, '.bim-dock__palette-toggle');
  assert.equal(toggle.height, '19px');
  assert.equal(toggle.padding, '0 4px');
  assert.equal(toggle.gap, '3px');

  const title = declarations(css, '.bim-dock__palette-title');
  assert.equal(title['font-size'], '11px');
  assert.equal(title['font-weight'], '500');
  assert.equal(title.color, 'var(--bim-dock-head-ink)');

  const hide = declarations(css, '.bim-dock__hide');
  assert.equal(hide.width, '18px');
  assert.equal(hide.height, '18px');
  assert.equal(hide.color, 'var(--bim-dock-head-ink)');

  const active = declarations(css, '.bim-dock__palette:focus-within > .bim-dock__palette-head');
  assert.equal(active.background, '#d0d0d0');
  assert.equal(active['box-shadow'], 'inset 2px 0 0 var(--bim-dock-accent)');

  const palette = declarations(css, '.bim-dock__palette');
  assert.equal(palette['border-bottom'], '1px solid var(--bim-dock-head-rule)');
  assert.equal(palette.background, 'var(--bim-dock-body-bg)');
});

test('properties use a 26px Type Selector, a 52% label column and 22px rows', async () => {
  const css = await readModule('domains/bim/dock.css');

  const properties = declarations(css, '.bim-dock__properties');
  assert.equal(properties.gap, '3px');

  const field = declarations(css, '.bim-dock__type-field');
  assert.equal(field['min-height'], '26px');
  assert.equal(field.padding, '0 24px 0 7px');
  assert.equal(field.border, '1px solid var(--bim-dock-field-edge)');
  assert.equal(field['border-radius'], '0');
  assert.equal(field['background-color'], '#ffffff');
  assert.equal(field['background-position'], 'right 7px center');
  assert.equal(field['background-size'], '10px 6px');
  assert.match(field['background-image'] ?? '', /^url\("data:image\/svg\+xml,/);
  assert.equal(field['font-size'], '11.5px');

  const disabled = declarations(css, '.bim-dock__type-field:disabled');
  assert.equal(disabled.opacity, '1');
  assert.equal(disabled['background-color'], '#ffffff');
  assert.equal(disabled['-webkit-text-fill-color'], '#303030');

  const body = declarations(css, '.bim-dock__palette-body');
  assert.equal(body.padding, '4px 6px 6px');

  const browserBody = declarations(
    css,
    ".bim-dock__palette[data-palette='browser'] > .bim-dock__palette-body",
  );
  assert.equal(browserBody.padding, '4px 4px 0');
  assert.equal(browserBody.background, '#ffffff');

  const hint = declarations(css, '.bim-dock__hint');
  assert.equal(hint.color, 'var(--bim-dock-muted)');
  assert.equal(hint['font-size'], '11px');
  assert.equal(hint['line-height'], '1.35');
  assert.equal(hint.margin, '0');

  const sectionTitle = declarations(css, '.bim-dock__section-title');
  assert.equal(sectionTitle.margin, '5px 0 1px');
  assert.equal(sectionTitle.padding, '1px 2px 3px');
  assert.equal(sectionTitle['border-bottom'], '1px solid #d0d0d0');
  assert.equal(sectionTitle.color, '#303030');
  assert.equal(sectionTitle['font-size'], '11px');
  assert.equal(sectionTitle['font-weight'], '600');

  const groupTitle = declarations(css, '.bim-dock__group-title');
  assert.equal(groupTitle.display, 'flex');
  assert.equal(groupTitle['align-items'], 'center');
  assert.equal(groupTitle.gap, '4px');
  assert.equal(groupTitle['min-height'], '21px');
  assert.equal(groupTitle.margin, '2px -6px 0');
  assert.equal(groupTitle.padding, '2px 4px 2px 7px');
  assert.equal(groupTitle['border-top'], '1px solid var(--bim-dock-props-group-edge)');
  assert.equal(groupTitle['border-bottom'], '1px solid var(--bim-dock-props-group-edge)');
  assert.equal(groupTitle.background, 'var(--bim-dock-props-group-bg)');
  assert.equal(groupTitle.color, '#303030');
  assert.equal(groupTitle['font-size'], '11px');
  assert.equal(groupTitle['font-weight'], '600');

  const row = declarations(css, '.bim-dock__row');
  assert.equal(row['grid-template-columns'], 'minmax(84px, 52%) minmax(0, 1fr)');
  assert.equal(row.gap, '0');
  assert.equal(row['min-height'], '22px');
  assert.equal(row['align-items'], 'stretch');
  assert.equal(row['border-bottom'], '1px solid #ececec');

  const label = declarations(css, '.bim-dock__row-label');
  assert.equal(label.display, 'flex');
  assert.equal(label['align-items'], 'center');
  assert.equal(label.padding, '0 6px 0 7px');
  assert.equal(label['border-right'], '1px solid #ececec');
  assert.equal(label.color, '#555555');
  assert.equal(label['line-height'], '21px');
  assert.equal(label['font-size'], '11px');

  const value = declarations(css, '.bim-dock__row-value');
  assert.equal(value.display, 'flex');
  assert.equal(value['align-items'], 'center');
  assert.equal(value.padding, '0 4px');
  assert.equal(value.color, 'var(--bim-dock-ink)');
  assert.equal(value['line-height'], '21px');
  assert.equal(value['font-size'], '11px');
  assert.equal(value['text-overflow'], 'ellipsis');
  assert.equal(value.background, 'transparent');
  assert.equal(value.border, '0');

  const emptyValue = declarations(css, '.bim-dock__row-value.is-empty');
  assert.equal(emptyValue.color, '#8a8a8a');
  assert.equal(emptyValue['text-align'], 'center');
  assert.equal(emptyValue['justify-content'], 'center');

  const pending = declarations(css, '.bim-dock__pending');
  assert.equal(pending.padding, '4px 6px');
  assert.equal(pending.border, '1px solid #d9d9d9');
  assert.equal(pending['border-left'], '3px solid var(--bim-dock-field-edge)');
  assert.equal(pending.background, '#f0f0f0');
  assert.equal(pending['font-size'], '10.5px');

  const action = declarations(css, '.bim-dock__action');
  assert.equal(action['min-height'], '24px');
  assert.equal(action['min-width'], '86px');
  assert.equal(action['margin-left'], 'auto');
  assert.equal(action.padding, '0 12px');
  assert.equal(action.background, '#ffffff');
  assert.equal(action['border-radius'], '2px');
  assert.equal(action['font-size'], '11px');
});

test('Project Browser pins a 25px search, 22px group lines and 20px item lines', async () => {
  const css = await readModule('domains/bim/dock.css');

  assert.equal(css.includes('.bim-dock__tabs'), false, 'the text tab strip is gone');
  assert.equal(css.includes('.bim-dock__tab'), false);
  assert.equal(css.includes('.bim-dock__section-head'), false);

  const search = declarations(css, '.bim-dock__search');
  assert.equal(search.flex, '0 0 auto');
  assert.equal(search['min-height'], '25px');
  assert.equal(search.padding, '0 6px 0 27px');
  assert.equal(search['border'], '1px solid var(--bim-dock-field-edge)');
  assert.equal(search['background-size'], '14px 14px');
  assert.equal(search['font-size'], '11px');

  const empty = declarations(css, '.bim-dock__empty');
  assert.equal(empty.margin, '3px 0 3px 20px');
  assert.equal(empty.color, 'var(--bim-dock-muted)');
  assert.equal(empty['line-height'], '1.35');

  const groupRow = declarations(css, '.bim-dock__group-row');
  assert.equal(groupRow.display, 'block');

  const groupLine = declarations(css, '.bim-dock__group-line');
  assert.equal(groupLine.display, 'flex');
  assert.equal(groupLine['align-items'], 'center');
  assert.equal(groupLine.gap, '3px');
  assert.equal(groupLine['min-height'], '22px');
  assert.equal(groupLine.padding, '0 4px 0 2px');
  assert.equal(groupLine['font-size'], '11px');
  assert.equal(groupLine['font-weight'], '600');
  assert.equal(groupLine.color, 'var(--bim-dock-ink)');

  const groupName = declarations(css, '.bim-dock__group-name');
  assert.equal(groupName.padding, '0');
  assert.equal(groupName.border, '0');
  assert.equal(groupName['text-align'], 'left');
  assert.equal(groupName['text-overflow'], 'ellipsis');

  const count = declarations(css, '.bim-dock__group-count');
  assert.equal(count.color, 'var(--bim-dock-muted)');
  assert.equal(count['font-size'], '10px');
  assert.equal(count['font-variant-numeric'], 'tabular-nums');
  assert.equal(count['margin-left'], 'auto');
  assert.equal(count['white-space'], 'nowrap');

  const node = declarations(css, '.bim-dock__node-row');
  assert.equal(node.display, 'block');

  const nodeLine = declarations(css, '.bim-dock__node-line');
  assert.equal(nodeLine.display, 'flex');
  assert.equal(nodeLine['align-items'], 'center');
  assert.equal(nodeLine.gap, '3px');
  assert.equal(nodeLine['padding-right'], '4px');
  assert.equal(nodeLine['border-radius'], '0');
  assert.equal(nodeLine['min-height'], '20px');

  const nodeName = declarations(css, '.bim-dock__node-name');
  assert.equal(nodeName.color, '#1f1f1f');
  assert.equal(nodeName['font-size'], '10.5px');

  const meta = declarations(css, '.bim-dock__node-meta');
  assert.equal(meta.color, 'var(--bim-dock-muted)');
  assert.equal(meta['font-size'], '9.5px');

  const tree = declarations(css, '.bim-dock__tree');
  assert.equal(tree.background, '#ffffff');
  assert.equal(tree['padding-bottom'], '4px');
  assert.ok(css.includes('--bim-pb-font'), 'the zoom font variable stays wired');
  assert.ok(css.includes('--bim-pb-row'), 'the zoom row variable stays wired');
  assert.ok(
    css.includes('.bim-dock__tree .bim-dock__node-line { min-height: var(--bim-pb-row, 20px); }'),
    'the tree row keeps the zoom-derived height',
  );
  assert.ok(
    css.includes('.bim-dock__tree .bim-dock__group-line { min-height: 22px; font-size: var(--bim-pb-font, 11px); }'),
    'the group line keeps the zoom-derived font',
  );
  assert.ok(
    css.includes('font-size: var(--bim-pb-font, 11px);'),
    'the tree name keeps the zoom-derived font',
  );

  const activeRow = declarations(css, '.bim-dock__node-row.is-active > .bim-dock__node-line');
  assert.equal(activeRow.background, '#e9e9e9');
  assert.equal(activeRow['box-shadow'], 'inset 0 0 0 1px #c4c4c4');

  const activeGroup = declarations(css, '.bim-dock__group-row.is-active > .bim-dock__group-line');
  assert.equal(activeGroup.background, '#e9e9e9');
  assert.equal(activeGroup['box-shadow'], 'inset 0 0 0 1px #c4c4c4');
});

test('remaining tray panels use 24px summary bars, fixed chevrons and 21px inputs', async () => {
  const css = await readModule('domains/bim/dock.css');

  const more = declarations(css, '.bim-dock__more');
  assert.equal(more.flex, '0 1 auto');
  assert.equal(more['min-height'], '0');
  assert.equal(more['max-height'], '38%');
  assert.equal(more['overflow-x'], 'hidden');
  assert.equal(more['overflow-y'], 'auto');
  assert.equal(more['overscroll-behavior'], 'contain');
  assert.equal(more['border-top'], '1px solid var(--bim-dock-head-rule)');
  assert.equal(more.background, 'var(--bim-dock-body-bg)');

  const panel = declarations(css, '.bim-dock__more-panel');
  assert.equal(panel['min-width'], '0');
  assert.equal(panel['border-bottom'], '1px solid var(--bim-dock-head-rule)');

  const summary = declarations(css, '.bim-dock__more-summary');
  assert.equal(summary['min-width'], '0');
  assert.equal(summary['min-height'], '24px');
  assert.equal(summary.padding, '0 6px');
  assert.equal(summary.background, 'var(--bim-dock-head-bg)');
  assert.equal(summary.color, 'var(--bim-dock-head-ink)');
  assert.equal(summary['font-size'], '11px');
  assert.equal(summary['font-weight'], '500');
  assert.equal(summary['list-style'], 'none');
  assert.equal(summary['letter-spacing'], '0');
  assert.equal(summary['white-space'], 'nowrap');
  assert.equal(summary.overflow, 'hidden');
  assert.equal(summary['text-overflow'], 'ellipsis');

  const chevron = declarations(css, '.bim-dock__more-summary::before');
  assert.equal(chevron.content, "''");
  assert.equal(chevron.flex, '0 0 auto');
  assert.equal(chevron.width, '9px');
  assert.equal(chevron.height, '9px');
  assert.equal(chevron.position, undefined, 'the chevron is an in-flow flex item');
  assert.match(chevron.background ?? '', /^center \/ 9px 9px no-repeat url\("data:image\/svg\+xml,/);
  assert.ok(
    css.includes('.bim-dock__more-panel[open] > .bim-dock__more-summary::before { transform: rotate(90deg); }'),
    'the expanded panel rotates the CSS chevron',
  );
  assert.ok(
    css.includes('.bim-dock__more-summary::-webkit-details-marker { display: none; }'),
    'the native disclosure marker is replaced, not doubled',
  );

  const title = declarations(css, '.bim-dock__more-title');
  assert.equal(title.flex, '1 1 auto');
  assert.equal(title['min-width'], '0');
  assert.equal(title.overflow, 'hidden');
  assert.equal(title['text-overflow'], 'ellipsis');
  assert.equal(title['white-space'], 'nowrap');

  const openSummary = declarations(css, '.bim-dock__more-panel[open] > .bim-dock__more-summary');
  assert.equal(openSummary.background, '#d0d0d0');
  assert.equal(openSummary.color, '#1f1f1f');
  assert.equal(openSummary['font-weight'], '600');

  const focusedSummary = declarations(
    css,
    '.bim-dock__more-panel:focus-within > .bim-dock__more-summary',
  );
  assert.equal(focusedSummary['box-shadow'], 'inset 2px 0 0 var(--bim-dock-accent)');

  const moreBody = declarations(css, '.bim-dock__more-body');
  assert.equal(moreBody['min-width'], '0');
  assert.equal(moreBody.padding, '4px 6px 8px');
  assert.equal(moreBody['overflow-x'], 'hidden');
  assert.equal(moreBody.background, 'var(--bim-dock-body-bg)');

  const panelHint = declarations(css, '.bim-dock .concept-panel__hint');
  assert.equal(panelHint.margin, '0 0 5px');
  assert.equal(panelHint['font-size'], '11px');
  assert.equal(panelHint['line-height'], '1.4');
  assert.equal(panelHint.color, undefined, 'semantic hint colour stays with the panel');

  const panelAction = declarations(css, '.bim-dock .concept-panel__action');
  assert.equal(panelAction['min-height'], '24px');
  assert.equal(panelAction.padding, '0 10px');
  assert.equal(panelAction.border, '1px solid var(--bim-dock-field-edge)');
  assert.equal(panelAction['border-radius'], '2px');
  assert.equal(panelAction.background, '#ffffff');
  assert.equal(panelAction['font-size'], '11px');
  assert.equal(panelAction.color, undefined, 'semantic button colour stays with the panel');

  for (const selector of ['.bim-schedule__select', '.bim-schedule__input', '.bim-levels__input']) {
    const control = declarations(css, selector);
    assert.equal(control.height, '21px', `${selector} height`);
    assert.equal(control.padding, '0 5px', `${selector} padding`);
    assert.equal(
      control.border,
      '1px solid var(--bim-dock-field-edge, #a6a6a6)',
      `${selector} border`,
    );
    assert.equal(control.background, '#ffffff', `${selector} surface`);
    assert.equal(control['font-size'], '11px', `${selector} font`);
  }

  const systemSummary = declarations(css, '.bim-system-browser__summary');
  assert.equal(systemSummary['min-height'], '20px');
  assert.equal(systemSummary['font-size'], '11px');
});

test('dock scrollbars stay inside the dock and use the measured grey track', async () => {
  const css = await readModule('domains/bim/dock.css');
  assert.match(
    css,
    /\.bim-dock__tree,\s*\n\.bim-dock__more \{\s*\n\s*scrollbar-width: thin;\s*\n\s*scrollbar-color: var\(--bim-dock-scroll-thumb\) var\(--bim-dock-scroll-track\);/,
  );
  assert.match(
    css,
    /\.bim-dock__more::-webkit-scrollbar \{ width: 12px; height: 12px; \}/,
  );
  assert.match(
    css,
    /\.bim-dock__more::-webkit-scrollbar-track \{ background: var\(--bim-dock-scroll-track\); \}/,
  );
  assert.match(
    css,
    /\.bim-dock__more::-webkit-scrollbar-thumb \{[^}]*background: var\(--bim-dock-scroll-thumb\);/,
  );
  assert.equal(css.includes('::-webkit-scrollbar { width: 10px'), false, 'the global skin is untouched');
  assert.equal(css.includes('::-webkit-scrollbar-thumb:hover { background: var(--line-soft)'), false);
});

test('families panel keeps the BIM prefix and the compact 18px parameter rows', async () => {
  const css = await readModule('domains/bim/families.css');
  const family = declarations(css, '.bim-families__family');
  assert.equal(family['padding-bottom'], '5px');
  assert.equal(family['border-bottom'], '1px solid var(--bim-dock-rule, #ececec)');
  assert.equal(family.gap, '3px');

  const meta = declarations(css, '.bim-families__meta');
  assert.equal(meta['font-size'], '10.5px');

  const params = declarations(css, '.bim-families__params');
  assert.equal(params['font-size'], '10.5px');

  const param = declarations(css, '.bim-families__param');
  assert.equal(param['min-height'], '18px');
  assert.equal(param['border-bottom'], '1px solid var(--bim-dock-rule, #ececec)');
  assert.equal(param['line-height'], '1.4');
  assert.equal(param['align-items'], 'center');
});

test('every dock selector stays scoped to BIM or the dock block', async () => {
  const dock = await readModule('domains/bim/dock.css');
  const families = await readModule('domains/bim/families.css');

  const dockSelectors = selectors(dock);
  assert.ok(dockSelectors.length > 100, 'the whole dock stylesheet is parsed');
  for (const selector of dockSelectors) {
    assert.ok(isBimSelector(selector), `BIM-owned selector: ${selector}`);
    if (/\.(?:concept-panel__|concept-rows)/.test(selector)) {
      assert.ok(
        selector.startsWith('.bim-dock '),
        `shared tray class must be nested under the dock: ${selector}`,
      );
    }
    assert.equal(
      /^(?:\*|html|body|:root)\b/.test(selector),
      false,
      `no global selector leaks out of the dock: ${selector}`,
    );
  }
  assert.equal(
    /\.(?:palette__|properties__|ui-button)\b/.test(dock),
    false,
    'shared shell classes are never restyled by the dock stylesheet',
  );

  const familySelectors = selectors(families);
  assert.ok(familySelectors.length > 10, 'the whole families stylesheet is parsed');
  for (const selector of familySelectors) {
    assert.ok(selector.startsWith('.bim-families'), `BIM families selector: ${selector}`);
  }
});

test('no external image asset was added; only generated inline SVG data URIs', async () => {
  for (const path of ['domains/bim/dock.css', 'domains/bim/families.css']) {
    const css = await readModule(path);
    const urls = [...css.matchAll(/url\(([^)]+)\)/g)].map(match => match[1].trim());
    if (path.endsWith('dock.css')) {
      assert.ok(urls.length > 0, `${path} keeps its decorative inline glyphs`);
    }
    assert.equal(/url\(\s*["']?https?:/.test(css), false, `${path} does not hotlink images`);
    for (const url of urls) {
      assert.ok(
        url.startsWith('"data:image/svg+xml,'),
        `${path} inlines a generated SVG instead of a copied asset: ${url.slice(0, 60)}`,
      );
    }
  }
});

test('the dock JSX still renders the styled BEM hooks', async () => {
  const properties = await readModule('domains/bim/properties-body.tsx');
  const dock = await readModule('domains/bim/BimDock.tsx');
  const browser = await readModule('domains/bim/project-browser.tsx');

  assert.ok(properties.includes('className="bim-dock__type-field"'));
  assert.ok(properties.includes('className="bim-dock__caption"'));
  assert.ok(properties.includes('className="bim-dock__row-label"'));
  assert.ok(properties.includes("'bim-dock__row-value',"));
  assert.ok(properties.includes('className="bim-dock__group-title"'));
  assert.ok(properties.includes('className="bim-dock__pending"'));

  assert.ok(dock.includes('className="bim-dock__palette-head"'));
  assert.ok(dock.includes('className="bim-dock__palette-title"'));
  assert.ok(dock.includes('className="bim-dock__more-summary"'));
  assert.ok(dock.includes('className="concept-tray concept-tray--left bim-dock"'));

  assert.equal(browser.includes('bim-dock__tabs'), false);
  assert.ok(browser.includes('className="bim-dock__search"'));
  assert.ok(browser.includes('className="bim-dock__tree"'));
});
