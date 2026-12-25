// Mechanical Task Pane Custom Properties content panel.
//
// `custom_properties` is the fifth official reference entry (Resources, File
// Explorer, View Palette, Appearance(s), Custom Properties). The body reuses
// the shipped Model Info File helpers to edit the real document summary and
// custom properties read from `cad_status.documentProperties`, and it submits
// changed `DWGPROPS` lines through the shared `shell.submitCommand` funnel. It
// adds no IPC, command, storage key or fabricated property. Pure helpers are
// executed directly; the body, component, stylesheet and i18n contracts are
// asserted as source text. No test/build command was run for this change (see
// the validation document).
import test, { afterEach, beforeEach } from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { readCatalog, readModule } from './helpers.ts';
import {
  MECHANICAL_TASKPANE_ENTRIES,
  MECHANICAL_TASKPANE_SIMPLIFIED_IDS,
  MECHANICAL_TASKPANE_SIMPLIFIED_PENDING,
  runTaskPaneEntry,
  taskPaneClick,
  taskPaneContentInMode,
  taskPaneEntry,
  taskPaneEntryVisibleInSimplified,
  taskPanePendingEntries,
} from '../src/domains/mechanical/taskpane.ts';
import {
  MODEL_INFO_FILE_FIELDS,
  modelInfoAddCustom,
  modelInfoFileApplyDisabled,
  modelInfoFileDraft,
  modelInfoFileEditable,
  modelInfoFilePlan,
  modelInfoFileSnapshot,
  modelInfoRemoveCustom,
  modelInfoRestoreCustom,
} from '../src/domains/concept/model-info-file.ts';
import {
  resetTaskPaneTabsState,
  taskPaneTabOrderSnapshot,
} from '../src/domains/mechanical/taskpane-tabs-store.ts';
import { resetTaskPaneUiState } from '../src/domains/mechanical/taskpane-ui-store.ts';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');

const MODEL = 'domains/mechanical/taskpane.ts';
const BODY = 'domains/mechanical/CustomPropertiesBody.tsx';
const COMPONENT = 'domains/mechanical/MechanicalTaskPane.tsx';
const CSS = 'domains/mechanical/mechanical-taskpane-custom-properties.css';
const SCOPE = ':root[data-domain="mechanical"]';

const FULL_ENTRY_IDS = [
  'resources', 'file_explorer', 'view_palette', 'appearance', 'custom_properties',
  'properties', 'parameters', 'fileinfo', 'recent', 'options',
  'action_recorder', 'diagnostics',
];

const SOURCE = {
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

beforeEach(() => {
  resetTaskPaneUiState();
  resetTaskPaneTabsState();
});
afterEach(() => {
  resetTaskPaneUiState();
  resetTaskPaneTabsState();
});

function physicalLines(text) {
  return text.endsWith('\n') ? text.slice(0, -1).split('\n').length : text.split('\n').length;
}

function scopedRules(css) {
  const clean = css.replace(/\/\*[\s\S]*?\*\//g, '');
  const out = [];
  for (const chunk of clean.split('}')) {
    const open = chunk.indexOf('{');
    if (open === -1) continue;
    const selector = chunk.slice(0, open).trim();
    if (selector === '') continue;
    out.push({ selector, body: chunk.slice(open + 1) });
  }
  return out;
}

test('custom_properties is the fifth official entry and the table keeps twelve real entries', () => {
  assert.deepEqual(MECHANICAL_TASKPANE_ENTRIES.map(entry => entry.id), FULL_ENTRY_IDS);
  assert.equal(MECHANICAL_TASKPANE_ENTRIES.length, 12);
  assert.equal(MECHANICAL_TASKPANE_ENTRIES.filter(entry => entry.kind === 'content').length, 11);
  assert.equal(MECHANICAL_TASKPANE_ENTRIES.filter(entry => entry.kind === 'action').length, 1);
  const ids = MECHANICAL_TASKPANE_ENTRIES.map(entry => entry.id);
  assert.deepEqual(
    ids.slice(0, 5),
    ['resources', 'file_explorer', 'view_palette', 'appearance', 'custom_properties'],
    'the official reference order is preserved with Design Library skipped',
  );
  assert.deepEqual(
    ids.filter(id => id !== 'custom_properties'),
    ['resources', 'file_explorer', 'view_palette', 'appearance', 'properties', 'parameters',
      'fileinfo', 'recent', 'options', 'action_recorder', 'diagnostics'],
    'every existing real entry is kept and no new pending row is added',
  );
  const entry = taskPaneEntry('custom_properties');
  assert.equal(entry.kind, 'content');
  assert.equal(entry.content, 'custom_properties');
  assert.equal(entry.labelKey, 'mechanical.taskpane.custom_properties');
  assert.equal(entry.icon, 'properties');
  for (const candidate of MECHANICAL_TASKPANE_ENTRIES) {
    assert.equal(typeof zh[candidate.labelKey], 'string', `zh-CN is missing ${candidate.labelKey}`);
    assert.equal(typeof en[candidate.labelKey], 'string', `en is missing ${candidate.labelKey}`);
  }
  assert.equal(zh['mechanical.taskpane.custom_properties'], '自定义属性');
  assert.equal(en['mechanical.taskpane.custom_properties'], 'Custom Properties');
});

test('custom_properties toggles the drawer, forwards nothing and stays out of simplified mode', () => {
  assert.deepEqual(taskPaneClick(null, 'custom_properties'), { content: 'custom_properties', run: false });
  assert.deepEqual(taskPaneClick('custom_properties', 'custom_properties'), { content: null, run: false });
  assert.deepEqual(taskPaneClick('resources', 'custom_properties'), { content: 'custom_properties', run: false });
  assert.deepEqual(taskPaneClick('custom_properties', 'options'), { content: 'custom_properties', run: true });
  const actions = [];
  runTaskPaneEntry('custom_properties', { runAction: action => { actions.push(action); } });
  assert.deepEqual(actions, [], 'custom properties opens the drawer and forwards no shell action');

  assert.deepEqual([...MECHANICAL_TASKPANE_SIMPLIFIED_IDS], ['view_palette', 'appearance']);
  assert.equal(MECHANICAL_TASKPANE_SIMPLIFIED_IDS.length, 2);
  assert.equal(MECHANICAL_TASKPANE_SIMPLIFIED_PENDING.length, 2);
  assert.deepEqual(
    taskPanePendingEntries(true).map(pending => pending.id),
    ['3dexperience', 'design_library'],
  );
  assert.equal(taskPaneEntryVisibleInSimplified('custom_properties'), false);
  assert.equal(taskPaneContentInMode('custom_properties', true), null);
  assert.equal(taskPaneContentInMode('custom_properties', false), 'custom_properties');
});

test('the default custom order lists the twelve real entries with the official group first', () => {
  assert.deepEqual([...taskPaneTabOrderSnapshot()], FULL_ENTRY_IDS);
  assert.equal(taskPaneTabOrderSnapshot().length, 12);
  assert.equal(taskPaneTabOrderSnapshot().includes('custom_properties'), true);
});

test('the body reuses the shipped Model Info File helpers and the shared submit funnel', async () => {
  const body = await readModule(BODY);
  assert.ok(body.includes("from '../concept/model-info-file.ts';"), 'the body imports the shipped file helpers');
  for (const helper of [
    'MODEL_INFO_FILE_FIELDS',
    'modelInfoFileSnapshot',
    'modelInfoFileDraft',
    'modelInfoFilePlan',
    'modelInfoFileEditable',
    'modelInfoFileApplyDisabled',
    'modelInfoAddCustom',
    'modelInfoRemoveCustom',
    'modelInfoRestoreCustom',
  ]) {
    assert.ok(body.includes(helper), `the body uses ${helper}`);
  }
  assert.equal(/function\s+modelInfoFilePlan\b/.test(body), false, 'the body does not copy the plan helper');
  assert.equal(/function\s+modelInfoFileSnapshot\b/.test(body), false, 'the body does not copy the snapshot helper');
  assert.ok(body.includes('const shell = useShell();'));
  assert.ok(body.includes('shell.status?.documentProperties'));
  assert.ok(body.includes('await shell.submitCommand(line);'));
  assert.match(
    body,
    /for \(const line of plan\.commands\) \{\s*if \(applyToken\.current !== token \|\| documentLabelRef\.current !== labelAtStart\) return;\s*await shell\.submitCommand\(line\);\s*\}/,
    'every changed DWGPROPS line goes through the shared submit funnel in order',
  );
  assert.ok(body.includes("setError(t('concept.model_info.file.error.failed', { reason: reasonText(reason) }))"));
  assert.ok(body.includes("import './mechanical-taskpane-custom-properties.css';"));
  for (const banned of [
    "'cad_command'",
    'invoke(',
    '@tauri-apps',
    'localStorage',
    'sessionStorage',
    'indexedDB',
    'queueCadCommand',
    'runCommand',
    'fetch(',
  ]) {
    assert.equal(body.includes(banned), false, `the body must not add ${banned}`);
  }
  assert.doesNotMatch(body, /[\u3400-\u4dbf\u4e00-\u9fff]/, 'the body carries no raw copy');
});

test('the reused helper plan produces the exact DWGPROPS lines the body submits', async () => {
  const snapshot = modelInfoFileSnapshot(SOURCE);
  assert.ok(snapshot);
  const base = modelInfoFileDraft(snapshot);
  assert.ok(base);
  let draft = { ...base, fields: { ...base.fields, title: 'Pump station B' } };
  const added = modelInfoAddCustom(snapshot, draft, 'Project', 'North');
  assert.equal(added.ok, true);
  if (!added.ok) return;
  draft = added.draft;
  draft = { ...draft, customValues: { ...draft.customValues, Owner: 'Globex' } };
  const removed = modelInfoRemoveCustom(snapshot, draft, 'Project Name');
  draft = removed;
  assert.deepEqual(modelInfoFilePlan(snapshot, draft), {
    commands: [
      'DWGPROPS TITLE "Pump station B"',
      'DWGPROPS CUSTOM "Project Name" ""',
      'DWGPROPS CUSTOM "Owner" "Globex"',
      'DWGPROPS CUSTOM "Project" "North"',
    ],
    errorKey: null,
    changed: true,
  });
  const plan = modelInfoFilePlan(snapshot, draft);
  assert.ok(plan);
  const sent = [];
  const shell = { submitCommand: async line => { sent.push(line); } };
  for (const line of plan.commands) await shell.submitCommand(line);
  assert.deepEqual(sent, plan.commands, 'the simulated shell receives every planned line unchanged');
  assert.equal(modelInfoFileApplyDisabled(true, plan, false), false);
  assert.equal(modelInfoFileApplyDisabled(true, plan, true), true, 'a busy submit disables apply');

  const restored = modelInfoRestoreCustom(draft, 'Project Name');
  assert.equal(modelInfoFilePlan(snapshot, restored).commands.includes('DWGPROPS CUSTOM "Project Name" ""'), false);
  assert.equal(modelInfoFileApplyDisabled(true, modelInfoFilePlan(snapshot, base), false), true, 'unchanged draft disables apply');
});

test('local validation blocks invalid text and the add form errors are the existing catalog keys', async () => {
  const snapshot = modelInfoFileSnapshot(SOURCE);
  assert.ok(snapshot);
  const draft = modelInfoFileDraft(snapshot);
  assert.ok(draft);
  assert.deepEqual(modelInfoAddCustom(snapshot, draft, '', 'x'), {
    ok: false,
    errorKey: 'concept.model_info.file.error.name_required',
  });
  assert.deepEqual(modelInfoAddCustom(snapshot, draft, 'Project Name', 'x'), {
    ok: false,
    errorKey: 'concept.model_info.file.error.duplicate',
  });
  assert.deepEqual(modelInfoAddCustom(snapshot, draft, 'New', ''), {
    ok: false,
    errorKey: 'concept.model_info.file.error.value_required',
  });
  assert.deepEqual(modelInfoAddCustom(snapshot, draft, 'New', 'a"b'), {
    ok: false,
    errorKey: 'concept.model_info.file.error.value_invalid',
  });
  const invalid = modelInfoFilePlan(snapshot, {
    ...draft,
    fields: { ...draft.fields, title: 'bad"quote' },
  });
  assert.deepEqual(invalid, {
    commands: [],
    errorKey: 'concept.model_info.file.error.invalid',
    changed: false,
  });
  assert.equal(modelInfoFileApplyDisabled(true, invalid, false), true, 'a local plan error keeps apply disabled');

  const body = await readModule(BODY);
  assert.ok(body.includes('setAddError(t(result.errorKey));'));
  assert.ok(body.includes('{plan !== null && plan.errorKey !== null ?'));
  assert.ok(body.includes("t(plan.errorKey)"));
  const catchAt = body.indexOf('} catch (reason) {');
  const finallyAt = body.indexOf('} finally {', catchAt);
  const catchBlock = body.slice(catchAt, finallyAt);
  assert.ok(catchBlock.includes("t('concept.model_info.file.error.failed', { reason: reasonText(reason) })"));
  assert.equal(catchBlock.includes('setDraft(null)'), false, 'a host refusal keeps the draft for retry');
  for (const key of [
    'concept.model_info.file.error.invalid',
    'concept.model_info.file.error.name_required',
    'concept.model_info.file.error.name_invalid',
    'concept.model_info.file.error.duplicate',
    'concept.model_info.file.error.value_required',
    'concept.model_info.file.error.value_invalid',
    'concept.model_info.file.error.failed',
  ]) {
    assert.equal(typeof zh[key], 'string', `zh-CN is missing ${key}`);
    assert.equal(typeof en[key], 'string', `en is missing ${key}`);
  }
});

test('a document label change discards the draft and stops an in-flight apply', async () => {
  const body = await readModule(BODY);
  assert.ok(body.includes('useEffect('));
  assert.ok(body.includes('documentLabelRef.current = documentLabel;'));
  assert.ok(body.includes('applyToken.current += 1;'));
  assert.match(
    body,
    /useEffect\(\(\) => \{\s*documentLabelRef\.current = documentLabel;\s*applyToken\.current \+= 1;\s*setDraft\(null\);\s*setBusy\(false\);\s*setError\(null\);\s*setNewName\(''\);\s*setNewValue\(''\);\s*setAddError\(null\);\s*\}, \[documentLabel\]\);/,
    'the draft and local inputs reset when the open document changes',
  );
  assert.ok(body.includes('const labelAtStart = documentLabelRef.current;'));
  assert.ok(body.includes('documentLabelRef.current !== labelAtStart'));
  assert.ok(body.includes("const documentLabel = typeof rawLabel === 'string' && rawLabel.trim().length > 0"));
  assert.ok(body.includes('const snapshot = modelInfoFileSnapshot({'));
  assert.ok(body.includes('useState<ModelInfoFileEditDraft | null>(null)'), 'the draft is local state seeded from the real snapshot');
  for (const banned of [
    'invoke(',
    'localStorage',
    'sessionStorage',
    '@tauri-apps',
    'cad_command',
    'setDocument',
    'documentStore',
  ]) {
    assert.equal(body.includes(banned), false, `the body adds no second document state: ${banned}`);
  }
});

test('an empty document or a missing documentProperties block keeps the form disabled', async () => {
  const noDocument = modelInfoFileSnapshot({ documentLabel: null, documentProperties: SOURCE.documentProperties });
  assert.equal(noDocument, null);
  assert.equal(modelInfoFileEditable(false, null), false);
  assert.equal(modelInfoFileApplyDisabled(false, null, false), true);

  const noProperties = modelInfoFileSnapshot({ documentLabel: 'pump.ymodel' });
  assert.deepEqual(noProperties, {
    fields: { title: '', author: '', subject: '', keywords: '', comments: '' },
    custom: [],
  });
  const propertiesAvailable = false;
  const hasDocument = true;
  assert.equal(modelInfoFileEditable(hasDocument && propertiesAvailable, noProperties), false);
  const draft = modelInfoFileDraft(noProperties);
  const plan = modelInfoFilePlan(noProperties, draft);
  assert.equal(modelInfoFileApplyDisabled(false, plan, false), true);

  const body = await readModule(BODY);
  assert.ok(body.includes('const propertiesAvailable = rawProperties !== null && rawProperties !== undefined;'));
  assert.ok(body.includes('const hasDocument = documentLabel !== null && !shell.status?.loading;'));
  assert.ok(body.includes('modelInfoFileEditable(hasDocument && propertiesAvailable, snapshot)'));
  assert.ok(body.includes('modelInfoFileApplyDisabled(editable, plan, busy)'));
  assert.ok(body.includes("t('concept.model_info.file.empty')"));
  assert.ok(body.includes("t('concept.model_info.file.unavailable')"));
  assert.ok(body.includes('disabled={disabled}'));
  assert.ok(body.includes('disabled={applyDisabled}'));
});

test('the body renders the reused labels and the Task Pane opens it under custom_properties', async () => {
  const body = await readModule(BODY);
  for (const key of [
    'mechanical.taskpane.custom_properties',
    'concept.model_info.file.group',
    'concept.model_info.file.custom',
    'concept.model_info.file.custom_name',
    'concept.model_info.file.custom_value',
    'concept.model_info.file.custom_add',
    'concept.model_info.file.custom_remove',
    'concept.model_info.file.custom_undo',
    'concept.model_info.file.apply',
    'concept.model_info.file.apply_note',
  ]) {
    assert.ok(body.includes(`'${key}'`), `the body uses ${key}`);
    assert.equal(typeof zh[key], 'string', `zh-CN is missing ${key}`);
    assert.equal(typeof en[key], 'string', `en is missing ${key}`);
  }
  assert.ok(body.includes('{MODEL_INFO_FILE_FIELDS.map(field => ('), 'the named fields follow the shared field table');
  assert.ok(body.includes('t(field.labelKey)'));

  const component = await readModule(COMPONENT);
  assert.ok(component.includes("import { CustomPropertiesBody } from './CustomPropertiesBody.tsx';"));
  assert.match(
    component,
    /openContent === 'custom_properties' \? \(\s*<CustomPropertiesBody \/>\s*\)/,
    'the custom properties content opens the body in the existing drawer',
  );
  assert.match(
    component,
    /openContent === 'resources' \? \(\s*<ResourcesBody \/>\s*\)\s*: openContent === 'custom_properties' \? \(\s*<CustomPropertiesBody \/>\s*\)\s*: openContent === 'action_recorder' \?/,
    'the body sits after resources in the existing drawer chain',
  );
  for (const banned of ["'cad_command'", 'invoke(', '@tauri-apps', 'localStorage', 'sessionStorage', 'fetch(']) {
    assert.equal(component.includes(banned), false, `the pane must not add ${banned}`);
  }
  assert.doesNotMatch(component, /[\u3400-\u4dbf\u4e00-\u9fff]/, 'the component carries no raw copy');
});

test('the custom properties stylesheet is mechanical-scoped and styles real form states', async () => {
  const css = await readModule(CSS);
  const clean = css.replace(/\/\*[\s\S]*?\*\//g, '');
  const parsed = scopedRules(css);
  assert.ok(parsed.length >= 12, `expected the full custom properties coverage, got ${parsed.length} rules`);
  for (const { selector } of parsed) {
    for (const part of selector.split(',')) {
      assert.ok(part.trim().startsWith(SCOPE), `unscoped custom properties selector: ${part.trim()}`);
      assert.ok(
        part.includes('.sw-taskpane__custom-properties'),
        `not a custom properties selector: ${part.trim()}`,
      );
    }
  }
  for (const token of [
    'sw-taskpane__custom-properties-empty',
    'sw-taskpane__custom-properties-group',
    'sw-taskpane__custom-properties-field',
    'sw-taskpane__custom-properties-input',
    'sw-taskpane__custom-properties-row',
    'sw-taskpane__custom-properties-add',
    'sw-taskpane__custom-properties-button',
    'sw-taskpane__custom-properties-button--compact',
    'sw-taskpane__custom-properties-button--primary',
    'sw-taskpane__custom-properties-actions',
    'sw-taskpane__custom-properties-apply-note',
    'sw-taskpane__custom-properties-error',
  ]) {
    assert.ok(clean.includes(token), `the stylesheet covers ${token}`);
  }
  assert.ok(clean.includes(':focus-visible'), 'focus rings are styled');
  assert.ok(clean.includes('cursor: not-allowed;'), 'disabled controls are styled');
  assert.ok(clean.includes('var(--field)'), 'inputs reuse the shared theme token');
  assert.equal(clean.includes('@import'), false, 'the stylesheet is self-contained');
  assert.equal(clean.includes('url('), false, 'the stylesheet loads no external asset');
  assert.doesNotMatch(clean, /[\u3400-\u4dbf\u4e00-\u9fff]/, 'the stylesheet carries no raw copy');
});

test('both catalogs keep the same key set and the changed modules stay under the line ceiling', async () => {
  assert.deepEqual(Object.keys(zh).sort(), Object.keys(en).sort(), 'both catalogs keep the same key set');
  assert.equal(zh['mechanical.taskpane.custom_properties'], '自定义属性');
  assert.equal(en['mechanical.taskpane.custom_properties'], 'Custom Properties');
  for (const key of [
    'concept.model_info.file.group',
    'concept.model_info.file.custom',
    'concept.model_info.file.custom_note',
    'concept.model_info.file.apply_no_changes',
  ]) {
    assert.equal(typeof zh[key], 'string', `zh-CN keeps ${key}`);
    assert.equal(typeof en[key], 'string', `en keeps ${key}`);
  }
  for (const [label, text] of [
    [MODEL, await readModule(MODEL)],
    [BODY, await readModule(BODY)],
    [COMPONENT, await readModule(COMPONENT)],
    [CSS, await readModule(CSS)],
    ['test/mechanical-taskpane-custom-properties.test.ts', await readFile(new URL(import.meta.url), 'utf8')],
  ]) {
    const lines = physicalLines(text);
    assert.ok(lines > 0 && lines <= 1000, `${label} has ${lines} lines`);
  }
});
