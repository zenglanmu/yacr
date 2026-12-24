// Concept Help Center stale-result guard contract (round 216).
//
// The Help Center window is chrome-local and can stay open across a document
// switch. Run Tool starts a host command for the document that was current at
// the click, but the command may resolve or reject after another document is
// open. The hook compares the document identity captured at the start of the
// action with the current render's identity; a late result from the previous
// document releases the local busy flag but writes no error and never closes
// the Help window that now belongs to another document. The host command is
// not cancelled, and this file pins only the hook-side stale-result handling.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readModule } from './helpers.ts';

const HOOK = 'domains/concept/useConceptHelpDialog.ts';
const DIALOG = 'domains/concept/ConceptHelpDialog.tsx';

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

test('the document identity ref is declared and synced each render before the effects and runSelected', async () => {
  const hook = await readModule(HOOK);
  const dialog = await readModule(DIALOG);

  assert.ok(hook.includes("import { useEffect, useRef, useState, useSyncExternalStore } from 'react';"),
    'the existing React import already carries useRef');
  assert.equal((hook.match(/\buseRef[<(]/g) ?? []).length, 6,
    'five original refs plus the document identity guard');
  assert.equal((hook.match(/\buseState[<(]/g) ?? []).length, 5,
    'no new local state is introduced');
  assert.equal((hook.match(/\buseEffect\(/g) ?? []).length, 3,
    'the three existing effects keep their count');

  const labelNeedle = 'const documentLabel = shell.status?.documentLabel ?? null;';
  const refNeedle = 'const documentRef = useRef<string | null>(documentLabel);';
  const syncNeedle = 'documentRef.current = documentLabel;';
  assert.equal(hook.split(labelNeedle).length - 1, 1, 'one document label read');
  assert.equal(hook.split(refNeedle).length - 1, 1, 'one document identity ref');
  assert.equal(hook.split(syncNeedle).length - 1, 1,
    'the document ref is synced at render level exactly once');

  const shellAt = hook.indexOf('const shell = useShell();');
  const labelAt = hook.indexOf(labelNeedle);
  const refAt = hook.indexOf(refNeedle);
  const syncAt = hook.indexOf(syncNeedle);
  const stateAt = hook.indexOf('const [category, setCategory]');
  const deepLinkAt = hook.indexOf('// A deep link accepted while the window is already open replaces the');
  const focusAt = hook.indexOf('const previous = document.activeElement;');
  const scrollAt = hook.indexOf('// Scroll the deep-linked tool into view without taking focus from the search');
  const chooseAt = hook.indexOf('function chooseCategory(id: ConceptHelpCategoryId): void {');
  const runAt = hook.indexOf('async function runSelected(): Promise<void> {');
  const returnAt = hook.indexOf('  return {');

  assert.ok(shellAt > 0 && shellAt < labelAt && labelAt < refAt && refAt < syncAt,
    'the document label, ref and sync are declared in order right after the shell');
  assert.ok(syncAt < stateAt, 'the sync precedes the local state declarations');
  assert.ok(syncAt < deepLinkAt && deepLinkAt < focusAt && focusAt < scrollAt && scrollAt < chooseAt
    && chooseAt < runAt && runAt < returnAt,
    'the sync is unconditional at render level and precedes all effects and actions');

  // The sync is not inside any effect body, and the existing three effects
  // keep their original replacement / Escape+focus / scroll order.
  assert.ok(!hook.slice(deepLinkAt, focusAt).includes('documentRef'),
    'the deep-link effect does not read or write the guard');
  assert.ok(!hook.slice(focusAt, scrollAt).includes('documentRef'),
    'the Escape/focus effect does not read or write the guard');
  assert.ok(!hook.slice(scrollAt, chooseAt).includes('documentRef'),
    'the scroll effect does not read or write the guard');
  assert.ok(!hook.slice(0, syncAt).includes('useEffect('),
    'no effect runs before the render-level sync');
  assert.ok(!/if \([^)]*\)[^;]*documentRef\.current = documentLabel/.test(hook),
    'the sync is not conditional');
  assert.equal(hook.split(syncNeedle).length - 1, 1,
    'the sync is not duplicated inside an effect or handler');

  assert.ok(!dialog.includes('documentRef'), 'the window does not read or write the guard');
  assert.ok(!dialog.includes('documentLabel'), 'the window does not own the document identity');
});

test('runSelected captures the starting document at the top and guards both await outcomes', async () => {
  const hook = stripComments(await readModule(HOOK));
  const run = sliceBetween(hook,
    'async function runSelected(): Promise<void> {', '\n  return {');

  // Capture happens at the very start, before the null-entry return and the
  // pre-await run block, so an early return never leaves a stale capture.
  assert.match(run,
    /^async function runSelected\(\): Promise<void> \{\s*const documentAtStart = documentRef\.current;\s*if \(selected === null\) return;/,
    'runSelected captures the starting document before any early return');
  assert.equal(run.split('const documentAtStart = documentRef.current;').length - 1, 1,
    'one capture per Run Tool action');

  // The pre-await block stays synchronous and unchanged.
  assert.ok(run.includes('const command = selected.command;'));
  assert.ok(run.includes('conceptHelpRunBlock('));
  assert.ok(run.includes('shell.canCommand(command),'));
  assert.ok(run.includes('busy || shell.pending,'));
  assert.ok(run.includes('shell.documentOpen,'));
  assert.ok(run.includes(') !== null) return;'));
  assert.ok(run.indexOf('const documentAtStart = documentRef.current;')
    < run.indexOf('setBusy(true);'), 'the capture precedes setting busy');
  assert.ok(run.indexOf('setBusy(true);') < run.indexOf('await shell.submitCommand(command);'),
    'busy is set before the one host submit');
  assert.equal(run.split('setBusy(true);').length - 1, 1, 'busy is set once');
  assert.equal(run.split('await shell.submitCommand(command);').length - 1, 1,
    'one host submit per Run Tool action');
  assert.equal(run.split('shell.submitCommand(').length - 1, 1,
    'the host command count is unchanged: the guard never cancels or duplicates it');

  const guard = 'if (documentRef.current !== documentAtStart) {';
  assert.equal(run.split(guard).length - 1, 2,
    'one stale guard after the await in catch and one on the success path');

  // Failure path: the stale guard precedes the translated error write, and the
  // stale branch only releases busy and returns. A same-document failure keeps
  // the existing error text, busy release and return.
  const catchStart = run.indexOf('} catch (reason) {');
  const staleCatchGuard = run.indexOf(guard, catchStart);
  const setErrorAt = run.indexOf("setError(t('concept.help.run_failed', {", catchStart);
  assert.ok(catchStart > 0, 'the catch path still exists');
  assert.ok(staleCatchGuard > catchStart, 'the catch path checks the document after await');
  assert.ok(staleCatchGuard < setErrorAt, 'a stale failure never writes the error');
  const staleCatchBody = run.slice(staleCatchGuard, run.indexOf('}', staleCatchGuard) + 1);
  assert.ok(staleCatchBody.includes('setBusy(false);'),
    'a stale failure still releases the local busy flag');
  assert.ok(staleCatchBody.includes('return;'), 'a stale failure stops the continuation');
  assert.ok(!staleCatchBody.includes('setError('), 'a stale failure writes no error');
  assert.ok(!staleCatchBody.includes('closeConceptHelpDialog'), 'a stale failure never closes Help');
  assert.ok(run.includes("reason: reason instanceof Error ? reason.message : String(reason ?? ''),"),
    'the same-document failure reason mapping is unchanged');
  assert.ok(run.indexOf('setError(t(', catchStart) < run.indexOf('setBusy(false);', setErrorAt),
    'a same-document failure still clears busy after writing the error');
  assert.ok(run.includes('setBusy(false);\n      return;'),
    'a same-document failure still returns after releasing busy');

  // Success path: the stale guard sits after the await and before the close; a
  // stale success releases busy but neither closes Help nor writes an error.
  const awaitAt = run.indexOf('await shell.submitCommand(command);');
  const successGuardAt = run.lastIndexOf(guard);
  const staleSuccessStart = successGuardAt;
  const staleSuccessBody = run.slice(staleSuccessStart, run.indexOf('}', staleSuccessStart) + 1);
  const closeAt = run.indexOf('closeConceptHelpDialog();');
  assert.ok(awaitAt > 0 && staleSuccessStart > awaitAt,
    'the success path checks the document after await');
  assert.ok(run.indexOf(guard, awaitAt) < staleSuccessStart,
    'the catch guard comes before the success guard');
  assert.ok(staleSuccessBody.includes('setBusy(false);'),
    'a stale success still releases the local busy flag');
  assert.ok(staleSuccessBody.includes('return;'), 'a stale success stops the continuation');
  assert.ok(!staleSuccessBody.includes('setError('), 'a stale success writes no error');
  assert.ok(!staleSuccessBody.includes('closeConceptHelpDialog'), 'a stale success never closes Help');
  assert.ok(staleSuccessStart < closeAt, 'the stale guard precedes the same-document close');
  assert.ok(run.indexOf('setBusy(false);', staleSuccessStart) < closeAt,
    'the same-document success still clears busy before closing');
  assert.ok(run.includes('setBusy(false);\n    closeConceptHelpDialog();'),
    'the same-document success path still closes after releasing busy');
  assert.equal(run.split('closeConceptHelpDialog();').length - 1, 1,
    'one close call, reachable only for the same document');

  // The stale branches still release busy: no error and no close, but the
  // always-mounted Help window must not stay locked for the new document.
  assert.equal(run.split('setBusy(false);').length - 1, 4,
    'catch and success each release busy on both same-document and stale paths');
  assert.ok(run.indexOf('setBusy(false);') < run.indexOf('closeConceptHelpDialog();'),
    'busy is cleared before the close in the same-document path');
  assert.equal(run.includes('setError(null);'), true, 'the existing pre-await error clear stays');
  assert.ok(run.indexOf('setError(null);') < awaitAt,
    'the error clear is still before the host submit');
});

test('the stale guard introduces no cancellation, IPC, storage or extra copy', async () => {
  const hook = stripComments(await readModule(HOOK));
  const run = sliceBetween(hook,
    'async function runSelected(): Promise<void> {', '\n  return {');

  for (const forbidden of [
    'AbortController', 'AbortSignal', 'fetch(', 'localStorage', 'sessionStorage',
    'queueCadCommand', 'window.setTimeout', 'window.clearTimeout', 'window.confirm',
  ]) {
    assert.equal(hook.includes(forbidden), false, `hook must not contain ${forbidden}`);
  }
  assert.ok(!/\binvoke\s*\(/.test(hook), 'the hook still only uses the shell submit funnel');
  assert.equal(run.split('shell.submitCommand(').length - 1, 1,
    'the command count is unchanged and the stale guard does not cancel it');

  // The only translated string stays the existing Run Tool error, written
  // only on the same-document failure path.
  const keys = [...hook.matchAll(/t\('([^']+)'/g)].map(match => match[1]);
  assert.deepEqual(keys, ['concept.help.run_failed']);
  assert.doesNotMatch(hook, /concept\.help\.(?!run_failed)/, 'no new copy keys');

  // The guard compares the render-level document identity and nothing else:
  // no extra ref, state or effect and no stored identity survives the action.
  assert.equal((hook.match(/documentRef/g) ?? []).length, 5,
    'one declaration, one render sync, one capture and two stale comparisons');
  assert.ok(!hook.includes('documentRef.current = documentAtStart'),
    'the guard never restores a previous document identity');
  assert.ok(!hook.includes('sessionStorage') && !hook.includes('localStorage'),
    'the guard persists nothing');
});

test('the stale guard keeps the hook under the line budget and adds no absent feature', async () => {
  const hook = await readModule(HOOK);
  const dialog = await readModule(DIALOG);
  const lines = source => (source.endsWith('\n')
    ? source.slice(0, -1).split('\n').length
    : source.split('\n').length);
  const hookLines = lines(hook);
  const dialogLines = lines(dialog);
  assert.ok(hookLines > 150 && hookLines <= 400, `useConceptHelpDialog.ts is ${hookLines} lines`);
  assert.ok(dialogLines >= 180 && dialogLines <= 260, `ConceptHelpDialog.tsx is ${dialogLines} lines`);
  assert.ok(hookLines < 1000 && dialogLines < 1000, 'both stay under the code-file ceiling');
  assert.doesNotMatch(hook, /SketchUp|Trimble|2026|2027/, 'no brand or year');
  assert.doesNotMatch(hook, /[\u4e00-\u9fff]/, 'no hardcoded CJK copy');
  assert.ok(dialog.includes('void runSelected();'), 'the window still calls the hook action');

  // The Help catalog and command set stay owned by help.ts; the stale guard
  // adds no command, helper or host entry.
  const help = stripComments(await readModule('domains/concept/help.ts'));
  assert.ok(help.includes('export const CONCEPT_HELP_ENTRIES: readonly ConceptHelpEntry[] = buildEntries();'));
  assert.ok(help.includes('for (const panel of CONCEPT_TOOLBAR) {'));
  assert.ok(help.includes('for (const tab of CONCEPT_MENUS) {'));
  assert.ok(!help.includes('documentRef'), 'help.ts keeps no document identity state');
  assert.ok(!help.includes('documentAtStart'), 'help.ts keeps no stale guard');
});
