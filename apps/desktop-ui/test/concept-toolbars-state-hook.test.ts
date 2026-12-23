// Concept Toolbars dialog state hook split (round 192).
//
// The Toolbars window keeps the tab page, the options page, the error mapping
// and the editor markup; the tab/selection/editor state, the five focus refs,
// both store subscriptions, the Escape and focus effects, the derived rows and
// every custom-toolbar action live in `useToolbarsDialogState.ts`. This suite
// pins the hook exports and call placement, the exact import set, the no-cycle
// rule, the state/effect/action ownership, the effect ordering, the line
// budget and the absence of new copy, storage, IPC or stylesheets.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readModule } from './helpers.ts';

const DIALOG = 'domains/concept/ConceptToolbarsDialog.tsx';
const HOOK = 'domains/concept/useToolbarsDialogState.ts';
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

test('the state hook owns the dialog state and the window imports and uses it once', async () => {
  const dialog = await readModule(DIALOG);
  const hook = await readModule(HOOK);
  const list = await readModule('domains/concept/ToolbarsDialogList.tsx');
  const editor = await readModule('domains/concept/ToolbarsDialogEditor.tsx');

  assert.match(hook, /export function useToolbarsDialogState\(/);
  assert.match(hook, /export type ToolbarsDialogTabId = 'toolbars' \| 'options';/);
  assert.ok(hook.includes("export const TOOLBARS_DIALOG_TABS: readonly ToolbarsDialogTabId[] = ['toolbars', 'options'];"));
  assert.ok(!dialog.includes('export function useToolbarsDialogState('), 'the window does not redefine the hook');

  // The public window exports and the shell path stay unchanged.
  assert.match(dialog, /export function ConceptToolbarsDialog\(\)/);
  assert.match(dialog, /export function ConceptDialogs\(\)/);
  const shell = await readModule('shell/ShellChrome.tsx');
  assert.match(shell, /import \{ ConceptDialogs \} from '\.\.\/domains\/concept\/ConceptToolbarsDialog\.tsx';/);
  assert.match(shell, /<ConceptDialogs \/>/);

  // The window imports the hook, the tab token and the tab id type by name.
  assert.ok(dialog.includes('useToolbarsDialogState,'));
  assert.ok(dialog.includes('TOOLBARS_DIALOG_TABS as TABS,'));
  assert.ok(dialog.includes("import type { ToolbarsDialogTabId } from './useToolbarsDialogState.ts';"));
  assert.ok(dialog.includes('} = useToolbarsDialogState();'));
  assert.equal(dialog.split('useToolbarsDialogState(').length - 1, 1, 'one hook call site');
  assert.equal(
    (withoutComments(dialog).match(/from '\.\/useToolbarsDialogState\.ts'/g) ?? []).length,
    2,
    'value and type imports from the hook module',
  );

  // The list and editor render sites and their import paths are untouched.
  assert.match(dialog, /import \{ ToolbarsDialogList \} from '\.\/ToolbarsDialogList\.tsx';/);
  assert.match(dialog, /import \{ ToolbarsDialogEditor \} from '\.\/ToolbarsDialogEditor\.tsx';/);
  assert.equal(dialog.split('<ToolbarsDialogList').length - 1, 1, 'one list render site');
  assert.equal(dialog.split('<ToolbarsDialogEditor').length - 1, 1, 'one editor render site');
  assert.ok(!dialog.includes('export function ToolbarsDialogList('));
  assert.ok(!dialog.includes('export function ToolbarsDialogEditor('));
  assert.match(list, /export function ToolbarsDialogList\(/);
  assert.match(editor, /export function ToolbarsDialogEditor\(/);
  assert.ok(dialog.includes("import './toolbars-dialog.css';"), 'the window keeps the stylesheet');
  assert.ok(!hook.includes('.css'), 'the hook imports no stylesheet');
});

test('the hook imports only React and the existing dialog helpers without cycles', async () => {
  const hook = await readModule(HOOK);

  assert.deepEqual(importSet(hook), [
    './ToolbarsDialogEditor.tsx',
    './ToolbarsDialogList.tsx',
    './custom-toolbars.ts',
    './dialogs.ts',
    './toolbar-prefs.ts',
    'react',
  ]);
  for (const match of hook.matchAll(/from ['"](\.[^'"]+)['"]/g)) {
    assert.match(match[1], /\.(ts|tsx)$/, `explicit ${match[1]}`);
  }
  assert.doesNotMatch(hook, /^import ['"]/m, 'no side-effect imports');
  assert.doesNotMatch(hook, /^import React/m, 'no default React import');
  assert.ok(hook.includes("import { useEffect, useRef, useState, useSyncExternalStore } from 'react';"));
  assert.ok(hook.includes("import type {\n  KeyboardEvent as ReactKeyboardEvent,\n  PointerEvent as ReactPointerEvent,\n} from 'react';"));
  assert.ok(hook.includes("import type { ToolbarsDialogSelection } from './ToolbarsDialogList.tsx';"));
  assert.ok(hook.includes("import type { ToolbarsDialogEditorState } from './ToolbarsDialogEditor.tsx';"));
  assert.ok(hook.includes("import type { CustomToolbarError, CustomToolbarToolMove } from './custom-toolbars.ts';"));
  assert.ok(hook.includes("import { closeConceptToolbarsDialog } from './dialogs.ts';"));

  // The list and editor are type-only edges from the hook; it never renders
  // either view and never imports the window module back.
  assert.doesNotMatch(hook, /^import \{[^}]*\} from ['"]\.\/ToolbarsDialog(List|Editor)\.tsx['"]/m);
  assert.doesNotMatch(hook, /from ['"][^'"]*ConceptToolbarsDialog[^'"]*['"]/, 'the hook does not import the window');

  // No helper, store, dialog, view, layout or portal module imports the hook.
  for (const file of [
    'domains/concept/toolbar-prefs.ts',
    'domains/concept/custom-toolbars.ts',
    'domains/concept/dialogs.ts',
    'domains/concept/ToolbarsDialogList.tsx',
    'domains/concept/ToolbarsDialogEditor.tsx',
    'domains/concept/tray-layout.ts',
    'domains/concept/ConceptPreferencesDialog.tsx',
    'domains/concept/useConceptPreferencesDialog.ts',
    'domains/concept/ManageTraysDialog.tsx',
    'domains/concept/ConceptFloatingTrays.tsx',
    'domains/concept/useFloatingTrayMenu.ts',
    'domains/concept/ConceptCustomTrays.tsx',
    'domains/concept/ConceptHelpDialog.tsx',
    'domains/concept/ConceptSectionPlaneDialog.tsx',
    'domains/concept/ConceptModelInfoDialog.tsx',
    'context.ts',
  ]) {
    const source = await readModule(file);
    assert.ok(!source.includes('useToolbarsDialogState'), `${file}: no cycle to the state hook`);
  }
  assert.ok((await readModule(DIALOG)).includes('useToolbarsDialogState'));
});

test('the hook owns the state, refs, store reads and row derivations with the original shapes', async () => {
  const dialog = await readModule(DIALOG);
  const hook = await readModule(HOOK);

  for (const needle of [
    "const [tab, setTab] = useState<ToolbarsDialogTabId>('toolbars');",
    'const [selected, setSelected] = useState<Selection | null>(null);',
    'const [editor, setEditor] = useState<EditorState | null>(null);',
    'const [editorError, setEditorError] = useState<CustomToolbarError | null>(null);',
    'const tabRefs = useRef<Record<ToolbarsDialogTabId, HTMLButtonElement | null>>({ toolbars: null, options: null });',
    'const dialogRef = useRef<HTMLElement | null>(null);',
    'const editorRef = useRef<HTMLElement | null>(null);',
    'const editorInputRef = useRef<HTMLInputElement | null>(null);',
    'const editorReturnFocusRef = useRef<HTMLElement | null>(null);',
    'const editorMode = editor?.mode ?? null;',
    'const prefs = useSyncExternalStore(',
    'const custom = useSyncExternalStore(',
    'type Selection = ToolbarsDialogSelection;',
    'type EditorState = ToolbarsDialogEditorState;',
  ]) {
    assert.ok(hook.includes(needle), needle);
  }
  for (const needle of [
    'const selectedIsHidden = selected === null',
    ": selected.kind === 'builtin'",
    ': custom.toolbars.some(toolbar => toolbar.id === selected.id)',
    '&& !isCustomToolbarVisible(selected.id);',
    'const selectedCustom = selected?.kind === \'custom\'',
    "(custom.toolbars.find(toolbar => toolbar.id === selected.id) ?? null)",
    'const canManageCustom = selectedCustom !== null;',
    'const builtinRows = CONCEPT_TOOLBAR_CHOICES.map(choice => ({',
    'id: choice.id,',
    'labelKey: choice.labelKey,',
    'visible: conceptToolbarVisible(choice.id),',
    'const customRows = custom.toolbars.map(toolbar => ({',
    'id: toolbar.id,',
    'name: toolbar.name,',
    'visible: isCustomToolbarVisible(toolbar.id),',
  ]) {
    assert.ok(hook.includes(needle), needle);
  }

  // The hook returns every state value, ref and callback the window binds.
  for (const item of [
    '    prefs,',
    '    tab,',
    '    selected,',
    '    editor,',
    '    editorError,',
    '    tabRefs,',
    '    dialogRef,',
    '    editorRef,',
    '    editorInputRef,',
    '    selectedIsHidden,',
    '    canManageCustom,',
    '    builtinRows,',
    '    customRows,',
    '    selectBuiltinToolbar,',
    '    toggleBuiltinToolbar,',
    '    selectCustomToolbar,',
    '    toggleCustomToolbar,',
    '    selectTab,',
    '    resetSelected,',
    '    resetAllToolbars,',
    '    openNew,',
    '    openRename,',
    '    openEditTools,',
    '    openDelete,',
    '    changeEditorName,',
    '    toggleEditorTool,',
    '    shiftEditorTool,',
    '    submitEditor,',
    '    onEditorNameKeyDown,',
    '    onEditorLayerPointerDown,',
    '    closeEditor,',
  ]) {
    assert.ok(hook.includes(item), `hook returns ${item}`);
  }

  // The window keeps the error mapping, the ordered-tool render slice and the
  // options-page setters instead of duplicating the state hook's work.
  for (const needle of [
    'function customToolbarErrorText(t: Translator, error: CustomToolbarError): string {',
    "const orderedTools = editor !== null && (editor.mode === 'new' || editor.mode === 'tools')",
    'orderedEditorTools(editor.tools)',
    'setConceptToolbarLargeIcons(false)',
    'setConceptToolbarLargeIcons(true)',
    'setConceptToolbarTooltips(event.target.checked)',
  ]) {
    assert.ok(dialog.includes(needle), needle);
  }
  for (const forbidden of [
    'const [tab, setTab]',
    'const [selected, setSelected]',
    'const [editor, setEditor]',
    'const [editorError, setEditorError]',
    'const tabRefs = useRef',
    'const dialogRef = useRef',
    'const editorRef = useRef',
    'const editorInputRef = useRef',
    'const editorReturnFocusRef = useRef',
    'useSyncExternalStore(\n    subscribeConceptToolbarPrefs',
    'useSyncExternalStore(\n    subscribeCustomToolbars',
    'setConceptToolbarVisible(',
    'setCustomToolbarVisible(',
    'resetConceptToolbarVisibility()',
    'resetCustomToolbarVisibility()',
    'createCustomToolbar(',
    'renameCustomToolbar(',
    'deleteCustomToolbar(',
    'setCustomToolbarTools(',
    'moveEditorTool(',
  ]) {
    assert.ok(!dialog.includes(forbidden), `window must not keep ${forbidden}`);
  }

  // Exact ownership counts: four state owners, five refs, two subscriptions
  // and three effects in the hook; the window keeps only the host open flag,
  // the host flush effect and the ordered-tool render slice.
  assert.equal((dialog.match(/\buseState(?:<|\()/g) ?? []).length, 0, 'window state hooks');
  assert.equal((dialog.match(/\buseRef(?:<|\()/g) ?? []).length, 0, 'window refs');
  assert.equal((dialog.match(/\buseEffect\(/g) ?? []).length, 1, 'window keeps only the host flush');
  assert.equal((dialog.match(/\buseSyncExternalStore\(/g) ?? []).length, 1, 'window keeps only the open flag');
  assert.equal((hook.match(/\buseState(?:<|\()/g) ?? []).length, 4, 'hook state hooks');
  assert.equal((hook.match(/\buseRef(?:<|\()/g) ?? []).length, 5, 'hook refs');
  assert.equal((hook.match(/\buseEffect\(/g) ?? []).length, 3, 'hook effects');
  assert.equal((hook.match(/\buseSyncExternalStore\(/g) ?? []).length, 2, 'hook store reads');
});

test('the hook keeps every action, store write and submit branch in the original order', async () => {
  const hook = await readModule(HOOK);

  // Actions and the exact store writes stay in the hook.
  for (const needle of [
    'function closeEditor(): void {',
    'function selectBuiltinToolbar(id: ConceptToolbarId): void {',
    'function toggleBuiltinToolbar(id: ConceptToolbarId, checked: boolean): void {',
    'function selectCustomToolbar(id: string): void {',
    'function toggleCustomToolbar(id: string, checked: boolean): void {',
    'function selectTab(next: ToolbarsDialogTabId, moveFocus: boolean): void {',
    'function resetSelected(): void {',
    'function resetAllToolbars(): void {',
    'function openEditor(next: EditorState): void {',
    'function openNew(): void {',
    'function openRename(): void {',
    'function openEditTools(): void {',
    'function openDelete(): void {',
    'function changeEditorName(name: string): void {',
    'function toggleEditorTool(id: string): void {',
    'function shiftEditorTool(id: string, direction: CustomToolbarToolMove): void {',
    'function submitEditor(): void {',
    'function onEditorNameKeyDown(event: ReactKeyboardEvent<HTMLInputElement>): void {',
    'function onEditorLayerPointerDown(event: ReactPointerEvent<HTMLDivElement>): void {',
  ]) {
    assert.ok(hook.includes(needle), needle);
  }
  assert.equal(hook.split('setConceptToolbarVisible(').length - 1, 2, 'toggle plus reset-selected write');
  assert.equal(hook.split('setCustomToolbarVisible(').length - 1, 2, 'toggle plus reset-selected write');
  assert.equal(hook.split('resetConceptToolbarVisibility();').length - 1, 1, 'reset all builtin write');
  assert.equal(hook.split('resetCustomToolbarVisibility();').length - 1, 1, 'reset all custom write');
  assert.equal(hook.split('createCustomToolbar(').length - 1, 1, 'one create write');
  assert.equal(hook.split('renameCustomToolbar(').length - 1, 1, 'one rename write');
  assert.equal(hook.split('deleteCustomToolbar(').length - 1, 1, 'one delete write');
  assert.equal(hook.split('setCustomToolbarTools(').length - 1, 1, 'one tools save write');
  assert.equal(hook.split('moveEditorTool(').length - 1, 1, 'one draft move helper');
  assert.equal(hook.split('orderedEditorTools(').length - 1, 2, 'create and tools save ordering');

  // Submit dispatches new, tools, rename and delete in that order; only the
  // accepted branches close the editor and the delete branch clears selection.
  const submitStart = hook.indexOf('function submitEditor(): void {');
  const submitEnd = hook.indexOf('function onEditorNameKeyDown');
  assert.ok(submitStart > 0 && submitEnd > submitStart);
  const submit = hook.slice(submitStart, submitEnd);
  const newAt = submit.indexOf("if (editor.mode === 'new') {");
  const toolsAt = submit.indexOf("if (editor.mode === 'tools') {");
  const renameAt = submit.indexOf("if (editor.mode === 'rename') {");
  const deleteAt = submit.indexOf('const removed = deleteCustomToolbar(editor.id);');
  assert.ok(newAt > 0 && newAt < toolsAt && toolsAt < renameAt && renameAt < deleteAt,
    'submit branch order is new, tools, rename, delete');
  assert.ok(submit.includes('const tools = orderedEditorTools(editor.tools);'));
  assert.ok(submit.includes('setEditorError(result.error);'));
  assert.ok(submit.includes("setSelected({ kind: 'custom', id: result.id });"));
  assert.ok(submit.includes("setEditorError('not_found');"));
  assert.ok(submit.includes("if (selected?.kind === 'custom' && selected.id === editor.id) setSelected(null);"));
  assert.equal(submit.split('closeEditor();').length - 1, 4, 'each accepted branch closes the editor');
  assert.equal(submit.split('setEditorError(result.error);').length - 1, 3, 'each store failure reports its error');

  // Opening Edit Tools copies the tool order; moving or toggling only edits
  // the local draft so Cancel never writes and Save is the only writer.
  const openToolsStart = hook.indexOf('function openEditTools(): void {');
  const openToolsEnd = hook.indexOf('function openDelete(): void {');
  const openTools = hook.slice(openToolsStart, openToolsEnd);
  assert.ok(openToolsStart > 0 && openToolsEnd > openToolsStart);
  assert.ok(openTools.includes('tools: [...selectedCustom.tools],'));
  assert.ok(!openTools.includes('setCustomToolbarTools'));
  assert.ok(!openTools.includes('createCustomToolbar'));

  const toggleStart = hook.indexOf('function toggleEditorTool');
  const toggleEnd = hook.indexOf('function shiftEditorTool');
  assert.ok(toggleStart > 0 && toggleEnd > toggleStart);
  const toggleSource = hook.slice(toggleStart, toggleEnd);
  assert.match(toggleSource, /current\.tools\.filter\(tool => tool !== id\)/);
  assert.match(toggleSource, /\[\.\.\.current\.tools, id\]/);
  assert.ok(!toggleSource.includes('setCustomToolbarTools'));

  const shiftStart = hook.indexOf('function shiftEditorTool');
  const shiftEnd = hook.indexOf('function submitEditor');
  assert.ok(shiftStart > 0 && shiftEnd > shiftStart);
  const shiftSource = hook.slice(shiftStart, shiftEnd);
  assert.match(shiftSource, /setEditor\(/);
  assert.equal(shiftSource.includes('createCustomToolbar'), false);
  assert.equal(shiftSource.includes('setCustomToolbarTools'), false);

  // closeEditor clears both editor values, drops the return-focus ref and
  // restores focus only to a connected target.
  const closeStart = hook.indexOf('function closeEditor(): void {');
  const closeEnd = hook.indexOf('// Escape closes the editor first');
  assert.ok(closeStart > 0 && closeEnd > closeStart);
  const closeSource = hook.slice(closeStart, closeEnd);
  assert.ok(closeSource.includes('setEditor(null);'));
  assert.ok(closeSource.includes('setEditorError(null);'));
  assert.ok(closeSource.includes('const target = editorReturnFocusRef.current;'));
  assert.ok(closeSource.includes('editorReturnFocusRef.current = null;'));
  assert.ok(closeSource.includes('if (target instanceof HTMLElement && target.isConnected) target.focus();'));

  // Enter submits from the name field; the editor backdrop closes only on a
  // direct target match.
  assert.ok(hook.includes("if (event.key === 'Enter') {"));
  assert.ok(hook.includes('event.preventDefault();'));
  assert.ok(hook.includes('submitEditor();'));
  assert.ok(hook.includes('if (event.target === event.currentTarget) closeEditor();'));
});

test('the hook keeps the Escape, focus-on-open and editor-focus effects in order', async () => {
  const dialog = await readModule(DIALOG);
  const hook = await readModule(HOOK);

  // The window still wires the hook after useI18n and before its own JSX.
  const i18nAt = dialog.indexOf('const { t } = useI18n();');
  const hookAt = dialog.indexOf('} = useToolbarsDialogState();');
  const tabHandlerAt = dialog.indexOf('function onTabKeyDown');
  assert.ok(i18nAt > 0 && i18nAt < hookAt && hookAt < tabHandlerAt,
    'useI18n then the state hook then the tab keyboard handler');

  // Hook body order: stores, state, refs, closeEditor, then the three effects.
  const prefsAt = hook.indexOf('const prefs = useSyncExternalStore(');
  const customAt = hook.indexOf('const custom = useSyncExternalStore(');
  const tabAt = hook.indexOf("const [tab, setTab] = useState<ToolbarsDialogTabId>('toolbars');");
  const editorAt = hook.indexOf('const [editor, setEditor] = useState<EditorState | null>(null);');
  const errorAt = hook.indexOf('const [editorError, setEditorError] = useState<CustomToolbarError | null>(null);');
  const tabRefsAt = hook.indexOf('const tabRefs = useRef<');
  const returnRefAt = hook.indexOf('const editorReturnFocusRef = useRef<HTMLElement | null>(null);');
  const modeAt = hook.indexOf('const editorMode = editor?.mode ?? null;');
  const closeAt = hook.indexOf('function closeEditor(): void {');
  const escapeEffectAt = hook.indexOf('// Escape closes the editor first');
  const openFocusAt = hook.indexOf('// Move focus into the window on open');
  const editorFocusAt = hook.indexOf('// Keep focus inside the editor while it is open');
  assert.ok(prefsAt > 0 && prefsAt < customAt && customAt < tabAt && tabAt < editorAt
    && editorAt < errorAt && errorAt < tabRefsAt && tabRefsAt < returnRefAt && returnRefAt < modeAt
    && modeAt < closeAt && closeAt < escapeEffectAt && escapeEffectAt < openFocusAt
    && openFocusAt < editorFocusAt,
  'the hook keeps the original hook, ref and effect order');

  // Effect 1: capture-phase Escape closes the editor first, then the window.
  const escapeEffect = hook.slice(escapeEffectAt, openFocusAt);
  assert.ok(escapeEffect.includes("if (event.key !== 'Escape' || event.isComposing) return;"));
  assert.ok(escapeEffect.indexOf("if (event.key !== 'Escape' || event.isComposing) return;")
    < escapeEffect.indexOf('event.preventDefault();'));
  assert.ok(escapeEffect.indexOf('event.preventDefault();') < escapeEffect.indexOf('event.stopPropagation();'));
  assert.ok(escapeEffect.indexOf('event.stopPropagation();') < escapeEffect.indexOf('if (editor !== null) closeEditor();'));
  assert.ok(escapeEffect.indexOf('if (editor !== null) closeEditor();') < escapeEffect.indexOf('else closeConceptToolbarsDialog();'));
  assert.ok(escapeEffect.includes("window.addEventListener('keydown', onKeyDown, true);"));
  assert.ok(escapeEffect.includes("return () => window.removeEventListener('keydown', onKeyDown, true);"));
  assert.ok(escapeEffect.includes('}, [editor]);'), 'the Escape listener refreshes with the editor state');
  assert.equal(escapeEffect.split("window.addEventListener('keydown', onKeyDown, true);").length - 1, 1);
  assert.equal(escapeEffect.split("window.removeEventListener('keydown', onKeyDown, true);").length - 1, 1);

  // Effect 2: move focus to the first tab on open and restore the opener.
  const openFocusEffect = hook.slice(openFocusAt, editorFocusAt);
  assert.ok(openFocusEffect.includes('const previous = document.activeElement;'));
  assert.ok(openFocusEffect.indexOf('const previous = document.activeElement;')
    < openFocusEffect.indexOf('tabRefs.current.toolbars?.focus();'));
  assert.ok(openFocusEffect.indexOf('tabRefs.current.toolbars?.focus();')
    < openFocusEffect.indexOf('if (previous instanceof HTMLElement && previous.isConnected) previous.focus();'));
  assert.ok(openFocusEffect.includes('}, []);'), 'the open focus effect runs once');

  // Effect 3: focus the editor shell for delete/tools and the name input for
  // new/rename, refreshing with the editor mode.
  const editorFocusEffect = hook.slice(editorFocusAt);
  assert.ok(editorFocusEffect.includes('if (editorMode === null) return;'));
  assert.ok(editorFocusEffect.includes("if (editorMode === 'delete' || editorMode === 'tools') editorRef.current?.focus();"));
  assert.ok(editorFocusEffect.includes('else editorInputRef.current?.focus();'));
  assert.ok(editorFocusEffect.includes('}, [editorMode]);'));
  assert.equal(hook.split('useEffect(() => {').length - 1, 3, 'exactly three hook effects');

  // Tab arrow/Home/End handling stays in the window and still calls selectTab.
  for (const needle of [
    "event.key === 'ArrowRight' || event.key === 'ArrowDown'",
    "event.key === 'ArrowLeft' || event.key === 'ArrowUp'",
    "event.key === 'Home'",
    "event.key === 'End'",
    "selectTab(current === 'toolbars' ? 'options' : 'toolbars', true)",
    'selectTab(TABS[0], true)',
    'selectTab(TABS[TABS.length - 1], true)',
  ]) {
    assert.ok(dialog.includes(needle), needle);
  }
});

test('the state hook adds no command, IPC, storage, copy, browser dialog or brand', async () => {
  const hook = await readModule(HOOK);
  const dialog = await readModule(DIALOG);

  for (const forbidden of [
    'useShell',
    'shell.',
    'submitCommand',
    'runCommand',
    'cad_command',
    'invoke(',
    'localStorage',
    'sessionStorage',
    'useI18n',
    '.css',
    'createPortal',
    'window.confirm',
    'window.setTimeout',
    'window.clearTimeout',
    'fetch(',
  ]) {
    assert.ok(!hook.includes(forbidden), `hook must not include ${forbidden}`);
  }
  const code = withoutComments(hook);
  assert.doesNotMatch(code, /\bt\(/, 'no translated copy in the hook');
  assert.doesNotMatch(hook, /[\u4e00-\u9fff]/, 'no hardcoded CJK copy');
  assert.doesNotMatch(code, CODE_BANNED);
  assert.doesNotMatch(withoutComments(dialog), CODE_BANNED);
  assert.ok(!dialog.includes('window.confirm'), 'no browser confirm');
  assert.ok(!dialog.includes('localStorage'), 'no local persistence');
});

test('the window and hook stay within the line budget under the code-file ceiling', async () => {
  const dialog = await readModule(DIALOG);
  const hook = await readModule(HOOK);

  const dialogLines = physicalLines(dialog);
  const hookLines = physicalLines(hook);
  assert.ok(dialogLines >= 320 && dialogLines <= 420, `ConceptToolbarsDialog.tsx is ${dialogLines} lines`);
  assert.ok(hookLines > 150 && hookLines <= 400, `useToolbarsDialogState.ts is ${hookLines} lines`);
  assert.ok(hookLines < 1000, 'hook under the code-file ceiling');
  for (const [name, source] of [
    ['ConceptToolbarsDialog.tsx', dialog],
    ['useToolbarsDialogState.ts', hook],
  ]) {
    const lines = physicalLines(source);
    assert.ok(lines > 0 && lines < 1000, `${name}: ${lines} lines`);
    assert.doesNotMatch(source, /SketchUp|Trimble|2026|2027/, `${name}: no brand or year`);
    assert.ok(!/[\u4e00-\u9fff]/.test(source), `${name}: no hardcoded CJK copy`);
  }
});
