// Round-19 BIM registry contracts: the view-bar detail options
// (`bim.viewbar.detail.coarse|medium|fine`) and the keynote-leader offset
// fields (`bim.annotationtools.dx|dy`) are translated in both catalogs, and the
// properties Type Properties fallback names the live Type Selector instead of
// denying type switching. Source references are pinned to the catalog keys.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import { detailOptions } from '../src/domains/bim/viewbar-model.ts';

const NEW_KEYS = {
  'bim.viewbar.detail.coarse': { zh: '粗略', en: 'Coarse' },
  'bim.viewbar.detail.medium': { zh: '中等', en: 'Medium' },
  'bim.viewbar.detail.fine': { zh: '精细', en: 'Fine' },
  'bim.annotationtools.dx': { zh: '偏移 X', en: 'Offset X' },
  'bim.annotationtools.dy': { zh: '偏移 Y', en: 'Offset Y' },
} as const;

const TYPE_PENDING = {
  zh: '选择单个已有族类型的图元以查看类型参数；类型切换使用上方类型选择器。',
  en: 'Select a single element with a loaded family type to view its type parameters; use the Type Selector above to switch types.',
} as const;

const PRODUCT = /revit|autocad|autodesk|solidworks|sketchup|archicad|yacr/i;

const DEV_COPY =
  /尚未实现|未实现|未建模|未接线|宿主|本构建|本宿主|本版本|待定|占位|暂不支持|类型属性切换|\bpending\b|not implemented|not supported|not modeled|not modelled|not wired|\bhost\b|\bADR\b|this build|this host|placeholder/i;

const PLACEHOLDER = /\{[A-Za-z_][A-Za-z0-9_]*\}/;

test('the five round-19 keys exist in both catalogs with exact copy and 11572 keys', async () => {
  assert.equal(Object.keys(NEW_KEYS).length, 5, 'the round adds exactly five keys');
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  assert.equal(Object.keys(zh).length, 11572, 'zh-CN key count');
  assert.equal(Object.keys(en).length, 11572, 'en key count');
  assert.deepEqual(Object.keys(zh).sort(), Object.keys(en).sort(), 'catalogs stay in step');
  for (const [key, copy] of Object.entries(NEW_KEYS)) {
    assert.equal(zh[key], copy.zh, `zh-CN ${key}`);
    assert.equal(en[key], copy.en, `en ${key}`);
    for (const value of [zh[key], en[key]]) {
      assert.equal(typeof value, 'string', `${key} is a string`);
      assert.ok(value.trim().length > 0, `${key} is not empty`);
      assert.doesNotMatch(value, PLACEHOLDER, `${key} carries no placeholder`);
      assert.doesNotMatch(value, PRODUCT, `${key} names no product`);
      assert.doesNotMatch(value, DEV_COPY, `${key} uses no development wording`);
    }
  }
});

test('type_pending points at the Type Selector instead of denying type switching', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  assert.equal(zh['bim.dock.properties.type_pending'], TYPE_PENDING.zh, 'zh-CN type_pending');
  assert.equal(en['bim.dock.properties.type_pending'], TYPE_PENDING.en, 'en type_pending');
  for (const [locale, value] of [['zh-CN', TYPE_PENDING.zh], ['en', TYPE_PENDING.en]]) {
    assert.ok(value.trim().length > 0, `${locale} type_pending is not empty`);
    assert.doesNotMatch(value, DEV_COPY, `${locale} type_pending uses no development wording`);
    assert.doesNotMatch(value, PRODUCT, `${locale} type_pending names no product`);
  }
  assert.match(zh['bim.dock.properties.type_pending'], /类型选择器/);
  assert.match(en['bim.dock.properties.type_pending'], /Type Selector/);
  assert.doesNotMatch(zh['bim.dock.properties.type_pending'], /类型属性切换暂不支持/);
  assert.doesNotMatch(en['bim.dock.properties.type_pending'], /not supported/i);
});

test('model and panel source references resolve to both catalogs', async () => {
  const viewbar = await readModule('domains/bim/viewbar-model.ts');
  assert.ok(viewbar.includes('bim.viewbar.detail.${token}'), 'viewbar-model builds detail label keys');
  const annotationTools = await readModule('domains/bim/BimAnnotationTools.tsx');
  assert.ok(annotationTools.includes("t('bim.annotationtools.dx')"), 'panel references dx');
  assert.ok(annotationTools.includes("t('bim.annotationtools.dy')"), 'panel references dy');
  const annotationModel = await readModule('domains/bim/annotation-tools-model.ts');
  assert.match(annotationModel, /readonly dx: string;/);
  assert.match(annotationModel, /readonly dy: string;/);

  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  const options = detailOptions();
  assert.deepEqual(options.map(option => option.labelKey), [
    'bim.viewbar.detail.coarse',
    'bim.viewbar.detail.medium',
    'bim.viewbar.detail.fine',
  ]);
  const referenced = [
    ...options.map(option => option.labelKey),
    'bim.annotationtools.dx',
    'bim.annotationtools.dy',
  ];
  for (const key of referenced) {
    for (const [locale, catalog] of [['zh-CN', zh], ['en', en]]) {
      assert.equal(typeof catalog[key], 'string', `${locale} resolves ${key}`);
      assert.ok(catalog[key].trim().length > 0, `${locale} ${key} is not empty`);
    }
  }
});
