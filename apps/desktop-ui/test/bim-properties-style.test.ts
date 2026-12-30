// BIM Properties palette visual contracts (2026 light palette).
//
// The desktop-UI tests read stylesheets as text and pin the measured choices
// that give the BIM Properties palette its reference rhythm: a white, hairline
// framed Type Selector well, a #f0f0f0 category band with hairline edges and a
// right-aligned expanded chevron, white 22px rows on a 52% label column, a
// right-aligned footer action, and a no-selection / pending / error treatment.
// Every rule in the Properties block must stay on a property-only
// `.bim-dock__*` selector; markup, ARIA and interaction hooks stay unchanged.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';

function escapeRegExp(text) {
  return text.replace(/[.*+?^${}()|[\]\\]/g, '\\$&');
}

/** Declarations of every rule whose selector occupies its own line prefix. */
function declarations(css, selector) {
  const pattern = new RegExp(`(?:^|\\n)\\s*${escapeRegExp(selector)}\\s*\\{([^}]*)\\}`, 'g');
  const out = {};
  let match;
  while ((match = pattern.exec(css)) !== null) {
    const body = match[1].replace(/\/\*[\s\S]*?\*\//g, '');
    for (const part of body.split(';')) {
      const colon = part.indexOf(':');
      if (colon < 0) continue;
      out[part.slice(0, colon).trim()] = part.slice(colon + 1).replace(/\s+/g, ' ').trim();
    }
  }
  return out;
}

/** Every individual selector in a stylesheet chunk, comments stripped. */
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

/** The Properties section of `dock.css` up to the Project Browser section. */
function propertiesBlock(css) {
  const start = css.indexOf('/* Properties');
  const end = css.indexOf('/* Project Browser');
  assert.ok(start >= 0 && end > start, 'the Properties block is delimited in dock.css');
  return css.slice(start, end);
}

test('the properties tokens keep the sampled light grey surfaces', async () => {
  const css = await readModule('domains/bim/dock.css');
  const tokens = declarations(css, '.bim-dock');
  assert.equal(tokens['--bim-dock-body-bg'], '#f5f5f5');
  assert.equal(tokens['--bim-dock-props-group-bg'], '#f0f0f0');
  assert.equal(tokens['--bim-dock-props-group-edge'], '#d9d9d9');
  assert.equal(tokens['--bim-dock-head-bg'], '#d9d9d9');
  assert.equal(tokens['--bim-dock-head-rule'], '#bbbbbb');
  assert.equal(tokens['--bim-dock-field-edge'], '#a6a6a6');
  const error = declarations(css, '.bim-dock__error');
  assert.equal(error.color, 'var(--danger)', 'the semantic error colour stays available');
});

test('the Type Selector is a white hairline well with a 26px select field', async () => {
  const props = propertiesBlock(await readModule('domains/bim/dock.css'));

  const well = declarations(props, '.bim-dock__type');
  assert.equal(well.display, 'flex');
  assert.equal(well['flex-direction'], 'column');
  assert.equal(well.gap, '3px');
  assert.equal(well.padding, '6px 6px 5px');
  assert.equal(well.border, '1px solid var(--bim-dock-head-rule)');
  assert.equal(well['border-radius'], '0');
  assert.equal(well.background, '#ffffff');

  const caption = declarations(props, '.bim-dock__caption');
  assert.equal(caption.color, '#666666');
  assert.equal(caption['font-size'], '10px');
  assert.equal(caption['text-transform'], 'none');

  const field = declarations(props, '.bim-dock__type-field');
  assert.equal(field['min-height'], '26px');
  assert.equal(field.padding, '0 24px 0 7px');
  assert.equal(field.border, '1px solid var(--bim-dock-field-edge)');
  assert.equal(field['border-radius'], '0');
  assert.equal(field['background-color'], '#ffffff');
  assert.equal(field.appearance, 'none');
  assert.equal(field['-webkit-appearance'], 'none');
  assert.equal(field['background-position'], 'right 7px center');
  assert.equal(field['background-size'], '10px 6px');
  assert.match(field['background-image'] ?? '', /^url\("data:image\/svg\+xml,/);
  assert.equal(field.color, '#303030');
  assert.equal(field['font-size'], '11.5px');

  const disabled = declarations(props, '.bim-dock__type-field:disabled');
  assert.equal(disabled.opacity, '1');
  assert.equal(disabled['border-color'], 'var(--bim-dock-field-edge)');
  assert.equal(disabled['background-color'], '#ffffff');
  assert.equal(disabled['-webkit-text-fill-color'], '#303030');
  assert.equal(disabled.cursor, 'default');
});

test('the category band is a light grey bordered header with a right-aligned chevron', async () => {
  const props = propertiesBlock(await readModule('domains/bim/dock.css'));

  const title = declarations(props, '.bim-dock__group-title');
  assert.equal(title.display, 'flex');
  assert.equal(title['align-items'], 'center');
  assert.equal(title.gap, '4px');
  assert.equal(title['min-height'], '21px');
  assert.equal(title.margin, '2px -6px 0');
  assert.equal(title.padding, '2px 4px 2px 7px');
  assert.equal(title['border-top'], '1px solid var(--bim-dock-props-group-edge)');
  assert.equal(title['border-bottom'], '1px solid var(--bim-dock-props-group-edge)');
  assert.equal(title.background, 'var(--bim-dock-props-group-bg)');
  assert.equal(title.color, '#303030');
  assert.equal(title['font-size'], '11px');
  assert.equal(title['font-weight'], '600');

  const label = declarations(props, '.bim-dock__group-label');
  assert.equal(label.flex, '1 1 auto');
  assert.equal(label['min-width'], '0');
  assert.equal(label['text-overflow'], 'ellipsis');
  assert.equal(label['white-space'], 'nowrap');

  const chevron = declarations(props, '.bim-dock__group-title .icon');
  assert.equal(chevron.flex, 'none');
  assert.equal(chevron.color, '#5c5c5c');
});

test('property rows are 22px white lines with a 52% label column and hover state', async () => {
  const props = propertiesBlock(await readModule('domains/bim/dock.css'));

  const rows = declarations(props, '.bim-dock__rows');
  assert.equal(rows.display, 'flex');
  assert.equal(rows['flex-direction'], 'column');
  assert.equal(rows.background, '#ffffff');

  const row = declarations(props, '.bim-dock__row');
  assert.equal(row.display, 'grid');
  assert.equal(row['grid-template-columns'], 'minmax(84px, 52%) minmax(0, 1fr)');
  assert.equal(row['min-height'], '22px');
  assert.equal(row['align-items'], 'stretch');
  assert.equal(row['border-bottom'], '1px solid #ececec');

  const label = declarations(props, '.bim-dock__row-label');
  assert.equal(label.display, 'flex');
  assert.equal(label['align-items'], 'center');
  assert.equal(label.padding, '0 6px 0 7px');
  assert.equal(label['border-right'], '1px solid #ececec');
  assert.equal(label.color, '#555555');
  assert.equal(label['font-size'], '11px');
  assert.equal(label['line-height'], '21px');

  const value = declarations(props, '.bim-dock__row-value');
  assert.equal(value.display, 'flex');
  assert.equal(value['align-items'], 'center');
  assert.equal(value.padding, '0 4px');
  assert.equal(value.border, '0');
  assert.equal(value.background, 'transparent');
  assert.equal(value.color, 'var(--bim-dock-ink)');
  assert.equal(value['font-size'], '11px');
  assert.equal(value['line-height'], '21px');
  assert.equal(value['text-overflow'], 'ellipsis');

  const empty = declarations(props, '.bim-dock__row-value.is-empty');
  assert.equal(empty.color, '#8a8a8a');
  assert.equal(empty['text-align'], 'center');
  assert.equal(empty['justify-content'], 'center');

  const hover = declarations(props, '.bim-dock__properties .bim-dock__row:hover');
  assert.equal(hover.background, '#f0f0f0');
});

test('the selection strip, pending note and footer action match the reference chrome', async () => {
  const props = propertiesBlock(await readModule('domains/bim/dock.css'));

  const count = declarations(props, '.bim-dock__properties .bim-dock__count');
  assert.equal(count.margin, '0 -6px');
  assert.equal(count.padding, '2px 8px 3px');
  assert.equal(count['border-bottom'], '1px solid #d0d0d0');
  assert.equal(count.background, 'var(--bim-dock-body-bg)');
  assert.equal(count.color, '#303030');
  assert.equal(count['font-weight'], '600');

  const hint = declarations(props, '.bim-dock__properties .bim-dock__hint');
  assert.equal(hint.color, '#666666');
  assert.equal(hint['font-size'], '10.5px');
  assert.equal(hint['line-height'], '1.4');

  const sectionTitle = declarations(props, '.bim-dock__section-title');
  assert.equal(sectionTitle['border-bottom'], '1px solid #d0d0d0');
  assert.equal(sectionTitle.color, '#303030');
  assert.equal(sectionTitle['font-weight'], '600');

  const pending = declarations(props, '.bim-dock__pending');
  assert.equal(pending.border, '1px solid #d9d9d9');
  assert.equal(pending['border-left'], '3px solid var(--bim-dock-field-edge)');
  assert.equal(pending.background, '#f0f0f0');
  assert.equal(pending['border-radius'], '0');

  const typeSection = declarations(props, '.bim-dock__type-section');
  assert.equal(typeSection.display, 'flex');
  assert.equal(typeSection['flex-direction'], 'column');
  assert.equal(typeSection.gap, '4px');

  const action = declarations(props, '.bim-dock__action');
  assert.equal(action['min-height'], '24px');
  assert.equal(action['min-width'], '86px');
  assert.equal(action['margin-left'], 'auto');
  assert.equal(action.padding, '0 12px');
  assert.equal(action.border, '1px solid var(--bim-dock-field-edge)');
  assert.equal(action.background, '#ffffff');
  assert.equal(action['border-radius'], '2px');
});

test('every rule in the Properties block stays on the property palette scope', async () => {
  const css = await readModule('domains/bim/dock.css');
  const props = propertiesBlock(css);
  const allowed = /^\.bim-dock__(?:properties|type(?:-[a-z]+)*|caption|hint|count|section-title|group|group-title|group-label|pset(?:-[a-z]+)*|rows|row|row-label|row-value|row-edit(?:-[a-z]+)*|pending|action)(?![\w-])/;
  const list = selectors(props);
  assert.ok(list.length > 20, 'the properties block is parsed');
  for (const selector of list) {
    assert.ok(selector.startsWith('.bim-dock__'), `property-owned selector: ${selector}`);
    assert.ok(allowed.test(selector), `property palette scope: ${selector}`);
    assert.equal(/^(?:\*|html|body|:root)\b/.test(selector), false, `no global leak: ${selector}`);
  }
  assert.equal(/\.(?:properties__|palette__|ribbon__|viewbar__|statusbar__|ui-button)\b/.test(props), false);
  assert.equal(/@media|@import/.test(props), false, 'no new conditional or external rule');
  assert.ok(css.includes('.bim-dock__palette-body'), 'the shared dock scroll region stays intact');
  assert.ok(css.includes('overflow-y: auto;'), 'the palette body still scrolls');
});

test('markup, ARIA, keys and interactions of the properties body are preserved', async () => {
  const source = await readModule('domains/bim/properties-body.tsx');

  assert.ok(source.includes('className="bim-dock__type"'));
  assert.ok(source.includes('className="bim-dock__caption"'));
  assert.ok(source.includes('className="bim-dock__type-field"'));
  assert.ok(source.includes('<select'));
  assert.ok(source.includes('className="bim-dock__group-title"'));
  assert.ok(source.includes('className="bim-dock__group-label"'));
  assert.ok(source.includes('<Icon name="chevronUp" size={11} />'));
  assert.ok(source.includes('className="bim-dock__pset-toggle"'));
  assert.ok(source.includes('aria-expanded={!collapsed}'));
  assert.ok(source.includes('aria-controls={collapsed ? undefined : listId}'));
  assert.ok(source.includes('className="bim-dock__row-label"'));
  assert.ok(source.includes("'bim-dock__row-value',"));
  assert.ok(source.includes('className="bim-dock__hint bim-dock__count"'));
  assert.ok(source.includes('className="bim-dock__pending"'));
  assert.ok(source.includes('className="bim-dock__type-section"'));
  assert.ok(source.includes('className="bim-dock__action"'));

  assert.ok(source.includes('id="bim-dock-type-selector"'));
  assert.ok(source.includes('htmlFor="bim-dock-type-selector"'));
  assert.ok(source.includes("aria-label={t('bim.dock.properties.type_selector')}"));
  assert.ok(source.includes('aria-describedby="bim-dock-type-pending"'));
  assert.ok(source.includes('id="bim-dock-type-pending"'));
  assert.equal(source.includes('readOnly'), false, 'the Type Selector is no longer a read-only input');
  assert.ok(source.includes('disabled={disabled}'));
  assert.ok(source.includes('value={value}'));
  assert.ok(source.includes('role="status"'));
  assert.ok(source.includes('onClick={() => shell.runAction(SHELL_ACTIONS.properties)}'));
  assert.ok(source.includes('data-palette={id}'));
  assert.ok(source.includes("data-open={open ? 'true' : 'false'}"));
  assert.ok(source.includes('aria-expanded={open}'));
  assert.ok(source.includes('onClick={() => onToggle(id)}'));
  assert.ok(source.includes('groupSelectionRows(selection.rows)'));
  assert.ok(source.includes('const value = selectionValue(row)'));

  const keys = [...new Set(
    [...source.matchAll(/t\('(bim\.dock\.properties\.[a-z_]+)'/g)].map(match => match[1]),
  )].sort();
  assert.deepEqual(keys, [
    'bim.dock.properties.count',
    'bim.dock.properties.instance',
    'bim.dock.properties.mixed',
    'bim.dock.properties.no_rows',
    'bim.dock.properties.no_selection',
    'bim.dock.properties.open',
    'bim.dock.properties.type',
    'bim.dock.properties.type_pending',
    'bim.dock.properties.type_selector',
    'bim.dock.properties.type_selector_pending',
    'bim.dock.properties.type_selector_value',
  ]);
  for (const locale of ['zh-CN', 'en']) {
    const catalog = await readCatalog(locale);
    for (const key of keys) {
      assert.equal(typeof catalog[key], 'string', `${locale} keeps ${key}`);
    }
  }
});

test('the properties palette stores no external image and names no vendor product', async () => {
  const css = await readModule('domains/bim/dock.css');
  const props = propertiesBlock(css);
  const source = await readModule('domains/bim/properties-body.tsx');

  assert.equal(/(?:Autodesk|Revit|RVT|AutoCAD)/i.test(props), false, 'no product name in styles');
  assert.equal(/(?:Autodesk|Revit|RVT|AutoCAD)/.test(source), false, 'no product name in markup');
  assert.equal(/url\(\s*["']?https?:/.test(props), false, 'no hotlinked image');
  const urls = [...props.matchAll(/url\(([^)]+)\)/g)].map(match => match[1].trim());
  assert.ok(urls.length > 0, 'the Type Selector caret stays an inline glyph');
  for (const url of urls) {
    assert.ok(url.startsWith('"data:image/svg+xml,'), `inline generated SVG only: ${url.slice(0, 60)}`);
  }
});
