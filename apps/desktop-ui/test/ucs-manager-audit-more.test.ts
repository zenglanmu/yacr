// UCS Manager dialog hardening audit (part 2: catalog/source hygiene and
// stylesheet scope/touch/narrow-window contracts).
//
// Split out of `ucs-manager-audit.test.ts` to keep both test files within the
// 1000-line code-file ceiling; the assertions and semantics are unchanged.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import {
  UCS_ICON_SETTINGS_ROWS,
  UCS_ORTHO_ROWS,
  UCS_SETTINGS_ROWS,
  UCS_TABS,
} from '../src/cad/ucs-manager.ts';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');

const CJK = /[\u3400-\u4dbf\u4e00-\u9fff\u3000-\u303f\uff00-\uffef]/;
const PRODUCT = /\b(?:AutoCAD|Revit|YACR|SolidWorks|ArchiCAD|Fusion 360|BricsCAD|ZWCAD|GstarCAD|2024)\b/i;
const DEV_NOTE = /\b(?:TODO|FIXME|XXX|HACK)\b/;
const EXTRA_IO = /\b(?:fetch|XMLHttpRequest|localStorage|sessionStorage|indexedDB|WebSocket)\b|@tauri-apps|node:fs|\breadFile\b|\bwriteFile\b/;
const DIRECT_INVOKE = /\binvoke\s*\(/;
const STATUS_WRITE = /shell\.status(?:\.[A-Za-z0-9_]+)?\s*(?:=(?!=)|\+\+|--)/;

const COMPONENTS = {
  dialog: 'components/UcsManagerDialog.tsx',
  details: 'components/UcsDetailsDialog.tsx',
  model: 'cad/ucs-manager.ts',
  css: 'components/ucs-manager.css',
};

function stripComments(source) {
  return source
    .replace(/\/\*[\s\S]*?\*\//g, '')
    .replace(/^\s*\/\/.*$/gm, '');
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

function declarationsFor(css, selector) {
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

function px(value) {
  const match = /^(-?[\d.]+)px$/.exec(String(value ?? '').trim());
  return match === null ? Number.NaN : Number(match[1]);
}

const PLACEHOLDER = /\{([A-Za-z_][A-Za-z0-9_]*)\}/g;
function placeholders(text) {
  return [...String(text).matchAll(PLACEHOLDER)].map(match => match[1]).sort();
}

test('sources use only existing catalog keys and add no CJK, product copy, extra I/O or status writes', async () => {
  const dialog = await readModule(COMPONENTS.dialog);
  const details = await readModule(COMPONENTS.details);
  const model = await readModule(COMPONENTS.model);
  const css = await readModule(COMPONENTS.css);

  for (const [name, source] of [
    [COMPONENTS.dialog, dialog],
    [COMPONENTS.details, details],
    [COMPONENTS.model, model],
    [COMPONENTS.css, css],
  ]) {
    assert.equal(CJK.test(source), false, `${name}: no hardcoded CJK`);
    assert.equal(PRODUCT.test(source), false, `${name}: no product names`);
    assert.equal(DEV_NOTE.test(stripComments(source)), false, `${name}: no development notes`);
  }
  for (const [name, source] of [
    [COMPONENTS.dialog, dialog],
    [COMPONENTS.details, details],
    [COMPONENTS.model, model],
  ]) {
    const code = stripComments(source);
    assert.equal(EXTRA_IO.test(code), false, `${name}: no extra I/O`);
    assert.equal(STATUS_WRITE.test(code), false, `${name}: never writes shell.status`);
    assert.equal(DIRECT_INVOKE.test(code), false, `${name}: no direct invoke()`);
    assert.equal(code.includes('@tauri-apps'), false, `${name}: no Tauri API import`);
    assert.equal(code.includes('cad_status'), false, `${name}: no status write command`);
    assert.equal(code.includes('sendCadCommand'), false, `${name}: no raw command send`);
    assert.equal(code.includes('stepToolParameter'), false, `${name}: no tool-parameter write`);
  }
  // Pure model: no React or DOM.
  assert.equal(model.includes("from 'react'"), false);
  assert.equal(/\b(?:document|window)\./.test(stripComments(model)), false);

  // Every static catalog key referenced by the sources (plus option labels)
  // exists in both catalogs with the same placeholders; no key is invented.
  const keys = new Set();
  for (const source of [dialog, details, model]) {
    for (const match of stripComments(source).matchAll(/'([a-z][a-z0-9_]*\.[A-Za-z0-9_.]+)'/g)) {
      const key = match[1];
      if (key.startsWith('ucs_manager.') || key === 'field.loading'
        || key === 'linux.busy' || key.startsWith('dialog.options.')) keys.add(key);
    }
  }
  for (const tab of UCS_TABS) keys.add(tab.labelKey);
  for (const row of [...UCS_ICON_SETTINGS_ROWS, ...UCS_SETTINGS_ROWS]) keys.add(row.labelKey);
  for (const row of UCS_ORTHO_ROWS) keys.add(row.labelKey);
  assert.ok(keys.size > 50, 'the sources really reference the UCS catalog rows');

  for (const key of keys) {
    assert.equal(typeof en[key], 'string', `en catalog has ${key}`);
    assert.equal(typeof zh[key], 'string', `zh-CN catalog has ${key}`);
    assert.ok(en[key].trim().length > 0, `en ${key} is non-empty`);
    assert.ok(zh[key].trim().length > 0, `zh-CN ${key} is non-empty`);
    assert.equal(PRODUCT.test(en[key]), false, `en ${key} names no product`);
    assert.equal(PRODUCT.test(zh[key]), false, `zh ${key} names no product`);
    assert.deepEqual(placeholders(zh[key]), placeholders(en[key]), `${key} placeholders`);
  }
  // No new UCS catalog key was introduced: every shipped `ucs_manager.*` row is
  // referenced by these sources except the two legacy alias rows.
  const legacy = new Set(['ucs_manager.named', 'ucs_manager.restore']);
  for (const catalog of [en, zh]) {
    for (const key of Object.keys(catalog)) {
      if (!key.startsWith('ucs_manager.')) continue;
      assert.ok(keys.has(key) || legacy.has(key), `shipped key ${key} is known`);
    }
  }
  // Exit hint rows are unchanged.
  for (const key of ['draw.kind.ucsman.hint', 'draw.kind.ucs.hint']) {
    assert.equal(typeof en[key], 'string', key);
    assert.equal(typeof zh[key], 'string', key);
  }
});

test('stylesheet stays scoped, scrolls on narrow windows and keeps >=22px touch targets', async () => {
  const dialog = await readModule(COMPONENTS.dialog);
  const css = await readModule(COMPONENTS.css);
  assert.ok(dialog.includes("import './ucs-manager.css'"));
  assert.ok(dialog.includes('className="ucs-manager__backdrop"'));
  assert.ok(dialog.includes('className="ucs-manager"'));

  const selectors = selectorsOf(css);
  assert.ok(selectors.length > 0, 'the stylesheet has rules');
  for (const selector of selectors) {
    assert.ok(
      selector.startsWith('.ucs-manager') || selector.startsWith('.ucs-details'),
      `scoped selector ${selector}`,
    );
  }
  assert.equal(css.includes('@import'), false, 'no global import');
  assert.equal(CJK.test(css), false, 'no CJK in the stylesheet');
  assert.equal(PRODUCT.test(css), false, 'no product names in the stylesheet');

  // Viewport-bounded cards; bodies own scrolling.
  const backdrop = declarationsFor(css, '.ucs-manager__backdrop');
  assert.equal(backdrop.position, 'fixed');
  assert.equal(backdrop.inset, '0');
  assert.equal(backdrop.padding, '16px');
  const card = declarationsFor(css, '.ucs-manager');
  assert.equal(card.width, 'min(660px, calc(100vw - 32px))');
  assert.equal(card['max-height'], 'calc(100dvh - 32px)');
  assert.equal(card['min-width'], '0');
  assert.equal(card['min-height'], '0');
  assert.equal(card.overflow, 'hidden');
  const body = declarationsFor(css, '.ucs-manager__body');
  assert.equal(body['min-width'], '0');
  assert.equal(body['min-height'], '0');
  assert.equal(body['overflow-y'], 'auto');
  assert.equal(body['overscroll-behavior'], 'contain');
  const layout = declarationsFor(css, '.ucs-manager__layout');
  assert.equal(layout['min-width'], '0');
  // The desktop rule is the two-column grid; the media rule below overrides
  // only the columns, so pin the base rule text directly.
  assert.match(
    css,
    /\.ucs-manager__layout \{\s*display: grid;\s*grid-template-columns: minmax\(0, 1\.25fr\) minmax\(0, 1fr\);\s*gap: 10px;\s*min-width: 0;\s*min-height: 0;\s*\}/,
  );
  const tabs = declarationsFor(css, '.ucs-manager__tabs');
  assert.equal(tabs['flex-wrap'], 'wrap');
  assert.equal(tabs['min-width'], '0');
  const footer = declarationsFor(css, '.ucs-manager__footer');
  assert.equal(footer['flex-wrap'], 'wrap');
  assert.equal(footer['min-width'], '0');
  const save = declarationsFor(css, '.ucs-manager__save');
  assert.equal(save['flex-wrap'], 'wrap');
  assert.equal(save['min-width'], '0');
  assert.equal(declarationsFor(css, '.ucs-manager__panels')['min-width'], '0');
  assert.equal(declarationsFor(css, '.ucs-manager__panel')['min-width'], '0');
  assert.equal(declarationsFor(css, '.ucs-manager__group')['min-width'], '0');
  assert.equal(declarationsFor(css, '.ucs-manager__setting')['min-width'], '0');
  assert.equal(declarationsFor(css, '.ucs-manager__ortho')['table-layout'], 'fixed');
  assert.equal(declarationsFor(css, '.ucs-manager__ortho-name')['min-width'], '0');
  assert.equal(declarationsFor(css, '.ucs-manager__field select').width, '100%');
  assert.equal(declarationsFor(css, '.ucs-manager__field select')['min-width'], '0');
  assert.equal(declarationsFor(css, '.ucs-manager__save-field input').width, '100%');

  // Narrow windows stack the two columns instead of squeezing them.
  assert.match(
    css,
    /@media \(max-width: 620px\) \{\s*\.ucs-manager__layout \{ grid-template-columns: minmax\(0, 1fr\); \}\s*\}/,
  );

  // Details dialog also bounds and scrolls itself.
  const detailCard = declarationsFor(css, '.ucs-details');
  assert.equal(detailCard.width, 'min(380px, calc(100vw - 32px))');
  assert.equal(detailCard['max-height'], 'calc(100dvh - 32px)');
  assert.equal(detailCard['min-width'], '0');
  assert.equal(detailCard.overflow, 'hidden');
  const detailBody = declarationsFor(css, '.ucs-details__body');
  assert.equal(detailBody['min-width'], '0');
  assert.equal(detailBody['overflow-y'], 'auto');
  assert.equal(detailBody['overflow-x'], 'hidden');
  assert.equal(detailBody['overscroll-behavior'], 'contain');
  const detailFooter = declarationsFor(css, '.ucs-details__footer');
  assert.equal(detailFooter['flex-wrap'], 'wrap');
  assert.equal(detailFooter['min-width'], '0');

  // Touch targets: every button, icon button, tab, row, input, select and
  // checkbox label is >=22px in its smallest dimension.
  const touch = [
    ['.ucs-manager .ui-button', 'min-height'],
    ['.ucs-manager .ui-icon-button', 'min-width'],
    ['.ucs-manager .ui-icon-button', 'min-height'],
    ['.ucs-details .ui-button', 'min-height'],
    ['.ucs-details .ui-icon-button', 'min-width'],
    ['.ucs-details .ui-icon-button', 'min-height'],
    ['.ucs-manager__tab', 'height'],
    ['.ucs-manager__row', 'min-height'],
    ['.ucs-manager__ortho-name', 'min-height'],
    ['.ucs-manager__setting', 'min-height'],
    ['.ucs-manager__save-field input', 'min-height'],
    ['.ucs-manager__field select', 'min-height'],
  ];
  for (const [selector, property] of touch) {
    const value = px(declarationsFor(css, selector)[property]);
    assert.ok(value >= 22, `${selector} ${property} is ${value}px, expected >=22px`);
  }
});
