// The Model Info window: the open-state store, the eleven-category sidebar,
// the real statistics/file/units mappings and the measured dialog stylesheet.
//
// The store is pure module state. The helpers only return the values the host
// reports: a zero entity count renders a real zero, a missing block stays absent
// or unavailable, and no setting without a backing store is invented.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { readCatalog, readModule } from './helpers.ts';
import {
  closeConceptModelInfoDialog,
  conceptModelInfoDialogOpen,
  openConceptModelInfoDialog,
  subscribeConceptModelInfoDialog,
} from '../src/domains/concept/model-info-dialog.ts';
import {
  CONCEPT_MODEL_INFO_CATEGORIES,
  modelInfoFile,
  modelInfoStatistics,
  modelInfoUnits,
} from '../src/domains/concept/model-info.ts';

const FIXTURE = new URL('./fixtures/concept-model-info-metrics.json', import.meta.url);

async function fixture() {
  return JSON.parse(await readFile(FIXTURE, 'utf8'));
}

const BANNED = /SketchUp|Trimble|2026|2027|未建模|尚未实现|not implemented|\bpending\b|\bADR\b|\bcontract\b/i;

function restoreDefaults() {
  closeConceptModelInfoDialog();
}

test('the Model Info open flag notifies only on real transitions', () => {
  restoreDefaults();
  assert.equal(conceptModelInfoDialogOpen(), false);
  let calls = 0;
  const off = subscribeConceptModelInfoDialog(() => { calls += 1; });

  openConceptModelInfoDialog();
  assert.equal(conceptModelInfoDialogOpen(), true);
  assert.equal(calls, 1);
  openConceptModelInfoDialog();
  assert.equal(calls, 1, 'opening an open window is a no-op');

  closeConceptModelInfoDialog();
  assert.equal(conceptModelInfoDialogOpen(), false);
  assert.equal(calls, 2);
  closeConceptModelInfoDialog();
  assert.equal(calls, 2, 'closing a closed window is a no-op');

  off();
  openConceptModelInfoDialog();
  assert.equal(calls, 2, 'unsubscribed listeners stop receiving notifications');
  assert.equal(conceptModelInfoDialogOpen(), true);
  restoreDefaults();
});

test('the sidebar lists the eleven categories in the desktop order', async () => {
  const fx = await fixture();
  assert.deepEqual(CONCEPT_MODEL_INFO_CATEGORIES.map(category => category.id), fx.categories.order);
  assert.equal(CONCEPT_MODEL_INFO_CATEGORIES.length, fx.categories.count);
  assert.equal(new Set(CONCEPT_MODEL_INFO_CATEGORIES.map(category => category.id)).size, 11);
  assert.equal(new Set(CONCEPT_MODEL_INFO_CATEGORIES.map(category => category.labelKey)).size, 11);
  for (const category of CONCEPT_MODEL_INFO_CATEGORIES) {
    assert.match(category.labelKey, /^concept\.model_info\.category\./);
  }
});

test('the statistics helper maps only real host counts, zero included', () => {
  assert.deepEqual(
    modelInfoStatistics({
      entityCount: 12,
      groups: [{}, {}],
      blocks: [{}],
      images: [],
      layouts: [{}, {}, {}],
      views: [{}],
      textStyles: [{}],
      dimStyles: [],
    }),
    [
      { id: 'entities', labelKey: 'concept.model_info.stat.entities', count: 12 },
      { id: 'groups', labelKey: 'concept.model_info.stat.groups', count: 2 },
      { id: 'component_definitions', labelKey: 'concept.model_info.stat.component_definitions', count: 1 },
      { id: 'images', labelKey: 'concept.model_info.stat.images', count: 0 },
      { id: 'layouts', labelKey: 'concept.model_info.stat.layouts', count: 3 },
      { id: 'named_views', labelKey: 'concept.model_info.stat.named_views', count: 1 },
      { id: 'text_styles', labelKey: 'concept.model_info.stat.text_styles', count: 1 },
      { id: 'dimension_styles', labelKey: 'concept.model_info.stat.dimension_styles', count: 0 },
    ],
  );

  // A real zero entity count stays zero; an unreported count adds no row.
  assert.deepEqual(modelInfoStatistics({ entityCount: 0 }), [
    { id: 'entities', labelKey: 'concept.model_info.stat.entities', count: 0 },
  ]);
  assert.deepEqual(modelInfoStatistics({ entityCount: null, groups: undefined }), []);
  assert.deepEqual(modelInfoStatistics(null), []);
  assert.deepEqual(modelInfoStatistics(undefined), []);
});

test('the file helper shows the real document label and stored metadata only', () => {
  const file = modelInfoFile({
    documentLabel: 'kitchen.ymodel',
    documentProperties: {
      title: 'Kitchen',
      author: 'Ada',
      subject: null,
      keywords: '   ',
      comments: 'Second floor',
    },
  });
  assert.equal(file.hasDocument, true);
  assert.deepEqual(file.rows.map(row => [row.id, row.value]), [
    ['name', 'kitchen.ymodel'],
    ['title', 'Kitchen'],
    ['author', 'Ada'],
    ['comments', 'Second floor'],
  ]);
  assert.ok(file.rows.every(row => row.available));

  // No open document (or a blank label) has no rows and no invented path.
  assert.deepEqual(modelInfoFile({ documentLabel: '   ' }), { hasDocument: false, rows: [] });
  assert.deepEqual(modelInfoFile({ documentLabel: null }), { hasDocument: false, rows: [] });
  assert.deepEqual(modelInfoFile(null), { hasDocument: false, rows: [] });
});

test('the units helper reads the stored block and marks absent settings unavailable', () => {
  const units = modelInfoUnits({
    units: {
      lengthUnit: 'mm',
      lengthFormat: 'decimal',
      lengthPrecision: 2,
      angleFormat: 'decimal_degrees',
      anglePrecision: 1,
      angleBaseDegrees: 0,
      angleClockwise: false,
    },
  });
  assert.equal(units.available, true);
  assert.deepEqual(
    units.formatRows.map(row => [row.id, row.valueKey ?? row.value]),
    [
      ['length_unit', 'concept.model_info.token.length_unit.mm'],
      ['length_format', 'concept.model_info.token.length_format.decimal'],
      ['precision', '2'],
    ],
  );
  assert.deepEqual(
    units.angleRows.map(row => [row.id, row.valueKey ?? row.value]),
    [
      ['angle_format', 'concept.model_info.token.angle_format.decimal_degrees'],
      ['angle_precision', '1'],
      ['angle_base', '0'],
      ['angle_direction', 'concept.model_info.units.counterclockwise'],
    ],
  );

  // An older host without a declared length unit keeps the other real rows.
  const noUnit = modelInfoUnits({
    units: {
      lengthFormat: 'engineering',
      lengthPrecision: 3,
      angleFormat: 'radians',
      anglePrecision: 2,
      angleBaseDegrees: 90,
      angleClockwise: true,
    },
  });
  assert.equal(noUnit.available, true);
  assert.equal(noUnit.formatRows[0].available, false);
  assert.equal(noUnit.formatRows[0].value, undefined);
  assert.equal(noUnit.formatRows[1].valueKey, 'concept.model_info.token.length_format.engineering');
  assert.equal(noUnit.angleRows[3].valueKey, 'concept.model_info.units.clockwise');

  // With no units block at all every row stays empty and unavailable.
  for (const input of [null, undefined, {}]) {
    const none = modelInfoUnits(input);
    assert.equal(none.available, false);
    for (const row of [...none.formatRows, ...none.angleRows]) {
      assert.equal(row.available, false, `${row.id} must stay unavailable`);
      assert.equal(row.value, undefined);
      assert.equal(row.valueKey, undefined);
    }
  }
});

test('every Model Info catalog key exists in both locales without development copy', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  const zhKeys = Object.keys(zh).filter(key => key.startsWith('concept.model_info.')).sort();
  const enKeys = Object.keys(en).filter(key => key.startsWith('concept.model_info.')).sort();
  assert.deepEqual(zhKeys, enKeys);
  assert.ok(zhKeys.length >= 90, 'the Model Info copy is present in both catalogs');
  for (const key of zhKeys) {
    for (const [locale, catalog] of [['zh-CN', zh], ['en', en]]) {
      assert.equal(typeof catalog[key], 'string', `${locale} is missing ${key}`);
      assert.ok(catalog[key].trim().length > 0, `${locale} ${key} is empty`);
      assert.doesNotMatch(catalog[key], BANNED, `${locale} ${key} uses development wording`);
    }
  }
  for (const key of [
    'concept.model_info.title',
    'concept.model_info.open',
    'concept.model_info.close',
    'concept.model_info.categories',
    'concept.model_info.unavailable',
  ]) {
    assert.ok(zh[key], `zh-CN is missing ${key}`);
    assert.ok(en[key], `en is missing ${key}`);
  }
  for (const category of CONCEPT_MODEL_INFO_CATEGORIES) {
    assert.ok(zh[category.labelKey], `zh-CN is missing ${category.labelKey}`);
    assert.ok(en[category.labelKey], `en is missing ${category.labelKey}`);
  }
});

test('the dialog gates itself on the store and wires close, focus and keyboard', async () => {
  const source = await readModule('domains/concept/ConceptModelInfoDialog.tsx');
  const hook = await readModule('domains/concept/useModelInfoDialog.ts');
  const sidebar = await readModule('domains/concept/ConceptModelInfoSidebar.tsx');
  const staticPages = await readModule('domains/concept/ConceptModelInfoStaticPages.tsx');
  const filePage = await readModule('domains/concept/ConceptModelInfoFilePage.tsx');
  const componentsPage = await readModule('domains/concept/ConceptModelInfoComponentsPage.tsx');
  const dimensionsPage = await readModule('domains/concept/ConceptModelInfoDimensionsPage.tsx');
  const textPage = await readModule('domains/concept/ConceptModelInfoTextPage.tsx');
  const creditsPage = await readModule('domains/concept/ConceptModelInfoCreditsPage.tsx');
  const renderingPage = await readModule('domains/concept/ConceptModelInfoRenderingPage.tsx');
  const statisticsPage = await readModule('domains/concept/ConceptModelInfoStatisticsPage.tsx');
  const unitsPage = await readModule('domains/concept/ConceptModelInfoUnitsPage.tsx');
  assert.match(source, /export function ConceptModelInfoDialog\(\)/);
  assert.match(hook, /useSyncExternalStore\(/);
  assert.match(hook, /subscribeConceptModelInfoDialog/);
  assert.match(hook, /conceptModelInfoDialogOpen/);
  assert.match(source, /if \(!open\) return null;/);
  assert.match(source, /role="dialog"/);
  assert.match(source, /aria-modal="true"/);
  assert.ok(source.includes('<ConceptModelInfoSidebar'), 'the dialog mounts the extracted sidebar');
  assert.match(sidebar, /role="tablist"/);
  assert.match(sidebar, /role="tab"/);
  assert.match(source, /role="tabpanel"/);
  assert.match(sidebar, /CONCEPT_MODEL_INFO_CATEGORIES\.map/);
  assert.match(hook, /event\.key !== 'Escape'/);
  assert.match(hook, /event\.stopPropagation\(\)/);
  assert.match(source, /closeConceptModelInfoDialog\(\)/);
  assert.match(hook, /tabRefs\.current\[activeRef\.current\]\?\.focus\(\)/);
  assert.match(hook, /previous\.focus\(\)/);
  assert.ok(source.includes("t('concept.model_info.title')"));
  assert.ok(source.includes("t('concept.model_info.close')"));
  assert.ok(sidebar.includes("t('concept.model_info.categories')"));
  assert.ok(!source.includes('createPortal'), 'the host dialog layer owns the portal');
  assert.ok(!source.includes('useState<ConceptModelInfoCategoryId>(\'file\')'));
  assert.ok(source.includes("import { ConceptModelInfoDimensionsPage } from './ConceptModelInfoDimensionsPage.tsx';"));
  assert.ok(source.includes("import { ConceptModelInfoTextPage } from './ConceptModelInfoTextPage.tsx';"));
  assert.ok(!source.includes('function DimensionsPage'), 'the dimensions page is its own module');
  assert.ok(!source.includes('function TextPage'), 'the text page is its own module');
  const rendered =
    `${source}\n${sidebar}\n${staticPages}\n${filePage}\n${componentsPage}\n${dimensionsPage}\n${textPage}\n${creditsPage}\n${renderingPage}\n${statisticsPage}\n${unitsPage}`;
  for (const groupKey of [
    'concept.model_info.animation.scene_transitions',
    'concept.model_info.animation.scene_delay',
    'concept.model_info.file.group',
    'concept.model_info.units.format',
    'concept.model_info.units.angle',
    'concept.model_info.statistics.entire_model',
    'concept.model_info.geo.group',
    'concept.model_info.components.group',
    'concept.model_info.credits.model_credit',
    'concept.model_info.dimensions.font',
    'concept.model_info.rendering.group',
    'concept.model_info.text.screen',
    'concept.model_info.classifications.group',
  ]) {
    assert.ok(rendered.includes(groupKey), `${groupKey} must be rendered`);
  }
  // The Units page edits the real document block through the shared UNITS
  // draft and submit funnel instead of rendering read-only value rows.
  assert.ok(source.includes('modelInfoUnitsPlan(units, activeDraft)'));
  assert.ok(source.includes('await shell.submitCommand(line)'));
  assert.equal(source.includes('modelInfoUnits(status)'), false);
});

test('the status bar Model Info button opens the window before the hint line', async () => {
  const bar = await readModule('components/ConceptStatusBar.tsx');
  assert.ok(bar.includes("import { openConceptModelInfoDialog } from '../domains/concept/model-info-dialog.ts';"));
  assert.ok(bar.includes('className="concept-statusbar__model-info"'));
  assert.ok(bar.includes('onClick={openConceptModelInfoDialog}'));
  assert.ok(bar.includes('<Icon name="info" size={16} />'));
  assert.ok(bar.includes("aria-label={t('concept.model_info.open')}"));
  assert.ok(bar.includes("title={t('concept.model_info.open')}"));
  assert.ok(
    bar.indexOf('concept-statusbar__model-info') < bar.indexOf('concept-statusbar__lead'),
    'the entry sits before the hint area',
  );
  // The existing hint, progress, error and Measurements wiring stays in place.
  assert.ok(bar.includes('concept-statusbar__hint'));
  assert.ok(bar.includes('concept-statusbar__error'));
  assert.ok(bar.includes('concept-statusbar__notice'));
  assert.ok(bar.includes('concept-statusbar__measure'));
  assert.ok(bar.includes('toolParameterViews('));

  const css = await readModule('components/ConceptStatusBar.css');
  const rule = css.slice(
    css.indexOf('.concept-statusbar__model-info {'),
    css.indexOf('}', css.indexOf('.concept-statusbar__model-info {')),
  );
  assert.ok(rule.includes('width: 22px;'));
  assert.ok(rule.includes('height: 22px;'));
  assert.ok(rule.includes('border-radius: 50%;'));
  assert.ok(rule.includes('color: #454b53;'));
});

test('the new Model Info files stay free of product branding and development wording', async () => {
  for (const file of [
    'domains/concept/model-info-dialog.ts',
    'domains/concept/model-info.ts',
    'domains/concept/model-info-file.ts',
    'domains/concept/model-info-units.ts',
    'domains/concept/ConceptModelInfoDialog.tsx',
    'domains/concept/useModelInfoDialog.ts',
    'domains/concept/ConceptModelInfoControls.tsx',
    'domains/concept/ConceptModelInfoStaticPages.tsx',
    'domains/concept/ConceptModelInfoSidebar.tsx',
    'domains/concept/ConceptModelInfoFilePage.tsx',
    'domains/concept/ConceptModelInfoComponentsPage.tsx',
    'domains/concept/ConceptModelInfoCreditsPage.tsx',
    'domains/concept/ConceptModelInfoRenderingPage.tsx',
    'domains/concept/ConceptModelInfoStatisticsPage.tsx',
    'domains/concept/ConceptModelInfoUnitsPage.tsx',
    'domains/concept/model-info-components.ts',
    'domains/concept/model-info-credits.ts',
    'domains/concept/model-info-rendering.ts',
    'domains/concept/model-info-styles.ts',
    'domains/concept/ConceptModelInfoDimensionsPage.tsx',
    'domains/concept/ConceptModelInfoTextPage.tsx',
    'domains/concept/concept-model-info.css',
  ]) {
    const source = await readModule(file);
    assert.doesNotMatch(source, BANNED, `${file} contains wording that must stay out of the UI`);
  }
});

test('the window stylesheet keeps the measured desktop geometry and colors', async () => {
  const fx = await fixture();
  const css = await readModule('domains/concept/concept-model-info.css');

  assert.match(css, new RegExp(`width:\\s*min\\(${fx.window.width}px, calc\\(100vw - 32px\\)\\)`));
  assert.match(css, new RegExp(`height:\\s*${fx.window.height}px`));
  assert.ok(css.includes('border: 1px solid #1f1f1f;'));
  assert.ok(css.includes('position: fixed;'));

  assert.match(
    css,
    new RegExp(`\\.concept-model-info__titlebar \\{[\\s\\S]*?height:\\s*${fx.titlebar.height}px[\\s\\S]*?background:\\s*${fx.titlebar.background}[\\s\\S]*?color:\\s*${fx.titlebar.color}`),
  );
  assert.match(css, new RegExp(`\\.concept-model-info__title-icon \\{[\\s\\S]*?color:\\s*${fx.titlebar.icon}`));
  assert.match(css, new RegExp(`\\.concept-model-info__title \\{[\\s\\S]*?color:\\s*${fx.titlebar.color}`));

  assert.match(css, new RegExp(`\\.concept-model-info__categories \\{[\\s\\S]*?width:\\s*${fx.categories.width}px`));
  assert.match(css, new RegExp(`\\.concept-model-info__category \\{[\\s\\S]*?height:\\s*${fx.categories.rowHeight}px`));
  assert.match(css, new RegExp(`\\.concept-model-info__category\\.is-active \\{[\\s\\S]*?background:\\s*${fx.categories.activeBackground}`));

  assert.match(
    css,
    new RegExp(`\\.concept-model-info__spinbox \\{[\\s\\S]*?width:\\s*${fx.spinbox.width}px[\\s\\S]*?height:\\s*${fx.spinbox.height}px[\\s\\S]*?border:\\s*1px solid ${fx.spinbox.border}`),
  );
  assert.match(css, new RegExp(`\\.concept-model-info__group-title \\{[\\s\\S]*?border-bottom:\\s*1px solid ${fx.divider}`));
});
