// Concept Tags panel stale-async guard contract (round 214).
//
// The panel resets its local drafts on a document switch, but a store write
// started against the previous drawing may still settle afterwards. The guard
// compares the current document identity with the one captured when the async
// handler started, so a late acknowledgement, error or close never touches the
// new drawing's form, colour draft or panel-owned refs. The store write itself
// still runs; this file pins only the panel-side stale-result handling.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readModule } from './helpers.ts';

function stripComments(source: string): string {
  return source
    .replace(/\/\*[\s\S]*?\*\//g, '')
    .replace(/^\s*\/\/.*$/gm, '');
}

function sliceBetween(source: string, startNeedle: string, endNeedle: string): string {
  const start = source.indexOf(startNeedle);
  assert.ok(start >= 0, `missing ${startNeedle}`);
  const end = source.indexOf(endNeedle, start + startNeedle.length);
  assert.ok(end > start, `missing ${endNeedle} after ${startNeedle}`);
  return source.slice(start, end);
}

test('the document ref is declared and synced once before the reset effect, early return and async handlers', async () => {
  const source = stripComments(await readModule('domains/concept/ConceptTagsPanel.tsx'));

  assert.match(source,
    /^import React, \{ useEffect, useRef, useState, useSyncExternalStore \} from 'react';$/m,
    'the existing React import already carries useRef');
  assert.equal((source.match(/\buseRef[<(]/g) ?? []).length, 7,
    'six original refs plus the document identity guard');
  assert.equal((source.match(/\buseState[<(]/g) ?? []).length, 3,
    'no new local state is introduced');
  assert.equal((source.match(/\buseEffect\(/g) ?? []).length, 4,
    'the four existing effects keep their count');

  const refAt = source.indexOf('const documentRef = useRef<string | null>(documentLabel);');
  const syncAt = source.indexOf('documentRef.current = documentLabel;');
  assert.ok(refAt > 0 && syncAt > refAt, 'the document ref is created and synced');
  assert.equal((source.match(/\bconst documentRef = useRef<string \| null>\(documentLabel\);/g) ?? []).length, 1,
    'one document identity ref');
  assert.equal((source.match(/\bdocumentRef\.current = documentLabel;/g) ?? []).length, 1,
    'the document ref is synced at render level exactly once');

  const resetBodyAt = source.indexOf('setForm(EMPTY_CONCEPT_TAGS_FORM);');
  assert.ok(resetBodyAt > 0, 'the reset effect still clears the form');
  const resetStart = source.lastIndexOf('useEffect(() => {', resetBodyAt);
  const resetEnd = source.indexOf('}, [documentLabel]);', resetBodyAt);
  assert.ok(resetStart > 0 && resetEnd > resetBodyAt, 'the reset effect exists');
  assert.match(source,
    /useEffect\(\(\) => \{\s*setForm\(EMPTY_CONCEPT_TAGS_FORM\);\s*setColorDraft\(null\);\s*setQuery\(''\);\s*\}, \[documentLabel\]\);/,
    'the reset keeps clearing form, colour draft and query');

  const earlyAt = source.indexOf('if (documentLabel === null) {');
  const linetypeAt = source.indexOf('const submitLinetype = async');
  assert.ok(earlyAt > resetStart, 'the reset precedes the no-document early return');
  assert.ok(linetypeAt > earlyAt, 'the async handlers come after the early return');
  assert.ok(syncAt < resetStart, 'the sync is not inside the reset effect');
  assert.ok(syncAt < earlyAt, 'the sync precedes the no-document early return');
  assert.ok(syncAt < linetypeAt, 'the sync precedes the async handlers');
  assert.ok(!source.slice(resetStart, resetEnd).includes('documentRef'),
    'the reset effect does not read or write the guard');

  const capture = 'const documentAtStart = documentRef.current;';
  const guard = 'if (documentRef.current !== documentAtStart) return;';
  assert.equal((source.match(/\bconst documentAtStart = documentRef\.current;/g) ?? []).length, 5,
    'each of the five async handlers captures its starting document');
  assert.equal((source.match(/\bif \(documentRef\.current !== documentAtStart\) return;/g) ?? []).length, 5,
    'each of the five async handlers guards its post-await continuation');
});

test('late tag write acknowledgements from an earlier document never touch local drafts or errors', async () => {
  const source = stripComments(await readModule('domains/concept/ConceptTagsPanel.tsx'));
  const capture = 'const documentAtStart = documentRef.current;';
  const guard = 'if (documentRef.current !== documentAtStart) return;';

  // Linetype: capture at the handler top, await the real property write and
  // guard before the finally release. The form/colour state writes are absent;
  // only the panel-owned in-flight ref is released.
  const linetype = sliceBetween(source,
    'const submitLinetype = async', 'const submitCreate = async');
  assert.match(linetype,
    /const submitLinetype = async \(layer: LayerRow, field: ConceptTagLinetypeField, value: string\) => \{\s*const documentAtStart = documentRef\.current;/,
    'linetype captures the starting document at the top of the async handler');
  const linetypeAwait = linetype.indexOf(
    "await store.setProperty(plan.layer, 'linetype', plan.value);");
  const linetypeGuard = linetype.indexOf(guard);
  assert.ok(linetypeAwait > 0, 'linetype still awaits the real property write');
  assert.ok(linetypeGuard > linetypeAwait, 'linetype checks the document after await');
  assert.ok(linetypeGuard < linetype.indexOf('applyingLinetype.current = false;', linetypeGuard),
    'the stale guard still releases the in-flight linetype ref');
  assert.equal(linetype.split(capture).length - 1, 1, 'one linetype capture');
  assert.equal(linetype.split(guard).length - 1, 1, 'one linetype guard');
  assert.ok(!linetype.includes('setForm'), 'linetype never writes the form');

  // Create: capture at the top, guard after the store create and before the
  // success clear. Local validation and the pre-await error clear are unchanged.
  const create = sliceBetween(source, 'const submitCreate = async', 'const submitRename = async');
  assert.match(create,
    /const submitCreate = async \(\) => \{\s*const documentAtStart = documentRef\.current;/,
    'create captures the starting document at the top of the async handler');
  const createAwait = create.indexOf('const ack = await store.createLayer(name);');
  const createGuard = create.indexOf(guard);
  const createSuccess = create.indexOf(
    "if (ack.kind === 'ok') setForm(previous => conceptTagsClearCreate(previous));");
  assert.ok(createAwait > 0, 'create still awaits the real store write');
  assert.ok(createGuard > createAwait, 'create checks the document after await');
  assert.ok(createSuccess > createGuard, 'the success clear follows the guard');
  assert.equal(create.split(capture).length - 1, 1, 'one create capture');
  assert.equal(create.split(guard).length - 1, 1, 'one create guard');
  assert.ok(create.includes('const problem = conceptTagNameProblem(name);'),
    'local create validation is unchanged');
  assert.ok(create.includes(
    'setForm(previous => conceptTagsDraftError(previous, conceptTagNameErrorKey(problem)));'),
    'the local name refusal is still shown for the current document');
  assert.ok(create.includes('setForm(previous => conceptTagsDraftError(previous, null));'),
    'the pre-await error clear is unchanged');

  // Rename: capture at the top, guard after the store rename and before the
  // success end-rename. The unchanged-name and local-refusal paths stay.
  const rename = sliceBetween(source, 'const submitRename = async', 'const renameFieldKeyDown =');
  assert.match(rename,
    /const submitRename = async \(\) => \{\s*const documentAtStart = documentRef\.current;/,
    'rename captures the starting document at the top of the async handler');
  const renameAwait = rename.indexOf('const ack = await store.renameLayer(rename.layer, name);');
  const renameGuard = rename.indexOf(guard);
  const renameSuccess = rename.indexOf(
    "if (ack.kind === 'ok') setForm(previous => conceptTagsEndRename(previous));");
  assert.ok(renameAwait > 0, 'rename still awaits the real store write');
  assert.ok(renameGuard > renameAwait, 'rename checks the document after await');
  assert.ok(renameSuccess > renameGuard, 'the success end-rename follows the guard');
  assert.equal(rename.split(capture).length - 1, 1, 'one rename capture');
  assert.equal(rename.split(guard).length - 1, 1, 'one rename guard');
  assert.ok(rename.includes('if (name === rename.layer) {'),
    'the unchanged-name shortcut is unchanged');
  assert.ok(rename.includes(
    'setForm(previous => conceptTagsDraftError(previous, conceptTagNameErrorKey(problem)));'),
    'the local rename refusal is still shown for the current document');
  assert.ok(rename.includes('if (ack.kind === \'ok\') setForm(previous => conceptTagsEndRename(previous));'),
    'same-document rename success still closes the editor once');

  // Delete: capture at the top, guard after the store delete and before the
  // confirmation close; a same-document busy refusal still keeps it open.
  const remove = sliceBetween(source, 'const confirmRemove = async', 'const makeCurrent =');
  assert.match(remove,
    /const confirmRemove = async \(name: string\) => \{\s*const documentAtStart = documentRef\.current;/,
    'delete captures the starting document at the top of the async handler');
  const removeAwait = remove.indexOf('const ack = await store.deleteLayer(name);');
  const removeGuard = remove.indexOf(guard);
  const removeClose = remove.indexOf(
    "if (ack.kind !== 'busy') setForm(previous => conceptTagsCancelRemove(previous));");
  assert.ok(removeAwait > 0, 'delete still awaits the real store write');
  assert.ok(removeGuard > removeAwait, 'delete checks the document after await');
  assert.ok(removeClose > removeGuard, 'the confirmation close follows the guard');
  assert.equal(remove.split(capture).length - 1, 1, 'one delete capture');
  assert.equal(remove.split(guard).length - 1, 1, 'one delete guard');
  assert.ok(remove.includes('if (ack.kind !== \'busy\')'),
    'the same-document busy refusal still keeps the confirmation open');

  // Colour: capture at the top, guard after the real property write and before
  // every post-await draft write (close and failure). The local invalid/noop
  // validation and pre-await error clear stay synchronous for the current doc.
  const color = sliceBetween(source, 'const submitColor = async', 'const closeColorEditor =');
  assert.match(color,
    /const submitColor = async \(\) => \{\s*const documentAtStart = documentRef\.current;/,
    'colour captures the starting document at the top of the async handler');
  const colorAwait = color.indexOf(
    "const ack = await store.setProperty(plan.layer, 'color', plan.value);");
  const colorGuard = color.indexOf(guard);
  const colorClose = color.indexOf(
    'setColorDraft(previous => previous !== null && previous.layer === target ? null : previous);');
  const colorFailure = color.indexOf(
    "conceptTagsColorDraftError(previous, 'concept.tags.color_apply_failed')");
  assert.ok(colorAwait > 0, 'colour still awaits the real property write');
  assert.ok(colorGuard > colorAwait, 'colour checks the document after await');
  assert.ok(colorClose > colorGuard, 'the success close follows the guard');
  assert.ok(colorFailure > colorGuard, 'the async failure write follows the guard');
  assert.ok(colorGuard < color.indexOf('applyingColor.current = false;', colorGuard),
    'the stale guard still releases the in-flight colour ref');
  assert.equal(color.split(capture).length - 1, 1, 'one colour capture');
  assert.equal(color.split(guard).length - 1, 1, 'one colour guard');
  assert.ok(color.includes("if (plan.kind === 'invalid') {"),
    'local colour validation is unchanged');
  assert.ok(color.includes('conceptTagsColorDraftError(previous, errorKey)'),
    'the local colour refusal is still shown for the current document');
  assert.ok(color.includes("if (plan.kind === 'noop') return;"),
    'the noop colour plan still sends nothing');
  assert.ok(color.includes('setColorDraft(previous => previous === null'),
    'the pre-await colour error clear is unchanged');
});

test('the stale guard introduces no cancellation, IPC, storage or extra store write', async () => {
  const source = stripComments(await readModule('domains/concept/ConceptTagsPanel.tsx'));

  for (const forbidden of [
    'AbortController', 'AbortSignal', 'fetch(', 'localStorage', 'sessionStorage',
    'queueCadCommand', 'addEventListener', 'window.confirm',
  ]) {
    assert.equal(source.includes(forbidden), false, `panel must not contain ${forbidden}`);
  }
  assert.ok(!/\binvoke\s*\(/.test(source), 'the panel still only passes invoke to createLayersStore');
  assert.equal(source.split('createLayersStore(invoke)').length - 1, 1,
    'the panel keeps its one own store');

  // Every real store write keeps its count: the guard returns after the store
  // call, it never cancels the host write or duplicates it.
  assert.equal(source.split('store.createLayer').length - 1, 1, 'the create write only');
  assert.equal(source.split('store.renameLayer').length - 1, 1, 'the rename write only');
  assert.equal(source.split('store.deleteLayer').length - 1, 1, 'the confirmed delete only');
  assert.equal(source.split('store.setProperty').length - 1, 2, 'colour and linetype writes only');
  assert.equal(source.split('store.setActive').length - 1, 1, 'the current-tag write only');
  assert.equal(source.split('store.setVisible').length - 1, 1, 'the visibility write only');
  assert.equal(source.split('store.load').length - 1, 1, 'the effect-triggered read only');

  // The same-document paths still run after the guard and stay in order.
  assert.ok(source.indexOf('const ack = await store.deleteLayer(name);')
    < source.indexOf("if (ack.kind !== 'busy') setForm(previous => conceptTagsCancelRemove(previous));"));
  assert.ok(source.indexOf('const ack = await store.renameLayer(rename.layer, name);')
    < source.indexOf("if (ack.kind === 'ok') setForm(previous => conceptTagsEndRename(previous));"));
  assert.ok(source.indexOf('const ack = await store.createLayer(name);')
    < source.indexOf("if (ack.kind === 'ok') setForm(previous => conceptTagsClearCreate(previous));"));
});
