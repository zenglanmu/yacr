// The remaining field-family refusals keep their stable code boundary, and the
// FIELD command describes the real supported creation subset.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog } from './helpers.ts';

const CODES: [string, string][] = [
  ['draw.kind.updatefield.hint', 'updatefield.unsupported:'],
  ['draw.kind.countfield.hint', 'countfield.unsupported:'],
];

test('field hints keep the stable refusal code and the static-import boundary', async () => {
  const en = await readCatalog('en');
  const zh = await readCatalog('zh-CN');
  for (const [key, code] of CODES) {
    assert.match(en[key], /Named refusal/i, key);
    assert.ok(en[key].includes(code), `${key} must keep ${code}: ${en[key]}`);
    assert.match(en[key], /static text/i, key);
    assert.match(en[key], /not modeled|not implemented|no field model|no object-count/i, key);
    assert.match(zh[key], /具名拒绝/, key);
    assert.ok(zh[key].includes(code), `${key} must keep ${code}: ${zh[key]}`);
    assert.match(zh[key], /静态导入/, key);
    assert.match(zh[key], /未建模|未实现|无对象计数/, key);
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
