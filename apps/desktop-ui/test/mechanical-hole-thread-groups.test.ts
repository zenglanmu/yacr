// Hole tray panel standard-thread optgroups (round 269).
//
// The 76 standard thread designations stay exported flat as
// `THREAD_STANDARDS`, but `THREAD_GROUPS` splits the same table rows into
// five selector groups (26 metric, 23 inch, 9 BSPP, 9 BSPT, 9 NPT) rendered
// as `<optgroup>` sections with their own i18n labels. Option values/text,
// selection filling `thread` and `diameter=tapDrill`, and the custom thread
// text field are unchanged.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { readCatalog, readModule } from './helpers.ts';
import {
  BSPT_THREADS,
  holeCommand,
  INCH_THREADS,
  METRIC_THREADS,
  NPT_THREADS,
  PIPE_THREADS,
  THREAD_GROUPS,
  THREAD_STANDARDS,
  threadStandard,
} from '../src/domains/mechanical/hole.ts';

const EXPECTED_GROUPS = [
  ['hole.thread_group.metric', METRIC_THREADS, 26],
  ['hole.thread_group.inch', INCH_THREADS, 23],
  ['hole.thread_group.bspp', PIPE_THREADS, 9],
  ['hole.thread_group.bspt', BSPT_THREADS, 9],
  ['hole.thread_group.npt', NPT_THREADS, 9],
] as const;

const GROUP_COPY = {
  'hole.thread_group.metric': { zh: '公制', en: 'Metric' },
  'hole.thread_group.inch': { zh: '英制', en: 'Inch' },
  'hole.thread_group.bspp': { zh: 'BSPP 管螺纹', en: 'BSPP pipe' },
  'hole.thread_group.bspt': { zh: 'BSPT 管螺纹', en: 'BSPT pipe' },
  'hole.thread_group.npt': { zh: 'NPT 管螺纹', en: 'NPT pipe' },
} as const;

function physicalLines(text: string): number {
  return text.endsWith('\n') ? text.slice(0, -1).split('\n').length : text.split('\n').length;
}

test('THREAD_GROUPS splits the 76 standards into five ordered groups', () => {
  assert.equal(THREAD_GROUPS.length, 5, 'the selector has five optgroups');
  assert.deepEqual(
    THREAD_GROUPS.map(group => group.labelKey),
    EXPECTED_GROUPS.map(([key]) => key),
    'group order is Metric, Inch, BSPP, BSPT, NPT',
  );
  assert.deepEqual(
    THREAD_GROUPS.map(group => group.standards.length),
    [26, 23, 9, 9, 9],
    'group sizes mirror the host thread tables',
  );
  assert.equal(
    THREAD_GROUPS.reduce((sum, group) => sum + group.standards.length, 0),
    76,
    'the five groups cover all 76 standards',
  );
  THREAD_GROUPS.forEach((group, index) => {
    const [key, table, length] = EXPECTED_GROUPS[index];
    assert.equal(group.labelKey, key);
    assert.equal(group.standards.length, length);
    assert.equal(
      group.standards,
      table,
      'each group reuses the exported table array instead of copying rows',
    );
  });
});

test('THREAD_STANDARDS stays the flat 76-row merge of THREAD_GROUPS in order', () => {
  assert.equal(THREAD_STANDARDS.length, 76);
  const flat = THREAD_GROUPS.flatMap(group => group.standards);
  assert.equal(flat.length, 76);
  assert.deepEqual(THREAD_STANDARDS, flat, 'the flat export is the group merge');
  assert.deepEqual(
    THREAD_STANDARDS.map(entry => entry.name),
    [
      ...METRIC_THREADS.map(entry => entry.name),
      ...INCH_THREADS.map(entry => entry.name),
      ...PIPE_THREADS.map(entry => entry.name),
      ...BSPT_THREADS.map(entry => entry.name),
      ...NPT_THREADS.map(entry => entry.name),
    ],
    'metric names stay first, then inch, BSPP, BSPT and NPT pipe names',
  );
  assert.equal(
    new Set(THREAD_STANDARDS.map(entry => entry.name)).size,
    76,
    'every standard name is unique',
  );
  for (const entry of THREAD_STANDARDS) {
    const resolved = threadStandard(entry.name);
    assert.equal(resolved?.name, entry.name, `${entry.name} still resolves to itself`);
    assert.equal(resolved?.tapDrill, entry.tapDrill, `${entry.name} keeps its tap drill`);
    const line = holeCommand(
      0, 0, entry.tapDrill, 10, false, null, null, false, false, entry.name,
    );
    assert.equal(
      line,
      `HOLE 0 0 ${entry.tapDrill} 10 THREAD ${entry.name}`,
      `${entry.name} still fills the canonical thread name at its tap drill`,
    );
  }
});

test('both catalogs carry the five thread-group keys and the 11506-key set', async () => {
  const zh = await readCatalog('zh-CN') as Record<string, string>;
  const en = await readCatalog('en') as Record<string, string>;
  assert.deepEqual(Object.keys(zh).sort(), Object.keys(en).sort());
  assert.equal(Object.keys(zh).length, 11506);
  assert.equal(Object.keys(en).length, 11506);
  for (const [key, copy] of Object.entries(GROUP_COPY)) {
    assert.equal(zh[key], copy.zh, `zh-CN ${key} is the exact group label`);
    assert.equal(en[key], copy.en, `en ${key} is the exact group label`);
  }
  assert.deepEqual(
    THREAD_GROUPS.map(group => group.labelKey).sort(),
    Object.keys(GROUP_COPY).sort(),
    'every group label key has a catalog row',
  );
});

test('hole.ts declares the group label keys and HolePanel renders one optgroup per group', async () => {
  const hole = await readModule('domains/mechanical/hole.ts');
  const panel = await readModule('domains/mechanical/HolePanel.tsx');
  for (const key of Object.keys(GROUP_COPY)) {
    assert.ok(hole.includes(key), `hole.ts names ${key}`);
  }
  assert.match(hole, /export interface ThreadGroup/);
  assert.match(hole, /export const THREAD_GROUPS: readonly ThreadGroup\[\]/);
  assert.match(
    panel,
    /import \{ holeCommand, THREAD_GROUPS, threadStandard \} from '\.\/hole\.ts';/,
    'the panel imports the grouped table instead of the flat one',
  );
  assert.match(panel, /THREAD_GROUPS\.map\(group =>/, 'the selector iterates the five groups');
  assert.doesNotMatch(panel, /THREAD_STANDARDS/, 'the panel no longer renders the flat table');
  assert.doesNotMatch(panel, /THREAD_STANDARDS\.map/);
  assert.match(
    panel,
    /<optgroup key=\{group\.labelKey\} label=\{t\(group\.labelKey\)\}>/,
    'each group is one translated optgroup',
  );
  assert.match(panel, /\{group\.standards\.map\(entry => \(/);
  assert.match(
    panel,
    /<option key=\{entry\.name\} value=\{entry\.name\}>\{entry\.name\}<\/option>/,
    'option value and text stay the canonical standard name',
  );
  assert.match(
    panel,
    /<option value="">\{t\('hole\.standard_thread_custom'\)\}<\/option>/,
    'the custom option stays first and empty-valued',
  );
  assert.match(panel, /value=\{standardThread\}/, 'the select stays bound to its own state');
  assert.match(panel, /setStandardThread\(value\);/);
  assert.match(panel, /if \(value === ''\) \{\s*setThread\(''\);/, 'clearing clears the thread field');
  assert.match(panel, /setThread\(standard\.name\);/, 'choosing a standard fills the thread field');
  assert.match(panel, /setDiameter\(String\(standard\.tapDrill\)\);/, 'choosing a standard fills the tap drill');
  assert.match(panel, /threadStandard\(thread\) !== null/);
  assert.match(panel, /value=\{thread\}/);
  assert.match(panel, /type="text"/, 'the custom thread field stays a free text input');
});

test('the grouped selector stays within the 1000-line gate and the panel keeps translated text', async () => {
  for (const [name, path] of [
    ['hole.ts', 'domains/mechanical/hole.ts'],
    ['HolePanel.tsx', 'domains/mechanical/HolePanel.tsx'],
  ]) {
    const text = await readModule(path);
    assert.ok(physicalLines(text) <= 1000, `${name} is ${physicalLines(text)} lines`);
  }
  const self = await readFile(
    new URL('./mechanical-hole-thread-groups.test.ts', import.meta.url),
    'utf8',
  );
  assert.ok(physicalLines(self) <= 1000, `this test is ${physicalLines(self)} lines`);
  const panel = await readModule('domains/mechanical/HolePanel.tsx');
  assert.equal(
    /[\u3400-\u4dbf\u4e00-\u9fff\u3000-\u303f\uff00-\uffef]/.test(panel),
    false,
    'no hard-coded CJK in the panel',
  );
});
