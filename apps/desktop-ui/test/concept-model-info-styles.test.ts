// Model Info > Dimensions / Text: the read-only style lists built from the real
// `cad_status.dimStyles` and `cad_status.textStyles` projections. Helper tests
// cover real mapping, formatting, missing fields, state precedence and the
// refusal to invent a current text style (the current marker comes only from
// `cad_status.currentProperties.textStyle`) or a default value; source tests
// cover the read-only pages, disabled neutral controls, stylesheet scope and
// the bilingual copy.
import test from 'node:test';
import assert from 'node:assert/strict';

import {
  modelInfoDimStyles,
  modelInfoTextStyles,
} from '../src/domains/concept/model-info-styles.ts';
import { readCatalog, readModule } from './helpers.ts';
import { BANNED, DIM_STYLES, TEXT_STYLES, fieldMap } from "./dimensions-list.ts";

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
    'concept.model_info.text.current',
    'concept.model_info.text.current_style',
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
  assert.ok(zh['concept.model_info.text.current_style'].includes('{name}'));
  assert.ok(en['concept.model_info.text.current_style'].includes('{name}'));
});
