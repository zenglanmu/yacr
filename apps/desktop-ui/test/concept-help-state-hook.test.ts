// Concept Help Center state hook split (round 198).
//
// The Help Center keeps the layer, title bar, category sidebar, searchable
// list, detail pane and block-title mapping in `ConceptHelpDialog.tsx`; the
// category/search/selection/busy/error state, the focus refs plus the
// document identity guard, the deep-link
// and live shortcut store reads, the three effects and every action live in
// `useConceptHelpDialog.ts`. This suite pins the hook export and call
// placement, the exact import set, the no-cycle rule, the state/effect/action
// ownership, the effect ordering, the line budget and the absence of new
// command, storage, copy or stylesheet wiring.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readModule } from './helpers.ts';

const DIALOG = 'domains/concept/ConceptHelpDialog.tsx';
const HOOK = 'domains/concept/useConceptHelpDialog.ts';
const CODE_BANNED = /SketchUp|Trimble|2026|2027|未建模|尚未实现|not implemented|\bADR\b|\bcontract\b|\bstub\b|参考实现/i;

function physicalLines(source: string): number {
  return source.endsWith('\n') ? source.slice(0, -1).split('\n').length : source.split('\n').length;
}

function importSet(source: string): string[] {
  return [...new Set([...source.matchAll(/from ['"]([^'"]+)['"]/g)].map(match => match[1]))].sort();
}

function withoutComments(source: string): string {
  return source
    .replace(/\/\*[\s\S]*?\*\//g, '')
    .replace(/(^|[^:])\/\/[^\n]*/g, '$1');
}

test('the state hook owns the Help Center state and the window imports and uses it once', async () => {
  const dialog = await readModule(DIALOG);
  const hook = await readModule(HOOK);
  const host = await readModule('domains/concept/ConceptToolbarsDialog.tsx');

  assert.match(hook, /export function useConceptHelpDialog\(\)/);
  assert.doesNotMatch(hook, /export default/);
  assert.ok(!dialog.includes('export function useConceptHelpDialog('), 'the window does not redefine the hook');

  // The public window export, the host mount and the local window path stay.
  assert.match(dialog, /export function ConceptHelpDialog\(\)/);
  assert.match(dialog, /function HelpWindow\(\)/);
  assert.ok(!dialog.includes('export function HelpWindow'), 'HelpWindow stays local');
  assert.match(host, /import \{ ConceptHelpDialog \} from '\.\/ConceptHelpDialog\.tsx';/);
  assert.match(host, /<ConceptHelpDialog \/>/);

  // The window imports and calls the hook exactly once.
  assert.ok(dialog.includes("import { useConceptHelpDialog } from './useConceptHelpDialog.ts';"));
  assert.ok(dialog.includes('} = useConceptHelpDialog();'));
  assert.equal(dialog.split('useConceptHelpDialog(').length - 1, 1, 'one hook call site');
  assert.equal(
    (withoutComments(dialog).match(/from '\.\/useConceptHelpDialog\.ts'/g) ?? []).length,
    1,
    'one value import from the hook module',
  );
  assert.ok(dialog.includes("import './concept-help.css';"), 'the window keeps the stylesheet');
  assert.ok(!hook.includes('.css'), 'the hook imports no stylesheet');

  // The open flag stays in the window so the window still mounts HelpWindow
  // only while it is open; closing actions live in the hook.
  assert.ok(dialog.includes('const open = useSyncExternalStore('));
  assert.ok(dialog.includes('if (!open) return null;'));
  assert.ok(!hook.includes('conceptHelpDialogOpen'), 'the hook does not own the open mount flag');
});

test('the hook imports only React, the context, the help store/catalog and the shortcut store without cycles', async () => {
  const hook = await readModule(HOOK);

  assert.deepEqual(importSet(hook), [
    '../../context.ts',
    './help-dialog.ts',
    './help.ts',
    './shortcut-overrides.ts',
    'react',
  ]);
  for (const match of hook.matchAll(/from ['"](\.[^'"]+)['"]/g)) {
    assert.match(match[1], /\.(ts|tsx)$/, `explicit ${match[1]}`);
  }
  assert.doesNotMatch(hook, /^import ['"]/m, 'no side-effect imports');
  assert.doesNotMatch(hook, /^import React/m, 'no default React import');
  assert.ok(hook.includes("import { useEffect, useRef, useState, useSyncExternalStore } from 'react';"));
  assert.ok(hook.includes("import type { KeyboardEvent as ReactKeyboardEvent } from 'react';"));
  assert.ok(hook.includes("import { useI18n, useShell } from '../../context.ts';"));
  assert.ok(hook.includes("import {\n  closeConceptHelpDialog,\n  conceptHelpDialogCommand,\n  subscribeConceptHelpDialog,\n} from './help-dialog.ts';"));
  assert.ok(hook.includes("import {\n  CONCEPT_HELP_CATEGORIES,\n  CONCEPT_HELP_ENTRIES,\n  conceptHelpEntryShortcut,\n  conceptHelpRunBlock,\n  filterConceptHelpEntries,\n  helpEntryNavigation,\n} from './help.ts';"));
  assert.ok(hook.includes("import type { ConceptHelpCategoryId, ConceptHelpEntry } from './help.ts';"));
  assert.ok(hook.includes("import {\n  shortcutOverridesSnapshot,\n  subscribeConceptShortcuts,\n} from './shortcut-overrides.ts';"));

  // The hook never imports the window module back.
  assert.doesNotMatch(hook, /from ['"][^'"]*ConceptHelpDialog[^'"]*['"]/, 'the hook does not import the window');

  // No helper, store, context, dialog host or sibling hook imports the hook.
  for (const file of [
    'domains/concept/help.ts',
    'domains/concept/help-dialog.ts',
    'domains/concept/shortcut-overrides.ts',
    'domains/concept/ConceptShortcuts.tsx',
    'domains/concept/InstructorPanel.tsx',
    'domains/concept/ConceptToolbarsDialog.tsx',
    'domains/concept/useToolbarsDialogState.ts',
    'domains/concept/useConceptPreferencesDialog.ts',
    'chrome/panel-actions.ts',
    'context.ts',
  ]) {
    const source = await readModule(file);
    assert.ok(!source.includes('useConceptHelpDialog'), `${file}: no cycle to the state hook`);
  }
  assert.ok((await readModule(DIALOG)).includes('useConceptHelpDialog'));
});

test('the hook owns the state, refs, store reads and derivations with the original shapes', async () => {
  const dialog = await readModule(DIALOG);
  const hook = await readModule(HOOK);

  for (const needle of [
    'const { t } = useI18n();',
    'const shell = useShell();',
    'const documentLabel = shell.status?.documentLabel ?? null;',
    'const documentRef = useRef<string | null>(documentLabel);',
    'documentRef.current = documentLabel;',
    'const requestedCommand = useSyncExternalStore(',
    "const [category, setCategory] = useState<ConceptHelpCategoryId>('all');",
    "const [query, setQuery] = useState('');",
    'const [selectedCommand, setSelectedCommand] = useState<string | null>(',
    '() => conceptHelpDialogCommand(),',
    'const [busy, setBusy] = useState(false);',
    'const [error, setError] = useState<string | null>(null);',
    'const searchRef = useRef<HTMLInputElement>(null);',
    'const categoryRefs = useRef<Partial<Record<ConceptHelpCategoryId, HTMLButtonElement | null>>>({});',
    'const rowRefs = useRef<Map<string, HTMLButtonElement>>(new Map());',
    'const requestedRef = useRef<string | null>(requestedCommand);',
    'const busyRef = useRef(busy);',
    'busyRef.current = busy;',
    'const overrides = useSyncExternalStore(',
    'const rows = filterConceptHelpEntries(',
    'const visibleCommands = rows.map(entry => entry.command);',
    'const selected: ConceptHelpEntry | null = rows.find(entry => entry.command === selectedCommand)',
    '?? rows[0]',
    '?? null;',
    'const selectedShortcut = selected === null',
    '? null',
    ': conceptHelpEntryShortcut(selected.command, overrides);',
    'const selectedRowCommand = selected === null ? null : selected.command;',
    'const shellBusy = busy || shell.pending;',
    'const block = selected === null',
    ': conceptHelpRunBlock(',
    'selected.command,',
    'shell.canCommand(selected.command),',
    'shellBusy,',
    'shell.documentOpen,',
  ]) {
    assert.ok(hook.includes(needle), needle);
  }

  // The hook returns every state value, ref and callback the window binds.
  for (const item of [
    '    t,',
    '    category,',
    '    query,',
    '    setQuery,',
    '    error,',
    '    busy,',
    '    searchRef,',
    '    categoryRefs,',
    '    rowRefs,',
    '    overrides,',
    '    rows,',
    '    selected,',
    '    selectedShortcut,',
    '    block,',
    '    chooseCategory,',
    '    onCategoryKeyDown,',
    '    entryKeyDown,',
    '    selectEntry,',
    '    runSelected,',
  ]) {
    assert.ok(hook.includes(item), `hook returns ${item}`);
  }

  // The window keeps only the JSX markup and the block-title mapping instead
  // of duplicating the hook's state, refs, store reads or catalog filtering.
  for (const forbidden of [
    'const [category, setCategory]',
    'const [query, setQuery]',
    'const [selectedCommand, setSelectedCommand]',
    'const [busy, setBusy]',
    'const [error, setError]',
    'const searchRef = useRef',
    'const categoryRefs = useRef',
    'const rowRefs = useRef',
    'const requestedRef = useRef',
    'const busyRef = useRef',
    'const documentRef = useRef',
    'const documentLabel = shell.status',
    "setCategory('all')",
    "setQuery('')",
    'setSelectedCommand(requestedCommand)',
    'chooseCategory(id: ConceptHelpCategoryId)',
    'entryKeyDown(event:',
    'shell.submitCommand(',
    'shell.canCommand(',
    'filterConceptHelpEntries(',
    'helpEntryNavigation(',
    'subscribeConceptShortcuts',
    'shortcutOverridesSnapshot',
  ]) {
    assert.ok(!dialog.includes(forbidden), `window must not keep ${forbidden}`);
  }

  // Exact ownership counts: five state owners, six refs (the five existing
  // refs plus the document identity guard), two subscriptions and three
  // effects in the hook; the window keeps only the open flag.
  assert.equal((dialog.match(/\buseState(?:<|\()/g) ?? []).length, 0, 'window state hooks');
  assert.equal((dialog.match(/\buseRef(?:<|\()/g) ?? []).length, 0, 'window refs');
  assert.equal((dialog.match(/\buseEffect\(/g) ?? []).length, 0, 'window effects');
  assert.equal((dialog.match(/\buseSyncExternalStore\(/g) ?? []).length, 1, 'window keeps only the open flag');
  assert.equal((hook.match(/\buseState(?:<|\()/g) ?? []).length, 5, 'hook state hooks');
  assert.equal((hook.match(/\buseRef(?:<|\()/g) ?? []).length, 6, 'hook refs');
  assert.equal((hook.match(/\buseEffect\(/g) ?? []).length, 3, 'hook effects');
  assert.equal((hook.match(/\buseSyncExternalStore\(/g) ?? []).length, 2, 'hook store reads');

  // The JSX wiring and the static block-title mapping stay in the window.
  for (const needle of [
    'role="dialog"',
    'aria-modal="true"',
    'aria-labelledby="concept-help-title"',
    "t('concept.tool.help_center')",
    'aria-pressed={isSelected}',
    'aria-live="polite"',
    'onClick={() => chooseCategory(entry.id)}',
    'onClick={() => selectEntry(entry)}',
    'onClick={() => { void runSelected(); }}',
    'onClick={closeConceptHelpDialog}',
    'if (event.target === event.currentTarget && !busy) closeConceptHelpDialog();',
    'disabled={block !== null}',
    'title={block === null ? undefined : blockTitle(block, t)}',
    'aria-busy={busy || undefined}',
    'function blockTitle(block: ConceptHelpRunBlock, t: (key: string) => string): string | undefined {',
  ]) {
    assert.ok(dialog.includes(needle), needle);
  }
});

test('the hook keeps the deep-link, Escape/focus and scroll effects in order before the actions', async () => {
  const hook = await readModule(HOOK);
  const deepLinkAt = hook.indexOf('// A deep link accepted while the window is already open replaces the');
  const focusAt = hook.indexOf('const previous = document.activeElement;');
  const scrollAt = hook.indexOf('// Scroll the deep-linked tool into view without taking focus from the search');
  const chooseAt = hook.indexOf('function chooseCategory(id: ConceptHelpCategoryId): void {');
  const focusCategoryAt = hook.indexOf('function focusCategory(index: number): void {');
  const categoryKeyAt = hook.indexOf(
    'function onCategoryKeyDown(event: ReactKeyboardEvent<HTMLButtonElement>, index: number): void {',
  );
  const entryKeyAt = hook.indexOf(
    'function entryKeyDown(event: ReactKeyboardEvent<HTMLButtonElement>, command: string): void {',
  );
  const selectAt = hook.indexOf('function selectEntry(entry: ConceptHelpEntry): void {');
  const runAt = hook.indexOf('async function runSelected(): Promise<void> {');
  const returnAt = hook.indexOf('  return {');
  assert.ok(
    deepLinkAt > 0 && deepLinkAt < focusAt && focusAt < scrollAt && scrollAt < chooseAt
      && chooseAt < focusCategoryAt && focusCategoryAt < categoryKeyAt && categoryKeyAt < entryKeyAt
      && entryKeyAt < selectAt && selectAt < runAt && runAt < returnAt,
    'the hook keeps the original effect and action order',
  );

  const deepLink = hook.slice(deepLinkAt, focusAt);
  for (const needle of [
    'useEffect(() => {',
    'if (requestedCommand === requestedRef.current) return;',
    'requestedRef.current = requestedCommand;',
    "setCategory('all');",
    "setQuery('');",
    'setError(null);',
    'setSelectedCommand(requestedCommand);',
    '}, [requestedCommand]);',
  ]) {
    assert.ok(deepLink.includes(needle), needle);
  }
  assert.equal(deepLink.split('setCategory(').length - 1, 1);
  assert.equal(deepLink.split('setQuery(').length - 1, 1);
  assert.equal(deepLink.split('setSelectedCommand(').length - 1, 1);
  assert.equal(deepLink.split('setError(').length - 1, 1);

  const focus = hook.slice(focusAt, scrollAt);
  assert.ok(focus.includes('const previous = document.activeElement;'));
  assert.ok(focus.includes('searchRef.current?.focus();'));
  assert.ok(focus.includes("if (event.key !== 'Escape' || event.isComposing || busyRef.current) return;"));
  assert.ok(
    focus.indexOf("if (event.key !== 'Escape' || event.isComposing || busyRef.current) return;")
      < focus.indexOf('event.preventDefault();'),
  );
  assert.ok(focus.indexOf('event.preventDefault();') < focus.indexOf('event.stopPropagation();'));
  assert.ok(focus.indexOf('event.stopPropagation();') < focus.indexOf('closeConceptHelpDialog();'));
  assert.ok(focus.includes("window.addEventListener('keydown', onKeyDown, true);"));
  assert.ok(focus.includes("window.removeEventListener('keydown', onKeyDown, true);"));
  assert.ok(
    focus.includes('if (previous instanceof HTMLElement && previous.isConnected) previous.focus();'),
  );
  assert.ok(focus.includes('}, []);'));
  assert.equal(focus.split("window.addEventListener('keydown', onKeyDown, true);").length - 1, 1);
  assert.equal(focus.split("window.removeEventListener('keydown', onKeyDown, true);").length - 1, 1);

  const scroll = hook.slice(scrollAt, chooseAt);
  assert.ok(scroll.includes('useEffect(() => {'));
  assert.ok(scroll.includes('requestedCommand === null'));
  assert.ok(scroll.includes('selectedRowCommand === null'));
  assert.ok(scroll.includes('selectedRowCommand !== requestedCommand'));
  assert.ok(scroll.includes("rowRefs.current.get(selectedRowCommand)?.scrollIntoView?.({ block: 'nearest' });"));
  assert.ok(scroll.includes('}, [requestedCommand, selectedRowCommand]);'));

  // Category navigation keeps its wrap-around helper and per-key directions.
  assert.ok(hook.includes('const next = CONCEPT_HELP_CATEGORIES[(index + count) % count];'));
  assert.ok(hook.includes('chooseCategory(next.id);'));
  assert.ok(hook.includes('categoryRefs.current[next.id]?.focus();'));
  const categoryKey = hook.slice(categoryKeyAt, entryKeyAt);
  for (const needle of [
    "if (event.key === 'ArrowDown' || event.key === 'ArrowRight') {",
    'event.preventDefault();',
    'focusCategory(index + 1);',
    "} else if (event.key === 'ArrowUp' || event.key === 'ArrowLeft') {",
    'focusCategory(index - 1);',
    "} else if (event.key === 'Home') {",
    'focusCategory(0);',
    "} else if (event.key === 'End') {",
    'focusCategory(CONCEPT_HELP_CATEGORIES.length - 1);',
  ]) {
    assert.ok(categoryKey.includes(needle), needle);
  }

  // selectEntry only updates the selection and clears the error.
  const select = hook.slice(selectAt, runAt);
  assert.ok(select.includes('setSelectedCommand(entry.command);'));
  assert.ok(select.includes('setError(null);'));
  assert.equal(select.includes('shell.'), false);
  assert.equal(select.includes('closeConceptHelpDialog'), false);

  // Run Tool gates before setting busy, routes through the one funnel and
  // closes only after the accepted command resolves.
  const run = hook.slice(runAt, returnAt);
  assert.ok(run.includes('if (selected === null) return;'));
  assert.ok(run.includes('const command = selected.command;'));
  assert.ok(run.includes('conceptHelpRunBlock('));
  assert.ok(run.includes('shell.canCommand(command),'));
  assert.ok(run.includes('busy || shell.pending,'));
  assert.ok(run.includes('shell.documentOpen,'));
  assert.ok(run.includes(') !== null) return;'));
  assert.ok(run.indexOf('setBusy(true);') < run.indexOf('await shell.submitCommand(command);'));
  assert.ok(run.indexOf('await shell.submitCommand(command);') < run.indexOf('setBusy(false);'));
  assert.ok(run.indexOf('setBusy(false);') < run.indexOf('closeConceptHelpDialog();'));
  assert.ok(run.includes("setError(t('concept.help.run_failed', {"));
  assert.ok(run.includes("reason: reason instanceof Error ? reason.message : String(reason ?? ''),"));
  assert.ok(run.includes('setBusy(false);\n      return;'));
  assert.ok(run.includes('setBusy(false);\n    closeConceptHelpDialog();'));
  assert.equal(run.split('shell.submitCommand(').length - 1, 1);
  assert.equal(run.split('setBusy(true);').length - 1, 1);
  assert.equal(run.split('setBusy(false);').length - 1, 4,
    'same-document and stale catch/success branches each release busy once');
  assert.equal(run.split('closeConceptHelpDialog();').length - 1, 1);
  assert.equal(run.includes('invoke('), false);
  assert.equal(run.includes('cad_command'), false);
  assert.equal(run.includes('runCommand('), false);
});

test('the hook adds no command, IPC, storage, browser dialog, copy or brand', async () => {
  const hook = await readModule(HOOK);
  const dialog = await readModule(DIALOG);

  for (const forbidden of [
    'openConceptHelpDialog',
    'invoke(',
    "'cad_command'",
    'runCommand(',
    'runAction(',
    'localStorage',
    'sessionStorage',
    'createPortal',
    'window.confirm',
    'window.setTimeout',
    'window.clearTimeout',
    'fetch(',
    '.css',
  ]) {
    assert.ok(!hook.includes(forbidden), `hook must not include ${forbidden}`);
  }
  // The only translated string in the hook is the existing Run Tool error.
  const keys = [...hook.matchAll(/t\('([^']+)'/g)].map(match => match[1]);
  assert.deepEqual(keys, ['concept.help.run_failed']);
  assert.equal((hook.match(/\bt\(/g) ?? []).length, 1, 'one existing translated error message');
  assert.doesNotMatch(hook, /concept\.help\.(?!run_failed)/, 'no new copy keys');
  assert.doesNotMatch(hook, /[\u4e00-\u9fff]/, 'no hardcoded CJK copy');
  assert.doesNotMatch(withoutComments(hook), CODE_BANNED);
  assert.doesNotMatch(withoutComments(dialog), CODE_BANNED);
  assert.doesNotMatch(dialog, /[\u4e00-\u9fff]/, 'no hardcoded CJK copy in the window');
  assert.ok(!dialog.includes('window.confirm'), 'no browser confirm');
  assert.ok(!dialog.includes('localStorage'), 'no local persistence');
});

test('the window and hook stay within the line budget under the code-file ceiling', async () => {
  const dialog = await readModule(DIALOG);
  const hook = await readModule(HOOK);

  const dialogLines = physicalLines(dialog);
  const hookLines = physicalLines(hook);
  assert.ok(dialogLines >= 180 && dialogLines <= 260, `ConceptHelpDialog.tsx is ${dialogLines} lines`);
  assert.ok(hookLines > 150 && hookLines <= 400, `useConceptHelpDialog.ts is ${hookLines} lines`);
  assert.ok(dialogLines < 1000, 'window under the code-file ceiling');
  assert.ok(hookLines < 1000, 'hook under the code-file ceiling');
  for (const [name, source] of [
    ['ConceptHelpDialog.tsx', dialog],
    ['useConceptHelpDialog.ts', hook],
  ]) {
    const lines = physicalLines(source);
    assert.ok(lines > 0 && lines < 1000, `${name}: ${lines} lines`);
    assert.doesNotMatch(source, /SketchUp|Trimble|2026|2027/, `${name}: no brand or year`);
    assert.ok(!/[\u4e00-\u9fff]/.test(source), `${name}: no hardcoded CJK copy`);
  }
});
