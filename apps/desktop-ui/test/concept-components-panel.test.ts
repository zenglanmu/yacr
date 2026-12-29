// The concept Components tray panel: the search/filter and action-gating
// helpers, the command wiring that keeps every action on the existing path, the
// measured stylesheet values and the bilingual copy.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';

import {
  COMPONENT_LIST_LIMIT,
  componentActionGates,
  componentDefineCommand,
  componentExplodeCommand,
  componentInsertCommand,
  componentMakeUniqueCommand,
  componentMonogram,
  componentNameMatches,
  componentPanelRows,
  componentReplaceCommand,
  componentRowInsertCommand,
} from '../src/domains/concept/components.ts';
import { admitCommandText, setCommandCatalog } from '../src/commands/commands.ts';
import { HOST_NAMES, readCatalog, readModule } from './helpers.ts';
import { BLOCKS, FIXTURE, LOADED, stripComments } from "./search-filters.ts";

test('late component action failures from an earlier document are ignored', async () => {
  const source = stripComments(await readModule('domains/concept/ComponentsPanel.tsx'));

  // The only new hook is the document identity ref; the reset effect and the
  // five state slots keep their counts.
  assert.match(source, /^import React, \{ useEffect, useMemo, useRef, useState \} from 'react';$/m);
  assert.equal((source.match(/\buseRef[<(]/g) ?? []).length, 1,
    'the document identity guard is the only ref');
  assert.equal((source.match(/\buseEffect\(/g) ?? []).length, 1,
    'the reset remains the only effect');
  assert.equal((source.match(/\buseState[<(]/g) ?? []).length, 5,
    'no new local state is introduced');

  // The ref is created and synced on every render before the reset effect,
  // every async handler and the no-document early return.
  const refAt = source.indexOf('const documentRef = useRef<string | null>(documentLabel);');
  const syncAt = source.indexOf('documentRef.current = documentLabel;');
  assert.ok(refAt > 0 && syncAt > refAt, 'the document ref is created and synced');
  assert.equal((source.match(/\bdocumentRef\.current = documentLabel;/g) ?? []).length, 1,
    'the document ref is synced at render level');
  const resetEnd = source.indexOf('}, [documentLabel]);');
  assert.ok(resetEnd > 0, 'the reset effect exists');
  const resetStart = source.lastIndexOf('useEffect(() => {', resetEnd);
  const earlyAt = source.indexOf('if (documentLabel === null) {');
  assert.ok(resetStart > 0 && earlyAt > resetStart, 'the reset precedes the early return');
  assert.ok(syncAt < resetStart, 'the sync is not inside the reset effect');
  assert.ok(syncAt < earlyAt, 'the sync precedes the no-document early return');
  assert.ok(syncAt < source.indexOf('const insertComponent ='),
    'the sync precedes the async handlers');
  assert.ok(!source.slice(resetStart, resetEnd).includes('documentRef'),
    'the reset effect does not read or write the guard');

  const capture = 'const documentAtStart = documentRef.current;';
  const guard = 'if (documentRef.current !== documentAtStart) return;';
  assert.equal((source.match(/\bconst documentAtStart = documentRef\.current;/g) ?? []).length, 3,
    'each of the three async handlers captures its starting document');
  assert.equal((source.match(/\bif \(documentRef\.current !== documentAtStart\) return;/g) ?? []).length, 4,
    'insert and explode guard their rejection; replace guards after await and in catch');

  // Insert: capture after the gate and before the submit; the rejection
  // callback opens with the guard, so a stale rejection never writes the error.
  const insertStart = source.indexOf('const insertComponent =');
  const explodeStart = source.indexOf('const explodeSelected =', insertStart);
  assert.ok(insertStart >= 0 && explodeStart > insertStart, 'insert handler slice exists');
  const insert = source.slice(insertStart, explodeStart);
  const insertCapture = insert.indexOf(capture);
  const insertCall = insert.indexOf('void shell.submitCommand(command).catch((reason: unknown) => {');
  const insertGuard = insert.indexOf(guard);
  const insertErrorWrite = insert.indexOf(
    'setInsertError(reason instanceof Error ? reason.message : String(reason));',
  );
  assert.ok(insertCapture > 0, 'insert captures the document');
  assert.ok(insertCapture < insertCall, 'insert captures before the host call');
  assert.ok(insertGuard > insertCall, 'insert guards inside the rejection callback');
  assert.ok(insertErrorWrite > insertGuard, 'insert error write follows the guard');
  assert.equal(insert.split(capture).length - 1, 1, 'one insert capture');
  assert.equal(insert.split(guard).length - 1, 1, 'one insert guard');
  assert.ok(insertErrorWrite > 0, 'same-document insert errors are still written');
  assert.equal(insert.split(
    'setInsertError(reason instanceof Error ? reason.message : String(reason));',
  ).length - 1, 1, 'insert error write occurs once');
  const afterInsertCatch = insert
    .slice(insertCall + 'void shell.submitCommand(command).catch((reason: unknown) => {'.length)
    .replace(/^\s+/, '');
  assert.ok(afterInsertCatch.startsWith(guard),
    'the insert rejection callback starts with the document guard');
  assert.match(source, /if \(command === null \|\| !gates\.canInsert\) return;/,
    'the insert gate is unchanged');

  // Explode: same capture/callback-guard order, with the original error setter.
  const replaceStart = source.indexOf('const replaceSelected =', explodeStart);
  assert.ok(replaceStart > explodeStart, 'explode handler slice exists');
  const explode = source.slice(explodeStart, replaceStart);
  const explodeCapture = explode.indexOf(capture);
  const explodeCall = explode.indexOf(
    'void shell.submitCommand(componentExplodeCommand()).catch((reason: unknown) => {',
  );
  const explodeGuard = explode.indexOf(guard);
  const explodeErrorWrite = explode.indexOf(
    'setExplodeError(reason instanceof Error ? reason.message : String(reason));',
  );
  assert.ok(explodeCapture > 0, 'explode captures the document');
  assert.ok(explodeCapture < explodeCall, 'explode captures before the host call');
  assert.ok(explodeGuard > explodeCall, 'explode guards inside the rejection callback');
  assert.ok(explodeErrorWrite > explodeGuard, 'explode error write follows the guard');
  assert.equal(explode.split(capture).length - 1, 1, 'one explode capture');
  assert.equal(explode.split(guard).length - 1, 1, 'one explode guard');
  assert.equal(explode.split(
    'setExplodeError(reason instanceof Error ? reason.message : String(reason));',
  ).length - 1, 1, 'same-document explode errors are still written once');
  const afterExplodeCatch = explode
    .slice(explodeCall + 'void shell.submitCommand(componentExplodeCommand()).catch((reason: unknown) => {'.length)
    .replace(/^\s+/, '');
  assert.ok(afterExplodeCatch.startsWith(guard),
    'the explode rejection callback starts with the document guard');
  assert.match(source, /if \(!gates\.canExplode\) return;/,
    'the explode gate is unchanged');

  // Replace: capture at the start of the async handler, return right after the
  // host await when stale, and guard the catch before writing the error.
  const navigateStart = source.indexOf('const navigateRow =', replaceStart);
  assert.ok(navigateStart > replaceStart, 'replace handler slice exists');
  const replace = source.slice(replaceStart, navigateStart);
  assert.match(replace,
    /const replaceSelected = async \(command: string \| null\) => \{\s*const documentAtStart = documentRef\.current;/,
    'replace captures the starting document at the top of the async handler');
  const replaceCapture = replace.indexOf(capture);
  assert.ok(replaceCapture < replace.indexOf("setReplaceError('');"),
    'replace captures before the local clear');
  const awaitAt = replace.indexOf("const answer = await invoke('cad_command', { command });");
  const refusalAt = replace.indexOf('throw new Error(refusalText(answer, command));');
  const staleAfterAwait = replace.indexOf(guard, awaitAt + 1);
  assert.ok(awaitAt > 0, 'replace still awaits the real cad_command');
  assert.ok(staleAfterAwait > awaitAt, 'replace checks the document after await');
  assert.ok(staleAfterAwait < refusalAt, 'a stale answer never throws the refusal');
  const catchAt = replace.indexOf('} catch (reason: unknown) {');
  const staleCatch = replace.indexOf(guard, catchAt + 1);
  const replaceErrorWrite = replace.indexOf(
    'setReplaceError(reason instanceof Error ? reason.message : String(reason));',
  );
  assert.ok(catchAt > awaitAt, 'replace keeps its catch branch');
  assert.ok(staleCatch > catchAt, 'replace checks the document in catch');
  assert.ok(replaceErrorWrite > staleCatch, 'replace error write follows the catch guard');
  const afterReplaceCatch = replace
    .slice(catchAt + '} catch (reason: unknown) {'.length)
    .replace(/^\s+/, '');
  assert.ok(afterReplaceCatch.startsWith(guard),
    'the replace catch starts with the document guard');
  assert.equal(replace.split(capture).length - 1, 1, 'one replace capture');
  assert.equal(replace.split(guard).length - 1, 2, 'replace guards after await and in catch');
  assert.equal(replace.split(
    'setReplaceError(reason instanceof Error ? reason.message : String(reason));',
  ).length - 1, 1, 'same-document replace errors are still written once');
  assert.match(replace, /setReplaceError\(t\('concept\.components\.replace_invalid'\)\);/,
    'the synchronous invalid-name path is unchanged');

  // No new command, IPC, storage or cancellation path is introduced.
  assert.equal((source.match(/invoke\('cad_command'/g) ?? []).length, 1,
    'replace remains the only direct cad_command call');
  assert.equal((source.match(/shell\.submitCommand\(/g) ?? []).length, 2,
    'insert and explode remain the only submissions');
  assert.equal(source.includes('queueCadCommand'), false);
  assert.equal(source.includes('fetch('), false);
  assert.equal(source.includes('localStorage'), false);
  assert.equal(source.includes('sessionStorage'), false);
  assert.equal(source.includes('AbortController'), false);
  assert.equal(source.includes('AbortSignal'), false);
});

test('the Components stylesheet matches the measured reference metrics and colours', async () => {
  const fixture = JSON.parse(await readFile(FIXTURE, 'utf8'));
  const css = await readModule('domains/concept/concept-components.css');
  assert.match(css, /\.concept-tray--default \.concept-tray__body \.concept-components \{/);
  assert.ok(css.includes('margin: -12px -16px -8px;'), 'panel pulls back to the 8px inset');
  assert.ok(css.includes(`min-height: ${fixture.collection.minHeight}px;`));
  assert.ok(css.includes(`width: ${fixture.collection.previewSize}px;`));
  assert.ok(css.includes(`height: ${fixture.collection.previewSize}px;`));
  assert.ok(css.includes(`font-size: ${fixture.collection.nameFontSize}px;`));
  assert.ok(css.includes(`font-size: ${fixture.collection.countFontSize}px;`));
  assert.ok(css.includes(`background: ${fixture.collection.background};`));
  assert.ok(css.includes(`border: 1px solid ${fixture.collection.border};`));
  assert.ok(css.includes(`background: ${fixture.collection.previewBackground};`));
  assert.ok(css.includes(`border: 1px solid ${fixture.collection.previewBorder};`));
  assert.ok(css.includes(`min-height: ${fixture.search.toolbarHeight}px;`));
  assert.ok(css.includes(`height: ${fixture.search.height}px;`));
  assert.ok(css.includes(`width: ${fixture.search.clearSize}px;`));
  assert.ok(css.includes(`background: ${fixture.search.background};`));
  assert.ok(css.includes(`background: ${fixture.search.fieldBackground};`));
  assert.ok(css.includes(`border: 1px solid ${fixture.search.fieldBorder};`));
  assert.ok(css.includes(`caret-color: ${fixture.panel.accent};`));
  assert.ok(css.includes(`min-height: ${fixture.row.minHeight}px;`));
  assert.ok(css.includes(`grid-template-columns: ${fixture.row.thumbSize}px minmax(0, 1fr);`));
  assert.ok(css.includes(`border-bottom: 1px solid ${fixture.row.separator};`));
  assert.ok(css.includes(`background: ${fixture.row.background};`));
  assert.ok(css.includes(`background: ${fixture.row.hover};`));
  assert.match(
    css,
    /\.concept-components__row:focus-visible \{[^}]*outline: 2px solid var\(--focus\);/,
    'an insertable row has a visible keyboard focus ring',
  );
  assert.ok(css.includes(`background: ${fixture.row.thumbBackground};`));
  assert.ok(css.includes(`border: 1px solid ${fixture.row.thumbBorder};`));
  assert.ok(css.includes(`font-size: ${fixture.row.metaFontSize}px;`));
  assert.ok(css.includes(`color: ${fixture.row.text};`));
  assert.ok(css.includes(`color: ${fixture.row.muted};`));
  assert.ok(css.includes(`max-height: ${fixture.list.maxHeight}px;`));
  assert.equal(fixture.list.limit, COMPONENT_LIST_LIMIT);
  assert.ok(css.includes(`min-height: ${fixture.action.minHeight}px;`));
  assert.ok(css.includes(`border: 1px solid ${fixture.action.border};`));
  assert.ok(css.includes(`background: ${fixture.action.background};`));
  assert.ok(css.includes(`background: ${fixture.action.hover};`));
  assert.ok(css.includes(`background: ${fixture.action.active};`));
  assert.ok(css.includes(`background: ${fixture.action.disabledBackground};`));
  assert.ok(css.includes(`color: ${fixture.action.disabledText};`));
  assert.ok(css.includes(`color: ${fixture.action.text};`));
  assert.ok(css.includes(`font-size: ${fixture.action.fontSize}px;`));
  // Comments may name the fixture file; the CSS rules themselves must carry
  // no copied reference image or product name.
  const rules = css.replace(/\/\*[\s\S]*?\*\//g, '');
  assert.doesNotMatch(rules, /url\(|data:image|SketchUp|Trimble/i, 'no copied reference image');
  // The component loads its own stylesheet instead of editing shared regions.
  const source = await readModule('domains/concept/ComponentsPanel.tsx');
  assert.match(source, /import '\.\/concept-components\.css';/);
  assert.match(source, /<Icon name="search" size=\{14\} \/>/);
});

test('the Components copy is bilingual, neutral and free of development wording', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  const zhKeys = Object.keys(zh).filter(key => key.startsWith('concept.components.')).sort();
  const enKeys = Object.keys(en).filter(key => key.startsWith('concept.components.')).sort();
  assert.deepEqual(zhKeys, enKeys);
  assert.ok(zhKeys.length >= 20, 'the panel keeps its existing copy and adds the new keys');

  const devCopy = /SketchUp|Trimble|AutoCAD|SolidWorks|Revit|2026|2027|未建模|尚未实现|not modelled|not modeled|not implemented|\bADR\b|\bcontract\b|\bpending\b|宿主|\bhost\b/i;
  for (const key of zhKeys) {
    assert.equal(typeof zh[key], 'string', `zh missing ${key}`);
    assert.equal(typeof en[key], 'string', `en missing ${key}`);
    assert.ok(zh[key].trim().length > 0, `zh empty ${key}`);
    assert.ok(en[key].trim().length > 0, `en empty ${key}`);
    assert.doesNotMatch(zh[key], devCopy, `zh ${key}`);
    assert.doesNotMatch(en[key], devCopy, `en ${key}`);
  }

  const required = [
    'in_model',
    'search',
    'search_clear',
    'search_empty',
    'count',
    'limit_hint',
    'unnamed',
    'create_group',
    'create_no_selection',
    'make_unique_no_selection',
    'name_required',
    'selection_count',
    'unavailable',
    'explode',
    'explode_hint',
    'explode_no_selection',
    'explode_failed',
    'double_click_hint',
    'insert_failed',
  ];
  for (const suffix of required) {
    const key = `concept.components.${suffix}`;
    assert.equal(typeof zh[key], 'string', `zh missing ${key}`);
    assert.equal(typeof en[key], 'string', `en missing ${key}`);
  }
  for (const key of [
    'concept.components.members',
    'concept.components.count',
    'concept.components.selection_count',
  ]) {
    assert.match(zh[key], /\{count\}/, `zh ${key} placeholder`);
    assert.match(en[key], /\{count\}/, `en ${key} placeholder`);
  }
  assert.match(zh['concept.components.search_empty'], /\{query\}/);
  assert.match(en['concept.components.search_empty'], /\{query\}/);
  assert.match(zh['concept.components.explode_failed'], /\{reason\}/);
  assert.match(en['concept.components.explode_failed'], /\{reason\}/);
  assert.match(zh['concept.components.insert_failed'], /\{reason\}/);
  assert.match(en['concept.components.insert_failed'], /\{reason\}/);
  assert.equal(zh['concept.components.double_click_hint'], '双击插入此组件');
  assert.equal(en['concept.components.double_click_hint'], 'Double-click to insert this component');
  for (const locale of [zh, en]) {
    assert.match(locale['concept.components.limit_hint'], /\{shown\}/);
    assert.match(locale['concept.components.limit_hint'], /\{total\}/);
  }
  assert.equal(zh['concept.components.in_model'], '模型中');
  assert.equal(en['concept.components.in_model'], 'In Model');
  assert.equal(zh['concept.components.unnamed'], '未命名组件');
  assert.equal(en['concept.components.unnamed'], 'Unnamed component');
  // The old development-tone wording is gone from the panel's own keys.
  assert.doesNotMatch(zh['concept.components.replace_invalid'], /无法发送/);
  assert.doesNotMatch(en['concept.components.replace_invalid'], /cannot be sent/i);
  assert.doesNotMatch(zh['concept.components.empty'], /块定义/);
  // The replace explanation keeps the behavior the shared snapshot test reads.
  assert.match(zh['concept.components.replace_hint'], /替换为列表中的其他组件/);
  assert.match(zh['concept.components.replace_hint'], /原有位置与属性保持不变/);
  assert.match(en['concept.components.replace_hint'], /replace it with another component/i);
  assert.match(en['concept.components.replace_hint'], /attributes are kept/i);
});
