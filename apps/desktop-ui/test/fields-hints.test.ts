// Field command hints state both the stable refusal code and the real
// static-import boundary (no field model, evaluation or update).
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog } from './helpers.ts';

const CODES: [string, string][] = [
  ['draw.kind.field.hint', 'field.unsupported:'],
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
