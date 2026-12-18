// Contract tests for the vendor property-palette label fallbacks.
import assert from 'node:assert/strict';
import test from 'node:test';

import { pluginClassLabel, pluginGroupLabel, pluginRowLabel } from '../src/properties/plugin-labels.ts';
import type { Translator } from '../src/i18n.ts';

const catalog: Record<string, string> = {
  'properties.tch.group.attributes': '属性',
  'properties.tch.class.TCH_SPACE': '天正房间',
  'properties.tch.wall.height': '高度',
};
const t: Translator = (key, params) => {
  if (catalog[key] !== undefined) return catalog[key];
  if (key === 'properties.vendor.attribute') return `属性 · ${String(params?.name ?? '')}`;
  if (key === 'properties.vendor.unknown_key') return `未知属性：${String(params?.key ?? '')}`;
  return key;
};

test('group and class labels fall back to the raw key', () => {
  assert.equal(pluginGroupLabel('attributes', t), '属性');
  assert.equal(pluginGroupLabel('missing', t), 'missing');
  assert.equal(pluginClassLabel('TCH_SPACE', t), '天正房间');
  assert.equal(pluginClassLabel('TCH_UNKNOWN', t), 'TCH_UNKNOWN');
});

test('attribute rows keep their stored name; other unknown rows use the unknown-key sentence', () => {
  assert.equal(pluginRowLabel('attributes.S5', t), '属性 · S5');
  assert.equal(pluginRowLabel('attributes.text.0', t), '属性 · text.0');
  assert.equal(pluginRowLabel('wall.height', t), '高度');
  assert.equal(pluginRowLabel('mystery', t), '未知属性：mystery');
});
