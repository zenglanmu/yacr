// Round-34 title-block fields panel audit (post project/author/project_number/
// client/issue_date addition).
//
// Pins the behaviour the shared Title Block & Dimensions panel keeps in the
// mechanical Drawing tab and the BIM dock:
// - the eight host titleFields reach the inputs; an unrelated `cad_status`
//   object refresh keeps an unsent draft, a sheet switch or host write
//   re-syncs it, and a sheet switch also clears the previous sheet's
//   error/notice/aria-invalid mark;
// - editing a field that failed clears its own error mark;
// - Apply forwards the raw, unquoted `DRAWTITLE <FIELD> <value>` command
//   (empty stays empty/clear; an older sheet's `title_missing` is the host's
//   refusal, not a UI pre-check);
// - the linear-dimension coordinates refuse empty/non-finite text locally
//   instead of coercing `Number('')` to zero;
// - the error is `role="alert"`, the success notice is `role="status"`;
// - with no active sheet the eight field inputs/Apply buttons, the four
//   coordinate inputs and the dimension button all disable, and Enter has no
//   implicit submit path;
// - no new IPC/status writes/I/O, every referenced catalog key exists in both
//   catalogs (the three added rows with exact copy), and the `drawing-fields*`
//   styles stay scoped to mechanical/BIM with narrow-tray overflow guards.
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
const TITLE_FIELDS = [
  { field: 'title', value: 'Main' },
  { field: 'sheet', value: 'A-101' },
  { field: 'scale', value: 'SCALE 1:50' },
  { field: 'project', value: 'Pump Station 2' },
  { field: 'author', value: 'Jane Q. Public' },
  { field: 'project_number', value: 'PRJ 2026-01' },
  { field: 'client', value: 'Acme  Engineering' },
  { field: 'issue_date', value: ' 2026-12-31 ' },
];

function fieldKeyExpr(source) {
  const match = source.match(/const fieldKey = ([\s\S]*?);\n/);
  assert.ok(match, 'the fieldKey expression stays extractable');
  return match[1];
}

function fieldKey(source, sheet) {
  const compute = new Function('FIELDS', 'sheet', `return (${fieldKeyExpr(source)});`);
  return compute(FIELDS, sheet);
}

function sheetEffect(source) {
  const match = source.match(
    /useEffect\(\(\) => \{\s*(const next: Record<FieldToken, string> = \{[\s\S]*?setValues\(next\);)\s*\}, \[fieldKey\]\);/,
  );
  assert.ok(match, 'the title value effect stays extractable');
  return match[1]
    .replace('const next: Record<FieldToken, string> =', 'const next =')
    .replace('(FIELDS as readonly string[])', '(FIELDS)')
    .replace('field.field as FieldToken', 'field.field');
}

function runSheetEffect(source, sheet) {
  let captured = null;
  const effect = new Function('FIELDS', 'sheet', 'setValues', sheetEffect(source));
  effect(FIELDS, sheet, next => {
    captured = next;
  });
  return captured;
}

function applyDimensionBody(source) {
  const match = source.match(/const applyDimension = \(\) => \{([\s\S]*?)\n  \};/);
  assert.ok(match, 'applyDimension stays extractable');
  return match[1];
}

function runDimension(source, values) {
  const calls = { run: [], errors: [], notices: [], failed: [] };
  const body = applyDimensionBody(source);
  const run = new Function(
    'x1', 'y1', 'x2', 'y2', 't', 'setError', 'setNotice', 'setFailedField', 'run',
    body,
  );
  run(
    values.x1,
    values.y1,
    values.x2,
    values.y2,
    key => key,
    value => calls.errors.push(value),
    value => calls.notices.push(value),
    value => calls.failed.push(value),
    command => calls.run.push(command),
  );
  return calls;
}

function stripComments(css) {
  return css.replace(/\/\*[\s\S]*?\*\//g, '');
}

function splitSelectors(selectorList) {
  const out = [];
  let depth = 0;
  let quote = null;
  let start = 0;
  for (let index = 0; index < selectorList.length; index += 1) {
    const char = selectorList[index];
    if (quote !== null) {
      if (char === '\\') index += 1;
      else if (char === quote) quote = null;
      continue;
    }
    if (char === '"' || char === "'") quote = char;
    else if (char === '(' || char === '[') depth += 1;
    else if (char === ')' || char === ']') depth -= 1;
    else if (char === ',' && depth === 0) {
      out.push(selectorList.slice(start, index).trim());
      start = index + 1;
    }
  }
  out.push(selectorList.slice(start).trim());
  return out.filter(selector => selector !== '');
}

function topLevelRules(css) {
  const text = stripComments(css);
  const out = [];
  let depth = 0;
  let quote = null;
  let start = 0;
  let head = '';
  for (let index = 0; index < text.length; index += 1) {
    const char = text[index];
    if (quote !== null) {
      if (char === '\\') index += 1;
      else if (char === quote) quote = null;
      continue;
    }
    if (char === '"' || char === "'") {
      quote = char;
      continue;
    }
    if (char === '{') {
      if (depth === 0) head = text.slice(start, index).trim();
      depth += 1;
    } else if (char === '}') {
      depth -= 1;
      if (depth === 0) {
        if (head !== '' && !head.startsWith('@')) {
          const body = text.slice(text.indexOf('{', start) + 1, index);
          const declarations = {};
          for (const part of body.split(';')) {
            const colon = part.indexOf(':');
            if (colon < 0) continue;
            declarations[part.slice(0, colon).trim()] = part.slice(colon + 1).trim();
          }
          out.push({ selectors: splitSelectors(head), declarations });
        }
        start = index + 1;
        head = '';
      }
    }
  }
  return out;
}

function declarationsFor(css, selector) {
  return topLevelRules(css)
    .filter(rule => rule.selectors.includes(selector))
    .map(rule => rule.declarations);
}

function ruleFor(css, selector) {
  const rules = declarationsFor(css, selector);
  assert.equal(rules.length, 1, `expected one rule for ${selector}, found ${rules.length}`);
  return rules[0];
}

const px = value => Number.parseFloat(value ?? '0');
const MECHANICAL = ':root[data-domain="mechanical"] ';
const BIM = ':root[data-domain="bim"] ';

test('a status object refresh keeps the draft; sheet id or host value changes re-read titleFields', async () => {
  const source = await readModule(PATH);
  assert.ok(source.includes('}, [fieldKey]);'), 'the value effect depends on the stable fieldKey');
  assert.ok(
    !source.includes('}, [sheet]);'),
    'the value effect no longer depends on the volatile sheet object identity',
  );
  assert.ok(source.includes('const sheetId = sheet?.id ?? null;'), 'the sheet id is its own key');

  const original = { id: 1, name: 'A', titleFields: TITLE_FIELDS };
  const refreshed = { id: 1, name: 'A (renamed)', titleFields: TITLE_FIELDS.map(item => ({ ...item })) };
  assert.equal(
    fieldKey(source, original),
    fieldKey(source, refreshed),
    'same sheet id and same host values produce the same key across status objects',
  );
  assert.notEqual(
    fieldKey(source, original),
    fieldKey(source, { id: 2, name: 'A', titleFields: TITLE_FIELDS }),
    'another sheet with identical values still re-reads',
  );
  const changed = TITLE_FIELDS.map(item =>
    item.field === 'author' ? { field: 'author', value: 'Someone Else' } : item,
  );
  assert.notEqual(
    fieldKey(source, original),
    fieldKey(source, { id: 1, name: 'A', titleFields: changed }),
    'a host write re-reads the values',
  );
  for (const field of ['project_number', 'client', 'issue_date']) {
    const updated = TITLE_FIELDS.map(item =>
      item.field === field ? { field, value: `${item.value} (edited)` } : item,
    );
    assert.notEqual(
      fieldKey(source, original),
      fieldKey(source, { id: 1, name: 'A', titleFields: updated }),
      `a host write to ${field} re-reads the values`,
    );
  }
  assert.equal(fieldKey(source, null), '', 'no active sheet has one empty key');
  assert.equal(
    fieldKey(source, { id: 3 }),
    fieldKey(source, { id: 3, titleFields: [] }),
    'missing titleFields reads the same as an empty list',
  );
  assert.equal(
    fieldKey(source, { id: 5, titleFields: TITLE_FIELDS.slice(0, 5) }),
    fieldKey(source, {
      id: 5,
      titleFields: [
        ...TITLE_FIELDS.slice(0, 5),
        { field: 'project_number', value: '' },
        { field: 'client', value: '' },
        { field: 'issue_date', value: '' },
      ],
    }),
    'missing project_number/client/issue_date rows read as empty strings',
  );
  assert.equal(
    fieldKey(source, { id: 4, titleFields: TITLE_FIELDS }),
    fieldKey(source, {
      id: 4,
      titleFields: [...TITLE_FIELDS, { field: 'owner', value: 'ignored' }],
    }),
    'unknown field tokens do not disturb the key',
  );

  assert.deepEqual(
    runSheetEffect(source, { id: 1, titleFields: TITLE_FIELDS }),
    {
      title: 'Main',
      sheet: 'A-101',
      scale: 'SCALE 1:50',
      project: 'Pump Station 2',
      author: 'Jane Q. Public',
      project_number: 'PRJ 2026-01',
      client: 'Acme  Engineering',
      issue_date: ' 2026-12-31 ',
    },
  );
  assert.deepEqual(
    runSheetEffect(source, { id: 1 }),
    {
      title: '',
      sheet: '',
      scale: '',
      project: '',
      author: '',
      project_number: '',
      client: '',
      issue_date: '',
    },
    'a sheet row set with no titleFields leaves all eight empty',
  );
  assert.deepEqual(
    runSheetEffect(source, { id: 1, titleFields: TITLE_FIELDS.slice(0, 5) }),
    {
      title: 'Main',
      sheet: 'A-101',
      scale: 'SCALE 1:50',
      project: 'Pump Station 2',
      author: 'Jane Q. Public',
      project_number: '',
      client: '',
      issue_date: '',
    },
    'an older sheet row set leaves the added rows editable as empty strings',
  );
});

test('changing sheets clears the previous error, notice and failed-field mark', async () => {
  const source = await readModule(PATH);
  const match = source.match(
    /useEffect\(\(\) => \{\s*(setError\(''\);\s*setNotice\(''\);\s*setFailedField\(null\);)\s*\}, \[sheetId\]\);/,
  );
  assert.ok(match, 'the sheet-switch feedback reset effect stays extractable');
  const calls = [];
  const effect = new Function('setError', 'setNotice', 'setFailedField', match[1]);
  effect(
    value => calls.push(['error', value]),
    value => calls.push(['notice', value]),
    value => calls.push(['failedField', value]),
  );
  assert.deepEqual(calls, [
    ['error', ''],
    ['notice', ''],
    ['failedField', null],
  ]);
});

test('editing a failed field clears its own alert and aria-invalid mark', async () => {
  const source = await readModule(PATH);
  assert.match(
    source,
    /onChange=\{event => \{\s*const value = event\.currentTarget\.value;\s*setValues\(current => \(\{ \.\.\.current, \[field\]: value \}\)\);\s*if \(failedField === field\) \{\s*setFailedField\(null\);\s*setError\(''\);\s*\}\s*\}\}/,
    'the failed field clears its error mark when the user edits it',
  );
  assert.match(source, /aria-invalid=\{failedField === field\}/);
});

test('a field refusal still names the field, shows role=alert and keeps Apply titles', async () => {
  const source = await readModule(PATH);
  assert.match(source, /aria-invalid=\{failedField === field\}/);
  assert.match(source, /role="alert"/);
  assert.match(source, /\{notice !== '' \? <p className="concept-panel__hint" role="status">\{notice\}<\/p> : null\}/);
  assert.ok(source.includes("title={`${t('drawing.fields.apply')} ${label}`}"));
  assert.ok(source.includes("title={t('drawing.fields.add_dimension')}"));
  assert.ok(source.includes("const applyField = (field: FieldToken) => {"));
  assert.ok(source.includes('void run(`DRAWTITLE ${field.toUpperCase()} ${values[field]}`, field);'));
});

test('Apply forwards the raw value for all eight fields, including spaces and an empty clear', async () => {
  const source = await readModule(PATH);
  const template = source.match(/`(DRAWTITLE \$\{field\.toUpperCase\(\)\} \$\{values\[field\]\})`/);
  assert.ok(template, 'applyField builds DRAWTITLE from the field token and raw value');
  const commandFor = new Function('field', 'values', 'return `' + template[1] + '`;');
  assert.equal(commandFor('title', { title: 'Main' }), 'DRAWTITLE TITLE Main');
  assert.equal(commandFor('sheet', { sheet: 'A 101' }), 'DRAWTITLE SHEET A 101');
  assert.equal(commandFor('scale', { scale: ' 1:50 ' }), 'DRAWTITLE SCALE  1:50 ');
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
  );
  assert.equal(
    commandFor('title', { title: '' }),
    'DRAWTITLE TITLE ',
    'empty text is forwarded raw: the host accepts it as a clear, not a UI refusal',
  );
  assert.equal(
    commandFor('client', { client: '' }),
    'DRAWTITLE CLIENT ',
    'an empty added field is forwarded raw as a clear',
  );
  assert.equal(commandFor('project_number', { project_number: '' }), 'DRAWTITLE PROJECT_NUMBER ');
  assert.equal(commandFor('issue_date', { issue_date: '' }), 'DRAWTITLE ISSUE_DATE ');
  assert.ok(source.includes('void run(`DRAWTITLE ${field.toUpperCase()} ${values[field]}`, field);'));
});

test('the Apply buttons and inputs disable together without an active sheet', async () => {
  const source = await readModule(PATH);
  const disabled = source.match(/disabled=\{sheet === null\}/g) ?? [];
  assert.equal(
    disabled.length,
    4,
    'field input, field Apply, coordinate inputs and the dimension button all disable without a sheet',
  );
  assert.ok(
    source.includes("{sheet === null ? <p className=\"concept-panel__hint\">{t('drawing.fields.no_sheet')}</p> : null}"),
    'the no-sheet hint shows only when there is no active sheet',
  );
  assert.match(
    source,
    /<input[\s\S]*?type="text"[\s\S]*?maxLength=\{256\}[\s\S]*?value=\{values\[field\]\}[\s\S]*?title=\{label\}[\s\S]*?aria-label=\{label\}[\s\S]*?aria-invalid=\{failedField === field\}[\s\S]*?disabled=\{sheet === null\}/,
    'each field input carries title, aria-label, aria-invalid and the no-sheet disabled state',
  );
});

test('the dimension coordinates refuse empty or non-finite text before dispatch', async () => {
  const source = await readModule(PATH);
  for (const values of [
    { x1: '', y1: '90', x2: '220', y2: '90' },
    { x1: '70', y1: '   ', x2: '220', y2: '90' },
    { x1: '1e', y1: '90', x2: '220', y2: '90' },
    { x1: 'Infinity', y1: '90', x2: '220', y2: '90' },
  ]) {
    const calls = runDimension(source, values);
    assert.deepEqual(calls.run, [], `no command for ${JSON.stringify(values)}`);
    assert.deepEqual(calls.errors, ['drawing.fields.dimension_invalid']);
    assert.deepEqual(calls.notices, [''], 'a local refusal clears a previous success notice');
    assert.deepEqual(calls.failed, [null], 'a local refusal clears any previous field mark');
  }

  const valid = runDimension(source, { x1: '70', y1: ' 90 ', x2: '220', y2: '90' });
  assert.deepEqual(valid.run, ['DRAWDIM 70 90 220 90']);
  assert.deepEqual(valid.errors, []);
  const decimals = runDimension(source, { x1: '0.5', y1: '-1.5', x2: '2', y2: '3' });
  assert.deepEqual(decimals.run, ['DRAWDIM 0.5 -1.5 2 3']);
});

test('the panel has no implicit Enter submit path', async () => {
  const source = await readModule(PATH);
  assert.doesNotMatch(source, /<form\b/);
  assert.doesNotMatch(source, /onKeyDown|onKeyUp|onKeyPress|onSubmit/);
  assert.doesNotMatch(source, /['"]Enter['"]/);
  assert.ok(source.includes('type="button"'), 'every button is an explicit type=button');
});

test('the panel keeps one cad_command IPC, no status write, no I/O and its catalog keys exist in both catalogs', async () => {
  const source = await readModule(PATH);
  assert.equal((source.match(/invoke\(/g) ?? []).length, 1, 'one invoke call site');
  assert.deepEqual(
    [...new Set([...source.matchAll(/invoke\('([^']+)'/g)].map(match => match[1]))],
    ['cad_command'],
  );
  assert.doesNotMatch(source, /@tauri-apps/);
  assert.doesNotMatch(source, /console\.|window\.|document\.|XMLHttpRequest|WebSocket|setTimeout|setInterval/);
  assert.doesNotMatch(source, /shell\.status\s*=/);
  assert.doesNotMatch(source, /setStatus\s*\(/);
  assert.doesNotMatch(source, /localStorage|sessionStorage/);
  assert.doesNotMatch(source, /readFile|writeFile|node:fs|\bfetch\s*\(/);
  assert.doesNotMatch(source, /[\u4e00-\u9fff]/, 'no hardcoded CJK copy');
  assert.doesNotMatch(source, /autocad|revit|yacr/i, 'no product names');

  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  assert.deepEqual(
    Object.keys(zh).sort(),
    Object.keys(en).sort(),
    'both catalogs still carry the same key set',
  );
  const referenced = [...source.matchAll(/'(drawing\.fields\.[a-z_]+)'/g)].map(match => match[1]);
  assert.ok(referenced.length > 0, 'the panel references the shared title-field catalog keys');
  const addedKeys = new Set([
    'drawing.fields.project_number',
    'drawing.fields.client',
    'drawing.fields.issue_date',
  ]);
  for (const key of addedKeys) {
    assert.ok(referenced.includes(key), `the panel references ${key}`);
  }
  for (const key of referenced) {
    assert.ok(key in zh, `zh-CN carries ${key}`);
    assert.ok(key in en, `en carries ${key}`);
  }
  for (const [key, zhCopy, enCopy] of [
    ['drawing.fields.project_number', '项目编号', 'Project Number'],
    ['drawing.fields.client', '客户名称', 'Client Name'],
    ['drawing.fields.issue_date', '发布日期', 'Issue Date'],
  ]) {
    assert.equal(zh[key], zhCopy, `zh-CN ${key} has exact copy`);
    assert.equal(en[key], enCopy, `en ${key} has exact copy`);
  }
});

test('drawing-fields styles stay scoped to mechanical and BIM with narrow-tray guards', async () => {
  const css = await readModule('style.css');
  const conceptOverride = '.concept-tray--default .drawing-fields__field';
  const selectors = topLevelRules(css)
    .flatMap(rule => rule.selectors)
    .filter(selector => selector.includes('.drawing-fields'));
  assert.ok(selectors.length >= 16, `expected the shared drawing-fields rules, found ${selectors.length}`);
  for (const selector of selectors) {
    if (selector === conceptOverride) continue;
    assert.ok(
      selector.startsWith(MECHANICAL) || selector.startsWith(BIM),
      `drawing-fields selector escaped the mechanical/BIM scope: ${selector}`,
    );
  }

  for (const [domain, scope] of [['mechanical', MECHANICAL], ['bim', BIM]]) {
    assert.equal(ruleFor(css, `${scope}.drawing-fields`)['min-width'], '0', `root can shrink in ${domain}`);
    const field = ruleFor(css, `${scope}.drawing-fields__field`);
    assert.equal(field['min-width'], '0', `field can shrink in ${domain}`);
    assert.equal(
      ruleFor(css, `${scope}.drawing-fields__row`)['min-width'],
      '0',
      `row can shrink in ${domain}`,
    );
    const rowButton = ruleFor(css, `${scope}.drawing-fields__row .assembly-mates__apply-button`);
    assert.equal(rowButton['flex'], '0 0 auto', `Apply keeps its width in ${domain}`);
    assert.equal(rowButton['white-space'], 'nowrap', `Apply text stays on one line in ${domain}`);
    assert.ok(px(rowButton['min-height']) >= 22, `Apply touch height >= 22px in ${domain}`);
    const input = ruleFor(css, `${scope}.drawing-fields__row input`);
    assert.equal(input['flex'], '1', `field input fills the row in ${domain}`);
    assert.equal(input['min-width'], '0', `long field values cannot push the row in ${domain}`);
    assert.ok(px(input.height) >= 22, `field input touch height >= 22px in ${domain}`);
    const hint = ruleFor(css, `${scope}.drawing-fields .concept-panel__hint`);
    assert.equal(hint['min-width'], '0', `hint can shrink in ${domain}`);
    assert.equal(hint['overflow-wrap'], 'anywhere', `long notices wrap instead of overflowing in ${domain}`);
    assert.equal(ruleFor(css, `${scope}.drawing-fields__coord`)['min-width'], '0', `coord can shrink in ${domain}`);
    const coordInput = ruleFor(css, `${scope}.drawing-fields__coord input`);
    assert.equal(coordInput['min-width'], '0', `coord input cannot overflow the grid in ${domain}`);
    assert.ok(px(coordInput.height) >= 22, `coord input touch height >= 22px in ${domain}`);
  }
});
