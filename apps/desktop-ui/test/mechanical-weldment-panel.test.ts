// The mechanical Weldment tray panel (round 103; profile list read in round 106;
// CSV cut-list export entry in round 107; two-step inline row delete in round
// 108; inline row rename entry in round 113).
//
// Seven already-typed host command families share one chrome-local tray panel:
// `STRUCTURALMEMBER <size>`, `ENDCAP <thickness>`, `GUSSET <height> <thickness>`,
// `WELDBEAD <leg> <length>`, `ENDTRIM <angle>`,
// `WELDPROFILE ADD|RENAME|DELETE` and the read-only `WELDCUTLISTEXPORT
// <path.csv>` export. The pure builders stay in `weldment.ts`; the panel owns
// the fields and sends the line on the one `cad_command` funnel.
// The host validates the document, the current selection and the numeric
// ranges, and its refusal is shown verbatim. The profile section lists the
// document's real catalog read from `cad_status.weldProfiles[]` (the round-106
// status read), selecting a row only pre-fills the rename/delete fields, each
// row carries an inline rename entry that pre-fills the current name, clears
// the new name, focuses the new-name input and dispatches nothing, and each
// row carries a two-step inline delete that dispatches only on the second
// click. No model result is fabricated.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { readCatalog, readModule } from './helpers.ts';
import { createTranslator } from '../src/i18n.ts';
import { parseCadStatus } from '../src/cad/cad-status.ts';
import { weldProfilesOf } from '../src/cad/cad-status-shape.ts';
import {
  endCapCommand,
  endTrimCommand,
  gussetCommand,
  structuralMemberCommand,
  weldBeadCommand,
  weldCutListExportCommand,
  weldProfileAddCommand,
  weldProfileDeleteCommand,
  weldProfileRenameCommand,
  weldProfileSummary,
  weldmentPanelInvalidKey,
} from '../src/domains/mechanical/weldment.ts';
import { MECHANICAL_TRAY } from '../src/domains/mechanical/tray.ts';
import { MECHANICAL_RIBBON_TABS } from '../src/domains/mechanical/ribbon.ts';
import { SHELL_ACTIONS } from '../src/ribbon/actions.ts';
import {
  MECHANICAL_HELP_ENTRIES,
  mechanicalHelpEntryFor,
} from '../src/domains/mechanical/mechanical-help.ts';
import { items, physicalLines } from "./structural-member.ts";

test('the panel lists real profiles with an empty state and selects a row by pre-filling the name fields', async () => {
  const source = await readModule('domains/mechanical/WeldmentPanel.tsx');
  assert.ok(source.includes('{hasDocument ? ('));
  assert.ok(source.includes('profiles.length === 0 ? ('));
  assert.ok(source.includes("{t('weldment.panel.profile.empty')}"));
  assert.ok(source.includes("{t('weldment.panel.profile.list_label')}"));
  assert.ok(source.includes("{t('weldment.panel.profile.select')}"));
  assert.ok(source.includes("{t('weldment.panel.profile.select_hint')}"));
  assert.ok(source.includes('const selectProfile = (name: string) => {'));
  assert.ok(source.includes('setRenameFrom(name);'));
  assert.ok(source.includes('setDeleteName(name);'));
  assert.ok(source.includes('onClick={() => selectProfile(profile.name)}'));
  const selectAt = source.indexOf('const selectProfile =');
  const runAt = source.indexOf('const run = async');
  assert.ok(selectAt > 0 && runAt > selectAt);
  assert.equal(
    source.slice(selectAt, runAt).includes('invoke('),
    false,
    'selecting a row only pre-fills local fields and dispatches nothing',
  );
  const listAt = source.indexOf('<ul className="weldment-panel__profile-list">');
  const addAt = source.indexOf("{t('weldment.panel.profile.add')}");
  assert.ok(listAt > 0 && addAt > listAt, 'the profile list precedes the add form');
  assert.equal((source.match(/invoke\(/g) ?? []).length, 1, 'selection adds no IPC funnel');
  assert.ok(source.includes('role="alert"'));
  assert.equal((source.match(/disabled=\{locked\}/g) ?? []).length, 7, 'seven disabled sections');
});

test('each profile row arms a pending delete first and dispatches only on confirm', async () => {
  const source = await readModule('domains/mechanical/WeldmentPanel.tsx');
  assert.ok(
    source.includes('const [pendingDelete, setPendingDelete] = useState<string | null>(null);'),
    'the pending row starts empty so no row is pre-armed',
  );
  assert.ok(
    source.includes('pendingDelete === profile.name ? ('),
    'only the armed row renders the confirm pair',
  );
  assert.equal(
    source.split('onClick={() => setPendingDelete(profile.name)}').length - 1,
    1,
    'the first click only arms the row',
  );
  const armAt = source.indexOf('onClick={() => setPendingDelete(profile.name)}');
  const armBlock = source.slice(
    source.lastIndexOf('<button', armAt),
    source.indexOf('</button>', armAt),
  );
  assert.equal(armBlock.includes('run('), false, 'arming the row dispatches no command');
  assert.equal(armBlock.includes('invoke('), false, 'arming the row makes no IPC');
  assert.ok(
    source.includes("void run(weldProfileDeleteCommand(profile.name), weldmentPanelInvalidKey('profileName'));"),
    'confirmation dispatches the real WELDPROFILE DELETE line on the one funnel',
  );
  const armedAt = source.indexOf('pendingDelete === profile.name');
  const confirmAt = source.indexOf("{t('weldment.panel.profile.delete_confirm')}", armedAt);
  assert.ok(armedAt > 0 && confirmAt > armedAt);
  const confirmBlock = source.slice(
    source.lastIndexOf('<button', confirmAt),
    source.indexOf('</button>', confirmAt),
  );
  assert.ok(confirmBlock.includes('setPendingDelete(null);'), 'confirm clears the armed row immediately');
  assert.ok(
    confirmBlock.includes("void run(weldProfileDeleteCommand(profile.name), weldmentPanelInvalidKey('profileName'));"),
    'confirm goes through the shared run funnel',
  );
  const cancelAt = source.indexOf("{t('weldment.panel.profile.delete_cancel')}", armedAt);
  assert.ok(cancelAt > armedAt);
  const cancelBlock = source.slice(
    source.lastIndexOf('<button', cancelAt),
    source.indexOf('</button>', cancelAt),
  );
  assert.ok(cancelBlock.includes('onClick={() => setPendingDelete(null)}'));
  assert.equal(cancelBlock.includes('run('), false, 'cancelling dispatches nothing');
  assert.equal(cancelBlock.includes('invoke('), false, 'cancelling makes no IPC');

  assert.ok(source.includes("{t('weldment.panel.profile.delete_row')}"));
  assert.ok(source.includes("{t('weldment.panel.profile.delete_confirm')}"));
  assert.ok(source.includes("{t('weldment.panel.profile.delete_cancel')}"));
  assert.ok(source.includes("aria-label={`${t('weldment.panel.profile.delete_row')} ${profile.name}`}"));
  assert.ok(source.includes("aria-label={`${t('weldment.panel.profile.delete_confirm')} ${profile.name}`}"));
  assert.ok(source.includes("aria-label={`${t('weldment.panel.profile.delete_cancel')} ${profile.name}`}"));

  assert.equal(
    source.match(/setPendingDelete\(null\)/g)?.length ?? 0,
    4,
    'select, begin rename, confirm and cancel each clear the armed row',
  );
  const selectAt = source.indexOf('const selectProfile =');
  const runAt = source.indexOf('const run = async');
  assert.ok(selectAt > 0 && runAt > selectAt);
  assert.ok(
    source.slice(selectAt, runAt).includes('setPendingDelete(null);'),
    'selecting a row clears any armed delete',
  );

  assert.doesNotMatch(
    source,
    /window\.confirm|\bconfirm\(|\bsetTimeout\b|\bsetInterval\b/,
    'no modal dialog or timer confirms the delete',
  );
  assert.equal((source.match(/invoke\(/g) ?? []).length, 1, 'the inline delete reuses the one cad_command funnel');
  assert.match(source, /role="alert"/);
  assert.doesNotMatch(source, /localStorage|sessionStorage|indexedDB|@tauri-apps/);
});

test('each profile row offers an inline rename entry that pre-fills the current name, clears the new name and focuses it', async () => {
  const source = await readModule('domains/mechanical/WeldmentPanel.tsx');
  assert.ok(source.includes("import React, { useRef, useState } from 'react';"));
  assert.ok(source.includes('const renameToRef = useRef<HTMLInputElement | null>(null);'));
  assert.ok(source.includes('const beginRenameRow = (name: string) => {'));
  const beginAt = source.indexOf('const beginRenameRow =');
  const runAt = source.indexOf('const run = async');
  assert.ok(beginAt > 0 && runAt > beginAt, 'beginRenameRow precedes the command funnel');
  const beginBlock = source.slice(beginAt, runAt);
  for (const line of [
    'setRenameFrom(name);',
    "setRenameTo('');",
    "setError('');",
    'setPendingDelete(null);',
    'renameToRef.current?.focus();',
  ]) {
    assert.ok(beginBlock.includes(line), `beginRenameRow missing ${line}`);
  }
  assert.equal(beginBlock.includes('selectProfile('), false, 'rename entry does not reuse selectProfile');
  assert.equal(beginBlock.includes('setDeleteName('), false, 'rename entry leaves the delete name alone');
  assert.equal(beginBlock.includes('invoke('), false, 'rename entry dispatches no command');
  assert.equal(beginBlock.includes('run('), false, 'rename entry never enters the command funnel');
  assert.equal(beginBlock.includes('weldProfileRenameCommand('), false, 'the rename line is not built on click');

  const selectAt = source.indexOf('onClick={() => selectProfile(profile.name)}');
  const renameAt = source.indexOf('onClick={() => beginRenameRow(profile.name)}');
  const deleteAt = source.indexOf("aria-label={`${t('weldment.panel.profile.delete_row')} ${profile.name}`}");
  assert.ok(selectAt > 0 && renameAt > selectAt && deleteAt > renameAt,
    'row action order: select, rename, delete');
  assert.ok(source.includes('className="assembly-mates__apply-button weldment-panel__profile-rename"'));
  assert.ok(source.includes("aria-label={`${t('weldment.panel.profile.rename_row')} ${profile.name}`}"));
  assert.ok(source.includes("{t('weldment.panel.profile.rename_row')}"));

  assert.equal(
    source.split('ref={renameToRef}').length - 1,
    1,
    'the focus ref is bound to exactly one input',
  );
  const renameToAt = source.indexOf('value={renameTo}');
  assert.ok(renameToAt > 0);
  const renameInput = source.slice(source.lastIndexOf('<input', renameToAt), source.indexOf('/>', renameToAt));
  assert.ok(
    renameInput.includes('ref={renameToRef}'),
    'the focus ref sits on the new-name input, not another field',
  );

  assert.equal((source.match(/disabled=\{locked\}/g) ?? []).length, 7,
    'the row rename button inherits the fieldset lock without its own disabled prop');
  assert.equal((source.match(/invoke\(/g) ?? []).length, 1, 'the inline rename adds no IPC funnel');
});

test('the weldment panel copy is bilingual, complete and adds no Help Center hint text', async () => {
  const en = await readCatalog('en') as Record<string, string>;
  const zh = await readCatalog('zh-CN') as Record<string, string>;
  assert.deepEqual(Object.keys(en).sort(), Object.keys(zh).sort());
  const sources = await Promise.all([
    readModule('domains/mechanical/WeldmentPanel.tsx'),
    readModule('domains/mechanical/weldment.ts'),
    readModule('domains/mechanical/tray.ts'),
    readModule('domains/mechanical/ribbon.ts'),
  ]);
  const referenced = new Set<string>();
  for (const text of sources) {
    for (const match of text.matchAll(/weldment\.panel\.[a-z0-9_.]+/g)) referenced.add(match[0]);
  }
  referenced.add('weldment.item.tab');
  const catalogPanelKeys = Object.keys(en).filter(key => key.startsWith('weldment.panel.'));
  assert.deepEqual(
    [...catalogPanelKeys].sort(),
    [...referenced].filter(key => key.startsWith('weldment.panel.')).sort(),
    'every panel key is used and every used panel key exists',
  );
  for (const key of referenced) {
    assert.equal(typeof en[key], 'string', `en missing ${key}`);
    assert.equal(typeof zh[key], 'string', `zh-CN missing ${key}`);
    assert.ok(en[key].trim().length > 0, `${key} en is empty`);
    assert.ok(zh[key].trim().length > 0, `${key} zh-CN is empty`);
    assert.notEqual(en[key], key);
    assert.notEqual(zh[key], key);
    assert.doesNotMatch(en[key], /[\u3400-\u9fff\uf900-\ufaff]/, `${key} en has CJK`);
  }
  assert.equal(en['weldment.item.tab'], 'Weldment');
  assert.equal(zh['weldment.item.tab'], '焊件');
  assert.equal(en['weldment.panel.title'], 'Weldment');
  assert.equal(zh['weldment.panel.title'], '焊件');
  assert.equal(en['weldment.item.tab.hint'], undefined, 'no hint text keeps the Help Center candidate-only');
  for (const section of ['member', 'endcap', 'gusset', 'weld', 'trim']) {
    assert.match(en[`weldment.panel.${section}.hint`], /Select/);
    assert.match(zh[`weldment.panel.${section}.hint`], /请先选择/);
  }
  assert.match(en['weldment.panel.profile.hint'], /lists the profiles defined/i);
  assert.match(en['weldment.panel.profile.hint'], /document status/i);
  assert.match(en['weldment.panel.profile.hint'], /Select, Rename and Delete/);
  assert.doesNotMatch(en['weldment.panel.profile.hint'], /does not list existing profiles/i);
  assert.match(zh['weldment.panel.profile.hint'], /列出本文档已定义的型材/);
  assert.match(zh['weldment.panel.profile.hint'], /选择、重命名、删除/);
  assert.doesNotMatch(zh['weldment.panel.profile.hint'], /不列出已有型材/);
  assert.equal(en['weldment.panel.profile.list_label'], 'Defined profiles');
  assert.equal(zh['weldment.panel.profile.list_label'], '已定义的型材');
  assert.equal(en['weldment.panel.profile.empty'], 'No profiles are defined yet.');
  assert.equal(zh['weldment.panel.profile.empty'], '还没有定义型材。');
  assert.equal(en['weldment.panel.profile.select'], 'Select');
  assert.equal(zh['weldment.panel.profile.select'], '选择');
  assert.equal(en['weldment.panel.profile.rename_row'], 'Rename');
  assert.equal(zh['weldment.panel.profile.rename_row'], '重命名');
  assert.match(en['weldment.panel.profile.select_hint'], /fills its name/i);
  assert.match(en['weldment.panel.profile.select_hint'], /Rename button/);
  assert.match(zh['weldment.panel.profile.select_hint'], /填入下方/);
  assert.match(zh['weldment.panel.profile.select_hint'], /行内“重命名”/);
  assert.equal(en['weldment.panel.profile.delete_row'], 'Delete');
  assert.equal(zh['weldment.panel.profile.delete_row'], '删除');
  assert.equal(en['weldment.panel.profile.delete_confirm'], 'Confirm delete');
  assert.equal(zh['weldment.panel.profile.delete_confirm'], '确认删除');
  assert.equal(en['weldment.panel.profile.delete_cancel'], 'Cancel');
  assert.equal(zh['weldment.panel.profile.delete_cancel'], '取消');
  assert.equal(en['weldment.panel.profile.summary.rect'], '{kind} {width}×{height}');
  assert.equal(zh['weldment.panel.profile.summary.rect'], '{kind} {width}×{height}');
  assert.equal(en['weldment.panel.profile.summary.tube'], '{kind} {size}×{size}×{wall}');
  assert.equal(zh['weldment.panel.profile.summary.tube'], '{kind} {size}×{size}×{wall}');
  assert.equal(en['weldment.panel.cutexport.heading'], 'Export cut list (CSV)');
  assert.equal(zh['weldment.panel.cutexport.heading'], '导出切割清单（CSV）');
  assert.equal(en['weldment.panel.cutexport.apply'], 'Export cut list');
  assert.equal(zh['weldment.panel.cutexport.apply'], '导出切割清单');
  assert.equal(en['weldment.panel.cutexport.path'], 'CSV destination');
  assert.equal(zh['weldment.panel.cutexport.path'], 'CSV 目标路径');
  assert.equal(en['weldment.panel.cutexport.placeholder'], '/tmp/cutlist.csv');
  assert.equal(zh['weldment.panel.cutexport.placeholder'], '/tmp/cutlist.csv');
  assert.match(en['weldment.panel.cutexport.invalid'], /ending in \.csv/);
  assert.match(zh['weldment.panel.cutexport.invalid'], /以 \.csv 结尾/);
  assert.match(en['weldment.panel.cutexport.hint'], /WELDCUTLISTEXPORT <path\.csv>/);
  assert.match(zh['weldment.panel.cutexport.hint'], /WELDCUTLISTEXPORT <路径\.csv>/);
});

test('the weldment panel files and touched contracts stay under the 1000-line ceiling', async () => {
  for (const file of [
    'domains/mechanical/weldment.ts',
    'domains/mechanical/WeldmentPanel.tsx',
    'domains/mechanical/mechanical-weldment-panel.css',
    'domains/mechanical/tray.ts',
    'domains/mechanical/ribbon.ts',
    'domains/ui/slots.ts',
    'domains/ui/tray-body.tsx',
    'domains/ui/registry.ts',
    'chrome/panel-actions.ts',
    'ribbon/actions.ts',
  ]) {
    const source = await readModule(file);
    assert.ok(physicalLines(source) <= 1000, `${file} has ${physicalLines(source)} lines`);
  }
  for (const file of [
    'mechanical-weldment-panel.test.ts', 'mechanical-help-center.test.ts',
    'mechanical-help-simplified.test.ts', 'mechanical-simplified-commandmanager.test.ts',
    'mechanical-domain.test.ts',
  ]) {
    const source = await readFile(new URL(`./${file}`, import.meta.url), 'utf8');
    assert.ok(physicalLines(source) <= 1000, `${file} has ${physicalLines(source)} lines`);
  }
});
