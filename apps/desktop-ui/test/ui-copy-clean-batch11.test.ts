// Batch 11: the last two user-visible values that named an implementation
// detail (a parser crate, a CAD-reader verification gap and a DXF `SOLID`
// record). The catalogs must keep the real limits in user language: DWG
// read/write is by the built-in component, and SOLID accepts 3 or 4 corner
// points, stores a two-triangle mesh and exports DXF as a polyface mesh.
// Keys, placeholders and the ordinary word "Quadrant" (which a case-insensitive
// `ADR` scan falsely matches) stay unchanged.
import test from 'node:test';
import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { readCatalog } from './helpers.ts';

const TARGET_KEYS = ['draw.kind.solid.hint', 'open.notice.detail.dwg'];
const KEY_COUNT = 10595;
const KEY_SET_DIGEST =
  'd71c377cc0867c9268bee93b4662140bccd5d27b75432a8d2907aa97163e7a8a';

const DEV_ZH = /acadrust|第三方|SOLID\s*记录|\bADR\b|未验证/i;
const DEV_EN = /acadrust|third-party|SOLID\s+record|\bADR\b|not verified|implemented by/i;

const PLACEHOLDER = /(?<!\\)\{([A-Za-z_][A-Za-z0-9_]*)\}/g;
const placeholders = (value: string) =>
  [...value.matchAll(PLACEHOLDER)].map(match => match[1]).sort();

const QUADRANT_KEYS: Record<string, Record<string, string>> = {
  'zh-CN': {
    'command.log.snap.quadrant': '象限点',
    'snap.kind.quadrant': '象限点',
    'drafting_settings.osnap.quadrant': '象限点',
    'drafting_settings.qp.quadrant': '象限',
    'drafting_settings.sc.quadrant': '象限',
    'drafting_settings.qp.quadrant.top_right': '右上',
    'drafting_settings.qp.quadrant.top_left': '左上',
    'drafting_settings.qp.quadrant.bottom_right': '右下',
    'drafting_settings.qp.quadrant.bottom_left': '左下',
  },
  en: {
    'command.log.snap.quadrant': 'Quadrant',
    'snap.kind.quadrant': 'Quadrant',
    'drafting_settings.osnap.quadrant': 'Quadrant',
    'drafting_settings.qp.quadrant': 'Quadrant',
    'drafting_settings.sc.quadrant': 'Quadrant',
    'drafting_settings.qp.quadrant.top_right': 'Top-Right',
    'drafting_settings.qp.quadrant.top_left': 'Top-Left',
    'drafting_settings.qp.quadrant.bottom_right': 'Bottom-Right',
    'drafting_settings.qp.quadrant.bottom_left': 'Bottom-Left',
  },
};

test('the two cleaned values use user-facing copy in both catalogs', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  for (const key of TARGET_KEYS) {
    assert.equal(typeof zh[key], 'string', `zh-CN ${key} must exist`);
    assert.equal(typeof en[key], 'string', `en ${key} must exist`);
    assert.ok(zh[key].trim().length > 0, `zh-CN ${key} must not be empty`);
    assert.ok(en[key].trim().length > 0, `en ${key} must not be empty`);
    assert.doesNotMatch(zh[key], DEV_ZH, `zh-CN ${key} uses development wording`);
    assert.doesNotMatch(en[key], DEV_EN, `en ${key} uses development wording`);
  }
});

test('key sets and placeholder sets stay unchanged', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  const zhKeys = Object.keys(zh).sort();
  const enKeys = Object.keys(en).sort();
  assert.deepEqual(zhKeys, enKeys);
  assert.equal(zhKeys.length, KEY_COUNT);
  const digest = createHash('sha256').update(JSON.stringify(zhKeys)).digest('hex');
  assert.equal(digest, KEY_SET_DIGEST);

  for (const key of zhKeys) {
    assert.deepEqual(
      placeholders(zh[key]),
      placeholders(en[key]),
      `placeholders differ for ${key}`,
    );
  }
  for (const key of TARGET_KEYS) {
    assert.deepEqual(placeholders(zh[key]), [], `zh-CN ${key} must take no placeholder`);
    assert.deepEqual(placeholders(en[key]), [], `en ${key} must take no placeholder`);
  }
});

test('ordinary quadrant copy is not rewritten by the ADR scan', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  for (const [lang, catalog] of [['zh-CN', zh], ['en', en]]) {
    const quadrantKeys = Object.keys(catalog)
      .filter(key => key.includes('quadrant'))
      .sort();
    assert.deepEqual(
      quadrantKeys,
      Object.keys(QUADRANT_KEYS[lang]).sort(),
      `${lang} quadrant keys must stay unchanged`,
    );
    for (const [key, value] of Object.entries(QUADRANT_KEYS[lang])) {
      assert.equal(catalog[key], value, `${lang} ${key} must stay unchanged`);
    }
  }
});

test('SOLID keeps its real capability, storage and DXF export limits', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');

  assert.equal(zh['draw.kind.solid'], '实心面（SOLID）');
  assert.equal(en['draw.kind.solid'], 'Solid (filled face)');

  const zhSolid = zh['draw.kind.solid.hint'];
  const enSolid = en['draw.kind.solid.hint'];
  assert.equal(
    zhSolid,
    '输入 SOLID <x,y> <x,y> <x,y> [<x,y>]：用 3 或 4 个点创建实心三角形或四边形，保存为两个三角形的网格。不会只画未填充轮廓；DXF 导出写成多面网格（polyface mesh）。',
  );
  assert.equal(
    enSolid,
    'Type SOLID <x,y> <x,y> <x,y> [<x,y>]: creates a filled triangle or quadrilateral from 3 or 4 points, stored as a two-triangle mesh. The outline is never drawn as an unfilled line; DXF export writes a polyface mesh.',
  );

  assert.match(zhSolid, /SOLID <x,y> <x,y> <x,y> \[<x,y>\]/);
  assert.match(zhSolid, /3 或 4 个点/);
  assert.match(zhSolid, /实心三角形/);
  assert.match(zhSolid, /四边形/);
  assert.match(zhSolid, /两个三角形的网格/);
  assert.match(zhSolid, /不会只画未填充轮廓/);
  assert.match(zhSolid, /DXF 导出写成多面网格/);
  assert.match(zhSolid, /polyface mesh/);
  assert.doesNotMatch(zhSolid, /SOLID\s*记录/);

  assert.match(enSolid, /SOLID <x,y> <x,y> <x,y> \[<x,y>\]/);
  assert.match(enSolid, /3 or 4 points/);
  assert.match(enSolid, /filled triangle/);
  assert.match(enSolid, /quadrilateral/);
  assert.match(enSolid, /two-triangle mesh/);
  assert.match(enSolid, /unfilled line/);
  assert.match(enSolid, /DXF export writes a polyface mesh/);
  assert.doesNotMatch(enSolid, /SOLID\s+record/);
});

test('DWG notice keeps the unpublished-format boundary without parser names', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');

  assert.equal(zh['open.notice.detail.dwg'], 'DWG 的二进制格式未公开；读写由内置组件实现。');
  assert.equal(
    en['open.notice.detail.dwg'],
    'The DWG binary format is not published; reading and writing are handled internally.',
  );
  assert.match(zh['open.notice.detail.dwg'], /DWG/);
  assert.match(zh['open.notice.detail.dwg'], /二进制格式未公开/);
  assert.match(zh['open.notice.detail.dwg'], /读写由内置组件实现/);
  assert.match(en['open.notice.detail.dwg'], /DWG binary format is not published/);
  assert.match(en['open.notice.detail.dwg'], /reading and writing are handled internally/);
  assert.doesNotMatch(zh['open.notice.detail.dwg'], /acadrust|第三方|验证/i);
  assert.doesNotMatch(en['open.notice.detail.dwg'], /acadrust|third-party|verified/i);

  // Neighbouring format notices are out of scope and keep their wording.
  assert.equal(
    zh['open.notice.detail.dgn'],
    'DGN V7/V8 未公开；解析依赖第三方实现，上游已知的 V8 风险超出本软件能修复的范围。',
  );
  assert.equal(
    en['open.notice.detail.dgn'],
    'DGN V7/V8 is not published; parsing relies on a third-party implementation whose known V8 risks are outside what this application can fix.',
  );
});
