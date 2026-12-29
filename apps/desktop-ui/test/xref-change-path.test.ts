// Contract tests for the real XREF Change Path action: row eligibility, local
// new-path validation, the exact `-XREF PATH "<name>" "<newpath>"` line, the
// `-XREF` PATH/P grammar, host-only success and refusal reporting, both panels'
// wiring, and the bilingual dialog copy.
import test from 'node:test';
import assert from 'node:assert/strict';
import {
  CLASSIC_XREF_DISABLED_ACTIONS, REFERENCE_ACTIONS, REFERENCE_DISABLED_ACTIONS,
  referenceRows,
} from '../src/references/references.ts';
import { ARGUMENT_COMMANDS } from '../src/commands/argument-commands.ts';
import { commandTextForHost, splitCommandText } from '../src/commands/command-text.ts';
import {
  changePathInputRefusalKey, changePathXrefCommand, findReferenceRow, normalizeChangePath,
  xrefChangePathRefusalKey, xrefChangePathTransition,
} from '../src/references/xref-change-path.ts';
import { readCatalog, readModule } from './helpers.ts';
import { base, reference, status } from "./offered-direct.ts";

test('the Change Path dialog copy explains resolve-first, kept-on-failure, undo and local refusals in both languages', async () => {
  const en = await readCatalog('en');
  const zh = await readCatalog('zh-CN');
  const keys = [
    'references.action.change_path', 'references.action.change_path_name',
    'references.change_path.title', 'references.change_path.confirm',
    'references.change_path.command_label', 'references.change_path.current_path_label',
    'references.change_path.resolved_path_label', 'references.change_path.resolved_none',
    'references.change_path.new_path_label', 'references.change_path.new_path_hint',
    'references.change_path.submitting', 'references.change_path.submitting_button',
    'references.change_path.success', 'references.change_path.retry',
    'references.change_path.confirm_button', 'references.change_path.cancel',
    'references.change_path.close',
    'references.change_path.refusal.no_document', 'references.change_path.refusal.busy',
    'references.change_path.refusal.nested', 'references.change_path.refusal.invalid_name',
    'references.change_path.refusal.missing_row', 'references.change_path.refusal.empty_path',
    'references.change_path.refusal.control_path', 'references.change_path.refusal.unquotable_path',
  ];
  for (const key of keys) {
    assert.equal(typeof en[key], 'string', `en missing ${key}`);
    assert.equal(typeof zh[key], 'string', `zh-CN missing ${key}`);
    assert.doesNotMatch(en[key], /autocad|2024/i, key);
    assert.doesNotMatch(zh[key], /autocad|2024/i, key);
  }
  for (const key of [
    'references.action.change_path_name', 'references.change_path.confirm',
    'references.change_path.submitting', 'references.change_path.success',
  ]) {
    assert.match(en[key], /\{name\}/, key);
    assert.match(zh[key], /\{name\}/, key);
  }
  assert.match(en['references.change_path.confirm'], /resolves/i);
  assert.match(en['references.change_path.confirm'], /new source/i);
  assert.match(en['references.change_path.confirm'], /only after that succeeds/i);
  assert.match(en['references.change_path.confirm'], /update/i);
  assert.match(en['references.change_path.confirm'], /failure/i);
  assert.match(en['references.change_path.confirm'], /old path/i);
  assert.match(en['references.change_path.confirm'], /unchanged/i);
  assert.match(en['references.change_path.confirm'], /Undo restores/i);
  assert.match(zh['references.change_path.confirm'], /解析/);
  assert.match(zh['references.change_path.confirm'], /新源/);
  assert.match(zh['references.change_path.confirm'], /成功/);
  assert.match(zh['references.change_path.confirm'], /更新/);
  assert.match(zh['references.change_path.confirm'], /失败/);
  assert.match(zh['references.change_path.confirm'], /原路径/);
  assert.match(zh['references.change_path.confirm'], /保持不变/);
  assert.match(zh['references.change_path.confirm'], /撤销/);
  assert.match(zh['references.change_path.confirm'], /恢复/);
  assert.match(en['references.change_path.new_path_hint'], /quoted/i);
  assert.match(en['references.change_path.new_path_hint'], /case/i);
  assert.match(en['references.change_path.new_path_hint'], /spaces/i);
  assert.match(zh['references.change_path.new_path_hint'], /引号/);
  assert.match(zh['references.change_path.new_path_hint'], /大小写/);
  assert.match(zh['references.change_path.new_path_hint'], /空格/);
  assert.match(en['references.change_path.refusal.empty_path'], /non-empty/i);
  assert.match(en['references.change_path.refusal.control_path'], /control characters/i);
  assert.match(en['references.change_path.refusal.unquotable_path'], /quote/i);
  assert.match(zh['references.change_path.refusal.empty_path'], /非空/);
  assert.match(zh['references.change_path.refusal.control_path'], /控制字符/);
  assert.match(zh['references.change_path.refusal.unquotable_path'], /双引号/);

  for (const key of [
    'references.actions.note', 'classicxref.subtitle', 'classicxref.refusal.note',
  ]) {
    assert.match(en[key], /Change Path/, key);
    assert.match(zh[key], /更改路径/, key);
    assert.match(en[key], /-XREF PATH/, key);
    assert.match(zh[key], /-XREF PATH/, key);
    assert.doesNotMatch(en[key], /not wired/i, key);
    assert.doesNotMatch(zh[key], /尚未接入/, key);
    assert.doesNotMatch(en[key], /autocad|2024/i, key);
    assert.doesNotMatch(zh[key], /autocad|2024/i, key);
  }
  for (const key of [
    'draw.kind.xref.hint', 'draw.kind.dashxref.hint',
    'draw.kind.externalreferences.hint', 'draw.kind.classicxref.hint',
  ]) {
    assert.match(en[key], /-XREF PATH/, key);
    assert.match(zh[key], /-XREF PATH/, key);
    assert.doesNotMatch(en[key], /change path is not wired/i, key);
    assert.doesNotMatch(zh[key], /更改路径尚未接入/, key);
    assert.doesNotMatch(en[key], /autocad|2024/i, key);
    assert.doesNotMatch(zh[key], /autocad|2024/i, key);
  }
});
