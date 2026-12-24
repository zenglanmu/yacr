// Model Info > Credits and Rendering: read-only real host facts.
//
// Credits maps only the stored `documentProperties.author` string (verbatim or
// a neutral empty state) and keeps the no-backend claim button disabled.
// Rendering maps the real `visualStyle`, `bodyEdges`, `bodyEdgeColor` and
// `guideStyle` fields plus the real `msaaMode` anti-aliasing state. Pure Node
// checks: helpers are imported directly, components and stylesheet are read as
// source text (no DOM, no build).
import test from 'node:test';
import assert from 'node:assert/strict';

import { modelInfoCredits } from '../src/domains/concept/model-info-credits.ts';
import { modelInfoRendering } from '../src/domains/concept/model-info-rendering.ts';
import { parseCadStatus } from '../src/cad/cad-status.ts';
import { readCatalog, readModule } from './helpers.ts';

const BANNED = /SketchUp|Trimble|2026|2027|未建模|尚未实现|not implemented|\bpending\b|\bADR\b|\bcontract\b|\bstub\b/i;

const UNAVAILABLE_ROW_IDS = [
  'visual_style',
  'edges',
  'edge_color',
  'guide_color',
  'guide_dash',
];

const baseStatus = {
  documentLabel: 'plan.dwg', entityCount: 1, loading: false, importProgress: null,
  error: null, canOpen: true, canNew: true, gridEnabled: true, snapGridEnabled: false,
  snapSpacing: 10, orthoEnabled: false, iblEnabled: false, canSave: true, canPlot: true, canFit: true,
  backend: null, adapter: null, camera: null, importCount: 0, frameCount: 0,
  cursorWorld: null,
  selection: { count: 0, empty: true, rows: [], mixedKeys: [] },
};

function section(source, startMarker, endMarker) {
  const start = source.indexOf(startMarker);
  assert.ok(start >= 0, `${startMarker} must exist`);
  const end = source.indexOf(endMarker, start + startMarker.length);
  assert.ok(end > start, `${endMarker} must follow ${startMarker}`);
  return source.slice(start, end);
}

test('Credits shows the real stored author verbatim', () => {
  assert.deepEqual(
    modelInfoCredits({
      documentLabel: 'clubhouse.ymodel',
      documentProperties: { author: 'Ada Lovelace' },
    }),
    { state: 'author', author: 'Ada Lovelace' },
  );
  // The stored string is never rewritten, trimmed or paraphrased.
  const spaced = '  Ada  \nSecond Author  ';
  assert.deepEqual(
    modelInfoCredits({
      documentLabel: 'clubhouse.ymodel',
      documentProperties: { author: spaced },
    }),
    { state: 'author', author: spaced },
  );
  assert.equal(
    modelInfoCredits({
      documentLabel: 'clubhouse.ymodel',
      documentProperties: { author: '@ada' },
    }).author,
    '@ada',
  );
});

test('Credits keeps a blank, missing or absent author in the neutral empty state', () => {
  for (const documentProperties of [
    { author: '' },
    { author: '   ' },
    { author: null },
    {},
    null,
  ]) {
    assert.deepEqual(
      modelInfoCredits({ documentLabel: 'clubhouse.ymodel', documentProperties }),
      { state: 'empty', author: null },
      `${JSON.stringify(documentProperties)} must not invent an author`,
    );
  }
  assert.deepEqual(
    modelInfoCredits({ documentLabel: 'clubhouse.ymodel' }),
    { state: 'empty', author: null },
  );
});

test('Credits reports no document and loading before any stored author', () => {
  for (const input of [
    { documentLabel: null, documentProperties: { author: 'Ghost Author' } },
    { documentLabel: '   ', documentProperties: { author: 'Ghost Author' } },
    { documentProperties: { author: 'Ghost Author' } },
    {},
    null,
    undefined,
  ]) {
    assert.deepEqual(
      modelInfoCredits(input),
      { state: 'no-document', author: null },
      'a closed document never leaks a stored author',
    );
  }
  assert.deepEqual(
    modelInfoCredits({
      documentLabel: null,
      loading: true,
      documentProperties: { author: 'Ghost Author' },
    }),
    { state: 'loading', author: null },
    'loading outranks the absent document label',
  );
});

test('Rendering maps the real visual style, edges, colours and guide style', () => {
  const view = modelInfoRendering({
    documentLabel: 'clubhouse.ymodel',
    visualStyle: 'SHADED',
    bodyEdges: false,
    bodyEdgeColor: [20, 40, 60],
    guideStyle: { color: [51, 115, 217], dashed: true },
    msaaMode: '2x',
  });
  assert.equal(view.state, 'ready');
  assert.deepEqual(view.rows, [
    {
      id: 'visual_style',
      labelKey: 'concept.model_info.rendering.visual_style',
      available: true,
      valueKey: 'concept.styles.shaded',
    },
    {
      id: 'edges',
      labelKey: 'concept.model_info.rendering.edges',
      available: true,
      valueKey: 'concept.model_info.rendering.off',
    },
    {
      id: 'edge_color',
      labelKey: 'concept.model_info.rendering.edge_color',
      available: true,
      value: '#14283c',
      swatch: '#14283c',
    },
    {
      id: 'guide_color',
      labelKey: 'concept.model_info.rendering.guide_color',
      available: true,
      value: '#3373d9',
      swatch: '#3373d9',
    },
    {
      id: 'guide_dash',
      labelKey: 'concept.model_info.rendering.guide_dash',
      available: true,
      valueKey: 'concept.model_info.rendering.dashed',
    },
  ]);
  assert.deepEqual(view.antiAliased, {
    available: true,
    mode: '2x',
    valueKey: 'options.msaaMode.2x',
    checked: true,
  });

  const wireframe = modelInfoRendering({
    documentLabel: 'clubhouse.ymodel',
    visualStyle: 'WIREFRAME',
    bodyEdges: true,
    guideStyle: { color: [0, 0, 0], dashed: false },
  });
  assert.equal(wireframe.rows[0].valueKey, 'concept.styles.wireframe');
  assert.equal(wireframe.rows[1].valueKey, 'concept.model_info.rendering.on');
  assert.equal(wireframe.rows[4].valueKey, 'concept.model_info.rendering.solid');
  assert.equal(wireframe.rows[3].value, '#000000');
});

test('Rendering shows an unadmitted style token verbatim instead of guessing', () => {
  const view = modelInfoRendering({
    documentLabel: 'clubhouse.ymodel',
    visualStyle: 'HIDDEN_LINE',
  });
  assert.deepEqual(view.rows[0], {
    id: 'visual_style',
    labelKey: 'concept.model_info.rendering.visual_style',
    available: true,
    value: 'HIDDEN_LINE',
  });
  assert.equal(view.rows[0].valueKey, undefined);
});

test('Rendering marks missing or malformed fields unavailable without defaults', () => {
  const empty = modelInfoRendering({ documentLabel: 'clubhouse.ymodel' });
  assert.equal(empty.state, 'ready');
  assert.deepEqual(
    empty.rows.map(row => [row.id, row.available, row.value, row.valueKey, row.swatch]),
    UNAVAILABLE_ROW_IDS.map(id => [id, false, undefined, undefined, undefined]),
  );
  for (const row of empty.rows) {
    assert.deepEqual(Object.keys(row).sort(), ['available', 'id', 'labelKey']);
  }

  const malformed = modelInfoRendering({
    documentLabel: 'clubhouse.ymodel',
    visualStyle: '   ',
    bodyEdges: 'yes',
    bodyEdgeColor: [300, 0, 0],
    guideStyle: { color: [-1, 0, 0], dashed: 'on' },
  });
  assert.deepEqual(
    malformed.rows.map(row => row.available),
    [false, false, false, false, false],
  );
  for (const bad of [[1, 2], [1, 2, 3, 4], 'red', null, [0, 1.5, 2]]) {
    const view = modelInfoRendering({
      documentLabel: 'clubhouse.ymodel',
      bodyEdgeColor: bad,
      guideStyle: { color: bad, dashed: true },
    });
    assert.equal(view.rows[2].available, false, `${JSON.stringify(bad)} edge colour is unusable`);
    assert.equal(view.rows[3].available, false, `${JSON.stringify(bad)} guide colour is unusable`);
    assert.equal(view.rows[4].available, true, 'the valid dash field stays readable');
  }
  // An absent guide style never falls back to the host default colour.
  const noGuide = modelInfoRendering({
    documentLabel: 'clubhouse.ymodel',
    guideStyle: null,
  });
  assert.equal(noGuide.rows[3].available, false);
  assert.equal(noGuide.rows[3].value, undefined);
  assert.equal(noGuide.rows[4].available, false);
});

test('Rendering reports the real anti-aliasing token and keeps unknown unavailable', () => {
  for (const token of ['off', '2x', '4x']) {
    const view = modelInfoRendering({ documentLabel: 'clubhouse.ymodel', msaaMode: token });
    assert.deepEqual(view.antiAliased, {
      available: true,
      mode: token,
      valueKey: `options.msaaMode.${token}`,
      checked: token !== 'off',
    });
  }
  for (const msaaMode of [undefined, null, '', ' on ', '4x ', '8x', '4', 4, true, {}, []]) {
    const view = modelInfoRendering({ documentLabel: 'clubhouse.ymodel', msaaMode });
    assert.deepEqual(
      view.antiAliased,
      { available: false },
      `${JSON.stringify(msaaMode)} must stay unavailable`,
    );
  }
});

test('the status parser tolerates an absent msaaMode and accepts only its three tokens', () => {
  for (const input of [baseStatus, { ...baseStatus, msaaMode: undefined }]) {
    const parsed = parseCadStatus(input);
    assert.equal(parsed.msaaMode, undefined);
  }
  for (const token of ['off', '2x', '4x']) {
    const parsed = parseCadStatus({ ...baseStatus, msaaMode: token });
    assert.equal(parsed.msaaMode, token);
  }
  for (const bad of ['8x', '4', 'On', '4x ', '', null, 4, true, ['off'], { mode: '4x' }]) {
    assert.throws(
      () => parseCadStatus({ ...baseStatus, msaaMode: bad }),
      /CAD_STATUS_INVALID/,
      String(bad),
    );
  }
});

test('Rendering strips every field on loading and no-document states', () => {
  const source = {
    documentLabel: 'clubhouse.ymodel',
    visualStyle: 'SHADED',
    bodyEdges: true,
    bodyEdgeColor: [20, 40, 60],
    guideStyle: { color: [51, 115, 217], dashed: true },
    msaaMode: '2x',
  };
  const loading = modelInfoRendering({ ...source, loading: true });
  assert.equal(loading.state, 'loading');
  assert.deepEqual(loading.antiAliased, { available: false });
  assert.deepEqual(
    loading.rows.map(row => [row.id, row.available, row.value, row.valueKey, row.swatch]),
    UNAVAILABLE_ROW_IDS.map(id => [id, false, undefined, undefined, undefined]),
  );
  for (const input of [
    { ...source, documentLabel: null },
    { ...source, documentLabel: '   ' },
    { ...source, documentLabel: undefined },
    null,
    undefined,
  ]) {
    const view = modelInfoRendering(input);
    assert.equal(view.state, 'no-document');
    assert.equal(view.rows.length, 5);
    assert.ok(view.rows.every(row => row.available === false));
    assert.deepEqual(view.antiAliased, { available: false });
  }
});

test('the Credits page reads the real status author and stays read-only', async () => {
  const dialog = await readModule('domains/concept/ConceptModelInfoDialog.tsx');
  const hook = await readModule('domains/concept/useModelInfoDialog.ts');
  const credits = await readModule('domains/concept/ConceptModelInfoCreditsPage.tsx');
  // The state hook owns the host status read and the dialog passes the resolved view down.
  assert.ok(hook.includes('useShell()'));
  assert.ok(hook.includes('status?.documentProperties'));
  assert.ok(hook.includes('documentLabel: shell.status?.documentLabel ?? null'));
  assert.ok(hook.includes('loading: shell.status?.loading === true'));
  assert.ok(hook.includes('documentProperties: shell.status?.documentProperties ?? null'));
  assert.ok(hook.includes('modelInfoCredits({'));
  assert.ok(dialog.includes("case 'credits':"));
  assert.ok(dialog.includes('return <ConceptModelInfoCreditsPage t={t} view={inputs.credits} />;'));
  assert.ok(credits.includes('{view.author}'), 'the stored author string is rendered verbatim');
  assert.ok(credits.includes('className="concept-model-info__list concept-model-info__credits-list"'));
  assert.ok(credits.includes('className="concept-model-info__credits-author"'));
  assert.ok(credits.includes("concept.model_info.credits.loading"));
  assert.ok(credits.includes("concept.model_info.credits.no_document"));
  assert.ok(credits.includes("concept.model_info.credits.empty"));
  assert.ok(credits.includes("labelKey=\"concept.model_info.credits.claim\""));
  // The claim action still has no backing store: disabled button, neutral title.
  assert.ok(credits.includes('<DisabledButton labelKey="concept.model_info.credits.claim" t={t} />'));
  assert.equal(/onClick=|onChange=|onKeyDown=/.test(credits), false);
  assert.doesNotMatch(credits, /\binvoke\b|cad_command|runCommand|submitCommand|commandResult|setError|success/i);
  assert.equal(credits.includes('<input'), false, 'the Credits page has no writable field');
});

test('the Rendering page reads the real display fields and stays read-only', async () => {
  const dialog = await readModule('domains/concept/ConceptModelInfoDialog.tsx');
  const hook = await readModule('domains/concept/useModelInfoDialog.ts');
  const rendering = await readModule('domains/concept/ConceptModelInfoRenderingPage.tsx');
  // The state hook owns the host status read and the dialog passes the resolved view down.
  assert.ok(hook.includes('useShell()'));
  assert.ok(hook.includes('status?.visualStyle'));
  assert.ok(hook.includes('status?.bodyEdges'));
  assert.ok(hook.includes('status?.bodyEdgeColor'));
  assert.ok(hook.includes('status?.guideStyle'));
  assert.ok(hook.includes('status?.msaaMode'));
  assert.ok(hook.includes('modelInfoRendering({'));
  assert.ok(dialog.includes("case 'rendering':"));
  assert.ok(dialog.includes('return <ConceptModelInfoRenderingPage t={t} view={inputs.rendering} />;'));
  assert.ok(rendering.includes('concept.model_info.rendering.current_group'));
  assert.ok(rendering.includes('concept.model_info.rendering.group'));
  assert.ok(rendering.includes('labelKey="concept.model_info.rendering.anti_aliased"'));
  assert.ok(rendering.includes('row.swatch'));
  assert.ok(rendering.includes('concept-model-info__swatch'));
  assert.ok(rendering.includes('concept.model_info.rendering.loading'));
  assert.ok(rendering.includes('concept.model_info.rendering.no_document'));
  assert.ok(rendering.includes('concept.model_info.read_only'));
  assert.ok(rendering.includes('concept.model_info.unavailable'));
  // The anti-aliased row is a real read-only state: checked from the mode,
  // disabled, and showing the real token or the neutral unavailable sentence.
  assert.ok(rendering.includes('<DisabledCheck'));
  assert.ok(rendering.includes('checked={view.antiAliased.checked === true}'));
  assert.ok(rendering.includes('view.antiAliased.valueKey'));
  assert.ok(rendering.includes("'options.help.msaaMode'"));
  assert.ok(rendering.includes('unavailable={!view.antiAliased.available}'));
  assert.equal(/onClick=|onChange=|onKeyDown=/.test(rendering), false);
  assert.doesNotMatch(rendering, /\binvoke\b|cad_command|runCommand|submitCommand|commandResult|setError|success/i);
  assert.equal(rendering.includes('<input'), false, 'the Rendering page has no writable field');
  const controls = await readModule('domains/concept/ConceptModelInfoControls.tsx');
  assert.ok(
    controls.includes('<input type="checkbox" checked={checked === true} readOnly disabled />'),
  );
  assert.ok(controls.includes("titleKey = 'concept.model_info.unavailable'"));
  const disabledCheck = section(controls, 'export function DisabledCheck', 'export function DisabledSpinbox');
  assert.doesNotMatch(disabledCheck, /onClick=|onChange=|onKeyDown=|invoke|runCommand/);
  // The helper reads only status fields and never sends a command.
  const helper = await readModule('domains/concept/model-info-rendering.ts');
  assert.doesNotMatch(helper, /\binvoke\b|cad_command|runCommand|submitCommand|host\/invoke/);
  assert.ok(helper.includes("from './styles.ts'"), 'style tokens reuse the shared admitted tokens');
  assert.ok(helper.includes('msaaMode?: unknown'));
  assert.ok(helper.includes("value === 'off' || value === '2x' || value === '4x'"));
});

test('the dialog wires both extracted helpers', async () => {
  const dialog = await readModule('domains/concept/ConceptModelInfoDialog.tsx');
  const hook = await readModule('domains/concept/useModelInfoDialog.ts');
  const sidebar = await readModule('domains/concept/ConceptModelInfoSidebar.tsx');
  assert.ok(hook.includes("import { modelInfoCredits } from './model-info-credits.ts';"));
  assert.ok(hook.includes("import { modelInfoRendering } from './model-info-rendering.ts';"));
  assert.ok(dialog.includes("case 'credits':"));
  assert.ok(dialog.includes('return <ConceptModelInfoCreditsPage t={t} view={inputs.credits} />;'));
  assert.ok(dialog.includes("case 'rendering':"));
  assert.ok(dialog.includes('return <ConceptModelInfoRenderingPage t={t} view={inputs.rendering} />;'));
  // Navigation, focus and Escape handling stay untouched.
  assert.ok(hook.includes("event.key !== 'Escape'"));
  assert.ok(dialog.includes('<ConceptModelInfoSidebar'));
  assert.ok(sidebar.includes('role="tablist"'));
});

test('the Credits and Rendering styles stay scoped and read-only', async () => {
  const css = await readModule('domains/concept/concept-model-info.css');
  const rule = (selector: string) => {
    const start = css.indexOf(`${selector} {`);
    assert.ok(start >= 0, `${selector} rule exists`);
    return css.slice(start, css.indexOf('}', start));
  };
  const author = rule('.concept-model-info__credits-author');
  assert.ok(author.includes('white-space: pre-wrap;'));
  assert.ok(author.includes('overflow-wrap: anywhere;'));
  assert.ok(author.includes('cursor: default;'));
  assert.ok(!author.includes('cursor: pointer'), 'the author row is not clickable');
  const row = rule('.concept-model-info__rendering-row');
  assert.ok(row.includes('align-items: center;'));
  const value = rule('.concept-model-info__value');
  assert.ok(value.includes('display: inline-flex;'));
  assert.ok(value.includes('color: #000000;'));
  const unavailable = rule('.concept-model-info__value.is-unavailable');
  assert.ok(unavailable.includes('color: #6b6b6b;'));
  const swatch = rule('.concept-model-info__swatch');
  assert.ok(swatch.includes('width: 12px;'));
  assert.ok(swatch.includes('height: 12px;'));
  assert.ok(swatch.includes('border: 1px solid #8a8a8a;'));
});

test('the Credits and Rendering catalog keys exist in both locales', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  for (const prefix of ['concept.model_info.credits.', 'concept.model_info.rendering.']) {
    const zhKeys = Object.keys(zh).filter(key => key.startsWith(prefix)).sort();
    const enKeys = Object.keys(en).filter(key => key.startsWith(prefix)).sort();
    assert.deepEqual(zhKeys, enKeys);
    for (const key of zhKeys) {
      for (const [locale, catalog] of [['zh-CN', zh], ['en', en]]) {
        assert.ok(catalog[key].trim().length > 0, `${locale} ${key} is empty`);
        assert.doesNotMatch(catalog[key], BANNED, `${locale} ${key} uses development wording`);
      }
      const placeholders = value => [...value.matchAll(/\{([A-Za-z_][A-Za-z0-9_]*)\}/g)]
        .map(match => match[1])
        .sort();
      assert.deepEqual(
        placeholders(zh[key]),
        placeholders(en[key]),
        `${key} placeholders differ between locales`,
      );
    }
  }
  for (const key of [
    'concept.model_info.credits.loading',
    'concept.model_info.credits.no_document',
    'concept.model_info.credits.empty',
    'concept.model_info.rendering.current_group',
    'concept.model_info.rendering.visual_style',
    'concept.model_info.rendering.edges',
    'concept.model_info.rendering.edge_color',
    'concept.model_info.rendering.guide_color',
    'concept.model_info.rendering.guide_dash',
    'concept.model_info.rendering.on',
    'concept.model_info.rendering.off',
    'concept.model_info.rendering.dashed',
    'concept.model_info.rendering.solid',
    'concept.model_info.rendering.loading',
    'concept.model_info.rendering.no_document',
    'options.msaaMode.off',
    'options.msaaMode.2x',
    'options.msaaMode.4x',
    'options.help.msaaMode',
  ]) {
    assert.ok(key in zh, `zh-CN is missing ${key}`);
    assert.ok(key in en, `en is missing ${key}`);
  }
  // Every literal key the two pages reference exists in both catalogs.
  for (const source of [
    await readModule('domains/concept/ConceptModelInfoCreditsPage.tsx'),
    await readModule('domains/concept/ConceptModelInfoRenderingPage.tsx'),
  ]) {
    for (const match of source.matchAll(/'(concept\.(?:model_info|styles)\.[a-z_.]+)'/g)) {
      const key = match[1];
      assert.ok(key in zh, `zh-CN is missing referenced ${key}`);
      assert.ok(key in en, `en is missing referenced ${key}`);
    }
  }
  for (const key of ['concept.styles.shaded', 'concept.styles.wireframe']) {
    assert.ok(key in zh && key in en, `${key} must exist in both locales`);
  }
});

test('the new Credits and Rendering files stay free of branding and development wording', async () => {
  for (const file of [
    'domains/concept/model-info-credits.ts',
    'domains/concept/model-info-rendering.ts',
    'domains/concept/ConceptModelInfoDialog.tsx',
    'domains/concept/useModelInfoDialog.ts',
    'domains/concept/ConceptModelInfoControls.tsx',
    'domains/concept/ConceptModelInfoStaticPages.tsx',
    'domains/concept/ConceptModelInfoSidebar.tsx',
    'domains/concept/ConceptModelInfoCreditsPage.tsx',
    'domains/concept/ConceptModelInfoRenderingPage.tsx',
    'domains/concept/ConceptModelInfoStatisticsPage.tsx',
    'domains/concept/ConceptModelInfoUnitsPage.tsx',
    'domains/concept/concept-model-info.css',
  ]) {
    const source = await readModule(file);
    assert.doesNotMatch(source, BANNED, `${file} contains wording that must stay out of the UI`);
  }
});
