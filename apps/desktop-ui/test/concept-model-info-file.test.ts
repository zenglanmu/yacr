// The Model Info File page: the five DWGPROPS summary fields and stored custom
// string properties edited through a real draft/command plan, quoting that
// matches the host grammar, disabled empty states and the shared submit funnel.
// Pure Node checks: helpers are imported directly, the component and stylesheet
// are asserted as source text (no DOM, no build).
import test from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { readCatalog, readModule } from './helpers.ts';
import {
  MODEL_INFO_FILE_FIELDS,
  modelInfoCustomCommand,
  modelInfoFileApplyDisabled,
  modelInfoFileCommand,
  modelInfoFileDraft,
  modelInfoFileEditable,
  modelInfoFilePlan,
  modelInfoFileSnapshot,
} from '../src/domains/concept/model-info-file.ts';
import {
  isDwgPropsArgument,
  splitQuotedTokens,
} from '../src/commands/argument-drawing-properties-grammar.ts';

const FIXTURE = new URL('./fixtures/concept-model-info-file.json', import.meta.url);
const BANNED = /SketchUp|Trimble|2026|2027|未建模|尚未实现|not implemented|\bpending\b|\bADR\b|\bcontract\b|\bstub\b/i;

async function fixture() {
  return JSON.parse(await readFile(FIXTURE, 'utf8'));
}

const FULL = {
  documentLabel: 'pump.ymodel',
  documentProperties: {
    title: 'Pump station',
    author: 'A. Drafter',
    subject: 'Stage 2',
    keywords: 'pump, station',
    comments: 'Check valves',
    custom: [
      { name: 'Project Name', value: 'North' },
      { name: 'Owner', value: 'ACME' },
    ],
  },
};

function tailOf(line: string): string {
  assert.match(line, /^DWGPROPS /);
  return line.slice('DWGPROPS '.length);
}

test('the File fields follow the DWGPROPS summary names and catalog labels', () => {
  assert.deepEqual(MODEL_INFO_FILE_FIELDS.map(field => field.id), [
    'title', 'author', 'subject', 'keywords', 'comments',
  ]);
  assert.deepEqual(MODEL_INFO_FILE_FIELDS.map(field => field.labelKey), [
    'concept.model_info.file.title',
    'concept.model_info.file.author',
    'concept.model_info.file.subject',
    'concept.model_info.file.keywords',
    'concept.model_info.file.comments',
  ]);
});

test('the snapshot reads real status values and keeps absent or malformed rows empty', () => {
  const snapshot = modelInfoFileSnapshot({
    documentLabel: 'pump.ymodel',
    documentProperties: {
      title: 'Pump station',
      author: 'A. Drafter',
      subject: null,
      keywords: '   ',
      comments: 'Second floor',
      custom: [
        { name: ' Project ', value: 'North' },
        { name: '   ', value: 'ignored' },
        { name: 'Bad', value: 7 as unknown as string },
        { name: 'Project', value: 'duplicate is ignored' },
      ],
    },
  });
  assert.deepEqual(snapshot, {
    fields: {
      title: 'Pump station',
      author: 'A. Drafter',
      subject: '',
      keywords: '   ',
      comments: 'Second floor',
    },
    custom: [
      { name: 'Project', value: 'North' },
      { name: 'Bad', value: '' },
    ],
  });

  // A document with no stored summary block seeds empty, writable fields.
  assert.deepEqual(modelInfoFileSnapshot({ documentLabel: 'drawing.ymodel' }), {
    fields: { title: '', author: '', subject: '', keywords: '', comments: '' },
    custom: [],
  });
  assert.deepEqual(modelInfoFileSnapshot({ documentLabel: 'drawing.ymodel', documentProperties: null }), {
    fields: { title: '', author: '', subject: '', keywords: '', comments: '' },
    custom: [],
  });

  // No open document (or a blank label) has no snapshot and no invented data.
  for (const source of [
    null,
    undefined,
    {},
    { documentLabel: '   ' },
    { documentLabel: null, documentProperties: { title: 'Ghost' } },
  ]) {
    assert.equal(modelInfoFileSnapshot(source), null);
  }
  assert.equal(modelInfoFileDraft(null), null);
});

test('commands quote values and refuse quotes or control characters the host cannot carry', () => {
  const title = modelInfoFileCommand('title', ' Pump station ');
  assert.equal(title, 'DWGPROPS TITLE "Pump station"');
  assert.equal(modelInfoFileCommand('title', ''), 'DWGPROPS TITLE ""');
  assert.equal(modelInfoFileCommand('comments', 'two  spaces'), 'DWGPROPS COMMENTS "two  spaces"');
  assert.equal(modelInfoFileCommand('author', 'a"b'), null);
  assert.equal(modelInfoFileCommand('subject', 'a\nb'), null);
  assert.equal(modelInfoFileCommand('subject', 'a\tb'), null);
  assert.equal(modelInfoFileCommand('subject', 'a\u0000b'), null);
  assert.equal(modelInfoFileCommand('subject', 'a\u007fb'), null);

  const custom = modelInfoCustomCommand('Project Name', 'North');
  assert.equal(custom, 'DWGPROPS CUSTOM "Project Name" "North"');
  assert.equal(modelInfoCustomCommand('Project', ''), 'DWGPROPS CUSTOM "Project" ""');
  assert.equal(modelInfoCustomCommand('Project', 'a"b'), null);
  assert.equal(modelInfoCustomCommand('', 'x'), null);
  assert.equal(modelInfoCustomCommand('a"b', 'x'), null);
  assert.equal(modelInfoCustomCommand('Project', 'a\nb'), null);

  // Every accepted line is inside the frontend grammar mirror and its quoted
  // tokens decode back to the text the page asked to store.
  assert.ok(title);
  for (const [line, expected] of [
    [title, ['TITLE', 'Pump station']],
    ['DWGPROPS TITLE ""', ['TITLE', '']],
    ['DWGPROPS COMMENTS "two  spaces"', ['COMMENTS', 'two  spaces']],
    [custom, ['CUSTOM', 'Project Name', 'North']],
    ['DWGPROPS CUSTOM "Project" ""', ['CUSTOM', 'Project', '']],
  ] as const) {
    const tail = tailOf(line);
    assert.equal(isDwgPropsArgument(tail), true, line);
    assert.deepEqual(splitQuotedTokens(tail), [...expected], line);
  }
});

test('the plan emits only changed fields in a stable order, with clears for empty values', () => {
  const snapshot = modelInfoFileSnapshot(FULL);
  assert.ok(snapshot);
  const draft = modelInfoFileDraft(snapshot);
  assert.ok(draft);
  assert.deepEqual(modelInfoFilePlan(snapshot, draft), {
    commands: [], errorKey: null, changed: false,
  });

  assert.deepEqual(
    modelInfoFilePlan(snapshot, {
      ...draft,
      fields: { ...draft.fields, title: 'Pump station B' },
    }),
    { commands: ['DWGPROPS TITLE "Pump station B"'], errorKey: null, changed: true },
  );
  assert.deepEqual(
    modelInfoFilePlan(snapshot, {
      ...draft,
      fields: { ...draft.fields, title: '' },
    }),
    { commands: ['DWGPROPS TITLE ""'], errorKey: null, changed: true },
  );
  // Trimmed-equal text is not a change.
  assert.deepEqual(
    modelInfoFilePlan(snapshot, {
      ...draft,
      fields: { ...draft.fields, author: '  A. Drafter  ' },
    }),
    { commands: [], errorKey: null, changed: false },
  );

  assert.deepEqual(
    modelInfoFilePlan(snapshot, {
      fields: {
        title: 'Pump station 2',
        author: 'B. Drafter',
        subject: '',
        keywords: 'pump',
        comments: 'Checked',
      },
      customValues: { 'Project Name': 'South', Owner: '' },
    }),
    {
      commands: [
        'DWGPROPS TITLE "Pump station 2"',
        'DWGPROPS AUTHOR "B. Drafter"',
        'DWGPROPS SUBJECT ""',
        'DWGPROPS KEYWORDS "pump"',
        'DWGPROPS COMMENTS "Checked"',
        'DWGPROPS CUSTOM "Project Name" "South"',
        'DWGPROPS CUSTOM "Owner" ""',
      ],
      errorKey: null,
      changed: true,
    },
  );

  // A quote or control character anywhere rejects the whole draft: no
  // partial command list is produced.
  const bad = modelInfoFilePlan(snapshot, {
    ...draft,
    fields: { ...draft.fields, title: 'Bad "quote"' },
  });
  assert.deepEqual(bad, {
    commands: [],
    errorKey: 'concept.model_info.file.error.invalid',
    changed: false,
  });
  const badCustom = modelInfoFilePlan(snapshot, {
    ...draft,
    customValues: { 'Project Name': 'a\nb' },
  });
  assert.equal(badCustom?.errorKey, 'concept.model_info.file.error.invalid');
  assert.deepEqual(badCustom?.commands, []);

  assert.equal(modelInfoFilePlan(null, draft), null);
  assert.equal(modelInfoFilePlan(snapshot, null), null);
});

test('the editable gate and Apply disable without a document, snapshot or changes', () => {
  const snapshot = modelInfoFileSnapshot(FULL);
  assert.ok(snapshot);
  assert.equal(modelInfoFileEditable(true, snapshot), true);
  assert.equal(modelInfoFileEditable(false, snapshot), false);
  assert.equal(modelInfoFileEditable(true, null), false);
  assert.equal(modelInfoFileEditable(true, undefined), false);

  const unchanged = { commands: [], errorKey: null, changed: false };
  const changed = { commands: ['DWGPROPS TITLE "x"'], errorKey: null, changed: true };
  const invalid = {
    commands: [],
    errorKey: 'concept.model_info.file.error.invalid',
    changed: false,
  };
  assert.equal(modelInfoFileApplyDisabled(true, unchanged, false), true);
  assert.equal(modelInfoFileApplyDisabled(true, changed, false), false);
  assert.equal(modelInfoFileApplyDisabled(true, changed, true), true, 'busy disables Apply');
  assert.equal(modelInfoFileApplyDisabled(true, invalid, false), true);
  assert.equal(modelInfoFileApplyDisabled(false, changed, false), true);
  assert.equal(modelInfoFileApplyDisabled(true, null, false), true);
});

test('the File page submits real DWGPROPS lines through the shared funnel', async () => {
  const source = await readModule('domains/concept/ConceptModelInfoDialog.tsx');
  const helper = await readModule('domains/concept/model-info-file.ts');
  const start = source.indexOf('function FilePage');
  const end = source.indexOf('function GeoPage');
  assert.ok(start >= 0 && end > start);
  const file = source.slice(start, end);

  assert.ok(file.includes('modelInfoFileSnapshot(source)'));
  assert.ok(file.includes('modelInfoFileDraft(snapshot)'));
  assert.ok(file.includes('modelInfoFilePlan(snapshot, active)'));
  assert.ok(file.includes('modelInfoFileEditable(hasDocument, snapshot)'));
  assert.ok(file.includes('modelInfoFileApplyDisabled(editable, plan, busy)'));
  assert.ok(file.includes('for (const line of plan.commands) await shell.submitCommand(line);'));
  assert.ok(file.includes("t('concept.model_info.file.error.failed'"));
  assert.ok(file.includes('if (!plan || plan.errorKey !== null || !plan.changed || busy) return;'));
  assert.ok(file.includes('setDraft(null)'));
  assert.ok(file.includes('role="alert"'));
  assert.ok(file.includes('aria-busy={busy || undefined}'));
  assert.ok(file.includes('disabled={applyDisabled}'));
  assert.ok(file.includes('disabled={disabled}'));
  assert.ok(file.includes("t('concept.model_info.file.apply_no_changes')"));
  assert.ok(file.includes("t('concept.model_info.file.unavailable')"));
  assert.ok(file.includes("t('concept.model_info.file.empty')"));
  assert.ok(file.includes("t('concept.model_info.file.apply')"));
  assert.ok(file.includes("t('concept.model_info.file.apply_note')"));
  assert.ok(file.includes("t('concept.model_info.file.custom_note')"));
  assert.ok(file.includes('MODEL_INFO_FILE_FIELDS.map'));
  assert.ok(file.includes('t(field.labelKey)'));
  assert.ok(file.includes('updateField(field.id, event.target.value)'));
  assert.ok(file.includes('updateCustom(row.name, event.target.value)'));
  // The real file name stays a read-only row from the existing helper.
  assert.ok(file.includes("modelInfoFile(source).rows.find(row => row.id === 'name')"));
  assert.ok(file.includes('<ValueField row={nameRow} t={t} />'));

  // No direct IPC and no local success/optimistic value write: after the real
  // commands, the draft is cleared so the next host status re-seeds the fields.
  assert.equal(file.includes('invoke('), false);
  assert.equal(file.includes('cad_command'), false);
  assert.equal(file.includes('runCommand('), false);
  assert.equal(file.includes('createPortal'), false);
  assert.equal(file.includes('localStorage'), false);
  assert.equal(file.includes('sessionStorage'), false);
  assert.ok(
    file.indexOf('setDraft(null)') > file.indexOf('await shell.submitCommand(line)'),
    'the draft is cleared only after the real commands were submitted',
  );
  assert.equal(/success|成功/i.test(file), false);
  assert.equal(/[\u3400-\u9fff\uf900-\ufaff]/.test(source), false, 'no hardcoded CJK');

  // The helper reuses the shared edit shape and never invokes the host itself.
  assert.equal(helper.includes('invoke('), false);
  assert.equal(helper.includes('cad_command'), false);
  assert.ok(helper.includes('DWGPROPS ${field.toUpperCase()} ${token}'));
});

test('every File catalog key exists in both locales without development copy', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  const zhKeys = Object.keys(zh).filter(key => key.startsWith('concept.model_info.')).sort();
  const enKeys = Object.keys(en).filter(key => key.startsWith('concept.model_info.')).sort();
  assert.deepEqual(zhKeys, enKeys);
  const added = [
    'concept.model_info.file.apply',
    'concept.model_info.file.apply_no_changes',
    'concept.model_info.file.apply_note',
    'concept.model_info.file.unavailable',
    'concept.model_info.file.custom',
    'concept.model_info.file.custom_note',
    'concept.model_info.file.error.invalid',
    'concept.model_info.file.error.failed',
  ];
  for (const key of added) {
    for (const [locale, catalog] of [['zh-CN', zh], ['en', en]]) {
      assert.equal(typeof catalog[key], 'string', `${locale} is missing ${key}`);
      assert.ok(catalog[key].trim().length > 0, `${locale} ${key} is empty`);
      assert.doesNotMatch(catalog[key], BANNED, `${locale} ${key} uses development wording`);
    }
  }
  assert.ok(zh['concept.model_info.file.error.failed'].includes('{reason}'));
  assert.ok(en['concept.model_info.file.error.failed'].includes('{reason}'));
  for (const field of MODEL_INFO_FILE_FIELDS) {
    assert.equal(typeof zh[field.labelKey], 'string', `zh-CN is missing ${field.labelKey}`);
    assert.equal(typeof en[field.labelKey], 'string', `en is missing ${field.labelKey}`);
  }
});

test('the File helper and dialog stay free of product branding and development wording', async () => {
  for (const file of [
    'domains/concept/model-info-file.ts',
    'domains/concept/ConceptModelInfoDialog.tsx',
    'domains/concept/concept-model-info.css',
  ]) {
    const source = await readModule(file);
    assert.doesNotMatch(source, BANNED, `${file} contains wording that must stay out of the UI`);
  }
});

test('the File stylesheet keeps the measured input, hint and action metrics', async () => {
  const fx = await fixture();
  const css = await readModule('domains/concept/concept-model-info.css');
  assert.match(
    css,
    new RegExp(`\\.concept-model-info__input \\{[\\s\\S]*?height:\\s*${fx.input.height}px[\\s\\S]*?border:\\s*1px solid ${fx.input.border}`),
  );
  assert.match(
    css,
    new RegExp(`\\.concept-model-info__input:disabled \\{[\\s\\S]*?background:\\s*${fx.input.disabledBackground}[\\s\\S]*?border-color:\\s*${fx.input.disabledBorder}[\\s\\S]*?color:\\s*${fx.input.disabledColor}`),
  );
  assert.match(
    css,
    new RegExp(`\\.concept-model-info__hint \\{[\\s\\S]*?color:\\s*${fx.hint.color}[\\s\\S]*?font-size:\\s*${fx.hint.fontSize}`),
  );
  assert.match(
    css,
    new RegExp(`\\.concept-model-info__units-actions \\{[\\s\\S]*?display:\\s*${fx.actions.display}[\\s\\S]*?gap:\\s*${fx.actions.gap}`),
  );
});
