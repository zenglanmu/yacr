// The remaining field-family refusals keep their static-import boundary in
// user language, and the FIELD command describes the real supported subset.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog } from './helpers.ts';

const KEYS = [
  'draw.kind.updatefield.hint',
  'draw.kind.countfield.hint',
] as const;

test('field hints keep the static-import boundary without development wording', async () => {
  const en = await readCatalog('en');
  const zh = await readCatalog('zh-CN');
  for (const key of KEYS) {
    assert.match(en[key], /static text/i, key);
    assert.match(en[key], /not supported|no object-count|no .*model/i, key);
    assert.doesNotMatch(en[key], /named refusal|not implemented|not modeled|not modelled|\.unsupported:/i, key);
    assert.match(zh[key], /静态导入/, key);
    assert.match(zh[key], /暂不支持|无对象计数|没有.*模型/, key);
    assert.doesNotMatch(zh[key], /具名拒绝|未实现|未建模|\.unsupported:/, key);
    assert.doesNotMatch(en[key], /AutoCAD|2024/, key);
    assert.doesNotMatch(zh[key], /AutoCAD|2024/, key);
  }
});

test('the FIELD command advertises the real supported creation subset', async () => {
  const en = await readCatalog('en');
  const zh = await readCatalog('zh-CN');
  assert.equal(en['draw.kind.field'], 'Field');
  assert.equal(zh['draw.kind.field'], '字段');
  const enHint = en['draw.kind.field.hint'];
  const zhHint = zh['draw.kind.field.hint'];
  for (const hint of [enHint, zhHint]) {
    assert.ok(hint.includes('FIELD <DATE|DOCUMENT> <name>'), hint);
    assert.doesNotMatch(hint, /not implemented|not modeled|具名拒绝|未实现|未建模/i);
    assert.doesNotMatch(hint, /AutoCAD|2024/);
  }
  for (const word of ['Date', 'Title', 'Author', 'Subject', 'Keywords', 'Comments']) {
    assert.ok(enHint.includes(word), word);
  }
  for (const word of ['日期', '标题', '作者', '主题', '关键字', '备注']) {
    assert.ok(zhHint.includes(word), word);
  }
  assert.ok(zhHint.includes('字段对话框'));
});
