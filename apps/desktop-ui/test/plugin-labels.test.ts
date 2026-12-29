// Contract tests for the vendor property-palette labels, value localizers and
// catalog coverage. The plugin sends stable machine keys/tokens; the host owns
// all user-visible wording (ADR 0030 D4).
import assert from 'node:assert/strict';
import test from 'node:test';
import { readFile } from 'node:fs/promises';

import {
  pluginClassLabel,
  pluginGroupLabel,
  pluginRowLabel,
  pluginValueLabel,
} from '../src/properties/plugin-labels.ts';
import { createTranslator } from '../src/i18n.ts';
import type { Translator } from '../src/i18n.ts';
import { readCatalog } from './helpers.ts';

const catalog: Record<string, string> = {
  'properties.vendor.attribute': '属性 · {name}',
  'properties.vendor.attribute_duplicate': '属性 · {name}（重复项 {index}）',
  'properties.vendor.unknown_label': '未知属性',
  'properties.tch.group.attributes': '属性',
  'properties.tch.class.TCH_SPACE': '天正房间',
  'properties.tch.class.TCH_WALL': '天正墙',
  'properties.tch.wall.height': '高度',
  'properties.tch.source.proxy_entity': '代理图元',
  'properties.tch.source.unknown_entity': '未知图元',
  'properties.tch.source.unknown': '未知来源',
  'properties.tch.value.unknown': '未知',
  'properties.tch.identity.tch_base.protected': '版本 {version}（受保护）',
  'properties.tch.value.typed': '{value}（{type}）',
  'properties.tch.value.items': '{count} 项',
  'properties.tch.value.true': '是',
  'properties.tch.value.false': '否',
  'properties.tch.type.bool': '布尔',
  'properties.tch.type.char': '字符',
  'properties.tch.type.short': '短整型',
  'properties.tch.type.long': '长整型',
  'properties.tch.type.text': '文本',
  'properties.tch.type.bag': '字段包',
  'properties.tch.type.double': '双精度浮点',
  'properties.tch.type.point2d': '二维点',
  'properties.tch.type.point3d': '三维点',
  'properties.tch.type.handle': '句柄',
  'properties.tch.type.unknown': '类型 {code}',
};
const t: Translator = (key, params) => {
  const template = catalog[key];
  if (template === undefined) return key;
  if (!params) return template;
  return template.replace(/\{([A-Za-z_][A-Za-z0-9_]*)\}/g, (match, name: string) =>
    params[name] === undefined || params[name] === null ? match : String(params[name]));
};

test('group and class labels fall back to the raw key', () => {
  assert.equal(pluginGroupLabel('attributes', t), '属性');
  assert.equal(pluginGroupLabel('missing', t), 'missing');
  assert.equal(pluginClassLabel('TCH_SPACE', t), '天正房间');
  assert.equal(pluginClassLabel('TCH_UNKNOWN', t), 'TCH_UNKNOWN');
});

test('attribute rows decode encoded names, collapse duplicate prefixes and localize duplicates', () => {
  assert.equal(pluginRowLabel('attributes.S5', t), '属性 · S5');
  assert.equal(pluginRowLabel('attributes.S5#2', t), '属性 · S5（重复项 2）');
  assert.equal(pluginRowLabel('attributes.attributes.S5', t), '属性 · S5');
  assert.equal(pluginRowLabel('attributes.%E5%9E%8B%E5%8F%B7', t), '属性 · 型号');
  assert.equal(pluginRowLabel('attributes.text.0', t), '属性 · text.0');
  assert.equal(pluginRowLabel('wall.height', t), '高度');
});

test('an unknown row key shows localized copy instead of mixing it with the machine key', () => {
  assert.equal(pluginRowLabel('mystery', t), '未知属性');
  assert.ok(!pluginRowLabel('mystery', t).includes('mystery'));
});

test('machine values are localized without changing numeric or text payloads', () => {
  assert.equal(pluginValueLabel('identity.class', 'TCH_WALL', t), '天正墙');
  assert.equal(pluginValueLabel('identity.class', 'TCH_UNKNOWN', t), 'TCH_UNKNOWN');
  assert.equal(pluginValueLabel('identity.source', 'proxy-entity', t), '代理图元');
  assert.equal(pluginValueLabel('identity.source', 'unknown-entity', t), '未知图元');
  assert.equal(pluginValueLabel('identity.source', 'unknown', t), '未知来源');
  assert.equal(pluginValueLabel('identity.layer', 'unknown', t), '未知');
  assert.equal(pluginValueLabel('identity.layer', 'WALLS (1)', t), 'WALLS (1)');
  assert.equal(pluginValueLabel('identity.tch_base', '6 protected', t), '版本 6（受保护）');
  assert.equal(pluginValueLabel('identity.tch_base', '6', t), '6');
  assert.equal(pluginValueLabel('attributes.S5', '42 (long)', t), '42（长整型）');
  assert.equal(pluginValueLabel('attributes.S5', 'true (bool)', t), '是（布尔）');
  assert.equal(pluginValueLabel('attributes.S5', 'false (bool)', t), '否（布尔）');
  assert.equal(pluginValueLabel('attributes.S5', 'items:3 (bag)', t), '3 项（字段包）');
  assert.equal(pluginValueLabel('attributes.S5', 'x (type_99)', t), 'x（类型 99）');
  assert.equal(pluginValueLabel('attributes.S5', '三层 (text)', t), '三层（文本）');
  assert.equal(pluginValueLabel('attributes.S5', '1, 2, 3 (point3d)', t), '1, 2, 3（三维点）');
  assert.equal(pluginValueLabel('wall.height', '3', t), '3');
});

test('both real catalogs translate every TCH class the plugin can emit', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  const source = await readFile(new URL('../../../plugins/tch/src/core/classes.ts', import.meta.url), 'utf8');
  const names = new Set<string>();
  for (const blockName of ['DECODED', 'NO_DISPLAY']) {
    const match = new RegExp(`const ${blockName}[^=]*=\\s*\\{([\\s\\S]*?)\\n\\};`).exec(source);
    assert.ok(match, `${blockName} block must be readable`);
    for (const entry of match[1].matchAll(/^\s*(TCH_[A-Za-z0-9_]+)\s*:/gm)) names.add(entry[1]);
  }
  assert.ok(names.size > 100, 'the plugin class registry must be enumerated');
  for (const name of names) {
    const key = `properties.tch.class.${name}`;
    assert.equal(typeof zh[key], 'string', `zh-CN missing ${key}`);
    assert.equal(typeof en[key], 'string', `en missing ${key}`);
    assert.notEqual(zh[key], name, `zh-CN must translate ${name}`);
    assert.notEqual(en[key], name, `en must translate ${name}`);
  }
  const tzh = createTranslator({ 'zh-CN': zh, en }, 'zh-CN');
  const ten = createTranslator({ 'zh-CN': zh, en }, 'en');
  for (const [locale, translate] of [['zh-CN', tzh], ['en', ten]] as const) {
    assert.equal(pluginValueLabel('identity.class', 'TCH_WALL', translate), translate('properties.tch.class.TCH_WALL'), locale);
    assert.ok(!pluginValueLabel('identity.class', 'TCH_WALL', translate).includes('TCH_'), locale);
    assert.equal(pluginValueLabel('identity.source', 'proxy-entity', translate), translate('properties.tch.source.proxy_entity'), locale);
    assert.equal(pluginValueLabel('identity.tch_base', '6 protected', translate), translate('properties.tch.identity.tch_base.protected', { version: '6' }), locale);
  }
});
