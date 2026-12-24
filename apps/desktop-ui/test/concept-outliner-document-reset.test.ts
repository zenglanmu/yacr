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
  // setters bail out), and no new ref or state is added to the panel.
  assert.equal((source.match(/\buseState[(<]/g) ?? []).length, 13, 'no new panel state');
  assert.equal((source.match(/\buseRef[(<]/g) ?? []).length, 1, 'only the rename input ref');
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
