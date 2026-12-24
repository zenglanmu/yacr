// Batch 10: every remaining `draw.kind.*.hint` is user-facing copy. The
// catalogs must state real command limits without internal vocabulary
// (named refusals, host/build/model wording, pending placeholders, ADRs or
// stable-code prefixes). Labels, key sets and placeholder sets stay unchanged.
import test from 'node:test';
import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { readCatalog } from './helpers.ts';

const HINT_COUNT = 749;
const LABEL_COUNT = 874;
const LABEL_DIGEST = {
  'zh-CN': 'c0104f0fb5282b5c77da1d4d38f06d4f05231850e95fb0a28398a22004009a69',
  en: 'cc7bfdc2a75b4136b11c3ab703d8f7af97a092e03cb97806e8f77b6cf61976e3',
};

const DEV_COPY =
  /尚未实现|未实现|未建模|未接线|宿主|本构建|本宿主|本版本|具名拒绝|按名拒绝|按名称拒绝|待定|稳定原因|覆盖清单|\bpending\b|\bADR\b|no-op|不建模|已建模|\.unsupported:|unsupported-runtime:|not_retained/i;
const DEV_COPY_EN =
  /not implemented|not modeled|not modelled|not wired|named refusal|refused by name|\bhost\b|this build|this host|pending|\bADR\b|stable reason|coverage list|no-op|unmodelled|\.unsupported:|unsupported-runtime:|not_retained/i;

const PLACEHOLDER = /(?<!\\)\{([A-Za-z_][A-Za-z0-9_]*)\}/g;
const placeholders = (value: string) =>
  [...value.matchAll(PLACEHOLDER)].map(match => match[1]).sort();

const hintKeys = (catalog: Record<string, string>) =>
  Object.keys(catalog)
    .filter(key => key.startsWith('draw.kind.') && key.endsWith('.hint'))
    .sort();

const labelDigest = (catalog: Record<string, string>) => {
  const labels = Object.entries(catalog)
    .filter(([key]) => key.startsWith('draw.kind.') && !key.endsWith('.hint'))
    .sort(([a], [b]) => (a < b ? -1 : a > b ? 1 : 0));
  return createHash('sha256').update(JSON.stringify(labels)).digest('hex');
};

test('every draw.kind hint uses user-facing copy in both catalogs', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  const keys = hintKeys(zh);
  assert.equal(keys.length, HINT_COUNT);
  assert.deepEqual(keys, hintKeys(en));
  for (const key of keys) {
    assert.equal(typeof zh[key], 'string', `zh-CN ${key} must exist`);
    assert.equal(typeof en[key], 'string', `en ${key} must exist`);
    assert.ok(zh[key].trim().length > 0, `zh-CN ${key} must not be empty`);
    assert.ok(en[key].trim().length > 0, `en ${key} must not be empty`);
    assert.doesNotMatch(zh[key], DEV_COPY, `zh-CN ${key} uses development wording`);
    assert.doesNotMatch(en[key], DEV_COPY_EN, `en ${key} uses development wording`);
  }
});

test('draw.kind labels, keys and placeholder sets stay unchanged', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  assert.deepEqual(Object.keys(zh).sort(), Object.keys(en).sort());
  assert.equal(
    Object.keys(zh).filter(key => key.startsWith('draw.kind.') && !key.endsWith('.hint')).length,
    LABEL_COUNT,
  );
  assert.equal(labelDigest(zh), LABEL_DIGEST['zh-CN']);
  assert.equal(labelDigest(en), LABEL_DIGEST.en);

  const expectedCommand = new Set([
    'draw.kind.chamfer_polyline.hint',
    'draw.kind.fillet_polyline.hint',
    'draw.kind.gradient.hint',
    'draw.kind.hatchedit.hint',
    'draw.kind.join.hint',
    'draw.kind.matchprop.hint',
    'draw.kind.pedit.hint',
  ]);
  for (const key of hintKeys(zh)) {
    const a = placeholders(zh[key]);
    const b = placeholders(en[key]);
    assert.deepEqual(a, b, `placeholders differ for ${key}`);
    assert.deepEqual(a, expectedCommand.has(key) ? ['command'] : [], `placeholders changed for ${key}`);
  }
});

test('sampled hints keep their real command semantics and limits', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');

  // Labels are untouched by the hint cleanup.
  assert.equal(zh['draw.kind.line'], '直线');
  assert.equal(en['draw.kind.line'], 'Line');
  assert.equal(zh['draw.kind.hatch'], '填充');
  assert.equal(en['draw.kind.hatch'], 'Hatch');
  assert.equal(zh['draw.kind.dimlinear'], '线性标注');
  assert.equal(en['draw.kind.dimlinear'], 'Linear dimension');
  assert.equal(zh['draw.kind.mtext'], '多行文字');
  assert.equal(en['draw.kind.mtext'], 'Multiline Text');

  // Boundary and clipping still name the real option boundary and refusal.
  assert.match(en['draw.kind.boundary.hint'], /-BOUNDARY/);
  assert.match(en['draw.kind.boundary.hint'], /not supported/i);
  assert.match(zh['draw.kind.boundary.hint'], /-BOUNDARY/);
  assert.match(zh['draw.kind.boundary.hint'], /暂不支持/);
  assert.match(en['draw.kind.clip.hint'], /CLIP RECT/);
  assert.match(en['draw.kind.clip.hint'], /CLIP POLY/);
  assert.match(en['draw.kind.clip.hint'], /convex/i);
  assert.match(en['draw.kind.clip.hint'], /refused/i);
  assert.match(en['draw.kind.clip.hint'], /PDF\/DGN\/DWF underlay clipping is not supported/i);
  assert.match(zh['draw.kind.clip.hint'], /CLIP RECT/);
  assert.match(zh['draw.kind.clip.hint'], /凸/);
  assert.match(zh['draw.kind.clip.hint'], /暂不支持 PDF\/DGN\/DWF 底图裁剪/);

  // Hatch and annotation copy still describe the real work and its limits.
  assert.match(en['draw.kind.hatchedit.hint'], /\{command\}/);
  assert.match(en['draw.kind.hatchedit.hint'], /Hatch Edit dialog/);
  assert.match(zh['draw.kind.hatchedit.hint'], /\{command\}/);
  assert.match(zh['draw.kind.hatchedit.hint'], /编辑填充对话框/);
  assert.match(en['draw.kind.hatchgenerateboundary.hint'], /HATCHGENERATEBOUNDARY/);
  assert.match(en['draw.kind.hatchgenerateboundary.hint'], /hatch loop/i);
  assert.match(zh['draw.kind.hatchgenerateboundary.hint'], /HATCHGENERATEBOUNDARY/);
  assert.match(zh['draw.kind.hatchgenerateboundary.hint'], /填充环/);
  assert.match(en['draw.kind.dimreassoc.hint'], /read-only report/i);
  assert.match(en['draw.kind.dimreassoc.hint'], /non-associative/i);
  assert.match(en['draw.kind.dimreassoc.hint'], /never changes/i);
  assert.match(zh['draw.kind.dimreassoc.hint'], /只读报告/);
  assert.match(zh['draw.kind.dimreassoc.hint'], /非关联/);

  // Point-style bits and publish forms keep their real supported subsets.
  assert.match(en['draw.kind.ptype.hint'], /0\.\.4/);
  assert.match(en['draw.kind.ptype.hint'], /32\/64/);
  assert.match(en['draw.kind.ptype.hint'], /not supported/i);
  assert.match(zh['draw.kind.ptype.hint'], /0\.\.4/);
  assert.match(zh['draw.kind.ptype.hint'], /32\/64/);
  assert.match(zh['draw.kind.ptype.hint'], /暂不支持/);
  assert.match(en['draw.kind.publish.hint'], /PUBLISH PDF <path\.pdf>/);
  assert.match(en['draw.kind.publish.hint'], /PUBLISH DSD <path\.dsd> PDF <path\.pdf>/);
  assert.match(en['draw.kind.publish.hint'], /remain unsupported/i);
  assert.match(zh['draw.kind.publish.hint'], /PUBLISH PDF <path\.pdf>/);
  assert.match(zh['draw.kind.publish.hint'], /PUBLISH DSD <path\.dsd> PDF <path\.pdf>/);
  assert.match(zh['draw.kind.publish.hint'], /仍不受支持/);
});
