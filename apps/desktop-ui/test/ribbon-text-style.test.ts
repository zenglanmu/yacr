// Annotate > Text panel Text Style / text height / Find text contract: the
// gallery descriptor on the panel, the pure `cad_status.currentProperties`
// projection (no data -> no control), and the component's real
// `SETVAR TEXTSTYLE`, `SETVAR TEXTSIZE` and `FIND` dispatch through the one
// command funnel.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readCss, readModule } from './helpers.ts';
import {
  TEXT_STYLE_GALLERY,
  galleryMenuId,
  textHeightSetCommand,
  textHeightText,
  textStyleGalleryView,
  textStyleSetCommand,
} from '../src/ribbon/gallery.ts';
import { ANNOTATE_TEXT_PANEL } from '../src/ribbon/panel-items.ts';
import { RIBBON_TABS } from '../src/ribbon/ribbon-model.ts';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');

const loaded = { documentLabel: 'fixture.dwg', loading: false };

const props = (overrides = {}) => ({
  colorAci: 256,
  textStyle: 'Standard',
  textStyleOptions: ['Standard', 'Title'],
  textHeight: 0.2,
  ...overrides,
});

test('the Text Style gallery descriptor sits on the Annotate Text panel and keeps every item slot', () => {
  assert.equal(TEXT_STYLE_GALLERY.kind, 'textStyle');
  assert.equal(TEXT_STYLE_GALLERY.id, 'text-style-gallery');
  assert.equal(ANNOTATE_TEXT_PANEL.gallery, TEXT_STYLE_GALLERY);
  assert.equal(galleryMenuId('text'), 'text:gallery');
  for (const key of [
    TEXT_STYLE_GALLERY.labelKey,
    TEXT_STYLE_GALLERY.hintKey,
    'ribbon.current_text_style.current',
    'ribbon.current_text_style.list',
    'ribbon.current_text_style.invalid_name',
    'ribbon.text_height',
    'ribbon.text_height.hint',
    'ribbon.find_text',
    'ribbon.find_text.hint',
  ]) {
    assert.equal(typeof zh[key], 'string', `zh-CN ${key}`);
    assert.equal(typeof en[key], 'string', `en ${key}`);
    assert.ok(zh[key].trim() && en[key].trim(), key);
  }
  assert.ok(en['ribbon.current_text_style.current'].includes('{style}'));
  assert.ok(zh['ribbon.current_text_style.current'].includes('{style}'));
  // The gallery is a panel control, not a command item: the existing Text panel
  // buttons keep their exact slots and order.
  assert.deepEqual(ANNOTATE_TEXT_PANEL.items.map(item => item.id), [
    'TEXT', 'MTEXT', 'SCALETEXT', 'TORIENT', 'TCASE', 'TXT2MTXT', 'TEXTMASK', 'TEXTUNMASK',
    'FIND', 'STYLE', 'FONTS',
  ]);
  assert.equal(ANNOTATE_TEXT_PANEL.items.some(item => 'gallery' in item), false);
  const carriers = RIBBON_TABS.flatMap(tab => tab.panels).filter(panel => panel.gallery?.kind === 'textStyle');
  assert.deepEqual(carriers.map(panel => panel.id), ['text']);
});

test('the gallery projection reads currentProperties.textStyle/options and renders nothing without data', () => {
  assert.equal(textStyleGalleryView(null), null);
  assert.equal(textStyleGalleryView(undefined), null);
  assert.equal(textStyleGalleryView({ ...loaded, loading: true, currentProperties: props() }), null);
  assert.equal(textStyleGalleryView({ loading: false, currentProperties: props() }), null, 'no document');
  assert.equal(textStyleGalleryView({ ...loaded, documentLabel: null, currentProperties: props() }), null);
  assert.equal(textStyleGalleryView({ ...loaded }), null, 'older host omits currentProperties');
  assert.equal(textStyleGalleryView({ ...loaded, currentProperties: {} }), null, 'no current textStyle');
  assert.equal(textStyleGalleryView({ ...loaded, currentProperties: props({ textStyle: '  ' }) }), null);
  assert.equal(textStyleGalleryView({ ...loaded, currentProperties: props({ textStyleOptions: [] }) }), null);
  assert.equal(textStyleGalleryView({ ...loaded, currentProperties: props({ textStyleOptions: [1, ''] }) }), null);

  const view = textStyleGalleryView({
    ...loaded,
    currentProperties: props({
      textStyle: 'Title',
      textStyleOptions: ['Standard', 'Title', 'Bad\nName'],
    }),
  });
  assert.ok(view);
  assert.equal(view.current, 'Title');
  assert.deepEqual(view.rows.map(entry => [entry.name, entry.current, entry.selectable]), [
    ['Standard', false, true],
    ['Title', true, true],
    ['Bad\nName', false, false],
  ]);
  // The table spelling is matched case-insensitively against the host token.
  const caseInsensitive = textStyleGalleryView({
    ...loaded,
    currentProperties: props({ textStyle: 'standard', textStyleOptions: ['Standard'] }),
  });
  assert.equal(caseInsensitive.rows[0].current, true);
});

test('the command builders mirror the host TEXTSTYLE and TEXTSIZE grammars', () => {
  assert.equal(textStyleSetCommand('Detail'), 'SETVAR TEXTSTYLE Detail');
  assert.equal(textStyleSetCommand('My Style'), 'SETVAR TEXTSTYLE My Style');
  assert.equal(textStyleSetCommand('  Title  '), 'SETVAR TEXTSTYLE Title');
  for (const refused of ['', '  ', 'Bad\nStyle', 'Bad\tStyle', 'Bad\x00Style']) {
    assert.equal(textStyleSetCommand(refused), null, JSON.stringify(refused));
  }
  assert.equal(textHeightSetCommand('2.5'), 'SETVAR TEXTSIZE 2.5');
  assert.equal(textHeightSetCommand('0.2000'), 'SETVAR TEXTSIZE 0.2000');
  assert.equal(textHeightSetCommand(' 10 '), 'SETVAR TEXTSIZE 10');
  for (const refused of [
    '', '  ', '0', '0.0', '-1', '+1', '1e3', '.5', '1.', '1 2', 'abc', 'NaN', 'Infinity', '0.000',
  ]) {
    assert.equal(textHeightSetCommand(refused), null, refused);
  }
  assert.equal(textHeightText(0.2), '0.2000');
  assert.equal(textHeightText(2.5), '2.5000');
  for (const absent of [undefined, null, 0, -1, NaN, Infinity]) {
    assert.equal(textHeightText(absent), '');
  }
});

test('the component dispatches SETVAR TEXTSTYLE/TEXTSIZE and FIND through the shell funnel', async () => {
  const component = await readModule('components/RibbonTextStyle.tsx');
  const ribbon = await readModule('components/Ribbon.tsx');
  assert.ok(ribbon.includes("import { RibbonTextStyle } from './RibbonTextStyle.tsx'"));
  assert.ok(ribbon.includes("panel.gallery?.kind === 'textStyle'"));
  assert.ok(ribbon.includes('<RibbonTextStyle'));
  assert.ok(ribbon.includes("closest?.('.ribbon-tstyle')"), 'clicks on the controls stay in the ribbon menu state');
  assert.ok(ribbon.includes("closest?.('.ribbon-gallery__menu')"), 'clicks inside the portalled menu stay open');
  assert.ok(component.includes('textStyleGalleryView(shell.status)'));
  assert.ok(component.includes('if (view === null) return null;'), 'no document/projected data draws no fake control');
  assert.ok(component.includes('textStyleSetCommand(row.name)'));
  assert.ok(component.includes('void shell.submitCommand(command)'));
  assert.ok(component.includes('if (!row.current)'), 'selecting the current row never re-sends a write');
  assert.ok(component.includes('textHeightSetCommand(draft)'));
  assert.ok(component.includes("event.key === 'Enter'"), 'Enter submits the height and the find text');
  assert.ok(component.includes('onBlur={submitHeight}'), 'blur commits the text height');
  assert.ok(component.includes('findCommand(findText)'));
  assert.ok(component.includes('shell.submitCommand(line)'));
  assert.ok(component.includes("t('ribbon.find_text')"));
  assert.ok(component.includes("t('ribbon.text_height')"));
  assert.equal(component.includes('invoke('), false, 'writes go through the shell command funnel');
  assert.equal(/selectedStyle|localCurrent|optimistic/.test(component), false, 'no optimistic local selection mirror');
  // Accessibility and popover mechanics mirror the other gallery controls.
  assert.ok(component.includes('aria-haspopup="menu"'));
  assert.ok(component.includes('aria-expanded={open}'));
  assert.ok(component.includes("t('ribbon.current_text_style.current', { style: view.current })"));
  assert.ok(component.includes("t('ribbon.current_text_style.list')"));
  assert.ok(component.includes('role="menu"'));
  assert.ok(component.includes('role="menuitemradio"'));
  assert.ok(component.includes('aria-checked={row.current}'));
  assert.ok(component.includes('[data-text-style-current="true"]'));
  assert.ok(component.includes('createPortal'));
  assert.ok(component.includes('className="ribbon-gallery__menu ribbon-tstyle__menu"'));
  for (const key of ['ArrowDown', 'ArrowUp', 'Home', 'End', 'Escape']) {
    assert.ok(component.includes(`'${key}'`), key);
  }
});

test('the Text panel controls fit the fixed ribbon band and have no hardcoded copy', async () => {
  const css = await readCss();
  const trigger = css.match(/\.ribbon-tstyle__trigger\s*\{([^}]*)\}/);
  assert.ok(trigger, 'expected the text style trigger rule');
  assert.match(trigger[1], /height:\s*20px/);
  assert.match(trigger[1], /width:\s*148px/);
  assert.match(trigger[1], /background:\s*var\(--field\)/);
  const wrap = css.match(/\.ribbon-tstyle\s*\{([^}]*)\}/);
  assert.ok(wrap);
  assert.match(wrap[1], /flex:\s*none/);
  const input = css.match(/\.ribbon-tstyle__input\s*\{([^}]*)\}/);
  assert.ok(input, 'expected the find text / text height input rule');
  assert.match(input[1], /height:\s*20px/);
  assert.match(input[1], /background:\s*var\(--field\)/);
  for (const file of ['components/RibbonTextStyle.tsx', 'ribbon/gallery.ts', 'ribbon/panel-items.ts']) {
    const source = await readModule(file);
    assert.equal(/[\u3400-\u9fff\uf900-\ufaff]/.test(source), false, `${file} must not hardcode CJK`);
  }
});
