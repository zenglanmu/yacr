// Fifth batch of user-visible copy cleanup: command-catalog labels under
// draw.kind.* (excluding .hint) must stay user-readable without development
// annotations such as "（未实现）" / "(not implemented)".
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog } from './helpers.ts';

const DEV_COPY =
  /尚未实现|未实现|未接线|未建模|宿主|\bpending\b|not implemented|not wired|not modeled|not modelled|\bhost\b/i;

function labelKeys(catalog: Record<string, string>): string[] {
  return Object.keys(catalog)
    .filter(key => key.startsWith('draw.kind.') && !key.endsWith('.hint'))
    .sort();
}

test('all draw.kind labels are user-readable without development annotations', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  const zhKeys = labelKeys(zh);
  const enKeys = labelKeys(en);
  assert.equal(zhKeys.length, 934);
  assert.deepEqual(enKeys, zhKeys);
  for (const key of zhKeys) {
    assert.equal(typeof zh[key], 'string', `zh-CN ${key} must exist`);
    assert.equal(typeof en[key], 'string', `en ${key} must exist`);
    assert.ok(zh[key].trim().length > 0, `zh-CN ${key} must not be empty`);
    assert.ok(en[key].trim().length > 0, `en ${key} must not be empty`);
    assert.doesNotMatch(zh[key], DEV_COPY, `zh-CN ${key} uses development wording`);
    assert.doesNotMatch(en[key], DEV_COPY, `en ${key} uses development wording`);
  }
});

test('both catalogs declare the same key set and matching label placeholders', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  assert.deepEqual(Object.keys(zh).sort(), Object.keys(en).sort());
  const placeholder = /(?<!\\)\{([A-Za-z_][A-Za-z0-9_]*)\}/g;
  for (const key of labelKeys(zh)) {
    const a = [...zh[key].matchAll(placeholder)].map(match => match[1]).sort();
    const b = [...en[key].matchAll(placeholder)].map(match => match[1]).sort();
    assert.deepEqual(a, b, `placeholders differ for ${key}`);
  }
});

test('real command names survive the label cleanup', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  assert.equal(zh['draw.kind.dimarc'], '弧长标注');
  assert.equal(en['draw.kind.dimarc'], 'Arc-length dimension');
  assert.equal(zh['draw.kind.newsheetset'], 'NEWSHEETSET');
  assert.equal(en['draw.kind.newsheetset'], 'NEWSHEETSET');
  assert.equal(zh['draw.kind.cal'], '计算器');
  assert.equal(en['draw.kind.cal'], 'Calculator');
  assert.equal(zh['draw.kind.dash3dosnap'], '3D 对象捕捉（命令行拼写）');
  assert.equal(en['draw.kind.dash3dosnap'], '3D object snap, command-line spelling');
  assert.equal(zh['draw.kind.netload'], '.NET 加载器');
  assert.equal(en['draw.kind.netload'], '.NET loader');
});

test('hint values keep their user-facing limits after the label cleanup', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  assert.equal(
    zh['draw.kind.dimarc.hint'],
    'DIMARC 从选中的圆弧创建弧长标注，或键入 DIMARC <圆心x> <圆心y> <半径> <起始角_度> <终止角_度>。一条事务、一步撤销写入一个标注；需要先选中一条圆弧或给出完整参数。',
  );
  assert.equal(
    en['draw.kind.dimarc.hint'],
    'DIMARC creates an arc-length dimension from one selected arc, or from the typed form DIMARC <cx> <cy> <radius> <start_angle_deg> <end_angle_deg>. One transaction / one undo step writes one dimension; select an arc first or give the full parameters.',
  );
  assert.equal(zh['draw.kind.cal.hint'], '当前版本没有表达式求值器；不写任何数据。');
  assert.equal(en['draw.kind.cal.hint'], 'There is no expression evaluator; nothing is written.');
  assert.equal(zh['draw.kind.newsheetset.hint'], '此功能在当前版本中不可用。');
  assert.equal(en['draw.kind.newsheetset.hint'], 'This feature is not available in this version.');
});
