// Dimension Style Modify P0 alignment: short official labels, one editor per
// stored variable (no raw duplicates), DIMPOST prefix/suffix round-trip,
// DIMZIN checkbox bits, negative DIMLFAC/DIMGAP flags and the Text Style entry.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import {
  DIM_STYLE_ALL_FIELDS,
  DIM_STYLE_ZERO_SUPPRESSION_OPTIONS,
  dimStyleApplyLayoutOnly,
  dimStyleApplyPostfixPrefix,
  dimStyleApplyPostfixSuffix,
  dimStyleApplyTextFrame,
  dimStyleApplyZeroSuppressionBit,
  dimStyleComposePostfix,
  dimStyleDraft,
  dimStyleFieldErrorKey,
  dimStyleFieldLabelKey,
  dimStyleLayoutOnly,
  dimStyleModifyCommand,
  dimStyleModifyPlan,
  dimStylePostfixView,
  dimStyleTextFrame,
  dimStyleZeroSuppressionBits,
} from '../src/properties/dimension-style.ts';
import {
  DIM_STYLE_LAYOUT_FIELDS,
  DIM_STYLE_TAB_LAYOUT,
} from '../src/properties/dimension-style-layout.ts';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');

const styleRow = {
  name: 'Standard',
  current: true,
  textHeight: 2.5,
  arrowSize: 2.5,
  extOffset: 0.625,
  extBeyond: 1.25,
  textGap: 0.625,
  scale: 1,
  decimals: 4,
  centerMark: 0,
  linearFactor: 1,
  rounding: 0,
  textStyleName: 'Standard',
  textVertical: 1,
  postfix: '',
  suppressExt1: false,
  suppressExt2: false,
  suppressDim1: false,
  suppressDim2: false,
};

function tabGroup(tabId, groupId) {
  const tab = DIM_STYLE_TAB_LAYOUT.find(candidate => candidate.id === tabId);
  return tab?.groups.find(group => group.id === groupId);
}

test('dimension style field labels are the short official labels without DIM suffixes', () => {
  for (const [locale, catalog] of [['zh-CN', zh], ['en', en]]) {
    for (const key of Object.keys(catalog)) {
      if (!key.startsWith('dim_style.')) continue;
      assert.equal(/\(DIM[A-Z0-9]+\)/.test(catalog[key]), false, `${locale}:${key}`);
      assert.equal(/AutoCAD|2024/i.test(catalog[key]), false, `${locale}:${key}`);
    }
    for (const field of DIM_STYLE_ALL_FIELDS) {
      const key = dimStyleFieldLabelKey(field);
      assert.equal(typeof catalog[key], 'string', `${locale}:${key}`);
      assert.ok(catalog[key].trim().length > 0, `${locale}:${key}`);
    }
  }
  assert.equal(en['dim_style.field.dimLineColor'], 'Color');
  assert.equal(en['dim_style.field.extLineColor'], 'Color');
  assert.equal(en['dim_style.field.dimLineLineweight'], 'Lineweight');
  assert.equal(en['dim_style.field.extLineLineweight'], 'Lineweight');
  assert.equal(en['dim_style.field.textColor'], 'Text color');
  assert.equal(en['dim_style.field.textHeight'], 'Text height');
  assert.equal(zh['dim_style.field.dimLineColor'], '颜色');
  assert.equal(zh['dim_style.field.dimLineLineweight'], '线宽');
});

test('Text and Fit tabs hide raw duplicates already covered by a derived control', () => {
  const alignment = tabGroup('text', 'text_alignment');
  assert.ok(alignment);
  assert.deepEqual(alignment.entries.map(entry => entry.kind), ['textAlignment']);
  const fit = tabGroup('fit', 'fit_options');
  assert.ok(fit);
  assert.equal(fit.entries.some(entry => entry.kind === 'field' && (entry.field === 'textFit' || entry.field === 'textInsideExtensions')), false);
  assert.ok(fit.entries.some(entry => entry.kind === 'fitOptions'));
  const zero = tabGroup('primaryUnits', 'zero_suppression');
  assert.ok(zero);
  assert.equal(zero.entries.some(entry => entry.kind === 'field' && entry.field === 'zeroSuppression'), false);
  assert.equal(zero.entries.some(entry => entry.kind === 'pending' && entry.id.startsWith('zero')), false);
  assert.ok(zero.entries.some(entry => entry.kind === 'zeroSuppression'));
  assert.ok(zero.entries.some(entry => entry.kind === 'field' && entry.field === 'subUnitsFactor'));
  assert.ok(zero.entries.some(entry => entry.kind === 'field' && entry.field === 'subUnitSuffix'));
  assert.equal(zero.entries.some(entry => entry.kind === 'pending'), false);
  const featureScale = tabGroup('fit', 'dimension_feature_scale');
  assert.ok(featureScale);
  assert.deepEqual(featureScale.entries.map(entry => entry.kind), ['scaleForFeatures']);
  assert.equal(featureScale.entries.some(entry => entry.kind === 'field' && entry.field === 'scale'), false);
  // Every stored field still has exactly one layout reference (no loss).
  assert.equal(DIM_STYLE_LAYOUT_FIELDS.length, 77);
  assert.equal(new Set(DIM_STYLE_LAYOUT_FIELDS).size, 77);
  assert.deepEqual([...DIM_STYLE_LAYOUT_FIELDS].sort(), [...DIM_STYLE_ALL_FIELDS].sort());
});

test('DIMPOST splits around <> and preserves unparseable custom text', () => {
  assert.deepEqual(dimStylePostfixView(''), { kind: 'template', prefix: '', suffix: '' });
  assert.deepEqual(dimStylePostfixView('<>'), { kind: 'template', prefix: '', suffix: '' });
  assert.deepEqual(dimStylePostfixView('R<>mm'), { kind: 'template', prefix: 'R', suffix: 'mm' });
  assert.deepEqual(dimStylePostfixView(' mm'), { kind: 'custom', text: ' mm' });
  assert.deepEqual(dimStylePostfixView('<><>'), { kind: 'custom', text: '<><>' });
  assert.equal(dimStyleComposePostfix('R', ' mm'), 'R<> mm');

  const draft = dimStyleDraft(styleRow);
  const prefixed = dimStyleApplyPostfixPrefix(draft, 'Ø');
  assert.equal(prefixed.postfix, 'Ø<>');
  const suffixed = dimStyleApplyPostfixSuffix(prefixed, ' mm');
  assert.equal(suffixed.postfix, 'Ø<> mm');
  // Round-trip through the view.
  assert.deepEqual(dimStylePostfixView(suffixed.postfix), { kind: 'template', prefix: 'Ø', suffix: ' mm' });
  const plan = dimStyleModifyPlan(styleRow, suffixed);
  assert.equal(plan.errorKey, null);
  assert.deepEqual(plan.assignments, [['DIMPOST', '"Ø<> mm"']]);
  assert.equal(dimStyleModifyCommand('Standard', plan.assignments), 'DIMSTYLE MODIFY Standard DIMPOST "Ø<> mm"');

  // A custom value without <> stays read-only and untouched by other edits.
  const customStyle = { ...styleRow, postfix: ' mm' };
  const customDraft = dimStyleDraft(customStyle);
  assert.equal(customDraft.postfix, ' mm');
  assert.equal(dimStyleApplyPostfixPrefix(customDraft, 'R').postfix, ' mm');
  assert.equal(dimStyleApplyPostfixSuffix(customDraft, 'R').postfix, ' mm');
  const customPlan = dimStyleModifyPlan(customStyle, { ...customDraft, textHeight: '3.5' });
  assert.equal(customPlan.errorKey, null);
  assert.deepEqual(customPlan.assignments, [['DIMTXT', '3.5']]);

  // Opening the dialog with the default empty template never writes DIMPOST.
  assert.deepEqual(dimStyleModifyPlan(styleRow, dimStyleDraft(styleRow)).assignments, []);
  // Clearing a stored template writes the canonical <> bare measurement.
  const cleared = dimStyleModifyPlan({ ...styleRow, postfix: 'R<>mm' }, dimStyleDraft(styleRow));
  assert.deepEqual(cleared.assignments, [['DIMPOST', '<>']]);
  // An unchanged custom text with quotes is preserved and does not block other edits.
  const quotedCustom = { ...styleRow, postfix: 'a"b' };
  const quotedPlan = dimStyleModifyPlan(quotedCustom, { ...dimStyleDraft(quotedCustom), textHeight: '4' });
  assert.equal(quotedPlan.errorKey, null);
  assert.deepEqual(quotedPlan.assignments, [['DIMTXT', '4']]);
  // A newly typed invalid postfix still reports the value error.
  assert.equal(dimStyleFieldErrorKey('postfix', 'a"b'), 'dim_style.error.value');
});

test('DIMZIN checkboxes map to the official 0..3 and 4/8 combination and preserve unknown bits', () => {
  assert.deepEqual(DIM_STYLE_ZERO_SUPPRESSION_OPTIONS.map(option => option.bit), [
    'leading', 'trailing', 'zeroFeet', 'zeroInches',
  ]);
  const draft = dimStyleDraft(styleRow);
  assert.deepEqual(dimStyleZeroSuppressionBits({ ...draft, zeroSuppression: '0' }),
    { leading: false, trailing: false, zeroFeet: true, zeroInches: true });
  assert.deepEqual(dimStyleZeroSuppressionBits({ ...draft, zeroSuppression: '1' }),
    { leading: false, trailing: false, zeroFeet: false, zeroInches: false });
  assert.deepEqual(dimStyleZeroSuppressionBits({ ...draft, zeroSuppression: '2' }),
    { leading: false, trailing: false, zeroFeet: false, zeroInches: true });
  assert.deepEqual(dimStyleZeroSuppressionBits({ ...draft, zeroSuppression: '3' }),
    { leading: false, trailing: false, zeroFeet: true, zeroInches: false });
  assert.deepEqual(dimStyleZeroSuppressionBits({ ...draft, zeroSuppression: '12' }),
    { leading: true, trailing: true, zeroFeet: true, zeroInches: true });
  assert.deepEqual(dimStyleZeroSuppressionBits({ ...draft, zeroSuppression: '5' }),
    { leading: true, trailing: false, zeroFeet: false, zeroInches: false });
  assert.deepEqual(dimStyleZeroSuppressionBits({ ...draft, zeroSuppression: '15' }),
    { leading: true, trailing: true, zeroFeet: true, zeroInches: false });

  assert.equal(dimStyleApplyZeroSuppressionBit({ ...draft, zeroSuppression: '0' }, 'leading', true).zeroSuppression, '4');
  assert.equal(dimStyleApplyZeroSuppressionBit({ ...draft, zeroSuppression: '12' }, 'trailing', false).zeroSuppression, '4');
  assert.equal(dimStyleApplyZeroSuppressionBit({ ...draft, zeroSuppression: '4' }, 'zeroInches', false).zeroSuppression, '7');
  // 0 suppresses zero feet and zero inches; unchecking only `0 inches` moves
  // to the official state 3 (include zero inches, suppress zero feet).
  assert.equal(dimStyleApplyZeroSuppressionBit({ ...draft, zeroSuppression: '0' }, 'zeroInches', false).zeroSuppression, '3');
  assert.equal(dimStyleApplyZeroSuppressionBit({ ...draft, zeroSuppression: '2' }, 'zeroFeet', true).zeroSuppression, '0');
  assert.equal(dimStyleApplyZeroSuppressionBit({ ...draft, zeroSuppression: '1' }, 'zeroFeet', true).zeroSuppression, '3');
  // A bit this build has no checkbox for stays in the stored value.
  assert.equal(dimStyleApplyZeroSuppressionBit({ ...draft, zeroSuppression: '16' }, 'leading', true).zeroSuppression, '20');

  const plan = dimStyleModifyPlan(styleRow, { ...draft, zeroSuppression: '5' });
  assert.equal(plan.errorKey, null);
  assert.deepEqual(plan.assignments, [['DIMZIN', '5']]);
});

test('negative DIMLFAC and DIMGAP are the official layout-only and text-frame flags', () => {
  const draft = dimStyleDraft(styleRow);
  assert.equal(dimStyleLayoutOnly({ ...draft, linearFactor: '1' }), false);
  assert.equal(dimStyleLayoutOnly({ ...draft, linearFactor: '-2' }), true);
  assert.equal(dimStyleApplyLayoutOnly({ ...draft, linearFactor: '2.5' }, true).linearFactor, '-2.5');
  assert.equal(dimStyleApplyLayoutOnly({ ...draft, linearFactor: '-2.5' }, false).linearFactor, '2.5');
  assert.equal(dimStyleApplyLayoutOnly({ ...draft, linearFactor: '0' }, true).linearFactor, '-1');
  assert.equal(dimStyleApplyLayoutOnly({ ...draft, linearFactor: '0' }, false).linearFactor, '1');

  assert.equal(dimStyleTextFrame({ ...draft, textGap: '0.625' }), false);
  assert.equal(dimStyleTextFrame({ ...draft, textGap: '-0.625' }), true);
  assert.equal(dimStyleApplyTextFrame({ ...draft, textGap: '0.625' }, true).textGap, '-0.625');
  assert.equal(dimStyleApplyTextFrame({ ...draft, textGap: '-0.625' }, false).textGap, '0.625');
  assert.equal(dimStyleApplyTextFrame({ ...draft, textGap: '0' }, true).textGap, '-0.625');
  // Negative values validate locally and are sent with their sign.
  assert.equal(dimStyleFieldErrorKey('textGap', '-0.625'), null);
  assert.equal(dimStyleFieldErrorKey('linearFactor', '-2'), null);
  const plan = dimStyleModifyPlan(styleRow, {
    ...draft, linearFactor: '-2', textGap: '-0.625',
  });
  assert.equal(plan.errorKey, null);
  assert.deepEqual(plan.assignments, [['DIMGAP', '-0.625'], ['DIMLFAC', '-2']]);
  const style = { ...styleRow, linearFactor: -2, textGap: -0.625 };
  const clear = dimStyleModifyPlan(style, { ...dimStyleDraft(style), linearFactor: '2', textGap: '0.625' });
  assert.equal(clear.errorKey, null);
  assert.deepEqual(clear.assignments, [['DIMGAP', '0.625'], ['DIMLFAC', '2']]);
});

test('the Text Style browse button opens the Text Style dialog entry', async () => {
  const modify = await readModule('components/DimensionStyleModify.tsx');
  const dialog = await readModule('components/DimensionStyleDialog.tsx');
  const surfaces = await readModule('chrome/surfaces.ts');
  assert.ok(surfaces.includes('export function openTextStyle()'));
  assert.ok(dialog.includes("import { openTextStyle } from '../chrome/surfaces.ts';"));
  assert.ok(dialog.includes('onOpenTextStyle={openTextStyle}'));
  assert.ok(modify.includes("t('dim_style.text_style_browse')"));
  assert.ok(modify.includes("t('dim_style.text_style_browse_title')"));
  assert.ok(modify.includes('onOpenTextStyle'));
  assert.ok(modify.includes("entry.control === 'postfix'"));
  assert.ok(modify.includes('dimStyleApplyTextAlignment'));
  assert.ok(modify.includes('dimStyleApplyFitOption'));
  assert.ok(modify.includes('dimStyleApplyZeroSuppressionBit'));
  assert.ok(modify.includes('dimStyleApplyLayoutOnly'));
  assert.ok(modify.includes('dimStyleApplyTextFrame'));
  for (const key of [
    'dim_style.postfix.prefix', 'dim_style.postfix.suffix', 'dim_style.postfix.custom',
    'dim_style.postfix.custom_label',
    'dim_style.zero.leading', 'dim_style.zero.trailing', 'dim_style.zero.feet',
    'dim_style.zero.inches', 'dim_style.frame_text', 'dim_style.layout_only',
    'dim_style.text_style_browse', 'dim_style.text_style_browse_title',
  ]) {
    assert.ok(en[key]?.trim().length > 0, `en:${key}`);
    assert.ok(zh[key]?.trim().length > 0, `zh:${key}`);
  }
});
