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
  modelInfoAddCustom,
  modelInfoCustomCommand,
  modelInfoFileApplyDisabled,
  modelInfoFileCommand,
  modelInfoFileDraft,
  modelInfoFileEditable,
  modelInfoFilePlan,
  modelInfoFileSnapshot,
  modelInfoRemoveCustom,
  modelInfoRestoreCustom,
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

test('adding a custom property validates the host grammar and rejects visible duplicate names', () => {
  const snapshot = modelInfoFileSnapshot(FULL);
  assert.ok(snapshot);
  const draft = modelInfoFileDraft(snapshot);
  assert.ok(draft);

  assert.deepEqual(modelInfoAddCustom(snapshot, draft, '   ', 'West'), {
    ok: false, errorKey: 'concept.model_info.file.error.name_required',
  });
  assert.deepEqual(modelInfoAddCustom(snapshot, draft, 'Code', '  '), {
    ok: false, errorKey: 'concept.model_info.file.error.value_required',
  });
  for (const badName of ['a"b', 'a\nb', 'a\tb', 'a\u0000b', 'a\u007fb']) {
    assert.deepEqual(modelInfoAddCustom(snapshot, draft, badName, 'West'), {
      ok: false, errorKey: 'concept.model_info.file.error.name_invalid',
    });
  }
  for (const badValue of ['a"b', 'a\nb', 'a\tb', 'a\u0000b', 'a\u007fb']) {
    assert.deepEqual(modelInfoAddCustom(snapshot, draft, 'Code', badValue), {
      ok: false, errorKey: 'concept.model_info.file.error.value_invalid',
    });
  }

  // A stored or already staged name is refused instead of silently
  // overwriting the host's name-keyed map.
  assert.deepEqual(modelInfoAddCustom(snapshot, draft, 'Owner', 'ACME 2'), {
    ok: false, errorKey: 'concept.model_info.file.error.duplicate',
  });

  const staged = modelInfoAddCustom(snapshot, draft, '  Code  ', '  West  ');
  assert.equal(staged.ok, true);
  assert.ok(staged.ok);
  assert.deepEqual(staged.draft.added, [{ name: 'Code', value: 'West' }]);
  assert.deepEqual(staged.draft.removed, []);
  assert.deepEqual(draft.added, [], 'staging never mutates the previous draft');
  assert.deepEqual(modelInfoAddCustom(snapshot, staged.draft, 'Code', 'East'), {
    ok: false, errorKey: 'concept.model_info.file.error.duplicate',
  });
  // The host map compares keys exactly, so a different case is a new property.
  const caseVariant = modelInfoAddCustom(snapshot, staged.draft, 'code', 'East');
  assert.equal(caseVariant.ok, true);
  assert.ok(caseVariant.ok);
  assert.deepEqual(caseVariant.draft.added, [
    { name: 'Code', value: 'West' },
    { name: 'code', value: 'East' },
  ]);
});

test('removing a staged row drops it; removing a stored row is reversible in the draft', () => {
  const snapshot = modelInfoFileSnapshot(FULL);
  assert.ok(snapshot);
  let draft = modelInfoFileDraft(snapshot);
  assert.ok(draft);

  const staged = modelInfoAddCustom(snapshot, draft, 'Code', 'West');
  assert.ok(staged.ok);
  const withoutStaged = modelInfoRemoveCustom(snapshot, staged.draft, 'Code');
  assert.deepEqual(withoutStaged.added, []);
  assert.deepEqual(withoutStaged.removed, []);
  assert.deepEqual(modelInfoRemoveCustom(snapshot, withoutStaged, 'Code'), withoutStaged);

  const removed = modelInfoRemoveCustom(snapshot, draft, 'Owner');
  assert.deepEqual(removed.removed, ['Owner']);
  assert.deepEqual(removed.added, []);
  assert.equal(modelInfoRemoveCustom(snapshot, removed, 'Owner'), removed, 'removing twice is a no-op');
  assert.deepEqual(modelInfoRemoveCustom(snapshot, removed, 'Not stored'), removed);

  const restored = modelInfoRestoreCustom(removed, 'Owner');
  assert.deepEqual(restored.removed, []);
  assert.equal(modelInfoRestoreCustom(draft, 'Owner'), draft, 'unknown restore keeps the draft');
  assert.deepEqual(modelInfoFilePlan(snapshot, restored), {
    commands: [], errorKey: null, changed: false,
  });

  // Re-adding a name that is marked for removal restores the stored row with
  // the new value: one update instead of a remove followed by an add.
  const readded = modelInfoAddCustom(snapshot, removed, 'Owner', 'Beta');
  assert.ok(readded.ok);
  assert.deepEqual(readded.draft.removed, []);
  assert.deepEqual(readded.draft.added, []);
  assert.equal(readded.draft.customValues.Owner, 'Beta');
  assert.deepEqual(modelInfoFilePlan(snapshot, readded.draft), {
    commands: ['DWGPROPS CUSTOM "Owner" "Beta"'], errorKey: null, changed: true,
  });
});

test('the plan writes removals, edits and new rows in host order and rejects unsafe staged rows', () => {
  const snapshot = modelInfoFileSnapshot(FULL);
  assert.ok(snapshot);
  const draft = modelInfoFileDraft(snapshot);
  assert.ok(draft);

  let staged = modelInfoAddCustom(snapshot, draft, 'Region', 'East');
  assert.ok(staged.ok);
  staged = modelInfoAddCustom(snapshot, staged.draft, 'Code', 'A-1');
  assert.ok(staged.ok);
  const removed = modelInfoRemoveCustom(snapshot, staged.draft, 'Project Name');

  const plan = modelInfoFilePlan(snapshot, {
    ...removed,
    fields: { ...removed.fields, title: 'Pump station 2' },
    customValues: { ...removed.customValues, Owner: '' },
  });
  assert.deepEqual(plan, {
    commands: [
      'DWGPROPS TITLE "Pump station 2"',
      'DWGPROPS CUSTOM "Project Name" ""',
      'DWGPROPS CUSTOM "Owner" ""',
      'DWGPROPS CUSTOM "Region" "East"',
      'DWGPROPS CUSTOM "Code" "A-1"',
    ],
    errorKey: null,
    changed: true,
  });

  // A removed row emits only its removal even when the value was also edited.
  const removedEdited = modelInfoRemoveCustom(snapshot, draft, 'Owner');
  assert.deepEqual(modelInfoFilePlan(snapshot, {
    ...removedEdited,
    customValues: { ...draft.customValues, Owner: 'Changed' },
  }), {
    commands: ['DWGPROPS CUSTOM "Owner" ""'], errorKey: null, changed: true,
  });

  // A staged row without both name and value is never sent as a remove; the
  // whole draft is refused instead.
  for (const added of [
    [{ name: 'Code', value: '' }],
    [{ name: '   ', value: 'West' }],
    [{ name: 'a"b', value: 'West' }],
    [{ name: 'Code', value: 'a\nb' }],
  ]) {
    assert.deepEqual(modelInfoFilePlan(snapshot, {
      ...draft,
      added,
    }), {
      commands: [],
      errorKey: 'concept.model_info.file.error.invalid',
      changed: false,
    });
  }

  // Only changed state emits lines: staged-then-removed rows and restored
  // removals produce no command.
  assert.deepEqual(modelInfoFilePlan(snapshot, draft), {
    commands: [], errorKey: null, changed: false,
  });
});

test('the File page submits real DWGPROPS lines through the shared funnel', async () => {
  const source = await readModule('domains/concept/ConceptModelInfoFilePage.tsx');
  const dialog = await readModule('domains/concept/ConceptModelInfoDialog.tsx');
  const helper = await readModule('domains/concept/model-info-file.ts');
  const file = source;

  // The dialog delegates the File category to the extracted page component.
  assert.ok(dialog.includes("import { ConceptModelInfoFilePage } from './ConceptModelInfoFilePage.tsx';"));
  assert.ok(dialog.includes('<ConceptModelInfoFilePage t={t} source={fileSource} />'));
  assert.equal(dialog.includes('function FilePage'), false);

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
  assert.ok(file.includes('<ReadonlyFileRow row={nameRow} t={t} />'));

  // No direct IPC and no local success/optimistic value write: after the real
  // commands, the draft is cleared so the next host status re-seeds the fields.
  assert.equal(file.includes('invoke('), false);
  assert.equal(file.includes('cad_command'), false);
  assert.equal(file.includes('runCommand('), false);
  assert.equal(file.includes('createPortal'), false);
  assert.equal(file.includes('localStorage'), false);
  assert.equal(file.includes('sessionStorage'), false);
  assert.equal(file.split('shell.submitCommand(').length - 1, 1, 'one submit funnel call site');
  assert.ok(
    file.indexOf('setDraft(null)') > file.indexOf('await shell.submitCommand(line)'),
    'the draft is cleared only after the real commands were submitted',
  );
  assert.equal(/success|成功/i.test(file), false);
  assert.equal(/[\u3400-\u9fff\uf900-\ufaff]/.test(source), false, 'no hardcoded CJK');
  assert.equal(/[\u3400-\u9fff\uf900-\ufaff]/.test(dialog), false, 'no hardcoded CJK');

  // The helper reuses the shared edit shape and never invokes the host itself.
  assert.equal(helper.includes('invoke('), false);
  assert.equal(helper.includes('cad_command'), false);
  assert.ok(helper.includes('DWGPROPS ${field.toUpperCase()} ${token}'));
});

test('the File page stages custom adds/removals locally and only Apply writes them', async () => {
  const source = await readModule('domains/concept/ConceptModelInfoFilePage.tsx');

  const addStart = source.indexOf('function addCustomProperty');
  const addEnd = source.indexOf('function removeCustomProperty');
  assert.ok(addStart >= 0 && addEnd > addStart);
  const add = source.slice(addStart, addEnd);
  assert.ok(add.includes('modelInfoAddCustom(snapshot, active, newName, newValue)'));
  assert.ok(add.includes('setDraft(result.draft)'));
  assert.ok(add.includes('setAddError(t(result.errorKey))'));
  assert.ok(add.includes("setNewName('')"));
  assert.ok(add.includes("setNewValue('')"));
  assert.equal(add.includes('submitCommand'), false, 'staging an add never writes to the host');
  assert.equal(add.includes('shell.submitCommand'), false);

  const removeStart = source.indexOf('function removeCustomProperty');
  const restoreStart = source.indexOf('function restoreCustomProperty');
  assert.ok(removeStart >= 0 && restoreStart > removeStart);
  const remove = source.slice(removeStart, restoreStart);
  assert.ok(remove.includes('modelInfoRemoveCustom(snapshot, active, name)'));
  assert.equal(remove.includes('submitCommand'), false, 'staging a removal never writes to the host');

  const restoreEnd = source.indexOf('async function applyFile');
  assert.ok(restoreEnd > restoreStart);
  const restore = source.slice(restoreStart, restoreEnd);
  assert.ok(restore.includes('modelInfoRestoreCustom(active, name)'));
  assert.equal(restore.includes('submitCommand'), false);

  // The add form and the per-row actions are wired to those local helpers.
  assert.ok(source.includes("t('concept.model_info.file.custom_add')"));
  assert.ok(source.includes("t('concept.model_info.file.custom_remove')"));
  assert.ok(source.includes("t('concept.model_info.file.custom_undo')"));
  assert.ok(source.includes('aria-label={t(\'concept.model_info.file.custom_name\')}'));
  assert.ok(source.includes('placeholder={t(\'concept.model_info.file.custom_name\')}'));
  assert.ok(source.includes('aria-label={t(\'concept.model_info.file.custom_value\')}'));
  assert.ok(source.includes('placeholder={t(\'concept.model_info.file.custom_value\')}'));
  assert.ok(source.includes("aria-label={t('concept.model_info.file.custom_remove_label', { name: row.name })}"));
  assert.ok(source.includes("aria-label={t('concept.model_info.file.custom_undo_label', { name: row.name })}"));
  assert.ok(source.includes('onClick={addCustomProperty}'));
  assert.ok(source.includes('onClick={() => removeCustomProperty(row.name)}'));
  assert.ok(source.includes('onClick={() => restoreCustomProperty(row.name)}'));
  assert.ok(source.includes('disabled={disabled || removed}'));
  assert.ok(source.includes("className={`concept-model-info__custom-row${removed ? ' is-removed' : ''}`}"));
  assert.ok(source.includes('addedRows.map'));
  assert.ok(source.includes('snapshot.custom.map'));
  assert.ok(source.includes('concept-model-info__custom-add'));
  assert.ok(source.includes('concept-model-info__button--compact'));
  assert.ok(source.includes('role="alert"'));

  // Built-in summary fields stay in their own group without a remove action.
  const fieldsStart = source.indexOf('MODEL_INFO_FILE_FIELDS.map');
  const fieldsEnd = source.indexOf('</FileGroup>', fieldsStart);
  assert.ok(fieldsStart >= 0 && fieldsEnd > fieldsStart);
  const fieldsBlock = source.slice(fieldsStart, fieldsEnd);
  assert.equal(fieldsBlock.includes('custom_remove'), false);
  assert.equal(fieldsBlock.includes('removeCustomProperty'), false);

  // Apply flushes the whole draft through the shared funnel and clears only
  // after the last await; a rejection keeps the draft and shows the reason.
  const applyStart = source.indexOf('async function applyFile');
  const applyEnd = source.indexOf('const addedRows');
  assert.ok(applyStart >= 0 && applyEnd > applyStart);
  const apply = source.slice(applyStart, applyEnd);
  assert.ok(apply.includes('for (const line of plan.commands) await shell.submitCommand(line);'));
  assert.ok(apply.includes('setDraft(null);'));
  assert.ok(apply.indexOf('setDraft(null)') > apply.indexOf('await shell.submitCommand(line)'));
  assert.ok(apply.includes("setNewName('')"));
  assert.ok(apply.includes("setNewValue('')"));
  assert.ok(apply.includes("t('concept.model_info.file.error.failed'"));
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
    'concept.model_info.file.custom_name',
    'concept.model_info.file.custom_value',
    'concept.model_info.file.custom_add',
    'concept.model_info.file.custom_remove',
    'concept.model_info.file.custom_undo',
    'concept.model_info.file.custom_remove_label',
    'concept.model_info.file.custom_undo_label',
    'concept.model_info.file.custom_note',
    'concept.model_info.file.error.invalid',
    'concept.model_info.file.error.name_required',
    'concept.model_info.file.error.name_invalid',
    'concept.model_info.file.error.duplicate',
    'concept.model_info.file.error.value_required',
    'concept.model_info.file.error.value_invalid',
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
  for (const key of [
    'concept.model_info.file.custom_remove_label',
    'concept.model_info.file.custom_undo_label',
  ]) {
    assert.ok(zh[key].includes('{name}'), `zh-CN ${key} needs the property name slot`);
    assert.ok(en[key].includes('{name}'), `en ${key} needs the property name slot`);
  }
  for (const field of MODEL_INFO_FILE_FIELDS) {
    assert.equal(typeof zh[field.labelKey], 'string', `zh-CN is missing ${field.labelKey}`);
    assert.equal(typeof en[field.labelKey], 'string', `en is missing ${field.labelKey}`);
  }
});

test('the File helper and dialog stay free of product branding and development wording', async () => {
  for (const file of [
    'domains/concept/model-info-file.ts',
    'domains/concept/ConceptModelInfoDialog.tsx',
    'domains/concept/useModelInfoDialog.ts',
    'domains/concept/ConceptModelInfoControls.tsx',
    'domains/concept/ConceptModelInfoStaticPages.tsx',
    'domains/concept/ConceptModelInfoSidebar.tsx',
    'domains/concept/ConceptModelInfoFilePage.tsx',
    'domains/concept/ConceptModelInfoCreditsPage.tsx',
    'domains/concept/ConceptModelInfoRenderingPage.tsx',
    'domains/concept/ConceptModelInfoStatisticsPage.tsx',
    'domains/concept/ConceptModelInfoUnitsPage.tsx',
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
  assert.match(
    css,
    /\.concept-model-info__custom-row \{[^}]*display:\s*flex[^}]*gap:\s*6px/,
    'custom rows lay out the value field beside the remove action',
  );
  assert.match(
    css,
    /\.concept-model-info__custom-row \.concept-model-info__field \{[^}]*flex:\s*1 1 auto/,
  );
  assert.match(
    css,
    /\.concept-model-info__custom-row\.is-removed \.concept-model-info__field-label \{[^}]*text-decoration:\s*line-through/,
    'a row marked for removal is visibly distinguished',
  );
  assert.match(
    css,
    /\.concept-model-info__custom-add \{[^}]*display:\s*flex[^}]*gap:\s*6px/,
    'the add form lines up its name, value and Add button',
  );
  assert.match(
    css,
    /\.concept-model-info__button--compact \{[^}]*height:\s*21px[^}]*min-width:\s*54px/,
    'row actions share the measured input height',
  );
});
