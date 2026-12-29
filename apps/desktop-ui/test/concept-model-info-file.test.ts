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
import { BANNED, FIXTURE, FULL, fixture, tailOf } from "./fields-follow.ts";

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
