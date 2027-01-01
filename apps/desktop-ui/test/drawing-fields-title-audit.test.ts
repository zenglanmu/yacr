// Round-34 title-block audit: the shared Title Block & Dimensions panel edits
// the eight title-block fields the host reports, including the five rows the
// backend added (`project`, `author`, `project_number`, `client` and
// `issue_date`; wire tokens `project` / `author` / `project_number` /
// `client` / `issue_date`). The panel reads
// `cad_status.layouts[].titleFields` and writes through the existing
// `cad_command` lane. This suite pins the field order, the label-key mapping,
// the status mapping, the exact command text, the accessible names and the
// source hygiene (no new IPC, no status writes, no I/O).
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';

const PATH = 'domains/drawing/DrawingFields.tsx';
const FIELDS = [
  'title',
  'sheet',
  'scale',
  'project',
  'author',
  'project_number',
  'client',
  'issue_date',
];
const LABEL_KEYS = [
  'drawing.fields.title',
  'drawing.fields.sheet',
  'drawing.fields.scale',
  'drawing.fields.project',
  'drawing.fields.author',
  'drawing.fields.project_number',
  'drawing.fields.client',
  'drawing.fields.issue_date',
];

function fieldTokens(source: string): string[] {
  const match = source.match(/const FIELDS = \[([^\]]*)\] as const;/);
  assert.ok(match, 'FIELDS stays a literal const tuple');
  return [...match[1].matchAll(/'([^']+)'/g)].map(item => item[1]);
}

function emptyMap(literal: string): Record<string, string> {
  return Object.fromEntries(
    [...literal.matchAll(/([a-z_]+):\s*'([^']*)'/g)].map(item => [item[1], item[2]]),
  );
}

function labelKeys(source: string): Record<string, string> {
  const match = source.match(/const LABEL_KEYS: Record<FieldToken, string> = \{([\s\S]*?)\n\};/);
  assert.ok(match, 'LABEL_KEYS stays a literal record');
  return Object.fromEntries(
    [...match[1].matchAll(/([a-z_]+):\s*'([^']+)'/g)].map(item => [item[1], item[2]]),
  );
}

function sheetEffect(source: string): string {
  const match = source.match(
    /useEffect\(\(\) => \{\s*(const next: Record<FieldToken, string> = \{[\s\S]*?setValues\(next\);)\s*\}, \[fieldKey\]\);/,
  );
  assert.ok(match, 'the sheet effect stays extractable');
  return match[1]
    .replace('const next: Record<FieldToken, string> =', 'const next =')
    .replace('(FIELDS as readonly string[])', '(FIELDS)')
    .replace('field.field as FieldToken', 'field.field');
}

function runEffect(body: string, fields: string[], sheet: unknown): Record<string, string> | null {
  let captured: Record<string, string> | null = null;
  const effect = new Function('FIELDS', 'sheet', 'setValues', body);
  effect(fields, sheet, (next: Record<string, string>) => {
    captured = next;
  });
  return captured;
}

test('the title-block panel lists the eight fields in title-sheet-scale-project-author-project_number-client-issue_date order', async () => {
  const source = await readModule(PATH);
  assert.deepEqual(fieldTokens(source), FIELDS);
  assert.equal(FIELDS.length, 8, 'eight host title fields');
});

test('every field resolves its own catalog key, including the five added rows', async () => {
  const source = await readModule(PATH);
  assert.deepEqual(
    labelKeys(source),
    Object.fromEntries(FIELDS.map(field => [field, `drawing.fields.${field}`])),
    'LABEL_KEYS maps all eight tokens to their catalog keys',
  );
  for (const key of LABEL_KEYS) {
    assert.ok(source.includes(`'${key}'`), `missing title-field label key ${key}`);
  }
  assert.ok(source.includes('t(LABEL_KEYS[field])'), 'the per-field label key is translated');
  assert.ok(source.includes("t('drawing.fields.apply')"), 'Apply reuses the existing key');
});

test('both catalogs carry the five added title-field keys with exact copy and the 11549-key set', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  assert.deepEqual(
    Object.keys(zh).sort(),
    Object.keys(en).sort(),
    'zh-CN and en carry the same catalog key set',
  );
  assert.equal(Object.keys(zh).length, 11549, 'zh-CN key count');
  assert.equal(Object.keys(en).length, 11549, 'en key count');
  assert.equal(zh['drawing.fields.project'], '项目名称');
  assert.equal(en['drawing.fields.project'], 'Project Name');
  assert.equal(zh['drawing.fields.author'], '作者');
  assert.equal(en['drawing.fields.author'], 'Author');
  assert.equal(zh['drawing.fields.project_number'], '项目编号');
  assert.equal(en['drawing.fields.project_number'], 'Project Number');
  assert.equal(zh['drawing.fields.client'], '客户名称');
  assert.equal(en['drawing.fields.client'], 'Client Name');
  assert.equal(zh['drawing.fields.issue_date'], '发布日期');
  assert.equal(en['drawing.fields.issue_date'], 'Issue Date');
});

test('the status mapping reads all eight fields from titleFields and defaults missing fields to empty', async () => {
  const source = await readModule(PATH);
  const fields = fieldTokens(source);
  const empty = Object.fromEntries(FIELDS.map(field => [field, '']));

  const initial = source.match(/useState<Record<FieldToken, string>>\(\{([^}]*)\}\)/);
  assert.ok(initial, 'the value state keeps a literal initial record');
  assert.deepEqual(emptyMap(initial[1]), empty, 'all eight values start empty');

  const next = source.match(/const next: Record<FieldToken, string> = \{([^}]*)\};/);
  assert.ok(next, 'the sheet effect resets to a literal record');
  assert.deepEqual(emptyMap(next[1]), empty, 'each re-read starts from eight empty values');

  const body = sheetEffect(source);
  const mapped = runEffect(body, fields, {
    titleFields: [
      { field: 'title', value: 'Main' },
      { field: 'sheet', value: 'A-101' },
      { field: 'scale', value: 'SCALE 1:50' },
      { field: 'project', value: 'Pump Station 2' },
      { field: 'author', value: 'Jane Q. Public' },
      { field: 'project_number', value: 'PRJ 2026-01' },
      { field: 'client', value: 'Acme  Engineering' },
      { field: 'issue_date', value: ' 2026-12-31 ' },
    ],
  });
  assert.deepEqual(mapped, {
    title: 'Main',
    sheet: 'A-101',
    scale: 'SCALE 1:50',
    project: 'Pump Station 2',
    author: 'Jane Q. Public',
    project_number: 'PRJ 2026-01',
    client: 'Acme  Engineering',
    issue_date: ' 2026-12-31 ',
  });

  const legacy = runEffect(body, fields, {
    titleFields: [
      { field: 'title', value: 'Legacy' },
      { field: 'sheet', value: 'A-101' },
      { field: 'scale', value: 'SCALE 1:1' },
    ],
  });
  assert.deepEqual(legacy, {
    title: 'Legacy',
    sheet: 'A-101',
    scale: 'SCALE 1:1',
    project: '',
    author: '',
    project_number: '',
    client: '',
    issue_date: '',
  }, 'an older titleFields row set leaves the added rows empty, not invented');

  assert.deepEqual(runEffect(body, fields, {}), empty);
  assert.deepEqual(runEffect(body, fields, null), empty);
});

test('Apply sends each token with the raw value, spaces preserved and unquoted', async () => {
  const source = await readModule(PATH);
  const template = source.match(/`(DRAWTITLE \$\{field\.toUpperCase\(\)\} \$\{values\[field\]\})`/);
  assert.ok(template, 'applyField builds DRAWTITLE from the field token and raw value');
  const commandFor = new Function('field', 'values', 'return `' + template[1] + '`;');
  assert.equal(commandFor('title', { title: 'Main' }), 'DRAWTITLE TITLE Main');
  assert.equal(commandFor('project', { project: 'Pump Station 2' }), 'DRAWTITLE PROJECT Pump Station 2');
  assert.equal(commandFor('author', { author: 'Jane Q. Public' }), 'DRAWTITLE AUTHOR Jane Q. Public');
  assert.equal(
    commandFor('project_number', { project_number: 'PRJ 2026-01' }),
    'DRAWTITLE PROJECT_NUMBER PRJ 2026-01',
  );
  assert.equal(
    commandFor('client', { client: 'Acme  Engineering' }),
    'DRAWTITLE CLIENT Acme  Engineering',
  );
  assert.equal(
    commandFor('issue_date', { issue_date: ' 2026-12-31 ' }),
    'DRAWTITLE ISSUE_DATE  2026-12-31 ',
    'the raw value keeps its edge spaces without quoting',
  );
  assert.equal(
    commandFor('client', { client: '' }),
    'DRAWTITLE CLIENT ',
    'an empty value stays an unquoted clear',
  );
  assert.equal(
    commandFor('author', { author: '  Jane  Q.  Public  ' }),
    'DRAWTITLE AUTHOR   Jane  Q.  Public  ',
    'the raw value keeps its internal and edge spaces without quoting',
  );
  assert.ok(source.includes('void run(`DRAWTITLE ${field.toUpperCase()} ${values[field]}`, field);'));
  assert.ok(source.includes('DRAWDIM '), 'the dimension command stays on the same lane');
  assert.ok(source.includes('layoutTabsOf(shell.status)'), 'the panel reads the host layouts');
  assert.ok(source.includes('activeSpaceOf(shell.status)'), 'the panel reads the active space');
});

test('the field inputs and Apply buttons expose accessible names, titles and an alert', async () => {
  const source = await readModule(PATH);
  assert.match(source, /<input[\s\S]*?title=\{label\}[\s\S]*?aria-label=\{label\}/);
  assert.match(source, /aria-invalid=\{failedField === field\}/);
  assert.match(source, /role="alert"/);
  assert.ok(source.includes('onClick={() => applyField(field)}'), 'one Apply per field');

  const buttons = source.match(/<button\b[\s\S]*?>/g) ?? [];
  assert.equal(buttons.length, 2, 'one mapped field button and one dimension button');
  for (const button of buttons) {
    assert.ok(button.includes('type="button"'), 'every button is type=button');
    assert.ok(button.includes('title='), 'every button carries a title');
  }
  assert.ok(
    source.includes("title={`${t('drawing.fields.apply')} ${label}`}"),
    'each Apply title names the field it writes',
  );
  assert.equal(FIELDS.length, 8, 'eight fields share the mapped Apply button');
});

test('the panel adds no IPC channel, no status write, no storage, no I/O and no hardcoded copy', async () => {
  const source = await readModule(PATH);
  const channels = [...source.matchAll(/invoke\('([^']+)'/g)].map(item => item[1]);
  assert.equal((source.match(/invoke\(/g) ?? []).length, 1, 'one invoke call site');
  assert.deepEqual([...new Set(channels)], ['cad_command']);
  assert.doesNotMatch(source, /@tauri-apps/);
  assert.doesNotMatch(source, /\bsetStatus\s*\(/);
  assert.doesNotMatch(source, /shell\.status\s*=/);
  assert.doesNotMatch(source, /localStorage|sessionStorage/);
  assert.doesNotMatch(source, /readFile|writeFile|node:fs|\bfetch\s*\(/);
  assert.doesNotMatch(source, /[\u4e00-\u9fff]/, 'no hardcoded CJK copy');
  assert.doesNotMatch(source, /autocad|revit|yacr/i, 'no product names');
});
