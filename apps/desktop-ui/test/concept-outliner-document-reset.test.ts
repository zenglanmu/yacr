// Outliner document-switch reset: the panel's local search, collapse, selection,
// rename/group drafts, drag keys, row menu and errors belong to the current
// document and must not leak into the next one. Node tests have no DOM, so the
// contract scans the body source.

import test from 'node:test';
import assert from 'node:assert/strict';
import { readModule } from './helpers.ts';

const BODY = 'domains/ui/outliner-body.tsx';

test('switching documents resets only the Outliner local view transient', async () => {
  const source = await readModule(BODY);

  assert.match(source, /import React, \{ useEffect, useRef, useState \} from 'react';/);
  assert.equal((source.match(/\buseEffect\(/g) ?? []).length, 4,
    'the reset joins the focus, read and row-menu effects');

  const endMarker = '}, [documentLabel]);';
  const end = source.indexOf(endMarker);
  assert.ok(end > 0, 'document-label effect exists');
  assert.equal(source.indexOf(endMarker, end + 1), -1,
    'only the reset depends on documentLabel alone');
  const start = source.lastIndexOf('useEffect(() => {', end);
  assert.ok(start > 0, 'document-label effect has a body');
  const effect = source.slice(start + 'useEffect(() => {'.length, end);

  for (const reset of [
    "setQuery('');",
    'setCollapsed(previous => (previous.size === 0 ? previous : new Set<string>()));',
    'setSelected(previous => (previous.size === 0 ? previous : new Set<string>()));',
    'setRenaming(null);',
    "setRenameValue('');",
    "setGroupName('');",
    'setDragKeys(previous => (previous.size === 0 ? previous : new Set<string>()));',
    'setRowMenu(null);',
    "setSelectionError('');",
    "setZoomError('');",
    "setEraseError('');",
  ]) {
    assert.equal(effect.split(reset).length - 1, 1, `${reset} reset once`);
  }

  // The requested transient fields are reset in one order, each once.
  const order = [
    "setQuery('')",
    'setCollapsed(',
    'setSelected(',
    'setRenaming(',
    'setRenameValue(',
    'setGroupName(',
    'setDragKeys(',
    'setRowMenu(',
    'setSelectionError(',
    'setZoomError(',
    'setEraseError(',
  ];
  let previous = -1;
  for (const call of order) {
    const at = effect.indexOf(call);
    assert.ok(at > previous, `${call} appears in order`);
    previous = at;
  }

  // State the read effect owns is not cleared here; resetting nonce would
  // schedule a second outliner read for the same document.
  for (const untouched of [
    'setState', 'setNonce', 'readOutliner', 'shell', 'invoke', 'runCommand',
    'submitCommand', 'canCommand', 'rows', 'blocks', 'host', 'command',
    'localStorage', 'sessionStorage', 'useState', 'useEffect', 'useRef',
    'useI18n', 't(', '.css', 'window', 'fetch',
  ]) {
    assert.ok(!effect.includes(untouched), `document reset must not touch ${untouched}`);
  }
  assert.ok(!effect.includes('if ('), 'the reset is unconditional');
  assert.ok(!effect.includes('return '), 'the reset has no early return');
  assert.ok(!effect.includes('documentLabel'), 'the effect body does not branch on the label');

  // The existing read and stale-menu effects are untouched and keep one host
  // read site; the reset does not clear the answer/loading state.
  assert.equal((source.match(/readOutliner\(invoke\)/g) ?? []).length, 1,
    'one host read site remains');
  assert.ok(source.includes('}, [documentLabel, entityCount, commandCount, nonce]);'),
    'the read effect keeps its own dependencies');
  assert.ok(source.includes(
    "setState(previous => ({ phase: 'loading', answer: previous.answer, reason: '' }));",
  ), 'the read effect still owns the loading state');
  assert.ok(source.includes(
    'if (!rows.some(row => outlinerRowKey(row) === rowMenu.key)) setRowMenu(null);',
  ), 'the stale-menu effect is still present');

  // Hooks stay stable: the reset follows every state declaration and precedes
  // the focus/read effects and the no-document early return.
  for (const decl of [
    'const [nonce, setNonce] = useState(0);',
    'const [collapsed, setCollapsed] = useState<ReadonlySet<string>>(() => new Set<string>());',
    "const [selectionError, setSelectionError] = useState('');",
    "const [zoomError, setZoomError] = useState('');",
    "const [eraseError, setEraseError] = useState('');",
    'const [renaming, setRenaming] = useState<string | null>(null);',
    "const [renameValue, setRenameValue] = useState('');",
    'const [selected, setSelected] = useState<ReadonlySet<string>>(() => new Set<string>());',
    "const [groupName, setGroupName] = useState('');",
    'const [dragKeys, setDragKeys] = useState<ReadonlySet<string>>(() => new Set<string>());',
    "const [query, setQuery] = useState('');",
    'const [rowMenu, setRowMenu] = useState<{',
    'const [state, setState] = useState<{',
  ]) {
    assert.ok(source.includes(decl), decl);
    assert.ok(source.indexOf(decl) < start, `${decl} precedes the reset`);
  }
  assert.ok(start < source.indexOf('}, [renaming]);'), 'reset precedes the focus effect');
  assert.ok(start < source.indexOf('readOutliner(invoke)'), 'reset precedes the host read effect');
  assert.ok(start < source.indexOf('if (documentLabel === null) {'),
    'reset stays before the no-document branch');

  // Initial mount stays a no-op: every reset target starts at that default, the
  // three sets keep the previous reference when already empty (same value
  // setters bail out), no new state is added and the second ref is the
  // document identity guard for late async completions.
  assert.equal((source.match(/\buseState[(<]/g) ?? []).length, 13, 'no new panel state');
  assert.equal((source.match(/\buseRef[(<]/g) ?? []).length, 2,
    'the rename input ref and the document identity guard');
  assert.ok(source.includes('const documentRef = useRef<string | null>(documentLabel);'),
    'the extra ref is the document identity guard');
  for (const call of [
    'setCollapsed(previous => (previous.size === 0 ? previous : new Set<string>()))',
    'setSelected(previous => (previous.size === 0 ? previous : new Set<string>()))',
    'setDragKeys(previous => (previous.size === 0 ? previous : new Set<string>()))',
  ]) {
    assert.ok(effect.includes(call), call);
  }
  for (const bare of ['setCollapsed(new Set', 'setSelected(new Set', 'setDragKeys(new Set']) {
    assert.ok(!effect.includes(bare), `${bare} would re-render on initial mount`);
  }
  assert.ok(!effect.includes("new Set(['"), 'the reset never seeds sets');
});

function stripComments(source) {
  return source
    .replace(/\/\*[\s\S]*?\*\//g, '')
    .replace(/^\s*\/\/.*$/gm, '');
}

test('late async completions from an earlier document are ignored', async () => {
  const source = stripComments(await readModule(BODY));

  // The render-synced document ref sits with the other refs and is assigned on
  // every render before any handler or effect runs.
  const refAt = source.indexOf('const documentRef = useRef<string | null>(documentLabel);');
  const syncAt = source.indexOf('documentRef.current = documentLabel;');
  assert.ok(refAt > 0 && syncAt > refAt, 'the document ref is created and synced');
  assert.equal((source.match(/\bdocumentRef\.current = documentLabel;/g) ?? []).length, 1,
    'the document ref is synced at render level');
  const resetEnd = source.indexOf('}, [documentLabel]);');
  assert.ok(resetEnd > 0, 'the reset effect exists');
  const resetStart = source.lastIndexOf('useEffect(() => {', resetEnd);
  assert.ok(syncAt < resetStart, 'the sync is not inside an effect');
  assert.ok(syncAt < source.indexOf('const zoomToSelection ='),
    'the sync precedes the async actions');
  assert.ok(syncAt < source.indexOf('const select = (row: OutlinerRow, additive: boolean) => {'),
    'the sync precedes the select action');

  const capture = 'const documentAtStart = documentRef.current;';
  const guard = 'if (documentRef.current !== documentAtStart) return;';
  assert.equal((source.match(/\bconst documentAtStart = documentRef\.current;/g) ?? []).length, 7,
    'every async action captures its starting document');
  assert.equal((source.match(/\bif \(documentRef\.current !== documentAtStart\) return;/g) ?? []).length, 7,
    'every async completion checks the document');

  // Each completion returns on a document mismatch before any write, nonce bump
  // or command dispatch; the same-document path keeps its original behavior.
  const slices = [
    ['select', 'const select =', 'const draggedRows =', 'selectBimEntities(invoke, ids).then', [
      'setSelectionError(result.reason)',
      'setNonce(value => value + 1)',
    ]],
    ['reorder', 'const reorder =', 'const dropToUngroup =',
      'selectBimEntities(invoke, plan.ids).then', [
        'setSelectionError(result.reason)',
        'shell.runCommand(plan.command)',
        'setNonce(value => value + 1)',
      ]],
    ['groupSelected', 'const groupSelected =', 'const hide =',
      'selectBimEntities(invoke, ids).then', [
        'setSelectionError(result.reason)',
        'shell.runCommand(command)',
        "setGroupName('')",
        'setSelected(new Set())',
        'setNonce(value => value + 1)',
      ]],
    ['hide', 'const hide =', 'const show =',
      'selectBimEntities(invoke, row.selectIds).then', [
        'setSelectionError(result.reason)',
        "shell.runCommand('HIDEOBJECTS')",
        'setNonce(value => value + 1)',
      ]],
    ['show', 'const show =', 'const beginRename =',
      'selectBimEntities(invoke, row.selectIds).then', [
        'setSelectionError(result.reason)',
        "shell.runCommand('SHOWOBJECTS')",
        'setNonce(value => value + 1)',
      ]],
    ['zoom', 'const zoomToSelection =', 'const eraseCommand =',
      'shell.submitCommand(zoomCommand).catch', [
        'setZoomError(reason instanceof Error ? reason.message : String(reason))',
      ]],
    ['erase', 'const eraseSelection =', 'const visible =',
      'shell.submitCommand(eraseCommand).catch', [
        'setEraseError(reason instanceof Error ? reason.message : String(reason))',
      ]],
  ];
  for (const [name, startMarker, endMarker, call, effects] of slices) {
    const start = source.indexOf(startMarker);
    const end = source.indexOf(endMarker, start + 1);
    assert.ok(start >= 0 && end > start, `${name}: handler slice exists`);
    const body = source.slice(start, end);
    const captured = body.indexOf(capture);
    const called = body.indexOf(call);
    const guarded = body.indexOf(guard);
    assert.ok(captured >= 0, `${name}: captures the document at request time`);
    assert.ok(called > captured, `${name}: captures before the host call`);
    assert.ok(guarded > called, `${name}: guards inside the completion callback`);
    assert.equal(body.split(capture).length - 1, 1, `${name}: one capture`);
    assert.equal(body.split(guard).length - 1, 1, `${name}: one guard`);
    for (const effect of effects) {
      const at = body.indexOf(effect);
      assert.ok(at > guarded, `${name}: ${effect} runs only after the guard`);
      assert.equal(body.split(effect).length - 1, 1, `${name}: ${effect} occurs once`);
    }
    // Same-document failure handling and success continuation are unchanged.
    if (call.startsWith('selectBimEntities')) {
      assert.ok(body.includes("if (result.kind === 'error')"), `${name}: error branch kept`);
      assert.ok(body.indexOf("if (result.kind === 'error')") > guarded,
        `${name}: the error branch follows the guard`);
    }
  }

  // Every Outliner completion callback opens with the guard; the read effect
  // keeps its own effect-scoped live flag instead of this action guard.
  const callbacks = [...source.matchAll(
    /\.(?:then\(result =>|catch\(\(reason: unknown\) =>) \{/g,
  )];
  assert.equal(callbacks.length, 7, 'seven action completions are guarded');
  for (const match of callbacks) {
    const after = source
      .slice((match.index ?? 0) + match[0].length)
      .replace(/^\s+/, '');
    assert.ok(after.startsWith(guard), 'each completion starts with the document guard');
  }
  assert.ok(source.includes('if (live) setState({ phase: \'ready\', answer, reason: \'\' });'),
    'the outliner read keeps its own live cleanup');
  assert.ok(!source.includes('AbortController'), 'no host request cancellation is introduced');
  assert.ok(!source.includes('AbortSignal'), 'no cancellation signal is introduced');
});
