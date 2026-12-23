// Model Info > Dimensions / Text: the read-only style lists built from the real
// `cad_status.dimStyles` and `cad_status.textStyles` projections. Helper tests
// cover real mapping, formatting, missing fields, state precedence and the
// refusal to invent a current text style or a default value; source tests cover
// the read-only pages, disabled neutral controls, stylesheet scope and the
// bilingual copy.
import test from 'node:test';
import assert from 'node:assert/strict';

import {
  modelInfoDimStyles,
  modelInfoTextStyles,
} from '../src/domains/concept/model-info-styles.ts';
import { readCatalog, readModule } from './helpers.ts';

const BANNED = /SketchUp|Trimble|2026|2027|未建模|尚未实现|not implemented|\bpending\b|\bADR\b|\bcontract\b|\bstub\b/i;

const DIM_STYLES = [
  {
    name: 'Standard',
    current: true,
    inUse: true,
    textHeight: 3.5,
    arrowSize: 2.5,
    extOffset: 0.625,
    extBeyond: 1.25,
    textGap: 0.625,
    scale: 1,
    decimals: 2,
    centerMark: 2.5,
    linearFactor: 1,
    rounding: 0,
    textStyleName: 'Standard',
  },
  {
    name: '   ',
    current: false,
    inUse: false,
    textHeight: 0,
    arrowSize: Number.NaN,
    scale: 2,
    decimals: 1.5,
    textStyleName: '',
  },
  { name: 'Legacy', current: false },
];

const TEXT_STYLES = [
  {
    name: 'Standard',
    inUse: true,
    resourceKeys: ['font:txt'],
    fontName: 'txt',
    fontStyle: 'Regular',
    bigFont: 'big.shx',
    useBigFont: false,
    height: 0,
    widthFactor: 1,
    annotative: false,
  },
  {
    name: '  Notes  ',
    inUse: false,
    resourceKeys: [],
    fontName: 'Arial',
    fontStyle: 'Bold',
    bigFont: null,
    useBigFont: true,
    height: 2.5,
    widthFactor: 0.8,
    annotative: true,
  },
  { name: 'Bare', resourceKeys: [] },
];

function fieldMap(row) {
  return Object.fromEntries(row.fields.map(field => [
    field.id,
    field.available ? field.valueKey ?? field.value : null,
  ]));
}

test('the Dimensions list maps real DIMSTYLE rows in host order', () => {
  const view = modelInfoDimStyles({ documentLabel: 'fixture.dwg', dimStyles: DIM_STYLES });
  assert.equal(view.state, 'rows');
  assert.equal(view.total, 3);
  assert.deepEqual(view.rows.map(row => row.id), ['dim-0', 'dim-1', 'dim-2']);
  assert.deepEqual(Object.keys(view.rows[0]).sort(), ['current', 'fields', 'id', 'inUse', 'name']);

  assert.equal(view.rows[0].name, 'Standard');
  assert.equal(view.rows[0].current, true);
  assert.equal(view.rows[0].inUse, true);
  assert.deepEqual(fieldMap(view.rows[0]), {
    textHeight: '3.5',
    arrowSize: '2.5',
    scale: '1',
    decimals: '2',
    textStyleName: 'Standard',
  });
  assert.deepEqual(view.rows[0].fields.map(field => field.labelKey), [
    'concept.model_info.dimensions.text_height',
    'concept.model_info.dimensions.arrow_size',
    'concept.model_info.dimensions.scale',
    'concept.model_info.dimensions.decimals',
    'concept.model_info.dimensions.text_style',
  ]);

  // A blank stored name stays unnamed; a real zero stays zero; an unusable
  // number or empty text style stays unavailable instead of a default.
  assert.equal(view.rows[1].name, null);
  assert.equal(view.rows[1].current, false);
  assert.equal(view.rows[1].inUse, false);
  assert.deepEqual(fieldMap(view.rows[1]), {
    textHeight: '0',
    arrowSize: null,
    scale: '2',
    decimals: '1.5',
    textStyleName: null,
  });
  const arrow = view.rows[1].fields.find(field => field.id === 'arrowSize');
  assert.equal(arrow.available, false);
  assert.equal(arrow.value, undefined);
  assert.equal(arrow.valueKey, undefined);

  // Missing fields stay unavailable and a missing inUse stays null.
  assert.equal(view.rows[2].name, 'Legacy');
  assert.equal(view.rows[2].current, false);
  assert.equal(view.rows[2].inUse, null);
  assert.deepEqual(fieldMap(view.rows[2]), {
    textHeight: null,
    arrowSize: null,
    scale: null,
    decimals: null,
    textStyleName: null,
  });
  // Only fields backed by the host projection are carried into the row.
  for (const row of view.rows) {
    assert.deepEqual(Object.keys(row).sort(), ['current', 'fields', 'id', 'inUse', 'name']);
  }
});

test('only a host-reported current style is marked current', () => {
  const noCurrent = modelInfoDimStyles({
    documentLabel: 'fixture.dwg',
    dimStyles: [
      { ...DIM_STYLES[0], current: false },
      { ...DIM_STYLES[2], current: false },
    ],
  });
  assert.equal(noCurrent.state, 'rows');
  assert.deepEqual(noCurrent.rows.map(row => row.current), [false, false]);
  // A missing/odd current value is not guessed as true either.
  const missing = modelInfoDimStyles({
    documentLabel: 'fixture.dwg',
    dimStyles: [{ ...DIM_STYLES[0], current: 'yes' }],
  });
  assert.equal(missing.rows[0].current, false);
});

test('the Dimensions list has no display cap and reports the real total', () => {
  const dimStyles = Array.from({ length: 30 }, (_, index) => ({
    ...DIM_STYLES[0],
    name: `Style ${index + 1}`,
    current: index === 7,
  }));
  const view = modelInfoDimStyles({ documentLabel: 'big.dwg', dimStyles });
  assert.equal(view.state, 'rows');
  assert.equal(view.rows.length, 30);
  assert.equal(view.total, 30);
  assert.equal(view.rows[29].name, 'Style 30');
  assert.deepEqual(view.rows.filter(row => row.current).map(row => row.id), ['dim-7']);
});

test('the Text list maps real text-style fields and never invents a current marker', () => {
  const view = modelInfoTextStyles({ documentLabel: 'fixture.dwg', textStyles: TEXT_STYLES });
  assert.equal(view.state, 'rows');
  assert.equal(view.total, 3);
  assert.deepEqual(view.rows.map(row => row.id), ['text-0', 'text-1', 'text-2']);
  assert.deepEqual(Object.keys(view.rows[0]).sort(), ['fields', 'id', 'inUse', 'name']);
  assert.equal('current' in view.rows[0], false, 'text styles carry no current marker');
  for (const row of view.rows) {
    assert.equal(Object.keys(row).includes('current'), false);
  }

  assert.equal(view.rows[0].name, 'Standard');
  assert.equal(view.rows[0].inUse, true);
  assert.deepEqual(fieldMap(view.rows[0]), {
    fontName: 'txt',
    fontStyle: 'Regular',
    bigFont: 'big.shx',
    useBigFont: 'concept.model_info.text.no',
    height: '0',
    widthFactor: '1',
    annotative: 'concept.model_info.text.no',
  });
  assert.deepEqual(view.rows[0].fields.map(field => field.labelKey), [
    'concept.model_info.text.font',
    'concept.model_info.text.font_style',
    'concept.model_info.text.big_font',
    'concept.model_info.text.use_big_font',
    'concept.model_info.text.height',
    'concept.model_info.text.width_factor',
    'concept.model_info.text.annotative',
  ]);

  assert.equal(view.rows[1].name, 'Notes');
  assert.equal(view.rows[1].inUse, false);
  assert.equal(fieldMap(view.rows[1]).bigFont, null);
  assert.equal(fieldMap(view.rows[1]).useBigFont, 'concept.model_info.text.yes');
  assert.equal(fieldMap(view.rows[1]).height, '2.5');
  assert.equal(fieldMap(view.rows[1]).widthFactor, '0.8');
  assert.equal(fieldMap(view.rows[1]).annotative, 'concept.model_info.text.yes');

  assert.equal(view.rows[2].name, 'Bare');
  assert.equal(view.rows[2].inUse, null);
  assert.deepEqual(fieldMap(view.rows[2]), {
    fontName: null,
    fontStyle: null,
    bigFont: null,
    useBigFont: null,
    height: null,
    widthFactor: null,
    annotative: null,
  });
});

test('loading, no document, an unreadable projection and an empty list are distinct states', () => {
  for (const [read, field] of [
    [modelInfoDimStyles, 'dimStyles'],
    [modelInfoTextStyles, 'textStyles'],
  ]) {
    assert.deepEqual(
      read({ documentLabel: 'fixture.dwg', loading: true, [field]: DIM_STYLES }),
      { state: 'loading', rows: [], total: 0 },
    );
    for (const input of [
      { documentLabel: null, [field]: DIM_STYLES },
      { documentLabel: '   ', [field]: DIM_STYLES },
      { [field]: DIM_STYLES },
      {},
      null,
      undefined,
    ]) {
      const view = read(input);
      assert.equal(view.state, 'no-document');
      assert.deepEqual(view.rows, []);
      assert.equal(view.total, 0);
    }
    for (const missing of [undefined, null, {}, 'rows']) {
      const view = read({ documentLabel: 'fixture.dwg', [field]: missing });
      assert.equal(view.state, 'unavailable');
      assert.deepEqual(view.rows, []);
      assert.equal(view.total, 0);
    }
    const empty = read({ documentLabel: 'fixture.dwg', [field]: [] });
    assert.equal(empty.state, 'empty');
    assert.deepEqual(empty.rows, []);
    assert.equal(empty.total, 0);
  }
});

test('the pages read real style projections and keep all style content read-only', async () => {
  const dimensions = await readModule('domains/concept/ConceptModelInfoDimensionsPage.tsx');
  const text = await readModule('domains/concept/ConceptModelInfoTextPage.tsx');
  const helper = await readModule('domains/concept/model-info-styles.ts');

  assert.ok(dimensions.includes('useShell()'));
  assert.ok(dimensions.includes('dimStyles: status?.dimStyles'));
  assert.ok(dimensions.includes('modelInfoDimStyles({'));
  assert.ok(text.includes('useShell()'));
  assert.ok(text.includes('textStyles: status?.textStyles'));
  assert.ok(text.includes('modelInfoTextStyles({'));
  assert.ok(helper.includes('CadDimStyleStatus'));
  assert.ok(helper.includes('CadTextStyleStatus'));

  for (const [name, source] of [['dimensions', dimensions], ['text', text], ['helper', helper]]) {
    assert.doesNotMatch(
      source,
      /\bonClick\b|\bonChange\b|\bonInput\b|\bonKeyDown\b|\binvoke\(|\bsubmitCommand\b|\brunCommand\b|\buseState\b/,
      `${name} must not offer writes or local state`,
    );
    assert.doesNotMatch(source, /\bcreatePortal\b|\bfetch\(/);
  }

  // Current marking exists only on the page whose host projection reports it.
  assert.ok(dimensions.includes('row.current'));
  assert.ok(text.includes('row.inUse'));
  assert.equal(text.includes('row.current'), false);
  assert.equal(text.includes('dimensions.current'), false);

  // The existing disabled controls stay disabled with a neutral title.
  for (const key of [
    'concept.model_info.dimensions.font',
    'concept.model_info.dimensions.fonts',
    'concept.model_info.dimensions.color',
    'concept.model_info.dimensions.leader',
    'concept.model_info.dimensions.alignment',
    'concept.model_info.dimensions.align_screen',
    'concept.model_info.dimensions.align_dimension',
  ]) {
    assert.ok(dimensions.includes(key), `${key} must stay rendered`);
  }
  assert.ok(dimensions.includes('disabled'));
  assert.ok(dimensions.includes('readOnly'));
  assert.ok(dimensions.includes("title={unavailable}"));
  for (const key of [
    'concept.model_info.text.screen',
    'concept.model_info.text.leader',
    'concept.model_info.text.fonts',
    'concept.model_info.text.color',
  ]) {
    assert.ok(text.includes(key), `${key} must stay rendered`);
  }
  assert.ok(text.includes('disabled'));
  assert.ok(text.includes("title={t('concept.model_info.unavailable')}"));
});

test('the style list markup and stylesheet stay accessible, scoped and read-only', async () => {
  const dimensions = await readModule('domains/concept/ConceptModelInfoDimensionsPage.tsx');
  const text = await readModule('domains/concept/ConceptModelInfoTextPage.tsx');
  const css = await readModule('domains/concept/concept-model-info.css');

  for (const [page, labelKey] of [
    [dimensions, 'concept.model_info.dimensions.list_label'],
    [text, 'concept.model_info.text.list_label'],
  ]) {
    assert.ok(page.includes('<ul'));
    assert.ok(page.includes('aria-label={t(\'' + labelKey + '\')}'));
    assert.ok(page.includes('<dl'));
    assert.ok(page.includes('<dt>'));
    assert.ok(page.includes('<dd>'));
    assert.ok(page.includes('title={t(\'concept.model_info.read_only\')}'));
  }

  assert.ok(css.includes('.concept-model-info__styles-list {'));
  assert.ok(css.includes('overflow-y: auto;'));
  assert.ok(css.includes('max-height: 168px;'));
  assert.ok(css.includes('.concept-model-info__styles-row {'));
  assert.ok(css.includes('cursor: default;'));
  assert.ok(css.includes('.concept-model-info__styles-fields {'));
  assert.ok(css.includes('grid-template-columns: repeat(2, minmax(0, 1fr));'));
  assert.ok(css.includes('.concept-model-info__styles-badge'));
  const start = css.indexOf('/* Model Info > Dimensions / Text styles');
  assert.ok(start > 0, 'the style rules form one scoped block');
  const block = css.slice(start);
  assert.equal(block.includes('cursor: pointer'), false);
  assert.equal(block.includes(':hover'), false);
  assert.match(block, /^[\s\S]*\.concept-model-info__styles-list/);
});

test('the new style catalog keys exist in both locales with matching placeholders', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  const keys = [
    ...Object.keys(zh).filter(key => key.startsWith('concept.model_info.dimensions.')),
    ...Object.keys(zh).filter(key => key.startsWith('concept.model_info.text.')),
  ];
  for (const key of keys) {
    assert.equal(typeof zh[key], 'string', `zh-CN is missing ${key}`);
    assert.equal(typeof en[key], 'string', `en is missing ${key}`);
    assert.ok(zh[key].trim().length > 0, `zh-CN ${key} is empty`);
    assert.ok(en[key].trim().length > 0, `en ${key} is empty`);
    assert.doesNotMatch(zh[key], BANNED, `zh-CN ${key} uses development wording`);
    assert.doesNotMatch(en[key], BANNED, `en ${key} uses development wording`);
    const placeholders = value => (value.match(/\{[a-zA-Z0-9_]+\}/g) ?? []).sort();
    assert.deepEqual(placeholders(zh[key]), placeholders(en[key]), `${key} placeholders differ`);
  }
  for (const key of [
    'concept.model_info.dimensions.styles_group',
    'concept.model_info.dimensions.list_label',
    'concept.model_info.dimensions.total',
    'concept.model_info.dimensions.unnamed',
    'concept.model_info.dimensions.current',
    'concept.model_info.dimensions.in_use',
    'concept.model_info.dimensions.unused',
    'concept.model_info.dimensions.text_height',
    'concept.model_info.dimensions.arrow_size',
    'concept.model_info.dimensions.scale',
    'concept.model_info.dimensions.decimals',
    'concept.model_info.dimensions.text_style',
    'concept.model_info.dimensions.read_only',
    'concept.model_info.dimensions.loading',
    'concept.model_info.dimensions.no_document',
    'concept.model_info.dimensions.unavailable',
    'concept.model_info.dimensions.empty',
    'concept.model_info.text.styles_group',
    'concept.model_info.text.list_label',
    'concept.model_info.text.total',
    'concept.model_info.text.unnamed',
    'concept.model_info.text.in_use',
    'concept.model_info.text.unused',
    'concept.model_info.text.font',
    'concept.model_info.text.font_style',
    'concept.model_info.text.big_font',
    'concept.model_info.text.use_big_font',
    'concept.model_info.text.height',
    'concept.model_info.text.width_factor',
    'concept.model_info.text.annotative',
    'concept.model_info.text.yes',
    'concept.model_info.text.no',
    'concept.model_info.text.read_only',
    'concept.model_info.text.loading',
    'concept.model_info.text.no_document',
    'concept.model_info.text.unavailable',
    'concept.model_info.text.empty',
  ]) {
    assert.ok(zh[key], `zh-CN is missing ${key}`);
    assert.ok(en[key], `en is missing ${key}`);
  }
  assert.ok(zh['concept.model_info.dimensions.total'].includes('{count}'));
  assert.ok(en['concept.model_info.dimensions.total'].includes('{count}'));
  assert.ok(zh['concept.model_info.text.total'].includes('{count}'));
  assert.ok(en['concept.model_info.text.total'].includes('{count}'));
});
