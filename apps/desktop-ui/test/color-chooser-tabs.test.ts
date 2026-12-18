// Select Color three tabs: pure RGB/hex/HSL helpers plus the component's source
// contract (the suite has no DOM, so the component is read as text).
import test from 'node:test';
import assert from 'node:assert/strict';
import {
  formatRgbCsv,
  hexToRgb,
  hslToRgb,
  parseColorChannel,
  parseHslFields,
  parseHue,
  parsePercent,
  parseRgbFields,
  rgbToHex,
  rgbToHsl,
  supportsTrueColor,
  trueColorPick,
} from '../src/color/true-color.ts';
import { colorPayload } from '../src/layers/layer-attributes.ts';
import { readCatalog, readCss, readModule } from './helpers.ts';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');

// --- RGB ↔ hex ---------------------------------------------------------

test('channel validation accepts only whole numbers in range', () => {
  assert.equal(parseColorChannel('0'), 0);
  assert.equal(parseColorChannel('255'), 255);
  assert.equal(parseColorChannel(' 42 '), 42);
  for (const invalid of ['', ' ', '-1', '256', '999', '1.5', '+5', '0x10', '1e2', 'abc', '12a']) {
    assert.equal(parseColorChannel(invalid), null, JSON.stringify(invalid));
  }
  assert.equal(parseColorChannel(null), null);
  assert.equal(parseColorChannel(7), null);
});

test('rgbToHex emits lowercase #rrggbb and refuses out-of-range channels', () => {
  assert.equal(rgbToHex(66, 181, 189), '#42b5bd');
  assert.equal(rgbToHex(0, 0, 0), '#000000');
  assert.equal(rgbToHex(255, 255, 255), '#ffffff');
  assert.equal(rgbToHex(15, 0, 255), '#0f00ff');
  for (const bad of [[256, 0, 0], [-1, 0, 0], [1.5, 0, 0], ['1', 0, 0], [0, 0, 999]]) {
    assert.equal(rgbToHex(...bad), null, bad.join(','));
  }
});

test('hexToRgb parses #rrggbb case-insensitively and refuses other forms', () => {
  assert.deepEqual(hexToRgb('#42b5bd'), { r: 66, g: 181, b: 189 });
  assert.deepEqual(hexToRgb('#42B5BD'), { r: 66, g: 181, b: 189 });
  assert.deepEqual(hexToRgb(' #000000 '), { r: 0, g: 0, b: 0 });
  for (const invalid of ['#fff', 'red', '#gggggg', '42b5bd', '#42b5bd00', '', null, undefined]) {
    assert.equal(hexToRgb(invalid), null, String(invalid));
  }
});

test('the RGB field triple parses as one draft and formats the CSV readout', () => {
  assert.deepEqual(parseRgbFields({ r: '66', g: '181', b: '189' }), { r: 66, g: 181, b: 189 });
  assert.equal(parseRgbFields({ r: '66', g: '', b: '189' }), null);
  assert.equal(parseRgbFields({ r: '66', g: '256', b: '189' }), null);
  assert.equal(formatRgbCsv({ r: 76, g: 153, b: 133 }), '76,153,133');
  assert.equal(formatRgbCsv(null), '');
});

// --- HSL ↔ RGB ---------------------------------------------------------

test('HSL fields parse hue 0..360 and saturation/luminance 0..100', () => {
  assert.equal(parseHue('184'), 184);
  assert.equal(parseHue('360'), 360);
  assert.equal(parseHue('361'), null);
  assert.equal(parseHue('-1'), null);
  assert.equal(parsePercent('48'), 48);
  assert.equal(parsePercent('100'), 100);
  assert.equal(parsePercent('101'), null);
  assert.deepEqual(parseHslFields({ h: '184', s: '48', l: '50' }), { h: 184, s: 48, l: 50 });
  assert.equal(parseHslFields({ h: '184', s: '48', l: '150' }), null);
});

test('RGB and HSL convert in both directions like the official True Color fields', () => {
  // The 2024 True Color screenshot's own numbers: 66,181,189 ↔ 184,48,50.
  assert.deepEqual(rgbToHsl({ r: 66, g: 181, b: 189 }), { h: 184, s: 48, l: 50 });
  assert.deepEqual(hslToRgb({ h: 184, s: 48, l: 50 }), { r: 66, g: 181, b: 189 });
  assert.deepEqual(rgbToHsl({ r: 255, g: 0, b: 0 }), { h: 0, s: 100, l: 50 });
  assert.deepEqual(rgbToHsl({ r: 0, g: 255, b: 0 }), { h: 120, s: 100, l: 50 });
  assert.deepEqual(rgbToHsl({ r: 0, g: 0, b: 255 }), { h: 240, s: 100, l: 50 });
  assert.deepEqual(rgbToHsl({ r: 0, g: 0, b: 0 }), { h: 0, s: 0, l: 0 });
  assert.deepEqual(rgbToHsl({ r: 255, g: 255, b: 255 }), { h: 0, s: 0, l: 100 });
  assert.deepEqual(hslToRgb({ h: 0, s: 0, l: 50 }), { r: 128, g: 128, b: 128 });
  assert.deepEqual(hslToRgb({ h: 360, s: 100, l: 50 }), { r: 255, g: 0, b: 0 });
  // Round trip through the integer fields stays within one step per channel.
  for (const rgb of [{ r: 10, g: 20, b: 30 }, { r: 240, g: 120, b: 60 }, { r: 1, g: 128, b: 254 }]) {
    const back = hslToRgb(rgbToHsl(rgb));
    assert.ok(Math.abs(back.r - rgb.r) <= 2, `${JSON.stringify(rgb)} r`);
    assert.ok(Math.abs(back.g - rgb.g) <= 2, `${JSON.stringify(rgb)} g`);
    assert.ok(Math.abs(back.b - rgb.b) <= 2, `${JSON.stringify(rgb)} b`);
  }
});

// --- the caller's grammar decides --------------------------------------

test('true color is available only when the caller grammar accepts #rrggbb', () => {
  assert.equal(supportsTrueColor(undefined), false);
  assert.equal(supportsTrueColor(colorPayload), true, 'the layer grammar routes #rrggbb');
  assert.equal(supportsTrueColor(text => (text.startsWith('aci:') ? text : '')), false);
  assert.equal(supportsTrueColor(() => { throw new Error('refused'); }), false);
  assert.equal(supportsTrueColor(() => ''), false);
});

test('a true color pick is handed back through the caller grammar, never raw', () => {
  // Lowercase draft in, the caller's own normalisation out (layer grammar uppercases).
  assert.equal(trueColorPick(colorPayload, '#ff7f00'), '#FF7F00');
  assert.equal(trueColorPick(undefined, '#ff7f00'), '');
  assert.equal(trueColorPick(text => (text === '#ff0000' ? 'accepted' : ''), '#ff0000'), 'accepted');
  assert.equal(trueColorPick(text => (text === '#ff0000' ? 'accepted' : ''), '#00ff00'), '');
  // The tab only produces lowercase #rrggbb; uppercase is not a draft it sends.
  assert.equal(trueColorPick(colorPayload, '#FF7F00'), '');
  assert.equal(trueColorPick(colorPayload, '#fff'), '');
});

// --- the component's source contract -----------------------------------

test('the three tabs sit in the official 2024 order with their labels', async () => {
  const code = await readModule('components/ColorChooser.tsx');
  const indexAt = code.indexOf("labelKey: 'color.tab.index'");
  const trueAt = code.indexOf("labelKey: 'color.tab.true'");
  const booksAt = code.indexOf("labelKey: 'color.tab.books'");
  assert.ok(indexAt > 0 && trueAt > indexAt && booksAt > trueAt, 'Index → True → Color Books');
  assert.equal(en['color.tab.index'], 'Index Color');
  assert.equal(en['color.tab.true'], 'True Color');
  assert.equal(en['color.tab.books'], 'Color Books');
  assert.ok(code.includes('role="tablist"'));
  assert.ok(code.includes('role="tab"'));
  assert.ok(code.includes('role="tabpanel"'));
  assert.ok(code.includes('aria-selected={tab === entry.id}'));
  assert.ok(code.includes('tabIndex={tab === entry.id ? 0 : -1}'));
  assert.ok(code.includes('aria-controls={`color-chooser-panel-${entry.id}`}'));
  assert.ok(code.includes('onTabKeyDown(event, index)'));
});

test('the Index tab keeps the existing symbols, ACI grid and custom entry', async () => {
  const code = await readModule('components/ColorChooser.tsx');
  assert.ok(code.includes("id={symbolicId}>{t('color.symbolic')}"));
  assert.ok(code.includes("id={paletteId}>{t('color.palette')}"));
  assert.ok(code.includes('COLOR_GRID.map(cell => ('));
  assert.ok(code.includes('onClick={() => onPick(aciChoice(cell.index))}'));
  assert.ok(code.includes("id={customId}"));
  assert.ok(code.includes("t('color.custom_label')"));
  assert.ok(code.includes("t('color.custom_hint')"));
  // Official readouts are derived from the current value, not from a fixed sample.
  assert.ok(code.includes("t('color.aci_readout', { value: indexReadout })"));
  assert.ok(code.includes("t('color.rgb_readout', { value: rgbReadout })"));
  assert.ok(code.includes('const indexReadout = selected !== null ? String(selected) : NO_READOUT;'));
  assert.ok(code.includes('const rgbReadout = formatRgbCsv(currentRgb) || NO_READOUT;'));
});

test('the True Color tab is gated by the caller grammar and writes through it', async () => {
  const code = await readModule('components/ColorChooser.tsx');
  assert.ok(code.includes('const trueColorEnabled = supportsTrueColor(custom);'));
  assert.ok(code.includes("const trueColorNext = trueHex ? trueColorPick(custom, trueHex) : '';"));
  assert.ok(code.includes('const next = trueColorPick(custom, trueHex);'));
  assert.ok(code.includes('disabled={!trueColorEnabled}'));
  assert.ok(code.includes('disabled={!trueColorValid}'));
  assert.ok(code.includes("t('color.true_color.unavailable')"));
  assert.ok(code.includes("t('color.true_color.invalid')"));
  // Every field is one labelled 0..255 integer draft; the preview paints the draft.
  for (const key of ['hue', 'saturation', 'luminance', 'red', 'green', 'blue']) {
    assert.ok(code.includes(`t('color.true_color.${key}')`), `field label ${key}`);
  }
  assert.ok(code.includes('const previewHex = trueColorEnabled && trueHex ? trueHex : \'\';'));
  assert.ok(code.includes('color-chooser__true-preview'));
  // No raw hex ever reaches onPick without the caller's grammar in between.
  assert.equal(code.includes('onPick(trueHex'), false);
  assert.equal(code.includes('onPick(trueColorNext'), false);
});

test('the Color Books tab is a disabled placeholder with a pending note', async () => {
  const code = await readModule('components/ColorChooser.tsx');
  assert.ok(code.includes("t('color.books.color_book')"));
  assert.ok(code.includes("t('color.books.pending')"));
  assert.ok(code.includes("placeholder={t('color.books.none')}"));
  const books = code.slice(code.indexOf("tab === 'books'"), code.indexOf('</div>', code.indexOf("tab === 'books'")));
  assert.ok(books.includes('disabled'));
  assert.ok(books.includes('readOnly'));
  // No fabricated book names or swatches.
  assert.equal(code.includes('DIC COLOR'), false);
  assert.equal(code.includes('PANTONE'), false);
  assert.equal(books.includes('onClick'), false);
  assert.equal(books.includes('onChange'), false);
});

test('the tabbed chooser keeps the popover rules and carries no hardcoded CJK', async () => {
  const code = await readModule('components/ColorChooser.tsx');
  // Still an anchored portalled popover with no backdrop and the existing notices.
  assert.ok(code.includes("import { createPortal } from 'react-dom';"));
  assert.ok(code.includes('createPortal(') && code.includes('document.body'));
  assert.ok(code.includes("document.addEventListener('pointerdown', onPointerDown, true);"));
  assert.ok(code.includes("if (event.key !== 'Escape') return;"));
  assert.ok(code.includes('const onBlur = (event: React.FocusEvent<HTMLDivElement>) => {'));
  for (const name of ['components/ColorChooser.tsx', 'color/true-color.ts']) {
    const source = await readModule(name);
    assert.equal(/[\u3400-\u9fff\uf900-\ufaff]/.test(source), false, `${name}: no hardcoded CJK`);
  }
  assert.equal(code.includes('invoke('), false, 'no direct IPC');
  assert.equal(code.includes('cad_set_'), false, 'no IPC name');
});

test('the tab styles live in the chooser block and keep the surface tokens', async () => {
  const css = await readCss();
  const start = css.indexOf('/* Color chooser');
  const end = css.indexOf('/* File info', start);
  const block = css.slice(start, end);
  for (const selector of [
    '.color-chooser__tabs',
    '.color-chooser__tab',
    '.color-chooser__panel',
    '.color-chooser__readout',
    '.color-chooser__channels',
    '.color-chooser__true-preview',
    '.color-chooser__unavailable',
  ]) {
    assert.ok(block.includes(selector), `chooser block has ${selector}`);
  }
  assert.ok(block.includes("[aria-selected='true']"));
  assert.ok(block.includes('position: fixed'));
  assert.ok(block.includes('var(--line-soft)'));
  assert.ok(block.includes('var(--accent)'));
});

test('every new tab label and readout exists in both catalogs', () => {
  const keys = [
    'color.palette',
    'color.tabs.label',
    'color.tab.index',
    'color.tab.true',
    'color.tab.books',
    'color.aci_readout',
    'color.rgb_readout',
    'color.true_color.hsl_group',
    'color.true_color.hue',
    'color.true_color.saturation',
    'color.true_color.luminance',
    'color.true_color.stored',
    'color.true_color.red',
    'color.true_color.green',
    'color.true_color.blue',
    'color.true_color.preview',
    'color.true_color.hex',
    'color.true_color.invalid',
    'color.true_color.unavailable',
    'color.true_color.apply',
    'color.true_color.hint',
    'color.books.color_book',
    'color.books.none',
    'color.books.pending',
  ];
  for (const key of keys) {
    assert.equal(typeof zh[key], 'string', `zh-CN missing ${key}`);
    assert.equal(typeof en[key], 'string', `en missing ${key}`);
    assert.ok(zh[key].trim().length > 0 && en[key].trim().length > 0, key);
    const placeholders = text => (text.match(/\{[A-Za-z_][A-Za-z0-9_]*\}/g) ?? []).sort().join(',');
    assert.equal(placeholders(zh[key]), placeholders(en[key]), `${key} placeholders match`);
  }
  assert.equal(en['color.aci_readout'].includes('{value}'), true);
  assert.equal(zh['color.aci_readout'].includes('{value}'), true);
  assert.equal(en['color.rgb_readout'].includes('{value}'), true);
  assert.equal(zh['color.rgb_readout'].includes('{value}'), true);
  assert.match(en['color.palette'], /AutoCAD Color Index \(ACI\):/);
  assert.match(zh['color.palette'], /ACI/);
});
