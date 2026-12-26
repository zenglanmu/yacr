// Stale "not supported yet" copy (round 133).
//
// Drawing, configurations, drawing smart dimensions, model items, BOM, weld
// symbols and extra mate kinds all have real commands now. Two keys that the UI
// still names (`mechanical.pending.drawing` in `ribbon.ts`, and
// `assembly.mates.pending` in `MateList.tsx`) keep their names but state the
// current capability instead of denying it. The eight unreferenced stale
// `*.pending.*` keys are removed from both catalogs.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readdir, readFile } from 'node:fs/promises';
import { readAppSource, readCatalog, readModule } from './helpers.ts';

const TOTAL_KEYS = 10998;

const UPDATED = {
  'mechanical.pending.drawing': {
    zh: '工程图操作需要一张活动图纸：先用 MAKEDRAWING 创建图纸。',
    en: 'Drawing commands need an active sheet: create one with MAKEDRAWING first.',
  },
  'assembly.mates.pending': {
    zh: '相切配合支持平面与圆柱面、圆锥面或球面，以及两个圆柱面、圆柱面与球面、圆锥面与球面、两个球面；同轴心配合支持两条轴线、轴线与球心或两个球心对齐。',
    en: 'Tangent mates work between a plane and a cylindrical, conical or spherical face, and between two cylinders, a cylinder and a sphere, a cone and a sphere, or two spheres. Concentric mates align two axes, an axis and a sphere centre, or two sphere centres.',
  },
} as const;

// Split so this suite's scan for the full key text is not satisfied by itself.
const DELETED = [
  ['mechanical.pending', 'configurations'].join('.'),
  ['drawing.pending', 'projected_view'].join('.'),
  ['drawing.pending', 'smart_dimension'].join('.'),
  ['drawing.pending', 'model_items'].join('.'),
  ['drawing.pending', 'bom'].join('.'),
  ['drawing.pending', 'weld_symbol'].join('.'),
  ['drawing.pending', 'properties'].join('.'),
  ['assembly.pending', 'more_mates'].join('.'),
];

const DEV_COPY =
  /尚未实现|未实现|未建模|未接线|宿主|本构建|本宿主|本版本|待定|占位|\bpending\b|not implemented|not modeled|not modelled|not wired|\bhost\b|\bADR\b|this build|this host|placeholder/i;

test('both catalogs keep the same 10998-key set after the stale keys are removed', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  assert.deepEqual(Object.keys(zh).sort(), Object.keys(en).sort());
  assert.equal(Object.keys(zh).length, TOTAL_KEYS);
  assert.equal(Object.keys(en).length, TOTAL_KEYS);
});

test('the two still-referenced pending keys state the real current capability', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  for (const [key, copy] of Object.entries(UPDATED)) {
    assert.equal(zh[key], copy.zh, `zh-CN ${key} is the updated copy`);
    assert.equal(en[key], copy.en, `en ${key} is the updated copy`);
    assert.doesNotMatch(zh[key], DEV_COPY, `zh-CN ${key} uses development wording`);
    assert.doesNotMatch(en[key], DEV_COPY, `en ${key} uses development wording`);
  }
  assert.match(zh['mechanical.pending.drawing'], /活动图纸/);
  assert.match(en['mechanical.pending.drawing'], /active sheet/i);
  assert.match(zh['assembly.mates.pending'], /同轴心配合支持/);
  assert.match(en['assembly.mates.pending'], /Concentric mates align/i);
});

test('both kept keys are still named by the UI modules that own them', async () => {
  const ribbon = await readModule('domains/mechanical/ribbon.ts');
  const mateList = await readModule('domains/assembly/MateList.tsx');
  assert.ok(ribbon.includes('mechanical.pending.drawing'));
  assert.ok(mateList.includes('assembly.mates.pending'));
});

test('the eight stale pending keys are gone from both catalogs', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  for (const key of DELETED) {
    assert.equal(zh[key], undefined, `zh-CN must not declare ${key}`);
    assert.equal(en[key], undefined, `en must not declare ${key}`);
  }
});

test('the eight stale pending keys have no remaining source or test references', async () => {
  const src = await readAppSource();
  const testDir = new URL('./', import.meta.url);
  const testFiles = (await readdir(testDir, { recursive: true })).filter(name =>
    /\.(ts|tsx)$/.test(name),
  );
  const testText = (
    await Promise.all(testFiles.map(name => readFile(new URL(name, testDir), 'utf8')))
  ).join('\n');
  for (const key of DELETED) {
    assert.equal(src.includes(key), false, `no source reference to ${key}`);
    assert.equal(testText.includes(key), false, `no test reference to ${key}`);
  }
});
